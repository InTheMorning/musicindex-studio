//! The reads of the feed check (ADR 0174 items 4 and 13 to 16).
//!
//! The module gathers the network facts of a feed and gives them as data.
//! It reads through [`FeedReader`] and [`FileReads`], so that a test sends
//! no request (ADR 0045). The real readers use the policy `Public`.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use musicindex_language::Language;
use serde::Serialize;

use crate::discover::ReadFailure;
use crate::feed::Feed;
use crate::feed_check::{self, Facts, Finding, IndexFacts, IndexLine, index_line};
use crate::move_link::{FeedBody, FeedReader, HopResult, OwnedDraftLinks, tag_chain};
use crate::musicindex::{IndexCopy, IndexFeed, IndexPresence, MusicIndex};
use crate::net::NetPolicy;
use crate::web::Web;

/// The number of bytes that two files must share to count as the same
/// file (ADR 0174 item 14).
pub const SAME_FILE_BYTES: u64 = 64 * 1024;

/// The most reads that run at the same time.
const WORKERS: usize = 8;

/// The first bytes of a file and its total size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    /// The total size of the file in bytes.
    pub total: u64,
    /// The first bytes of the file.
    pub first: Vec<u8>,
}

/// The reads of files that the check sends (ADR 0174 items 14 and 15).
pub trait FileReads: Send + Sync {
    /// Read the HTTP status of one file
    fn status(&self, url: &str) -> Option<u16> {
        self.facts(url).0
    }

    /// Read the status and size in one request.
    fn facts(&self, url: &str) -> (Option<u16>, Result<Option<u64>, String>);

    /// Ask the host of the file at `url` for its size with a `HEAD`
    /// request (ADR 0023 item 5). Gives none when the host gives no size.
    ///
    /// # Errors
    ///
    /// Gives the text of the failure when the read fails.
    fn size(&self, url: &str) -> Result<Option<u64>, String>;

    /// Read the first [`SAME_FILE_BYTES`] bytes of the file at `url` with a
    /// range request. Gives none when the server does not answer a range
    /// request with 206.
    ///
    /// # Errors
    ///
    /// Gives the text of the failure when the read fails.
    fn probe(&self, url: &str) -> Result<Option<Probe>, String>;
}

/// The real [`FileReads`]. It uses the policy `Public`, in both shells.
#[derive(Debug, Clone)]
pub struct WebFileReads {
    web: Web,
}

impl WebFileReads {
    /// A reader with the policy `Public`.
    #[must_use]
    pub fn public() -> Self {
        Self {
            web: Web::with_policy(&NetPolicy::public()),
        }
    }

    /// A reader with a client that the caller makes, for a test server.
    #[cfg(any(test, feature = "testing"))]
    #[must_use]
    pub fn with_web(web: Web) -> Self {
        Self { web }
    }
}

impl FileReads for WebFileReads {
    fn facts(&self, url: &str) -> (Option<u16>, Result<Option<u64>, String>) {
        match self.web.media_facts(url) {
            Ok(facts) => (Some(200), Ok(facts.length)),
            Err(error) => (error.status(), Err(error.to_string())),
        }
    }

    fn size(&self, url: &str) -> Result<Option<u64>, String> {
        self.web
            .media_facts(url)
            .map(|facts| facts.length)
            .map_err(|error| error.to_string())
    }

    fn probe(&self, url: &str) -> Result<Option<Probe>, String> {
        self.web
            .range_probe(url, SAME_FILE_BYTES)
            .map(|found| {
                found.map(|found| Probe {
                    total: found.total,
                    first: found.first,
                })
            })
            .map_err(|error| error.to_string())
    }
}

/// The reads of the index that the check sends (ADR 0175 item 1). Each
/// error is the address of the request that failed.
pub trait IndexReads: Send + Sync {
    /// The record of the feed with `guid`. Gives none when the index does
    /// not hold the feed.
    ///
    /// # Errors
    ///
    /// Gives the address of the request when the read fails.
    fn feed(&self, guid: &str) -> Result<Option<IndexFeed>, String>;

    /// The record of the feed with `guid`, or the reason that the index has
    /// none. The retire uses it to tell a GUID that a GUID change replaced
    /// from an absent feed (ADR 0131 item 6). The check does not use it. The
    /// default gives no replaced GUID.
    ///
    /// # Errors
    ///
    /// Gives the address of the request when the read fails.
    fn feed_presence(&self, guid: &str) -> Result<IndexPresence, String> {
        Ok(self
            .feed(guid)?
            .map_or(IndexPresence::Absent, IndexPresence::Held))
    }

    /// Each copy of the feed with `guid`. Gives none when the index does
    /// not hold the feed.
    ///
    /// # Errors
    ///
    /// Gives the address of the request when the read fails.
    fn copies(&self, guid: &str) -> Result<Option<Vec<IndexCopy>>, String>;
}

impl IndexReads for MusicIndex {
    fn feed(&self, guid: &str) -> Result<Option<IndexFeed>, String> {
        MusicIndex::feed(self, guid).map_err(|_| self.feed_address(guid))
    }

    fn feed_presence(&self, guid: &str) -> Result<IndexPresence, String> {
        MusicIndex::feed_presence(self, guid).map_err(|_| self.feed_address(guid))
    }

    fn copies(&self, guid: &str) -> Result<Option<Vec<IndexCopy>>, String> {
        self.feed_copies(guid)
            .map_err(|_| self.copies_address(guid))
    }
}

/// The network facts of a feed (ADR 0174 item 4).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NetworkFacts {
    /// The HTTP status of each missing file.
    pub missing_files: HashMap<String, u16>,
    /// The links that [`crate::move_link::check`] refused in this read.
    pub refused_links: Vec<String>,
    /// See [`Facts::content_lengths`].
    pub content_lengths: HashMap<String, u64>,
    /// See [`Facts::same_https`].
    pub same_https: HashSet<String>,
    /// See [`Facts::move_chain`].
    pub move_chain: Option<Vec<String>>,
    /// The addresses that Studio could not read (ADR 0174 item 16).
    pub unreadable: Vec<String>,
    /// What the index held for the feed, with the `podcast:guid` that the
    /// read used (ADR 0175 item 2). None when no read ran or a read failed.
    pub index: Option<(String, IndexFacts)>,
}

/// The `https` address of an `http` address, or none.
#[must_use]
pub fn https_of(url: &str) -> Option<String> {
    url.strip_prefix("http://")
        .map(|rest| format!("https://{rest}"))
}

/// The facts for the check: the local facts of `links`, and the last
/// network facts `net` when a read ran. A fact about an address that the
/// draft no longer names has no effect.
#[must_use]
pub fn facts_for(
    links: &OwnedDraftLinks,
    net: Option<&NetworkFacts>,
    link_targets: &[feed_check::LinkTarget],
) -> Facts {
    let mut refused_links = net.map(|n| n.refused_links.clone()).unwrap_or_default();
    // ADR 0126 condition 6 needs no read.
    if links.self_changed
        && let (Some(self_url), Some(url)) = (links.feed.self_url(), links.url.as_deref())
        && self_url != url
    {
        refused_links.push(self_url.to_owned());
    }
    let tag = links.feed.new_feed_url.as_deref();
    Facts {
        missing_files: net.map(|n| n.missing_files.clone()).unwrap_or_default(),
        link_targets: link_targets.to_vec(),
        public_address: links.url.clone(),
        refused_links,
        self_changed: links.self_changed,
        content_lengths: net.map(|n| n.content_lengths.clone()).unwrap_or_default(),
        same_https: net.map(|n| n.same_https.clone()).unwrap_or_default(),
        move_chain: net
            .and_then(|n| n.move_chain.clone())
            .filter(|chain| chain.first().map(String::as_str) == tag),
        index: index_of(net, links.feed.podcast_guid.as_deref()).cloned(),
        known_guid: None,
        read_guid: None,
    }
}

/// The index facts of `net` when they belong to `guid`.
fn index_of<'a>(net: Option<&'a NetworkFacts>, guid: Option<&str>) -> Option<&'a IndexFacts> {
    let (read_guid, facts) = net?.index.as_ref()?;
    (Some(read_guid.as_str()) == guid).then_some(facts)
}

/// The line under the rows (ADR 0175 item 10). `base_build_date` is the
/// `lastBuildDate` text of the feed that Studio last wrote. `hidden` is true
/// when the draft is hidden from apps.
#[must_use]
pub fn index_line_of(
    net: Option<&NetworkFacts>,
    guid: Option<&str>,
    base_build_date: Option<&str>,
    hidden: bool,
) -> Option<IndexLine> {
    index_line(index_of(net, guid), base_build_date, hidden)
}

/// Read what the index holds for the feed in `links` and add it to `net`
/// (ADR 0175 items 1 and 2). A feed with no `podcast:guid` sends no
/// request. A plain 404 gives facts with `held` false. A 404 with
/// `superseded_by` keeps the replacement GUID (ADR 0249 item 11). A failed
/// read gives its address in [`NetworkFacts::unreadable`]. A failed read of
/// copies keeps the feed record and gives no copies.
pub fn gather_index(links: &OwnedDraftLinks, reads: &dyn IndexReads, net: &mut NetworkFacts) {
    net.index = None;
    let Some(guid) = links.feed.podcast_guid.as_deref().filter(|g| !g.is_empty()) else {
        return;
    };
    let record = match reads.feed_presence(guid) {
        Ok(record) => record,
        Err(address) => {
            net.unreadable.push(address);
            return;
        }
    };
    let facts = match record {
        IndexPresence::Absent => IndexFacts::default(),
        IndexPresence::Superseded(new_guid) => IndexFacts {
            superseded_by: Some(new_guid),
            ..IndexFacts::default()
        },
        IndexPresence::Held(record) => {
            let copies = match reads.copies(guid) {
                Ok(copies) => copies.unwrap_or_default(),
                Err(address) => {
                    net.unreadable.push(address);
                    Vec::new()
                }
            };
            IndexFacts {
                held: true,
                superseded_by: None,
                feed_url: record.url,
                last_build_date: record.last_build_date,
                copies,
            }
        }
    };
    net.index = Some((guid.to_owned(), facts));
    net.unreadable.sort();
    net.unreadable.dedup();
}

/// The result of the check: the findings, and the addresses that Studio
/// could not read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CheckResult {
    /// The findings.
    pub findings: Vec<Finding>,
    /// The addresses that Studio could not read.
    pub unreadable: Vec<String>,
}

/// Check the draft in `links` with the last network facts `net`, the
/// known GUID and the GUID of the last read (ADR 0249 item 6). The
/// function sends no request.
#[must_use]
pub fn check_with(
    links: &OwnedDraftLinks,
    net: Option<&NetworkFacts>,
    link_targets: &[feed_check::LinkTarget],
    known_guid: Option<String>,
    read_guid: Option<String>,
    language: Language,
) -> CheckResult {
    let mut facts = facts_for(links, net, link_targets);
    facts.known_guid = known_guid;
    facts.read_guid = read_guid;
    CheckResult {
        findings: feed_check::check(&links.feed, &facts, language),
        unreadable: net.map(|n| n.unreadable.clone()).unwrap_or_default(),
    }
}

/// A [`FeedReader`] that keeps each answer, so that one gather reads an
/// address once.
struct Remembering<'a> {
    inner: &'a dyn FeedReader,
    kept: Mutex<HashMap<String, Result<FeedBody, ReadFailure>>>,
}

impl FeedReader for Remembering<'_> {
    fn read(&self, url: &str) -> Result<FeedBody, ReadFailure> {
        if let Some(answer) = self
            .kept
            .lock()
            .expect("the kept answers are not poisoned")
            .get(url)
        {
            return answer.clone();
        }
        let answer = self.inner.read(url);
        self.kept
            .lock()
            .expect("the kept answers are not poisoned")
            .insert(url.to_owned(), answer.clone());
        answer
    }

    fn wait_between_reads(&self) {
        self.inner.wait_between_reads();
    }
}

/// One read of the gather.
enum Job {
    File(String, bool),
    /// The `http` address, and its `https` address.
    SameFile(String),
}

/// What a job found.
enum Found {
    File(String, Option<u16>, Option<Result<Option<u64>, String>>),
    Same {
        url: String,
        same: bool,
        failed: Option<String>,
    },
}

/// File addresses below the final address, with their sizes if present in the area.
#[derive(Default)]
pub struct TemporaryFiles(HashMap<String, Option<u64>>);

impl TemporaryFiles {
    /// Find the files in the area before Studio reads the public site.
    ///
    /// # Errors
    ///
    /// Gives an error when Studio cannot read the feed or its file host.
    pub fn for_feed(
        collection: &crate::collection::Collection,
        hosts: &crate::inventory::Hosts,
        id: crate::collection::FeedId,
        feed: &Feed,
    ) -> Result<Self, crate::pipeline::PipelineError> {
        let row = collection.feed(id)?;
        let target = collection
            .draft_feed_move(id)?
            .map(|movement| movement.connector_id)
            .or(row.connector_id);
        let Some(target) = target else {
            return Ok(Self::default());
        };
        let Some(base) = crate::manual_upload::temporary_base(&collection.connector(target)?)
        else {
            return Ok(Self::default());
        };
        let base = crate::address::pending_host_address_move(collection, id)?
            .filter(|movement| movement.connector_id == target.0)
            .map_or(base, |movement| movement.base_url);
        let Ok(base) = url::Url::parse(&base) else {
            return Ok(Self::default());
        };
        let host = hosts.get(target)?;
        let mut local = HashMap::new();
        for url in crate::pipeline::feed_addresses(feed) {
            let Ok(address) = url::Url::parse(&url) else {
                continue;
            };
            if address.origin() != base.origin() {
                continue;
            }
            let Some(path) = address
                .path()
                .strip_prefix(base.path().trim_end_matches('/'))
                .and_then(|path| path.strip_prefix('/'))
            else {
                continue;
            };
            if !local.contains_key(url.as_ref()) {
                let size = temporary_path(path)
                    .and_then(|path| host.stat(&path).ok().flatten())
                    .map(|file| file.size);
                local.insert(url.into_owned(), size);
            }
        }
        Ok(Self(local))
    }

    /// Read each file that the area does not have. Update the missing file facts of Review.
    pub fn update_missing(&self, files: &dyn FileReads, missing: &mut HashMap<String, u16>) {
        let jobs = self
            .0
            .iter()
            .filter(|(_, size)| size.is_none())
            .map(|(url, _)| Job::File(url.clone(), false))
            .collect::<Vec<_>>();
        missing.retain(|url, _| !self.0.contains_key(url));
        for found in run_jobs(&jobs, files, self) {
            if let Found::File(url, Some(status @ (404 | 410)), _) = found {
                missing.insert(url, status);
            }
        }
    }
}

fn temporary_path(path: &str) -> Option<String> {
    path.split('/')
        .map(|segment| {
            let name = crate::remote::percent_decode(segment)?;
            (!name.is_empty()
                && !matches!(name.as_str(), "." | "..")
                && !name.contains(['/', '\\', '\0']))
            .then_some(name)
        })
        .collect::<Option<Vec<_>>>()
        .map(|parts| parts.join("/"))
}

/// Gather the network facts of the draft in `links`. Each failed read gives
/// no fact and one address in [`NetworkFacts::unreadable`].
#[must_use]
pub fn gather(
    links: &OwnedDraftLinks,
    feeds: &dyn FeedReader,
    files: &dyn FileReads,
) -> NetworkFacts {
    gather_with_temporary(links, feeds, files, &TemporaryFiles::default())
}

/// Gather the facts with file reads from the temporary area first.
#[must_use]
pub fn gather_with_temporary(
    links: &OwnedDraftLinks,
    feeds: &dyn FeedReader,
    files: &dyn FileReads,
    temporary: &TemporaryFiles,
) -> NetworkFacts {
    let mut net = NetworkFacts::default();
    let reader = Remembering {
        inner: feeds,
        kept: Mutex::default(),
    };
    gather_links(links, &reader, &mut net);
    let found = run_jobs(&jobs_of(&links.feed), files, temporary);
    for result in found {
        match result {
            Found::File(url, status, size) => {
                if let Some(status @ (404 | 410)) = status {
                    net.missing_files.insert(url, status);
                    continue;
                }
                if status.is_none_or(|status| status >= 400) {
                    net.unreadable.push(url.clone());
                }
                match size {
                    Some(Ok(Some(length))) => {
                        net.content_lengths.insert(url, length);
                    }
                    Some(Err(_)) => net.unreadable.push(url),
                    _ => {}
                }
            }
            Found::Same { url, same, failed } => {
                if same {
                    net.same_https.insert(url);
                }
                net.unreadable.extend(failed);
            }
        }
    }
    net.unreadable
        .retain(|url| !net.missing_files.contains_key(url));
    net.unreadable.sort();
    net.unreadable.dedup();
    net.refused_links.sort();
    net.refused_links.dedup();
    net
}

/// The refusals and the chain of the tag (ADR 0174 items 5 and 13).
fn gather_links(links: &OwnedDraftLinks, reader: &dyn FeedReader, net: &mut NetworkFacts) {
    let report = links.report(reader);
    if let Some(refusal) = &report.refusal {
        let count = match refusal.condition {
            crate::move_link::Condition::ConflictingNames => 2,
            _ => 1,
        };
        net.refused_links
            .extend(refusal.hops.iter().take(count).map(|hop| hop.url.clone()));
        push_failed_read(&refusal.hops, net);
        return;
    }
    let Some(tag) = links.feed.new_feed_url.as_deref() else {
        return;
    };
    if Some(tag) == links.url.as_deref() {
        return;
    }
    let chain = tag_chain(
        reader,
        links.feed.podcast_guid.as_deref(),
        tag,
        links.url.as_deref(),
    );
    if chain.stopped.is_none() {
        net.move_chain = Some(chain.urls());
    } else {
        net.refused_links.push(tag.to_owned());
        push_failed_read(&chain.hops, net);
    }
}

/// A chain that stops at a host that did not answer gives a failed read
/// (ADR 0174 item 16).
fn push_failed_read(hops: &[crate::move_link::Hop], net: &mut NetworkFacts) {
    if let Some(last) = hops.last()
        && matches!(
            last.result,
            HopResult::Unreachable | HopResult::ServerError | HopResult::Gone | HopResult::TooLarge
        )
    {
        net.unreadable.push(last.url.clone());
    }
}

/// Each file gets one status read. Podcast episodes get no file size read or HTTPS compare.
fn jobs_of(feed: &Feed) -> Vec<Job> {
    let mut jobs = Vec::new();
    let mut addresses = HashSet::new();
    for url in crate::pipeline::feed_addresses(feed) {
        if addresses.insert(url.to_string()) {
            jobs.push(Job::File(url.into_owned(), false));
        }
    }
    let mut seen = HashSet::new();
    let podcast = crate::medium_problem::is_podcast(feed.medium.as_deref());
    for entry in feed.items.iter().filter(|_| !podcast) {
        let Some(enclosure) = &entry.value.enclosure else {
            continue;
        };
        let Some(url) = enclosure.url.as_deref() else {
            continue;
        };
        let size = enclosure
            .length
            .as_deref()
            .and_then(|l| l.trim().parse::<u64>().ok())
            .unwrap_or(0);
        // The check compares a host size only with a size that the feed
        // gives.
        if size > 0
            && let Some(Job::File(_, size)) = jobs
                .iter_mut()
                .find(|job| matches!(job, Job::File(address, _) if address == url))
        {
            *size = true;
        }
        if url.starts_with("http://") && seen.insert(("same", url.to_owned())) {
            jobs.push(Job::SameFile(url.to_owned()));
        }
    }
    let rss = feed.rss_image.as_ref().and_then(|i| i.url.as_deref());
    for url in [feed.image.as_deref(), rss].into_iter().flatten() {
        if url.starts_with("http://") && seen.insert(("same", url.to_owned())) {
            jobs.push(Job::SameFile(url.to_owned()));
        }
    }
    jobs
}

/// Run the jobs with at most [`WORKERS`] reads at the same time. The
/// results keep the sequence of the jobs.
fn run_jobs(jobs: &[Job], files: &dyn FileReads, temporary: &TemporaryFiles) -> Vec<Found> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Found)>> = Mutex::default();
    std::thread::scope(|scope| {
        for _ in 0..WORKERS.min(jobs.len()) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::SeqCst);
                    let Some(job) = jobs.get(index) else { break };
                    let found = match job {
                        Job::File(url, size) => {
                            let (status, length) =
                                temporary.0.get(url).copied().flatten().map_or_else(
                                    || files.facts(url),
                                    |length| (Some(200), Ok(Some(length))),
                                );
                            Found::File(url.clone(), status, size.then_some(length))
                        }
                        Job::SameFile(url) if temporary.0.get(url).is_some_and(Option::is_some) => {
                            continue;
                        }
                        Job::SameFile(url) => same_file(url, files),
                    };
                    done.lock()
                        .expect("the results are not poisoned")
                        .push((index, found));
                }
            });
        }
    });
    let mut done = done.into_inner().expect("the results are not poisoned");
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, found)| found).collect()
}

/// Compare an `http` file with its `https` file (ADR 0174 item 14). The
/// files are the same when the sizes are equal and the first 64 KiB are
/// equal. A server that does not answer a range request gives no fact.
fn same_file(url: &str, files: &dyn FileReads) -> Found {
    let mut result = Found::Same {
        url: url.to_owned(),
        same: false,
        failed: None,
    };
    let Some(secure) = https_of(url) else {
        return result;
    };
    let (http, https) = match files.probe(url) {
        Ok(Some(http)) => match files.probe(&secure) {
            Ok(Some(https)) => (http, https),
            Ok(None) => return result,
            Err(_) => {
                set_failed(&mut result, secure);
                return result;
            }
        },
        Ok(None) => return result,
        Err(_) => {
            set_failed(&mut result, url.to_owned());
            return result;
        }
    };
    if let Found::Same { same, .. } = &mut result {
        *same = http == https;
    }
    result
}

fn set_failed(result: &mut Found, address: String) {
    if let Found::Same { failed, .. } = result {
        *failed = Some(address);
    }
}

/// A [`FileReads`] for a test. It serves the facts that the test gives and
/// records each read. An unscripted status is 200. Other unscripted reads fail.
#[cfg(any(test, feature = "testing"))]
#[derive(Debug, Default)]
pub struct ScriptedFileReads {
    statuses: HashMap<String, u16>,
    sizes: Mutex<HashMap<String, Result<Option<u64>, String>>>,
    probes: Mutex<HashMap<String, Result<Option<Probe>, String>>>,
    reads: Mutex<Vec<String>>,
}

#[cfg(any(test, feature = "testing"))]
impl ScriptedFileReads {
    /// Set one HTTP status for a file.
    #[must_use]
    pub fn with_status(mut self, url: &str, status: u16) -> Self {
        self.statuses.insert(url.to_owned(), status);
        self
    }

    /// A reader with no script.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Serve the size `length` at `url`.
    ///
    /// # Panics
    ///
    /// Panics when another thread poisoned the lock of the script.
    #[must_use]
    pub fn with_size(self, url: &str, length: u64) -> Self {
        self.sizes
            .lock()
            .expect("the script is not poisoned")
            .insert(url.to_owned(), Ok(Some(length)));
        self
    }

    /// Serve a file at `url` that answers a range request.
    ///
    /// # Panics
    ///
    /// Panics when another thread poisoned the lock of the script.
    #[must_use]
    pub fn with_file(self, url: &str, total: u64, first: &[u8]) -> Self {
        self.probes
            .lock()
            .expect("the script is not poisoned")
            .insert(
                url.to_owned(),
                Ok(Some(Probe {
                    total,
                    first: first.to_vec(),
                })),
            );
        self
    }

    /// Serve a file at `url` that does not answer a range request.
    ///
    /// # Panics
    ///
    /// Panics when another thread poisoned the lock of the script.
    #[must_use]
    pub fn with_no_range(self, url: &str) -> Self {
        self.probes
            .lock()
            .expect("the script is not poisoned")
            .insert(url.to_owned(), Ok(None));
        self
    }

    /// The address of each read so far.
    ///
    /// # Panics
    ///
    /// Panics when another thread poisoned the lock of the reads.
    #[must_use]
    pub fn reads(&self) -> Vec<String> {
        self.reads
            .lock()
            .expect("the reads are not poisoned")
            .clone()
    }

    fn record(&self, url: &str) {
        self.reads
            .lock()
            .expect("the reads are not poisoned")
            .push(url.to_owned());
    }
}

#[cfg(any(test, feature = "testing"))]
impl FileReads for ScriptedFileReads {
    fn facts(&self, url: &str) -> (Option<u16>, Result<Option<u64>, String>) {
        let size = self.size(url);
        (Some(self.statuses.get(url).copied().unwrap_or(200)), size)
    }

    fn size(&self, url: &str) -> Result<Option<u64>, String> {
        self.record(url);
        self.sizes
            .lock()
            .expect("the script is not poisoned")
            .get(url)
            .cloned()
            .unwrap_or_else(|| Err(format!("the test reader has no size for {url}")))
    }

    fn probe(&self, url: &str) -> Result<Option<Probe>, String> {
        self.record(url);
        self.probes
            .lock()
            .expect("the script is not poisoned")
            .get(url)
            .cloned()
            .unwrap_or_else(|| Err(format!("the test reader has no file for {url}")))
    }
}

/// An [`IndexReads`] for a test. It serves the record and the copies that
/// the test gives and records each read. A feed with no script gives a
/// failed read.
#[cfg(any(test, feature = "testing"))]
#[derive(Debug, Default)]
pub struct ScriptedIndexReads {
    feed: Option<Result<Option<IndexFeed>, String>>,
    presence: Option<Result<IndexPresence, String>>,
    copies: Option<Result<Option<Vec<IndexCopy>>, String>>,
    reads: Mutex<Vec<String>>,
}

#[cfg(any(test, feature = "testing"))]
impl ScriptedIndexReads {
    /// A reader with no script. Each read fails.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Serve `record` for the feed. A failure carries the request address.
    #[must_use]
    pub fn with_feed(mut self, record: Result<Option<IndexFeed>, String>) -> Self {
        self.feed = Some(record);
        self
    }

    /// Serve one feed-presence answer, including a superseded GUID (ADR 0249 item 11).
    #[must_use]
    pub fn with_presence(mut self, presence: Result<IndexPresence, String>) -> Self {
        self.presence = Some(presence);
        self
    }

    /// Serve `copies` for the feed. A failure carries the request address.
    #[must_use]
    pub fn with_copies(mut self, copies: Result<Option<Vec<IndexCopy>>, String>) -> Self {
        self.copies = Some(copies);
        self
    }

    /// The reads so far, in order.
    ///
    /// # Panics
    ///
    /// Panics when another thread poisoned the lock of the reads.
    #[must_use]
    pub fn reads(&self) -> Vec<String> {
        self.reads
            .lock()
            .expect("the reads are not poisoned")
            .clone()
    }

    fn record(&self, what: &str, guid: &str) {
        self.reads
            .lock()
            .expect("the reads are not poisoned")
            .push(format!("{what} {guid}"));
    }
}

#[cfg(any(test, feature = "testing"))]
impl IndexReads for ScriptedIndexReads {
    fn feed(&self, guid: &str) -> Result<Option<IndexFeed>, String> {
        self.record("feed", guid);
        self.feed
            .clone()
            .unwrap_or_else(|| Err("the test index has no feed script".to_owned()))
    }

    fn feed_presence(&self, guid: &str) -> Result<IndexPresence, String> {
        self.record("feed", guid);
        if let Some(presence) = &self.presence {
            return presence.clone();
        }
        self.feed
            .clone()
            .unwrap_or_else(|| Err("the test index has no feed script".to_owned()))
            .map(|record| record.map_or(IndexPresence::Absent, IndexPresence::Held))
    }

    fn copies(&self, guid: &str) -> Result<Option<Vec<IndexCopy>>, String> {
        self.record("copies", guid);
        self.copies
            .clone()
            .unwrap_or_else(|| Err("the test index has no copies script".to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::FailKind;
    use crate::feed::{Enclosure, Entry, Item};
    use crate::move_link::ScriptedReader;

    const URL: &str = "https://music.example/feed.xml";
    const GUID: &str = "917393e3-1b1e-5cef-ace4-edaa54e1f810";
    const NEW: &str = "https://new.example/feed.xml";
    const THIRD: &str = "https://third.example/feed.xml";

    fn links(feed: Feed) -> OwnedDraftLinks {
        OwnedDraftLinks {
            feed,
            url: Some(URL.to_owned()),
            self_changed: false,
            destination: None,
        }
    }

    fn feed_with_track(url: &str, length: Option<&str>) -> Feed {
        let mut feed = Feed {
            podcast_guid: Some(GUID.to_owned()),
            ..Feed::default()
        };
        feed.items.push(Entry::new(Item {
            guid: Some("one".to_owned()),
            enclosure: Some(Enclosure {
                url: Some(url.to_owned()),
                length: length.map(str::to_owned),
                media_type: None,
            }),
            ..Item::default()
        }));
        feed
    }

    #[test]
    fn the_chain_of_the_tag_ends_at_a_third_address() {
        let mut feed = Feed {
            podcast_guid: Some(GUID.to_owned()),
            ..Feed::default()
        };
        feed.new_feed_url = Some(NEW.to_owned());
        let feeds = ScriptedReader::empty()
            .with_feed(NEW, NEW, Some(GUID), Some(THIRD), None)
            .with_feed(THIRD, THIRD, Some(GUID), None, Some(THIRD));
        let net = gather(&links(feed.clone()), &feeds, &ScriptedFileReads::empty());
        assert_eq!(net.move_chain, Some(vec![NEW.to_owned(), THIRD.to_owned()]));
        assert!(net.refused_links.is_empty() && net.unreadable.is_empty());
        let found = feed_check::check(
            &feed,
            &facts_for(&links(feed.clone()), Some(&net), &[]),
            Language::En,
        );
        assert!(
            found
                .iter()
                .any(|f| f.kind == feed_check::FindingKind::MoveNotConfirmed)
        );
    }

    #[test]
    fn a_chain_that_ends_at_the_tag_gives_no_finding_and_a_stale_chain_has_no_effect() {
        let mut feed = Feed {
            podcast_guid: Some(GUID.to_owned()),
            ..Feed::default()
        };
        feed.new_feed_url = Some(NEW.to_owned());
        let feeds = ScriptedReader::empty().with_feed(NEW, NEW, Some(GUID), None, Some(NEW));
        let net = gather(&links(feed.clone()), &feeds, &ScriptedFileReads::empty());
        assert_eq!(net.move_chain, Some(vec![NEW.to_owned()]));
        // The tag changes: the chain is not a fact about the new tag.
        feed.new_feed_url = Some(THIRD.to_owned());
        assert_eq!(facts_for(&links(feed), Some(&net), &[]).move_chain, None);
    }

    #[test]
    fn a_refused_chain_gives_a_refused_link_and_no_chain() {
        let mut feed = Feed {
            podcast_guid: Some(GUID.to_owned()),
            ..Feed::default()
        };
        feed.new_feed_url = Some(NEW.to_owned());
        let feeds =
            ScriptedReader::empty().with_feed(NEW, NEW, Some("other-guid"), None, Some(NEW));
        let net = gather(&links(feed), &feeds, &ScriptedFileReads::empty());
        assert_eq!(net.move_chain, None);
        assert_eq!(net.refused_links, [NEW]);
        assert_eq!(net.unreadable, Vec::<String>::new());
        // A tag that does not answer is refused and also unreadable.
        let mut feed = Feed {
            podcast_guid: Some(GUID.to_owned()),
            ..Feed::default()
        };
        feed.new_feed_url = Some(NEW.to_owned());
        let feeds = ScriptedReader::empty().with_failure(NEW, FailKind::Unreachable);
        let net = gather(&links(feed), &feeds, &ScriptedFileReads::empty());
        assert_eq!(net.refused_links, [NEW]);
        assert_eq!(net.unreadable, [NEW]);
    }

    #[test]
    fn an_http_file_with_the_same_size_and_bytes_as_its_https_file_is_the_same_file() {
        let http = "http://files.example/one.mp3";
        let https = "https://files.example/one.mp3";
        let feed = feed_with_track(http, Some("500"));
        let files = ScriptedFileReads::empty()
            .with_size(http, 500)
            .with_file(http, 500, b"abc")
            .with_file(https, 500, b"abc");
        let net = gather(&links(feed.clone()), &ScriptedReader::empty(), &files);
        assert!(net.same_https.contains(http));
        assert_eq!(net.content_lengths.get(http), Some(&500));
        // A different size or different bytes is not the same file.
        for other in [(501, &b"abc"[..]), (500, &b"abd"[..])] {
            let files = ScriptedFileReads::empty()
                .with_size(http, 500)
                .with_file(http, 500, b"abc")
                .with_file(https, other.0, other.1);
            let net = gather(&links(feed.clone()), &ScriptedReader::empty(), &files);
            assert!(net.same_https.is_empty(), "{other:?}");
        }
    }

    #[test]
    fn a_server_that_gives_no_range_answer_gives_no_fact_and_a_failed_read_is_unreadable() {
        let http = "http://files.example/one.mp3";
        let https = "https://files.example/one.mp3";
        let feed = feed_with_track(http, None);
        let files = ScriptedFileReads::empty()
            .with_file(http, 500, b"abc")
            .with_no_range(https);
        let net = gather(&links(feed.clone()), &ScriptedReader::empty(), &files);
        assert!(net.same_https.is_empty() && net.unreadable.is_empty());
        // The https address fails: one entry in the list.
        let files = ScriptedFileReads::empty().with_file(http, 500, b"abc");
        let net = gather(&links(feed.clone()), &ScriptedReader::empty(), &files);
        assert!(net.same_https.is_empty());
        assert_eq!(net.unreadable, [https]);
        // The http address fails: the gather does not read the https address.
        let files = ScriptedFileReads::empty();
        let net = gather(&links(feed), &ScriptedReader::empty(), &files);
        assert_eq!(net.unreadable, [http]);
        assert_eq!(files.reads(), [http, http]);
    }

    #[test]
    fn one_file_read_gives_status_and_size_for_each_address() {
        let url = "https://files.example/one.mp3";
        let mut feed = feed_with_track(url, Some("500"));
        feed.image = Some(url.into());
        let files = ScriptedFileReads::empty().with_size(url, 600);
        let net = gather(&links(feed), &ScriptedReader::empty(), &files);
        assert_eq!(files.reads(), [url]);
        assert_eq!(net.content_lengths.get(url), Some(&600));
        assert!(net.missing_files.is_empty());
    }

    #[test]
    fn file_status_is_read_without_a_size_and_a_failed_size_read_is_unreadable() {
        let url = "https://files.example/one.mp3";
        let files = ScriptedFileReads::empty();
        let net = gather(
            &links(feed_with_track(url, None)),
            &ScriptedReader::empty(),
            &files,
        );
        assert_eq!(files.reads(), [url]);
        assert_eq!(net.unreadable, Vec::<String>::new());
        let net = gather(
            &links(feed_with_track(url, Some("500"))),
            &ScriptedReader::empty(),
            &files,
        );
        assert_eq!(net.unreadable, [url]);
        assert!(net.content_lengths.is_empty());
    }

    #[test]
    fn podcast_episodes_get_only_the_file_status_read() {
        let mut feed = feed_with_track("http://files.example/episode.mp3", Some("500"));
        feed.medium = Some("podcast".into());
        let url = "http://files.example/episode.mp3";
        let input = links(feed);
        for files in [
            ScriptedFileReads::empty(),
            ScriptedFileReads::empty().with_size(url, 600),
        ] {
            let net = gather(&input, &ScriptedReader::empty(), &files);
            assert_eq!(files.reads(), [url]);
            assert_eq!(net.unreadable, Vec::<String>::new());
            assert!(net.content_lengths.is_empty());
            assert!(net.same_https.is_empty());
        }
    }

    #[test]
    fn the_image_of_the_feed_is_compared_with_its_https_address() {
        let http = "http://files.example/cover.jpg";
        let https = "https://files.example/cover.jpg";
        let feed = Feed {
            image: Some(http.to_owned()),
            ..Feed::default()
        };
        let files = ScriptedFileReads::empty()
            .with_file(http, 9, b"x")
            .with_file(https, 9, b"x");
        let net = gather(&links(feed), &ScriptedReader::empty(), &files);
        assert!(net.same_https.contains(http));
    }

    fn index_record(url: &str) -> IndexFeed {
        IndexFeed {
            url: Some(url.to_owned()),
            title: None,
            last_build_date: None,
            medium: None,
        }
    }

    #[test]
    fn a_feed_with_no_guid_sends_no_request_to_the_index() {
        let reads = ScriptedIndexReads::empty();
        let mut net = NetworkFacts::default();
        gather_index(&links(Feed::default()), &reads, &mut net);
        assert_eq!(reads.reads(), Vec::<String>::new());
        assert_eq!(net.index, None);
        assert_eq!(net.unreadable, Vec::<String>::new());
        assert!(
            check_with(
                &links(Feed::default()),
                Some(&net),
                &[],
                None,
                None,
                Language::En
            )
            .findings
            .iter()
            .all(|f| !matches!(
                f.kind,
                feed_check::FindingKind::IndexAddressDiffers
                    | feed_check::FindingKind::CopyOtherRecipients
            ))
        );
    }

    #[test]
    fn the_index_reads_give_the_two_index_findings_and_a_404_gives_held_false() {
        let copies = vec![IndexCopy {
            url: "https://mirror.example/feed.xml".to_owned(),
            open: true,
            differs_recipients: true,
        }];
        let reads = ScriptedIndexReads::empty()
            .with_feed(Ok(Some(index_record("https://old.example/feed.xml"))))
            .with_copies(Ok(Some(copies)));
        let mut net = NetworkFacts::default();
        let feed = feed_with_track("https://files.example/a.mp3", None);
        gather_index(&links(feed.clone()), &reads, &mut net);
        assert_eq!(reads.reads().len(), 2);
        let kinds: Vec<_> = check_with(
            &links(feed.clone()),
            Some(&net),
            &[],
            None,
            None,
            Language::En,
        )
        .findings
        .iter()
        .map(|f| f.kind)
        .collect();
        assert!(kinds.contains(&feed_check::FindingKind::IndexAddressDiffers));
        assert!(kinds.contains(&feed_check::FindingKind::CopyOtherRecipients));

        let reads = ScriptedIndexReads::empty().with_feed(Ok(None));
        gather_index(&links(feed.clone()), &reads, &mut net);
        assert_eq!(reads.reads().len(), 1);
        let (_, facts) = net.index.clone().unwrap();
        assert!(!facts.held);
        assert_eq!(
            index_line_of(Some(&net), Some(GUID), None, false),
            Some(IndexLine::NotHeld)
        );
        // Facts that another GUID read do not apply.
        assert_eq!(index_line_of(Some(&net), Some("other"), None, false), None);
    }

    #[test]
    fn a_superseded_index_answer_gives_the_guid_change_finding() {
        let feed = feed_with_track("https://files.example/a.mp3", None);
        let reads = ScriptedIndexReads::empty()
            .with_presence(Ok(IndexPresence::Superseded("g-new".to_owned())));
        let mut net = NetworkFacts::default();
        gather_index(&links(feed.clone()), &reads, &mut net);
        let finding = check_with(&links(feed), Some(&net), &[], None, None, Language::En)
            .findings
            .into_iter()
            .find(|finding| finding.kind == feed_check::FindingKind::IndexGuidChanged)
            .expect("ADR 0249 item 11: fix gather_index and check_index");
        assert_eq!(
            finding.level,
            feed_check::FindingLevel::Warning,
            "ADR 0249 item 11: fix check_index"
        );
        assert_eq!(
            finding.title, "Music Index changed the GUID of this feed",
            "ADR 0249 item 11: fix check_index"
        );
        assert_eq!(
            finding.reason,
            format!("Music Index now holds this feed as g-new. This draft has {GUID}."),
            "ADR 0249 item 11: fix check_index"
        );
        assert_eq!(finding.repair, None, "ADR 0249 item 11: fix check_index");
    }

    #[test]
    fn a_failed_index_read_gives_the_request_address_and_no_facts() {
        let feed = feed_with_track("https://files.example/a.mp3", None);
        let mut net = NetworkFacts::default();
        let reads = ScriptedIndexReads::empty()
            .with_feed(Err("https://index.example/v1/feeds/a".to_owned()));
        gather_index(&links(feed.clone()), &reads, &mut net);
        assert_eq!(net.unreadable, ["https://index.example/v1/feeds/a"]);
        assert_eq!(net.index, None);

        // A failed read of the copies keeps the record of the feed.
        let mut net = NetworkFacts::default();
        let reads = ScriptedIndexReads::empty()
            .with_feed(Ok(Some(index_record(URL))))
            .with_copies(Err("https://index.example/v1/feeds/a/copies".to_owned()));
        gather_index(&links(feed), &reads, &mut net);
        assert_eq!(net.unreadable, ["https://index.example/v1/feeds/a/copies"]);
        assert!(
            net.index
                .is_some_and(|(_, f)| f.held && f.copies.is_empty())
        );
    }
}

#[cfg(test)]
mod missing_file_tests {
    use super::*;
    use crate::feed_check::{FindingKind, FindingLevel};
    use crate::move_link::ScriptedReader;
    use crate::testing::TestServer;
    use crate::xml::Document;

    fn draft(server: &TestServer) -> OwnedDraftLinks {
        let xml = format!(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"><channel>\
            <podcast:medium>music</podcast:medium><item><guid>one</guid><title>One</title>\
            <enclosure url=\"{}\"/><itunes:image href=\"{}\"/>\
            <podcast:transcript url=\"{}\" type=\"text/plain\"/></item></channel></rss>",
            server.url("/audio.mp3"),
            server.url("/image.jpg"),
            server.url("/lyrics.txt")
        );
        OwnedDraftLinks {
            feed: Feed::read(&Document::parse_bytes(xml.as_bytes()).unwrap()).unwrap(),
            url: None,
            self_changed: false,
            destination: None,
        }
    }

    #[test]
    fn missing_audio_image_and_transcript_give_three_warnings() {
        let server = TestServer::start(vec![]);
        let links = draft(&server);
        let files = WebFileReads::with_web(Web::new());
        let net = gather(&links, &ScriptedReader::empty(), &files);
        assert_eq!(net.missing_files.len(), 3);
        assert!(net.missing_files.values().all(|status| *status == 404));
        assert_eq!(net.unreadable, Vec::<String>::new());
        let findings: Vec<_> = feed_check::check(
            &links.feed,
            &facts_for(&links, Some(&net), &[]),
            Language::En,
        )
        .into_iter()
        .filter(|finding| finding.kind == FindingKind::MissingFile)
        .collect();
        assert_eq!(findings.len(), 3);
        assert!(
            findings
                .iter()
                .all(|finding| finding.level == FindingLevel::Warning)
        );
        assert_eq!(findings[0].title, "One: audio file is not on the file host");
        assert_eq!(findings[1].title, "One: image is not on the file host");
        assert_eq!(
            findings[2].title,
            "One: lyrics file is not on the file host"
        );
    }

    #[test]
    fn only_404_and_410_make_a_missing_file_fact() {
        let server = TestServer::start(vec![
            ("/audio.mp3", 410, vec![]),
            ("/image.jpg", 500, vec![]),
        ]);
        let mut links = draft(&server);
        links.feed.items[0].value.transcripts[0].value.url = Some(format!(
            "http://{}/lyrics.txt",
            crate::testing::dead_address()
        ));
        let files = WebFileReads::with_web(Web::new());
        let net = gather(&links, &ScriptedReader::empty(), &files);
        assert_eq!(
            net.missing_files,
            HashMap::from([(server.url("/audio.mp3"), 410)])
        );
        links.feed.items[0].value.enclosure.as_mut().unwrap().url = Some(server.url("/new.mp3"));
        assert!(
            feed_check::check(
                &links.feed,
                &facts_for(&links, Some(&net), &[]),
                Language::En,
            )
            .iter()
            .all(|finding| finding.kind != FindingKind::MissingFile)
        );
    }
}
