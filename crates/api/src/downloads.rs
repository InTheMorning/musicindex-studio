//! The download queue (ADR 0204 items 6 to 12).
//!
//! Two worker threads download remote library files into the library. A
//! worker locks the workspace for short steps, which include recording
//! the version of a partial file. A download writes only to the library.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::time::Duration;

use serde::Serialize;
use studio_core::collection::{FeedId, LibraryFileId};
use studio_core::download::{self, DownloadErrorKind};
use studio_core::inventory::Hosts;
use studio_core::library::Library;
use studio_core::web::{FileTransfer, WebError};

use crate::workspace::Workspace;

/// The number of worker threads (ADR 0204 item 7).
const WORKERS: usize = 2;

/// How long an idle worker waits before it examines the workspace again.
const IDLE_WAIT: Duration = Duration::from_millis(500);

/// The state of a download in the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum State {
    /// The download waits for a worker.
    Queued,
    /// A worker transfers the file.
    Running,
    /// The download failed. The message says why.
    Failed,
}

/// The progress of one download, as the queue keeps it in memory.
#[derive(Debug, Clone)]
pub(crate) struct Progress {
    /// The feed of the library file.
    pub(crate) feed_id: FeedId,
    /// The state.
    pub(crate) state: State,
    /// The bytes that are in the partial file.
    pub(crate) bytes: u64,
    /// The size of the complete file, when Studio knows it.
    pub(crate) total: Option<u64>,
    /// The reason of a failure.
    pub(crate) message: Option<String>,
    stop: Arc<AtomicBool>,
}

#[derive(Debug, Default)]
struct Inner {
    /// The files that wait for a worker, in order.
    jobs: VecDeque<LibraryFileId>,
    /// The progress of each file in the queue, by library file ID.
    entries: HashMap<i64, Progress>,
    /// The files that a worker transfers now, so that two workers never
    /// write the same partial file.
    active: HashSet<i64>,
    copy_groups: HashMap<i64, CopyGroup>,
    /// True after the first start of the workers.
    started: bool,
}

#[derive(Debug)]
struct CopyGroup {
    feed_id: FeedId,
    target: studio_core::collection::ConnectorId,
    files: HashSet<i64>,
}

struct Prepared {
    hosts: Hosts,
    library: Library,
    source: download::Source,
    max: u64,
    min_free: u64,
    part: PathBuf,
    version: Option<String>,
}

impl Prepared {
    fn read(w: &Workspace, file: LibraryFileId) -> Result<Option<Self>, String> {
        let row = w.collection.library_file(file).map_err(|e| e.to_string())?;
        if row.local {
            w.collection
                .remove_download(file)
                .map_err(|e| e.to_string())?;
            return Ok(None);
        }
        let hosts = w.hosts().map_err(|e| format!("{e:?}"))?;
        let library = w.library().map_err(|e| format!("{e:?}"))?;
        let feed = w.collection.feed(row.feed_id).map_err(|e| e.to_string())?;
        let folder = feed
            .folder
            .ok_or_else(|| format!("feed {} has no release folder", row.feed_id.0))?;
        let source = download::source_of(&w.collection, &hosts, &row)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "the file has no copy on a host and no address".to_owned())?;
        download::check_limits(&w.collection, &library, row.size).map_err(|e| e.to_string())?;
        let max = download::max_file_bytes(&w.collection).map_err(|e| e.to_string())?;
        let min_free = download::min_free_bytes(&w.collection).map_err(|e| e.to_string())?;
        let (part, version) =
            download::part_path(&w.collection, &library, &folder, row.id, &source)
                .map_err(|e| e.to_string())?;
        if let Some(rules) = &w.rules {
            rules.check_storage().map_err(|e| e.coded())?;
        }
        Ok(Some(Self {
            hosts,
            library,
            source,
            max,
            min_free,
            part,
            version,
        }))
    }
}

/// The queue of downloads. The workspace keeps it in an `Arc`.
#[derive(Debug)]
pub(crate) struct DownloadQueue {
    inner: Mutex<Inner>,
    wake: Condvar,
    /// The workspace of the router. The workers lock it for short steps.
    /// The reference is weak, so a dropped router lets the workers end.
    workspace: Mutex<Option<Weak<Mutex<Workspace>>>>,
}

impl DownloadQueue {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(Inner::default()),
            wake: Condvar::new(),
            workspace: Mutex::new(None),
        })
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Give the queue the workspace of the router. Workers start when
    /// downloads wait already, for example after a restart.
    pub(crate) fn attach(self: &Arc<Self>, workspace: &Arc<Mutex<Workspace>>) {
        *self
            .workspace
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Arc::downgrade(workspace));
        if !self.inner().jobs.is_empty() {
            self.start_workers();
        }
    }

    /// Put a file in the queue. Gives false, and does nothing, when the
    /// file is queued or running already. A failed file goes in again.
    pub(crate) fn add(self: &Arc<Self>, file: LibraryFileId, feed_id: FeedId, total: u64) -> bool {
        {
            let mut inner = self.inner();
            if inner
                .entries
                .get(&file.0)
                .is_some_and(|entry| entry.state != State::Failed)
            {
                return false;
            }
            inner.entries.insert(
                file.0,
                Progress {
                    feed_id,
                    state: State::Queued,
                    bytes: 0,
                    total: (total > 0).then_some(total),
                    message: None,
                    stop: Arc::new(AtomicBool::new(false)),
                },
            );
            inner.jobs.push_back(file);
        }
        self.start_workers();
        self.wake.notify_one();
        true
    }

    /// Place the successful files of a copied release on its file host.
    pub(crate) fn add_copy_group(
        &self,
        feed_id: FeedId,
        target: studio_core::collection::ConnectorId,
        files: impl IntoIterator<Item = LibraryFileId>,
    ) {
        let files: HashSet<i64> = files.into_iter().map(|file| file.0).collect();
        if files.is_empty() {
            return;
        }
        self.inner().copy_groups.insert(
            feed_id.0,
            CopyGroup {
                feed_id,
                target,
                files,
            },
        );
    }

    /// Stop a download, and remove its file from the copy group of its release.
    /// The worker removes a file whose transfer is active.
    pub(crate) fn stop_file(&self, w: &Workspace, file: LibraryFileId) {
        self.stop(file);
        let active = self.inner().active.contains(&file.0);
        if !active {
            self.finish_copy_group(w, file);
        }
    }

    /// Stop a download and take it out of the queue. The partial file stays.
    fn stop(&self, file: LibraryFileId) {
        let mut inner = self.inner();
        if let Some(entry) = inner.entries.remove(&file.0) {
            entry.stop.store(true, Ordering::Relaxed);
        }
        inner.jobs.retain(|job| *job != file);
    }

    /// The download of a file, when the queue has it.
    pub(crate) fn get(&self, file: LibraryFileId) -> Option<Progress> {
        self.inner().entries.get(&file.0).cloned()
    }

    /// Each download in the queue, with its library file ID.
    pub(crate) fn entries(&self) -> Vec<(i64, Progress)> {
        let mut all: Vec<_> = self
            .inner()
            .entries
            .iter()
            .map(|(id, entry)| (*id, entry.clone()))
            .collect();
        all.sort_by_key(|(id, _)| *id);
        all
    }

    fn start_workers(self: &Arc<Self>) {
        let attached = self
            .workspace
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some();
        if !attached {
            return;
        }
        {
            let mut inner = self.inner();
            if inner.started {
                return;
            }
            inner.started = true;
        }
        for _ in 0..WORKERS {
            let queue = Arc::clone(self);
            std::thread::spawn(move || queue.work());
        }
    }

    /// The next file for a worker. Gives `None` when the workspace is gone.
    fn next(&self) -> Option<(LibraryFileId, Arc<AtomicBool>)> {
        let mut inner = self.inner();
        loop {
            self.workspace()?;
            let position = inner
                .jobs
                .iter()
                .position(|job| !inner.active.contains(&job.0));
            if let Some(position) = position {
                let file = inner.jobs.remove(position)?;
                if let Some(entry) = inner.entries.get(&file.0) {
                    let stop = Arc::clone(&entry.stop);
                    inner.active.insert(file.0);
                    return Some((file, stop));
                }
                // The user stopped the download while it waited.
                continue;
            }
            inner = self
                .wake
                .wait_timeout(inner, IDLE_WAIT)
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .0;
        }
    }

    fn workspace(&self) -> Option<Arc<Mutex<Workspace>>> {
        self.workspace
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .and_then(Weak::upgrade)
    }

    fn work(self: Arc<Self>) {
        while let Some((file, stop)) = self.next() {
            let mut released = false;
            if let Some(workspace) = self.workspace() {
                let done = self.download(&workspace, file, &stop);
                if let Ok(w) = workspace.lock() {
                    let superseded = self
                        .inner()
                        .entries
                        .get(&file.0)
                        .is_some_and(|entry| !Arc::ptr_eq(&entry.stop, &stop));
                    if !superseded {
                        // The entry stays until the copy plan has run (ADR 0291 item 3).
                        self.finish_copy_group(&w, file);
                        let mut inner = self.inner();
                        if done
                            && inner
                                .entries
                                .get(&file.0)
                                .is_some_and(|entry| Arc::ptr_eq(&entry.stop, &stop))
                        {
                            inner.entries.remove(&file.0);
                        }
                    }
                    // Release the file before the workspace. `stop_file` then removes a
                    // later download of the file from its copy group.
                    self.inner().active.remove(&file.0);
                    released = true;
                }
            }
            // After the release, a different worker can own the file.
            if !released {
                self.inner().active.remove(&file.0);
            }
            self.wake.notify_all();
        }
    }

    fn finish_copy_group(&self, w: &Workspace, file: LibraryFileId) {
        let group = {
            let mut inner = self.inner();
            let Some(feed_id) = inner
                .copy_groups
                .iter()
                .find_map(|(id, group)| group.files.contains(&file.0).then_some(*id))
            else {
                return;
            };
            let Some(group) = inner.copy_groups.get_mut(&feed_id) else {
                return;
            };
            group.files.remove(&file.0);
            if !group.files.is_empty() {
                return;
            }
            inner.copy_groups.remove(&feed_id)
        };
        if let Some(group) = group {
            // The downloaded files stay in the library when the plan fails,
            // and the draft keeps the addresses of the source (ADR 0291 item 4).
            if let Err(error) = crate::routes::finish_copy_files(w, group.feed_id, group.target) {
                eprintln!(
                    "studio: the files of a copied release were not put on the file host: {error:?}"
                );
            }
        }
    }

    fn update(
        &self,
        file: LibraryFileId,
        stop: &Arc<AtomicBool>,
        change: impl FnOnce(&mut Progress),
    ) {
        if let Some(entry) = self.inner().entries.get_mut(&file.0)
            && Arc::ptr_eq(&entry.stop, stop)
        {
            change(entry);
        }
    }

    fn progress(&self, file: LibraryFileId, stop: &Arc<AtomicBool>, done: u64, total: Option<u64>) {
        self.update(file, stop, |entry| {
            entry.bytes = done;
            entry.total = total.or(entry.total);
        });
    }

    /// Record a download error in memory and in the collection. Gives `false`.
    fn fail(
        &self,
        workspace: &Arc<Mutex<Workspace>>,
        file: LibraryFileId,
        stop: &Arc<AtomicBool>,
        message: &str,
    ) -> bool {
        if let Ok(w) = workspace.lock() {
            self.update(file, stop, |entry| {
                let _ = w.collection.fail_download(file, message);
                entry.state = State::Failed;
                entry.message = Some(message.to_owned());
            });
        }
        false
    }

    /// One download, from the source to `download::finish`. Gives `true`
    /// when the file is in the library, and the caller then removes its entry.
    fn download(
        &self,
        workspace: &Arc<Mutex<Workspace>>,
        file: LibraryFileId,
        stop: &Arc<AtomicBool>,
    ) -> bool {
        // Step 1: with the lock, read the source and the limits.
        let prepared = {
            let w = match workspace.lock() {
                Ok(w) if !stop.load(Ordering::Relaxed) => w,
                _ => return false,
            };
            self.update(file, stop, |entry| entry.state = State::Running);
            Prepared::read(&w, file)
                .map(|prepared| prepared.map(|prepared| (prepared, w.web.clone(), w.rules.clone())))
        };
        let (
            Prepared {
                hosts,
                library,
                source,
                max,
                min_free,
                part,
                version,
            },
            web,
            rules,
        ) = match prepared {
            Ok(Some(prepared)) => prepared,
            Ok(None) => return true,
            Err(message) => return self.fail(workspace, file, stop, &message),
        };

        // Step 2: transfer the bytes. Lock the workspace to record the version.
        // On the server, check storage after each 8 MiB (ADR 0204 item 43).
        let full = AtomicBool::new(false);
        let mut counted = 0_u64;
        let result = download::fetch(
            &hosts,
            &web,
            &source,
            &part,
            FileTransfer {
                max_bytes: max,
                min_free_bytes: min_free,
                version: version.as_deref(),
                record_version: &mut |version| {
                    let w = workspace
                        .lock()
                        .map_err(|error| WebError::record_version(error.to_string()))?;
                    if stop.load(Ordering::Relaxed) {
                        return Err(WebError::record_version("The download stopped."));
                    }
                    download::record_version(&w.collection, file, version)
                },
                progress: &mut |done, total| {
                    self.progress(file, stop, done, total);
                    if let Some(rules) = &rules
                        && done.saturating_sub(counted) >= crate::workspace::STORAGE_CHECK_BYTES
                    {
                        counted = done;
                        if rules.check_storage().is_err() {
                            full.store(true, Ordering::Relaxed);
                            stop.store(true, Ordering::Relaxed);
                        }
                    }
                },
                stop,
            },
        );
        if full.load(Ordering::Relaxed) {
            let _ = std::fs::remove_file(&part);
            self.update(file, stop, |entry| entry.bytes = 0);
            let message = crate::workspace::storage_full().coded();
            return self.fail(workspace, file, stop, &message);
        }
        match result {
            Err(error) if error.kind() == DownloadErrorKind::Stopped => return false,
            Err(error) => {
                if error.kind() == DownloadErrorKind::NoSpace {
                    // The partial file uses the space that the setting keeps free.
                    let _ = std::fs::remove_file(&part);
                    self.update(file, stop, |entry| entry.bytes = 0);
                }
                return self.fail(workspace, file, stop, &error.to_string());
            }
            Ok(_) => {}
        }

        // Step 3: with no lock, read the size and the SHA-256. A large
        // file takes some seconds, and other requests must not wait.
        let facts = match download::hash_part(&part) {
            Ok(facts) => facts,
            Err(error) => return self.fail(workspace, file, stop, &error.to_string()),
        };

        // Step 4: with the lock, move the bytes to their name and record them.
        let finished = {
            let w = match workspace.lock() {
                Ok(w) if !stop.load(Ordering::Relaxed) => w,
                _ => return false,
            };
            w.collection
                .library_file(file)
                .map_err(|e| e.to_string())
                .and_then(|row| {
                    download::finish(&w.collection, &library, &row, &part, &facts)
                        .map_err(|e| e.to_string())
                })
        };
        finished.map_or_else(
            |message| self.fail(workspace, file, stop, &message),
            |()| true,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_download_waits_while_the_previous_transfer_is_active() {
        let rule = "Finding 260. Keep one active transfer for each file.";
        let dir = tempfile::tempdir().unwrap();
        let workspace = Arc::new(Mutex::new(Workspace::open(dir.path()).unwrap()));
        let queue = DownloadQueue::new();
        let feed = FeedId(1);
        let file = LibraryFileId(1);
        let other = LibraryFileId(2);

        assert!(queue.add(file, feed, 0), "{rule}");
        // Select the jobs directly with no worker threads.
        *queue.workspace.lock().unwrap() = Some(Arc::downgrade(&workspace));
        queue.inner().started = true;
        let (first, old_stop) = queue.next().expect(rule);
        assert_eq!(first, file, "{rule}");
        queue.stop(file);
        assert!(queue.add(file, feed, 0), "{rule}");
        assert!(queue.add(other, feed, 0), "{rule}");
        assert_eq!(queue.next().expect(rule).0, other, "{rule}");

        queue.inner().active.remove(&file.0);
        let (next, stop) = queue.next().expect(rule);
        assert_eq!(next, file, "{rule}");
        assert!(!Arc::ptr_eq(&old_stop, &stop), "{rule}");
    }

    #[test]
    fn a_file_that_stops_while_it_waits_leaves_its_copy_group() {
        let rule = "Finding 261. The other files of a copied release go to the file host.";
        let dir = tempfile::tempdir().unwrap();
        let workspace = Workspace::open(dir.path()).unwrap();
        let queue = DownloadQueue::new();
        let feed = FeedId(1);
        let [waits, active] = [1, 2].map(LibraryFileId);
        queue.add(waits, feed, 0);
        queue.add(active, feed, 0);
        queue.add_copy_group(
            feed,
            studio_core::collection::ConnectorId(1),
            [waits, active],
        );
        queue.inner().active.insert(active.0);

        queue.stop_file(&workspace, active);
        assert_eq!(queue.inner().copy_groups[&feed.0].files.len(), 2, "{rule}");
        queue.stop_file(&workspace, waits);
        let left = queue.inner().copy_groups[&feed.0].files.clone();
        assert_eq!(left, HashSet::from([active.0]), "{rule}");
        queue.finish_copy_group(&workspace, active);
        assert!(queue.inner().copy_groups.is_empty(), "{rule}");
    }
}
