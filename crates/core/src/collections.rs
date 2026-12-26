//! The collections of the desktop app (ADR 0149).
//!
//! The default data folder holds each collection in `collections/{folder}/`.
//! The file `collections.json` gives the names and the collection that is
//! open. Each collection is one complete data folder, with its own vault. A
//! server has no such list. This module has only file work and SQLite.

use std::fmt;
use std::path::{Path, PathBuf};

use rusqlite::OptionalExtension as _;
use serde::{Deserialize, Serialize};

use crate::account_archive::{LibraryPolicy, clear_queues, reset_library_root};
use crate::collection::{AccountCounts, Collection};
use crate::default_name::DefaultName;
use crate::text::{self, Message, Value};

/// The folder of the first collection.
pub const MAIN_FOLDER: &str = "main";
/// The name of the first collection (ADR 0149 item 2).
pub const MAIN_NAME: &str = DefaultName::MainCollection.stored();
/// The file with the list. The move at the first start writes it last, so
/// the file also tells that the move is complete.
const LIST_FILE: &str = "collections.json";
const COLLECTIONS: &str = "collections";
const LIBRARY: &str = "library";
const DATABASE: &str = "collection.sqlite";
/// The lock of a data folder. `studio-desktop` owns its use.
const LOCK_FILE: &str = "studio.lock";
/// The entries of the default data folder that stay in it at the move. The
/// choice for a close of the window belongs to the app, not to a collection.
const STAY_IN_ROOT: [&str; 5] = [
    LOCK_FILE,
    COLLECTIONS,
    LIST_FILE,
    "collections.json.new",
    "window-close",
];
/// The entries of a collection that a copy leaves out: temporary work, the
/// grant vaults and the database, which the copy makes with SQLite.
const NOT_IN_COPY: [&str; 8] = [
    LOCK_FILE,
    DATABASE,
    "collection.sqlite-wal",
    "collection.sqlite-shm",
    "grants",
    "import-staging",
    "imports",
    "incoming",
];
/// The longest name of a collection, in characters.
const MAX_NAME: usize = 60;

/// The kind of a [`CollectionsError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CollectionsErrorKind {
    /// The name is empty or too long.
    InvalidName,
    /// A different collection has this name.
    NameTaken,
    /// No collection has this folder.
    NotFound,
    /// The operation does not apply to this collection (ADR 0176 item 3).
    Refused,
    /// The move at the first start found a file at its destination.
    MoveConflict,
    /// A file or SQLite failed.
    Io,
}

/// An error of the collections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionsError {
    kind: CollectionsErrorKind,
    message: Message,
}

impl CollectionsError {
    /// An error of `kind` with `message`.
    #[must_use]
    pub fn new(kind: CollectionsErrorKind, message: impl Into<Message>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    fn io(path: &Path, error: &dyn fmt::Display) -> Self {
        Self::new(
            CollectionsErrorKind::Io,
            format!("{}: {error}", path.display()),
        )
    }

    /// The message, with the text that the UI shows when it has one.
    #[must_use]
    pub fn message(&self) -> Message {
        self.message.clone()
    }

    /// The kind of the error.
    #[must_use]
    pub fn kind(&self) -> CollectionsErrorKind {
        self.kind
    }
}

impl fmt::Display for CollectionsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for CollectionsError {}

/// One collection of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionEntry {
    /// The name of its folder in `collections/`.
    pub folder: String,
    /// The name that the user gave.
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ListFile {
    open: String,
    collections: Vec<CollectionEntry>,
}

/// The collections in one default data folder.
#[derive(Debug, Clone)]
pub struct Collections {
    root: PathBuf,
}

impl Collections {
    /// The collections in the default data folder `root`. The call does no
    /// file work.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    fn read(&self) -> Result<ListFile, CollectionsError> {
        let path = self.root.join(LIST_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| CollectionsError::io(&path, &e))?;
        serde_json::from_str(&text).map_err(|e| CollectionsError::io(&path, &e))
    }

    fn write(&self, list: &ListFile) -> Result<(), CollectionsError> {
        write_list(&self.root, list)
    }

    /// The folder of a collection.
    #[must_use]
    pub fn folder(&self, folder: &str) -> PathBuf {
        self.root.join(COLLECTIONS).join(folder)
    }

    /// The list of the collections, in the sequence of their start.
    ///
    /// # Errors
    ///
    /// Gives an error when the list file cannot be read.
    pub fn list(&self) -> Result<Vec<CollectionEntry>, CollectionsError> {
        Ok(self.read()?.collections)
    }

    /// The folder name of the collection that is open.
    ///
    /// # Errors
    ///
    /// Gives an error when the list file cannot be read.
    pub fn open(&self) -> Result<String, CollectionsError> {
        Ok(self.read()?.open)
    }

    /// Select the collection that opens at the next start (ADR 0149 item 14).
    ///
    /// # Errors
    ///
    /// Gives `NotFound` for an unknown folder, and `Io` when the write fails.
    pub fn set_open(&self, folder: &str) -> Result<(), CollectionsError> {
        let mut list = self.read()?;
        if !list.collections.iter().any(|c| c.folder == folder) {
            return Err(not_found(folder));
        }
        folder.clone_into(&mut list.open);
        self.write(&list)
    }

    /// The count of the feeds of a collection, or 0 when it has no database.
    ///
    /// # Errors
    ///
    /// Gives `Io` when SQLite fails.
    pub fn feed_count(&self, folder: &str) -> Result<u64, CollectionsError> {
        let path = self.folder(folder).join(DATABASE);
        // An access error is not a collection with no database.
        if !path
            .try_exists()
            .map_err(|e| CollectionsError::io(&path, &e))?
        {
            return Ok(0);
        }
        let db = rusqlite::Connection::open_with_flags(
            &path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(|e| CollectionsError::io(&path, &e))?;
        db.busy_timeout(std::time::Duration::from_millis(250))
            .map_err(|e| CollectionsError::io(&path, &e))?;
        let count: i64 = db
            .query_row("SELECT COUNT(*) FROM feeds", [], |r| r.get(0))
            .map_err(|e| CollectionsError::io(&path, &e))?;
        Ok(u64::try_from(count).unwrap_or(0))
    }

    /// Make a new collection, with no vault and no feed (ADR 0149 item 7).
    ///
    /// # Errors
    ///
    /// Gives `InvalidName` or `NameTaken` for the name, and `Io` when a file
    /// fails.
    pub fn create(&self, name: &str) -> Result<CollectionEntry, CollectionsError> {
        let mut list = self.read()?;
        let name = checked_name(&list, None, name)?;
        let folder = free_folder(&self.root, &list, &name);
        let path = self.folder(&folder);
        private_folder(&path)?;
        // A new collection keeps its library in its own folder, so that it
        // shares no release folder with a different collection.
        let database = path.join(DATABASE);
        Collection::open(&database)
            .and_then(|db| db.set_setting("library_root", &serde_json::json!(LIBRARY)))
            .map_err(|e| CollectionsError::io(&database, &e))?;
        let entry = CollectionEntry { folder, name };
        list.collections.push(entry.clone());
        self.write(&list)?;
        Ok(entry)
    }

    /// The size in bytes of a copy of the collection in `source` (ADR 0149
    /// item 9). The size includes a library outside that folder.
    ///
    /// # Errors
    ///
    /// Gives `Io` when a file or SQLite fails.
    pub fn copy_size(&self, source: &Path) -> Result<u64, CollectionsError> {
        let mut total = folder_size(source, &NOT_IN_COPY)?;
        let database = source.join(DATABASE);
        if let Ok(meta) = std::fs::metadata(&database) {
            total += meta.len();
        }
        if let Some(library) = outer_library(source)? {
            total += folder_size(&library, &[])?;
        }
        Ok(total)
    }

    /// Copy the collection in `source` to a new collection (ADR 0149 items 8
    /// to 10). The copy keeps the vault, so it has the passphrase of its
    /// source. It holds no connected app, no show grant and no queued
    /// announcement. A library outside `source` goes into the copy. The list
    /// changes last, and a failure removes the new folder.
    ///
    /// # Errors
    ///
    /// Gives `InvalidName` or `NameTaken` for the name, and `Io` when a file
    /// or SQLite fails.
    pub fn copy(&self, source: &Path, name: &str) -> Result<CollectionEntry, CollectionsError> {
        let mut list = self.read()?;
        let name = checked_name(&list, None, name)?;
        let folder = free_folder(&self.root, &list, &name);
        let path = self.folder(&folder);
        private_folder(&path)?;
        if let Err(error) = fill_copy(source, &path) {
            let _ = std::fs::remove_dir_all(&path);
            return Err(error);
        }
        let entry = CollectionEntry { folder, name };
        list.collections.push(entry.clone());
        self.write(&list)?;
        Ok(entry)
    }

    /// Remove a collection and its local files (ADR 0176 items 1 and 3).
    /// Nothing changes on a file host. The list changes first, so a stop
    /// leaves an unused folder and no entry with no folder.
    ///
    /// # Errors
    ///
    /// Gives `Refused` for the open collection and for a folder that a shell
    /// holds. Gives `NotFound` for an unknown folder, and `Io` when a file
    /// fails.
    pub fn delete(&self, folder: &str) -> Result<(), CollectionsError> {
        let mut list = self.read()?;
        if folder == list.open {
            return Err(refused(text::message("error-collection-delete-open", &[])));
        }
        let before = list.collections.len();
        list.collections.retain(|c| c.folder != folder);
        if list.collections.len() == before {
            return Err(not_found(folder));
        }
        let path = self.folder(folder);
        if is_held(&path) {
            return Err(refused(text::message("error-collection-used", &[])));
        }
        self.write(&list)?;
        std::fs::remove_dir_all(&path).map_err(|e| CollectionsError::io(&path, &e))
    }

    /// Change the name of a collection (ADR 0176 item 5). The folder does
    /// not change, and the open collection can change its name.
    ///
    /// # Errors
    ///
    /// Gives `InvalidName` or `NameTaken` for the name, `NotFound` for an
    /// unknown folder, and `Io` when the write fails.
    pub fn rename(&self, folder: &str, name: &str) -> Result<CollectionEntry, CollectionsError> {
        let mut list = self.read()?;
        let name = checked_name(&list, Some(folder), name)?;
        let entry = list
            .collections
            .iter_mut()
            .find(|c| c.folder == folder)
            .ok_or_else(|| not_found(folder))?;
        entry.name = name;
        let entry = entry.clone();
        self.write(&list)?;
        Ok(entry)
    }

    /// Replace the files of a collection that is not open (ADR 0176 items 2
    /// and 8). `fill` puts the new files in a new, empty folder. A `fill`
    /// that fails removes the new folder and changes nothing. After a good
    /// `fill`, one write of the list file moves the entry to the new folder,
    /// and then the previous folder goes. The name stays.
    ///
    /// # Errors
    ///
    /// Gives `Refused` for the open collection and for a folder that a shell
    /// holds. Gives `NotFound` for an unknown folder, the error of `fill`,
    /// and `Io` when a file fails.
    pub fn replace(
        &self,
        folder: &str,
        fill: impl FnOnce(&Path) -> Result<(), CollectionsError>,
    ) -> Result<CollectionEntry, CollectionsError> {
        self.replace_with_steps(folder, fill, &mut |_| Ok(()))
    }

    /// [`Collections::replace`] with a call before the list write (step 1)
    /// and before the removal of the previous folder (step 2), so that a
    /// test can stop at each step.
    fn replace_with_steps(
        &self,
        folder: &str,
        fill: impl FnOnce(&Path) -> Result<(), CollectionsError>,
        step: &mut dyn FnMut(usize) -> std::io::Result<()>,
    ) -> Result<CollectionEntry, CollectionsError> {
        let mut list = self.read()?;
        if folder == list.open {
            return Err(refused(text::message("error-collection-replace-open", &[])));
        }
        let index = list
            .collections
            .iter()
            .position(|c| c.folder == folder)
            .ok_or_else(|| not_found(folder))?;
        let previous = self.folder(folder);
        if is_held(&previous) {
            return Err(refused(text::message("error-collection-used", &[])));
        }
        let name = list.collections[index].name.clone();
        let new_folder = free_folder(&self.root, &list, &name);
        let path = self.folder(&new_folder);
        private_folder(&path)?;
        let filled = fill(&path).and_then(|()| {
            step(1).map_err(|e| CollectionsError::io(&path, &e))?;
            list.collections[index].folder.clone_from(&new_folder);
            self.write(&list)
        });
        if let Err(error) = filled {
            let _ = std::fs::remove_dir_all(&path);
            return Err(error);
        }
        // The list names the new folder now. A stop here leaves the previous
        // folder, which no entry names. Studio does not delete it.
        step(2).map_err(|e| CollectionsError::io(&previous, &e))?;
        std::fs::remove_dir_all(&previous).map_err(|e| CollectionsError::io(&previous, &e))?;
        Ok(list.collections[index].clone())
    }

    /// The counts of a collection that Studio reads with no write and no
    /// migration, for the sheet of an export. A collection with no database
    /// has no counts.
    ///
    /// # Errors
    ///
    /// Gives `Io` when SQLite fails.
    pub fn account_counts(&self, folder: &str) -> Result<AccountCounts, CollectionsError> {
        let path = self.folder(folder).join(DATABASE);
        let none = AccountCounts {
            feeds: 0,
            drafts: 0,
            versions: 0,
            people: 0,
        };
        if !path.exists() {
            return Ok(none);
        }
        let fail = |e: rusqlite::Error| CollectionsError::io(&path, &e);
        let db = rusqlite::Connection::open_with_flags(
            &path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(fail)?;
        let count = |table: &str| -> Result<u64, CollectionsError> {
            if !table_exists(&db, table).map_err(fail)? {
                return Ok(0);
            }
            let n: i64 = db
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .map_err(fail)?;
            Ok(u64::try_from(n).unwrap_or(0))
        };
        Ok(AccountCounts {
            feeds: count("feeds")?,
            drafts: count("drafts")?,
            versions: count("snapshots")?,
            people: count("people")?,
        })
    }

    /// The library folder that the archive of a collection holds: a library
    /// outside its folder, or `library/` in it.
    ///
    /// # Errors
    ///
    /// Gives `Io` when SQLite fails.
    pub fn archive_library(&self, folder: &str) -> Result<PathBuf, CollectionsError> {
        let path = self.folder(folder);
        Ok(outer_library(&path)?.unwrap_or_else(|| path.join(LIBRARY)))
    }
}

/// Make the list and do the move of a new version, then give the folder of
/// the collection that is open (ADR 0149 items 1 to 3). The caller holds the
/// lock of `root`. A complete move changes nothing.
///
/// # Errors
///
/// Gives `MoveConflict` when a file is at its destination, and `Io` when a
/// file or SQLite fails. Studio deletes nothing, and the next start continues.
pub fn prepare(root: &Path) -> Result<PathBuf, CollectionsError> {
    prepare_with_steps(root, &mut |_| Ok(()))
}

/// [`prepare`] with a call before each step, so that a test can stop the
/// move at each step.
fn prepare_with_steps(
    root: &Path,
    step: &mut dyn FnMut(usize) -> std::io::Result<()>,
) -> Result<PathBuf, CollectionsError> {
    let collections = Collections::new(root);
    if root.join(LIST_FILE).exists() {
        let open = collections.open()?;
        return Ok(collections.folder(&open));
    }
    let mut count = 0;
    let mut next = |path: &Path| {
        count += 1;
        step(count).map_err(|e| CollectionsError::io(path, &e))
    };
    let main = collections.folder(MAIN_FOLDER);
    next(root)?;
    private_folder(root)?;
    private_folder(&root.join(COLLECTIONS))?;
    private_folder(&main)?;
    let entries = std::fs::read_dir(root).map_err(|e| CollectionsError::io(root, &e))?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| CollectionsError::io(root, &e))?;
        let name = entry.file_name();
        if !STAY_IN_ROOT.iter().any(|keep| name == *keep) {
            names.push(name);
        }
    }
    names.sort();
    // Each rename is complete or absent, so the next start moves the rest.
    for name in names {
        let from = root.join(&name);
        let to = main.join(&name);
        if to.exists() {
            return Err(CollectionsError::new(
                CollectionsErrorKind::MoveConflict,
                format!(
                    "Studio could not move {} because {} exists. Studio deleted nothing.",
                    from.display(),
                    to.display()
                ),
            ));
        }
        next(&from)?;
        std::fs::rename(&from, &to).map_err(|e| CollectionsError::io(&from, &e))?;
    }
    next(root)?;
    change_stored_paths(root, &main)?;
    next(root)?;
    write_list(
        root,
        &ListFile {
            open: MAIN_FOLDER.to_owned(),
            collections: vec![CollectionEntry {
                folder: MAIN_FOLDER.to_owned(),
                name: MAIN_NAME.to_owned(),
            }],
        },
    )?;
    Ok(main)
}

/// Change each stored absolute path into `root`, after the move to `main`
/// (ADR 0149 item 3). The call can run again with no change. A path outside
/// `root` stays.
fn change_stored_paths(root: &Path, main: &Path) -> Result<(), CollectionsError> {
    let path = main.join(DATABASE);
    if !path.exists() {
        return Ok(());
    }
    let fail = |e: rusqlite::Error| CollectionsError::io(&path, &e);
    let db = rusqlite::Connection::open(&path).map_err(fail)?;
    let moved = |text: &str| -> Option<PathBuf> {
        let old = Path::new(text);
        // The folder of a collection is below `root`, so a changed path
        // does not change again.
        if !old.is_absolute() || old.starts_with(main) {
            return None;
        }
        old.strip_prefix(root).ok().map(Path::to_path_buf)
    };
    if table_exists(&db, "settings").map_err(fail)? {
        let value: Option<String> = db
            .query_row(
                "SELECT value FROM settings WHERE key = 'library_root'",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(fail)?;
        let old = value.and_then(|text| serde_json::from_str::<String>(&text).ok());
        if let Some(inside) = old.as_deref().and_then(moved) {
            // A library in the data folder is a relative path (ADR 0262 item 1).
            let text = inside.to_string_lossy().into_owned();
            db.execute(
                "UPDATE settings SET value = ?1 WHERE key = 'library_root'",
                [serde_json::Value::from(text).to_string()],
            )
            .map_err(fail)?;
        }
    }
    if table_exists(&db, "connectors").map_err(fail)? {
        let rows: Vec<(i64, String)> = {
            let mut statement = db
                .prepare("SELECT id, config FROM connectors")
                .map_err(fail)?;
            let found = statement
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(fail)?;
            found.collect::<Result<_, _>>().map_err(fail)?
        };
        for (id, config) in rows {
            let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&config) else {
                continue;
            };
            let inside = value
                .get("root")
                .and_then(serde_json::Value::as_str)
                .and_then(moved);
            if let Some(inside) = inside {
                value["root"] = main.join(inside).to_string_lossy().into_owned().into();
                db.execute(
                    "UPDATE connectors SET config = ?1 WHERE id = ?2",
                    rusqlite::params![value.to_string(), id],
                )
                .map_err(fail)?;
            }
        }
    }
    Ok(())
}

fn table_exists(db: &rusqlite::Connection, name: &str) -> rusqlite::Result<bool> {
    db.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [name],
        |r| r.get(0),
    )
}

/// Write the list file in one step.
fn write_list(root: &Path, list: &ListFile) -> Result<(), CollectionsError> {
    let path = root.join(LIST_FILE);
    let new = root.join("collections.json.new");
    let text = serde_json::to_string_pretty(list).map_err(|e| CollectionsError::io(&path, &e))?;
    std::fs::write(&new, text).map_err(|e| CollectionsError::io(&new, &e))?;
    std::fs::rename(&new, &path).map_err(|e| CollectionsError::io(&path, &e))
}

/// Make a folder with the mode 0700 (ADR 0104 item 2).
fn private_folder(path: &Path) -> Result<(), CollectionsError> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder
        .create(path)
        .map_err(|e| CollectionsError::io(path, &e))
}

fn not_found(folder: &str) -> CollectionsError {
    CollectionsError::new(
        CollectionsErrorKind::NotFound,
        format!("no collection has the folder {folder}"),
    )
}

fn refused(message: impl Into<Message>) -> CollectionsError {
    CollectionsError::new(CollectionsErrorKind::Refused, message)
}

/// The trimmed name, when it is valid and free. `own` is the folder of the
/// collection that gets the name, so that it can keep its name.
fn checked_name(
    list: &ListFile,
    own: Option<&str>,
    name: &str,
) -> Result<String, CollectionsError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME {
        return Err(CollectionsError::new(
            CollectionsErrorKind::InvalidName,
            text::message(
                "error-collection-name-length",
                &[("max", Value::Text(&MAX_NAME.to_string()))],
            ),
        ));
    }
    let wanted = crate::people::normal_name(name);
    if list
        .collections
        .iter()
        .any(|c| Some(c.folder.as_str()) != own && crate::people::normal_name(&c.name) == wanted)
    {
        return Err(CollectionsError::new(
            CollectionsErrorKind::NameTaken,
            text::message("error-collection-name-taken", &[]),
        ));
    }
    Ok(name.to_owned())
}

/// A folder name from `name` that no collection and no file uses.
fn free_folder(root: &Path, list: &ListFile, name: &str) -> String {
    let plain: String = musicindex_search::name_order::fold_marks(name)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let plain = plain
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let base = if plain.is_empty() {
        "collection".to_owned()
    } else {
        plain
    };
    let free = |folder: &str| {
        !list.collections.iter().any(|c| c.folder == folder)
            && !root.join(COLLECTIONS).join(folder).exists()
    };
    if free(&base) {
        return base;
    }
    (2..=u32::MAX)
        .map(|n| format!("{base}-{n}"))
        .find(|folder| free(folder))
        .unwrap_or(base)
}

/// True when a shell holds the lock of this folder.
fn is_held(path: &Path) -> bool {
    let Ok(file) = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path.join(LOCK_FILE))
    else {
        return false;
    };
    matches!(file.try_lock(), Err(std::fs::TryLockError::WouldBlock))
}

/// The library of a collection when it is outside the folder of that
/// collection.
fn outer_library(source: &Path) -> Result<Option<PathBuf>, CollectionsError> {
    let path = source.join(DATABASE);
    if !path.exists() {
        return Ok(None);
    }
    let fail = |e: rusqlite::Error| CollectionsError::io(&path, &e);
    let db =
        rusqlite::Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(fail)?;
    if !table_exists(&db, "settings").map_err(fail)? {
        return Ok(None);
    }
    let value: Option<String> = db
        .query_row(
            "SELECT value FROM settings WHERE key = 'library_root'",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(fail)?;
    let root = value
        .and_then(|text| serde_json::from_str::<String>(&text).ok())
        .map(PathBuf::from)
        .filter(|root| root.is_absolute() && !root.starts_with(source));
    Ok(root)
}

fn fill_copy(source: &Path, target: &Path) -> Result<(), CollectionsError> {
    let outer = outer_library(source)?;
    copy_folder(source, target, &NOT_IN_COPY)?;
    let database = source.join(DATABASE);
    if database.exists() {
        // The source can be open, so SQLite makes the copy.
        let fail = |e: rusqlite::Error| CollectionsError::io(&database, &e);
        let db = rusqlite::Connection::open_with_flags(
            &database,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(fail)?;
        let new = target.join(DATABASE);
        db.execute("VACUUM INTO ?1", [new.to_string_lossy().as_ref()])
            .map_err(fail)?;
        if let Some(library) = &outer {
            let into = target.join(LIBRARY);
            private_folder(&into)?;
            copy_folder(library, &into, &[])?;
        }
        clear_queues(target).map_err(|e| CollectionsError::io(target, &e))?;
        reset_library_root(target, LibraryPolicy::Relative)
            .map_err(|e| CollectionsError::io(target, &e))?;
        clear_apps(&new)?;
    }
    Ok(())
}

/// Remove the connected apps and the grants of a copy (ADR 0149 item 10).
fn clear_apps(path: &Path) -> Result<(), CollectionsError> {
    let fail = |e: rusqlite::Error| CollectionsError::io(path, &e);
    let db = rusqlite::Connection::open(path).map_err(fail)?;
    for table in [
        "app_events",
        "grant_writes",
        "draft_grants",
        "show_grants",
        "feed_grants",
        "connected_apps",
    ] {
        if table_exists(&db, table).map_err(fail)? {
            db.execute(&format!("DELETE FROM {table}"), [])
                .map_err(fail)?;
        }
    }
    Ok(())
}

fn copy_folder(from: &Path, to: &Path, leave_out: &[&str]) -> Result<(), CollectionsError> {
    let entries = std::fs::read_dir(from).map_err(|e| CollectionsError::io(from, &e))?;
    for entry in entries {
        let entry = entry.map_err(|e| CollectionsError::io(from, &e))?;
        let name = entry.file_name();
        if leave_out.iter().any(|skip| name == *skip) {
            continue;
        }
        let source = entry.path();
        let target = to.join(&name);
        let kind = entry
            .file_type()
            .map_err(|e| CollectionsError::io(&source, &e))?;
        if kind.is_dir() {
            private_folder(&target)?;
            copy_folder(&source, &target, &[])?;
        } else if kind.is_file() {
            std::fs::copy(&source, &target).map_err(|e| CollectionsError::io(&source, &e))?;
        }
        // A link goes outside the folder, so a copy leaves it out.
    }
    Ok(())
}

fn folder_size(folder: &Path, leave_out: &[&str]) -> Result<u64, CollectionsError> {
    let mut total = 0;
    let entries = std::fs::read_dir(folder).map_err(|e| CollectionsError::io(folder, &e))?;
    for entry in entries {
        let entry = entry.map_err(|e| CollectionsError::io(folder, &e))?;
        if leave_out.iter().any(|skip| entry.file_name() == *skip) {
            continue;
        }
        let meta = entry
            .metadata()
            .map_err(|e| CollectionsError::io(&entry.path(), &e))?;
        if meta.is_dir() {
            total += folder_size(&entry.path(), &[])?;
        } else {
            total += meta.len();
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A default data folder of an earlier version: a real database, a vault
    /// file, a library file and a local file host in the data folder.
    fn old_folder(root: &Path) {
        std::fs::create_dir_all(root.join("library/release")).unwrap();
        std::fs::create_dir_all(root.join("hosted")).unwrap();
        std::fs::write(root.join("vault.json"), "vault").unwrap();
        std::fs::write(root.join("library/release/a.mp3"), "audio").unwrap();
        std::fs::write(root.join("window-close"), "tray").unwrap();
        std::fs::write(root.join(LOCK_FILE), "").unwrap();
        let db = Collection::open(&root.join(DATABASE)).unwrap();
        db.set_setting(
            "library_root",
            &serde_json::json!(root.join("library").to_string_lossy()),
        )
        .unwrap();
        drop(db);
        let raw = rusqlite::Connection::open(root.join(DATABASE)).unwrap();
        raw.execute(
            "INSERT INTO connectors (kind, name, config, created_at)
             VALUES ('local', 'Home', ?1, 1), ('local', 'Far', ?2, 1)",
            [
                serde_json::json!({ "root": root.join("hosted").to_string_lossy() }).to_string(),
                serde_json::json!({ "root": "/elsewhere/music" }).to_string(),
            ],
        )
        .unwrap();
    }

    fn check_moved(root: &Path) {
        let main = root.join("collections/main");
        assert_eq!(
            std::fs::read_to_string(main.join("vault.json")).unwrap(),
            "vault"
        );
        assert_eq!(
            std::fs::read_to_string(main.join("library/release/a.mp3")).unwrap(),
            "audio"
        );
        assert!(!root.join("vault.json").exists());
        assert!(!root.join(DATABASE).exists());
        assert_eq!(
            std::fs::read_to_string(root.join("window-close")).unwrap(),
            "tray",
            "ADR 0149: the choice for a close belongs to the app."
        );
        let db = Collection::open(&main.join(DATABASE)).unwrap();
        assert_eq!(
            db.library_root().unwrap().unwrap(),
            main.join("library"),
            "ADR 0149 item 3: the library path must follow the move."
        );
        drop(db);
        let raw = rusqlite::Connection::open(main.join(DATABASE)).unwrap();
        let configs: Vec<String> = raw
            .prepare("SELECT config FROM connectors ORDER BY id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert!(
            configs[0].contains(main.join("hosted").to_str().unwrap()),
            "ADR 0149 item 3: a file host in the data folder must follow the move: {}",
            configs[0]
        );
        assert!(configs[1].contains("/elsewhere/music"));
    }

    #[test]
    fn the_move_gives_collections_main_and_a_second_start_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        old_folder(dir.path());
        let open = prepare(dir.path()).unwrap();
        assert_eq!(open, dir.path().join("collections/main"));
        check_moved(dir.path());
        let list = Collections::new(dir.path()).list().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, MAIN_NAME);
        let before = std::fs::read_to_string(dir.path().join(LIST_FILE)).unwrap();
        assert_eq!(prepare(dir.path()).unwrap(), open);
        check_moved(dir.path());
        assert_eq!(
            std::fs::read_to_string(dir.path().join(LIST_FILE)).unwrap(),
            before
        );
    }

    #[test]
    fn a_stop_at_each_step_of_the_move_completes_at_the_next_start() {
        for stops in 0.. {
            let dir = tempfile::tempdir().unwrap();
            old_folder(dir.path());
            let result = prepare_with_steps(dir.path(), &mut |step| {
                if step == stops + 1 {
                    Err(std::io::Error::other("stopped"))
                } else {
                    Ok(())
                }
            });
            if result.is_ok() {
                assert!(stops > 4, "the move must have more steps: {stops}");
                return;
            }
            assert!(
                !dir.path().join(LIST_FILE).exists(),
                "ADR 0149 item 3: the list comes after each other step."
            );
            prepare(dir.path()).unwrap();
            check_moved(dir.path());
        }
    }

    #[test]
    fn a_file_at_the_destination_stops_the_move_and_deletes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        old_folder(dir.path());
        std::fs::create_dir_all(dir.path().join("collections/main")).unwrap();
        std::fs::write(dir.path().join("collections/main/vault.json"), "other").unwrap();
        let error = prepare(dir.path()).unwrap_err();
        assert_eq!(error.kind(), CollectionsErrorKind::MoveConflict);
        assert_eq!(
            std::fs::read_to_string(dir.path().join("vault.json")).unwrap(),
            "vault"
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("collections/main/vault.json")).unwrap(),
            "other"
        );
        assert!(!dir.path().join(LIST_FILE).exists());
    }

    #[test]
    fn a_new_install_gets_an_empty_main_collection() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("new");
        assert_eq!(prepare(&root).unwrap(), root.join("collections/main"));
        assert!(root.join("collections/main").is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn the_folders_have_the_mode_0700() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("new");
        prepare(&root).unwrap();
        let made = Collections::new(&root).create("Test").unwrap();
        for path in [
            root.join("collections"),
            root.join("collections/main"),
            root.join("collections").join(made.folder),
        ] {
            let bits = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(bits, 0o700, "ADR 0104 item 2: {}", path.display());
        }
    }

    fn ready() -> (tempfile::TempDir, Collections) {
        let dir = tempfile::tempdir().unwrap();
        prepare(dir.path()).unwrap();
        let collections = Collections::new(dir.path());
        (dir, collections)
    }

    #[test]
    fn a_new_collection_has_its_own_empty_folder_and_a_free_name() {
        let (_dir, collections) = ready();
        let made = collections.create("  Test: new start ").unwrap();
        assert_eq!(made.name, "Test: new start");
        assert_eq!(made.folder, "test-new-start");
        assert!(collections.folder(&made.folder).is_dir());
        assert!(!collections.folder(&made.folder).join("vault.json").exists());
        let db = Collection::open(&collections.folder(&made.folder).join(DATABASE)).unwrap();
        assert_eq!(
            db.library_root().unwrap().unwrap(),
            collections.folder(&made.folder).join(LIBRARY),
            "A new collection must share no library with a different collection."
        );
        drop(db);
        assert_eq!(collections.feed_count(&made.folder).unwrap(), 0);
        assert_eq!(
            collections.create("test: new START").unwrap_err().kind(),
            CollectionsErrorKind::NameTaken
        );
        assert_eq!(
            collections.create("  ").unwrap_err().kind(),
            CollectionsErrorKind::InvalidName
        );
        let same_folder = collections.create("Test new start").unwrap();
        assert_eq!(same_folder.folder, "test-new-start-2");
        let accented = collections.create("Édith").unwrap();
        assert_eq!(accented.folder, "edith");
        assert_eq!(
            collections.create("édith").unwrap_err().kind(),
            CollectionsErrorKind::NameTaken
        );
        let symbols = collections.create("★").unwrap();
        assert_eq!(symbols.folder, "collection");
    }

    #[test]
    fn a_copy_keeps_the_vault_and_holds_no_app_grant_or_queue() {
        let (dir, collections) = ready();
        let main = collections.folder(MAIN_FOLDER);
        let mut vault = crate::vault::OpenVault::create("correct horse battery").unwrap();
        vault.set_device_wrapper("test-device", &[7; 32]).unwrap();
        std::fs::write(main.join("vault.json"), vault.file().to_json()).unwrap();
        std::fs::create_dir_all(main.join("grants")).unwrap();
        std::fs::write(main.join("grants/1.json"), "grant").unwrap();
        std::fs::create_dir_all(main.join("library/r")).unwrap();
        std::fs::write(main.join("library/r/a.mp3"), "audio").unwrap();
        std::fs::write(main.join(LOCK_FILE), "").unwrap();
        let db = Collection::open(&main.join(DATABASE)).unwrap();
        db.set_setting("library_root", &serde_json::json!("library"))
            .unwrap();
        drop(db);
        let raw = rusqlite::Connection::open(main.join(DATABASE)).unwrap();
        for table in ["connected_apps", "feed_grants", "announcements"] {
            let columns: Vec<(String, String)> = raw
                .prepare(&format!("PRAGMA table_info({table})"))
                .unwrap()
                .query_map([], |r| Ok((r.get(1)?, r.get(2)?)))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            let names: Vec<&str> = columns.iter().map(|c| c.0.as_str()).collect();
            let values: Vec<String> = columns
                .iter()
                .map(|(name, kind)| match (name.as_str(), kind.as_str()) {
                    ("state", _) => "'waiting'".to_owned(),
                    (_, "INTEGER") => "1".to_owned(),
                    _ => "'x'".to_owned(),
                })
                .collect();
            raw.execute("PRAGMA foreign_keys = OFF", []).ok();
            raw.execute(
                &format!(
                    "INSERT INTO {table} ({}) VALUES ({})",
                    names.join(", "),
                    values.join(", ")
                ),
                [],
            )
            .unwrap();
        }
        drop(raw);
        let size = collections.copy_size(&main).unwrap();
        assert!(size > 10, "the size must count the files: {size}");
        let made = collections.copy(&main, "Test: 4 releases").unwrap();
        let copy = collections.folder(&made.folder);
        let copied_vault = crate::vault::VaultFile::load(&copy.join("vault.json")).unwrap();
        assert_eq!(
            copied_vault.device_id(),
            Some("test-device"),
            "a copy keeps the local device wrapper"
        );
        assert!(
            copied_vault
                .clone()
                .open_with_device_secret(&[7; 32])
                .is_ok()
        );
        assert!(
            copied_vault
                .open_with_passphrase("correct horse battery")
                .is_ok()
        );
        assert_eq!(
            std::fs::read_to_string(copy.join("library/r/a.mp3")).unwrap(),
            "audio"
        );
        assert!(!copy.join("grants").exists(), "ADR 0149 item 10");
        assert!(!copy.join(LOCK_FILE).exists());
        let raw = rusqlite::Connection::open(copy.join(DATABASE)).unwrap();
        for table in [
            "connected_apps",
            "show_grants",
            "feed_grants",
            "announcements",
        ] {
            let count: i64 = raw
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, 0, "ADR 0149 item 10: {table}");
        }
        drop(raw);
        let source: i64 = rusqlite::Connection::open(main.join(DATABASE))
            .unwrap()
            .query_row("SELECT COUNT(*) FROM connected_apps", [], |r| r.get(0))
            .unwrap();
        assert_eq!(source, 1, "the source must not change");
        drop(dir);
    }

    #[test]
    fn a_library_outside_the_source_goes_into_the_copy() {
        let (_dir, collections) = ready();
        let main = collections.folder(MAIN_FOLDER);
        let outside = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(outside.path().join("r")).unwrap();
        std::fs::write(outside.path().join("r/a.mp3"), "audio").unwrap();
        let db = Collection::open(&main.join(DATABASE)).unwrap();
        db.set_setting(
            "library_root",
            &serde_json::json!(outside.path().to_string_lossy()),
        )
        .unwrap();
        drop(db);
        assert!(collections.copy_size(&main).unwrap() >= 5);
        let made = collections.copy(&main, "Copy").unwrap();
        let copy = collections.folder(&made.folder);
        assert_eq!(
            std::fs::read_to_string(copy.join("library/r/a.mp3")).unwrap(),
            "audio"
        );
        let db = Collection::open(&copy.join(DATABASE)).unwrap();
        assert_eq!(db.library_root().unwrap().unwrap(), copy.join("library"));
        assert!(outside.path().join("r/a.mp3").exists());
    }

    #[test]
    fn a_delete_removes_main_when_a_different_collection_is_open() {
        let (dir, collections) = ready();
        let other = collections.create("Other").unwrap();
        let open = collections.create("Open").unwrap();
        collections.set_open(&open.folder).unwrap();
        let main = collections.folder(MAIN_FOLDER);
        std::fs::write(main.join("vault.json"), "main").unwrap();
        std::fs::write(collections.folder(&other.folder).join("vault.json"), "keep").unwrap();
        assert_eq!(
            collections.delete(&open.folder).unwrap_err().kind(),
            CollectionsErrorKind::Refused,
            "ADR 0176 item 3"
        );
        assert_eq!(
            collections.delete("nothing").unwrap_err().kind(),
            CollectionsErrorKind::NotFound
        );
        collections.delete(MAIN_FOLDER).unwrap();
        assert!(!main.exists(), "ADR 0176 item 1");
        assert!(
            collections
                .folder(&other.folder)
                .join("vault.json")
                .exists()
        );
        let names: Vec<String> = collections
            .list()
            .unwrap()
            .into_iter()
            .map(|c| c.name)
            .collect();
        assert_eq!(names, ["Other", "Open"]);
        assert_eq!(
            prepare(dir.path()).unwrap(),
            collections.folder(&open.folder),
            "ADR 0176 item 4: a start opens the entry that the list names"
        );
        assert!(!main.exists(), "ADR 0176 item 4: a start makes no main");
    }

    #[test]
    fn a_rename_changes_the_list_file_only() {
        let (dir, collections) = ready();
        let other = collections.create("Other").unwrap();
        let folders_before: Vec<_> = std::fs::read_dir(dir.path().join(COLLECTIONS))
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        let main = collections.rename(MAIN_FOLDER, "  Production ").unwrap();
        assert_eq!(main.name, "Production");
        assert_eq!(main.folder, MAIN_FOLDER);
        let mut folders_after: Vec<_> = std::fs::read_dir(dir.path().join(COLLECTIONS))
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        let mut folders_before = folders_before;
        folders_before.sort();
        folders_after.sort();
        assert_eq!(folders_before, folders_after, "ADR 0176 item 5");
        assert_eq!(collections.open().unwrap(), MAIN_FOLDER);
        // The same name in a different case is the name of the same entry.
        assert_eq!(
            collections.rename(MAIN_FOLDER, "PRODUCTION").unwrap().name,
            "PRODUCTION"
        );
        for (folder, name, kind) in [
            (MAIN_FOLDER, "other", CollectionsErrorKind::NameTaken),
            (MAIN_FOLDER, " ", CollectionsErrorKind::InvalidName),
            ("nothing", "New", CollectionsErrorKind::NotFound),
        ] {
            assert_eq!(collections.rename(folder, name).unwrap_err().kind(), kind);
        }
        assert_eq!(collections.list().unwrap()[1], other);
    }

    fn put_files(folder: &Path, vault: &str) {
        std::fs::write(folder.join("vault.json"), vault).unwrap();
        std::fs::create_dir_all(folder.join("library")).unwrap();
        std::fs::write(folder.join("library/a.xml"), vault).unwrap();
    }

    fn fill(vault: &str) -> impl FnOnce(&Path) -> Result<(), CollectionsError> + use<'_> {
        move |folder| {
            put_files(folder, vault);
            Ok(())
        }
    }

    fn closed_pair() -> (tempfile::TempDir, Collections, CollectionEntry) {
        let (dir, collections) = ready();
        let closed = collections.create("Closed").unwrap();
        put_files(&collections.folder(&closed.folder), "old");
        (dir, collections, closed)
    }

    #[test]
    fn a_replace_keeps_the_name_and_gives_the_entry_the_new_files() {
        let (_dir, collections, closed) = closed_pair();
        let made = collections.replace(&closed.folder, fill("new")).unwrap();
        assert_eq!(made.name, "Closed", "ADR 0176 item 8");
        assert_ne!(made.folder, closed.folder);
        let listed = collections.list().unwrap();
        assert_eq!(listed[1], made);
        assert_eq!(collections.open().unwrap(), MAIN_FOLDER);
        assert_eq!(
            std::fs::read_to_string(collections.folder(&made.folder).join("vault.json")).unwrap(),
            "new"
        );
        assert!(!collections.folder(&closed.folder).exists());
    }

    #[test]
    fn a_replace_with_a_bad_read_changes_nothing() {
        let (_dir, collections, closed) = closed_pair();
        let before = std::fs::read_to_string(collections.root.join(LIST_FILE)).unwrap();
        let error = collections
            .replace(&closed.folder, |path| {
                put_files(path, "partial");
                Err(CollectionsError::new(CollectionsErrorKind::Io, "bad file"))
            })
            .unwrap_err();
        assert_eq!(error.to_string(), "bad file");
        assert_eq!(
            std::fs::read_to_string(collections.root.join(LIST_FILE)).unwrap(),
            before
        );
        assert_eq!(
            std::fs::read_to_string(collections.folder(&closed.folder).join("vault.json")).unwrap(),
            "old"
        );
        let folders = std::fs::read_dir(collections.root.join(COLLECTIONS))
            .unwrap()
            .count();
        assert_eq!(folders, 2, "a bad read must leave no new folder");
    }

    #[test]
    fn a_replace_of_the_open_or_an_unknown_collection_is_refused() {
        let (_dir, collections, _closed) = closed_pair();
        let error = collections.replace(MAIN_FOLDER, fill("new")).unwrap_err();
        assert_eq!(
            error.kind(),
            CollectionsErrorKind::Refused,
            "ADR 0176 item 3"
        );
        let error = collections.replace("nothing", fill("new")).unwrap_err();
        assert_eq!(error.kind(), CollectionsErrorKind::NotFound);
    }

    #[test]
    fn a_stop_before_and_after_the_list_write_leaves_an_entry_with_a_complete_folder() {
        for stop in [1, 2] {
            let (_dir, collections, closed) = closed_pair();
            let result = collections.replace_with_steps(&closed.folder, fill("new"), &mut |step| {
                if step == stop {
                    Err(std::io::Error::other("stopped"))
                } else {
                    Ok(())
                }
            });
            assert!(result.is_err());
            let entry = collections.list().unwrap().remove(1);
            assert_eq!(entry.name, "Closed");
            let folder = collections.folder(&entry.folder);
            let vault = std::fs::read_to_string(folder.join("vault.json")).unwrap();
            let library = std::fs::read_to_string(folder.join("library/a.xml")).unwrap();
            let wanted = if stop == 1 { "old" } else { "new" };
            assert_eq!(
                (vault.as_str(), library.as_str()),
                (wanted, wanted),
                "stop {stop}"
            );
        }
    }

    #[test]
    fn a_delete_refuses_a_folder_that_a_shell_holds() {
        let (_dir, collections) = ready();
        let other = collections.create("Other").unwrap();
        let lock =
            std::fs::File::create(collections.folder(&other.folder).join(LOCK_FILE)).unwrap();
        lock.try_lock().unwrap();
        assert_eq!(
            collections.delete(&other.folder).unwrap_err().kind(),
            CollectionsErrorKind::Refused
        );
        assert!(collections.folder(&other.folder).exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_feed_count_that_studio_cannot_read_is_an_error_and_not_zero() {
        let (_dir, collections) = ready();
        let other = collections.create("Other").unwrap();
        let path = collections.folder(&other.folder).join(DATABASE);
        std::fs::remove_file(&path).ok();
        assert_eq!(collections.feed_count(&other.folder).unwrap(), 0);
        // A link to itself gives an error for each read of the file.
        std::os::unix::fs::symlink(&path, &path).unwrap();
        assert_eq!(
            collections.feed_count(&other.folder).unwrap_err().kind(),
            CollectionsErrorKind::Io
        );
    }

    #[test]
    fn set_open_selects_a_known_collection_only() {
        let (dir, collections) = ready();
        let other = collections.create("Other").unwrap();
        collections.set_open(&other.folder).unwrap();
        assert_eq!(
            prepare(dir.path()).unwrap(),
            collections.folder(&other.folder)
        );
        assert_eq!(
            collections.set_open("nothing").unwrap_err().kind(),
            CollectionsErrorKind::NotFound
        );
    }
}
