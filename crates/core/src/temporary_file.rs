//! A new temporary file for each write (ADR 0015).
//!
//! A write puts its bytes into a temporary file next to its target. Then it
//! moves the complete file to the target. Each temporary file has a new name,
//! and thus a write never replaces a file of the user.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The end of each temporary name. The folder scan ignores such a file.
pub(crate) const SUFFIX: &str = ".studio-tmp";

/// An open temporary file. The drop removes the file.
#[derive(Debug)]
pub(crate) struct TemporaryFile {
    path: PathBuf,
    // `None` after the close.
    file: Option<File>,
}

impl TemporaryFile {
    /// Make a new file in `folder`.
    pub(crate) fn in_folder(folder: &Path) -> io::Result<Self> {
        let path = folder.join(format!(".{}{SUFFIX}", uuid::Uuid::new_v4()));
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        Ok(Self {
            path,
            file: Some(file),
        })
    }

    /// Make a new file in the folder of `target`. The name does not contain
    /// the target name, and thus a long target name stays permitted.
    pub(crate) fn beside(target: &Path) -> io::Result<Self> {
        Self::in_folder(target.parent().unwrap_or(Path::new("")))
    }

    /// Remove the file, and give the error of a failed removal.
    pub(crate) fn discard(mut self) -> io::Result<()> {
        self.file = None;
        fs::remove_file(&self.path)
    }

    /// Put the complete file at `target`. This replaces a file at `target`,
    /// and the new file gets the permissions of the replaced file.
    pub(crate) fn replace(mut self, target: &Path) -> io::Result<()> {
        #[cfg(unix)]
        if let (Some(file), Ok(old)) = (&self.file, fs::metadata(target))
            && old.is_file()
            && file.metadata()?.permissions() != old.permissions()
        {
            file.set_permissions(old.permissions())?;
        }
        self.close()?;
        fs::rename(&self.path, target)
    }

    /// Put the complete file at `target` only when that path is free.
    pub(crate) fn place_new(mut self, target: &Path) -> io::Result<()> {
        self.close()?;
        fs::hard_link(&self.path, target)
    }

    fn close(&mut self) -> io::Result<()> {
        self.file.take().map_or(Ok(()), |file| file.sync_all())
    }
}

impl Write for TemporaryFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.file
            .as_mut()
            .ok_or_else(|| io::Error::other("the temporary file is closed"))?
            .write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.as_mut().map_or(Ok(()), Write::flush)
    }
}

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        // Close the file first. Windows does not remove an open file.
        self.file = None;
        // After a rename there is no file at this path.
        let _ = fs::remove_file(&self.path);
    }
}

/// Write `bytes` to `target` through a temporary file and a rename. A failed
/// write leaves an existing file at `target` as it was.
///
/// # Errors
///
/// Gives an `io::Error` when the write or the rename fails.
pub fn write_file(target: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temporary = TemporaryFile::beside(target)?;
    temporary.write_all(bytes)?;
    temporary.replace(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_write_keeps_a_user_file_with_the_temporary_suffix() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.xml.studio-tmp"), b"user").unwrap();
        write_file(&dir.path().join("a.xml"), b"one").unwrap();
        write_file(&dir.path().join("a.xml"), b"two").unwrap();
        assert_eq!(names(dir.path()), ["a.xml", "a.xml.studio-tmp"]);
        assert_eq!(fs::read(dir.path().join("a.xml")).unwrap(), b"two");
        assert_eq!(
            fs::read(dir.path().join("a.xml.studio-tmp")).unwrap(),
            b"user"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_replaced_file_keeps_its_permissions() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("a.mp3");
        fs::write(&target, b"one").unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
        write_file(&target, b"two").unwrap();
        let mode = fs::metadata(&target).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn a_failed_write_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().unwrap();
        // A file cannot replace a folder.
        fs::create_dir(dir.path().join("a.xml")).unwrap();
        assert!(write_file(&dir.path().join("a.xml"), b"one").is_err());
        assert_eq!(names(dir.path()), ["a.xml"]);
    }

    #[test]
    fn a_new_file_does_not_replace_a_file_at_its_path() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("a.xml");
        let place = |bytes: &[u8]| {
            let mut temporary = TemporaryFile::beside(&target).unwrap();
            temporary.write_all(bytes).unwrap();
            temporary.place_new(&target)
        };
        place(b"one").unwrap();
        let error = place(b"two").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(names(dir.path()), ["a.xml"]);
        assert_eq!(fs::read(&target).unwrap(), b"one");
    }

    #[test]
    fn a_target_name_of_the_maximum_length_is_permitted() {
        let dir = tempfile::tempdir().unwrap();
        let name = "a".repeat(255);
        write_file(&dir.path().join(&name), b"one").unwrap();
        assert_eq!(names(dir.path()), [name]);
    }
}
