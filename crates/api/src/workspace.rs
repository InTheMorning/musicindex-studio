//! The state of one local user: the collection and the vault.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use std::collections::{BTreeSet, HashMap};

use axum::http::StatusCode;
use musicindex_language::Language;
use serde_json::json;
use studio_core::checked_time::{CheckedTime, ServerTime, TimeKeeper};
use studio_core::collection::{Collection, FeedId};
use studio_core::connector::{self, HostEnv};
use studio_core::discover::Found;
use studio_core::feed::Feed;
use studio_core::feed_reads::{FileReads, NetworkFacts};
use studio_core::folder_scan;
use studio_core::inventory::Hosts;
use studio_core::library::Library;
use studio_core::move_link::FeedReader;
use studio_core::musicindex::{DEFAULT_API, MusicIndex};
use studio_core::net::NetPolicy;
use studio_core::nip46::RemoteSigner;
use studio_core::nostr_events::{LOOKUP_RELAYS, Signing};
use studio_core::pipeline::AddressCheck;
use studio_core::remote;
use studio_core::stream::StreamCheck;
use studio_core::text;
use studio_core::vault::{OpenVault, VaultFile};
use studio_core::web::Web;
use studio_core::xml::Document;
use zeroize::Zeroizing;

use studio_core::announce::{self, Timing};
use studio_core::apps;
use studio_core::grant::{self, FeedGrant};
use studio_core::grant_vault;

use crate::announcer::Announcer;
use crate::downloads::DownloadQueue;
use crate::error::ApiError;

/// The prefix of the record in the user vault that keeps the key of a grant
/// vault (ADR 0058 item 3).
const GRANT_RECORD_PREFIX: &str = "grant-vault/";

/// How often the sync of the grant vaults runs (ADR 0058 item 10).
const GRANT_SYNC_INTERVAL: Duration = Duration::from_hours(1);

/// The setting of the time before the vault locks (ADR 0142).
const LOCK_SETTING: &str = "vault_lock_minutes";
/// The times of the menu, in minutes.
const LOCK_CHOICES: [u64; 4] = [5, 10, 30, 60];
/// How often the desktop checks the time of the vault.
const LOCK_WATCH_INTERVAL: Duration = Duration::from_secs(30);

/// A clone of the shared workspace, for the shell that owns it. The server
/// uses it for the vault (ADR 0204 items 26 and 27). Each function runs on a
/// blocking thread.
#[derive(Debug, Clone)]
pub struct WorkspaceHandle {
    shared: Arc<Mutex<Workspace>>,
}

/// Run the remote file records in a background task when they wait for
/// the unlock (ADR 0204 item 3, task 126). The unlock response does not
/// wait for the pass.
pub(crate) fn schedule_remote_records_if_waiting(
    shared: Arc<Mutex<Workspace>>,
) -> tokio::task::JoinHandle<()> {
    tokio::task::spawn_blocking(move || match lock_workspace(&shared) {
        Ok(workspace) if workspace.take_remote_records_wait() => {
            workspace.record_all_remote_files();
        }
        Ok(_) => {}
        Err(error) => eprintln!("studio: the remote file records could not start: {error:?}"),
    })
}

impl WorkspaceHandle {
    pub(crate) fn new(shared: Arc<Mutex<Workspace>>) -> Self {
        Self { shared }
    }

    pub(crate) async fn run<T, F>(&self, work: F) -> Result<T, ApiError>
    where
        T: Send + 'static,
        F: FnOnce(&mut Workspace) -> Result<T, ApiError> + Send + 'static,
    {
        let shared = Arc::clone(&self.shared);
        tokio::task::spawn_blocking(move || {
            let mut workspace = lock_workspace(&shared)?;
            work(&mut workspace)
        })
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
    }

    /// The shared workspace, so that a test can try its lock.
    #[cfg(test)]
    pub(crate) fn shared_for_test(&self) -> Arc<Mutex<Workspace>> {
        Arc::clone(&self.shared)
    }

    /// Run a function on the workspace. Only a test uses it.
    #[cfg(test)]
    pub(crate) async fn with_workspace<T, F>(&self, work: F) -> T
    where
        T: Send + 'static,
        F: FnOnce(&mut Workspace) -> T + Send + 'static,
    {
        self.run(move |w| Ok(work(w))).await.unwrap()
    }

    /// The state of the vault.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the workspace lock is poisoned.
    pub async fn vault_state(&self) -> Result<VaultState, ApiError> {
        self.run(|w| Ok(w.vault_state())).await
    }

    /// Make the vault. With no passphrase, the vault has no wrapper and
    /// stays in memory only. Gives the recovery key when one was asked.
    ///
    /// # Errors
    ///
    /// Gives 409 `vault_exists` when a vault exists, and an [`ApiError`]
    /// when the passphrase is not accepted or the vault cannot be saved.
    pub async fn create_vault(
        &self,
        passphrase: Option<&str>,
        recovery_key: bool,
    ) -> Result<Option<String>, ApiError> {
        let passphrase = passphrase.map(str::to_owned);
        self.run(move |w| w.create_vault(passphrase.as_deref(), recovery_key))
            .await
    }

    /// Open the vault with its passphrase.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when no vault file exists or the passphrase
    /// is not correct.
    pub async fn unlock_with_passphrase(&self, passphrase: &str) -> Result<(), ApiError> {
        let passphrase = passphrase.to_owned();
        self.run(move |w| w.unlock_with_passphrase(&passphrase))
            .await?;
        drop(schedule_remote_records_if_waiting(Arc::clone(&self.shared)));
        Ok(())
    }

    /// Open the vault with the vault key, as base64.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when no vault file exists or the key is not
    /// correct.
    pub async fn unlock_with_key(&self, key_base64: &str) -> Result<(), ApiError> {
        let key = key_base64.to_owned();
        self.run(move |w| w.unlock_with_key(&key)).await?;
        drop(schedule_remote_records_if_waiting(Arc::clone(&self.shared)));
        Ok(())
    }

    /// Open the vault with its recovery key.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when no vault file exists or the recovery key
    /// is not correct.
    pub async fn unlock_with_recovery_key(&self, recovery_key: &str) -> Result<(), ApiError> {
        let recovery_key = recovery_key.to_owned();
        self.run(move |w| w.unlock_with_recovery_key(&recovery_key))
            .await?;
        drop(schedule_remote_records_if_waiting(Arc::clone(&self.shared)));
        Ok(())
    }

    /// Open the vault with the PRF output of a passkey (ADR 0056 item 22).
    /// The call clears the PRF output after use.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when no vault file exists, when the vault has
    /// no wrapper for the credential, or when the PRF output is not correct.
    pub async fn unlock_with_passkey(
        &self,
        credential_id: &str,
        prf_output: Zeroizing<[u8; 32]>,
    ) -> Result<(), ApiError> {
        let credential_id = credential_id.to_owned();
        self.run(move |w| w.unlock_with_passkey(&credential_id, &prf_output))
            .await?;
        drop(schedule_remote_records_if_waiting(Arc::clone(&self.shared)));
        Ok(())
    }

    /// Add the wrapper of a passkey to the open vault, and save the vault.
    /// The call clears the PRF output after use.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the vault is not open or cannot be saved.
    pub async fn add_passkey_wrapper(
        &self,
        credential_id: &str,
        salt: [u8; 32],
        prf_output: Zeroizing<[u8; 32]>,
    ) -> Result<(), ApiError> {
        let credential_id = credential_id.to_owned();
        self.run(move |w| {
            w.require_recent_unlock()?;
            let vault = w
                .vault
                .as_mut()
                .ok_or_else(|| ApiError::internal("the vault closed"))?;
            vault.add_passkey_wrapper(&credential_id, &salt, &prf_output)?;
            w.touch_vault();
            w.save_vault()
        })
        .await
    }

    /// Remove the wrapper of a passkey from the open vault, and save the
    /// vault. Gives true when the vault had the wrapper.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the vault is not open or cannot be saved.
    pub async fn remove_passkey_wrapper(&self, credential_id: &str) -> Result<bool, ApiError> {
        let credential_id = credential_id.to_owned();
        self.run(move |w| {
            w.check_recent_unlock(true)?;
            let vault = w
                .vault
                .as_mut()
                .ok_or_else(|| ApiError::internal("the vault closed"))?;
            let removed = vault.remove_passkey_wrapper(&credential_id);
            w.touch_vault();
            w.save_vault()?;
            Ok(removed)
        })
        .await
    }

    /// Give 401 `unlock_required` when the last unlock is older than 5
    /// minutes (ADR 0106 item 2). The server calls it before a change of the
    /// sign-in methods.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the vault is not open or the unlock is old.
    pub async fn require_recent_unlock(&self) -> Result<(), ApiError> {
        self.run(|w| w.require_recent_unlock()).await
    }

    /// The vault key as base64, for the remote signer of the user to
    /// encrypt with NIP-44 (ADR 0056 item 11). The text clears its memory
    /// when it goes out of scope.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the vault is not open.
    pub async fn signer_key(&self) -> Result<Zeroizing<String>, ApiError> {
        self.run(|w| {
            w.require_recent_unlock()?;
            let key = w
                .vault
                .as_ref()
                .ok_or_else(|| ApiError::internal("the vault closed"))?
                .key_for_signer();
            w.touch_vault();
            Ok(key)
        })
        .await
    }

    /// Add the Nostr wrapper of a public key to the open vault, and save
    /// the vault.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the vault is not open or cannot be saved.
    pub async fn add_nostr_wrapper(&self, pubkey: &str, ciphertext: &str) -> Result<(), ApiError> {
        let (pubkey, ciphertext) = (pubkey.to_owned(), ciphertext.to_owned());
        self.run(move |w| {
            w.require_recent_unlock()?;
            let vault = w
                .vault
                .as_mut()
                .ok_or_else(|| ApiError::internal("the vault closed"))?;
            vault.add_nostr_wrapper(&pubkey, &ciphertext);
            w.touch_vault();
            w.save_vault()
        })
        .await
    }

    /// The NIP-44 ciphertext of the Nostr wrapper for a public key. The
    /// vault can be closed. Gives `None` when the vault has no such wrapper.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when no vault file exists.
    pub async fn nostr_ciphertext(&self, pubkey: &str) -> Result<Option<String>, ApiError> {
        let pubkey = pubkey.to_owned();
        self.run(move |w| {
            if w.vault_state() == VaultState::Absent {
                return Err(ApiError::vault_required());
            }
            Ok(w.vault_file()?.nostr_ciphertext(&pubkey).map(str::to_owned))
        })
        .await
    }

    /// Read the vault file for a server sign-in. Include an unsaved vault.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the vault file cannot be read.
    pub async fn sign_in_vault_file(&self) -> Result<Option<VaultFile>, ApiError> {
        self.run(|w| w.sign_in_vault_file()).await
    }

    /// Open the vault only if its file did not change during the sign-in.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the vault changed or the key does not open it.
    pub async fn open_sign_in_vault(&self, expected: VaultFile, key: &str) -> Result<(), ApiError> {
        let key = Zeroizing::new(key.to_owned());
        self.run(move |w| {
            if w.sign_in_vault_file()?.as_ref() != Some(&expected) {
                return Err(ApiError::new(
                    StatusCode::CONFLICT,
                    "sign_in_vault_changed",
                    "the vault changed during the sign-in",
                ));
            }
            w.unlock_with_key(&key)
        })
        .await?;
        drop(schedule_remote_records_if_waiting(Arc::clone(&self.shared)));
        Ok(())
    }

    /// Replace the server vault after the signer makes its wrapper.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the vault changed, has secrets, or cannot be saved.
    pub async fn complete_signer_sign_up(
        &self,
        expected: Option<VaultFile>,
        vault: OpenVault,
    ) -> Result<(), ApiError> {
        self.run(move |w| {
            let current = w.sign_in_vault_file()?;
            if current != expected
                || w.vault
                    .as_ref()
                    .is_some_and(|vault| vault.ids().next().is_some())
                || current.as_ref().is_some_and(|file| {
                    file.ids().next().is_some()
                        || file.methods().iter().any(|method| {
                            !matches!(method, studio_core::vault::VaultMethod::Recovery)
                        })
                })
                || vault.file().first_nostr_wrapper().is_none()
            {
                return Err(ApiError::new(
                    StatusCode::CONFLICT,
                    "sign_in_vault_changed",
                    "the vault changed during the sign-in",
                ));
            }
            // The new wrappers replace the earlier file in one atomic save.
            vault.file().save(&w.vault_path)?;
            w.vault = Some(vault);
            w.touch_vault();
            w.mark_unlocked();
            Ok(())
        })
        .await
    }

    /// Keep a connected NIP-46 signer for the signing of a write (ADR 0056
    /// item 17). A pending connection ends.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the workspace lock is poisoned.
    pub async fn set_remote_signer(&self, signer: Arc<RemoteSigner>) -> Result<(), ApiError> {
        self.run(move |w| {
            w.signer.clear();
            w.signer = SignerSlot::Connected(signer);
            Ok(())
        })
        .await
    }

    /// Remove the NIP-46 signer when it is `signer`. A different signer
    /// stays, because another session of the user may have connected it.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the workspace lock is poisoned.
    pub async fn clear_remote_signer(&self, signer: &Arc<RemoteSigner>) -> Result<(), ApiError> {
        let signer = Arc::clone(signer);
        self.run(move |w| {
            if matches!(&w.signer, SignerSlot::Connected(own) if Arc::ptr_eq(own, &signer)) {
                w.signer = SignerSlot::None;
            }
            Ok(())
        })
        .await
    }

    /// Close the vault.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the workspace lock is poisoned.
    pub async fn lock(&self) -> Result<(), ApiError> {
        self.run(|w| {
            w.lock();
            Ok(())
        })
        .await
    }

    /// Close the vault when nothing has used a secret for `limit`.
    #[cfg(test)]
    pub(crate) async fn lock_if_idle(&self, limit: Duration) -> bool {
        matches!(self.run(move |w| Ok(w.lock_if_idle(limit))).await, Ok(true))
    }

    /// Close the vault when the time of the setting is over. Gives true when
    /// this call closed the vault (ADR 0142).
    pub async fn lock_if_due(&self) -> bool {
        matches!(self.run(|w| Ok(w.lock_if_due())).await, Ok(true))
    }

    /// Check the time of the vault until the workspace goes away. The server
    /// has its own task for each user (ADR 0142 item 5).
    pub(crate) fn spawn_lock_watch(&self) {
        let weak = Arc::downgrade(&self.shared);
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(LOCK_WATCH_INTERVAL);
                let Some(shared) = weak.upgrade() else {
                    return;
                };
                if let Ok(mut w) = lock_workspace(&shared) {
                    w.lock_if_due();
                }
            }
        });
    }

    /// The bytes in the user folder. Gives 0 when the workspace has no
    /// server rules.
    pub async fn storage_used(&self) -> u64 {
        self.run(|w| Ok(w.rules.as_ref().map_or(0, ServerRules::used)))
            .await
            .unwrap_or(0)
    }

    /// Close the vault and remove the user folder (ADR 0204 item 31). The
    /// workspace must have server rules, because they name the folder.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the workspace has no server rules or the
    /// folder cannot be removed.
    pub async fn delete_folder(&self) -> Result<(), ApiError> {
        self.run(|w| {
            w.lock();
            let rules = w
                .rules
                .as_ref()
                .ok_or_else(|| ApiError::internal("the workspace has no user folder"))?;
            // The removal runs three times. A folder that is gone counts as
            // removed (ADR 0204 item 31, task 072c).
            let mut last = None;
            for attempt in 0..3 {
                if attempt > 0 {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
                match std::fs::remove_dir_all(&rules.folder) {
                    Ok(()) => return Ok(()),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                    Err(e) => last = Some(e),
                }
            }
            Err(ApiError::internal(format!(
                "the user folder: {}",
                last.map_or_else(String::new, |e| e.to_string())
            )))
        })
        .await
    }

    /// Give the workspace its library folder.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the collection cannot save the setting.
    pub async fn set_library_root(&self, root: &Path) -> Result<(), ApiError> {
        let root = root.to_path_buf();
        self.run(move |w| w.set_library_root(&root)).await
    }

    /// Set each app to "Connect Again" and end each grant, after the import
    /// of an account (ADR 0110 item 41, ADR 0262). The grant vaults go at
    /// the next sync.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the collection fails.
    pub async fn reset_apps_after_import(&self) -> Result<(), ApiError> {
        self.run(|w| {
            apps::reset_after_import(&w.collection, clock_now())?;
            w.sync_grant_vaults();
            Ok(())
        })
        .await
    }
}

pub(crate) fn lock_workspace(
    shared: &Arc<Mutex<Workspace>>,
) -> Result<MutexGuard<'_, Workspace>, ApiError> {
    shared
        .lock()
        .map_err(|_| ApiError::internal("the workspace lock is poisoned"))
}

/// The bytes that a storage check counts between two checks of a transfer
/// (ADR 0204 item 43).
pub(crate) const STORAGE_CHECK_BYTES: u64 = 8 * 1024 * 1024;

/// The rules of the server for one workspace (ADR 0204 items 43 and 46 and
/// 25). The desktop sets none.
#[derive(Debug, Clone)]
pub struct ServerRules {
    /// The most bytes that the user folder can hold.
    pub storage_limit: u64,
    /// The user folder. The storage limit counts the files in it.
    pub folder: PathBuf,
    /// The only library folder that the user can have.
    pub library_root: PathBuf,
    /// False for `--hold-assets off`: the server keeps an audio file or an
    /// image only until the write that sends it (ADR 0105 item 1).
    pub hold_assets: bool,
    /// The time before the vault locks when the user selected no time
    /// (ADR 0142 item 3).
    pub vault_idle: Duration,
    /// The longest time that the user can select (ADR 0142 item 3).
    pub vault_idle_max: Duration,
}

impl ServerRules {
    /// The bytes of the files in the user folder.
    #[must_use]
    pub fn used(&self) -> u64 {
        folder_bytes(&self.folder)
    }

    /// Give 507 `storage_full` when the user folder holds `limit` bytes or
    /// more.
    pub(crate) fn check_storage(&self) -> Result<(), ApiError> {
        if self.used() >= self.storage_limit {
            Err(storage_full())
        } else {
            Ok(())
        }
    }
}

/// The error of a user folder that is over its limit.
pub(crate) fn storage_full() -> ApiError {
    ApiError::new(
        StatusCode::INSUFFICIENT_STORAGE,
        "storage_full",
        text::message("error-storage-full", &[]),
    )
}

/// The sum of the sizes of the files under `root`. A link is not followed.
fn folder_bytes(root: &Path) -> u64 {
    let mut total = 0_u64;
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() {
                total = total.saturating_add(entry.metadata().map_or(0, |m| m.len()));
            }
        }
    }
    total
}

/// The state of the vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultState {
    /// No vault file exists. The first-run wizard makes one.
    Absent,
    /// The vault file exists and is closed.
    Locked,
    /// The vault is open in memory.
    Open,
}

/// A replacement for the address check of the write. Only a test sets it,
/// so that no test sends a request to the network.
#[derive(Clone)]
pub(crate) struct AddressChecker(pub(crate) Arc<dyn AddressCheck + Send + Sync>);

impl std::fmt::Debug for AddressChecker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AddressChecker")
    }
}

/// A replacement for the stream check of a change to `live` (ADR 0162).
/// Only a test sets it, so that no test sends a request to the network.
#[derive(Clone)]
pub(crate) struct StreamChecker(pub(crate) Arc<dyn StreamCheck + Send + Sync>);

impl std::fmt::Debug for StreamChecker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("StreamChecker")
    }
}

/// The reader of the public feeds that stage 1 of a write follows (ADR 0126
/// item 7). The real reader uses the policy `Public` in both shells. Only a
/// test replaces it, so that no test sends a request to the network.
#[derive(Clone)]
pub(crate) struct LinkReader(pub(crate) Arc<dyn FeedReader>);

impl std::fmt::Debug for LinkReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LinkReader")
    }
}

/// The reader of the files that the feed check reads (ADR 0174 items 14 and
/// 15). The real reader uses the policy `Public` in both shells. Only a test
/// replaces it, so that no test sends a request to the network.
#[derive(Clone)]
pub(crate) struct FileReader(pub(crate) Arc<dyn FileReads>);

impl std::fmt::Debug for FileReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FileReader")
    }
}

/// The reader of a new workspace. A test build reads nothing (ADR 0045).
fn default_file_reader() -> FileReader {
    #[cfg(test)]
    {
        FileReader(Arc::new(studio_core::feed_reads::ScriptedFileReads::empty()))
    }
    #[cfg(not(test))]
    {
        FileReader(Arc::new(studio_core::feed_reads::WebFileReads::public()))
    }
}

/// The reader of a new workspace. A test build reads nothing, so that no
/// test sends a request to the network (ADR 0045).
fn default_link_reader() -> LinkReader {
    #[cfg(test)]
    {
        LinkReader(Arc::new(studio_core::move_link::ScriptedReader::empty()))
    }
    #[cfg(not(test))]
    {
        LinkReader(Arc::new(studio_core::move_link::WebFeedReader::public()))
    }
}

/// The source of the time of a server for the build date (ADR 0127 item
/// 13). The real source uses the policy `Public` in both shells. Only a
/// test replaces it, so that no test sends a request to the network.
#[derive(Clone)]
pub(crate) struct ServerTimeSource(pub(crate) Arc<dyn ServerTime>);

impl std::fmt::Debug for ServerTimeSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ServerTimeSource")
    }
}

/// The source of a new workspace. A test build answers nothing (ADR 0045).
fn default_server_time() -> ServerTimeSource {
    #[cfg(test)]
    {
        ServerTimeSource(Arc::new(
            studio_core::checked_time::ScriptedServerTime::empty(),
        ))
    }
    #[cfg(not(test))]
    {
        ServerTimeSource(Arc::new(studio_core::checked_time::WebServerTime::public()))
    }
}

/// The URLs that a route asks for the time of a server, taken under the lock
/// of the workspace (ADR 0127 item 13). The route asks them with no lock.
pub(crate) struct TimeRequest {
    wanted: Vec<String>,
    purpose: TimePurpose,
    source: ServerTimeSource,
    keeper: Arc<Mutex<TimeKeeper>>,
    gate: Arc<Mutex<()>>,
    clock: Option<WallClock>,
}

/// The work that needs the time of a server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TimePurpose {
    /// Review asks each server one time in 10 minutes, also when the server
    /// gave no answer (ADR 0367 item 58).
    Review,
    /// The write of a connected app asks again after a failed request.
    GrantedWrite,
    /// The route dates no change. It uses the current answers and sends no
    /// request, so that the clock notice stays.
    Known,
}

impl TimeRequest {
    /// Ask each server with no current answer, and give the checked time.
    /// Gives `None` when no server has a current answer. This function holds
    /// no lock of the workspace. A second request waits for the first one and
    /// then uses its answers.
    pub(crate) fn ask(&self) -> Option<CheckedTime> {
        let refs: Vec<&str> = self.wanted.iter().map(String::as_str).collect();
        if self.purpose == TimePurpose::Known {
            return locked(&self.keeper).checked_for(refs, self.now());
        }
        let _one_at_a_time = locked(&self.gate);
        let missing = {
            let keeper = locked(&self.keeper);
            match self.purpose {
                TimePurpose::Review => keeper.not_asked(&refs, self.now()),
                TimePurpose::GrantedWrite | TimePurpose::Known => keeper.missing(&refs, self.now()),
            }
        };
        for url in missing {
            let answer = self.source.0.server_time(url);
            let now = self.now();
            let mut keeper = locked(&self.keeper);
            match answer {
                Some(seconds) => keeper.record(url, seconds, now),
                None => keeper.record_failure(url, now),
            }
        }
        locked(&self.keeper).checked_for(refs, self.now())
    }

    fn now(&self) -> i64 {
        i64::try_from(wall_seconds(self.clock.as_ref())).unwrap_or(i64::MAX)
    }
}

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn wall_seconds(clock: Option<&WallClock>) -> u64 {
    match clock {
        Some(clock) => (clock.0)(),
        None => std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    }
}

/// A change of the list of connected apps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppChange {
    /// The user added a waiting app.
    Added {
        /// The ID of the app.
        app_id: i64,
        /// The SHA-256 of its pairing code, as hexadecimal text.
        code_hash: String,
        /// The end of the code, in seconds since the Unix epoch.
        code_expires_at: i64,
    },
    /// An app paired with its public key.
    Paired {
        /// The ID of the app.
        app_id: i64,
        /// The public key, as 64 lowercase hexadecimal characters.
        pubkey: String,
    },
    /// The user removed an app.
    Removed {
        /// The ID of the app.
        app_id: i64,
    },
}

/// The client address of a request, as the shell knows it. The server puts
/// it into the request before the router of the user gets it (ADR 0110
/// item 18). The desktop does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientAddress(pub String);

/// The wall clock of the workspace, in seconds since the Unix epoch. It
/// gives the time for the signed requests of the apps. A test gives a clock
/// that it controls.
#[derive(Clone)]
pub struct WallClock(Arc<dyn Fn() -> u64 + Send + Sync>);

impl WallClock {
    /// Make a clock from a function.
    pub fn new(now: impl Fn() -> u64 + Send + Sync + 'static) -> Self {
        Self(Arc::new(now))
    }
}

impl std::fmt::Debug for WallClock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WallClock(..)")
    }
}

/// The clock of the workspace. It gives the time for the rule of the recent
/// unlock (ADR 0106 item 2). A test gives a clock that it controls.
#[derive(Clone)]
pub struct Clock(Arc<dyn Fn() -> Instant + Send + Sync>);

impl Clock {
    /// Make a clock from a function.
    pub fn new(now: impl Fn() -> Instant + Send + Sync + 'static) -> Self {
        Self(Arc::new(now))
    }

    fn now(&self) -> Instant {
        (self.0)()
    }
}

impl std::fmt::Debug for Clock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Clock(..)")
    }
}

/// How long an unlock counts as recent (ADR 0106 item 2).
pub(crate) const RECENT_UNLOCK: Duration = Duration::from_mins(5);

/// A function that the workspace calls after a change of the app list. The
/// server gives one. The desktop gives none (ADR 0058 item 16).
#[derive(Clone)]
pub struct AppHook(Arc<dyn Fn(&AppChange) + Send + Sync>);

impl AppHook {
    /// Make a hook from a function.
    pub fn new(hook: impl Fn(&AppChange) + Send + Sync + 'static) -> Self {
        Self(Arc::new(hook))
    }
}

impl std::fmt::Debug for AppHook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AppHook(..)")
    }
}

/// The sign-in identity of a server account. The manifest of an export
/// holds it (ADR 0262 item 6). The desktop has none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccountIdentity {
    /// The email address of the account.
    pub email: Option<String>,
    /// The Nostr public key of the account, as hexadecimal text.
    pub pubkey: Option<String>,
}

/// The collection and the vault in one data folder.
#[derive(Debug)]
pub struct Workspace {
    /// The data folder.
    pub(crate) data_dir: PathBuf,
    /// The sign-in identity of the account. Empty on the desktop.
    pub(crate) identity: AccountIdentity,
    /// The imports of an account that wait for a check or an open. Only the
    /// desktop uses it (ADR 0262 item 9).
    pub(crate) imports: Arc<crate::import::ImportStore>,
    vault_path: PathBuf,
    device_store: Option<Arc<dyn DeviceKeyStore>>,
    device_path: PathBuf,
    start_unlock_failed: bool,
    /// The folder of the grant vaults: `grants/` in the data folder
    /// (ADR 0058 item 1).
    grants_dir: PathBuf,
    pub(crate) collection: Collection,
    pub(crate) vault: Option<OpenVault>,
    pub(crate) web: Web,
    /// The client for the hub. The operator gives the hub address, so the
    /// client keeps the policy `Open` (ADR 0057).
    pub(crate) hub_web: Web,
    /// The rule for the addresses that a user gives (ADR 0057).
    pub(crate) net_policy: NetPolicy,
    /// The address check of the write. `None` means that the write uses
    /// `web`.
    pub(crate) address_check: Option<AddressChecker>,
    /// The stream check of a change to `live`. `None` means that the check
    /// uses `web` (ADR 0162).
    pub(crate) stream_check: Option<StreamChecker>,
    /// The reader of the public feeds of stage 1 (ADR 0126 item 7).
    pub(crate) link_reader: LinkReader,
    /// The reader of the files of the feed check (ADR 0174 item 15).
    pub(crate) file_reader: FileReader,
    /// The last network facts of the feed check for each feed, with the key
    /// of the base file that they belong to. The facts stay until the base
    /// file changes or Studio stops (ADR 0174 item 18).
    pub(crate) check_facts: HashMap<i64, (String, NetworkFacts)>,
    /// The differences between the servers and the computer clock, and the
    /// source that asks them (ADR 0127 item 13). The lock of the keeper is
    /// never held during a request.
    pub(crate) time_keeper: Arc<Mutex<TimeKeeper>>,
    /// Lets one time request run at a time.
    time_gate: Arc<Mutex<()>>,
    pub(crate) replacement_gate: Arc<Mutex<()>>,
    pub(crate) server_time: ServerTimeSource,
    pub(crate) index: MusicIndex,
    pub(crate) inbox: studio_core::inbox::Snapshot,
    pub(crate) inbox_error: Option<String>,
    /// The relays that give the relay list and the server list of a key
    /// (ADR 0048 item 3). A test sets the address of a test relay.
    pub(crate) lookup_relays: Vec<String>,
    /// The scheme of a NIP-05 request: `https`. A test sets `http`.
    pub(crate) nip05_scheme: &'static str,
    /// The scheme of a keysend lookup: `Some("https")`. `None` means that
    /// Studio sends no lookup (ADR 0207 item 36). A test sets `None` or
    /// `Some("http")`.
    pub(crate) keysend_scheme: Option<&'static str>,
    /// The feeds of the last discovery, by address, so that an import does
    /// not read them again.
    pub(crate) discovered: HashMap<String, Found>,
    /// The media tickets of the audio player (ADR 0062 item 29).
    pub(crate) tickets: crate::media::Tickets,
    /// The staging folder for the body of an upload, before its import
    /// (ADR 0026, ADR 0033 item 1). Task 021e removes the pending-file
    /// store: an import now writes directly into the release folder.
    pub(crate) incoming_dir: PathBuf,
    /// The folder that held the pending files before the library existed
    /// (ADR 0036 item 5). The library route passes this to
    /// `migrate::into_library`, at the first start with a library folder.
    /// A data folder with no such files has no such folder either, and
    /// the move then does nothing for it.
    pub(crate) imports_dir: PathBuf,
    /// The queue of downloads (ADR 0204 items 7 and 9). A route clones the
    /// `Arc` and then unlocks the workspace.
    pub(crate) downloads: Arc<DownloadQueue>,
    /// The hub that gets the announcements (ADR 0303 item 15).
    pub(crate) hub: String,
    /// The times of the announcement queue (ADR 0303 items 28 and 29).
    pub(crate) announce_timing: Timing,
    /// The worker of the announcement queue.
    pub(crate) announcer: Arc<Announcer>,
    /// The rules of the server. `None` on the desktop.
    pub(crate) rules: Option<ServerRules>,
    /// The function for the changes of the app list. `None` on the desktop.
    pub(crate) app_hook: Option<AppHook>,
    /// The public origin of the shell, without a path. The expected `u` tag
    /// of a signed app request and the pairing text start with it (ADR 0110
    /// items 6 and 12). The shell sets it. The desktop uses its loopback
    /// address.
    pub(crate) public_origin: Option<String>,
    /// A clock for the signed requests of the apps. `None` means the clock
    /// of the computer.
    pub(crate) wall_clock: Option<WallClock>,
    /// The time of the last use of a vault secret (ADR 0204 item 38).
    vault_used: Mutex<Instant>,
    /// The clock of the recent unlock (ADR 0106 item 2).
    clock: Clock,
    /// The time of the last unlock in the current vault window. A lock
    /// clears it (ADR 0106 item 1).
    unlocked_at: Option<Instant>,
    /// The NIP-46 signer of the user, or the wait for one (ADR 0056
    /// item 17). A route clones the `Arc` and then unlocks the workspace.
    pub(crate) signer: SignerSlot,
    /// The relays for a `nostrconnect://` address (ADR 0056 item 13).
    pub(crate) nip46_relays: Vec<String>,
    /// Counts the connections, so that a late answer of an old connection
    /// changes nothing.
    pub(crate) signer_generation: u64,
    /// The count of the writes and the uploads that run (ADR 0124 item 17).
    work: crate::work::Work,
    /// True when the remote file records wait for the vault unlock (task 126).
    remote_records_wait: AtomicBool,
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
struct ComputerDevice {
    device_id: Option<String>,
    #[serde(default)]
    unlock: bool,
}

/// Read and change a secret in the computer keyring.
pub trait DeviceKeyStore: Send + Sync + std::fmt::Debug {
    /// Read a secret by device ID.
    ///
    /// # Errors
    ///
    /// Gives the keyring error text when the read fails.
    fn get(&self, device_id: &str) -> Result<Option<DeviceSecret>, String>;
    /// Save a secret by device ID.
    ///
    /// # Errors
    ///
    /// Gives the keyring error text when the write fails.
    fn set(&self, device_id: &str, secret: &[u8]) -> Result<(), String>;
    /// Delete a secret by device ID.
    ///
    /// # Errors
    ///
    /// Gives the keyring error text when the delete fails.
    fn delete(&self, device_id: &str) -> Result<(), String>;
}

/// A zeroizing secret returned by a device key store.
pub type DeviceSecret = Zeroizing<Vec<u8>>;

/// The folder of the temporary area in the user folder (ADR 0122 item 9).
pub(crate) const TEMPORARY_FOLDER: &str = "temporary";

/// The time of the computer, in seconds since the Unix epoch.
fn clock_now() -> i64 {
    i64::try_from(crate::announcer::now()).unwrap_or(i64::MAX)
}

/// The default relays for a `nostrconnect://` address. relay.nsec.app is
/// not in the list: it accepts no connections since 2026-12-12.
pub const DEFAULT_NIP46_RELAYS: [&str; 2] = ["wss://nos.lol", "wss://relay.primal.net"];

/// What the workspace has for a NIP-46 signer.
#[derive(Debug, Default)]
pub(crate) enum SignerSlot {
    /// No signer.
    #[default]
    None,
    /// The signer has not answered the `nostrconnect://` address.
    Pending {
        /// Ends the wait for the signer.
        cancel: Arc<AtomicBool>,
        /// The connection that the wait belongs to.
        generation: u64,
    },
    /// The signer answered.
    Connected(Arc<RemoteSigner>),
    /// The last connection failed. The text is the error code.
    Failed(&'static str),
}

impl SignerSlot {
    /// Stop a pending wait. The slot is empty after the call.
    pub(crate) fn clear(&mut self) {
        if let Self::Pending { cancel, .. } = self {
            cancel.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        *self = Self::None;
    }
}

/// The hub of a new workspace (ADR 0303 item 15).
#[cfg(not(test))]
const NEW_HUB: &str = announce::DEFAULT_HUB;

/// The hub of a new workspace in a test build. Port 9 answers nothing, so
/// that no test sends an announcement to the real hub (ADR 0045).
#[cfg(test)]
const NEW_HUB: &str = "http://127.0.0.1:9/pubnotify";

/// Make a folder and its missing parents, and give the folder the mode 0700
/// on Unix (ADR 0104 item 2). An existing folder gets the mode too.
///
/// # Errors
///
/// Gives the error of the file system.
pub fn private_dir(path: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)?;
    #[cfg(unix)]
    std::fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    Ok(())
}

impl Workspace {
    /// Open the workspace in `data_dir`, and make the folder if necessary.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the folder or the collection cannot be opened.
    pub fn open(data_dir: &Path) -> Result<Self, ApiError> {
        private_dir(data_dir)
            .map_err(|e| ApiError::internal(format!("{}: {e}", data_dir.display())))?;
        let grants_dir = data_dir.join("grants");
        private_dir(&grants_dir)
            .map_err(|e| ApiError::internal(format!("{}: {e}", grants_dir.display())))?;
        // ADR 0104 item 2: repair the vault file of an older installation.
        #[cfg(unix)]
        match std::fs::set_permissions(
            data_dir.join("vault.json"),
            std::os::unix::fs::PermissionsExt::from_mode(0o600),
        ) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(ApiError::internal(format!("vault.json: {e}"))),
        }
        let collection = Collection::open(&data_dir.join("collection.sqlite"))?;
        // ADR 0110 item 3: a waiting app with an expired code goes out at
        // each start. The reads of the app list do not write.
        apps::purge_expired(&collection, clock_now())?;
        Ok(Self {
            data_dir: data_dir.to_path_buf(),
            identity: AccountIdentity::default(),
            imports: Arc::new(crate::import::ImportStore::new(
                data_dir.join("import-staging"),
            )),
            vault_path: data_dir.join("vault.json"),
            device_store: None,
            device_path: data_dir.join("device.json"),
            start_unlock_failed: false,
            grants_dir,
            collection,
            vault: None,
            web: Web::with_policy(&NetPolicy::Open),
            hub_web: Web::with_policy(&NetPolicy::Open),
            net_policy: NetPolicy::Open,
            address_check: None,
            stream_check: None,
            link_reader: default_link_reader(),
            file_reader: default_file_reader(),
            check_facts: HashMap::new(),
            inbox: studio_core::inbox::Snapshot::default(),
            inbox_error: None,
            time_keeper: Arc::new(Mutex::new(TimeKeeper::new())),
            time_gate: Arc::new(Mutex::new(())),
            replacement_gate: Arc::new(Mutex::new(())),
            server_time: default_server_time(),
            index: MusicIndex::new(Web::with_policy(&NetPolicy::Open), DEFAULT_API),
            lookup_relays: LOOKUP_RELAYS.iter().map(|r| (*r).to_owned()).collect(),
            nip05_scheme: "https",
            keysend_scheme: Some("https"),
            discovered: HashMap::new(),
            tickets: crate::media::Tickets::default(),
            incoming_dir: data_dir.join("incoming"),
            imports_dir: data_dir.join("imports"),
            downloads: DownloadQueue::new(),
            hub: NEW_HUB.to_owned(),
            announce_timing: Timing::DEFAULT,
            announcer: Announcer::new(),
            rules: None,
            app_hook: None,
            public_origin: None,
            wall_clock: None,
            vault_used: Mutex::new(Instant::now()),
            clock: Clock::new(Instant::now),
            unlocked_at: None,
            signer: SignerSlot::None,
            nip46_relays: DEFAULT_NIP46_RELAYS.map(str::to_owned).to_vec(),
            signer_generation: 0,
            work: crate::work::Work::new(),
            remote_records_wait: AtomicBool::new(false),
        })
    }

    /// Set the keyring used by the desktop shell.
    #[must_use]
    pub fn with_device_store(mut self, store: Arc<dyn DeviceKeyStore>) -> Self {
        self.device_store = Some(store);
        self
    }

    /// Set the folder of the computer setting and device ID.
    #[must_use]
    pub fn with_device_folder(mut self, folder: &Path) -> Self {
        self.device_path = folder.join("device.json");
        self
    }

    fn computer_device(&self) -> Result<ComputerDevice, ApiError> {
        match std::fs::read(&self.device_path) {
            Ok(bytes) => {
                serde_json::from_slice(&bytes).map_err(|e| ApiError::internal(e.to_string()))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(ComputerDevice::default()),
            Err(e) => Err(ApiError::internal(e.to_string())),
        }
    }

    fn save_computer_device(&self, device: &ComputerDevice) -> Result<(), ApiError> {
        let bytes = serde_json::to_vec(device).map_err(|e| ApiError::internal(e.to_string()))?;
        std::fs::write(&self.device_path, bytes).map_err(|e| ApiError::internal(e.to_string()))
    }

    /// Open the vault from the desktop keyring at application start.
    pub fn unlock_from_device_store(&mut self) {
        if !self.vault_path.exists() {
            return;
        }
        let expected = self.start_mode() == "device"
            || (!self.device_path.exists()
                && self.vault_file().is_ok_and(|f| f.device_id().is_some()));
        self.start_unlock_failed = self.unlock_device().is_err() && expected;
    }

    pub(crate) fn unlock_device(&mut self) -> Result<(), ApiError> {
        let wrong = || {
            ApiError::new(
                StatusCode::UNAUTHORIZED,
                "wrong_key",
                "the computer key does not open the vault",
            )
        };
        if self.rules.is_some() || self.device_store.is_none() {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                "route not found",
            ));
        }
        let file = self.vault_file()?;
        let mut device = self.computer_device()?;
        // An older installation has no computer setting yet.
        if !self.device_path.exists()
            && let Some(id) = file.device_id()
        {
            device.device_id = Some(id.to_owned());
            device.unlock = true;
        }
        if !device.unlock {
            // The computer asks for the passphrase, so the UI shows no
            // keyring notice (ADR 0340 item 7).
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "device_unlock_off",
                "this computer asks for the passphrase",
            ));
        }
        let id = device.device_id.as_deref().ok_or_else(wrong)?;
        if file.device_id() != Some(id) {
            return Err(wrong());
        }
        let secret = self
            .device_store
            .as_ref()
            .ok_or_else(wrong)?
            .get(id)
            .map_err(|_| wrong())?
            .ok_or_else(wrong)?;
        let secret: Zeroizing<[u8; 32]> =
            Zeroizing::new(secret.as_slice().try_into().map_err(|_| wrong())?);
        self.vault = Some(file.open_with_device_secret(&secret).map_err(|_| wrong())?);
        self.save_computer_device(&device)?;
        self.start_unlock_failed = false;
        self.touch_vault();
        self.sync_grant_vaults();
        Ok(())
    }

    fn sync_device_wrapper(&mut self) -> Result<(), ApiError> {
        if self.rules.is_some() || self.device_store.is_none() {
            return Ok(());
        }
        let device = self.computer_device()?;
        if device.unlock {
            // The vault is open already. A keyring failure only keeps the
            // question at the next start (ADR 0340 item 1).
            match self.enroll_device() {
                Err(error) if error.code() == "keyring_failed" => {}
                other => other?,
            }
        } else if self.device_path.exists()
            && let Some(id) = self
                .vault
                .as_mut()
                .and_then(OpenVault::remove_device_wrapper)
        {
            self.save_vault()?;
            if let Some(store) = &self.device_store {
                let _ = store.delete(&id);
            }
        }
        Ok(())
    }

    fn enroll_device(&mut self) -> Result<(), ApiError> {
        let mut device = self.computer_device()?;
        let vault = self.vault.as_ref().ok_or_else(ApiError::vault_locked)?;
        if device.unlock
            && device.device_id.as_deref().is_some()
            && vault.file().device_id() == device.device_id.as_deref()
        {
            return Ok(());
        }
        let store = self
            .device_store
            .as_ref()
            .ok_or_else(|| ApiError::internal("the keyring is not available"))?;
        let failed = |detail| {
            ApiError::new(
                StatusCode::BAD_GATEWAY,
                "keyring_failed",
                text::message("error-keyring", &[]),
            )
            .with_details(serde_json::json!({"detail": detail}))
        };
        let (id, secret) =
            if let Some(id) = device.device_id.as_deref() {
                let secret =
                    if let Some(secret) = store.get(id).map_err(failed)? {
                        Zeroizing::new(secret.as_slice().try_into().map_err(|_| {
                            failed("the computer key has the wrong length".to_owned())
                        })?)
                    } else {
                        let (_, secret) = OpenVault::device_credentials()?;
                        store.set(id, secret.as_slice()).map_err(failed)?;
                        secret
                    };
                (id.to_owned(), secret)
            } else {
                let (id, secret) = OpenVault::device_credentials()?;
                store.set(&id, secret.as_slice()).map_err(failed)?;
                (id, secret)
            };
        let replaced = self
            .vault
            .as_mut()
            .ok_or_else(ApiError::vault_locked)?
            .set_device_wrapper(&id, &secret)?;
        self.save_vault()?;
        device.device_id = Some(id.clone());
        device.unlock = true;
        self.save_computer_device(&device)?;
        if let Some(old) = replaced
            && old != id
        {
            let _ = store.delete(&old);
        }
        Ok(())
    }

    /// The count of the work that runs. The clone shares the count, and
    /// reading it needs no lock of the workspace.
    #[must_use]
    pub fn work(&self) -> crate::work::Work {
        self.work.clone()
    }

    /// Use the rules of the server: no local folder host, one library
    /// folder and a storage limit (ADR 0204 items 43, 46 and 47).
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the collection cannot keep the mode of
    /// ADR 0105.
    pub fn with_server_rules(mut self, rules: ServerRules) -> Result<Self, ApiError> {
        let asset_rules = (!rules.hold_assets).then(|| studio_core::collection::AssetRules {
            incoming: self.incoming_dir.clone(),
        });
        let now = i64::try_from(crate::announcer::now()).unwrap_or(i64::MAX);
        self.collection.set_asset_rules(asset_rules, now)?;
        // The temporary area is a folder in the user folder (ADR 0122 item
        // 9). It is made here, so that an imported area has its folder too.
        private_dir(&self.data_dir.join(TEMPORARY_FOLDER))
            .map_err(|e| ApiError::internal(format!("{TEMPORARY_FOLDER}: {e}")))?;
        self.rules = Some(rules);
        Ok(self)
    }

    /// The folder of the temporary area: `temporary/` in the user folder
    /// of a server (ADR 0122 item 9). The desktop has none.
    pub(crate) fn temporary_root(&self) -> Option<PathBuf> {
        self.rules
            .as_ref()
            .map(|_| self.data_dir.join(TEMPORARY_FOLDER))
    }

    /// Give the workspace the sign-in identity of its account, for the
    /// manifest of an export (ADR 0262 item 6).
    #[must_use]
    pub fn with_identity(mut self, identity: AccountIdentity) -> Self {
        self.identity = identity;
        self
    }

    /// True when the workspace holds assets: the desktop, and a server with
    /// `--hold-assets on` (ADR 0105 items 1 and 2).
    #[must_use]
    pub fn holds_assets(&self) -> bool {
        self.rules.as_ref().is_none_or(|rules| rules.hold_assets)
    }

    /// Call `hook` after each add and each removal of a connected app
    /// (ADR 0058 item 16).
    #[must_use]
    pub fn with_app_hook(mut self, hook: AppHook) -> Self {
        self.app_hook = Some(hook);
        self
    }

    /// Set the public origin of the shell: the scheme, the host and the port,
    /// with no path (ADR 0110 items 6 and 12).
    #[must_use]
    pub fn with_public_origin(mut self, origin: &str) -> Self {
        self.public_origin = Some(origin.trim_end_matches('/').to_owned());
        self
    }

    /// Use `clock` for the time of the signed requests of the apps. A test
    /// uses it to move the time of the server.
    #[must_use]
    pub fn with_wall_clock(mut self, clock: WallClock) -> Self {
        self.wall_clock = Some(clock);
        self
    }

    /// The time for the signed requests of the apps, in seconds since the
    /// Unix epoch.
    pub(crate) fn now_secs(&self) -> u64 {
        wall_seconds(self.wall_clock.as_ref())
    }

    /// The servers to ask for the time before a route dates a change, and
    /// their source (ADR 0127 item 13). `feed_url` is the URL of the draft.
    /// A server with a current difference is not asked again.
    pub(crate) fn time_request(
        &self,
        feed_url: Option<String>,
        purpose: TimePurpose,
    ) -> TimeRequest {
        let mut wanted = vec![self.index.base_url().to_owned()];
        wanted.extend(feed_url);
        TimeRequest {
            wanted,
            purpose,
            source: self.server_time.clone(),
            keeper: Arc::clone(&self.time_keeper),
            gate: Arc::clone(&self.time_gate),
            clock: self.wall_clock.clone(),
        }
    }

    /// Use `clock` for the rule of the recent unlock (ADR 0106 item 2).
    #[must_use]
    pub fn with_clock(mut self, clock: Clock) -> Self {
        self.clock = clock;
        self
    }

    /// Record an unlock of the vault now (ADR 0106 item 1).
    fn mark_unlocked(&mut self) {
        self.unlocked_at = Some(self.clock.now());
    }

    /// Give 401 `unlock_required` when the last unlock is older than 5
    /// minutes, or when the vault is not open (ADR 0106 item 2).
    pub(crate) fn require_recent_unlock(&self) -> Result<(), ApiError> {
        self.check_recent_unlock(false)
    }

    fn check_recent_unlock(&self, explicit: bool) -> Result<(), ApiError> {
        self.require_open_vault()?;
        if !explicit && self.rules.is_none() && self.device_store.is_some() {
            let device = self.computer_device()?;
            if device.unlock
                && device.device_id.is_some()
                && self.vault.as_ref().and_then(|v| v.file().device_id())
                    == device.device_id.as_deref()
            {
                return Ok(());
            }
        }
        match self.unlocked_at {
            Some(at) if self.clock.now().saturating_duration_since(at) < RECENT_UNLOCK => Ok(()),
            _ => Err(ApiError::unlock_required()),
        }
    }

    /// Tell the hook about a change of the app list.
    pub(crate) fn app_changed(&self, change: &AppChange) {
        if let Some(hook) = &self.app_hook {
            (hook.0)(change);
        }
    }

    /// The time of the last use of a vault secret. Only a test reads it.
    #[cfg(test)]
    pub(crate) fn vault_last_used(&self) -> Instant {
        *self
            .vault_used
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Record that a secret of the vault is in use now.
    pub(crate) fn touch_vault(&self) {
        *self
            .vault_used
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Instant::now();
    }

    /// The times that this shell offers, in minutes (ADR 0142 items 2 and 3).
    /// 0 is "Never", and only the desktop has it.
    pub(crate) fn lock_choices(&self) -> Vec<u64> {
        let Some(rules) = &self.rules else {
            return std::iter::once(0).chain(LOCK_CHOICES).collect();
        };
        let longest = rules.vault_idle_max.as_secs() / 60;
        let mut choices: Vec<u64> = LOCK_CHOICES.into_iter().filter(|m| *m <= longest).collect();
        let start = (rules.vault_idle.as_secs() / 60).max(1);
        if !choices.contains(&start) {
            choices.push(start);
            choices.sort_unstable();
        }
        choices
    }

    pub(crate) fn start_choices(&self) -> Vec<&'static str> {
        if self.rules.is_none() && self.device_store.is_some() {
            vec!["ask", "device"]
        } else {
            Vec::new()
        }
    }

    pub(crate) fn start_mode(&self) -> &'static str {
        if self.rules.is_none()
            && self.device_store.is_some()
            && self.computer_device().is_ok_and(|d| d.unlock)
        {
            "device"
        } else {
            "ask"
        }
    }

    pub(crate) fn set_start_mode(&mut self, mode: &str) -> Result<Option<String>, ApiError> {
        if mode == self.start_mode() {
            return Ok(None);
        }
        if !self.start_choices().contains(&mode) {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "invalid_config",
                text::message("error-start-choice", &[]),
            ));
        }
        self.check_recent_unlock(true)?;
        if mode == "device" {
            self.enroll_device()?;
            Ok(None)
        } else {
            let mut device = self.computer_device()?;
            let removed = self
                .vault
                .as_mut()
                .ok_or_else(ApiError::vault_locked)?
                .remove_device_wrapper();
            self.save_vault()?;
            device.unlock = false;
            let id = device.device_id.take().or(removed);
            self.save_computer_device(&device)?;
            Ok(id.and_then(|id| {
                self.device_store
                    .as_ref()
                    .and_then(|store| store.delete(&id).err())
            }))
        }
    }

    /// The stored time, when this shell offers it. A time from a different
    /// shell, or above a new maximum, does not count (ADR 0142 item 4).
    fn selected_lock_minutes(&self) -> Option<u64> {
        let stored = self
            .collection
            .setting(LOCK_SETTING)
            .ok()
            .flatten()?
            .as_u64()?;
        self.lock_choices().contains(&stored).then_some(stored)
    }

    /// The selected time in minutes, or the start value of this shell.
    pub(crate) fn lock_minutes(&self) -> u64 {
        self.selected_lock_minutes().unwrap_or_else(|| {
            self.rules
                .as_ref()
                .map_or(0, |rules| (rules.vault_idle.as_secs() / 60).max(1))
        })
    }

    /// Keep the time. The caller gives a value of [`Self::lock_choices`].
    pub(crate) fn set_lock_minutes(
        &self,
        minutes: u64,
    ) -> Result<(), studio_core::collection::CollectionError> {
        self.collection
            .set_setting(LOCK_SETTING, &serde_json::json!(minutes))
    }

    /// The time with no use of a secret before the vault locks. `None` is "Never".
    pub(crate) fn lock_limit(&self) -> Option<Duration> {
        match self.selected_lock_minutes() {
            Some(0) => None,
            Some(minutes) => Some(Duration::from_secs(minutes * 60)),
            None => self.rules.as_ref().map(|rules| rules.vault_idle),
        }
    }

    /// Close the vault when the time of the setting is over.
    pub(crate) fn lock_if_due(&mut self) -> bool {
        self.lock_limit()
            .is_some_and(|limit| self.lock_if_idle(limit))
    }

    /// Close the vault when no secret has been in use for `limit`. Gives
    /// true when it closed the vault.
    fn lock_if_idle(&mut self, limit: Duration) -> bool {
        let used = *self
            .vault_used
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if self.vault.is_some() && used.elapsed() >= limit {
            self.lock();
            true
        } else {
            false
        }
    }

    /// Use a different musicindex API, such as a test server. The
    /// operator gives this address, so the client keeps the policy `Open`.
    #[must_use]
    pub fn with_musicindex(mut self, base: &str) -> Self {
        self.index = MusicIndex::new(Web::with_policy(&NetPolicy::Open), base);
        self
    }

    /// Use the network policy `policy` for each address that a user gives
    /// (ADR 0057). The feed client, the host connectors and the
    /// fingerprint route follow it. The musicindex client and the hub
    /// client keep `Open`.
    #[must_use]
    pub fn with_net_policy(mut self, policy: NetPolicy) -> Self {
        self.web = Web::with_policy(&policy);
        self.net_policy = policy;
        self
    }

    /// Make a media ticket valid for `lifetime`. A test uses this to make
    /// an expired ticket.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn with_ticket_lifetime(mut self, lifetime: Duration) -> Self {
        self.tickets = crate::media::Tickets::new(lifetime);
        self
    }

    /// Use these relays for a `nostrconnect://` address. Each relay goes
    /// through the network policy of the workspace.
    #[must_use]
    pub fn with_nip46_relays(mut self, relays: Vec<String>) -> Self {
        self.nip46_relays = relays;
        self
    }

    /// Use a different hub for the announcements, such as a test hub.
    #[must_use]
    pub fn with_hub(mut self, url: &str) -> Self {
        url.clone_into(&mut self.hub);
        self
    }

    /// Use other times for the announcement queue, such as short retry
    /// waits.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn with_announce_timing(mut self, timing: Timing) -> Self {
        self.announce_timing = timing;
        self
    }

    /// Use other lookup relays, such as test relays.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn with_lookup_relays(mut self, relays: Vec<String>) -> Self {
        self.lookup_relays = relays;
        self
    }

    /// Send the NIP-05 requests over `http`, so that a test server on
    /// loopback can answer them.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn with_plain_nip05(mut self) -> Self {
        self.nip05_scheme = "http";
        self
    }

    /// Set the scheme of the keysend lookups. `None` sends no lookup, so
    /// that a test sends no request outside the computer (ADR 0045).
    #[cfg(test)]
    #[must_use]
    pub(crate) fn with_keysend(mut self, scheme: Option<&'static str>) -> Self {
        self.keysend_scheme = scheme;
        self
    }

    /// Use a different address check for the write, such as a test double.
    #[cfg(any(test, feature = "testing"))]
    #[must_use]
    pub fn with_address_check(mut self, check: Arc<dyn AddressCheck + Send + Sync>) -> Self {
        self.address_check = Some(AddressChecker(check));
        self
    }

    /// Use a different stream check for a change to `live`, such as a test
    /// double (ADR 0162).
    #[cfg(any(test, feature = "testing"))]
    #[must_use]
    pub fn with_stream_check(mut self, check: Arc<dyn StreamCheck + Send + Sync>) -> Self {
        self.stream_check = Some(StreamChecker(check));
        self
    }

    /// The stream check that a request runs with no lock of the workspace:
    /// the test double, or a copy of the client `web` (ADR 0162).
    pub(crate) fn stream_checker(&self) -> Arc<dyn StreamCheck + Send + Sync> {
        match &self.stream_check {
            Some(check) => Arc::clone(&check.0),
            None => Arc::new(self.web.clone()),
        }
    }

    /// Use a different source of server time, such as a test double (ADR
    /// 0127 item 13).
    #[cfg(any(test, feature = "testing"))]
    #[must_use]
    pub fn with_server_time(mut self, source: Arc<dyn ServerTime>) -> Self {
        self.server_time = ServerTimeSource(source);
        self
    }

    /// Use a different reader for the links of a write, such as a test
    /// double (ADR 0126 item 7).
    #[cfg(any(test, feature = "testing"))]
    #[must_use]
    pub fn with_feed_reader(mut self, reader: Arc<dyn FeedReader>) -> Self {
        self.link_reader = LinkReader(reader);
        self
    }

    /// Use a different reader for the files of the feed check, such as a
    /// test double (ADR 0174 item 15).
    #[cfg(any(test, feature = "testing"))]
    #[must_use]
    pub fn with_file_reads(mut self, reader: Arc<dyn FileReads>) -> Self {
        self.file_reader = FileReader(reader);
        self
    }

    pub(crate) fn vault_state(&self) -> VaultState {
        if self.vault.is_some() {
            VaultState::Open
        } else if self.vault_path.exists() {
            VaultState::Locked
        } else {
            VaultState::Absent
        }
    }

    pub(crate) fn start_unlock_failed(&self) -> bool {
        self.start_unlock_failed
    }

    pub(crate) fn vault_file(&self) -> Result<VaultFile, ApiError> {
        if !self.vault_path.exists() {
            return Err(ApiError::vault_required());
        }
        Ok(VaultFile::load(&self.vault_path)?)
    }

    fn sign_in_vault_file(&self) -> Result<Option<VaultFile>, ApiError> {
        if self.vault_path.exists() {
            Ok(Some(self.vault_file()?))
        } else {
            Ok(self.vault.as_ref().map(|vault| vault.file().clone()))
        }
    }

    /// Write the vault to the disk. A vault with no wrapper stays in
    /// memory only, because no key could open the stored form.
    pub(crate) fn save_vault(&self) -> Result<(), ApiError> {
        if let Some(vault) = &self.vault
            && vault.file().has_wrapper()
        {
            vault.file().save(&self.vault_path)?;
        }
        Ok(())
    }

    /// Make the vault. With no passphrase, the vault has no wrapper and
    /// stays in memory only. Gives the recovery key when one was asked.
    /// The recovery key is in this one result only (ADR 0013).
    pub(crate) fn create_vault(
        &mut self,
        passphrase: Option<&str>,
        recovery_key: bool,
    ) -> Result<Option<String>, ApiError> {
        if self.vault_state() != VaultState::Absent {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "vault_exists",
                text::message("error-vault-exists", &[]),
            ));
        }
        let mut vault = match passphrase {
            Some(passphrase) => OpenVault::create(passphrase)?,
            None => OpenVault::create_with_no_wrapper()?,
        };
        let recovery = if recovery_key {
            Some(vault.add_recovery_key()?.as_str().to_owned())
        } else {
            None
        };
        self.vault = Some(vault);
        self.touch_vault();
        self.mark_unlocked();
        self.save_vault()?;
        Ok(recovery)
    }

    pub(crate) fn enable_created_device(
        &mut self,
        enabled: bool,
        language: Language,
    ) -> Result<Option<serde_json::Value>, ApiError> {
        if self.rules.is_some() || self.device_store.is_none() {
            return Ok(None);
        }
        if enabled {
            match self.enroll_device() {
                Ok(()) => Ok(None),
                Err(error) if error.code() == "keyring_failed" => {
                    // The vault exists, so the step is not "try again"
                    // (ADR 0340 item 1).
                    let mut warning = error.body(language);
                    warning["code"] = serde_json::json!("keyring_not_saved");
                    Ok(Some(warning))
                }
                Err(error) => Err(error),
            }
        } else {
            self.sync_device_wrapper()?;
            Ok(None)
        }
    }

    /// Keep the old vault file and make a new vault on the desktop.
    pub(crate) fn replace_vault(
        &mut self,
        passphrase: &str,
        recovery_key: bool,
    ) -> Result<Option<String>, ApiError> {
        if self.rules.is_some() {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                "route not found",
            ));
        }
        let stamp = studio_core::datetime::format_rfc3339(studio_core::datetime::Moment {
            seconds: clock_now(),
            offset_minutes: 0,
        })
        .replace("+00:00", "Z")
        .replace(['-', ':'], "");
        let backup = self
            .vault_path
            .with_file_name(format!("vault-lost-{stamp}.json"));
        let had_file = self.vault_path.exists();
        if had_file {
            if backup.exists() {
                return Err(ApiError::new(
                    StatusCode::CONFLICT,
                    "vault_backup_exists",
                    text::message("error-vault-backup-exists", &[]),
                ));
            }
            std::fs::rename(&self.vault_path, &backup)
                .map_err(|e| ApiError::internal(format!("the vault file could not move: {e}")))?;
        }
        let old = self.vault.take();
        let old_unlock = self.unlocked_at.take();
        match self.create_vault(Some(passphrase), recovery_key) {
            Ok(key) => Ok(key),
            Err(error) => {
                self.vault = old;
                self.unlocked_at = old_unlock;
                if had_file {
                    std::fs::rename(&backup, &self.vault_path).map_err(|e| {
                        ApiError::internal(format!("the vault file could not move: {e}"))
                    })?;
                }
                Err(error)
            }
        }
    }

    pub(crate) fn unlock_with_passphrase(&mut self, passphrase: &str) -> Result<(), ApiError> {
        let file = self.vault_file()?;
        self.vault = Some(file.open_with_passphrase(passphrase)?);
        self.start_unlock_failed = false;
        self.touch_vault();
        self.mark_unlocked();
        self.sync_device_wrapper()?;
        self.sync_grant_vaults();
        Ok(())
    }

    pub(crate) fn unlock_with_key(&mut self, key_base64: &str) -> Result<(), ApiError> {
        let file = self.vault_file()?;
        self.vault = Some(file.open_with_key(key_base64)?);
        self.start_unlock_failed = false;
        self.touch_vault();
        self.mark_unlocked();
        self.sync_device_wrapper()?;
        self.sync_grant_vaults();
        Ok(())
    }

    pub(crate) fn unlock_with_passkey(
        &mut self,
        credential_id: &str,
        prf_output: &[u8; 32],
    ) -> Result<(), ApiError> {
        let file = self.vault_file()?;
        self.vault = Some(file.open_with_passkey(credential_id, prf_output)?);
        self.start_unlock_failed = false;
        self.touch_vault();
        self.mark_unlocked();
        self.sync_device_wrapper()?;
        self.sync_grant_vaults();
        Ok(())
    }

    /// Give 423 or 404 when the vault is not open.
    pub(crate) fn require_open_vault(&self) -> Result<(), ApiError> {
        if self.vault.is_some() {
            return Ok(());
        }
        Err(match self.vault_state() {
            VaultState::Absent => ApiError::vault_required(),
            _ => ApiError::vault_locked(),
        })
    }

    pub(crate) fn unlock_with_recovery_key(&mut self, recovery_key: &str) -> Result<(), ApiError> {
        let file = self.vault_file()?;
        self.vault = Some(file.open_with_recovery_key(recovery_key)?);
        self.start_unlock_failed = false;
        self.touch_vault();
        self.mark_unlocked();
        self.sync_device_wrapper()?;
        self.sync_grant_vaults();
        Ok(())
    }

    /// The unlock methods of the vault, from the open vault or from its
    /// file. A vault that does not exist has none.
    pub(crate) fn vault_methods(&self) -> Result<Vec<studio_core::vault::VaultMethod>, ApiError> {
        if let Some(vault) = &self.vault {
            return Ok(vault.file().methods());
        }
        match self.vault_state() {
            VaultState::Absent => Ok(Vec::new()),
            _ => Ok(self.vault_file()?.methods()),
        }
    }

    /// Make a new recovery key, replace the older one and save the vault.
    /// The key is in the result only (ADR 0262 item 4). The last unlock
    /// must be recent (ADR 0106 item 2).
    pub(crate) fn new_recovery_key(&mut self) -> Result<Zeroizing<String>, ApiError> {
        self.require_recent_unlock()?;
        let vault = self
            .vault
            .as_mut()
            .ok_or_else(|| ApiError::internal("the vault closed"))?;
        let key = vault.add_recovery_key()?;
        self.touch_vault();
        self.save_vault()?;
        Ok(Zeroizing::new(key.as_str().to_owned()))
    }

    /// Replace the collection, the vault, the grant vaults and the library
    /// of the data folder with the unpacked files of an archive, and open
    /// the vault with `key` (ADR 0262 items 9 and 12). The desktop calls it
    /// for a collection with no feed. The library of the archive moves to
    /// `library` in the data folder, and that folder must be empty or absent.
    pub(crate) fn replace_account(&mut self, staged: &Path, key: &str) -> Result<(), ApiError> {
        let io = |what: &str, e: &std::io::Error| ApiError::internal(format!("{what}: {e}"));
        let library_from = staged.join("library");
        let library_to = self.data_dir.join("library");
        // The checks come before the first change.
        if library_from.is_dir() {
            match std::fs::read_dir(&library_to) {
                Ok(mut children) => {
                    if children.next().is_some() {
                        return Err(ApiError::new(
                            StatusCode::CONFLICT,
                            "library_not_empty",
                            "ADR 0262 item 9: the folder library in the data folder has files. Use a new data folder",
                        ));
                    }
                    std::fs::remove_dir(&library_to).map_err(|e| io("library", &e))?;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(io("library", &e)),
            }
        }
        self.collection
            .replace_from(&staged.join("collection.sqlite"))?;
        // ADR 0110 item 41: each app needs to connect again, and no grant
        // stays. The sync at the unlock removes the grant vaults.
        apps::reset_after_import(&self.collection, clock_now())?;
        self.vault = None;
        self.unlocked_at = None;
        std::fs::rename(staged.join("vault.json"), &self.vault_path)
            .map_err(|e| io("vault.json", &e))?;
        match std::fs::remove_dir_all(&self.grants_dir) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(io("grants", &e)),
        }
        if staged.join("grants").is_dir() {
            std::fs::rename(staged.join("grants"), &self.grants_dir)
                .map_err(|e| io("grants", &e))?;
        } else {
            private_dir(&self.grants_dir).map_err(|e| io("grants", &e))?;
        }
        if library_from.is_dir() {
            std::fs::rename(&library_from, &library_to).map_err(|e| io("library", &e))?;
        }
        self.discovered.clear();
        self.signer.clear();
        self.unlock_with_key(key)
    }

    /// Replace the passphrase of the open vault, and save the vault. The
    /// last unlock must be recent (ADR 0106 item 2).
    pub(crate) fn set_passphrase(&mut self, passphrase: &str) -> Result<(), ApiError> {
        self.check_recent_unlock(true)?;
        let vault = self
            .vault
            .as_mut()
            .ok_or_else(|| ApiError::internal("the vault closed"))?;
        vault.set_passphrase(passphrase)?;
        self.touch_vault();
        self.save_vault()
    }

    pub(crate) fn lock(&mut self) {
        self.vault = None;
        self.unlocked_at = None;
    }

    /// Give the workspace its library folder. A new account has no library
    /// folder yet, and the first start of the library does the move of
    /// the files (ADR 0036 item 1).
    pub(crate) fn set_library_root(&self, root: &Path) -> Result<(), ApiError> {
        let text = root
            .to_str()
            .ok_or_else(|| ApiError::internal("the library folder is not valid text"))?;
        let stored = self.collection.library_root_setting(Path::new(text));
        self.collection
            .set_setting("library_root", &json!(stored))?;
        Ok(())
    }

    /// The connector of each host, for the diff and the write
    /// (ADR 0036 item 6).
    ///
    /// A host that needs a secret while the vault is locked is left out
    /// of the set, and marked instead (ADR 0017). An operation that then
    /// needs that host gives `vault_locked`, through
    /// [`studio_core::inventory::InventoryErrorKind::VaultLocked`].
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the collection or a connector fails.
    pub(crate) fn hosts(&self) -> Result<Hosts, ApiError> {
        self.hosts_with(Signing::default())
    }

    /// The connector of one row, with the network policy of the workspace
    /// (ADR 0057).
    ///
    /// # Errors
    ///
    /// Gives the errors of `connector::from_row`.
    pub(crate) fn connector_of(
        &self,
        row: &studio_core::collection::ConnectorRow,
    ) -> Result<Box<dyn connector::Connector>, studio_core::connector::ConnectorError> {
        if row.secret_ref.is_some() && self.vault.is_some() {
            self.touch_vault();
        }
        let mut env = self.host_env();
        // The blob records give a Blossom host its list of files.
        env.blobs = self.collection.kept_blobs(row.id).map_err(|error| {
            studio_core::connector::ConnectorError::new(
                studio_core::connector::ConnectorErrorKind::Io,
                format!("Studio could not read the blob records of the file host: {error}"),
            )
        })?;
        env.public_reads = self.public_reads(row).map_err(|error| {
            studio_core::connector::ConnectorError::new(
                studio_core::connector::ConnectorErrorKind::Io,
                format!("Studio could not read the feeds of the file host: {error}"),
            )
        })?;
        connector::from_row_in(row, &env)
    }

    /// The folder of a `local` file host or of the temporary area, or `None`
    /// for each other kind.
    pub(crate) fn host_folder(
        &self,
        row: &studio_core::collection::ConnectorRow,
    ) -> Option<PathBuf> {
        if row.kind == connector::TEMPORARY_KIND {
            return self.temporary_root();
        }
        if row.kind != studio_core::connector::LocalFolder::KIND {
            return None;
        }
        let config: serde_json::Value = serde_json::from_str(&row.config).ok()?;
        config["root"].as_str().map(PathBuf::from)
    }

    /// The host environment of a connector of this workspace: the vault,
    /// the network policy (ADR 0057) and the folder of the temporary area
    /// (ADR 0122 item 9).
    pub(crate) fn host_env(&self) -> HostEnv<'_> {
        HostEnv {
            vault: self.vault.as_ref(),
            policy: self.net_policy.clone(),
            temporary_root: self.temporary_root(),
            ..HostEnv::default()
        }
    }

    /// Give the connector the public addresses of the feeds it reads.
    fn public_reads(
        &self,
        row: &studio_core::collection::ConnectorRow,
    ) -> Result<connector::PublicFeedReads, studio_core::collection::CollectionError> {
        let feeds = match row.kind.as_str() {
            connector::MANUAL_KIND => self
                .collection
                .feeds()?
                .into_iter()
                .filter(|feed| feed.connector_id == Some(row.id))
                .filter_map(|feed| {
                    Some(connector::PublicFeedRead {
                        path: feed.path?,
                        address: feed.public_url?,
                        guid: None,
                    })
                })
                .collect(),
            connector::TEMPORARY_KIND => {
                studio_core::address::temporary_first_copies(&self.collection, row)?
            }
            _ => return Ok(connector::PublicFeedReads::default()),
        };
        Ok(connector::PublicFeedReads {
            web: Some(self.web.clone()),
            feeds,
        })
    }

    /// The connector of each host, like [`Workspace::hosts`], with the
    /// events that the user signed for a write (ADR 0050 item 4).
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the collection or a connector fails.
    pub(crate) fn hosts_with(&self, signing: Signing) -> Result<Hosts, ApiError> {
        self.hosts_for(signing, true)
    }

    /// The connector of each host that needs no secret. A host with a secret
    /// is marked as locked, and the vault is not read or touched, so that
    /// the vault window does not change (ADR 0204 item 38). The sweep of
    /// ADR 0105 uses this.
    pub(crate) fn hosts_without_secrets(&self) -> Result<Hosts, ApiError> {
        self.hosts_for(Signing::default(), false)
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "each host gets its own copy of the signing"
    )]
    fn hosts_for(&self, signing: Signing, use_secrets: bool) -> Result<Hosts, ApiError> {
        let mut hosts = Hosts::new();
        for row in self.collection.connectors()? {
            if row.secret_ref.is_some() && (self.vault.is_none() || !use_secrets) {
                hosts.insert_locked(row.id);
                continue;
            }
            if row.secret_ref.is_some() && self.vault.is_some() {
                self.touch_vault();
            }
            let env = HostEnv {
                vault: self.vault.as_ref(),
                blobs: self.collection.kept_blobs(row.id)?,
                signing: signing.clone(),
                policy: self.net_policy.clone(),
                temporary_root: self.temporary_root(),
                public_reads: self.public_reads(&row)?,
            };
            match connector::from_row_in(&row, &env) {
                Ok(made) => hosts.insert(row.id, made),
                Err(error) if error.kind() == connector::ConnectorErrorKind::HostKeyMissing => {
                    hosts.insert_missing_key(row.id, error);
                }
                Err(error) => return Err(error.into()),
            }
        }
        Ok(hosts)
    }

    /// The connector of each host for a granted write (ADR 0058 item 11).
    /// The connectors get their secrets from `vault`, which is the grant
    /// vault. This function never reads the user vault, also when it is
    /// open. A host whose secret `vault` does not hold is marked as locked.
    ///
    /// # Errors
    ///
    /// Gives an [`ApiError`] when the collection or a connector fails.
    pub(crate) fn hosts_with_grant_vault(
        &self,
        vault: Option<&OpenVault>,
        signing: &Signing,
        connector_id: studio_core::collection::ConnectorId,
    ) -> Result<Hosts, ApiError> {
        let mut hosts = Hosts::new();
        for row in [self.collection.connector(connector_id)?] {
            if let Some(secret_ref) = row.secret_ref.as_deref() {
                let held = vault.is_some_and(|v| matches!(v.get(secret_ref), Ok(Some(_))));
                if !held {
                    hosts.insert_locked(row.id);
                    continue;
                }
            }
            let env = HostEnv {
                vault,
                blobs: self.collection.kept_blobs(row.id)?,
                signing: signing.clone(),
                policy: self.net_policy.clone(),
                temporary_root: self.temporary_root(),
                public_reads: self.public_reads(&row)?,
            };
            hosts.insert(row.id, connector::from_row_in(&row, &env)?);
        }
        Ok(hosts)
    }

    /// The secret IDs of a grant: the `secret_ref` of the connector of the
    /// feed XML. A host with no secret gives an empty list (ADR 0058
    /// item 2).
    fn grant_secret_ids(&self, feed_id: FeedId) -> Result<Vec<String>, ApiError> {
        let Some(connector_id) = self.collection.feed(feed_id)?.connector_id else {
            return Ok(Vec::new());
        };
        Ok(self
            .collection
            .connector(connector_id)?
            .secret_ref
            .into_iter()
            .collect())
    }

    /// True when the host of the feed XML of the grant needs a secret, so
    /// the grant has a grant vault file (ADR 0058 item 2).
    pub(crate) fn grant_needs_vault(&self, show: &FeedGrant) -> Result<bool, ApiError> {
        Ok(!self.grant_secret_ids(show.feed_id)?.is_empty())
    }

    /// The file of the grant vault of a grant.
    pub(crate) fn grant_vault_path(&self, grant_id: i64) -> PathBuf {
        self.grant_path(grant_id)
    }

    fn grant_path(&self, grant_id: i64) -> PathBuf {
        self.grants_dir.join(format!("{grant_id}.json"))
    }

    /// Open the grant vault with the key from the signed request.
    /// The user vault is not read.
    ///
    /// # Errors
    /// Gives `grant_key_stale` for a missing or wrong key and `grant_vault_incomplete` for a missing secret or file.
    pub(crate) fn open_grant_vault(
        &self,
        show: &FeedGrant,
        key: &str,
    ) -> Result<Option<OpenVault>, ApiError> {
        // ADR 0364 item 41: each granted write sends the key, also for a host
        // with no secret.
        if key.is_empty() {
            return Err(ApiError::grant_key_stale());
        }
        let secret_ids = self.grant_secret_ids(show.feed_id)?;
        if secret_ids.is_empty() {
            return Ok(None);
        }
        let file = VaultFile::load(&self.grant_path(show.id))
            .map_err(|_| ApiError::grant_vault_incomplete())?;
        let vault =
            grant_vault::open_with_key(file, key).map_err(|_| ApiError::grant_key_stale())?;
        for id in &secret_ids {
            if !matches!(vault.get(id), Ok(Some(_))) {
                return Err(ApiError::grant_vault_incomplete());
            }
        }
        Ok(Some(vault))
    }

    /// Keep the grant vaults current (ADR 0328 items 11 to 14).
    /// An open user vault repairs missing secrets and changed XML hosts.
    /// Other writes keep the grant vault key.
    /// Errors go to the log, and the next grant still runs.
    pub(crate) fn sync_grant_vaults(&mut self) {
        let apps = match apps::apps(&self.collection) {
            Ok(apps) => apps,
            Err(error) => {
                eprintln!("studio: the grant vaults cannot read the apps: {error}");
                return;
            }
        };
        let open = match grant::open_grants(&self.collection) {
            Ok(open) => open,
            Err(error) => {
                eprintln!("studio: the grant vaults cannot read the grants: {error}");
                return;
            }
        };
        let now = crate::announcer::now();
        let shows: Vec<FeedGrant> = open
            .into_iter()
            .filter(|show| !self.grant_is_over(show, now))
            .collect();
        let keep: BTreeSet<i64> = shows.iter().map(|show| show.id).collect();
        self.remove_stale_grant_vaults(&keep);
        for show in &shows {
            if let Err(message) = self.sync_one_grant(show, &apps) {
                eprintln!(
                    "studio: the grant vault of grant {} failed: {message}",
                    show.id
                );
            }
        }
    }

    /// Make the grant vault before an approval succeeds.
    pub(crate) fn prepare_feed_grant(&mut self, grant: &FeedGrant) -> Result<(), ApiError> {
        if self.grant_needs_vault(grant)? {
            self.require_open_vault()?;
        }
        let apps = apps::apps(&self.collection)?;
        self.sync_one_grant(grant, &apps)
            .map_err(|_| ApiError::grant_vault_incomplete())
    }

    /// True when the grant is over for certain. The check reads the feed XML
    /// in the release folder, so that it needs no host and no secret. When
    /// the function cannot tell, it gives `false`, and the grant stays.
    fn grant_is_over(&self, grant: &FeedGrant, _now: u64) -> bool {
        grant.ended_at.is_some() || self.collection.feed(grant.feed_id).is_err()
    }

    /// Remove each grant vault file and each user vault record of a grant
    /// that is not in `keep`. The record goes only while the user vault is
    /// open.
    fn remove_stale_grant_vaults(&mut self, keep: &BTreeSet<i64>) {
        if let Ok(entries) = std::fs::read_dir(&self.grants_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let stale = match name.strip_suffix(".json") {
                    Some(id) => id.parse::<i64>().map_or(true, |id| !keep.contains(&id)),
                    // A temporary file of an interrupted save.
                    None => name.ends_with(".json.tmp"),
                };
                if stale && let Err(error) = std::fs::remove_file(entry.path()) {
                    eprintln!("studio: a grant vault file cannot be removed: {error}");
                }
            }
        }
        let Some(vault) = self.vault.as_mut() else {
            return;
        };
        let stale: Vec<String> = vault
            .ids()
            .filter(|id| {
                id.strip_prefix(GRANT_RECORD_PREFIX).is_some_and(|n| {
                    n.split('/')
                        .next()
                        .and_then(|n| n.parse::<i64>().ok())
                        .is_none_or(|n| !keep.contains(&n))
                })
            })
            .map(str::to_owned)
            .collect();
        if stale.is_empty() {
            return;
        }
        for id in &stale {
            vault.remove(id);
        }
        if let Err(error) = self.save_vault() {
            eprintln!("studio: the vault cannot be saved after a grant ended: {error:?}");
        }
    }

    /// The steps of [`Workspace::sync_grant_vaults`] for one active grant.
    fn sync_one_grant(
        &mut self,
        show: &FeedGrant,
        apps: &[apps::ConnectedApp],
    ) -> Result<(), String> {
        let secret_ids = self.grant_secret_ids(show.feed_id).map_err(|e| e.code())?;
        let path = self.grant_path(show.id);
        let record = format!("{GRANT_RECORD_PREFIX}{}", show.id);
        // A grant vault has only the wrapper of the app that the grant names
        // (ADR 0110 item 20).
        let app = apps
            .iter()
            .find(|app| app.id == show.app_id && app.state == apps::AppState::Active);
        if secret_ids.is_empty() {
            // A host with no secret needs no grant vault.
            let _ = std::fs::remove_file(&path);
            if let Some(vault) = self.vault.as_mut()
                && vault.remove(&record)
            {
                self.save_vault().map_err(|e| e.code())?;
            }
            return Ok(());
        }
        // The key of the grant vault, while the user vault is open.
        let key: Option<Zeroizing<String>> = match &self.vault {
            Some(vault) => vault
                .get(&record)
                .map_err(|e| e.to_string())?
                .and_then(|bytes| String::from_utf8(bytes.to_vec()).ok())
                .map(Zeroizing::new),
            None => None,
        };
        let mut file = VaultFile::load(&path).ok();
        if self.vault.is_some() {
            let usable = match (&file, &key) {
                (Some(file), Some(key)) => file.clone().open_with_key(key).is_ok(),
                _ => false,
            };
            let same_secrets = match (&file, &key, &self.vault) {
                (Some(file), Some(key), Some(user)) => file.clone().open_with_key(key).is_ok_and(|grant| {
                    grant.ids().collect::<BTreeSet<_>>() == secret_ids.iter().map(String::as_str).collect::<BTreeSet<_>>()
                    && secret_ids.iter().all(|id| matches!((grant.get(id), user.get(id)), (Ok(Some(a)), Ok(Some(b))) if a == b))
                }),
                _ => false,
            };
            let host = self
                .collection
                .feed(show.feed_id)
                .map_err(|e| e.to_string())?
                .connector_id;
            let host_record = format!("{record}/host");
            let current_host = host.map(|id| id.0.to_string()).unwrap_or_default();
            let same_host = self
                .vault
                .as_ref()
                .and_then(|v| v.get(&host_record).ok().flatten())
                .is_some_and(|bytes| bytes.as_slice() == current_host.as_bytes());
            if !usable || !same_secrets || !same_host {
                let app = app.ok_or("the app of the grant is not active")?;
                self.make_grant_vault(&secret_ids, app, &path, &record)?;
                if let Some(vault) = self.vault.as_mut() {
                    vault
                        .put(&host_record, current_host.as_bytes())
                        .map_err(|e| e.to_string())?;
                }
                self.save_vault().map_err(|e| e.code())?;
                return Ok(());
            }
        }
        let Some(file) = file.as_mut() else {
            return Ok(());
        };
        let mut changed = false;
        for id in file.app_ids() {
            if Some(id) != app.map(|app| app.id) {
                changed |= grant_vault::remove_wrapper(file, id);
            }
        }
        if let (Some(key), Some(app)) = (&key, app)
            && file.app_wrapper(app.id).is_none()
        {
            grant_vault::add_wrapper(file, key, app).map_err(|e| e.to_string())?;
            changed = true;
        }
        if changed {
            file.save(&path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Make the grant vault of a grant from the open user vault, and keep
    /// its key in the user vault.
    fn make_grant_vault(
        &mut self,
        secret_ids: &[String],
        app: &apps::ConnectedApp,
        path: &Path,
        record: &str,
    ) -> Result<(), String> {
        let vault = self
            .vault
            .as_mut()
            .ok_or_else(|| "the user vault is closed".to_owned())?;
        let ids: Vec<&str> = secret_ids.iter().map(String::as_str).collect();
        let (file, key) = grant_vault::make(vault, &ids, app).map_err(|e| e.to_string())?;
        // The key goes into the user vault first. A file that this key does
        // not open is made again at the next sync.
        vault
            .put(record, key.as_bytes())
            .map_err(|e| e.to_string())?;
        self.save_vault().map_err(|e| e.code())?;
        private_dir(&self.grants_dir).map_err(|e| e.to_string())?;
        file.save(path).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// The library folder, from the `library_root` setting (ADR 0036
    /// item 1).
    ///
    /// # Errors
    ///
    /// Gives 409 `no_library` when the setting is absent, or an
    /// [`ApiError`] when the collection fails or Studio cannot open the
    /// folder.
    pub(crate) fn library(&self) -> Result<Library, ApiError> {
        let root = self.collection.library_root()?.ok_or_else(|| {
            ApiError::new(
                StatusCode::CONFLICT,
                "no_library",
                text::message("error-library-unset", &[]),
            )
        })?;
        Library::open(root).map_err(|error| ApiError::internal(error.to_string()))
    }

    /// Keep the remote file records of one feed current, with `feed` as
    /// the hosted feed (ADR 0204 item 3). A feed with no release folder
    /// has no records.
    ///
    /// The function first merges the library records that are one file
    /// (ADR 0179 items 3 and 4).
    ///
    /// An error goes into the log and does not stop the caller. The
    /// function never writes to a host.
    pub(crate) fn record_remote_files(&self, id: FeedId, feed: &Feed) {
        self.record_remote_files_with(id, feed, || self.hosts());
    }

    /// Like [`Workspace::record_remote_files`], with the hosts that `hosts`
    /// makes. A granted write gives the hosts of its grant vault.
    pub(crate) fn record_remote_files_with(
        &self,
        id: FeedId,
        feed: &Feed,
        hosts: impl FnOnce() -> Result<Hosts, ApiError>,
    ) {
        let result = (|| -> Result<(), String> {
            let row = self.collection.feed(id).map_err(|e| e.to_string())?;
            if row.folder.is_none() {
                return Ok(());
            }
            // A feed with a done delete has no file on a host. Its media
            // files stay as they are (ADR 0261 item 29).
            if self
                .collection
                .feed_host_delete(id)
                .map_err(|e| e.to_string())?
                .is_some()
            {
                return Ok(());
            }
            // A failed merge does not stop the remote records.
            if let Err(message) = self.merge_duplicate_files(id) {
                eprintln!(
                    "studio: the merge of the duplicate records of feed {} failed: {message}",
                    id.0
                );
            }
            let hosts = hosts().map_err(|e| format!("{e:?}"))?;
            remote::record_remote_files(&self.collection, &hosts, id, feed)
                .map_err(|e| e.to_string())?;
            Ok(())
        })();
        if let Err(message) = result {
            eprintln!(
                "studio: the remote file records of feed {} failed: {message}",
                id.0
            );
        }
    }

    /// Merge the library records of one feed that are one file (ADR 0179
    /// items 3 and 4). Studio with no library folder yet has nothing to
    /// merge.
    fn merge_duplicate_files(&self, id: FeedId) -> Result<(), String> {
        let Ok(library) = self.library() else {
            return Ok(());
        };
        folder_scan::merge_duplicates(&self.collection, &library, id)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Keep the remote file records of each feed with a release folder
    /// current. Each feed gives its hosted feed from the feed XML in its
    /// release folder (ADR 0204 item 3). The function does nothing when
    /// Studio has no library folder yet.
    ///
    /// An error for one feed goes into the log, and the other feeds still
    /// run.
    pub fn record_all_remote_files(&self) {
        if self.vault_state() == VaultState::Locked {
            self.remote_records_wait.store(true, Ordering::SeqCst);
            eprintln!("studio: the remote file records wait for the vault unlock");
            return;
        }
        let Ok(library) = self.library() else {
            return;
        };
        let feeds = match self.collection.feeds() {
            Ok(feeds) => feeds,
            Err(error) => {
                eprintln!("studio: the list of feeds failed: {error}");
                return;
            }
        };
        for row in feeds {
            if row.folder.is_none() {
                continue;
            }
            match library_feed(&library, &row) {
                Ok(feed) => self.record_remote_files(row.id, &feed),
                Err(message) => {
                    eprintln!("studio: feed {}: {message}", row.id.0);
                }
            }
        }
    }

    /// Clear the wait of the remote file records, and give its old value.
    pub(crate) fn take_remote_records_wait(&self) -> bool {
        self.remote_records_wait.swap(false, Ordering::SeqCst)
    }

    /// Queue each incomplete download again (ADR 0363 item 76).
    /// The workers start when the router is ready.
    ///
    /// An error goes into the log and does not stop the caller.
    pub fn resume_downloads(&self) {
        if !self.holds_assets() {
            return;
        }
        let rows = match self.collection.downloads() {
            Ok(rows) => rows,
            Err(error) => {
                eprintln!("studio: the list of downloads failed: {error}");
                return;
            }
        };
        for row in rows {
            match self.collection.library_file(row.library_file_id) {
                Ok(file) if !file.local => {
                    if row.state == "failed"
                        && let Err(error) = self.collection.queue_download(file.id)
                    {
                        eprintln!(
                            "studio: download {} could not return to the queue: {error}",
                            file.id.0
                        );
                        continue;
                    }
                    self.downloads.add(file.id, file.feed_id, file.size);
                }
                Ok(_) => {
                    let _ = self.collection.remove_download(row.library_file_id);
                }
                Err(error) => eprintln!(
                    "studio: download of library file {} failed to resume: {error}",
                    row.library_file_id.0
                ),
            }
        }
    }

    /// Prepare the announcement queue at the start (ADR 0303 item 32). An
    /// interrupted announcement waits again, and a waiting announcement
    /// older than the maximum age fails. The worker starts when the router
    /// is ready, and it then sends each due announcement.
    ///
    /// An error goes into the log and does not stop the caller.
    pub fn resume_announcements(&self) {
        if let Err(error) = announce::expire(
            &self.collection,
            &self.announce_timing,
            crate::announcer::now(),
        ) {
            eprintln!("studio: the announcement queue failed to resume: {error}");
        }
        self.announcer.wake();
    }
}

/// The hosted feed of a feed row, from the feed XML in its release folder
/// (ADR 0036 item 3).
///
/// The feed XML has the name of the last part of the feed path or of the
/// feed address.
///
/// # Errors
///
/// Gives a message when the feed has no release folder, the folder has no
/// feed XML, or the XML is not a feed.
pub(crate) fn library_feed(
    library: &Library,
    row: &studio_core::collection::FeedRow,
) -> Result<Feed, String> {
    let folder = row
        .folder
        .as_deref()
        .ok_or_else(|| "the feed has no release folder".to_owned())?;
    let names = [row.path.as_deref(), row.public_url.as_deref()];
    let bytes = names
        .into_iter()
        .flatten()
        .map(|name| name.rsplit_once('/').map_or(name, |(_, last)| last))
        .find_map(|name| std::fs::read(library.path(folder, name)).ok())
        .ok_or_else(|| "the release folder has no feed XML".to_owned())?;
    let doc = Document::parse_bytes(&bytes).map_err(|e| e.to_string())?;
    Feed::read(&doc).map_err(|e| format!("the feed XML is not a feed: {e}"))
}

/// The hosted feed of a row from its release folder, or else the bytes of
/// its last write in the collection (ADR 0234 item 7). A feed made in Studio
/// has no release folder. Gives `None` when the feed has neither.
pub(crate) fn library_feed_or_written(
    collection: &studio_core::collection::Collection,
    library: Option<&Library>,
    row: &studio_core::collection::FeedRow,
) -> Option<Feed> {
    library
        .and_then(|library| library_feed(library, row).ok())
        .or_else(|| studio_core::pipeline::written_copy(collection, None, row))
}

/// Start the thread that keeps the grant vaults current at the start and
/// each hour (ADR 0058 item 10). The thread holds a weak link, and it ends
/// when the workspace is gone.
pub(crate) fn spawn_grant_sync(shared: &Arc<Mutex<Workspace>>) {
    let weak = Arc::downgrade(shared);
    std::thread::spawn(move || {
        loop {
            let Some(shared) = weak.upgrade() else {
                return;
            };
            if let Ok(mut w) = lock_workspace(&shared) {
                w.sync_grant_vaults();
            }
            drop(shared);
            std::thread::sleep(GRANT_SYNC_INTERVAL);
        }
    });
}
