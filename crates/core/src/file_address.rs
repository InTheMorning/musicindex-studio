//! Draft moves of file addresses (ADR 0352 items 7 to 12 and 29).
//!
//! A move uses the existing Copy and Hold operations. The write checks
//! the new copy and keeps the old copy for a subsequent deletion.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::collection::{Collection, DraftOperationId, DraftOperationKind, FeedId};
use crate::feed::{Feed, Item};
use crate::feed_check::IndexFacts;
use crate::feed_reads::{FileReads, IndexReads, NetworkFacts};
use crate::inventory::Hosts;
use crate::library::Library;
use crate::pipeline::{self, PipelineError};
use crate::xml::Document;

/// The status of the new file address
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Status {
    /// The read succeeded, or a draft copy puts the file there.
    Present,
    /// The host gave 404 or 410.
    Missing {
        /// The HTTP status.
        http_status: u16,
    },
    /// The read did not give the status.
    Unknown,
}

/// The facts for one changed address
#[derive(Debug, Serialize)]
pub struct Facts {
    /// The old address identifies a library file on the same host.
    pub movable: bool,
    /// The status of the new address.
    pub status: Status,
    /// Music Index holds the feed, and its base XML names the old address.
    pub index_has_old: bool,
}

/// The operations that a move found in the draft. An undo of the move gives
/// them back.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replaced {
    /// The addresses of the copies that the move removed.
    #[serde(default)]
    pub copies: Vec<String>,
    /// The draft had a hold of the old file before the move.
    #[serde(default)]
    pub hold: bool,
}

/// Local facts that a caller can read before a network read
#[derive(Debug)]
pub struct Inputs {
    movable: bool,
    planned: bool,
    new: String,
    old_in_base: bool,
    guid: Option<String>,
}

fn base(collection: &Collection, id: FeedId) -> Result<Option<Feed>, PipelineError> {
    collection
        .draft(id)?
        .filter(|draft| !draft.base_xml.is_empty())
        .map(|draft| {
            let document = Document::parse_bytes(&draft.base_xml)?;
            Ok(Feed::read(&document)?)
        })
        .transpose()
}

/// The file addresses of one field or one list. An address of a list has no
/// fixed position, because the user can add and remove entries.
type Group<'a> = ((Option<&'a str>, &'static str), Vec<&'a str>);

/// Give the file addresses of an item, with one group for each field.
fn item_groups(item: &Item) -> Vec<Group<'_>> {
    let guid = item.guid.as_deref();
    let enclosure = item.enclosure.as_ref().and_then(|file| file.url.as_deref());
    let images = item.images.iter();
    let transcripts = item.transcripts.iter();
    let sources = item
        .alternate_enclosures
        .iter()
        .flat_map(|file| &file.value.sources);
    vec![
        ((guid, "enclosure"), enclosure.into_iter().collect()),
        ((guid, "image"), item.image.as_deref().into_iter().collect()),
        (
            (guid, "images"),
            images
                .filter_map(|image| image.value.href.as_deref())
                .collect(),
        ),
        (
            (guid, "transcripts"),
            transcripts
                .filter_map(|file| file.value.url.as_deref())
                .collect(),
        ),
        (
            (guid, "sources"),
            sources.filter_map(|source| source.uri.as_deref()).collect(),
        ),
    ]
}

/// Give the file addresses of a feed. Each group has the GUID of its item.
/// An item with no GUID gives an empty GUID.
fn address_groups(feed: &Feed) -> Vec<Group<'_>> {
    let rss = feed
        .rss_image
        .as_ref()
        .and_then(|image| image.url.as_deref());
    let images = feed.images.iter();
    let mut found = vec![
        ((None, "image"), feed.image.as_deref().into_iter().collect()),
        ((None, "rss_image"), rss.into_iter().collect()),
        (
            (None, "images"),
            images
                .filter_map(|image| image.value.href.as_deref())
                .collect(),
        ),
    ];
    let items = feed.items.iter().map(|entry| &entry.value);
    let live_items = feed.live_items.iter().map(|entry| &entry.value.item);
    found.extend(items.chain(live_items).flat_map(item_groups));
    found
}

/// Give the plain addresses that `one` has and `other` does not have.
fn only_in<'a>(one: &[&'a str], other: &[&str]) -> Vec<Cow<'a, str>> {
    let other: Vec<_> = other
        .iter()
        .map(|url| crate::media::plain_address(url))
        .collect();
    let mut found: Vec<_> = one
        .iter()
        .map(|url| crate::media::plain_address(url))
        .filter(|url| !other.contains(url))
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// Give the address where the file of a changed field is.
///
/// This is `old` when it belongs to a library file. After **Keep It There**
/// or an undo of a move, `old` has no file. Then the feed on the file host
/// gives the address of the same field (ADR 0384 item 130). When more than
/// one address of the field or the list changed, no source is certain, and
/// the answer is `old`.
fn source_address(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    old: &str,
    new: &str,
) -> Result<String, PipelineError> {
    let old = crate::media::plain_address(old).into_owned();
    let new = crate::media::plain_address(new);
    if old == new || crate::missing_file::library_address(collection, hosts, id, &old)?.is_some() {
        return Ok(old);
    }
    let Some(base) = base(collection, id)? else {
        return Ok(old);
    };
    let draft = pipeline::draft_model(collection, id)?.0;
    let before = address_groups(&base);
    let mut sources: Vec<Option<Cow<'_, str>>> = Vec::new();
    for (place, urls) in address_groups(&draft) {
        if !urls
            .iter()
            .any(|url| crate::media::plain_address(url) == new)
        {
            continue;
        }
        let source = before
            .iter()
            .find(|(other, _)| *other == place && place.0 != Some(""))
            .and_then(|(_, base_urls)| {
                let mut gone = only_in(base_urls, &urls);
                let one_change = gone.len() == 1 && only_in(&urls, base_urls) == [&*new];
                one_change.then(|| gone.remove(0))
            });
        sources.push(source);
    }
    sources.dedup();
    match sources.as_slice() {
        [Some(source)] if !pipeline::feed_addresses(&draft).contains(source) => {
            Ok(source.clone().into_owned())
        }
        _ => Ok(old),
    }
}

fn destination(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    old: &str,
    new: &str,
) -> Result<Option<(crate::missing_file::Upload, String)>, PipelineError> {
    let old = crate::media::plain_address(old);
    let new = crate::media::plain_address(new);
    if old == new {
        return Ok(None);
    }
    let Some(upload) = crate::missing_file::library_address(collection, hosts, id, &old)? else {
        return Ok(None);
    };
    let row = collection.feed(id)?;
    let placed = collection.library_file_paths(id)?.iter().any(|placed| {
        placed.library_file_id == upload.file.id && placed.connector_id == upload.connector
    });
    let moved_host = collection
        .draft_feed_move(id)?
        .map(|movement| movement.connector_id);
    if row.connector_id != Some(upload.connector)
        && row.files_connector_id != Some(upload.connector)
        && moved_host != Some(upload.connector)
        && !placed
    {
        return Ok(None);
    }
    let host = hosts.get(upload.connector)?;
    let Some(path) = crate::host_layout::address_path(host.public_url("").as_deref(), &new) else {
        return Ok(None);
    };
    if crate::connector::relative_path(&path).is_err()
        || host
            .public_url(&path)
            .unwrap_or_else(|| crate::inventory::placeholder_address(&path))
            != new
    {
        return Ok(None);
    }
    Ok(Some((upload, path)))
}

/// Read the local facts of one address change
///
/// # Errors
/// Gives an error when the collection or the draft cannot be read.
pub fn inputs(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: FeedId,
    old: &str,
    new: &str,
) -> Result<Inputs, PipelineError> {
    let old = source_address(collection, hosts, id, old, new)?;
    let base = base(collection, id)?;
    let new = crate::media::plain_address(new).into_owned();
    Ok(Inputs {
        movable: destination(collection, hosts, id, &old, &new)?.is_some(),
        planned: pipeline::planned_upload_addresses(collection, hosts, library, id)?.contains(&new),
        old_in_base: base.as_ref().is_some_and(|feed| {
            pipeline::feed_addresses(feed).contains(&Cow::Borrowed(old.as_str()))
        }),
        guid: base.and_then(|feed| feed.podcast_guid),
        new,
    })
}

/// Read one new address and the index without a workspace lock
#[must_use]
pub fn read(
    inputs: &Inputs,
    files: &dyn FileReads,
    index: &dyn IndexReads,
) -> (Facts, NetworkFacts) {
    let status = files.status(&inputs.new);
    let status = if inputs.planned || status.is_some_and(|status| (200..300).contains(&status)) {
        Status::Present
    } else {
        match status {
            Some(http_status @ (404 | 410)) => Status::Missing { http_status },
            _ => Status::Unknown,
        }
    };
    let mut net = NetworkFacts::default();
    if let Some(guid) = inputs.guid.as_deref()
        && let Ok(record) = index.feed(guid)
    {
        net.index = Some((
            guid.to_owned(),
            IndexFacts {
                held: record.is_some(),
                feed_url: record.as_ref().and_then(|record| record.url.clone()),
                last_build_date: record.and_then(|record| record.last_build_date),
                ..IndexFacts::default()
            },
        ));
    }
    let index_has_old =
        inputs.old_in_base && net.index.as_ref().is_some_and(|(_, facts)| facts.held);
    (
        Facts {
            movable: inputs.movable,
            status,
            index_has_old,
        },
        net,
    )
}

/// Add one `Copy` and one `Hold` without a file host write
///
/// Gives the operations that the move replaced, or none when the address
/// change cannot move the library file.
///
/// # Errors
/// Gives an error when the collection or the draft cannot be read or changed.
pub fn add(
    collection: &Collection,
    hosts: &Hosts,
    _library: &Library,
    id: FeedId,
    old: &str,
    new: &str,
) -> Result<Option<Replaced>, PipelineError> {
    let source = source_address(collection, hosts, id, old, new)?;
    let Some((upload, path)) = destination(collection, hosts, id, &source, new)? else {
        return Ok(None);
    };
    let change = || {
        let copies = remove_unused_copies(collection, hosts, id, &upload, &path)?;
        let operations = collection.draft_operations(id)?;
        add_copy(collection, id, &upload, &path)?;
        let hold = operations.iter().any(|op| {
            op.kind == DraftOperationKind::Hold
                && op.connector_id == upload.connector
                && op.path == upload.path
        });
        if !hold {
            collection.add_hold_operation(
                id,
                upload.connector,
                &upload.path,
                upload.connector,
                crate::moves::DEFAULT_WAIT_DAYS,
            )?;
        }
        Ok(Some(Replaced { copies, hold }))
    };
    if collection.db().is_autocommit() {
        collection.catalog_transaction(change)
    } else {
        change()
    }
}

/// Add the `Copy` of a library file to `path` when the draft does not have it.
fn add_copy(
    collection: &Collection,
    id: FeedId,
    upload: &crate::missing_file::Upload,
    path: &str,
) -> Result<(), PipelineError> {
    if !collection.draft_operations(id)?.iter().any(|op| {
        op.kind == DraftOperationKind::Copy
            && op.connector_id == upload.connector
            && op.path == path
            && op.library_file_id == Some(upload.file.id)
    }) {
        collection.add_draft_operation(
            id,
            DraftOperationKind::Copy,
            Some(upload.file.id),
            upload.connector,
            path,
        )?;
    }
    Ok(())
}

/// Remove the copies of earlier moves of this file whose address the draft
/// does not use. The copy at `kept` stays. Gives the removed addresses and
/// the address of a copy at `kept`, so an undo gives each of them back.
fn remove_unused_copies(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    upload: &crate::missing_file::Upload,
    kept: &str,
) -> Result<Vec<String>, PipelineError> {
    let operations = collection.draft_operations(id)?;
    if !operations.iter().any(|op| {
        op.kind == DraftOperationKind::Hold
            && op.connector_id == upload.connector
            && op.path == upload.path
    }) {
        return Ok(Vec::new());
    }
    let draft = pipeline::draft_model(collection, id)?.0;
    let used = pipeline::feed_addresses(&draft);
    let host = hosts.get(upload.connector)?;
    let mut removed = Vec::new();
    for copy in operations.iter().filter(|op| {
        op.kind == DraftOperationKind::Copy
            && op.connector_id == upload.connector
            && op.library_file_id == Some(upload.file.id)
    }) {
        let address = host
            .public_url(&copy.path)
            .unwrap_or_else(|| crate::inventory::placeholder_address(&copy.path));
        if copy.path == kept {
            removed.push(address);
        } else if !used.iter().any(|url| *url == address) {
            collection.remove_draft_operation(id, copy.id)?;
            removed.push(address);
        }
    }
    Ok(removed)
}

/// Remove the `Copy` and `Hold` of one address change, and give back the
/// operations that the move replaced
///
/// # Errors
/// Gives an error when the collection cannot be read or changed.
pub fn remove(
    collection: &Collection,
    hosts: &Hosts,
    _library: &Library,
    id: FeedId,
    old: &str,
    new: &str,
    replaced: &Replaced,
) -> Result<(), PipelineError> {
    let old = source_address(collection, hosts, id, old, new)?;
    let new = crate::media::plain_address(new);
    collection.catalog_transaction(|| {
        for operation in collection.draft_operations(id)? {
            let host = hosts.get(operation.connector_id)?;
            let address = match operation.kind {
                DraftOperationKind::Copy => new.as_ref(),
                DraftOperationKind::Hold if !replaced.hold => old.as_str(),
                _ => continue,
            };
            if crate::host_layout::address_path(host.public_url("").as_deref(), address).as_deref()
                == Some(operation.path.as_str())
            {
                collection.remove_draft_operation(id, operation.id)?;
            }
        }
        for address in &replaced.copies {
            if let Some((upload, path)) = destination(collection, hosts, id, &old, address)? {
                add_copy(collection, id, &upload, &path)?;
            }
        }
        Ok(())
    })
}

/// Remove a move through `DELETE /feeds/{id}/operations/{op}`
///
/// Shared operations remain when a different operation can use them.
/// Gives `false` when the operation is not a file address move.
///
/// # Errors
/// Gives an error when the collection cannot be read or changed.
pub fn undo_operation(
    collection: &Collection,
    hosts: &Hosts,
    _library: &Library,
    id: FeedId,
    operation: DraftOperationId,
) -> Result<bool, PipelineError> {
    let operations = collection.draft_operations(id)?;
    let Some(selected) = operations.iter().find(|op| op.id == operation) else {
        return Ok(false);
    };
    if !matches!(
        selected.kind,
        DraftOperationKind::Copy | DraftOperationKind::Hold
    ) {
        return Ok(false);
    }
    let mut pairs = Vec::new();
    for hold in operations
        .iter()
        .filter(|op| op.kind == DraftOperationKind::Hold)
    {
        let host = hosts.get(hold.connector_id)?;
        let old = host
            .public_url(&hold.path)
            .unwrap_or_else(|| crate::inventory::placeholder_address(&hold.path));
        let Some(source) = crate::missing_file::library_address(collection, hosts, id, &old)?
        else {
            continue;
        };
        for copy in operations.iter().filter(|op| {
            op.kind == DraftOperationKind::Copy
                && op.connector_id == hold.connector_id
                && op.library_file_id == Some(source.file.id)
        }) {
            pairs.push((hold.id, copy.id));
        }
    }
    let partners: Vec<_> = pairs
        .iter()
        .filter_map(|&(hold, copy)| {
            if hold == operation {
                Some(copy)
            } else if copy == operation {
                Some(hold)
            } else {
                None
            }
        })
        .collect();
    if partners.is_empty() {
        return Ok(false);
    }
    collection.catalog_transaction(|| {
        collection.remove_draft_operation(id, operation)?;
        for partner in partners {
            if !pairs.iter().any(|&(hold, copy)| {
                (hold == partner && copy != operation) || (copy == partner && hold != operation)
            }) {
                collection.remove_draft_operation(id, partner)?;
            }
        }
        Ok(true)
    })
}
