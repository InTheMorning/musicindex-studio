//! Missing files, their findings, and their draft repairs (ADR 0352).

use std::collections::{HashMap, HashSet};

use musicindex_language::Language;

use crate::collection::{Collection, ConnectorId, DraftOperationKind, FeedId, LibraryFile};
use crate::feed::Feed;
use crate::feed_check::{Finding, FindingKind, FindingLevel, RepairKind};
use crate::inventory::Hosts;
use crate::library::Library;
use crate::pipeline::PipelineError;
use crate::text::{self, Value};

#[derive(Debug)]
struct FileField {
    url: String,
    entry: Option<String>,
    field: String,
    title: String,
    picker: Option<&'static str>,
}

/// The kind of a file of an item. The title of a finding names it.
#[derive(Clone, Copy)]
enum FileKind {
    Audio,
    Image,
    Text { transcript: bool },
}

/// The title of the finding for a file of an item. Each kind has one message.
fn item_title(kind: FileKind, name: &str, language: Language) -> String {
    let name = ("name", Value::Text(name));
    match kind {
        FileKind::Audio => text::text(language, "title-missing-audio", &[name]),
        FileKind::Image => text::text(language, "title-missing-image", &[name]),
        FileKind::Text { transcript } => text::text(
            language,
            "title-missing-lyrics",
            &[
                name,
                (
                    "kind",
                    Value::Text(if transcript { "transcript" } else { "lyrics" }),
                ),
            ],
        ),
    }
}

fn cover_fields(feed: &Feed, language: Language) -> Vec<FileField> {
    let mut fields = Vec::new();
    for (field, url) in [
        ("image", feed.image.as_deref()),
        (
            "rss_image/url",
            feed.rss_image
                .as_ref()
                .and_then(|image| image.url.as_deref()),
        ),
    ] {
        if let Some(url) = url {
            fields.push(FileField {
                url: crate::media::plain_address(url).into_owned(),
                entry: None,
                field: field.into(),
                title: text::text(language, "title-missing-cover", &[]),
                picker: Some("cover"),
            });
        }
    }
    for (index, image) in feed.images.iter().enumerate() {
        if let Some(url) = image.value.href.as_deref() {
            fields.push(FileField {
                url: crate::media::plain_address(url).into_owned(),
                entry: None,
                field: format!("images/{index}/href"),
                title: text::text(language, "title-missing-cover", &[]),
                picker: Some("artwork"),
            });
        }
    }
    fields
}

fn fields(feed: &Feed, language: Language) -> Vec<FileField> {
    let mut fields = cover_fields(feed, language);
    let podcast = crate::medium_problem::is_podcast(feed.medium.as_deref());
    let items = feed
        .items
        .iter()
        .enumerate()
        .map(|(index, entry)| (format!("items/{index}"), &entry.value, false));
    let live = feed
        .live_items
        .iter()
        .enumerate()
        .map(|(index, entry)| (format!("live_items/{index}/item"), &entry.value.item, true));
    for (prefix, item, live) in items.chain(live) {
        let episode = podcast && !live;
        let name = item.title.clone().unwrap_or_else(|| {
            if live {
                text::text(language, "name-a-live-show", &[])
            } else if episode {
                text::text(language, "name-an-episode", &[])
            } else {
                text::text(language, "name-a-track", &[])
            }
        });
        let mut add = |url: Option<&str>, suffix: String, kind: FileKind, picker| {
            if let Some(url) = url {
                fields.push(FileField {
                    url: crate::media::plain_address(url).into_owned(),
                    entry: item.guid.clone(),
                    field: format!("{prefix}/{suffix}"),
                    title: item_title(kind, &name, language),
                    picker,
                });
            }
        };
        add(
            item.enclosure.as_ref().and_then(|file| file.url.as_deref()),
            "enclosure/url".into(),
            FileKind::Audio,
            (!live).then_some("track-audio"),
        );
        add(
            item.image.as_deref(),
            "image".into(),
            FileKind::Image,
            Some(if live { "live-image" } else { "track-image" }),
        );
        for (index, image) in item.images.iter().enumerate() {
            add(
                image.value.href.as_deref(),
                format!("images/{index}/href"),
                FileKind::Image,
                Some("artwork"),
            );
        }
        for (index, transcript) in item.transcripts.iter().enumerate() {
            add(
                transcript.value.url.as_deref(),
                format!("transcripts/{index}/url"),
                FileKind::Text {
                    transcript: episode || live,
                },
                Some("lyrics"),
            );
        }
        for (index, enclosure) in item.alternate_enclosures.iter().enumerate() {
            for (source, file) in enclosure.sources.iter().enumerate() {
                add(
                    file.uri.as_deref(),
                    format!("alternate_enclosures/{index}/sources/{source}/uri"),
                    FileKind::Audio,
                    None,
                );
            }
        }
    }
    fields
}

/// Give the missing file findings for addresses that the feed uses, with the
/// texts in `language`.
#[must_use]
pub fn findings<S: std::hash::BuildHasher>(
    feed: &Feed,
    missing: &HashMap<String, u16, S>,
    language: Language,
) -> Vec<Finding> {
    let mut seen = HashSet::new();
    fields(feed, language)
        .into_iter()
        .filter_map(|file| {
            let status = missing
                .get(&file.url)
                .filter(|status| matches!(status, 404 | 410))?;
            let mut parts = file.field.split('/');
            let owner = match (parts.next(), parts.next()) {
                (Some(list @ ("items" | "live_items")), Some(index)) => {
                    Some(format!("{list}/{index}"))
                }
                _ => None,
            };
            if !seen.insert((file.url.clone(), owner, file.picker)) {
                return None;
            }
            Some(Finding {
                kind: FindingKind::MissingFile,
                level: FindingLevel::Warning,
                title: file.title,
                reason: text::text(
                    language,
                    "reason-missing-file",
                    &[("status", Value::Text(&status.to_string()))],
                ),
                entry: file.entry,
                repair: file.picker.map(|_| RepairKind::ChooseAFile),
                second_repair: None,
                known_short: None,
                url: Some(file.url),
                field: Some(file.field),
                place: file.picker.map(str::to_owned),
                target_title: None,
            })
        })
        .collect()
}

/// A library file and its destination at the missing address.
#[derive(Debug)]
pub(crate) struct Upload {
    /// The library file record.
    pub(crate) file: LibraryFile,
    /// The file host.
    pub(crate) connector: ConnectorId,
    /// The path on the file host.
    pub(crate) path: String,
}

/// Find local bytes and their destination without a network read.
///
/// # Errors
///
/// Gives an error when the collection cannot be read.
pub(crate) fn upload(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: FeedId,
    url: &str,
) -> Result<Option<Upload>, PipelineError> {
    let row = collection.feed(id)?;
    let Some(folder) = row.folder.as_deref() else {
        return Ok(None);
    };
    find_address(collection, hosts, id, url, |file| {
        file.local && file.sha256.is_some() && library.path(folder, &file.path).is_file()
    })
}

/// Find a library record and its host path without a network read.
pub(crate) fn library_address(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    url: &str,
) -> Result<Option<Upload>, PipelineError> {
    find_address(collection, hosts, id, url, |_| true)
}

fn find_address(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    url: &str,
    available: impl Fn(&LibraryFile) -> bool,
) -> Result<Option<Upload>, PipelineError> {
    for file in collection.library_files(id)?.into_iter().filter(available) {
        let mut paths: Vec<_> = collection
            .library_file_paths(id)?
            .into_iter()
            .filter(|path| path.library_file_id == file.id)
            .collect();
        for connector in hosts.ids() {
            let Ok(host) = hosts.get(connector) else {
                continue;
            };
            for recorded in collection.host_files(connector)? {
                if (recorded.sha256.is_some() && recorded.sha256 == file.sha256)
                    || (file
                        .source_url
                        .as_deref()
                        .map(crate::media::plain_address)
                        .as_deref()
                        == Some(url)
                        && host.public_url(&recorded.path).as_deref() == Some(url))
                {
                    paths.push(crate::collection::LibraryFilePath {
                        library_file_id: file.id,
                        connector_id: connector,
                        path: recorded.path,
                    });
                }
            }
        }
        if file
            .source_url
            .as_deref()
            .map(crate::media::plain_address)
            .as_deref()
            == Some(url)
        {
            for connector_id in hosts.ids() {
                let Ok(connector) = hosts.get(connector_id) else {
                    continue;
                };
                if let Some(path) =
                    crate::host_layout::address_path(connector.public_url("").as_deref(), url)
                    && connector.public_url(&path).as_deref() == Some(url)
                {
                    paths.push(crate::collection::LibraryFilePath {
                        library_file_id: file.id,
                        connector_id,
                        path,
                    });
                }
            }
        }
        for path in paths {
            let Ok(connector) = hosts.get(path.connector_id) else {
                continue;
            };
            if !connector.is_manual()
                && connector
                    .public_url(&path.path)
                    .unwrap_or_else(|| crate::inventory::placeholder_address(&path.path))
                    == url
            {
                return Ok(Some(Upload {
                    file,
                    connector: path.connector_id,
                    path: path.path,
                }));
            }
        }
    }
    Ok(None)
}

/// Set the upload repair when the library has the file bytes. A file that
/// the next write already uploads gets a Notice with no repair, with the
/// reason in `language`.
///
/// # Errors
///
/// Gives an error when the collection cannot be read.
pub fn set_repairs(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: FeedId,
    findings: &mut [Finding],
    language: Language,
) -> Result<(), PipelineError> {
    if !findings
        .iter()
        .any(|finding| finding.kind == FindingKind::MissingFile)
    {
        return Ok(());
    }
    let planned = crate::pipeline::planned_upload_addresses(collection, hosts, library, id)?;
    for finding in findings
        .iter_mut()
        .filter(|finding| finding.kind == FindingKind::MissingFile)
    {
        if finding
            .url
            .as_deref()
            .is_some_and(|url| planned.contains(url))
        {
            // ADR 0352 item 6: the next write puts this file on the file
            // host. The check gives the level of the Review row.
            finding.level = crate::feed_check::FindingLevel::Notice;
            finding.reason = text::text(language, "reason-missing-file-planned", &[]);
            finding.repair = None;
            finding.second_repair = None;
            continue;
        }
        if let Some(url) = finding.url.as_deref()
            && upload(collection, hosts, library, id, url)?.is_some()
        {
            finding.repair = Some(RepairKind::UploadTheFile);
        }
    }
    Ok(())
}

/// Put an upload into the draft at the missing address.
///
/// # Errors
///
/// Gives an error when the collection cannot be changed.
pub fn repair(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: FeedId,
    url: &str,
) -> Result<bool, PipelineError> {
    let (feed, _) = crate::pipeline::draft_model(collection, id)?;
    if !crate::pipeline::feed_addresses(&feed)
        .iter()
        .any(|address| address == url)
    {
        return Ok(false);
    }
    let Some(upload) = upload(collection, hosts, library, id, url)? else {
        return Ok(false);
    };
    if !collection.draft_operations(id)?.iter().any(|operation| {
        operation.kind == DraftOperationKind::Copy
            && operation.connector_id == upload.connector
            && operation.path == upload.path
            && operation.library_file_id == Some(upload.file.id)
    }) {
        collection.add_draft_operation(
            id,
            DraftOperationKind::Copy,
            Some(upload.file.id),
            upload.connector,
            &upload.path,
        )?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml::Document;

    #[test]
    fn missing_file_findings_distinguish_items_that_share_an_address() {
        let xml = br#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd"><channel>
          <itunes:image href="https://files.example/shared.jpg"/>
          <image><url>https://files.example/shared.jpg</url></image>
          <item><itunes:image href="https://files.example/shared.jpg"/></item>
          <item><itunes:image href="https://files.example/shared.jpg"/></item>
          <podcast:liveItem><itunes:image href="https://files.example/shared.jpg"/></podcast:liveItem>
          <podcast:liveItem><itunes:image href="https://files.example/shared.jpg"/></podcast:liveItem>
        </channel></rss>"#;
        let feed = Feed::read(&Document::parse_bytes(xml).unwrap()).unwrap();
        let missing = HashMap::from([("https://files.example/shared.jpg".into(), 404)]);
        let findings = findings(&feed, &missing, Language::En);
        assert_eq!(
            findings
                .iter()
                .map(|finding| finding.field.as_deref().unwrap())
                .collect::<Vec<_>>(),
            [
                "image",
                "items/0/image",
                "items/1/image",
                "live_items/0/item/image",
                "live_items/1/item/image"
            ],
        );
    }

    #[test]
    fn missing_sources_have_no_file_picker_and_all_images_are_checked() {
        let xml = br#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd"><channel>
          <podcast:medium>podcast</podcast:medium>
          <itunes:image href="https://files.example/cover.jpg"/>
          <image><url>https://files.example/cover.jpg</url></image>
          <podcast:image href="https://files.example/art.jpg"/>
          <item><guid>one</guid><title>One</title>
            <enclosure url="https://op3.dev/e/files.example/audio.mp3"/>
            <podcast:alternateEnclosure type="audio/flac"><podcast:source uri="https://files.example/source.flac"/></podcast:alternateEnclosure>
            <podcast:image href="https://files.example/track.jpg"/>
          </item>
          <podcast:liveItem status="live" start="2026-12-17T00:00:00Z"><guid>live</guid><title>Live</title>
            <itunes:image href="https://files.example/live.jpg"/>
          </podcast:liveItem>
        </channel></rss>"#;
        let feed = Feed::read(&Document::parse_bytes(xml).unwrap()).unwrap();
        let urls = crate::pipeline::feed_addresses(&feed);
        let missing: HashMap<_, _> = urls.iter().map(|url| (url.to_string(), 404)).collect();
        let findings = findings(&feed, &missing, Language::En);
        assert_eq!(findings.len(), 6);
        assert_eq!(findings[0].title, "The cover image is not on the file host");
        let source = findings
            .iter()
            .find(|finding| finding.url.as_deref() == Some("https://files.example/source.flac"))
            .unwrap();
        assert_eq!(source.repair, None);
        assert_eq!(source.place, None);
        let episode = findings
            .iter()
            .find(|finding| finding.url.as_deref() == Some("https://files.example/audio.mp3"))
            .unwrap();
        assert_eq!(episode.repair, Some(RepairKind::ChooseAFile));
        assert_eq!(episode.place.as_deref(), Some("track-audio"));
        assert!(
            findings
                .iter()
                .all(|finding| finding.level == FindingLevel::Warning)
        );
    }
}
