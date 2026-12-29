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
    self, Connector, ConnectorError, HostEnv, LocalFolder, NsiteHost, PublicFeedRead, S3Bucket,
    S3Config, SftpConfig, SftpHost,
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
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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

/// The addresses and written bytes of a completed SFTP or S3 address move.
#[derive(PartialEq, Eq)]
pub struct RemotePointerCheck {
    movement: HostAddressMove,
    written: Vec<u8>,
}

impl RemotePointerCheck {
    /// Prepare a check after the reviewed write (ADR 0366 item 46).
    ///
    /// # Errors
    /// Gives an error when the collection data cannot be read.
    pub fn for_feed(
        collection: &Collection,
        feed: FeedId,
    ) -> Result<Option<Self>, crate::pipeline::PipelineError> {
        let Some(movement) = host_address_move(collection, feed)?.filter(|value| value.completed)
        else {
            return Ok(None);
        };
        let row = collection.feed(feed)?;
        let host = ConnectorId(movement.connector_id);
        if row.connector_id != Some(host)
            || row.public_url.as_deref() != Some(movement.url.as_str())
            || !matches!(
                collection.connector(host)?.kind.as_str(),
                S3Bucket::KIND | SftpHost::KIND
            )
        {
            return Ok(None);
        }
        Ok(collection
            .written_xml(feed)?
            .map(|written| Self { movement, written }))
    }

    /// Read the earlier address. A different file gives a pointer.
    #[must_use]
    pub fn read(&self, web: &crate::web::Web) -> bool {
        crate::outside::read_hosted(web, &self.movement.from_url)
            .is_some_and(|bytes| bytes != self.written)
    }

    /// Record the result if the current move and written bytes agree with the check.
    ///
    /// # Errors
    /// Gives an error when the collection data cannot be read or saved.
    pub fn record(
        mut self,
        collection: &Collection,
        feed: FeedId,
        pointer: bool,
    ) -> Result<Option<HostAddressMove>, crate::pipeline::PipelineError> {
        if Self::for_feed(collection, feed)?.as_ref() != Some(&self) {
            return Ok(None);
        }
        if self.movement.pointer != pointer {
            self.movement.pointer = pointer;
            collection.set_setting(
                &format!("host_address_move_{}", feed.0),
                &serde_json::json!(self.movement),
            )?;
        }
        Ok(Some(self.movement))
    }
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
    link_host_feeds(collection, host.id)?;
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
    let connector = collection.connector(host)?;
    for row in collection.feeds()? {
        if row.connector_id == Some(host)
            && collection.feed_write(row.id)?.is_none()
            && temporary_feed_from_public(collection, &connector, &row)?.is_none()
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

pub(crate) fn links_by_address(row: &ConnectorRow) -> bool {
    matches!(
        row.kind.as_str(),
        LocalFolder::KIND | connector::TEMPORARY_KIND | connector::MANUAL_KIND
    ) && !connector::is_expired_temporary(row)
        && folder_url(row).is_some()
}

fn public_http_url(address: &str) -> Option<url::Url> {
    let url = url::Url::parse(address).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none())
    .then_some(url)
}

pub(crate) fn path_below(base: &str, address: &str) -> Option<String> {
    let mut base = public_http_url(base)?;
    let address = public_http_url(address)?;
    if base.origin() != address.origin() || base.query().is_some() || base.fragment().is_some() {
        return None;
    }
    if !base.path().ends_with('/') {
        base.path_segments_mut().ok()?.push("");
    }
    let suffix = address.path().strip_prefix(base.path())?;
    let path = suffix
        .split('/')
        .map(|segment| {
            let decoded = crate::host_layout::decode_path(segment)?;
            (!decoded.is_empty()
                && !matches!(decoded.as_str(), "." | "..")
                && !decoded.contains(['/', '\\', '\0']))
            .then_some(decoded)
        })
        .collect::<Option<Vec<_>>>()?
        .join("/");
    connector::relative_path(&path).ok()?;
    Some(path)
}

fn address_hosts(collection: &Collection) -> Result<Vec<(ConnectorRow, String)>, CollectionError> {
    Ok(collection
        .connectors()?
        .into_iter()
        .filter_map(|host| {
            let base = folder_url(&host)?;
            Some((host, base))
        })
        .collect())
}

fn address_match<'a>(
    hosts: &'a [(ConnectorRow, String)],
    address: &str,
) -> Option<(&'a ConnectorRow, String)> {
    let url = public_http_url(address)?;
    if url.query().is_some() || url.fragment().is_some() {
        return None;
    }
    let mut matches = hosts
        .iter()
        .filter_map(|(host, base)| Some((host, base, path_below(base, address)?)));
    let (host, base, path) = matches.next()?;
    (matches.next().is_none()
        && links_by_address(host)
        && gives_exact_address(base, &path, address))
    .then_some((host, path))
}

fn gives_exact_address(base: &str, path: &str, address: &str) -> bool {
    address
        == format!(
            "{}/{}",
            base.trim_end_matches('/'),
            crate::web::url_path(path)
        )
}

fn can_link_address(
    collection: &Collection,
    host: &ConnectorRow,
    path: &str,
    guid: Option<&str>,
    feed: Option<FeedId>,
) -> Result<bool, CollectionError> {
    if collection.feed_path_in_use(host.id, path)? {
        return Ok(false);
    }
    let guid = guid.filter(|guid| !guid.is_empty());
    if host.kind == connector::TEMPORARY_KIND {
        return Ok(guid.is_some()
            && match feed {
                Some(id) => collection.feed_write(id)?.is_none(),
                None => true,
            });
    }
    if host.kind != LocalFolder::KIND {
        return Ok(true);
    }
    let Some(guid) = guid else {
        return Ok(false);
    };
    let found = LocalFolder::from_config(&host.config)
        .and_then(|folder| folder.read(path))
        .ok()
        .flatten()
        .and_then(|file| crate::xml::Document::parse_bytes(&file.bytes).ok())
        .and_then(|document| crate::feed::Feed::read(&document).ok())
        .and_then(|feed| feed.podcast_guid);
    Ok(found.is_some_and(|found| found.eq_ignore_ascii_case(guid)))
}

pub(crate) fn feed_address_match(
    collection: &Collection,
    address: &str,
    guid: Option<&str>,
    feed: Option<FeedId>,
) -> Result<Option<(ConnectorId, String)>, CollectionError> {
    let hosts = address_hosts(collection)?;
    let Some((host, path)) = address_match(&hosts, address) else {
        return Ok(None);
    };
    Ok(can_link_address(collection, host, &path, guid, feed)?.then_some((host.id, path)))
}

/// Give the file path if the feed can use this file host by its public address.
///
/// # Errors
/// Gives a collection error when Studio cannot read the feed or file host data.
pub fn linkable_feed_path(
    collection: &Collection,
    id: ConnectorId,
    feed: &FeedRow,
) -> Result<Option<String>, CollectionError> {
    existing_feed_link_path(collection, &address_hosts(collection)?, id, feed)
}

fn existing_feed_link_path(
    collection: &Collection,
    hosts: &[(ConnectorRow, String)],
    id: ConnectorId,
    feed: &FeedRow,
) -> Result<Option<String>, CollectionError> {
    if feed.connector_id.is_some()
        || feed.host_deleted
        || collection.draft_feed_move(feed.id)?.is_some()
    {
        return Ok(None);
    }
    let Some((host, path)) = feed
        .public_url
        .as_deref()
        .and_then(|address| address_match(hosts, address))
    else {
        return Ok(None);
    };
    Ok((host.id == id
        && can_link_address(
            collection,
            host,
            &path,
            feed.podcast_guid.as_deref(),
            Some(feed.id),
        )?)
    .then_some(path))
}

fn temporary_feed_from_public<'a>(
    collection: &Collection,
    host: &ConnectorRow,
    feed: &'a FeedRow,
) -> Result<Option<(&'a str, &'a str)>, CollectionError> {
    let (Some(path), Some(url)) = (feed.path.as_deref(), feed.public_url.as_deref()) else {
        return Ok(None);
    };
    Ok((host.kind == connector::TEMPORARY_KIND
        && feed.connector_id == Some(host.id)
        && !connector::is_expired_temporary(host)
        && !feed.host_deleted
        && feed.address_source.is_some_and(AddressSource::is_from_feed)
        && feed.last_version.is_some()
        && public_http_url(url)
            .is_some_and(|url| url.query().is_none() && url.fragment().is_none())
        && folder_url(host)
            .and_then(|base| path_below(&base, url))
            .as_deref()
            == Some(path)
        && collection.feed_write(feed.id)?.is_none())
    .then_some((path, url)))
}

/// The collection expects a temporary area in this condition to read the feed from its public address.
///
/// # Errors
/// Gives a collection error when Studio cannot read the write record.
pub fn is_temporary_feed_from_public(
    collection: &Collection,
    host: &ConnectorRow,
    feed: &FeedRow,
) -> Result<bool, CollectionError> {
    Ok(temporary_feed_from_public(collection, host, feed)?.is_some())
}

/// Give the public reads of feeds before their first temporary write.
///
/// # Errors
/// Gives a collection error when Studio cannot read the feeds.
pub fn temporary_first_copies(
    collection: &Collection,
    host: &ConnectorRow,
) -> Result<Vec<PublicFeedRead>, CollectionError> {
    let mut copies = Vec::new();
    for feed in collection.feeds()? {
        if let Some((path, url)) = temporary_feed_from_public(collection, host, &feed)? {
            copies.push(PublicFeedRead {
                path: path.to_owned(),
                address: url.to_owned(),
                guid: feed.podcast_guid,
            });
        }
    }
    Ok(copies)
}

pub(crate) fn keep_temporary_feed_addresses(
    collection: &Collection,
    old: &ConnectorRow,
    new: &ConnectorRow,
) -> Result<(), CollectionError> {
    // An expired area keeps the links of its feeds for a move (ADR 0122 item 10).
    if old.kind != connector::TEMPORARY_KIND
        || !links_by_address(old)
        || connector::is_expired_temporary(new)
    {
        return Ok(());
    }
    let base = folder_url(new);
    if base == folder_url(old) {
        return Ok(());
    }
    let mut first_copies = Vec::new();
    let mut occupied = std::collections::HashSet::new();
    for feed in collection.feeds()? {
        if let Some((_, address)) = temporary_feed_from_public(collection, old, &feed)? {
            first_copies.push((
                feed.id,
                base.as_deref().and_then(|base| {
                    path_below(base, address)
                        .filter(|path| gives_exact_address(base, path, address))
                }),
            ));
        } else if feed.connector_id == Some(old.id)
            && let Some(path) = feed.path
        {
            occupied.insert(path);
        }
    }
    for (feed, path) in first_copies {
        if let Some(path) = path {
            if occupied.contains(&path) {
                return Err(CollectionError::with_kind(
                    crate::collection::CollectionErrorKind::Conflict,
                    format!("{path} is the path of a different feed on this file host"),
                ));
            }
            collection.put_feed_connector(feed, old.id, &path)?;
            occupied.insert(path);
        } else {
            collection.clear_feed_location(feed)?;
        }
    }
    Ok(())
}

/// Connect the feeds below the public address of this host
///
/// # Errors
/// Gives a collection error when Studio cannot keep a link.
pub fn link_host_feeds(
    collection: &Collection,
    id: ConnectorId,
) -> Result<Vec<FeedId>, CollectionError> {
    if !links_by_address(&collection.connector(id)?) {
        return Ok(Vec::new());
    }
    collection.feed_creation_transaction(|| {
        let hosts = address_hosts(collection)?;
        let mut linked = Vec::new();
        for feed in collection.feeds()? {
            if let Some(path) = existing_feed_link_path(collection, &hosts, id, &feed)? {
                collection.put_feed_connector(feed.id, id, &path)?;
                linked.push(feed.id);
            }
        }
        if !linked.is_empty() {
            crate::host_layout::detect(collection, id)?;
        }
        Ok(linked)
    })
}

/// Find the public folder that feeds with no file host share
///
/// # Errors
/// Gives a collection error when Studio cannot read the feeds.
pub fn unlinked_public_folder(collection: &Collection) -> Result<Option<String>, CollectionError> {
    let urls = collection
        .feeds()?
        .into_iter()
        .filter(|feed| feed.connector_id.is_none() && !feed.host_deleted)
        .filter_map(|feed| public_http_url(feed.public_url.as_deref()?))
        .collect::<Vec<_>>();
    let Some(first) = urls.first() else {
        return Ok(None);
    };
    if urls.iter().any(|url| url.origin() != first.origin()) {
        return Ok(None);
    }
    let mut files = urls.into_iter().filter(|url| !url.path().ends_with('/'));
    let Some(mut folder) = files.next() else {
        return Ok(None);
    };
    folder.set_query(None);
    folder.set_fragment(None);
    let Ok(mut segments) = folder.path_segments_mut() else {
        return Ok(None);
    };
    segments.pop().push("");
    drop(segments);
    for url in files {
        while !url.path().starts_with(folder.path()) {
            let Ok(mut segments) = folder.path_segments_mut() else {
                return Ok(None);
            };
            segments.pop_if_empty().pop().push("");
        }
    }
    Ok(Some(folder.to_string()))
}

#[cfg(test)]
mod public_folder_tests {
    use super::*;

    const BASE: &str = "https://files.example/music";
    const URL: &str = "https://files.example/music/sara-jade/first%20album.xml";

    fn config() -> String {
        serde_json::json!({
            "root": "unused",
            "base_url": BASE,
            "keeps_names": true,
            "keeps_address_on_replace": true
        })
        .to_string()
    }

    const PATH: &str = "sara-jade/first album.xml";
    const FEED_XML: &str = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>First Album</title><podcast:guid>12f178a8-ff3c-4dcc-a714-301e5576e7cb</podcast:guid></channel></rss>"#;

    fn read_feed(collection: &mut Collection, url: &str) -> FeedId {
        let id = collection.add_feed(Some(url), None).unwrap();
        record_feed(collection, id);
        id
    }

    fn record_feed(collection: &mut Collection, id: FeedId) {
        record_feed_xml(collection, id, FEED_XML);
    }

    fn record_feed_xml(collection: &mut Collection, id: FeedId, xml: &str) {
        let document = crate::xml::Document::parse(xml).unwrap();
        let feed = crate::feed::Feed::read(&document).unwrap();
        let version = crate::digest::content_version(xml.as_bytes());
        collection.record_state(id, &feed, &version).unwrap();
    }

    fn check_public_folder_link(host_first: bool, kind: &str, check_draft: bool) {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("sara-jade")).unwrap();
        std::fs::write(folder.path().join(PATH), FEED_XML).unwrap();
        let mut config: serde_json::Value = serde_json::from_str(&config()).unwrap();
        config["root"] = serde_json::json!(folder.path());
        let mut collection = Collection::open_in_memory().unwrap();
        let add_host = |collection: &Collection| {
            collection
                .add_connector(kind, "Files", &config.to_string(), None)
                .unwrap()
        };
        let host = host_first.then(|| add_host(&collection));
        let id = if host_first && check_draft {
            // Give the feed a public address after its first read.
            let id = collection.add_feed(None, None).unwrap();
            record_feed(&mut collection, id);
            collection
                .set_address(id, AddressSource::Read, Some(URL))
                .unwrap();
            id
        } else {
            read_feed(&mut collection, URL)
        };
        let before = collection.feed(id).unwrap();
        let draft = crate::collection::DraftRow {
            base_version: before.last_version.clone(),
            base_xml: FEED_XML.as_bytes().to_vec(),
            draft_xml: FEED_XML.replace("First Album", "Edited Album").into_bytes(),
        };
        if check_draft {
            assert_eq!(before.connector_id, None);
            collection.save_draft(id, &draft).unwrap();
            if let Some(host) = host {
                assert_eq!(link_host_feeds(&collection, host).unwrap(), [id]);
            }
        }
        let host = host.unwrap_or_else(|| add_host(&collection));
        let feed = collection.feed(id).unwrap();
        assert_eq!(feed.connector_id, Some(host), "{kind}, {host_first}");
        assert_eq!(feed.path.as_deref(), Some(PATH));
        assert_eq!(feed.public_url.as_deref(), Some(URL));
        assert_eq!(feed.public_url, before.public_url);
        assert_eq!(feed.address_source, Some(AddressSource::Read));
        assert!(before.podcast_guid.is_some());
        assert_eq!(feed.podcast_guid, before.podcast_guid);
        assert_eq!(feed.known_guid, before.known_guid);
        assert_eq!(feed.last_version, before.last_version);
        if check_draft {
            let saved = collection.draft(id).unwrap().unwrap();
            assert_eq!(saved.draft_xml, draft.draft_xml);
            assert_eq!(saved.base_xml, draft.base_xml);
            assert_eq!(saved.base_version, draft.base_version);
        }
    }

    #[test]
    fn public_folder_links_in_both_creation_orders() {
        for kind in [LocalFolder::KIND, "manual", "temporary"] {
            for host_first in [false, true] {
                check_public_folder_link(host_first, kind, false);
                check_public_folder_link(host_first, kind, true);
            }
        }
    }

    #[test]
    fn a_local_address_requires_a_file_with_the_same_guid() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("sara-jade")).unwrap();
        let path = folder.path().join(PATH);
        let mut collection = Collection::open_in_memory().unwrap();
        let config = LocalFolder::new(folder.path().to_owned(), Some(BASE.to_owned())).config();
        let host = collection
            .add_connector("local", "Folder", &config, None)
            .unwrap();
        let feed = read_feed(&mut collection, URL);
        assert_eq!(collection.feed(feed).unwrap().connector_id, None);
        assert_eq!(
            link_host_feeds(&collection, host).unwrap(),
            Vec::<FeedId>::new()
        );

        let other = FEED_XML.replace("12f178a8-ff3c-4dcc-a714-301e5576e7cb", "other-feed");
        std::fs::write(&path, other).unwrap();
        assert_eq!(
            link_host_feeds(&collection, host).unwrap(),
            Vec::<FeedId>::new()
        );
        assert_eq!(collection.feed(feed).unwrap().connector_id, None);

        std::fs::write(&path, FEED_XML).unwrap();
        assert_eq!(link_host_feeds(&collection, host).unwrap(), vec![feed]);
        assert_eq!(collection.feed(feed).unwrap().connector_id, Some(host));
    }

    #[test]
    fn two_empty_guids_do_not_match_on_a_local_host() {
        let folder = tempfile::tempdir().unwrap();
        let config = LocalFolder::new(folder.path().to_owned(), Some(BASE.to_owned())).config();
        let xml = FEED_XML.replace(
            "<podcast:guid>12f178a8-ff3c-4dcc-a714-301e5576e7cb</podcast:guid>",
            "<podcast:guid/>",
        );
        std::fs::create_dir(folder.path().join("sara-jade")).unwrap();
        std::fs::write(folder.path().join(PATH), &xml).unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        let host = collection
            .add_connector("local", "Folder", &config, None)
            .unwrap();
        let id = collection.add_feed(Some(URL), None).unwrap();
        record_feed_xml(&mut collection, id, &xml);
        let feed = collection.feed(id).unwrap();
        assert_eq!(feed.podcast_guid.as_deref(), Some(""));
        assert_eq!(feed.connector_id, None);
        assert_eq!(
            link_host_feeds(&collection, host).unwrap(),
            [] as [FeedId; 0]
        );
    }

    #[test]
    fn a_temporary_address_requires_a_nonempty_guid() {
        for guid_tag in ["", "<podcast:guid/>"] {
            let xml = FEED_XML.replace(
                "<podcast:guid>12f178a8-ff3c-4dcc-a714-301e5576e7cb</podcast:guid>",
                guid_tag,
            );
            for kind in ["temporary", "manual"] {
                let mut collection = Collection::open_in_memory().unwrap();
                let id = collection.add_feed(Some(URL), None).unwrap();
                record_feed_xml(&mut collection, id, &xml);
                let host = collection
                    .add_connector(kind, "Files", &config(), None)
                    .unwrap();
                let expected_host = (kind == "manual").then_some(host);
                assert_eq!(collection.feed(id).unwrap().connector_id, expected_host);

                let url = format!("{BASE}/second.xml");
                let id = collection.add_feed(Some(&url), None).unwrap();
                record_feed_xml(&mut collection, id, &xml);
                assert_eq!(collection.feed(id).unwrap().connector_id, expected_host);
            }
        }
    }

    #[test]
    fn a_feed_with_a_write_record_stays_unlinked_from_a_temporary_area() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = read_feed(&mut collection, URL);
        collection.record_feed_write(id, 1, None).unwrap();
        let host = collection
            .add_connector("temporary", "Files", &config(), None)
            .unwrap();
        let feed = collection.feed(id).unwrap();
        assert_eq!(feed.connector_id, None);
        assert_eq!(feed.path, None);
        assert_eq!(
            link_host_feeds(&collection, host).unwrap(),
            [] as [FeedId; 0]
        );
        assert!(collection.feed_write(id).unwrap().is_some());

        let url = format!("{BASE}/second.xml");
        let id = collection.add_feed(Some(&url), None).unwrap();
        collection.record_feed_write(id, 1, None).unwrap();
        record_feed(&mut collection, id);
        assert_eq!(collection.feed(id).unwrap().connector_id, None);
    }

    #[test]
    fn a_deleted_feed_stays_unlinked_and_gives_no_folder_suggestion() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = collection
            .add_connector("temporary", "Files", &config(), None)
            .unwrap();
        let feed = read_feed(&mut collection, URL);
        collection
            .record_feed_host_delete(feed, host, PATH)
            .unwrap();
        assert_eq!(
            link_host_feeds(&collection, host).unwrap(),
            Vec::<FeedId>::new()
        );
        assert_eq!(collection.feed(feed).unwrap().connector_id, None);
        assert_eq!(unlinked_public_folder(&collection).unwrap(), None);
    }

    #[test]
    fn an_address_with_a_query_or_fragment_stays_unlinked() {
        let mut collection = Collection::open_in_memory().unwrap();
        let queried = format!("{URL}?feed=1");
        assert_eq!(path_below(BASE, &queried).as_deref(), Some(PATH));
        let first = read_feed(&mut collection, &queried);
        let host = collection
            .add_connector("temporary", "Files", &config(), None)
            .unwrap();
        let second = read_feed(&mut collection, &format!("{URL}#feed"));
        assert_eq!(
            link_host_feeds(&collection, host).unwrap(),
            Vec::<FeedId>::new()
        );
        for feed in [first, second] {
            assert_eq!(collection.feed(feed).unwrap().connector_id, None);
        }
    }

    #[test]
    fn a_path_already_held_by_another_feed_stays_unlinked() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = collection
            .add_connector("temporary", "Files", &config(), None)
            .unwrap();
        collection.add_feed(None, Some((host, PATH))).unwrap();
        let feed = read_feed(&mut collection, URL);
        assert_eq!(
            link_host_feeds(&collection, host).unwrap(),
            Vec::<FeedId>::new()
        );
        assert_eq!(collection.feed(feed).unwrap().connector_id, None);
    }

    #[test]
    fn a_draft_move_prevents_a_link_by_address() {
        let mut collection = Collection::open_in_memory().unwrap();
        let destination = collection
            .add_connector("temporary", "Destination", "{}", None)
            .unwrap();
        let feed = read_feed(&mut collection, URL);
        collection
            .set_draft_feed_move(feed, destination, "release.xml", None)
            .unwrap();
        let host = collection
            .add_connector("temporary", "Files", &config(), None)
            .unwrap();
        assert_eq!(
            link_host_feeds(&collection, host).unwrap(),
            Vec::<FeedId>::new()
        );
        assert_eq!(collection.feed(feed).unwrap().connector_id, None);
        assert_eq!(
            collection
                .draft_feed_move(feed)
                .unwrap()
                .unwrap()
                .connector_id,
            destination
        );
    }

    #[test]
    fn a_different_encoded_address_prevents_a_link_by_address() {
        let mut collection = Collection::open_in_memory().unwrap();
        let address = format!("{BASE}/first+album.xml");
        assert_eq!(
            path_below(BASE, &address).as_deref(),
            Some("first+album.xml")
        );
        let before_host = read_feed(&mut collection, &address);
        let host = collection
            .add_connector("temporary", "Files", &config(), None)
            .unwrap();
        let after_host = read_feed(&mut collection, &address);
        assert_eq!(
            link_host_feeds(&collection, host).unwrap(),
            Vec::<FeedId>::new()
        );
        for feed in [before_host, after_host] {
            assert_eq!(collection.feed(feed).unwrap().connector_id, None);
        }
    }

    #[test]
    fn clearing_the_temporary_base_removes_the_link_and_keeps_the_public_feed() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = collection
            .add_connector("temporary", "Files", &config(), None)
            .unwrap();
        let id = read_feed(&mut collection, URL);
        let before = collection.feed(id).unwrap();
        assert_eq!(before.connector_id, Some(host));
        let draft = crate::collection::DraftRow {
            base_version: before.last_version.clone(),
            base_xml: FEED_XML.as_bytes().to_vec(),
            draft_xml: FEED_XML.replace("First Album", "Edited Album").into_bytes(),
        };
        collection.save_draft(id, &draft).unwrap();
        collection
            .set_connector_config(host, r#"{"base_url":null}"#)
            .unwrap();
        let after = collection.feed(id).unwrap();
        assert_eq!(after.connector_id, None);
        assert_eq!(after.path, None);
        assert_eq!(after.public_url, before.public_url);
        assert_eq!(after.address_source, before.address_source);
        assert_eq!(after.podcast_guid, before.podcast_guid);
        assert_eq!(after.last_version, before.last_version);
        let saved = collection.draft(id).unwrap().unwrap();
        assert_eq!(saved.base_version, draft.base_version);
        assert_eq!(saved.base_xml, draft.base_xml);
        assert_eq!(saved.draft_xml, draft.draft_xml);
    }

    #[test]
    fn a_changed_temporary_base_keeps_only_the_exact_public_address() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = collection
            .add_connector(
                "temporary",
                "Files",
                r#"{"base_url":"https://files.example/music+live"}"#,
                None,
            )
            .unwrap();
        let address = "https://files.example/music+live/album.xml";
        let inexact = read_feed(&mut collection, address);
        assert_eq!(collection.feed(inexact).unwrap().connector_id, Some(host));

        collection
            .set_connector_config(host, r#"{"base_url":"https://files.example/"}"#)
            .unwrap();
        let row = collection.feed(inexact).unwrap();
        assert_eq!(row.connector_id, None);
        assert_eq!(row.path, None);
        assert_eq!(row.public_url.as_deref(), Some(address));

        let exact = read_feed(&mut collection, URL);
        assert_eq!(
            collection.feed(exact).unwrap().path.as_deref(),
            Some("music/sara-jade/first album.xml")
        );
        collection.set_connector_config(host, &config()).unwrap();
        let row = collection.feed(exact).unwrap();
        assert_eq!(row.connector_id, Some(host));
        assert_eq!(row.path.as_deref(), Some(PATH));
        assert_eq!(row.public_url.as_deref(), Some(URL));
    }

    #[test]
    fn a_feed_on_a_second_site_prevents_the_folder_suggestion() {
        let mut collection = Collection::open_in_memory().unwrap();
        read_feed(&mut collection, URL);
        assert_eq!(
            unlinked_public_folder(&collection).unwrap().as_deref(),
            Some("https://files.example/music/sara-jade/")
        );
        read_feed(&mut collection, "https://other.example/feeds/");
        assert_eq!(unlinked_public_folder(&collection).unwrap(), None);
    }

    #[test]
    fn public_folder_requires_a_unique_host_that_can_link_by_address() {
        let mut collection = Collection::open_in_memory().unwrap();
        let s3 = serde_json::json!({
            "bucket": "test", "region": "us-east-1", "endpoint": "https://s3.example",
            "url_style": "path", "base_url": BASE
        });
        let s3 = collection
            .add_connector("s3", "S3", &s3.to_string(), None)
            .unwrap();
        assert_eq!(
            folder_url(&collection.connector(s3).unwrap()).as_deref(),
            Some(BASE)
        );
        let first = read_feed(&mut collection, URL);
        assert_eq!(collection.feed(first).unwrap().connector_id, None);
        collection
            .add_connector("temporary", "Folder", &config(), None)
            .unwrap();
        assert_eq!(collection.feed(first).unwrap().connector_id, None);
        collection.delete_connector(s3).unwrap();
        let nested = config().replace(BASE, &format!("{BASE}/sara-jade"));
        collection
            .add_connector("manual", "Upload", &nested, None)
            .unwrap();
        let second = read_feed(&mut collection, URL);
        assert_eq!(collection.feed(first).unwrap().connector_id, None);
        assert_eq!(collection.feed(second).unwrap().connector_id, None);
    }

    #[test]
    fn public_folder_uses_the_origin_and_complete_path_segments() {
        assert_eq!(
            path_below(BASE, URL).as_deref(),
            Some("sara-jade/first album.xml")
        );
        for wrong in [
            "https://files.example/music-old/song.xml",
            "https://www.files.example/music/song.xml",
            "https://files.example:444/music/song.xml",
            "https://files.example/music/a%2fb.xml",
            "https://files.example/music/a%5cb.xml",
            "https://files.example/music/",
        ] {
            assert_eq!(path_below(BASE, wrong), None, "{wrong}");
        }
        assert_eq!(
            path_below(
                "https://files.example/Live%20Music",
                "https://files.example/Live%20Music/feed.xml"
            )
            .as_deref(),
            Some("feed.xml")
        );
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
/// candidates are different, these are the feeds that give a candidate. A site
/// that changes the file names gives each file its own address, so its feeds
/// have no common folder address to compare.
#[must_use]
pub fn folder_disagreements(host: &ConnectorRow, linked: &[FeedRow]) -> Vec<FeedId> {
    if folder_url(host).is_some() {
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
    let changes_names = host.kind == connector::MANUAL_KIND
        && !serde_json::from_str::<connector::ManualHostConfig>(&host.config)
            .is_ok_and(|config| config.keeps_names);
    if changes_names || !matches!(candidates(linked), Candidates::Different) {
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
        folder_disagreements(&row, &linked)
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
    fn a_site_that_changes_the_file_names_lists_no_different_address() {
        let rule = "Finding 264, ADR 0366 item 10. Examine keeps_names in folder_disagreements.";
        let (collection, id, [first, second, _]) = folder(
            "https://m.example/17/music/a.xml",
            "https://m.example/42/b.xml",
            None,
        );
        let mut host = collection.connector(id).unwrap();
        let linked = collection.feeds().unwrap();
        host.kind = connector::MANUAL_KIND.to_owned();
        for (keeps_names, expected) in [(false, vec![]), (true, vec![first, second])] {
            host.config = serde_json::json!({
                "keeps_address_on_replace": true,
                "keeps_names": keeps_names,
            })
            .to_string();
            assert_eq!(folder_disagreements(&host, &linked), expected, "{rule}");
        }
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
