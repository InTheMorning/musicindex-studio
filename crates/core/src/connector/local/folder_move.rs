//! Checked folder moves for a local file host (ADR 0348 items 1 to 4).

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::text::{self, Value};
use musicindex_language::Language;

use super::{
    Connector, ConnectorError, ConnectorErrorKind, Expected, LocalFolder, Stamp, io_error, listed,
    sha256_file,
};

/// The paths and the message for a folder move
#[derive(Debug, serde::Serialize)]
pub struct FolderMovePlan {
    /// Each file path, relative to the folder.
    pub paths: Vec<String>,
    /// The message that the Edit sheet shows.
    pub message: String,
}

impl LocalFolder {
    /// Plan a move of each file to the same path in `root`, with its message
    /// in `language`
    ///
    /// # Errors
    ///
    /// Returns an error for overlapping folders, unreadable paths, symbolic links, or a different destination file.
    pub fn plan_folder_move(
        &self,
        root: &Path,
        language: Language,
    ) -> Result<FolderMovePlan, ConnectorError> {
        let paths = self.folder_move_paths(root)?;
        let message = if paths.is_empty() {
            text::text(language, "folder-move-no-files", &[])
        } else {
            text::text(
                language,
                "folder-move-files",
                &[("count", Value::count(paths.len()))],
            )
        };
        Ok(FolderMovePlan { paths, message })
    }

    /// Give each file path that a move to `root` copies, after the checks of
    /// the two folders.
    fn folder_move_paths(&self, root: &Path) -> Result<Vec<String>, ConnectorError> {
        let old = resolved(&self.root)?;
        let new = resolved(root)?;
        match fs::metadata(&new) {
            Ok(meta) if !meta.is_dir() => {
                return Err(ConnectorError::new(
                    ConnectorErrorKind::InvalidConfig,
                    text::message("error-folder-move-not-folder", &[]),
                ));
            }
            Ok(_) => (),
            Err(error) if error.kind() == ErrorKind::NotFound => (),
            Err(error) => return Err(io_error(&new, &error)),
        }
        let paths = if old == new {
            Vec::new()
        } else {
            if old.starts_with(&new) || new.starts_with(&old) {
                return Err(ConnectorError::new(
                    ConnectorErrorKind::InvalidConfig,
                    text::message("error-folder-move-contains", &[]),
                ));
            }
            let paths = all_paths(&old)?;
            let target = Self::new(new, self.base_url.clone());
            for path in &paths {
                let destination = target.full_path(path)?;
                check_destination(&destination)?;
                if destination.exists() {
                    let source = self.full_path(path)?;
                    if sha256_file(&source).map_err(|e| io_error(&source, &e))?
                        != sha256_file(&destination).map_err(|e| io_error(&destination, &e))?
                    {
                        return Err(ConnectorError::new(
                            ConnectorErrorKind::Conflict,
                            text::message(
                                "error-folder-move-different",
                                &[("path", Value::Text(path))],
                            ),
                        ));
                    }
                }
            }
            paths
        };
        Ok(paths)
    }

    /// Copy each file to the same path in `root`, and compare each copy
    ///
    /// The source files stay. Save the new folder, then call
    /// [`CopiedFolder::remove_sources`]. A failure before that step leaves
    /// the source files and the earlier folder as they were.
    ///
    /// # Errors
    ///
    /// Gives an error when Studio cannot plan, copy or compare a file, or
    /// when a source file changed during the copy.
    pub fn copy_to_folder(&self, root: &Path) -> Result<CopiedFolder<'_>, ConnectorError> {
        let paths = self.folder_move_paths(root)?;
        let target = Self::new(resolved(root)?, self.base_url.clone());
        fs::create_dir_all(&target.root).map_err(|error| io_error(&target.root, &error))?;
        let mut originals = Vec::new();
        for path in &paths {
            let source = self.full_path(path)?;
            let mut reader = fs::File::open(&source).map_err(|e| io_error(&source, &e))?;
            let meta = reader.metadata().map_err(|e| io_error(&source, &e))?;
            let hash = sha256_file(&source).map_err(|e| io_error(&source, &e))?;
            let destination = target.full_path(path)?;
            check_destination(&destination)?;
            if !destination.exists() {
                target.write_from(path, &mut reader, meta.len(), &Expected::Absent)?;
            }
            if sha256_file(&destination).map_err(|e| io_error(&destination, &e))? != hash {
                return Err(ConnectorError::new(
                    ConnectorErrorKind::Conflict,
                    text::message("error-folder-move-copy", &[("path", Value::Text(path))]),
                ));
            }
            originals.push((path.clone(), listed(path.clone(), &meta).stamp, hash));
        }
        // Compare each source again before the caller saves the new folder.
        for (path, stamp, hash) in &originals {
            let source = self.full_path(path)?;
            if self.stat(path)?.as_ref().map(|file| &file.stamp) != Some(stamp)
                || sha256_file(&source).map_err(|e| io_error(&source, &e))? != *hash
            {
                return Err(ConnectorError::new(
                    ConnectorErrorKind::Conflict,
                    text::message("error-folder-move-source", &[("path", Value::Text(path))]),
                ));
            }
        }
        Ok(CopiedFolder {
            source: self,
            originals,
        })
    }
}

/// The compared copies of a folder move. The source files stay until
/// [`CopiedFolder::remove_sources`].
#[derive(Debug)]
pub struct CopiedFolder<'a> {
    source: &'a LocalFolder,
    originals: Vec<(String, Stamp, String)>,
}

impl CopiedFolder<'_> {
    /// Delete each source file. A file that changed after the copy stays.
    ///
    /// # Errors
    ///
    /// Gives the first error. Studio tries each other file before it returns.
    pub fn remove_sources(self) -> Result<(), ConnectorError> {
        let mut first = None;
        for (path, stamp, _) in &self.originals {
            if let Err(error) = self.source.delete(path, stamp) {
                first.get_or_insert(error);
            }
        }
        first.map_or(Ok(()), Err)
    }
}

fn resolved(path: &Path) -> Result<PathBuf, ConnectorError> {
    match path.canonicalize() {
        Ok(path) => Ok(path),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let parent = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty());
            let name = path.file_name().ok_or_else(|| io_error(path, &error))?;
            Ok(resolved(parent.unwrap_or_else(|| Path::new(".")))?.join(name))
        }
        Err(error) => Err(io_error(path, &error)),
    }
}

fn check_destination(path: &Path) -> Result<(), ConnectorError> {
    for ancestor in path.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(ConnectorError::new(
                    ConnectorErrorKind::InvalidPath,
                    text::message(
                        "error-folder-move-link",
                        &[("path", Value::Text(&ancestor.display().to_string()))],
                    ),
                ));
            }
            Ok(_) => (),
            Err(error) if error.kind() == ErrorKind::NotFound => (),
            Err(error) => return Err(io_error(ancestor, &error)),
        }
    }
    Ok(())
}

fn all_paths(root: &Path) -> Result<Vec<String>, ConnectorError> {
    let mut paths = Vec::new();
    let mut folders = vec![(root.to_owned(), String::new())];
    while let Some((folder, prefix)) = folders.pop() {
        for entry in fs::read_dir(&folder).map_err(|e| io_error(&folder, &e))? {
            let entry = entry.map_err(|e| io_error(&folder, &e))?;
            let name = entry.file_name().into_string().map_err(|_| {
                ConnectorError::new(
                    ConnectorErrorKind::InvalidPath,
                    text::message("error-folder-move-name", &[]),
                )
            })?;
            let path = format!("{prefix}{name}");
            let kind = entry.file_type().map_err(|e| io_error(&entry.path(), &e))?;
            if kind.is_dir() {
                folders.push((entry.path(), format!("{path}/")));
            } else if kind.is_file() {
                paths.push(path);
            } else {
                return Err(ConnectorError::new(
                    ConnectorErrorKind::InvalidPath,
                    text::message("error-folder-move-kind", &[("path", Value::Text(&path))]),
                ));
            }
        }
    }
    paths.sort();
    Ok(paths)
}
