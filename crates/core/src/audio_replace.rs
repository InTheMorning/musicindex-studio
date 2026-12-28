//! Conditional audio replacements (ADR 0351).

use std::path::Path;

use crate::collection::{
    AudioReplacement, Collection, FeedId, FeedRow, LibraryFile, LibraryFileId,
};
use crate::connector::Expected;
use crate::feed::{Feed, Item};
use crate::inventory::{self, Hosts};
use crate::library::Library;
use crate::media::plain_address;
use crate::pipeline::{self, HostOperation, OperationKind, PipelineError, PipelineErrorKind};
use crate::text;

pub(crate) fn extension(path: &str) -> Option<String> {
    Path::new(path)
        .extension()?
        .to_str()
        .map(str::to_ascii_lowercase)
}

pub(crate) fn uses(item: &Item, address: &str) -> bool {
    item.enclosure
        .as_ref()
        .and_then(|enclosure| enclosure.url.as_deref())
        .is_some_and(|url| plain_address(url) == address)
        || item.alternate_enclosures.iter().any(|alternate| {
            alternate.value.sources.iter().any(|source| {
                source
                    .uri
                    .as_deref()
                    .is_some_and(|url| plain_address(url) == address)
            })
        })
}

fn shared(feed: &Feed, address: &str, owner: Option<&str>) -> bool {
    let count = feed
        .items
        .iter()
        .filter(|entry| uses(&entry.value, address))
        .count();
    count > 1
        || feed.items.iter().any(|entry| {
            uses(&entry.value, address) && (owner.is_none() || entry.value.guid.as_deref() != owner)
        })
        || feed
            .live_items
            .iter()
            .any(|entry| uses(&entry.value.item, address))
}

fn exclusive(
    collection: &Collection,
    library: &Library,
    hosts: &Hosts,
    id: FeedId,
    address: &str,
    guid: &str,
) -> Result<bool, PipelineError> {
    for row in collection.feeds()? {
        let owner = (row.id == id).then_some(guid);
        let draft = collection.draft(row.id)?;
        if let Some(draft) = draft.as_ref() {
            for xml in [&draft.base_xml, &draft.draft_xml] {
                if xml.is_empty() {
                    continue;
                }
                let Some(model) = read_model(xml) else {
                    return Ok(false);
                };
                if shared(&model, address, owner) {
                    return Ok(false);
                }
            }
        }
        let model = pipeline::written_copy(collection, Some(library), &row);
        if let Some(model) = model {
            if shared(&model, address, owner) {
                return Ok(false);
            }
        } else if draft.is_none() {
            let read = match (row.connector_id, row.path.as_deref()) {
                (Some(connector), Some(path)) => hosts
                    .get(connector)
                    .ok()
                    .and_then(|host| host.read(path).ok())
                    .flatten(),
                _ => return Ok(false),
            };
            let Some(read) = read else { return Ok(false) };
            let Some(model) = read_model(&read.bytes) else {
                return Ok(false);
            };
            if shared(&model, address, owner) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn read_model(bytes: &[u8]) -> Option<Feed> {
    Feed::read(&crate::xml::Document::parse_bytes(bytes).ok()?).ok()
}

/// Keep an unrecorded library file when a replacement uses its name.
pub(crate) fn unrecorded_name(
    library: &Library,
    folder: &str,
    files: &[LibraryFile],
    name: &str,
    sha256: &str,
) -> String {
    let mut name = name.to_owned();
    while !files.iter().any(|file| file.path == name) && library.path(folder, &name).exists() {
        name = inventory::hash_name(&name, sha256);
    }
    name
}

/// Keep a shared source when its tracks get different replacements in one draft.
pub(crate) fn shared_source(
    collection: &Collection,
    id: FeedId,
    address: &str,
) -> Result<bool, PipelineError> {
    let Some(draft) = collection.draft(id)? else {
        return Ok(false);
    };
    let Some(base) = read_model(&draft.base_xml) else {
        return Ok(false);
    };
    let Some(model) = read_model(&draft.draft_xml) else {
        return Ok(false);
    };
    let users: Vec<_> = base
        .items
        .iter()
        .filter(|entry| uses(&entry.value, address))
        .collect();
    Ok(users.len() > 1
        && users.iter().any(|before| {
            before.value.guid.as_deref().is_some_and(|guid| {
                model.items.iter().any(|after| {
                    after.value.guid.as_deref() == Some(guid)
                        && after.value.enclosure.is_some()
                        && !uses(&after.value, address)
                })
            })
        }))
}

/// Give separate bytes to a selection that would reuse another replacement mark.
pub(crate) fn separate_selection(
    collection: &Collection,
    id: FeedId,
    files: &[LibraryFile],
    replacement: &mut Option<AudioReplacement>,
    name: &mut String,
    sha256: &str,
) -> Result<(), PipelineError> {
    let marks = collection.audio_replacements(id)?;
    while files
        .iter()
        .find(|file| file.path == *name)
        .is_some_and(|file| {
            marks.iter().any(|mark| {
                mark.file == file.id
                    && replacement.as_ref().is_none_or(|next| {
                        next.connector != mark.connector
                            || next.path != mark.path
                            || next.guid != mark.guid
                    })
            })
        })
    {
        *replacement = None;
        *name = inventory::hash_name(name, sha256);
    }
    Ok(())
}

/// Find the old file only when every same-address condition passes.
pub(crate) fn select(
    collection: &Collection,
    library: &Library,
    hosts: &Hosts,
    row: &FeedRow,
    name: &str,
    replaces: &str,
) -> Result<Option<AudioReplacement>, PipelineError> {
    let Some(connector) = inventory::host_of(row) else {
        return Ok(None);
    };
    let host = hosts.get(connector)?;
    if host.is_manual()
        || collection.connector(connector)?.kind == "blossom"
        || !host.keeps_file_names()
        || collection.draft_feed_move(row.id)?.is_some()
    {
        return Ok(None);
    }
    let Some(draft) = collection.draft(row.id)? else {
        return Ok(None);
    };
    let model = Feed::read(&crate::xml::Document::parse_bytes(&draft.draft_xml)?)?;
    let Some((guid, address)) = replaced_track(&model, name, replaces) else {
        return Ok(None);
    };
    if !exclusive(collection, library, hosts, row.id, &address, &guid)? {
        return Ok(None);
    }
    let mut paths = collection
        .host_files(connector)?
        .into_iter()
        .filter(|file| {
            host.public_url(&file.path).as_deref() == Some(address.as_str())
                || inventory::placeholder_address(&file.path) == address
        });
    let Some(old) = paths.next() else {
        return Ok(None);
    };
    if paths.next().is_some() || extension(name) != extension(&old.path) {
        return Ok(None);
    }
    let mut old_file = None;
    for file in collection.library_files(row.id)? {
        if inventory::copies(collection, hosts, &file)?
            .iter()
            .any(|copy| copy.connector_id == connector && copy.path == old.path)
        {
            if old_file.is_some() {
                return Ok(None);
            }
            old_file = Some(file);
        }
    }
    let local_name = old_file.as_ref().map_or_else(
        || old.path.rsplit('/').next().unwrap_or(&old.path).to_owned(),
        |file| file.path.clone(),
    );
    if old_file.is_none()
        && (collection
            .library_files(row.id)?
            .iter()
            .any(|file| file.path == local_name)
            || row
                .folder
                .as_deref()
                .is_some_and(|folder| library.path(folder, &local_name).exists()))
    {
        return Ok(None);
    }
    Ok(Some(AudioReplacement {
        file: LibraryFileId(0),
        connector,
        path: old.path,
        address,
        stamp: old.stamp.as_str().to_owned(),
        guid,
        old_file: old_file.map(|file| file.id),
        local_name,
    }))
}

/// Tell if the draft has a selected audio replacement.
pub(crate) fn has_active(collection: &Collection, id: FeedId) -> Result<bool, PipelineError> {
    if collection.audio_replacements(id)?.is_empty() {
        return Ok(false);
    }
    let Some(draft) = collection.draft(id)? else {
        return Ok(false);
    };
    let model = Feed::read(&crate::xml::Document::parse_bytes(&draft.draft_xml)?)?;
    Ok(!active(collection, id, &model)?.is_empty())
}

/// Return the marks whose new facts are in the draft.
pub(crate) fn active(
    collection: &Collection,
    id: FeedId,
    feed: &Feed,
) -> Result<Vec<AudioReplacement>, PipelineError> {
    let mut selected = Vec::new();
    for mark in collection.audio_replacements(id)? {
        let file = collection.library_file(mark.file)?;
        let used = feed
            .items
            .iter()
            .filter(|entry| entry.value.guid.as_deref() == Some(&mark.guid))
            .any(|entry| {
                let item = &entry.value;
                item.enclosure.as_ref().is_some_and(|enclosure| {
                    enclosure
                        .url
                        .as_deref()
                        .is_some_and(|url| plain_address(url) == mark.address)
                        && enclosure.length.as_deref() == Some(file.size.to_string().as_str())
                }) || item.alternate_enclosures.iter().any(|entry| {
                    entry.value.length.as_deref() == Some(file.size.to_string().as_str())
                        && entry.value.sources.iter().any(|source| {
                            source
                                .uri
                                .as_deref()
                                .is_some_and(|url| plain_address(url) == mark.address)
                        })
                })
            });
        if used {
            selected.push(mark);
        }
    }
    Ok(selected)
}

/// Select the new bytes before the general library upload plan.
pub(crate) fn operations(
    collection: &Collection,
    id: FeedId,
    feed: &Feed,
) -> Result<Vec<HostOperation>, PipelineError> {
    active(collection, id, feed)?
        .into_iter()
        .map(|mark| {
            let file = collection.library_file(mark.file)?;
            Ok(HostOperation {
                kind: OperationKind::Upload,
                connector_id: mark.connector,
                path: mark.path,
                size: file.size,
                library_file_id: Some(file.id.0),
                url: Some(mark.address),
                operation_id: None,
                waiting: false,
                deletes_feed_file: false,
            })
        })
        .collect()
}

pub(crate) fn mark_for(
    collection: &Collection,
    id: FeedId,
    op: &HostOperation,
) -> Result<Option<AudioReplacement>, PipelineError> {
    Ok(collection.audio_replacements(id)?.into_iter().find(|mark| {
        op.library_file_id == Some(mark.file.0)
            && op.connector_id == mark.connector
            && op.path == mark.path
    }))
}

/// Check references again before the first host write.
pub(crate) fn check(
    collection: &Collection,
    library: &Library,
    hosts: &Hosts,
    id: FeedId,
    feed: &Feed,
) -> Result<(), PipelineError> {
    for mark in active(collection, id, feed)? {
        if !exclusive(collection, library, hosts, id, &mark.address, &mark.guid)? {
            return Err(PipelineError::new(
                PipelineErrorKind::Conflict,
                "The audio address is now shared. Select the replacement again.",
            ));
        }
    }
    Ok(())
}

/// Confirm the bytes before the feed write.
pub(crate) fn confirm(
    hosts: &Hosts,
    mark: &AudioReplacement,
    file: &LibraryFile,
) -> Result<(), PipelineError> {
    let read = hosts.get(mark.connector)?.read(&mark.path)?;
    if read
        .as_ref()
        .map(|read| crate::digest::sha256_hex(&[&read.bytes]))
        .as_deref()
        != file.sha256.as_deref()
    {
        return Err(PipelineError::new(
            PipelineErrorKind::NotVerified,
            "The replacement audio does not match the library file.",
        ));
    }
    Ok(())
}

pub(crate) fn expected(
    hosts: &Hosts,
    mark: &AudioReplacement,
    file: &LibraryFile,
) -> Result<Expected, PipelineError> {
    let host = hosts.get(mark.connector)?;
    let conflict = || {
        PipelineError::new(
            PipelineErrorKind::Conflict,
            "The audio file changed after the scan. Scan the file host again.",
        )
    };
    let before = host.stat(&mark.path)?.ok_or_else(conflict)?;
    let read = host.read(&mark.path)?.ok_or_else(conflict)?;
    if host
        .stat(&mark.path)?
        .is_none_or(|file| file.stamp != before.stamp)
        || (before.stamp.as_str() != mark.stamp
            && Some(crate::digest::sha256_hex(&[&read.bytes])).as_deref() != file.sha256.as_deref())
    {
        return Err(conflict());
    }
    Ok(Expected::Version(read.version))
}

/// Give the new bytes the old library name after the feed write.
pub(crate) fn finish(
    collection: &Collection,
    library: &Library,
    row: &FeedRow,
    feed: &Feed,
) -> Result<(), PipelineError> {
    for mark in active(collection, row.id, feed)? {
        let file = collection.library_file(mark.file)?;
        let folder = row.folder.as_deref().ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::NoFolder,
                text::message("error-release-no-folder", &[]),
            )
        })?;
        if file.path != mark.local_name {
            std::fs::rename(
                library.path(folder, &file.path),
                library.path(folder, &mark.local_name),
            )
            .map_err(|error| PipelineError::new(PipelineErrorKind::Connector, error.to_string()))?;
            if let Some(old) = mark.old_file.filter(|old| *old != file.id) {
                collection.remove_library_file(old)?;
            }
            collection.rename_library_file(file.id, &mark.local_name)?;
        }
        collection.set_library_file_stamp(
            file.id,
            crate::library::file_stamp(&library.path(folder, &mark.local_name)).as_deref(),
        )?;
        collection.record_library_file_path(file.id, mark.connector, &mark.path)?;
    }
    Ok(())
}

fn replaced_track(model: &Feed, name: &str, replaces: &str) -> Option<(String, String)> {
    let replaces = plain_address(replaces);
    let mut owners = model.items.iter().filter(|entry| {
        entry
            .value
            .enclosure
            .as_ref()
            .and_then(|enclosure| enclosure.url.as_deref())
            .is_some_and(|url| plain_address(url) == replaces)
    });
    let owner = owners.next()?;
    if owners.next().is_some() {
        return None;
    }
    let guid = owner
        .value
        .guid
        .as_deref()
        .filter(|guid| !guid.is_empty())?;
    let address = if extension(name).as_deref() == Some("flac") {
        let mut sources = owner
            .value
            .alternate_enclosures
            .iter()
            .filter(|entry| entry.value.media_type.as_deref() == Some("audio/flac"))
            .flat_map(|entry| &entry.value.sources)
            .filter_map(|source| source.uri.as_deref());
        let address = sources.next()?;
        if sources.next().is_some() {
            return None;
        }
        plain_address(address).into_owned()
    } else {
        replaces.into_owned()
    };
    Some((guid.to_owned(), address))
}
