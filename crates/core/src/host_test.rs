//! The test list of a file host (ADR 0354 items 6 to 12).

use std::fmt::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::connector::{Connector, ConnectorError, ConnectorErrorKind, Expected};
use crate::manual_upload::{PackageFile, read_package_file};
use crate::web::Web;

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

/// One check and its result.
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
    let check = if kind == "nsite" { "Signer" } else { "Login" };
    test.fail(
        check,
        error.to_string(),
        "Enter the key of this file host.",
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
    fn row(
        &mut self,
        check: &str,
        level: Level,
        result: impl Into<String>,
        fix: Option<&str>,
        control: Option<FixControl>,
    ) {
        if fix.is_some() {
            self.fixes += 1;
        }
        self.rows.push(TestRow {
            check: check.to_owned(),
            level,
            result: result.into(),
            fix: fix.map(str::to_owned),
            control,
        });
    }

    pub(crate) fn pass(&mut self, check: &str, result: &str) {
        self.row(check, Level::Pass, result, None, None);
    }

    pub(crate) fn warning(
        &mut self,
        check: &str,
        result: &str,
        fix: &str,
        control: Option<FixControl>,
    ) {
        self.row(check, Level::Warning, result, Some(fix), control);
    }

    pub(crate) fn fail(
        &mut self,
        check: &str,
        result: impl Into<String>,
        fix: &str,
        control: impl Into<Option<FixControl>>,
    ) {
        self.row(check, Level::Fail, result, Some(fix), control.into());
    }

    pub(crate) fn step<T>(
        &mut self,
        check: &str,
        attempt: Result<T, ConnectorError>,
        pass: &str,
        fix: &str,
        control: impl Into<Option<FixControl>>,
        blocks_add: bool,
    ) -> Option<T> {
        match attempt {
            Ok(value) => {
                self.pass(check, pass);
                Some(value)
            }
            Err(error) => {
                self.fail(check, error.to_string(), fix, control);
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
        if let (Err(error), Some(row)) = (cleanup, self.rows.last_mut()) {
            let _ = write!(
                row.result,
                " Studio could not delete the probe file. {error}"
            );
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
                self.pass("Public address", "The public file matches the probe file.");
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
            "Public address",
            "Music apps cannot find your songs.",
            "Enter the public address of the folder or bucket.",
            Some(FixControl::Edit),
        );
    }

    fn bad_public_bytes(&mut self) {
        self.fail(
            "Public address",
            "The public file has different bytes.",
            "Make sure the public address gives the file from this host.",
            FixControl::Edit,
        );
    }

    fn public_error(&mut self, error: &crate::web::WebError) {
        let fix = if error.status() == Some(404) {
            "Make the bucket or folder public, or connect the custom domain to it."
        } else {
            "Make sure the public address gives the file from this host."
        };
        let result = error.status().map_or_else(
            || error.to_string(),
            |status| format!("The public address returned HTTP {status}."),
        );
        self.fail("Public address", result, fix, FixControl::Edit);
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
                "Folder",
                folder,
                "The folder exists.",
                "Select a folder that Studio can use.",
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
                    "Write",
                    write,
                    "Studio wrote the probe file.",
                    "Give Studio permission to write to the folder.",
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
                    "Write",
                    error.to_string(),
                    "Give Studio permission to delete the probe file.",
                    FixControl::Edit,
                );
                return;
            }
        }
        if let Some(file) = file {
            if let Some(address) = &file.address {
                match read_package_file(web, file, address) {
                    Ok(true) => self.pass(
                        "Public address",
                        "The public file matches the written file.",
                    ),
                    Ok(false) => self.bad_public_bytes(),
                    Err(error) => self.public_error(&error),
                }
            } else {
                self.no_public_address();
            }
        } else {
            self.warning(
                "Public address",
                "Studio checks the public address after the first write.",
                "Write a feed to this host, then test again.",
                None,
            );
        }
    }

    pub(crate) fn blossom(&mut self, servers: &[String], policy: &crate::net::NetPolicy) {
        for server in servers {
            let _ = self.step(
                "Blossom server",
                crate::connector::check_blossom_servers(std::slice::from_ref(server), policy)
                    .map_err(|error| name_address(server, error)),
                &format!("{server} answered."),
                "Check the Blossom server address.",
                FixControl::Edit,
                false,
            );
        }
    }
}
