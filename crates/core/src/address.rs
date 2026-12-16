//! The public address of a feed (ADR 0021).
//!
//! Each source can give one address for a feed. The collection keeps the
//! address of each source, and the public address is the address of the
//! first source in [`SEQUENCE`]. Studio does not select silently: each
//! address that is different from the public address is a difference that
//! the UI shows.

use serde::Serialize;

use crate::collection::{Collection, CollectionError, ConnectorId, ConnectorRow, FeedId, FeedRow};
use crate::connector::{
    self, ConnectorError, HostEnv, LocalFolder, NsiteHost, S3Bucket, S3Config, SftpConfig, SftpHost,
};
use crate::nostr_events;

/// A source of a feed address (ADR 0021 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AddressSource {
    /// The address where Studio read the feed, after each redirect.
    Read,
    /// The `href` of the first `atom:link` with `rel="self"` in the feed.
    SelfLink,
    /// The public address of the folder connector, with the file path added.
    Folder,
    /// `itunes:new-feed-url`. Studio does not use it as the public address
    /// without a user action (ADR 0021 item 4).
    NewFeedUrl,
}

/// The sources that can give the public address, first source first.
pub const SEQUENCE: [AddressSource; 3] = [
    AddressSource::Read,
    AddressSource::SelfLink,
    AddressSource::Folder,
];

impl AddressSource {
    /// The text of the source in the collection.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::SelfLink => "self_link",
            Self::Folder => "folder",
            Self::NewFeedUrl => "new_feed_url",
        }
    }

    /// The source for its text in the collection.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        [Self::Read, Self::SelfLink, Self::Folder, Self::NewFeedUrl]
            .into_iter()
            .find(|s| s.as_str() == text)
    }

    /// True when the address of this source proves itself, without the
    /// folder: a read or a `self` link (ADR 0021 item 6).
    #[must_use]
    pub fn is_from_feed(self) -> bool {
        matches!(self, Self::Read | Self::SelfLink)
    }
}

/// An address and the source that gave it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Address {
    /// The source.
    pub source: AddressSource,
    /// The address.
    pub url: String,
}

/// The public address: the address of the first source in [`SEQUENCE`]
/// that gives one.
#[must_use]
pub fn choose(addresses: &[Address]) -> Option<&Address> {
    SEQUENCE
        .iter()
        .find_map(|source| addresses.iter().find(|a| a.source == *source))
}

/// Each address that is different from the public address (ADR 0021 items
/// 3 and 4).
#[must_use]
pub fn differences(addresses: &[Address]) -> Vec<Address> {
    let chosen = choose(addresses).map(|a| a.url.as_str());
    addresses
        .iter()
        .filter(|a| chosen.is_some_and(|c| c != a.url))
        .cloned()
        .collect()
}

/// The addresses of a reviewed file host move.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HostAddressMove {
    /// The file host.
    pub connector_id: i64,
    /// The new public folder address.
    pub base_url: String,
    /// The earlier public feed address.
    pub from_url: String,
    /// The new public feed address.
    pub url: String,
    /// `true` when the user must upload a pointer file.
    pub pointer: bool,
    /// `true` after the reviewed write is complete.
    #[serde(default)]
    pub completed: bool,
    /// The pointer bytes from the last written feed.
    pub pointer_bytes: Vec<u8>,
}

/// Read the addresses of a file host move.
///
/// # Errors
/// Gives a pipeline error when the saved move cannot be read.
pub fn host_address_move(
    collection: &Collection,
    feed: FeedId,
) -> Result<Option<HostAddressMove>, crate::pipeline::PipelineError> {
    collection
        .setting(&format!("host_address_move_{}", feed.0))?
        .filter(|value| !value.is_null())
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| {
            crate::pipeline::PipelineError::new(
                crate::pipeline::PipelineErrorKind::InvalidOperation,
                error.to_string(),
            )
        })
}

/// Read a public address move that waits for its write.
///
/// # Errors
/// Gives a pipeline error when the saved move cannot be read.
pub(crate) fn pending_host_address_move(
    collection: &Collection,
    feed: FeedId,
) -> Result<Option<HostAddressMove>, crate::pipeline::PipelineError> {
    Ok(host_address_move(collection, feed)?.filter(|movement| !movement.completed))
}

/// The feeds that Studio wrote to this file host.
///
/// # Errors
/// Gives a collection error when the feed records cannot be read.
pub fn written_host_feeds(
    collection: &Collection,
    host: ConnectorId,
) -> Result<Vec<FeedId>, CollectionError> {
    collection
        .feeds()?
        .into_iter()
        .filter(|row| row.connector_id == Some(host))
        .filter_map(|row| match collection.feed_write(row.id) {
            Ok(Some(_)) => Some(Ok(row.id)),
            Ok(None) => None,
            Err(error) => Some(Err(error)),
        })
        .collect()
}

/// Refuse a new address that replaces an earlier written feed address.
///
/// # Errors
/// Gives an error that names the two feeds when their addresses are equal.
pub fn check_host_address_move(
    collection: &Collection,
    host: ConnectorId,
    base_url: &str,
) -> Result<(), crate::pipeline::PipelineError> {
    let connector = collection.connector(host)?;
    let feeds: Vec<_> = collection
        .feeds()?
        .into_iter()
        .filter(|row| row.connector_id == Some(host))
        .collect();
    for earlier in &feeds {
        if collection.feed_write(earlier.id)?.is_none() {
            continue;
        }
        let from = earlier.public_url.clone().or_else(|| {
            Some(format!(
                "{}/{}",
                folder_url(&connector)?.trim_end_matches('/'),
                crate::web::url_path(earlier.path.as_deref()?)
            ))
        });
        for destination in &feeds {
            if let Some(path) = destination.path.as_deref() {
                let url = format!(
                    "{}/{}",
                    base_url.trim_end_matches('/'),
                    crate::web::url_path(path)
                );
                if from.as_deref() == Some(url.as_str()) {
                    return Err(crate::pipeline::PipelineError::new(
                        crate::pipeline::PipelineErrorKind::Conflict,
                        format!(
                            "The earlier address of feed {} ({}) is the new address of feed {} ({}).",
                            earlier.id.0,
                            earlier.title.as_deref().unwrap_or("Untitled"),
                            destination.id.0,
                            destination.title.as_deref().unwrap_or("Untitled")
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Prepare one public address move without a change to the file host.
///
/// # Errors
/// Gives a pipeline error when the feed, draft or saved write is not available.
pub fn prepare_host_address_move(
    collection: &Collection,
    feed: FeedId,
    base_url: &str,
) -> Result<(), crate::pipeline::PipelineError> {
    use crate::pipeline;
    let row = collection.feed(feed)?;
    let invalid = || {
        pipeline::PipelineError::new(
            pipeline::PipelineErrorKind::InvalidOperation,
            "The feed has no file host or path.",
        )
    };
    let connector_id = row.connector_id.ok_or_else(invalid)?;
    let path = row.path.as_deref().ok_or_else(invalid)?;
    let host = collection.connector(connector_id)?;
    let from_url = row.public_url.clone().unwrap_or_else(|| {
        format!(
            "{}/{}",
            folder_url(&host).unwrap_or_default().trim_end_matches('/'),
            crate::web::url_path(path)
        )
    });
    let url = format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        crate::web::url_path(path)
    );
    let (pointer_bytes, _) = crate::manual_upload::pointer_file(collection, feed, &url)?;
    let movement = HostAddressMove {
        connector_id: connector_id.0,
        base_url: base_url.to_owned(),
        from_url,
        url: url.clone(),
        pointer: host.kind == LocalFolder::KIND,
        pointer_bytes,
        completed: false,
    };
    collection.set_draft_feed_move(feed, connector_id, path, None)?;
    pipeline::edit_draft(collection, feed, |model| {
        if !model.set_self_url(&url) {
            model
                .atom_links
                .push(crate::feed::Entry::new(crate::feed::AtomLink {
                    href: Some(url.clone()),
                    rel: Some("self".to_owned()),
                    ..Default::default()
                }));
        }
        model.new_feed_url = Some(url.clone());
    })?;
    collection.set_setting(
        &format!("host_address_move_{}", feed.0),
        &serde_json::to_value(movement).map_err(|error| {
            pipeline::PipelineError::new(
                pipeline::PipelineErrorKind::InvalidOperation,
                error.to_string(),
            )
        })?,
    )?;
    Ok(())
}

/// Record the public folder address after the reviewed write.
///
/// # Errors
/// Gives a pipeline error when the file host configuration cannot be saved.
pub(crate) fn complete_host_address_move(
    collection: &Collection,
    feed: FeedId,
) -> Result<(), crate::pipeline::PipelineError> {
    let Some(mut movement) = pending_host_address_move(collection, feed)? else {
        return Ok(());
    };
    movement.completed = true;
    collection.set_setting(
        &format!("host_address_move_{}", feed.0),
        &serde_json::to_value(&movement).map_err(|error| {
            crate::pipeline::PipelineError::new(
                crate::pipeline::PipelineErrorKind::InvalidOperation,
                error.to_string(),
            )
        })?,
    )?;
    finish_host_address_move(
        collection,
        ConnectorId(movement.connector_id),
        &movement.base_url,
    )
}

// Record the connector address only after all remaining moves are complete.
pub(crate) fn finish_host_address_move(
    collection: &Collection,
    connector: ConnectorId,
    base_url: &str,
) -> Result<(), crate::pipeline::PipelineError> {
    // A completed record of an earlier address change can stay. Only the
    // records of this new address count.
    let mut completed = false;
    for feed in collection.feeds()? {
        if let Some(movement) = host_address_move(collection, feed.id)?
            && movement.connector_id == connector.0
            && movement.base_url == base_url
        {
            if !movement.completed {
                return Ok(());
            }
            completed = true;
        }
    }
    if !completed {
        return Ok(());
    }
    let host = collection.connector(connector)?;
    let mut config: serde_json::Value = serde_json::from_str(&host.config).map_err(|error| {
        crate::pipeline::PipelineError::new(
            crate::pipeline::PipelineErrorKind::InvalidOperation,
            error.to_string(),
        )
    })?;
    config["base_url"] = serde_json::json!(base_url);
    if host.kind == LocalFolder::KIND {
        config["base_url_inferred"] = serde_json::json!(false);
    }
    collection.set_connector_config(host.id, &config.to_string())?;
    update_unwritten_host_addresses(collection, host.id, base_url)?;
    Ok(())
}

// Keep the earlier address in the existing read source after a discard.
pub(crate) fn discard_host_address_move(
    collection: &Collection,
    feed: FeedId,
) -> Result<(), crate::pipeline::PipelineError> {
    let Some(movement) = pending_host_address_move(collection, feed)? else {
        return Ok(());
    };
    collection.set_address(feed, AddressSource::Read, Some(&movement.from_url))?;
    collection.set_setting(
        &format!("host_address_move_{}", feed.0),
        &serde_json::Value::Null,
    )?;
    finish_host_address_move(
        collection,
        ConnectorId(movement.connector_id),
        &movement.base_url,
    )
}

/// Give each unwritten feed the new public address without **Review**.
///
/// # Errors
/// Gives a collection error when Studio cannot record an address.
pub fn update_unwritten_host_addresses(
    collection: &Collection,
    host: ConnectorId,
    base: &str,
) -> Result<(), CollectionError> {
    for row in collection.feeds()? {
        if row.connector_id == Some(host)
            && collection.feed_write(row.id)?.is_none()
            && let Some(path) = row.path.as_deref()
        {
            let url = format!(
                "{}/{}",
                base.trim_end_matches('/'),
                crate::web::url_path(path)
            );
            collection.set_address(row.id, AddressSource::Read, None)?;
            collection.set_address(row.id, AddressSource::SelfLink, None)?;
            collection.set_address(row.id, AddressSource::Folder, Some(&url))?;
        }
    }
    Ok(())
}

/// The possible folder address that a feed address gives: the start of the
/// address, when the address ends with the file path (ADR 0021 item 6).
#[must_use]
pub fn folder_candidate(url: &str, path: &str) -> Option<String> {
    let start = url.strip_suffix(path)?.strip_suffix('/')?;
    let after_scheme = start.split_once("://")?.1;
    (!after_scheme.is_empty()).then(|| start.to_owned())
}

/// The folder address that the linked feeds of a folder give.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum FolderAddress {
    /// The user typed the folder address. Studio does not replace it.
    Typed {
        /// The folder address.
        url: String,
    },
    /// Studio found the folder address from the feeds.
    Inferred {
        /// The folder address.
        url: String,
        /// True when Studio found it in this operation.
        new: bool,
    },
    /// The candidates are different, so the folder has no address.
    Different,
    /// No feed gives a candidate, so the folder has no address.
    Unknown,
}

/// The feed path and the public address of each linked feed. Only an
/// address from a read or a `self` link is in the list.
fn feed_addresses(feeds: &[FeedRow]) -> impl Iterator<Item = (&FeedRow, &str, &str)> {
    feeds.iter().filter_map(|f| {
        let source = f.address_source?;
        let url = f.public_url.as_deref()?;
        let path = f.path.as_deref()?;
        source.is_from_feed().then_some((f, path, url))
    })
}

/// The candidates of the linked feeds of a folder.
enum Candidates {
    /// No feed gives a candidate.
    None,
    /// All the candidates are the same.
    Agreed(String),
    /// Two or more candidates are different.
    Different,
}

fn candidates(feeds: &[FeedRow]) -> Candidates {
    let mut agreed = Candidates::None;
    for (_, path, url) in feed_addresses(feeds) {
        let Some(candidate) = folder_candidate(url, path) else {
            continue;
        };
        match &agreed {
            Candidates::Agreed(known) if *known != candidate => return Candidates::Different,
            Candidates::Agreed(_) | Candidates::Different => {}
            Candidates::None => agreed = Candidates::Agreed(candidate),
        }
    }
    agreed
}

/// Find the folder address of a connector from its linked feeds, and give
/// each linked feed its folder address (ADR 0021 items 6 to 10).
///
/// Studio sets an inferred address only when the folder has no address and
/// all the candidates are the same. It does not replace an address that the
/// user typed. An S3 host has only a typed address.
///
/// The host environment gives the vault, the network policy and the folder
/// of the temporary area. A host of the kind `s3` thus needs the open vault,
/// and the temporary area needs its folder (ADR 0122 item 9).
///
/// # Errors
///
/// Gives an [`AddressError`] when the collection fails or the connector
/// configuration is not valid.
pub fn apply_folder_address(
    collection: &mut Collection,
    id: ConnectorId,
    env: &HostEnv<'_>,
) -> Result<FolderAddress, AddressError> {
    let row = collection.connector(id)?;
    let linked: Vec<FeedRow> = collection
        .feeds()?
        .into_iter()
        .filter(|f| f.connector_id == Some(id))
        .collect();
    let outcome = if row.kind == LocalFolder::KIND {
        let folder = LocalFolder::from_config(&row.config)?;
        match (folder.base_url(), candidates(&linked)) {
            (Some(url), _) if folder.base_url_inferred() => FolderAddress::Inferred {
                url: url.to_owned(),
                new: false,
            },
            (Some(url), _) => FolderAddress::Typed {
                url: url.to_owned(),
            },
            (None, Candidates::Different) => FolderAddress::Different,
            (None, Candidates::None) => FolderAddress::Unknown,
            (None, Candidates::Agreed(url)) => {
                let inferred = folder.with_inferred_base_url(url.clone());
                collection.set_connector_config(id, &inferred.config())?;
                FolderAddress::Inferred { url, new: true }
            }
        }
    } else if let Some(url) = folder_url(&row) {
        FolderAddress::Typed { url }
    } else {
        FolderAddress::Unknown
    };
    let made = connector::from_row_in(&collection.connector(id)?, env)?;
    for feed in &linked {
        let pending = collection
            .draft_feed_move(feed.id)?
            .filter(|movement| movement.connector_id == id && feed.last_version.is_none());
        let path = if collection.feed_write(feed.id)?.is_none() {
            pending
                .as_ref()
                .map(|movement| &movement.path)
                .or(feed.path.as_ref())
        } else {
            feed.path.as_ref()
        };
        if let Some(path) = path {
            collection.set_address(
                feed.id,
                AddressSource::Folder,
                made.public_url(path).as_deref(),
            )?;
        }
    }
    Ok(outcome)
}

/// The public address of a folder connector, typed or inferred, the
/// public address of an S3 or SFTP connector, or the gateway address of an
/// nsite site (ADR 0048 item 5). A Blossom host and other connector kinds
/// give `None`.
#[must_use]
pub fn folder_url(row: &ConnectorRow) -> Option<String> {
    match row.kind.as_str() {
        LocalFolder::KIND => LocalFolder::from_config(&row.config)
            .ok()
            .and_then(|f| f.base_url().map(str::to_owned)),
        S3Bucket::KIND => serde_json::from_str::<S3Config>(&row.config)
            .ok()
            .and_then(|c| c.base_url),
        SftpHost::KIND => serde_json::from_str::<SftpConfig>(&row.config)
            .ok()
            .and_then(|c| c.base_url),
        crate::connector::MANUAL_KIND => {
            serde_json::from_str::<crate::connector::ManualHostConfig>(&row.config)
                .ok()
                .filter(|config| config.keeps_names)
                .and_then(|config| config.base_url)
        }
        crate::connector::TEMPORARY_KIND => serde_json::from_str::<serde_json::Value>(&row.config)
            .ok()
            .and_then(|config| {
                config["base_url"]
                    .as_str()
                    .filter(|url| !url.is_empty())
                    .map(str::to_owned)
            }),
        NsiteHost::KIND => nsite_url(&row.config),
        _ => None,
    }
}

/// The gateway address of the site in an nsite configuration, with no path.
fn nsite_url(config: &str) -> Option<String> {
    let config: serde_json::Value = serde_json::from_str(config).ok()?;
    let key = nostr_events::parse_public_key(config.get("public_key")?.as_str()?).ok()?;
    let d = config.get("d")?.as_str()?;
    let gateway = config
        .get("gateway")
        .and_then(serde_json::Value::as_str)
        .filter(|g| !g.is_empty())
        .unwrap_or("nsite.lol");
    Some(format!(
        "https://{}{d}.{gateway}",
        nostr_events::base36_public_key(&key)
    ))
}

/// The linked feeds of a folder with an address that does not agree with
/// the folder (ADR 0021 item 8).
///
/// When the folder has an address, these are the feeds with a public
/// address that is different from the folder address. When it has none, and the
/// candidates are different, these are the feeds that give a candidate.
#[must_use]
pub fn folder_disagreements(has_folder_address: bool, linked: &[FeedRow]) -> Vec<FeedId> {
    if has_folder_address {
        return linked
            .iter()
            .filter(|f| {
                f.address_differences
                    .iter()
                    .any(|d| d.source == AddressSource::Folder)
            })
            .map(|f| f.id)
            .collect();
    }
    if !matches!(candidates(linked), Candidates::Different) {
        return Vec::new();
    }
    feed_addresses(linked)
        .filter(|(_, path, url)| folder_candidate(url, path).is_some())
        .map(|(f, _, _)| f.id)
        .collect()
}

/// True when two web addresses differ only by a starting `www.` in the host.
#[must_use]
pub fn differs_only_by_www(left: &str, right: &str) -> bool {
    let (Ok(left), Ok(right)) = (url::Url::parse(left), url::Url::parse(right)) else {
        return false;
    };
    if left.scheme() != right.scheme()
        || left.port_or_known_default() != right.port_or_known_default()
        || left.path() != right.path()
        || left.query() != right.query()
        || left.fragment() != right.fragment()
    {
        return false;
    }
    let (Some(left_host), Some(right_host)) = (left.host_str(), right.host_str()) else {
        return false;
    };
    left_host.strip_prefix("www.") == Some(right_host)
        || right_host.strip_prefix("www.") == Some(left_host)
}

/// An error from [`apply_folder_address`].
#[derive(Debug)]
#[non_exhaustive]
pub enum AddressError {
    /// The collection failed.
    Collection(CollectionError),
    /// The connector configuration is not valid.
    Connector(ConnectorError),
}

impl std::fmt::Display for AddressError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Collection(e) => e.fmt(f),
            Self::Connector(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for AddressError {}

impl From<CollectionError> for AddressError {
    fn from(error: CollectionError) -> Self {
        Self::Collection(error)
    }
}

impl From<ConnectorError> for AddressError {
    fn from(error: ConnectorError) -> Self {
        Self::Connector(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(source: AddressSource, url: &str) -> Address {
        Address {
            source,
            url: url.to_owned(),
        }
    }

    #[test]
    fn the_first_source_gives_the_address_and_each_other_address_is_a_difference() {
        let read = address(AddressSource::Read, "https://a.example/f.xml");
        let stale = address(AddressSource::SelfLink, "https://old.example/f.xml");
        let folder = address(AddressSource::Folder, "https://a.example/f.xml");
        let all = [folder.clone(), stale.clone(), read.clone()];
        assert_eq!(choose(&all), Some(&read));
        assert_eq!(differences(&all), std::slice::from_ref(&stale));
        assert_eq!(choose(&[folder.clone(), stale.clone()]), Some(&stale));
        assert_eq!(choose(std::slice::from_ref(&folder)), Some(&folder));
        assert_eq!(choose(&[]), None);
    }

    #[test]
    fn a_new_feed_url_is_a_difference_and_never_the_address() {
        let moved = address(AddressSource::NewFeedUrl, "https://new.example/f.xml");
        assert_eq!(choose(std::slice::from_ref(&moved)), None);
        assert_eq!(differences(std::slice::from_ref(&moved)), Vec::new());
        let read = address(AddressSource::Read, "https://a.example/f.xml");
        assert_eq!(differences(&[read, moved.clone()]), [moved]);
    }

    #[test]
    fn only_a_starting_www_in_the_host_is_ignored_for_comparison() {
        assert!(
            differs_only_by_www(
                "https://example.test/feed.xml",
                "https://www.example.test/feed.xml"
            ),
            "ADR 0291 item 19: read both www addresses. Fix: compare only a starting www in the host."
        );
        assert!(
            !differs_only_by_www(
                "https://example.test/feed.xml",
                "https://www.example.test/other.xml"
            ),
            "ADR 0291 item 21: a different path is more than www. Fix: compare the full address."
        );
        assert!(
            !differs_only_by_www(
                "https://example.test/feed.xml",
                "https://sub.example.test/feed.xml"
            ),
            "ADR 0291 item 21: a different host is more than www. Fix: compare the full host."
        );
    }

    /// A folder with no address and three linked feeds. Two feeds have read
    /// addresses, and the third feed came from the folder.
    fn folder(a: &str, b: &str, base_url: Option<&str>) -> (Collection, ConnectorId, [FeedId; 3]) {
        let mut collection = Collection::open_in_memory().unwrap();
        let config = LocalFolder::new("/srv", base_url.map(str::to_owned)).config();
        let id = collection
            .add_connector(LocalFolder::KIND, "Home", &config, None)
            .unwrap();
        let first = collection
            .add_feed(Some(a), Some((id, "music/a.xml")))
            .unwrap();
        let second = collection.add_feed(Some(b), Some((id, "b.xml"))).unwrap();
        let third = collection.add_feed(None, Some((id, "c.xml"))).unwrap();
        (collection, id, [first, second, third])
    }

    fn disagreements(collection: &Collection, id: ConnectorId) -> Vec<FeedId> {
        let row = collection.connector(id).unwrap();
        let linked: Vec<FeedRow> = collection.feeds().unwrap();
        folder_disagreements(folder_url(&row).is_some(), &linked)
    }

    #[test]
    fn an_s3_host_gives_its_public_address_as_a_typed_address() {
        let collection = Collection::open_in_memory().unwrap();
        let config = |base_url: Option<&str>| {
            serde_json::json!({
                "endpoint": "https://s3.example.com",
                "region": "auto",
                "bucket": "bk",
                "url_style": "path",
                "prefix": "",
                "base_url": base_url,
            })
            .to_string()
        };
        let with = collection
            .add_connector(
                S3Bucket::KIND,
                "R2",
                &config(Some("https://cdn.example")),
                None,
            )
            .unwrap();
        let without = collection
            .add_connector(S3Bucket::KIND, "R2 b", &config(None), None)
            .unwrap();
        assert_eq!(
            folder_url(&collection.connector(with).unwrap()).as_deref(),
            Some("https://cdn.example")
        );
        assert_eq!(folder_url(&collection.connector(without).unwrap()), None);
    }

    #[test]
    fn an_nsite_host_gives_its_gateway_address_and_a_blossom_host_gives_none() {
        let collection = Collection::open_in_memory().unwrap();
        let key = "01".repeat(32);
        let config = |gateway: Option<&str>| {
            serde_json::json!({
                "public_key": nostr_events::secret_key_parts(&key).unwrap().public_key,
                "d": "album",
                "relays": ["wss://relay.example"],
                "servers": ["https://blob.example"],
                "gateway": gateway,
                "signing": "signer",
            })
            .to_string()
        };
        let id = collection
            .add_connector(NsiteHost::KIND, "Site", &config(Some("gw.example")), None)
            .unwrap();
        let url = folder_url(&collection.connector(id).unwrap()).unwrap();
        assert!(url.starts_with("https://") && url.ends_with("album.gw.example"));
        let default = collection
            .add_connector(NsiteHost::KIND, "Site b", &config(None), None)
            .unwrap();
        let url = folder_url(&collection.connector(default).unwrap()).unwrap();
        assert!(url.ends_with("album.nsite.lol"));
        let blossom = collection
            .add_connector(
                crate::connector::BlossomHost::KIND,
                "Media",
                &config(None),
                None,
            )
            .unwrap();
        assert_eq!(folder_url(&collection.connector(blossom).unwrap()), None);
    }

    #[test]
    fn an_sftp_host_gives_its_public_address_as_a_typed_address() {
        let collection = Collection::open_in_memory().unwrap();
        let config = |base_url: Option<&str>| {
            serde_json::json!({
                "host": "sftp.example.com",
                "port": 22,
                "user": "me",
                "root": "/srv/feeds",
                "base_url": base_url,
                "login": "agent",
                "host_key": "SHA256:abc",
            })
            .to_string()
        };
        let with = collection
            .add_connector(
                SftpHost::KIND,
                "Host",
                &config(Some("https://cdn.example")),
                None,
            )
            .unwrap();
        let without = collection
            .add_connector(SftpHost::KIND, "Host b", &config(None), None)
            .unwrap();
        assert_eq!(
            folder_url(&collection.connector(with).unwrap()).as_deref(),
            Some("https://cdn.example")
        );
        assert_eq!(folder_url(&collection.connector(without).unwrap()), None);
    }

    #[test]
    fn candidates_that_agree_give_the_folder_address_and_the_feed_from_the_folder_gets_it() {
        let (mut collection, id, [_, _, third]) = folder(
            "https://m.example/feeds/music/a.xml",
            "https://m.example/feeds/b.xml",
            None,
        );
        let outcome = apply_folder_address(&mut collection, id, &HostEnv::default()).unwrap();
        let url = "https://m.example/feeds".to_owned();
        assert_eq!(
            outcome,
            FolderAddress::Inferred {
                url: url.clone(),
                new: true
            }
        );
        let row = collection.connector(id).unwrap();
        assert_eq!(folder_url(&row), Some(url.clone()));
        let feed = collection.feed(third).unwrap();
        assert_eq!(
            feed.public_url.as_deref(),
            Some("https://m.example/feeds/c.xml")
        );
        assert_eq!(feed.address_source, Some(AddressSource::Folder));
        assert_eq!(disagreements(&collection, id), Vec::new());
        // A second match keeps the inferred address.
        assert_eq!(
            apply_folder_address(&mut collection, id, &HostEnv::default()).unwrap(),
            FolderAddress::Inferred { url, new: false }
        );
    }

    #[test]
    fn candidates_that_disagree_give_no_folder_address_and_the_host_lists_them() {
        let (mut collection, id, [first, second, third]) = folder(
            "https://m.example/music/a.xml",
            "https://cdn.example/b.xml",
            None,
        );
        let outcome = apply_folder_address(&mut collection, id, &HostEnv::default()).unwrap();
        assert_eq!(outcome, FolderAddress::Different);
        assert_eq!(folder_url(&collection.connector(id).unwrap()), None);
        assert_eq!(collection.feed(third).unwrap().public_url, None);
        assert_eq!(disagreements(&collection, id), [first, second]);
    }

    #[test]
    fn an_address_that_the_user_typed_stays_and_the_host_lists_each_other_feed() {
        let (mut collection, id, [first, second, third]) = folder(
            "https://m.example/music/a.xml",
            "https://cdn.example/b.xml",
            Some("https://m.example"),
        );
        let outcome = apply_folder_address(&mut collection, id, &HostEnv::default()).unwrap();
        assert_eq!(
            outcome,
            FolderAddress::Typed {
                url: "https://m.example".to_owned()
            }
        );
        assert_eq!(
            folder_url(&collection.connector(id).unwrap()).as_deref(),
            Some("https://m.example")
        );
        assert_eq!(
            collection.feed(second).unwrap().public_url.as_deref(),
            Some("https://cdn.example/b.xml")
        );
        assert_eq!(
            collection.feed(third).unwrap().public_url.as_deref(),
            Some("https://m.example/c.xml")
        );
        assert_eq!(disagreements(&collection, id), [second]);
        assert!(!disagreements(&collection, id).contains(&first));
    }

    #[test]
    fn a_candidate_is_the_start_of_an_address_that_ends_with_the_path() {
        assert_eq!(
            folder_candidate("https://music.example/feeds/a/album.xml", "a/album.xml").as_deref(),
            Some("https://music.example/feeds")
        );
        assert_eq!(
            folder_candidate("https://music.example/album.xml", "album.xml").as_deref(),
            Some("https://music.example")
        );
        assert_eq!(
            folder_candidate("https://music.example/myalbum.xml", "album.xml"),
            None
        );
        assert_eq!(folder_candidate("https:///album.xml", "album.xml"), None);
        assert_eq!(folder_candidate("album.xml", "album.xml"), None);
    }
}
