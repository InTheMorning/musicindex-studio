//! File host actions and draft moves (ADR 0352).

use crate::collection::{Collection, ConnectorId, FeedId};
use crate::connector::{Connector, Expected, relative_path};
use crate::inventory::{self, Hosts, InventoryError};
use crate::pipeline::{self, AddressCheck, PipelineError, PipelineErrorKind};
use crate::text::{self, Value};
use crate::{change_set, file_address, host_layout, library::Library};
use musicindex_language::Language;
use serde::Serialize;
use std::collections::BTreeSet;

pub mod replacement;

/// The actions that a file host permits
#[derive(Debug, Clone, Copy, Serialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each flag is an independent file action of ADR 0352."
)]
pub struct Actions {
    /// The host has a folder tree.
    pub folders: bool,
    /// The host permits a rename or a move.
    pub rename_and_move: bool,
    /// The host permits a new file.
    pub add: bool,
    /// The host permits a replacement at the same path.
    pub replace: bool,
    /// The host permits a deletion.
    pub delete: bool,
}

/// The file actions for a connector type
#[must_use]
pub fn actions(kind: &str) -> Actions {
    Actions {
        folders: !matches!(kind, "blossom" | "manual"),
        rename_and_move: !matches!(kind, "blossom" | "manual"),
        add: kind != "manual",
        replace: !matches!(kind, "blossom" | "manual"),
        delete: kind != "manual",
    }
}

/// A feed that uses a host file
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FeedUse {
    /// The feed ID.
    pub id: FeedId,
    /// The feed title.
    pub title: String,
}

pub(crate) fn addresses(
    collection: &Collection,
    row: &crate::collection::FeedRow,
) -> Result<Vec<String>, crate::collection::CollectionError> {
    let mut addresses = host_layout::model(collection, row)?
        .as_ref()
        .map(pipeline::feed_addresses)
        .unwrap_or_default()
        .into_iter()
        .map(std::borrow::Cow::into_owned)
        .collect::<Vec<_>>();
    if let Some(draft) = collection.draft(row.id)?
        && let Ok(doc) = crate::xml::Document::parse_bytes(&draft.base_xml)
        && let Ok(base) = crate::feed::Feed::read(&doc)
    {
        addresses.extend(
            pipeline::feed_addresses(&base)
                .into_iter()
                .map(std::borrow::Cow::into_owned),
        );
    }
    Ok(addresses)
}

/// Read each feed that uses a file and its draft base. The feed titles are for
/// `language`.
///
/// # Errors
/// Gives an error when the collection or connector cannot be read.
pub fn uses(
    collection: &Collection,
    hosts: &Hosts,
    host: ConnectorId,
    path: &str,
    language: Language,
) -> Result<Vec<FeedUse>, InventoryError> {
    let connector = hosts.get(host)?;
    let address = connector
        .public_url(path)
        .unwrap_or_else(|| inventory::placeholder_address(path));
    let mut public_addresses = vec![address];
    if connector.is_manual() {
        for file in collection.manual_host_files(host)? {
            let owner = collection.library_file(file.library_file_id)?.feed_id;
            if collection.library_file_paths(owner)?.iter().any(|placed| {
                placed.connector_id == host
                    && placed.library_file_id == file.library_file_id
                    && placed.path == path
            }) {
                public_addresses.push(file.address);
            }
        }
    }
    let mut found = Vec::new();
    for row in collection.feeds()? {
        let mut used = row.connector_id == Some(host)
            && row.path.as_deref() == Some(path)
            // A different file at the path of a first copy is not the feed file
            // (ADR 0360 item 11).
            && !connector.holds_other_file(path);
        let feed_addresses = addresses(collection, &row)?;
        used |= public_addresses.iter().any(|address| {
            (!inventory::is_placeholder_address(address)
                || row.files_connector_id.or(row.connector_id) == Some(host))
                && feed_addresses.contains(address)
        });
        if used {
            found.push(FeedUse {
                id: row.id,
                title: row
                    .title
                    .or(row.path)
                    .unwrap_or_else(|| text::text(language, "untitled-feed", &[])),
            });
        }
    }
    Ok(found)
}

/// Refuse an action that the connector kind does not permit
///
/// # Errors
/// Gives an error when the action is unavailable.
pub fn require(allowed: bool) -> Result<(), PipelineError> {
    if allowed {
        Ok(())
    } else {
        Err(PipelineError::new(
            PipelineErrorKind::FileActionUnsupported,
            "This file host does not permit this action.",
        ))
    }
}

/// Check a relative file host path
///
/// # Errors
/// Gives an error when the path is invalid.
pub fn validate_path(path: &str) -> Result<(), PipelineError> {
    relative_path(path)?;
    // `relative_path` accepts `a//b` and `a/./b`. The usage checks compare
    // the text of a path, so each path must have its plain form.
    if path
        .split('/')
        .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(PipelineError::new(
            PipelineErrorKind::InvalidOperation,
            format!("{path} is not a plain file host path."),
        ));
    }
    Ok(())
}

/// Refuse an action on an old copy that Studio keeps until the user
/// reviews its deletion (ADR 0299 items 76 to 94)
///
/// # Errors
/// Gives an error when a path is a held old copy.
pub fn check_held(
    collection: &Collection,
    host: ConnectorId,
    paths: &[&str],
    language: Language,
) -> Result<(), PipelineError> {
    let mut feeds = Vec::new();
    for path in paths {
        for id in collection.old_copy_feeds_at(host, path)? {
            if feeds.iter().any(|feed: &FeedUse| feed.id == id) {
                continue;
            }
            let row = collection.feed(id)?;
            feeds.push(FeedUse {
                id,
                title: row
                    .title
                    .or(row.path)
                    .unwrap_or_else(|| text::text(language, "untitled-feed", &[])),
            });
        }
    }
    if feeds.is_empty() {
        return Ok(());
    }
    Err(PipelineError::new(
        PipelineErrorKind::FileInUse,
        text::message("error-old-copy-kept", &[]),
    )
    .with_file_users(feeds))
}

/// Show each file move of a folder
///
/// # Errors
/// Gives an error when a path is invalid or the host list fails.
pub fn folder_paths(
    host: &dyn Connector,
    from: &str,
    to: &str,
) -> Result<Vec<(String, String)>, PipelineError> {
    validate_path(from)?;
    validate_path(to)?;
    let prefix = format!("{}/", from.trim_end_matches('/'));
    let list = host.list()?;
    if list.truncated || list.skipped_folder_count > 0 {
        return Err(PipelineError::new(
            PipelineErrorKind::InvalidOperation,
            "Studio cannot read each file. Check the file host before the folder move.",
        ));
    }
    Ok(list
        .files
        .into_iter()
        .filter_map(|file| {
            file.path.strip_prefix(&prefix).map(|suffix| {
                (
                    file.path.clone(),
                    format!("{}/{suffix}", to.trim_end_matches('/')),
                )
            })
        })
        .collect())
}

/// Refuse a path that has a file
///
/// # Errors
/// Gives an error for an invalid path, a host error or an existing file.
pub fn vacant(host: &dyn Connector, path: &str) -> Result<(), PipelineError> {
    validate_path(path)?;
    if host.stat(path)?.is_some() {
        return Err(PipelineError::new(
            PipelineErrorKind::FileExists,
            format!("{path} already has a file."),
        ));
    }
    Ok(())
}

/// Add and check a file without a feed
///
/// # Errors
/// Gives an error when the host refuses the file or its check fails.
pub fn add(
    row: &crate::collection::ConnectorRow,
    host: &dyn Connector,
    addresses: &dyn AddressCheck,
    path: &str,
    reader: &mut dyn std::io::Read,
    size: u64,
) -> Result<(), PipelineError> {
    vacant(host, path)?;
    host.write_from(path, reader, size, &Expected::Absent)?;
    host.finish()?;
    let address = crate::manual_upload::temporary_base(row)
        .is_none()
        .then(|| host.public_url(path))
        .flatten();
    pipeline::confirm_new_file(host, addresses, path, size, address.as_deref())
}

/// One planned file move
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Move {
    /// The old path.
    pub from: String,
    /// The new path.
    pub to: String,
    /// The feeds that use the old file.
    pub feeds: Vec<FeedUse>,
}

/// Plan paths without a connector request
///
/// # Errors
/// Gives an error for an unavailable action, invalid paths, a feed XML file or a missing library record.
pub fn plan(
    collection: &Collection,
    hosts: &Hosts,
    id: ConnectorId,
    paths: &[(String, String)],
    language: Language,
) -> Result<Vec<Move>, PipelineError> {
    require(actions(&collection.connector(id)?.kind).rename_and_move)?;
    for (from, to) in paths {
        validate_path(from)?;
        validate_path(to)?;
    }
    check_held(
        collection,
        id,
        &paths
            .iter()
            .map(|(from, _)| from.as_str())
            .collect::<Vec<_>>(),
        language,
    )?;
    let feed_files = collection
        .feeds()?
        .into_iter()
        .filter(|row| {
            row.connector_id == Some(id)
                && paths
                    .iter()
                    .any(|(from, _)| row.path.as_ref() == Some(from))
        })
        .map(|row| FeedUse {
            id: row.id,
            title: row
                .title
                .or(row.path)
                .unwrap_or_else(|| text::text(language, "untitled-feed", &[])),
        })
        .collect::<Vec<_>>();
    if !feed_files.is_empty() {
        let titles = feed_files
            .iter()
            .map(|feed| feed.title.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let message = text::message(
            "error-folder-holds-feed",
            &[
                ("count", Value::count(feed_files.len())),
                ("title", Value::Text(&titles)),
            ],
        );
        return Err(
            PipelineError::new(PipelineErrorKind::FeedFileMoveRefused, message)
                .with_file_users(feed_files),
        );
    }
    let host = hosts.get(id)?;
    let mut destinations = BTreeSet::new();
    let mut moves = Vec::new();
    for (from, to) in paths {
        if from == to || !destinations.insert(to) {
            return Err(PipelineError::new(
                PipelineErrorKind::FileExists,
                "Each file needs a different new path.",
            ));
        }
        let feeds = uses(collection, hosts, id, from, language)?;
        let old = host
            .public_url(from)
            .unwrap_or_else(|| inventory::placeholder_address(from));
        for feed in &feeds {
            if crate::missing_file::library_address(collection, hosts, feed.id, &old)?.is_none() {
                return Err(PipelineError::new(
                    PipelineErrorKind::FileMissing,
                    text::message(
                        "error-file-no-record",
                        &[
                            ("path", Value::Text(from)),
                            ("title", Value::Text(&feed.title)),
                        ],
                    ),
                ));
            }
        }
        moves.push(Move {
            from: from.clone(),
            to: to.clone(),
            feeds,
        });
    }
    Ok(moves)
}

/// Move unused files after all new copies pass their checks
///
/// # Errors
/// Gives an error when a path exists, a file is missing or a check fails.
pub fn move_unused(
    row: &crate::collection::ConnectorRow,
    host: &dyn Connector,
    addresses: &dyn AddressCheck,
    moves: &[Move],
) -> Result<(), PipelineError> {
    for movement in moves {
        vacant(host, &movement.to)?;
    }
    let mut old = Vec::new();
    for movement in moves.iter().filter(|movement| movement.feeds.is_empty()) {
        let listed = host.stat(&movement.from)?.ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::NotFound,
                format!("{} is missing.", movement.from),
            )
        })?;
        let read = host.read(&movement.from)?.ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::NotFound,
                format!("{} is missing.", movement.from),
            )
        })?;
        add(
            row,
            host,
            addresses,
            &movement.to,
            &mut read.bytes.as_slice(),
            read.bytes.len() as u64,
        )?;
        old.push((movement.from.as_str(), listed.stamp));
    }
    for (path, stamp) in old {
        host.delete(path, &stamp)?;
    }
    host.finish()?;
    Ok(())
}

/// Add the used file moves to drafts and one change set
///
/// # Errors
/// Gives an error when a draft cannot be changed.
pub fn draft_moves(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: ConnectorId,
    moves: &[Move],
    start: &mut dyn FnMut(FeedId) -> Result<(), String>,
) -> Result<Option<change_set::ChangeSet>, PipelineError> {
    let mut feeds = Vec::new();
    for movement in moves {
        for feed in &movement.feeds {
            if !feeds.contains(&feed.id) {
                feeds.push(feed.id);
            }
        }
    }
    if feeds.is_empty() {
        return Ok(None);
    }
    let host = hosts.get(id)?;
    let name = collection.connector(id)?.name;
    let operation = change_set::RecipientOperation::MoveReleases {
        from: id.0,
        to: id.0,
        from_name: name.clone(),
        to_name: name,
        delete_later: true,
        wait_days: crate::moves::DEFAULT_WAIT_DAYS,
    };
    collection.catalog_transaction(|| {
        change_set::make_move_change_set(
            collection,
            start,
            &mut |feed_id| {
                let (mut model, revision) = pipeline::draft_model(collection, feed_id)?;
                let mut changes = Vec::new();
                for movement in moves
                    .iter()
                    .filter(|movement| movement.feeds.iter().any(|feed| feed.id == feed_id))
                {
                    let old = host
                        .public_url(&movement.from)
                        .unwrap_or_else(|| inventory::placeholder_address(&movement.from));
                    let new = host
                        .public_url(&movement.to)
                        .unwrap_or_else(|| inventory::placeholder_address(&movement.to));
                    if file_address::add(collection, hosts, library, feed_id, &old, &new)?.is_none()
                    {
                        return Err(PipelineError::new(
                            PipelineErrorKind::FileMissing,
                            text::message(
                                "error-file-cannot-move",
                                &[("path", Value::Text(&movement.from))],
                            ),
                        ));
                    }
                    changes.push((old, new));
                }
                pipeline::replace_placeholder_addresses(&mut model, &changes);
                pipeline::replace_model(collection, feed_id, &revision, model)?;
                Ok(change_set::moved(false, changes.len()))
            },
            &operation,
            &feeds,
        )
        .map(Some)
    })
}

/// Refuse the deletion of files that a feed uses
///
/// # Errors
/// Gives an error when a file is used or the collection cannot be read.
pub fn check_delete(
    collection: &Collection,
    hosts: &Hosts,
    id: ConnectorId,
    paths: &[String],
    language: Language,
) -> Result<(), PipelineError> {
    require(actions(&collection.connector(id)?.kind).delete)?;
    let mut feeds = Vec::new();
    for path in paths {
        validate_path(path)?;
    }
    check_held(
        collection,
        id,
        &paths.iter().map(String::as_str).collect::<Vec<_>>(),
        language,
    )?;
    for path in paths {
        for feed in uses(collection, hosts, id, path, language)? {
            if !feeds.contains(&feed) {
                feeds.push(feed);
            }
        }
    }
    if feeds.is_empty() {
        Ok(())
    } else {
        Err(PipelineError::new(
            PipelineErrorKind::FileInUse,
            text::message("error-file-used", &[]),
        )
        .with_file_users(feeds))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::{DraftOperationKind, DraftRow};
    use crate::connector::LocalFolder;

    struct Check(bool);
    impl AddressCheck for Check {
        fn check(&self, _: &str) -> Result<(), String> {
            if self.0 {
                Ok(())
            } else {
                Err("The check failed.".to_owned())
            }
        }
    }

    struct Setup {
        dir: tempfile::TempDir,
        collection: Collection,
        hosts: Hosts,
        library: Library,
        host: ConnectorId,
    }

    fn setup() -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let collection = Collection::open_in_memory().unwrap();
        let config = serde_json::json!({ "root": dir.path().join("host"), "base_url": "https://files.example" });
        let host = collection
            .add_connector("local", "Files", &config.to_string(), None)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(
            host,
            Box::new(LocalFolder::new(
                dir.path().join("host"),
                Some("https://files.example".to_owned()),
            )),
        );
        let library = Library::open(dir.path().join("library")).unwrap();
        Setup {
            dir,
            collection,
            hosts,
            library,
            host,
        }
    }

    fn feed(setup: &mut Setup, name: &str) -> FeedId {
        let id = setup
            .collection
            .add_feed(None, Some((setup.host, &format!("{name}.xml"))))
            .unwrap();
        let xml = format!(
            "<rss><channel><title>{name}</title><item><guid>{name}</guid><title>Song</title><enclosure url=\"https://files.example/old/song.mp3\" length=\"5\" type=\"audio/mpeg\"/></item></channel></rss>"
        );
        let model = crate::feed::Feed::read(&crate::xml::Document::parse(&xml).unwrap()).unwrap();
        setup
            .collection
            .record_state(id, &model, &crate::digest::content_version(xml.as_bytes()))
            .unwrap();
        setup
            .collection
            .save_draft(
                id,
                &DraftRow {
                    base_version: None,
                    base_xml: xml.as_bytes().to_vec(),
                    draft_xml: xml.into_bytes(),
                },
            )
            .unwrap();
        let file = setup
            .collection
            .add_library_file(
                id,
                "song.mp3",
                5,
                None,
                "audio/mpeg",
                false,
                Some("https://files.example/old/song.mp3"),
                None,
            )
            .unwrap();
        setup
            .collection
            .record_library_file_path(file, setup.host, "old/song.mp3")
            .unwrap();
        id
    }

    #[test]
    fn unused_rename_checks_the_copy_and_deletes_the_old_file() {
        let setup = setup();
        let host = setup.hosts.get(setup.host).unwrap();
        host.write("old/song.mp3", b"music", &Expected::Absent)
            .unwrap();
        let moves = plan(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &[("old/song.mp3".to_owned(), "new/song.mp3".to_owned())],
            Language::En,
        )
        .unwrap();
        move_unused(
            &setup.collection.connector(setup.host).unwrap(),
            host,
            &Check(true),
            &moves,
        )
        .unwrap();
        assert!(host.read("old/song.mp3").unwrap().is_none());
        assert_eq!(host.read("new/song.mp3").unwrap().unwrap().bytes, b"music");
    }

    #[test]
    fn a_failed_check_keeps_each_old_file() {
        let setup = setup();
        let host = setup.hosts.get(setup.host).unwrap();
        host.write("old/song.mp3", b"music", &Expected::Absent)
            .unwrap();
        let moves = plan(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &[("old/song.mp3".to_owned(), "new/song.mp3".to_owned())],
            Language::En,
        )
        .unwrap();
        assert_eq!(
            move_unused(
                &setup.collection.connector(setup.host).unwrap(),
                host,
                &Check(false),
                &moves
            )
            .unwrap_err()
            .kind(),
            PipelineErrorKind::NotReachable
        );
        assert_eq!(host.read("old/song.mp3").unwrap().unwrap().bytes, b"music");
    }

    #[test]
    fn used_rename_changes_each_draft_and_keeps_the_host_files() {
        let mut setup = setup();
        let first = feed(&mut setup, "First");
        let second = feed(&mut setup, "Second");
        let host = setup.hosts.get(setup.host).unwrap();
        host.write("old/song.mp3", b"music", &Expected::Absent)
            .unwrap();
        let moves = plan(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &[("old/song.mp3".to_owned(), "new/song.mp3".to_owned())],
            Language::En,
        )
        .unwrap();
        let set = draft_moves(
            &setup.collection,
            &setup.hosts,
            &setup.library,
            setup.host,
            &moves,
            &mut |_| unreachable!(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(set.feeds.len(), 2);
        move_unused(
            &setup.collection.connector(setup.host).unwrap(),
            host,
            &Check(true),
            &moves,
        )
        .unwrap();
        for id in [first, second] {
            let (model, _) = pipeline::draft_model(&setup.collection, id).unwrap();
            assert!(
                pipeline::feed_addresses(&model)
                    .contains(&"https://files.example/new/song.mp3".into())
            );
            let operations = setup.collection.draft_operations(id).unwrap();
            assert!(
                operations
                    .iter()
                    .any(|op| op.kind == DraftOperationKind::Copy && op.path == "new/song.mp3")
            );
            assert!(
                operations
                    .iter()
                    .any(|op| op.kind == DraftOperationKind::Hold && op.path == "old/song.mp3")
            );
        }
        assert!(host.stat("new/song.mp3").unwrap().is_none());
        assert_eq!(host.read("old/song.mp3").unwrap().unwrap().bytes, b"music");
        change_set::discard_change_set(&setup.collection, set.id).unwrap();
        for id in [first, second] {
            assert_eq!(setup.collection.draft_operations(id).unwrap(), []);
            assert!(
                pipeline::feed_addresses(&pipeline::draft_model(&setup.collection, id).unwrap().0)
                    .contains(&"https://files.example/old/song.mp3".into())
            );
        }
    }

    #[test]
    fn a_different_file_at_a_first_copy_path_can_be_deleted() {
        let mut setup = setup();
        let id = feed(&mut setup, "First");
        let root = setup.dir.path().join("host");
        std::fs::create_dir_all(&root).unwrap();
        let waiting = |guid: &str| {
            Box::new(LocalFolder::new(&root, None).with_first_copies(
                crate::connector::PublicFeedReads {
                    web: None,
                    feeds: vec![crate::connector::PublicFeedRead {
                        path: "First.xml".to_owned(),
                        address: "https://files.example/First.xml".to_owned(),
                        guid: Some(guid.to_owned()),
                    }],
                },
            ))
        };
        let other = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Other</title><podcast:guid>other</podcast:guid></channel></rss>"#;
        std::fs::write(root.join("First.xml"), other).unwrap();
        let paths = ["First.xml".to_owned()];

        // The file has the GUID of a different feed, so the feed does not use it.
        setup.hosts.insert(setup.host, waiting("first"));
        check_delete(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &paths,
            Language::En,
        )
        .unwrap();

        // The file has the GUID of the feed, so it is the feed file.
        setup.hosts.insert(setup.host, waiting("other"));
        let error = check_delete(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &paths,
            Language::En,
        )
        .unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::FileInUse);
        assert_eq!(error.file_users()[0].id, id);
        // A file host with no first copy makes no such check: the file at the
        // path of a feed is the feed file.
        setup
            .hosts
            .insert(setup.host, Box::new(LocalFolder::new(&root, None)));
        let error = check_delete(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &paths,
            Language::En,
        )
        .unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::FileInUse);
    }

    #[test]
    fn delete_refusal_names_each_feed_and_checks_the_whole_list() {
        let mut setup = setup();
        let first = feed(&mut setup, "First");
        let second = feed(&mut setup, "Second");
        let error = check_delete(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &["unused.txt".to_owned(), "old/song.mp3".to_owned()],
            Language::En,
        )
        .unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::FileInUse);
        assert_eq!(
            error.file_users(),
            &[
                FeedUse {
                    id: first,
                    title: "First".to_owned()
                },
                FeedUse {
                    id: second,
                    title: "Second".to_owned()
                }
            ]
        );
    }

    #[test]
    fn a_path_alias_is_refused_before_the_usage_check() {
        let mut setup = setup();
        let id = feed(&mut setup, "Album/album");
        for alias in ["Album//album.xml", "Album/./album.xml", "Album/album.xml/"] {
            let error = check_delete(
                &setup.collection,
                &setup.hosts,
                setup.host,
                &[alias.to_owned()],
                Language::En,
            )
            .unwrap_err();
            assert_eq!(error.kind(), PipelineErrorKind::InvalidOperation, "{alias}");
            let error = plan(
                &setup.collection,
                &setup.hosts,
                setup.host,
                &[(alias.to_owned(), "Other/album.xml".to_owned())],
                Language::En,
            )
            .unwrap_err();
            assert_eq!(error.kind(), PipelineErrorKind::InvalidOperation, "{alias}");
        }
        assert_eq!(
            check_delete(
                &setup.collection,
                &setup.hosts,
                setup.host,
                &["Album/album.xml".to_owned()],
                Language::En,
            )
            .unwrap_err()
            .file_users(),
            &[FeedUse {
                id,
                title: "Album/album".to_owned()
            }]
        );
    }

    #[test]
    fn a_held_old_copy_refuses_a_delete_and_a_move() {
        let mut setup = setup();
        let id = feed(&mut setup, "First");
        setup
            .collection
            .add_old_copy(id, setup.host, "kept/song.mp3", Some(setup.host), 0, 7)
            .unwrap();
        let error = check_delete(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &["kept/song.mp3".to_owned()],
            Language::En,
        )
        .unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::FileInUse);
        assert_eq!(
            error.file_users(),
            &[FeedUse {
                id,
                title: "First".to_owned()
            }]
        );
        let error = plan(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &[("kept/song.mp3".to_owned(), "other/song.mp3".to_owned())],
            Language::En,
        )
        .unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::FileInUse);
    }

    #[test]
    fn a_normal_feed_file_refuses_a_folder_move() {
        let mut setup = setup();
        let id = feed(&mut setup, "Album/album");
        let draft = setup.collection.draft(id).unwrap().unwrap();
        let host = setup.hosts.get(setup.host).unwrap();
        host.write("Album/album.xml", &draft.draft_xml, &Expected::Absent)
            .unwrap();
        let paths = folder_paths(host, "Album", "Renamed").unwrap();
        assert_eq!(
            paths,
            [("Album/album.xml".to_owned(), "Renamed/album.xml".to_owned())]
        );
        let error = plan(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &paths,
            Language::En,
        )
        .unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::FeedFileMoveRefused);
        assert_eq!(
            error.file_users(),
            &[FeedUse {
                id,
                title: "Album/album".to_owned()
            }]
        );
        assert_eq!(
            error.to_string(),
            "This folder holds the feed file of Album/album. Use Move This Release… on the release page to move it."
        );
        assert_eq!(
            host.read("Album/album.xml").unwrap().unwrap().bytes,
            draft.draft_xml
        );
        assert!(host.stat("Renamed/album.xml").unwrap().is_none());
        assert_eq!(setup.collection.draft_operations(id).unwrap(), []);
    }

    #[test]
    fn feed_file_move_refusal_names_each_feed_before_media_checks() {
        let mut setup = setup();
        let first = feed(&mut setup, "First");
        let second = feed(&mut setup, "Second");
        let error = plan(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &[
                ("old/song.mp3".to_owned(), "new/song.mp3".to_owned()),
                ("First.xml".to_owned(), "new/First.xml".to_owned()),
                ("Second.xml".to_owned(), "new/Second.xml".to_owned()),
            ],
            Language::En,
        )
        .unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::FeedFileMoveRefused);
        assert_eq!(
            error
                .file_users()
                .iter()
                .map(|feed| feed.id)
                .collect::<Vec<_>>(),
            [first, second]
        );
        assert!(
            error.to_string().contains("feed files of First, Second."),
            "{error}"
        );
    }

    #[test]
    fn a_media_file_without_a_library_record_still_refuses_the_move() {
        let mut setup = setup();
        let id = feed(&mut setup, "Album");
        let (mut model, revision) = pipeline::draft_model(&setup.collection, id).unwrap();
        model.image = Some("https://files.example/cover.jpg".to_owned());
        pipeline::replace_model(&setup.collection, id, &revision, model).unwrap();
        let error = plan(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &[("cover.jpg".to_owned(), "new/cover.jpg".to_owned())],
            Language::En,
        )
        .unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::FileMissing);
        assert!(
            error
                .to_string()
                .contains("cover.jpg has no library record")
        );
    }

    #[test]
    fn folder_move_combines_unused_files_and_used_drafts() {
        let mut setup = setup();
        let id = feed(&mut setup, "First");
        let host = setup.hosts.get(setup.host).unwrap();
        host.write("old/song.mp3", b"music", &Expected::Absent)
            .unwrap();
        host.write("old/nested/notes.txt", b"notes", &Expected::Absent)
            .unwrap();
        host.write("older/keep.txt", b"keep", &Expected::Absent)
            .unwrap();
        let paths = folder_paths(host, "old", "new").unwrap();
        let moves = plan(
            &setup.collection,
            &setup.hosts,
            setup.host,
            &paths,
            Language::En,
        )
        .unwrap();
        let set = draft_moves(
            &setup.collection,
            &setup.hosts,
            &setup.library,
            setup.host,
            &moves,
            &mut |_| unreachable!(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(set.feeds[0].feed_id, id);
        move_unused(
            &setup.collection.connector(setup.host).unwrap(),
            host,
            &Check(true),
            &moves,
        )
        .unwrap();
        assert!(host.stat("old/nested/notes.txt").unwrap().is_none());
        assert_eq!(
            host.read("new/nested/notes.txt").unwrap().unwrap().bytes,
            b"notes"
        );
        assert!(host.stat("old/song.mp3").unwrap().is_some());
        assert!(host.stat("new/song.mp3").unwrap().is_none());
        assert!(host.stat("older/keep.txt").unwrap().is_some());
    }
}
