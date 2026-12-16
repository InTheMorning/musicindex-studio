//! One-use NIP-07 sign-in tokens (ADR 0347 items 3 and 6 to 8).

use std::collections::HashMap;
use std::sync::Mutex;

use studio_core::vault::{OpenVault, VaultFile};
use zeroize::Zeroizing;

use crate::accounts;

pub(crate) struct Pending {
    pub account_id: i64,
    pub folder: String,
    pub pubkey: String,
    pub expected: Option<VaultFile>,
    pub replacement: Option<OpenVault>,
    pub recovery: Option<Zeroizing<String>>,
    pub expires_at: i64,
}

impl std::fmt::Debug for Pending {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Pending(..)")
    }
}

#[derive(Default)]
pub(crate) struct SignIns(Mutex<HashMap<String, Pending>>);

impl std::fmt::Debug for SignIns {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SignIns(..)")
    }
}

impl SignIns {
    pub fn remove_account(&self, account_id: i64) {
        if let Ok(mut entries) = self.0.lock() {
            entries.retain(|_, entry| entry.account_id != account_id);
        }
    }

    pub fn prune(&self) {
        if let Ok(mut entries) = self.0.lock() {
            entries.retain(|_, entry| entry.expires_at > accounts::now());
        }
    }

    pub fn insert(&self, pending: Pending) -> Result<String, ()> {
        let token = accounts::random_hex(32).map_err(|_| ())?;
        let mut entries = self.0.lock().map_err(|_| ())?;
        entries.retain(|_, entry| entry.expires_at > accounts::now());
        if entries.len() >= 20_000 {
            return Err(());
        }
        entries.insert(accounts::sha256_hex(&token), pending);
        Ok(token)
    }

    pub fn take(&self, token: &str) -> Option<Pending> {
        let mut entries = self.0.lock().ok()?;
        let entry = entries.remove(&accounts::sha256_hex(token))?;
        (entry.expires_at > accounts::now()).then_some(entry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending(expires_at: i64) -> Pending {
        Pending {
            account_id: 1,
            folder: "folder".to_owned(),
            pubkey: "public identity".to_owned(),
            expected: None,
            replacement: Some(OpenVault::create_with_no_wrapper().unwrap()),
            recovery: Some(Zeroizing::new("test recovery value".to_owned())),
            expires_at,
        }
    }

    #[test]
    fn tokens_expire_and_debug_gives_no_token_or_key() {
        let signins = SignIns::default();
        let entry = pending(accounts::now() + accounts::CHALLENGE_SECONDS);
        let key = entry.replacement.as_ref().unwrap().key_for_signer();
        let debug = format!("{entry:?}");
        assert!(!debug.contains(key.as_str()));
        assert!(!debug.contains(entry.recovery.as_deref().unwrap().as_str()));
        let token = signins.insert(entry).unwrap();
        assert!(!format!("{signins:?}").contains(&token));
        assert!(signins.take(&token).is_some());
        assert!(signins.take(&token).is_none());
        assert!(signins.take("unknown").is_none());
        let expired = signins.insert(pending(accounts::now() - 1)).unwrap();
        assert!(signins.take(&expired).is_none());
        let expired = signins.insert(pending(accounts::now())).unwrap();
        signins.prune();
        assert!(signins.take(&expired).is_none());
    }
}
