//! Draft moves of file addresses (ADR 0352 items 7 to 12 and 29).
//!
//! A move uses the existing Copy and Hold operations. The write checks
//! the new copy and keeps the old copy for a subsequent deletion.

use serde::Serialize;

use crate::collection::{Collection, DraftOperationId, DraftOperationKind, FeedId};
use crate::feed::Feed;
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
    let base = base(collection, id)?;
    let new = crate::media::plain_address(new).into_owned();
    let old = crate::media::plain_address(old);
    Ok(Inputs {
        movable: destination(collection, hosts, id, &old, &new)?.is_some(),
        planned: pipeline::planned_upload_addresses(collection, hosts, library, id)?.contains(&new),
        old_in_base: base
            .as_ref()
            .is_some_and(|feed| pipeline::feed_addresses(feed).contains(&old)),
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
/// Gives `false` when the address change cannot move the library file.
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
) -> Result<bool, PipelineError> {
    let Some((upload, path)) = destination(collection, hosts, id, old, new)? else {
        return Ok(false);
    };
    let change = || {
        let operations = collection.draft_operations(id)?;
        if !operations.iter().any(|op| {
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
                &path,
            )?;
        }
        if !operations.iter().any(|op| {
            op.kind == DraftOperationKind::Hold
                && op.connector_id == upload.connector
                && op.path == upload.path
        }) {
            collection.add_hold_operation(
                id,
                upload.connector,
                &upload.path,
                upload.connector,
                crate::moves::DEFAULT_WAIT_DAYS,
            )?;
        }
        Ok(true)
    };
    if collection.db().is_autocommit() {
        collection.catalog_transaction(change)
    } else {
        change()
    }
}

/// Remove the `Copy` and `Hold` of one address change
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
) -> Result<(), PipelineError> {
    let old = crate::media::plain_address(old);
    let new = crate::media::plain_address(new);
    collection.catalog_transaction(|| {
        for operation in collection.draft_operations(id)? {
            let host = hosts.get(operation.connector_id)?;
            let address = match operation.kind {
                DraftOperationKind::Copy => &new,
                DraftOperationKind::Hold => &old,
                _ => continue,
            };
            if crate::host_layout::address_path(host.public_url("").as_deref(), address).as_deref()
                == Some(operation.path.as_str())
            {
                collection.remove_draft_operation(id, operation.id)?;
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
