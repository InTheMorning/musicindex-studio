//! The test list of a file host (ADR 0354 items 6 to 12).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::connector::{Connector, ConnectorError, ConnectorErrorKind, Expected};
use crate::manual_upload::{PackageFile, read_package_file};
use crate::text::{self, Value};
use crate::web::Web;
use musicindex_language::Language;

pub(crate) const PROBE: &[u8] = b"studio probe";

/// The result level of one check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// The check passed.
    Pass,
    /// The check gives a warning.
    Warning,
    /// The check gives an error.
    Fail,
}

/// The Studio control for a fix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixControl {
    /// Open the file host settings.
    Edit,
    /// Open the sheet for the file host key.
    EnterKey,
    /// Accept the new SFTP host key.
    AcceptHostKey,
}

/// The name of one check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    /// The key that signs for a site.
    Signer,
    /// The login to the host.
    Login,
    /// The write of the probe file.
    Write,
    /// The conditional write of an S3 bucket.
    ConditionalWrite,
    /// The read of a file at its public address.
    PublicAddress,
    /// The folder of the host.
    Folder,
    /// One Blossom server.
    BlossomServer,
    /// One Nostr relay.
    Relay,
    /// The connection to an SFTP server.
    Connect,
    /// The key of an SFTP server.
    HostKey,
    /// The deletion of the probe file.
    Delete,
    /// The rename of the probe file.
    Rename,
}

impl Check {
    /// Gives the name of the check in `language`.
    fn text(self, language: Language) -> String {
        match self {
            Self::Signer => text::text(language, "host-check-signer", &[]),
            Self::Login => text::text(language, "host-check-login", &[]),
            Self::Write => text::text(language, "host-check-write", &[]),
            Self::ConditionalWrite => text::text(language, "host-check-conditional-write", &[]),
            Self::PublicAddress => text::text(language, "host-check-public-address", &[]),
            Self::Folder => text::text(language, "host-check-folder", &[]),
            Self::BlossomServer => text::text(language, "host-check-blossom-server", &[]),
            Self::Relay => text::text(language, "host-check-relay", &[]),
            Self::Connect => text::text(language, "host-check-connect", &[]),
            Self::HostKey => text::text(language, "host-check-host-key", &[]),
            Self::Delete => text::text(language, "host-check-delete", &[]),
            Self::Rename => text::text(language, "host-check-rename", &[]),
        }
    }
}

/// The result of one check, with its values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckResult {
    /// The public file is the same as the probe file.
    ProbeMatches,
    /// The host has no public address.
    NoPublicAddress,
    /// The public file is not the same as the file on the host.
    DifferentBytes,
    /// The HTTP status of the public address.
    HttpStatus(u16),
    /// The text of an error. It stays English.
    Error(String),
    /// The folder exists.
    FolderExists,
    /// Studio wrote the probe file.
    ProbeWritten,
    /// The public file is the same as the written file.
    WrittenFileMatches,
    /// No file is written, so Studio did not read the public address.
    CheckedAfterFirstWrite,
    /// The server or relay at this address answered.
    Answered(String),
    /// The S3 bucket accepted the key.
    KeyAccepted,
    /// The S3 bucket refused the incorrect conditions.
    ConditionsRefused,
    /// Studio deleted the probe file.
    ProbeDeleted,
    /// The SFTP server renamed the probe file.
    ProbeRenamed,
    /// Studio connected to the SFTP server.
    Connected,
    /// The SFTP host key is the known key.
    HostKeyMatches,
    /// The SFTP server accepted the login.
    LoginAccepted,
    /// The key in the vault is the key of the site.
    VaultKeyMatches,
    /// The key of the signer is the key of the site.
    SignerKeyMatches,
}

impl CheckResult {
    /// Gives the result in `language`.
    fn text(&self, language: Language) -> String {
        match self {
            Self::ProbeMatches => text::text(language, "host-result-probe-matches", &[]),
            Self::NoPublicAddress => text::text(language, "host-result-no-public-address", &[]),
            Self::DifferentBytes => text::text(language, "host-result-different-bytes", &[]),
            Self::HttpStatus(status) => text::text(
                language,
                "host-result-http-status",
                &[("status", Value::Text(&status.to_string()))],
            ),
            Self::Error(error) => error.clone(),
            Self::FolderExists => text::text(language, "host-result-folder-exists", &[]),
            Self::ProbeWritten => text::text(language, "host-result-probe-written", &[]),
            Self::WrittenFileMatches => {
                text::text(language, "host-result-written-file-matches", &[])
            }
            Self::CheckedAfterFirstWrite => {
                text::text(language, "host-result-after-first-write", &[])
            }
            Self::Answered(server) => text::text(
                language,
                "host-result-answered",
                &[("server", Value::Text(server))],
            ),
            Self::KeyAccepted => text::text(language, "host-result-key-accepted", &[]),
            Self::ConditionsRefused => text::text(language, "host-result-conditions-refused", &[]),
            Self::ProbeDeleted => text::text(language, "host-result-probe-deleted", &[]),
            Self::ProbeRenamed => text::text(language, "host-result-probe-renamed", &[]),
            Self::Connected => text::text(language, "host-result-connected", &[]),
            Self::HostKeyMatches => text::text(language, "host-result-host-key-matches", &[]),
            Self::LoginAccepted => text::text(language, "host-result-login-accepted", &[]),
            Self::VaultKeyMatches => text::text(language, "host-result-vault-key-matches", &[]),
            Self::SignerKeyMatches => text::text(language, "host-result-signer-key-matches", &[]),
        }
    }
}

/// The step that corrects a problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fix {
    /// Enter the public address.
    EnterPublicAddress,
    /// Make sure that the public address gives the file of this host.
    CheckPublicFile,
    /// Make the bucket or folder public.
    MakePublic,
    /// Select a folder that Studio can use.
    SelectFolder,
    /// Let Studio write to the folder.
    AllowFolderWrite,
    /// Let Studio delete the probe file.
    AllowProbeDelete,
    /// Write a feed, then test again.
    WriteFeedFirst,
    /// Check the address of the Blossom server.
    CheckBlossomServer,
    /// Enter the key of the file host.
    EnterKey,
    /// Check the bucket address and the key.
    CheckBucketKey,
    /// Let the S3 key write.
    AllowKeyWrite,
    /// Use a bucket with conditional writes.
    UseConditionalWrites,
    /// Let the S3 key delete.
    AllowKeyDelete,
    /// Let the SFTP login write.
    AllowLoginWrite,
    /// Use an SFTP server with posix-rename.
    UsePosixRename,
    /// Let the SFTP login delete.
    AllowLoginDelete,
    /// Check the address and port of the server.
    CheckServerAddress,
    /// Compare the SFTP fingerprint.
    CompareFingerprint,
    /// Check the SFTP login.
    CheckLogin,
    /// Check the SFTP folder.
    CheckFolderPath,
    /// Connect the signer of the site.
    ConnectSigner,
    /// Check the address of the relay.
    CheckRelay,
}

impl Fix {
    /// Gives the step in `language`.
    fn text(self, language: Language) -> String {
        match self {
            Self::EnterPublicAddress => text::text(language, "host-fix-enter-public-address", &[]),
            Self::CheckPublicFile => text::text(language, "host-fix-check-public-file", &[]),
            Self::MakePublic => text::text(language, "host-fix-make-public", &[]),
            Self::SelectFolder => text::text(language, "host-fix-select-folder", &[]),
            Self::AllowFolderWrite => text::text(language, "host-fix-allow-folder-write", &[]),
            Self::AllowProbeDelete => text::text(language, "host-fix-allow-probe-delete", &[]),
            Self::WriteFeedFirst => text::text(language, "host-fix-write-feed-first", &[]),
            Self::CheckBlossomServer => text::text(language, "host-fix-check-blossom-server", &[]),
            Self::EnterKey => text::text(language, "host-fix-enter-key", &[]),
            Self::CheckBucketKey => text::text(language, "host-fix-check-bucket-key", &[]),
            Self::AllowKeyWrite => text::text(language, "host-fix-allow-key-write", &[]),
            Self::UseConditionalWrites => {
                text::text(language, "host-fix-use-conditional-writes", &[])
            }
            Self::AllowKeyDelete => text::text(language, "host-fix-allow-key-delete", &[]),
            Self::AllowLoginWrite => text::text(language, "host-fix-allow-login-write", &[]),
            Self::UsePosixRename => text::text(language, "host-fix-use-posix-rename", &[]),
            Self::AllowLoginDelete => text::text(language, "host-fix-allow-login-delete", &[]),
            Self::CheckServerAddress => text::text(language, "host-fix-check-server-address", &[]),
            Self::CompareFingerprint => text::text(language, "host-fix-compare-fingerprint", &[]),
            Self::CheckLogin => text::text(language, "host-fix-check-login", &[]),
            Self::CheckFolderPath => text::text(language, "host-fix-check-folder-path", &[]),
            Self::ConnectSigner => text::text(language, "host-fix-connect-signer", &[]),
            Self::CheckRelay => text::text(language, "host-fix-check-relay", &[]),
        }
    }
}

/// The facts of one row. They give the three texts of the row in a language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowFacts {
    /// The check.
    pub check: Check,
    /// The result of the check.
    pub result: CheckResult,
    /// The errors from the deletion of the probe file after a failed check.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cleanup_errors: Vec<String>,
    /// The step that corrects the problem.
    pub fix: Option<Fix>,
}

impl RowFacts {
    /// Gives the result text of the row, with each cleanup error.
    fn result_text(&self, language: Language) -> String {
        let mut result = self.result.text(language);
        for error in &self.cleanup_errors {
            result.push(' ');
            result.push_str(&text::text(
                language,
                "host-result-probe-not-deleted",
                &[("error", Value::Text(error))],
            ));
        }
        result
    }
}

fn known_facts<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<RowFacts>, D::Error> {
    let stored = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(stored).ok())
}

/// One check and its result. The three texts are English. [`HostTest::in_language`]
/// gives them in a different language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestRow {
    /// The name of the check.
    pub check: String,
    /// The level of the result.
    pub level: Level,
    /// The result text.
    pub result: String,
    /// The step that corrects the problem.
    pub fix: Option<String>,
    /// The Studio control for the fix, when available.
    pub control: Option<FixControl>,
    /// The facts of the texts. A stored row of an older version has no facts.
    /// Facts that this version does not know count as no facts.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "known_facts"
    )]
    pub facts: Option<RowFacts>,
}

/// The result of a file host test.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HostTest {
    /// The time of the test in seconds after the Unix epoch.
    pub tested_at: i64,
    /// The number of rows with a fix.
    pub fixes: usize,
    /// The rows in the sequence that Studio uses for the test.
    pub rows: Vec<TestRow>,
    /// The first error that prevents an add.
    #[serde(skip)]
    pub blocking_error: Option<ConnectorError>,
    /// The first connector address that the network policy refused.
    #[serde(skip)]
    pub refused_address: Option<ConnectorError>,
    /// The new SFTP host key, when the key changed.
    // Technical choice: Keep the new fingerprint for the SFTP host key confirmation.
    pub host_key: Option<String>,
}

/// The values that a check can use without a write.
#[derive(Clone, Copy, Default)]
pub struct TestInput<'a> {
    /// A copy of a written file for the public address check.
    pub file: Option<&'a PackageFile>,
    /// The public key that the external signer currently reports.
    pub signer_key: Option<&'a str>,
}

/// Do the checks in the specified sequence.
#[must_use]
pub fn run(connector: &dyn Connector, kind: &str, web: &Web) -> HostTest {
    run_with_input(connector, kind, web, TestInput::default())
}

/// Do the test with the available values for the file host.
#[must_use]
pub fn run_with_input(
    connector: &dyn Connector,
    kind: &str,
    web: &Web,
    input: TestInput<'_>,
) -> HostTest {
    let mut test = HostTest::default();
    if kind != crate::connector::TEMPORARY_KIND {
        connector.test_host(&mut test, web, input);
    }
    test.tested_at = crate::collection::now();
    test
}

/// Give the login row when the vault no longer has the host key.
#[must_use]
pub fn missing_key(kind: &str, error: &ConnectorError) -> HostTest {
    let mut test = HostTest {
        tested_at: crate::collection::now(),
        ..HostTest::default()
    };
    let check = if kind == "nsite" {
        Check::Signer
    } else {
        Check::Login
    };
    test.fail(
        check,
        CheckResult::Error(error.to_string()),
        Fix::EnterKey,
        FixControl::EnterKey,
    );
    test
}

/// Put the address of a relay or server before an error.
///
/// The policy refusal keeps its own text, because it names the address and
/// the add route gives it to the user.
pub(crate) fn name_address(address: &str, error: ConnectorError) -> ConnectorError {
    if error.kind() == ConnectorErrorKind::NotPublic {
        return error;
    }
    ConnectorError::new(error.kind(), format!("{address}: {error}"))
}

pub(crate) fn probe_name() -> String {
    format!(".studio-probe-{}", uuid::Uuid::new_v4())
}

impl HostTest {
    /// Gives the rows for an answer, with their texts in `language`. The answer
    /// has no facts. A row with no facts keeps its English texts.
    #[must_use]
    pub fn in_language(&self, language: Language) -> Self {
        let mut test = self.clone();
        for row in &mut test.rows {
            if let Some(facts) = row.facts.take() {
                row.check = facts.check.text(language);
                row.result = facts.result_text(language);
                row.fix = facts.fix.map(|fix| fix.text(language));
            }
        }
        test
    }

    fn row(
        &mut self,
        check: Check,
        level: Level,
        result: CheckResult,
        fix: Option<Fix>,
        control: Option<FixControl>,
    ) {
        if fix.is_some() {
            self.fixes += 1;
        }
        let facts = RowFacts {
            check,
            result,
            cleanup_errors: Vec::new(),
            fix,
        };
        self.rows.push(TestRow {
            check: check.text(Language::En),
            level,
            result: facts.result_text(Language::En),
            fix: fix.map(|fix| fix.text(Language::En)),
            control,
            facts: Some(facts),
        });
    }

    pub(crate) fn pass(&mut self, check: Check, result: CheckResult) {
        self.row(check, Level::Pass, result, None, None);
    }

    pub(crate) fn warning(
        &mut self,
        check: Check,
        result: CheckResult,
        fix: Fix,
        control: Option<FixControl>,
    ) {
        self.row(check, Level::Warning, result, Some(fix), control);
    }

    pub(crate) fn fail(
        &mut self,
        check: Check,
        result: CheckResult,
        fix: Fix,
        control: impl Into<Option<FixControl>>,
    ) {
        self.row(check, Level::Fail, result, Some(fix), control.into());
    }

    pub(crate) fn step<T>(
        &mut self,
        check: Check,
        attempt: Result<T, ConnectorError>,
        pass: CheckResult,
        fix: Fix,
        control: impl Into<Option<FixControl>>,
        blocks_add: bool,
    ) -> Option<T> {
        match attempt {
            Ok(value) => {
                self.pass(check, pass);
                Some(value)
            }
            Err(error) => {
                self.fail(check, CheckResult::Error(error.to_string()), fix, control);
                if error.kind() == ConnectorErrorKind::NotPublic && self.refused_address.is_none() {
                    self.refused_address = Some(error.clone());
                }
                if blocks_add && self.blocking_error.is_none() {
                    self.blocking_error = Some(error);
                }
                None
            }
        }
    }

    pub(crate) fn cleanup_after_failure(&mut self, cleanup: Result<(), ConnectorError>) {
        if let (Err(error), Some(row)) = (cleanup, self.rows.last_mut())
            && let Some(facts) = &mut row.facts
        {
            facts.cleanup_errors.push(error.to_string());
            row.result = facts.result_text(Language::En);
        }
    }

    pub(crate) fn public_probe(&mut self, web: &Web, address: Option<&str>) {
        let Some(address) = address else {
            self.no_public_address();
            return;
        };
        // The reader fails at the limit itself. The limit is one byte more than the probe file.
        match web.get(address, PROBE.len() as u64 + 1) {
            Ok(file) if file.bytes == PROBE => {
                self.pass(Check::PublicAddress, CheckResult::ProbeMatches);
            }
            Ok(_) => self.bad_public_bytes(),
            Err(error) if error.kind() == crate::web::WebErrorKind::TooLarge => {
                self.bad_public_bytes();
            }
            Err(error) => self.public_error(&error),
        }
    }

    fn no_public_address(&mut self) {
        self.warning(
            Check::PublicAddress,
            CheckResult::NoPublicAddress,
            Fix::EnterPublicAddress,
            Some(FixControl::Edit),
        );
    }

    fn bad_public_bytes(&mut self) {
        self.fail(
            Check::PublicAddress,
            CheckResult::DifferentBytes,
            Fix::CheckPublicFile,
            FixControl::Edit,
        );
    }

    fn public_error(&mut self, error: &crate::web::WebError) {
        let fix = if error.status() == Some(404) {
            Fix::MakePublic
        } else {
            Fix::CheckPublicFile
        };
        let result = error.status().map_or_else(
            || CheckResult::Error(error.to_string()),
            CheckResult::HttpStatus,
        );
        self.fail(Check::PublicAddress, result, fix, FixControl::Edit);
    }

    pub(crate) fn folder(
        &mut self,
        connector: &dyn Connector,
        root: &Path,
        local: bool,
        web: &Web,
        file: Option<&PackageFile>,
    ) {
        let folder = match std::fs::metadata(root) {
            Ok(metadata) if metadata.is_dir() => Ok(()),
            Ok(_) => Err(ConnectorError::new(
                ConnectorErrorKind::NotFound,
                "The path is not a folder.",
            )),
            Err(error) => Err(ConnectorError::new(
                ConnectorErrorKind::Io,
                error.to_string(),
            )),
        };
        if self
            .step(
                Check::Folder,
                folder,
                CheckResult::FolderExists,
                Fix::SelectFolder,
                local.then_some(FixControl::Edit),
                true,
            )
            .is_none()
        {
            return;
        }
        if local {
            let path = probe_name();
            let mut bytes = PROBE;
            let write =
                connector.write_from(&path, &mut bytes, PROBE.len() as u64, &Expected::Absent);
            let cleanup = if matches!(&write, Err(error) if matches!(
                error.kind(),
                ConnectorErrorKind::Conflict
                    | ConnectorErrorKind::HostPathHasOtherFile
                    | ConnectorErrorKind::HostPathOfFeed
            )) {
                Ok(())
            } else {
                connector.stat(&path).and_then(|entry| {
                    entry.map_or(Ok(()), |entry| connector.delete(&path, &entry.stamp))
                })
            };
            if self
                .step(
                    Check::Write,
                    write,
                    CheckResult::ProbeWritten,
                    Fix::AllowFolderWrite,
                    FixControl::Edit,
                    true,
                )
                .is_none()
            {
                self.cleanup_after_failure(cleanup);
                return;
            }
            // Technical choice: Show a cleanup error on the local Write row.
            if let Err(error) = cleanup {
                self.rows.pop();
                self.fail(
                    Check::Write,
                    CheckResult::Error(error.to_string()),
                    Fix::AllowProbeDelete,
                    FixControl::Edit,
                );
                return;
            }
        }
        if let Some(file) = file {
            if let Some(address) = &file.address {
                match read_package_file(web, file, address) {
                    Ok(true) => {
                        self.pass(Check::PublicAddress, CheckResult::WrittenFileMatches);
                    }
                    Ok(false) => self.bad_public_bytes(),
                    Err(error) => self.public_error(&error),
                }
            } else {
                self.no_public_address();
            }
        } else {
            self.warning(
                Check::PublicAddress,
                CheckResult::CheckedAfterFirstWrite,
                Fix::WriteFeedFirst,
                None,
            );
        }
    }

    pub(crate) fn blossom(&mut self, servers: &[String], policy: &crate::net::NetPolicy) {
        for server in servers {
            let _ = self.step(
                Check::BlossomServer,
                crate::connector::check_blossom_servers(std::slice::from_ref(server), policy)
                    .map_err(|error| name_address(server, error)),
                CheckResult::Answered(server.clone()),
                Fix::CheckBlossomServer,
                FixControl::Edit,
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_row_with_no_facts_keeps_its_texts() {
        let stored = serde_json::json!({
            "tested_at": 1,
            "fixes": 1,
            "rows": [{
                "check": "Public address",
                "level": "fail",
                "result": "The public address returned HTTP 404.",
                "fix": "Make sure the public address gives the file from this host.",
                "control": null,
            }],
            "host_key": null,
        });
        let mut newer = stored.clone();
        newer["rows"][0]["facts"] = serde_json::json!({ "check": "a_later_check" });
        let test: HostTest = serde_json::from_value(stored).unwrap();
        assert_eq!(
            serde_json::from_value::<HostTest>(newer).unwrap().rows,
            test.rows,
            "a row from a newer version must keep its English texts"
        );
        assert_eq!(test.rows[0].facts, None);
        assert_eq!(test.in_language(Language::Fr).rows, test.rows);
    }

    #[test]
    fn the_stored_facts_give_the_english_texts() {
        let mut test = HostTest::default();
        test.row(
            Check::PublicAddress,
            Level::Fail,
            CheckResult::HttpStatus(404),
            Some(Fix::CheckPublicFile),
            None,
        );
        let facts = test.rows[0].facts.as_mut().unwrap();
        facts.cleanup_errors.push("the host refused".to_owned());
        let stored = serde_json::to_string(&test).unwrap();
        let read: HostTest = serde_json::from_str(&stored).unwrap();
        let row = &read.in_language(Language::En).rows[0];
        assert_eq!(row.check, "Public address");
        assert_eq!(
            row.result,
            "The public address returned HTTP 404. Studio could not delete the probe file. \
             the host refused"
        );
        assert_eq!(
            row.fix.as_deref(),
            Some("Make sure the public address gives the file from this host.")
        );
    }
}
