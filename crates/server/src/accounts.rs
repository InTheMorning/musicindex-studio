//! The database `server.sqlite`: accounts, sessions and invite codes
//! (ADR 0204 item 28). It holds no feed data, no secret, no session token
//! and no invite code. It keeps the SHA-256 of each token and code.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

/// The schema migrations. Migration `n` takes the schema from version `n`
/// to version `n + 1`.
const MIGRATIONS: &[&str] = &[
    "
    CREATE TABLE accounts (
        id INTEGER PRIMARY KEY,
        folder TEXT NOT NULL UNIQUE,
        created_at INTEGER NOT NULL
    );
    CREATE TABLE account_emails (
        account_id INTEGER NOT NULL UNIQUE REFERENCES accounts(id) ON DELETE CASCADE,
        email TEXT NOT NULL UNIQUE
    );
    CREATE TABLE sessions (
        token_hash TEXT PRIMARY KEY,
        account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        created_at INTEGER NOT NULL,
        last_seen INTEGER NOT NULL
    );
    CREATE TABLE invites (
        code_hash TEXT PRIMARY KEY,
        created_at INTEGER NOT NULL,
        used_at INTEGER
    );
",
    "
    CREATE TABLE challenges (
        challenge TEXT PRIMARY KEY,
        expires_at INTEGER NOT NULL
    );
    CREATE TABLE account_nostr (
        account_id INTEGER NOT NULL UNIQUE REFERENCES accounts(id) ON DELETE CASCADE,
        pubkey TEXT NOT NULL UNIQUE
    );
",
    "
    ALTER TABLE sessions ADD COLUMN restricted INTEGER NOT NULL DEFAULT 0;
",
    "
    CREATE TABLE account_passkeys (
        credential_id TEXT PRIMARY KEY,
        account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        public_key BLOB NOT NULL,
        counter INTEGER NOT NULL,
        prf_salt TEXT NOT NULL,
        name TEXT NOT NULL,
        created_at INTEGER NOT NULL
    );
    CREATE TABLE passkey_pending (
        challenge TEXT PRIMARY KEY,
        assertion_challenge TEXT NOT NULL,
        account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        expires_at INTEGER NOT NULL
    );
    ALTER TABLE accounts ADD COLUMN user_handle BLOB;
",
    // The index of the app tokens (ADR 0058 item 16). The key is the hash
    // of the token, never the token.
    "
    CREATE TABLE app_tokens (
        token_hash TEXT PRIMARY KEY,
        account_id INTEGER NOT NULL,
        app_id INTEGER NOT NULL
    );
",
    // An account that came from an import shows a notice until the user
    // adds a passkey or closes it (ADR 0262 item 14).
    "
    CREATE TABLE import_notices (
        account_id INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
        created_at INTEGER NOT NULL
    );
",
    // A user folder that an account deletion could not remove. The server
    // tries again at each start (task 072c item 3).
    "
    CREATE TABLE leftover_folders (
        folder TEXT PRIMARY KEY,
        created_at INTEGER NOT NULL
    );
",
    // The index of the apps (ADR 0110 item 39): the public key of each
    // active app, and the SHA-256 of each pairing code that Studio knows.
    // The index of the token hashes goes out (ADR 0110 item 37). An app
    // row with the app ID 0 is a claim of a pairing request that waits for
    // the answer of the workspace.
    "
    DROP TABLE app_tokens;
    CREATE TABLE app_keys (
        pubkey TEXT PRIMARY KEY,
        account_id INTEGER NOT NULL,
        app_id INTEGER NOT NULL
    );
    CREATE TABLE app_codes (
        code_hash TEXT PRIMARY KEY,
        account_id INTEGER NOT NULL,
        app_id INTEGER NOT NULL,
        expires_at INTEGER NOT NULL
    );
",
];

/// The schema migrations, for a test of a migration.
#[cfg(test)]
pub fn migrations_for_test() -> &'static [&'static str] {
    MIGRATIONS
}

/// A challenge is valid for this many seconds (ADR 0056 item 5).
pub const CHALLENGE_SECONDS: i64 = 300;
/// The most challenges that the database keeps. A call with more gets
/// no new challenge until old ones expire.
const MAX_CHALLENGES: i64 = 20_000;

/// Give `bytes` as lowercase hexadecimal.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, b| {
        let _ = write!(text, "{b:02x}");
        text
    })
}

/// The SHA-256 of `text` as hexadecimal.
pub fn sha256_hex(text: &str) -> String {
    hex(&Sha256::digest(text.as_bytes()))
}

/// `count` random bytes as hexadecimal.
///
/// # Errors
///
/// Gives a message when the random source is not available.
pub fn random_hex(count: usize) -> Result<String, String> {
    let mut bytes = vec![0_u8; count];
    getrandom::fill(&mut bytes).map_err(|_| "the random source is not available".to_owned())?;
    Ok(hex(&bytes))
}

/// The seconds since the Unix epoch.
pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// Why a sign-up failed.
#[derive(Debug, PartialEq, Eq)]
pub enum SignUpError {
    /// The mode needs an invite code, and the code is missing or used.
    InviteRequired,
    /// Another account has the email address or the public key.
    EmailInUse,
    /// The database failed.
    Database(String),
}

impl From<rusqlite::Error> for SignUpError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error.to_string())
    }
}

/// A passkey row. It holds no secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasskeyRow {
    /// The credential ID as base64url.
    pub credential_id: String,
    /// The account of the passkey.
    pub account_id: i64,
    /// The public key as SPKI.
    pub public_key: Vec<u8>,
    /// The last signature counter.
    pub counter: u32,
    /// The PRF salt as base64url.
    pub prf_salt: String,
    /// The name that the user gave.
    pub name: String,
    /// The time of the registration.
    pub created_at: i64,
}

/// Two challenges that one registration of a passkey uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasskeyChallenges {
    /// The challenge of the registration, as hexadecimal.
    pub challenge: String,
    /// The challenge of the assertion after it, as hexadecimal.
    pub assertion_challenge: String,
    /// The end time of both.
    pub expires_at: i64,
}

/// The most registrations that one account can have in progress.
const MAX_PENDING_PER_ACCOUNT: i64 = 5;

fn passkey_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<PasskeyRow> {
    Ok(PasskeyRow {
        credential_id: r.get(0)?,
        account_id: r.get(1)?,
        public_key: r.get(2)?,
        counter: u32::try_from(r.get::<_, i64>(3)?).unwrap_or(u32::MAX),
        prf_salt: r.get(4)?,
        name: r.get(5)?,
        created_at: r.get(6)?,
    })
}

const PASSKEY_COLUMNS: &str =
    "credential_id, account_id, public_key, counter, prf_salt, name, created_at";

/// A session row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionRow {
    /// The account of the session.
    pub account_id: i64,
    /// The time of the sign-in.
    pub created_at: i64,
    /// The time of the last request that the server counted.
    pub last_seen: i64,
    /// True for a session from a recovery sign-in that can only add a new
    /// sign-in method (ADR 0056 item 3).
    pub restricted: bool,
}

/// The database of the server.
#[derive(Debug)]
pub struct Accounts {
    db: Mutex<Connection>,
}

impl Accounts {
    /// Open `<data>/server.sqlite`, and make or migrate its schema.
    ///
    /// # Errors
    ///
    /// Gives a message when the file cannot be opened or has a newer
    /// schema.
    pub fn open(data_dir: &Path) -> Result<Self, String> {
        // ADR 0104 item 2: only the owner can read the data folder.
        for folder in [data_dir.to_path_buf(), data_dir.join("users")] {
            studio_api::private_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
        let db = Connection::open(data_dir.join("server.sqlite")).map_err(|e| e.to_string())?;
        Self::prepare(db)
    }

    /// Open a database in memory, for tests.
    ///
    /// # Errors
    ///
    /// Gives a message when SQLite fails.
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, String> {
        Self::prepare(Connection::open_in_memory().map_err(|e| e.to_string())?)
    }

    fn prepare(mut db: Connection) -> Result<Self, String> {
        db.pragma_update(None, "foreign_keys", true)
            .map_err(|e| e.to_string())?;
        let current: i64 = db
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .map_err(|e| e.to_string())?;
        let known = i64::try_from(MIGRATIONS.len()).unwrap_or(i64::MAX);
        if current > known {
            return Err(format!(
                "server.sqlite has schema version {current}, and this server knows only {known}"
            ));
        }
        let start = usize::try_from(current).map_err(|_| "the schema version is negative")?;
        for (index, migration) in MIGRATIONS.iter().enumerate().skip(start) {
            let tx = db.transaction().map_err(|e| e.to_string())?;
            tx.execute_batch(migration).map_err(|e| e.to_string())?;
            tx.pragma_update(
                None,
                "user_version",
                i64::try_from(index + 1).unwrap_or(i64::MAX),
            )
            .map_err(|e| e.to_string())?;
            tx.commit().map_err(|e| e.to_string())?;
        }
        Ok(Self { db: Mutex::new(db) })
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        // A poisoned lock only means that another thread failed. The
        // connection is still usable.
        self.db
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Make a single-use invite code. The database keeps its SHA-256 only.
    ///
    /// # Errors
    ///
    /// Gives a message when the random source or the database fails.
    pub fn create_invite(&self) -> Result<String, String> {
        let code = random_hex(16)?;
        self.db()
            .execute(
                "INSERT INTO invites (code_hash, created_at) VALUES (?1, ?2)",
                params![sha256_hex(&code), now()],
            )
            .map_err(|e| e.to_string())?;
        Ok(code)
    }

    /// Make an account in one database step. With `invite`, the step
    /// checks that the code is unused and marks it used. Gives the ID of
    /// the account.
    ///
    /// # Errors
    ///
    /// Gives [`SignUpError`] when the invite is missing or used, when the
    /// email address is in use, or when the database fails.
    pub fn sign_up(
        &self,
        invite: Option<&str>,
        email: &str,
        folder: &str,
    ) -> Result<i64, SignUpError> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let time = now();
        if let Some(code) = invite {
            let used = tx.execute(
                "UPDATE invites SET used_at = ?2 WHERE code_hash = ?1 AND used_at IS NULL",
                params![sha256_hex(code), time],
            )?;
            if used == 0 {
                return Err(SignUpError::InviteRequired);
            }
        }
        let taken: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM account_emails WHERE email = ?1)",
            [email],
            |r| r.get(0),
        )?;
        if taken {
            // The step ends here, so the invite stays unused.
            return Err(SignUpError::EmailInUse);
        }
        tx.execute(
            "INSERT INTO accounts (folder, created_at) VALUES (?1, ?2)",
            params![folder, time],
        )?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO account_emails (account_id, email) VALUES (?1, ?2)",
            params![id, email],
        )?;
        tx.commit()?;
        Ok(id)
    }

    /// True when `code` is an invite code that nobody used.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn invite_unused(&self, code: &str) -> Result<bool, String> {
        self.db()
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM invites WHERE code_hash = ?1 AND used_at IS NULL)",
                [sha256_hex(code)],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())
    }

    /// Record that an account came from an import (ADR 0262 item 14).
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn add_import_notice(&self, account_id: i64) -> Result<(), String> {
        self.db()
            .execute(
                "INSERT OR REPLACE INTO import_notices (account_id, created_at) VALUES (?1, ?2)",
                params![account_id, now()],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// True when the account came from an import and the user has neither
    /// added a passkey nor closed the notice.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn has_import_notice(&self, account_id: i64) -> Result<bool, String> {
        self.db()
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM import_notices WHERE account_id = ?1)",
                [account_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())
    }

    /// Close the notice of an import. Gives true when there was one.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn clear_import_notice(&self, account_id: i64) -> Result<bool, String> {
        self.db()
            .execute(
                "DELETE FROM import_notices WHERE account_id = ?1",
                [account_id],
            )
            .map(|n| n > 0)
            .map_err(|e| e.to_string())
    }

    /// Make a challenge, and give it with its end time. The call removes
    /// the challenges that expired. Gives `None` when the table is full.
    ///
    /// # Errors
    ///
    /// Gives a message when the random source or the database fails.
    pub fn create_challenge(&self) -> Result<Option<(String, i64)>, String> {
        let challenge = random_hex(32)?;
        let time = now();
        let db = self.db();
        db.execute("DELETE FROM challenges WHERE expires_at <= ?1", [time])
            .map_err(|e| e.to_string())?;
        let count: i64 = db
            .query_row("SELECT COUNT(*) FROM challenges", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if count >= MAX_CHALLENGES {
            return Ok(None);
        }
        let expires_at = time + CHALLENGE_SECONDS;
        db.execute(
            "INSERT INTO challenges (challenge, expires_at) VALUES (?1, ?2)",
            params![challenge, expires_at],
        )
        .map_err(|e| e.to_string())?;
        Ok(Some((challenge, expires_at)))
    }

    /// Remove a challenge in one statement. Gives true when the challenge
    /// existed and had not expired. Two calls with one challenge give
    /// true one time only.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn take_challenge(&self, challenge: &str) -> Result<bool, String> {
        let expires_at: Option<i64> = self
            .db()
            .query_row(
                "DELETE FROM challenges WHERE challenge = ?1 RETURNING expires_at",
                [challenge],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        Ok(expires_at.is_some_and(|end| end > now()))
    }

    /// Remove the email address of an account, for tests of the last method.
    #[cfg(test)]
    pub fn delete_email(&self, account_id: i64) {
        self.db()
            .execute(
                "DELETE FROM account_emails WHERE account_id = ?1",
                [account_id],
            )
            .unwrap();
    }

    /// Keep a challenge with a chosen end time, for tests.
    #[cfg(test)]
    pub fn insert_challenge(&self, challenge: &str, expires_at: i64) {
        self.db()
            .execute(
                "INSERT INTO challenges (challenge, expires_at) VALUES (?1, ?2)",
                params![challenge, expires_at],
            )
            .unwrap();
    }

    /// Make an account for a Nostr public key (hexadecimal). The rules of
    /// [`Accounts::sign_up`] apply to the invite code.
    ///
    /// # Errors
    ///
    /// Gives [`SignUpError`] when the invite is missing or used, when the
    /// key has an account, or when the database fails.
    pub fn sign_up_nostr(
        &self,
        invite: Option<&str>,
        pubkey: &str,
        folder: &str,
    ) -> Result<i64, SignUpError> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let time = now();
        if let Some(code) = invite {
            let used = tx.execute(
                "UPDATE invites SET used_at = ?2 WHERE code_hash = ?1 AND used_at IS NULL",
                params![sha256_hex(code), time],
            )?;
            if used == 0 {
                return Err(SignUpError::InviteRequired);
            }
        }
        let taken: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM account_nostr WHERE pubkey = ?1)",
            [pubkey],
            |r| r.get(0),
        )?;
        if taken {
            return Err(SignUpError::EmailInUse);
        }
        tx.execute(
            "INSERT INTO accounts (folder, created_at) VALUES (?1, ?2)",
            params![folder, time],
        )?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO account_nostr (account_id, pubkey) VALUES (?1, ?2)",
            params![id, pubkey],
        )?;
        tx.commit()?;
        Ok(id)
    }

    /// The account ID and the folder of a Nostr public key.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn account_by_pubkey(&self, pubkey: &str) -> Result<Option<(i64, String)>, String> {
        self.db()
            .query_row(
                "SELECT a.id, a.folder FROM accounts a
                 JOIN account_nostr n ON n.account_id = a.id WHERE n.pubkey = ?1",
                [pubkey],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// The Nostr public key of an account.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn pubkey_of(&self, account_id: i64) -> Result<Option<String>, String> {
        self.db()
            .query_row(
                "SELECT pubkey FROM account_nostr WHERE account_id = ?1",
                [account_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// The 16 random bytes that name the account to a passkey manager. The
    /// call makes them at the first use.
    ///
    /// # Errors
    ///
    /// Gives a message when the random source or the database fails.
    pub fn user_handle(&self, account_id: i64) -> Result<Vec<u8>, String> {
        let mut fresh = [0_u8; 16];
        getrandom::fill(&mut fresh).map_err(|_| "the random source is not available".to_owned())?;
        let db = self.db();
        db.execute(
            "UPDATE accounts SET user_handle = ?2 WHERE id = ?1 AND user_handle IS NULL",
            params![account_id, fresh.as_slice()],
        )
        .map_err(|e| e.to_string())?;
        db.query_row(
            "SELECT user_handle FROM accounts WHERE id = ?1",
            [account_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())
    }

    /// Make the two challenges of a passkey registration. The call removes
    /// the registrations that expired, and the oldest registrations of the
    /// account when it has too many. Gives `None` when the table is full.
    ///
    /// # Errors
    ///
    /// Gives a message when the random source or the database fails.
    pub fn create_passkey_challenges(
        &self,
        account_id: i64,
    ) -> Result<Option<PasskeyChallenges>, String> {
        let challenge = random_hex(32)?;
        let assertion_challenge = random_hex(32)?;
        let time = now();
        let db = self.db();
        db.execute("DELETE FROM passkey_pending WHERE expires_at <= ?1", [time])
            .map_err(|e| e.to_string())?;
        let total: i64 = db
            .query_row("SELECT COUNT(*) FROM passkey_pending", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if total >= MAX_CHALLENGES {
            return Ok(None);
        }
        db.execute(
            "DELETE FROM passkey_pending WHERE account_id = ?1 AND challenge NOT IN
             (SELECT challenge FROM passkey_pending WHERE account_id = ?1
              ORDER BY expires_at DESC LIMIT ?2)",
            params![account_id, MAX_PENDING_PER_ACCOUNT - 1],
        )
        .map_err(|e| e.to_string())?;
        let expires_at = time + CHALLENGE_SECONDS;
        db.execute(
            "INSERT INTO passkey_pending (challenge, assertion_challenge, account_id, expires_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![challenge, assertion_challenge, account_id, expires_at],
        )
        .map_err(|e| e.to_string())?;
        Ok(Some(PasskeyChallenges {
            challenge,
            assertion_challenge,
            expires_at,
        }))
    }

    /// Remove the registration with this challenge in one statement. Gives
    /// the challenges when the registration belongs to the account and has
    /// not expired. Two calls give them one time only.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn take_passkey_challenges(
        &self,
        account_id: i64,
        challenge: &str,
    ) -> Result<Option<PasskeyChallenges>, String> {
        let row: Option<(String, i64)> = self
            .db()
            .query_row(
                "DELETE FROM passkey_pending WHERE challenge = ?1 AND account_id = ?2
                 RETURNING assertion_challenge, expires_at",
                params![challenge, account_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        Ok(row
            .filter(|(_, end)| *end > now())
            .map(|(assertion_challenge, expires_at)| PasskeyChallenges {
                challenge: challenge.to_owned(),
                assertion_challenge,
                expires_at,
            }))
    }

    /// Keep a passkey. Gives false when another row has the credential ID.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn add_passkey(&self, row: &PasskeyRow) -> Result<bool, String> {
        let added = self
            .db()
            .execute(
                "INSERT OR IGNORE INTO account_passkeys
                 (credential_id, account_id, public_key, counter, prf_salt, name, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    row.credential_id,
                    row.account_id,
                    row.public_key,
                    i64::from(row.counter),
                    row.prf_salt,
                    row.name,
                    row.created_at
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(added == 1)
    }

    /// The passkey with this credential ID.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn passkey(&self, credential_id: &str) -> Result<Option<PasskeyRow>, String> {
        self.db()
            .query_row(
                &format!("SELECT {PASSKEY_COLUMNS} FROM account_passkeys WHERE credential_id = ?1"),
                [credential_id],
                passkey_from_row,
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// The passkeys of an account, the oldest first.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn passkeys_of(&self, account_id: i64) -> Result<Vec<PasskeyRow>, String> {
        let db = self.db();
        let mut statement = db
            .prepare(&format!(
                "SELECT {PASSKEY_COLUMNS} FROM account_passkeys WHERE account_id = ?1
                 ORDER BY created_at, credential_id"
            ))
            .map_err(|e| e.to_string())?;
        statement
            .query_map([account_id], passkey_from_row)
            .and_then(Iterator::collect)
            .map_err(|e| e.to_string())
    }

    /// Keep the new counter of a passkey. The step succeeds only when the
    /// stored counter is still `old`, so two assertions cannot both win.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn update_passkey_counter(
        &self,
        credential_id: &str,
        old: u32,
        new: u32,
    ) -> Result<bool, String> {
        self.db()
            .execute(
                "UPDATE account_passkeys SET counter = ?3
                 WHERE credential_id = ?1 AND counter = ?2",
                params![credential_id, i64::from(old), i64::from(new)],
            )
            .map(|changed| changed == 1)
            .map_err(|e| e.to_string())
    }

    /// Remove a passkey of an account. Gives true when it existed.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn delete_passkey(&self, account_id: i64, credential_id: &str) -> Result<bool, String> {
        self.db()
            .execute(
                "DELETE FROM account_passkeys WHERE credential_id = ?1 AND account_id = ?2",
                params![credential_id, account_id],
            )
            .map(|changed| changed == 1)
            .map_err(|e| e.to_string())
    }

    /// The number of sign-in methods of an account: the email address with
    /// its passphrase, the Nostr key and each passkey. The recovery key does
    /// not count (ADR 0056 item 3).
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn method_count(&self, account_id: i64) -> Result<i64, String> {
        self.db()
            .query_row(
                "SELECT (SELECT COUNT(*) FROM account_emails WHERE account_id = ?1)
                      + (SELECT COUNT(*) FROM account_nostr WHERE account_id = ?1)
                      + (SELECT COUNT(*) FROM account_passkeys WHERE account_id = ?1)",
                [account_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())
    }

    /// Remove an account that the server could not finish, and give its
    /// invite code back.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn undo_sign_up(&self, account_id: i64, invite: Option<&str>) -> Result<(), String> {
        let db = self.db();
        db.execute("DELETE FROM accounts WHERE id = ?1", [account_id])
            .map_err(|e| e.to_string())?;
        if let Some(code) = invite {
            db.execute(
                "UPDATE invites SET used_at = NULL WHERE code_hash = ?1",
                [sha256_hex(code)],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// The account ID and the folder of an email address.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn account_by_email(&self, email: &str) -> Result<Option<(i64, String)>, String> {
        self.db()
            .query_row(
                "SELECT a.id, a.folder FROM accounts a
                 JOIN account_emails e ON e.account_id = a.id WHERE e.email = ?1",
                [email],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// The email address of an account.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn email_of(&self, account_id: i64) -> Result<Option<String>, String> {
        self.db()
            .query_row(
                "SELECT email FROM account_emails WHERE account_id = ?1",
                [account_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// The ID and the folder of each account.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn folders(&self) -> Result<Vec<(i64, String)>, String> {
        let db = self.db();
        let mut statement = db
            .prepare("SELECT id, folder FROM accounts ORDER BY id")
            .map_err(|e| e.to_string())?;
        statement
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .and_then(Iterator::collect)
            .map_err(|e| e.to_string())
    }

    /// The folder of an account.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn folder_of(&self, account_id: i64) -> Result<Option<String>, String> {
        self.db()
            .query_row(
                "SELECT folder FROM accounts WHERE id = ?1",
                [account_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// Keep a session. The caller gives the SHA-256 of the token.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn create_session(
        &self,
        token_hash: &str,
        account_id: i64,
        restricted: bool,
    ) -> Result<(), String> {
        let time = now();
        self.db()
            .execute(
                "INSERT INTO sessions (token_hash, account_id, created_at, last_seen, restricted)
                 VALUES (?1, ?2, ?3, ?3, ?4)",
                params![token_hash, account_id, time, restricted],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Remove the limit of a session.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn lift_restriction(&self, token_hash: &str) -> Result<(), String> {
        self.db()
            .execute(
                "UPDATE sessions SET restricted = 0 WHERE token_hash = ?1",
                [token_hash],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// The session row of a token hash.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn session(&self, token_hash: &str) -> Result<Option<SessionRow>, String> {
        self.db()
            .query_row(
                "SELECT account_id, created_at, last_seen, restricted FROM sessions
                 WHERE token_hash = ?1",
                [token_hash],
                |r| {
                    Ok(SessionRow {
                        account_id: r.get(0)?,
                        created_at: r.get(1)?,
                        last_seen: r.get(2)?,
                        restricted: r.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// Set `last_seen` to `time` when the old value is at least `gap`
    /// seconds older.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn touch_session(&self, token_hash: &str, time: i64, gap: i64) -> Result<(), String> {
        self.db()
            .execute(
                "UPDATE sessions SET last_seen = ?2 WHERE token_hash = ?1 AND last_seen <= ?3",
                params![token_hash, time, time - gap],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// True when the account has a session that is not over. A session is
    /// over after `idle` seconds with no request, or `total` seconds in all.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn has_session(&self, account_id: i64, idle: i64, total: i64) -> Result<bool, String> {
        let now = now();
        self.db()
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM sessions
                 WHERE account_id = ?1 AND last_seen >= ?2 AND created_at >= ?3)",
                params![account_id, now - idle, now - total],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())
    }

    /// Remove each session that is over (see [`Accounts::has_session`]).
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn delete_expired_sessions(&self, idle: i64, total: i64) -> Result<(), String> {
        let now = now();
        self.db()
            .execute(
                "DELETE FROM sessions WHERE last_seen < ?1 OR created_at < ?2",
                params![now - idle, now - total],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Remove an account with its sessions and its email address in one
    /// step (ADR 0204 item 31).
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn delete_account(&self, account_id: i64) -> Result<(), String> {
        let mut db = self.db();
        let tx = db.transaction().map_err(|e| e.to_string())?;
        for sql in [
            "DELETE FROM sessions WHERE account_id = ?1",
            "DELETE FROM account_emails WHERE account_id = ?1",
            "DELETE FROM account_nostr WHERE account_id = ?1",
            "DELETE FROM account_passkeys WHERE account_id = ?1",
            "DELETE FROM passkey_pending WHERE account_id = ?1",
            "DELETE FROM app_keys WHERE account_id = ?1",
            "DELETE FROM app_codes WHERE account_id = ?1",
            "DELETE FROM accounts WHERE id = ?1",
        ] {
            tx.execute(sql, [account_id]).map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    /// Record a user folder that stays on the disk after an account
    /// deletion. The server removes it at the next start.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn add_leftover_folder(&self, folder: &str) -> Result<(), String> {
        self.db()
            .execute(
                "INSERT OR IGNORE INTO leftover_folders (folder, created_at) VALUES (?1, ?2)",
                params![folder, now()],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// The recorded folders that stay on the disk.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn leftover_folders(&self) -> Result<Vec<String>, String> {
        let db = self.db();
        let mut statement = db
            .prepare("SELECT folder FROM leftover_folders ORDER BY folder")
            .map_err(|e| e.to_string())?;
        statement
            .query_map([], |r| r.get(0))
            .and_then(Iterator::collect)
            .map_err(|e| e.to_string())
    }

    /// Try again to remove each recorded folder in `users_dir`. A removed
    /// folder goes out of the record. A folder that stays gives one log
    /// line. The function gives the number of folders that stay.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn remove_leftover_folders(&self, users_dir: &Path) -> Result<usize, String> {
        let mut left = 0;
        for folder in self.leftover_folders()? {
            match std::fs::remove_dir_all(users_dir.join(&folder)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    eprintln!("studio-server: the user folder {folder} is still not removed: {e}");
                    left += 1;
                    continue;
                }
            }
            self.db()
                .execute("DELETE FROM leftover_folders WHERE folder = ?1", [&folder])
                .map_err(|e| e.to_string())?;
        }
        Ok(left)
    }

    /// The account and the app ID of the public key of an active app.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn app_key_account(&self, pubkey: &str) -> Result<Option<(i64, i64)>, String> {
        self.db()
            .query_row(
                "SELECT account_id, app_id FROM app_keys WHERE pubkey = ?1 AND app_id <> 0",
                [pubkey],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// Claim a public key for a pairing request of an account (ADR 0110
    /// item 11). The check and the insert are one transaction, and the
    /// insert never replaces a row. Gives false when a different account
    /// has the key.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn claim_app_key(&self, pubkey: &str, account_id: i64) -> Result<bool, String> {
        let mut db = self.db();
        let tx = db.transaction().map_err(|e| e.to_string())?;
        let owner: Option<i64> = tx
            .query_row(
                "SELECT account_id FROM app_keys WHERE pubkey = ?1",
                [pubkey],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let free = if let Some(owner) = owner {
            owner == account_id
        } else {
            tx.execute(
                "INSERT INTO app_keys (pubkey, account_id, app_id) VALUES (?1, ?2, 0)",
                params![pubkey, account_id],
            )
            .map_err(|e| e.to_string())?;
            true
        };
        tx.commit().map_err(|e| e.to_string())?;
        Ok(free)
    }

    /// Give a claim back after a pairing request that failed. A key of an
    /// active app stays.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn release_app_key_claim(&self, pubkey: &str, account_id: i64) -> Result<(), String> {
        self.db()
            .execute(
                "DELETE FROM app_keys WHERE pubkey = ?1 AND account_id = ?2 AND app_id = 0",
                params![pubkey, account_id],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Set the app of the claim of a pairing request that passed.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn finish_app_key(&self, pubkey: &str, account_id: i64, app_id: i64) -> Result<(), String> {
        self.db()
            .execute(
                "INSERT INTO app_keys (pubkey, account_id, app_id) VALUES (?1, ?2, ?3)
                 ON CONFLICT (pubkey) DO UPDATE SET app_id = excluded.app_id
                 WHERE app_keys.account_id = excluded.account_id",
                params![pubkey, account_id, app_id],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Keep the SHA-256 of a pairing code with its account (ADR 0110
    /// item 39). A code that exists keeps its first account.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn add_app_code(
        &self,
        code_hash: &str,
        account_id: i64,
        app_id: i64,
        expires_at: i64,
    ) -> Result<(), String> {
        self.db()
            .execute(
                "INSERT INTO app_codes (code_hash, account_id, app_id, expires_at)
                 VALUES (?1, ?2, ?3, ?4) ON CONFLICT (code_hash) DO NOTHING",
                params![code_hash, account_id, app_id, expires_at],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// The account and the app ID of a pairing code that has not ended.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn app_code_account(
        &self,
        code_hash: &str,
        now: i64,
    ) -> Result<Option<(i64, i64)>, String> {
        self.db()
            .query_row(
                "SELECT account_id, app_id FROM app_codes WHERE code_hash = ?1 AND expires_at > ?2",
                params![code_hash, now],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// Remove the rows of one app: its key and its code.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn remove_app_rows(&self, account_id: i64, app_id: i64) -> Result<(), String> {
        let db = self.db();
        for sql in [
            "DELETE FROM app_keys WHERE account_id = ?1 AND app_id = ?2",
            "DELETE FROM app_codes WHERE account_id = ?1 AND app_id = ?2",
        ] {
            db.execute(sql, params![account_id, app_id])
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Make the rows of one account again: `keys` are the app ID and the
    /// public key of each active app, `codes` are the app ID, the code hash
    /// and the end of each known code. A row of the account that is not in
    /// the lists goes out. A key that a different account has stays with
    /// that account.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn replace_app_index(
        &self,
        account_id: i64,
        keys: &[(i64, String)],
        codes: &[(i64, String, i64)],
    ) -> Result<(), String> {
        let mut db = self.db();
        let tx = db.transaction().map_err(|e| e.to_string())?;
        for sql in [
            "DELETE FROM app_keys WHERE account_id = ?1",
            "DELETE FROM app_codes WHERE account_id = ?1",
        ] {
            tx.execute(sql, [account_id]).map_err(|e| e.to_string())?;
        }
        for (app_id, pubkey) in keys {
            tx.execute(
                "INSERT OR IGNORE INTO app_keys (pubkey, account_id, app_id) VALUES (?1, ?2, ?3)",
                params![pubkey, account_id, app_id],
            )
            .map_err(|e| e.to_string())?;
        }
        for (app_id, hash, expires_at) in codes {
            tx.execute(
                "INSERT OR IGNORE INTO app_codes (code_hash, account_id, app_id, expires_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![hash, account_id, app_id, expires_at],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    /// Remove a session.
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn delete_session(&self, token_hash: &str) -> Result<(), String> {
        self.db()
            .execute("DELETE FROM sessions WHERE token_hash = ?1", [token_hash])
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Remove each session of the account except the one with
    /// `keep_token_hash`. Gives the token hashes that the call removed
    /// (ADR 0106 item 3).
    ///
    /// # Errors
    ///
    /// Gives a message when the database fails.
    pub fn delete_other_sessions(
        &self,
        account_id: i64,
        keep_token_hash: &str,
    ) -> Result<Vec<String>, String> {
        let db = self.db();
        let mut statement = db
            .prepare(
                "DELETE FROM sessions WHERE account_id = ?1 AND token_hash <> ?2
                 RETURNING token_hash",
            )
            .map_err(|e| e.to_string())?;
        let rows = statement
            .query_map(params![account_id, keep_token_hash], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<String>, _>>()
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn the_data_folder_and_users_have_the_mode_0700() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        Accounts::open(&data).unwrap();
        for path in [data.clone(), data.join("users")] {
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(
                mode,
                0o700,
                "ADR 0104 item 2: {} must have the mode 0700. Make it with studio_api::private_dir() in Accounts::open.",
                path.display()
            );
        }
    }

    #[test]
    fn an_invite_works_one_time_and_the_database_keeps_its_hash() {
        let accounts = Accounts::open_in_memory().unwrap();
        let code = accounts.create_invite().unwrap();
        assert_eq!(code.len(), 32);
        let id = accounts
            .sign_up(Some(&code), "a@example.org", "f1")
            .unwrap();
        assert_eq!(
            accounts.sign_up(Some(&code), "b@example.org", "f2"),
            Err(SignUpError::InviteRequired)
        );
        assert_eq!(accounts.folder_of(id).unwrap().as_deref(), Some("f1"));
        let stored: String = accounts
            .db()
            .query_row("SELECT code_hash FROM invites", [], |r| r.get(0))
            .unwrap();
        assert_ne!(stored, code);
        assert_eq!(stored, sha256_hex(&code));
    }

    #[test]
    fn a_used_email_keeps_the_invite_unused() {
        let accounts = Accounts::open_in_memory().unwrap();
        accounts.sign_up(None, "a@example.org", "f1").unwrap();
        let code = accounts.create_invite().unwrap();
        assert_eq!(
            accounts.sign_up(Some(&code), "a@example.org", "f2"),
            Err(SignUpError::EmailInUse)
        );
        assert!(accounts.sign_up(Some(&code), "b@example.org", "f2").is_ok());
    }

    #[test]
    fn undo_gives_the_invite_back() {
        let accounts = Accounts::open_in_memory().unwrap();
        let code = accounts.create_invite().unwrap();
        let id = accounts
            .sign_up(Some(&code), "a@example.org", "f1")
            .unwrap();
        accounts.undo_sign_up(id, Some(&code)).unwrap();
        assert!(
            accounts
                .account_by_email("a@example.org")
                .unwrap()
                .is_none()
        );
        assert!(accounts.sign_up(Some(&code), "a@example.org", "f1").is_ok());
    }

    #[test]
    fn a_session_is_found_by_its_hash_and_touched_at_most_once_in_the_gap() {
        let accounts = Accounts::open_in_memory().unwrap();
        let id = accounts.sign_up(None, "a@example.org", "f1").unwrap();
        accounts.create_session("h", id, false).unwrap();
        let first = accounts.session("h").unwrap().unwrap();
        assert_eq!(first.account_id, id);
        accounts
            .touch_session("h", first.last_seen + 30, 60)
            .unwrap();
        assert_eq!(
            accounts.session("h").unwrap().unwrap().last_seen,
            first.last_seen
        );
        accounts
            .touch_session("h", first.last_seen + 61, 60)
            .unwrap();
        assert_eq!(
            accounts.session("h").unwrap().unwrap().last_seen,
            first.last_seen + 61
        );
        accounts.delete_session("h").unwrap();
        assert!(accounts.session("h").unwrap().is_none());
    }

    #[test]
    fn a_challenge_works_one_time_and_an_expired_one_never() {
        let accounts = Accounts::open_in_memory().unwrap();
        let before = now();
        let (challenge, end) = accounts.create_challenge().unwrap().unwrap();
        let after = now();
        assert_eq!(challenge.len(), 64);
        assert!((before..=after).contains(&(end - CHALLENGE_SECONDS)));
        assert!(accounts.take_challenge(&challenge).unwrap());
        assert!(!accounts.take_challenge(&challenge).unwrap());
        assert!(!accounts.take_challenge("unknown").unwrap());
        accounts
            .db()
            .execute("INSERT INTO challenges VALUES ('old', ?1)", [now() - 1])
            .unwrap();
        assert!(!accounts.take_challenge("old").unwrap());
    }

    #[test]
    fn a_nostr_account_is_found_by_its_key() {
        let accounts = Accounts::open_in_memory().unwrap();
        let id = accounts.sign_up_nostr(None, "ab", "f1").unwrap();
        assert_eq!(
            accounts.account_by_pubkey("ab").unwrap(),
            Some((id, "f1".to_owned()))
        );
        assert_eq!(accounts.pubkey_of(id).unwrap().as_deref(), Some("ab"));
        assert_eq!(
            accounts.sign_up_nostr(None, "ab", "f2"),
            Err(SignUpError::EmailInUse)
        );
        accounts.delete_account(id).unwrap();
        assert!(accounts.account_by_pubkey("ab").unwrap().is_none());
    }

    #[test]
    fn passkey_challenges_work_one_time_for_their_account_and_the_account_keeps_five() {
        let accounts = Accounts::open_in_memory().unwrap();
        let a = accounts.sign_up(None, "a@example.org", "f1").unwrap();
        let b = accounts.sign_up(None, "b@example.org", "f2").unwrap();
        let first = accounts.create_passkey_challenges(a).unwrap().unwrap();
        assert_ne!(first.challenge, first.assertion_challenge);
        assert!(
            accounts
                .take_passkey_challenges(b, &first.challenge)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            accounts
                .take_passkey_challenges(a, &first.challenge)
                .unwrap(),
            Some(first.clone())
        );
        assert!(
            accounts
                .take_passkey_challenges(a, &first.challenge)
                .unwrap()
                .is_none()
        );
        let all: Vec<_> = (0..7)
            .map(|_| accounts.create_passkey_challenges(a).unwrap().unwrap())
            .collect();
        let kept = all
            .iter()
            .filter(|c| {
                accounts
                    .take_passkey_challenges(a, &c.challenge)
                    .unwrap()
                    .is_some()
            })
            .count();
        assert_eq!(kept, 5);
    }

    #[test]
    fn methods_are_counted_and_a_user_handle_stays_the_same() {
        let accounts = Accounts::open_in_memory().unwrap();
        let id = accounts.sign_up(None, "a@example.org", "f1").unwrap();
        assert_eq!(accounts.method_count(id).unwrap(), 1);
        let row = PasskeyRow {
            credential_id: "c1".to_owned(),
            account_id: id,
            public_key: vec![1, 2],
            counter: 0,
            prf_salt: "s".to_owned(),
            name: "Phone".to_owned(),
            created_at: 1,
        };
        assert!(accounts.add_passkey(&row).unwrap());
        assert!(!accounts.add_passkey(&row).unwrap());
        assert_eq!(accounts.method_count(id).unwrap(), 2);
        assert!(accounts.update_passkey_counter("c1", 0, 4).unwrap());
        assert!(!accounts.update_passkey_counter("c1", 0, 5).unwrap());
        assert_eq!(accounts.passkey("c1").unwrap().unwrap().counter, 4);
        let handle = accounts.user_handle(id).unwrap();
        assert_eq!(handle.len(), 16);
        assert_eq!(accounts.user_handle(id).unwrap(), handle);
        accounts.delete_account(id).unwrap();
        assert!(accounts.passkey("c1").unwrap().is_none());
    }

    #[test]
    fn the_schema_version_is_kept() {
        let accounts = Accounts::open_in_memory().unwrap();
        let version: i64 = accounts
            .db()
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(usize::try_from(version).unwrap(), MIGRATIONS.len());
    }
}
