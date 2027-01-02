//! The write pipeline over the local folder connector (ADR 0007, ADR 0015).

#[path = "common/catalog.rs"]
mod catalog_undo;

use catalog_undo::undo_last_catalog_step;
use musicindex_language::Language;
use std::fmt::Write as _;
use std::fs;
use std::io::Read;
use std::sync::{Arc, Mutex};

use sha2::Digest as _;

use studio_core::announce::{self, AnnounceSkip, AnnouncementState};
use studio_core::collection::{
    Collection, ConnectorId, DraftOperationKind, DraftRow, FeedId, LibraryFileId,
};
use studio_core::connector::{
    self, Connector, ConnectorError, ConnectorErrorKind, Expected, FileList, FileRead, HostChanges,
    KeptBlob, ListedFile, LocalFolder, NsiteHost, PlannedEvent, S3Bucket, S3Config, S3Credentials,
    S3UrlStyle, Stamp, Version,
};
use studio_core::feed::{ContentLink, Enclosure, Entry, Feed, GENERATOR, Item, RssImage};
use studio_core::grant::{self, GrantChange};
use studio_core::guid::podcast_guid_for_url;
use studio_core::inventory::{self, Hosts};
use studio_core::library::Library;
use studio_core::move_link::{ScriptedReader, WebFeedReader};
use studio_core::nostr_events::Signing;
use studio_core::pipeline::{
    self, AddressCheck, DiffFile, DiffId, GuidChangeKind, IndexAtAddress, OperationKind,
    PipelineErrorKind,
};
use studio_core::testing::TestServer;
use studio_core::testing::blossom::TestBlossom;
use studio_core::testing::fake_s3::FakeS3;
use studio_core::testing::relay::TestRelay;
use studio_core::web::Web;
use studio_core::xml::Document;

const FEED: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\">
  <channel>
    <title>Album</title>
    <podcast:guid>917393e3-1b1e-5cef-ace4-edaa54e1f810</podcast:guid>
    <podcast:medium>music</podcast:medium>
    <item>
      <title>Track One</title>
      <guid>track-1</guid>
    </item>
  </channel>
</rss>
";

/// An address check that passes each address. No test sends a request to
/// the network.
struct PassAll;

/// A stream check that finds a live stream, so that no test uses the network.
struct StreamLive;

impl studio_core::stream::StreamCheck for StreamLive {
    fn check_stream(&self, _url: &str) -> studio_core::stream::StreamStatus {
        studio_core::stream::StreamStatus {
            live: true,
            server_type: Some("audio/mpeg".to_owned()),
            cause: None,
        }
    }
}

/// A stream check that finds a stream that is not live.
struct StreamDown;

impl studio_core::stream::StreamCheck for StreamDown {
    fn check_stream(&self, _url: &str) -> studio_core::stream::StreamStatus {
        studio_core::stream::StreamStatus {
            live: false,
            server_type: None,
            cause: Some(studio_core::stream::StreamCause::Status(404)),
        }
    }
}

struct StreamAnswer {
    live: bool,
    server_type: Option<&'static str>,
    cause: Option<studio_core::stream::StreamCause>,
}

impl studio_core::stream::StreamCheck for StreamAnswer {
    fn check_stream(&self, _url: &str) -> studio_core::stream::StreamStatus {
        studio_core::stream::StreamStatus {
            live: self.live,
            server_type: self.server_type.map(str::to_owned),
            cause: self.cause.clone(),
        }
    }
}

impl AddressCheck for PassAll {
    fn check(&self, _url: &str) -> Result<(), String> {
        Ok(())
    }
}

struct Setup {
    dir: tempfile::TempDir,
    collection: Collection,
    connector: Box<dyn Connector>,
    hosts: Hosts,
    library: Library,
    feed: FeedId,
}

fn setup() -> Setup {
    setup_with(FEED)
}

fn setup_with(feed_xml: &str) -> Setup {
    setup_with_kind(feed_xml, LocalFolder::KIND)
}

// The test host uses a local folder for its files. It checks public addresses at the write.
fn setup_with_public_checks() -> Setup {
    setup_with_kind(FEED, "test")
}

fn setup_with_kind(feed_xml: &str, kind: &str) -> Setup {
    let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let dir = tempfile::tempdir_in(target).unwrap();
    let folder = LocalFolder::new(dir.path(), Some("https://music.example".into()));
    folder
        .write("album.xml", feed_xml.as_bytes(), &Expected::Absent)
        .unwrap();
    let mut collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
    let connector_id = collection
        .add_connector(kind, "Home folder", &folder.config(), None)
        .unwrap();
    let connector: Box<dyn Connector> = if kind == LocalFolder::KIND {
        connector::from_row(
            &collection.connector(connector_id).unwrap(),
            None,
            &studio_core::net::NetPolicy::Open,
        )
        .unwrap()
    } else {
        Box::new(folder.clone())
    };
    let mut hosts = Hosts::new();
    hosts.insert(connector_id, Box::new(folder));
    let library = Library::open(dir.path().join("library")).unwrap();
    let feed = collection
        .add_feed(
            Some("https://music.example/album.xml"),
            Some((connector_id, "album.xml")),
        )
        .unwrap();
    pipeline::refresh(&mut collection, connector.as_ref(), feed).unwrap();
    Setup {
        dir,
        collection,
        connector,
        hosts,
        library,
        feed,
    }
}

#[test]
fn correct_medium_repairs_each_problem_through_the_draft() {
    let cases = [
        (FEED.replace("<podcast:medium>music</podcast:medium>", "<podcast:meduim>music</podcast:meduim>"), "musicL", "<podcast:meduim>"),
        (FEED.replace("<podcast:medium>music</podcast:medium>", "<medium>music</medium>"), "publisher", "<medium>"),
        (FEED.replace("<podcast:medium>music</podcast:medium>", "<podcast:medium>msuic</podcast:medium>"), "music", "msuic"),
        (FEED.replace("    <podcast:medium>music</podcast:medium>\n", "").replace("<guid>track-1</guid>", "<guid>track-1</guid><enclosure url=\"https://music.example/track.mp3\" type=\"audio/mpeg\" length=\"1\" />"), "podcast", "<podcast:medium>"),
    ];
    for (source, medium, removed) in cases {
        let setup = setup_with(&source);
        pipeline::start_draft(&setup.collection, setup.connector.as_ref(), setup.feed).unwrap();
        let draft = setup.collection.draft(setup.feed).unwrap().unwrap();
        let result = pipeline::correct_medium(
            &setup.collection,
            setup.feed,
            &pipeline::revision(&draft),
            medium,
        )
        .unwrap();
        let document = Document::parse_bytes(&result.draft_xml).unwrap();
        let feed = Feed::read(&document).unwrap();
        assert_eq!(
            feed.medium.as_deref(),
            Some(medium),
            "ADR 0250 item 7: correct_medium repairs each condition."
        );
        let written = document.write();
        assert_eq!(written.matches("<podcast:medium>").count(), 1);
        if removed != "<podcast:medium>" || source.contains("<podcast:medium>") {
            assert!(
                !written.contains(removed),
                "ADR 0250 item 7: the bad element is removed."
            );
        }
        assert!(
            written.contains("<title>Album</title>"),
            "ADR 0250 item 7: other element bytes stay."
        );
    }
}

#[test]
fn a_feed_guid_change_stops_until_the_title_is_confirmed() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.podcast_guid = Some("changed-guid".to_owned());
    })
    .unwrap();
    let change = pipeline::guid_change(&s.collection, s.feed)
        .unwrap()
        .unwrap();
    assert_eq!(change.known, "917393e3-1b1e-5cef-ace4-edaa54e1f810");
    assert_eq!(change.new, "changed-guid");

    pipeline::keep_known_guid(&mut s.collection, s.feed).unwrap();
    assert_eq!(pipeline::guid_change(&s.collection, s.feed).unwrap(), None);
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.podcast_guid = Some("changed-guid".to_owned());
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let streams = StreamDown;
    for confirm in [None, Some("wrong title")] {
        let error = pipeline::write_draft_signed_checked_confirmed(
            &mut s.collection,
            &s.hosts,
            &s.library,
            &PassAll,
            pipeline::LinkCheck::Check(&ScriptedReader::empty()),
            &streams,
            s.feed,
            &diff.id,
            &[],
            1_800_000_000,
            None,
            confirm,
        )
        .unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::GuidChangeUnconfirmed);
    }
    pipeline::write_draft_signed_checked_confirmed(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        pipeline::LinkCheck::Check(&ScriptedReader::empty()),
        &streams,
        s.feed,
        &diff.id,
        &[],
        1_800_000_000,
        None,
        Some(" Album "),
    )
    .unwrap();
    assert_eq!(
        s.collection.feed(s.feed).unwrap().known_guid.as_deref(),
        Some("changed-guid")
    );
}

#[test]
fn a_different_guid_at_the_draft_address_stops_the_write() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let address = "https://music.example/album.xml";
    let index = IndexAtAddress::Read(vec![("index-guid".to_owned(), address.to_owned())]);
    let change = pipeline::guid_change_at(&s.collection, s.feed, &index)
        .unwrap()
        .unwrap();
    assert_eq!(
        change.kind,
        GuidChangeKind::IndexAddress,
        "ADR 0249 item 9: fix guid_change_at"
    );
    assert_eq!(
        change.known, "index-guid",
        "ADR 0249 item 9: fix guid_change_at"
    );
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft_signed_checked_confirmed_at(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        pipeline::LinkCheck::Check(&ScriptedReader::empty()),
        &StreamDown,
        s.feed,
        &diff.id,
        &[],
        1_800_000_000,
        None,
        None,
        &index,
    )
    .unwrap_err();
    assert_eq!(
        error.kind(),
        PipelineErrorKind::GuidChangeUnconfirmed,
        "ADR 0249 item 9: fix write_draft_signed_inner"
    );
    pipeline::write_draft_signed_checked_confirmed_at(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        pipeline::LinkCheck::Check(&ScriptedReader::empty()),
        &StreamDown,
        s.feed,
        &diff.id,
        &[],
        1_800_000_000,
        None,
        Some("Album"),
        &index,
    )
    .expect("ADR 0249 item 9: fix write_draft_signed_inner");
}

#[test]
fn an_unread_index_address_does_not_stop_the_write() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft_signed_checked_confirmed_at(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        pipeline::LinkCheck::Check(&ScriptedReader::empty()),
        &StreamDown,
        s.feed,
        &diff.id,
        &[],
        1_800_000_000,
        None,
        None,
        &IndexAtAddress::Unread,
    )
    .expect("ADR 0249 item 9: fix write_draft_signed_inner");
}

#[test]
fn a_restored_snapshot_with_another_feed_guid_is_reported() {
    let s = setup();
    let snapshot_xml = FEED.replace("917393e3-1b1e-5cef-ace4-edaa54e1f810", "restored-guid");
    let snapshot = s
        .collection
        .add_snapshot(s.feed, &Version::new("snapshot"), snapshot_xml.as_bytes())
        .unwrap();
    pipeline::draft_from_snapshot(&s.collection, s.connector.as_ref(), s.feed, snapshot).unwrap();
    let change = pipeline::guid_change(&s.collection, s.feed)
        .unwrap()
        .unwrap();
    assert_eq!(change.known, "917393e3-1b1e-5cef-ace4-edaa54e1f810");
    assert_eq!(change.new, "restored-guid");
}

fn live(s: &Setup) -> String {
    fs::read_to_string(s.dir.path().join("album.xml")).unwrap()
}

fn setup_live_item() -> Setup {
    let feed = FEED.replace(
        "  </channel>",
        "    <podcast:liveItem status=\"pending\" start=\"2026-11-12T10:00:00Z\">\n      <title>Show</title>\n      <guid>live-1</guid>\n      <enclosure url=\"https://streams.example/live.aac\" type=\"audio/aac\" length=\"0\" />\n      <podcast:contentLink href=\"https://music.example/show\" />\n    </podcast:liveItem>\n  </channel>",
    );
    setup_with(&feed)
}

#[test]
fn a_link_without_a_title_uses_the_title_of_its_collection_feed() {
    let mut s = setup();
    let release = "<?xml version=\"1.0\"?><rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Release Album</title><podcast:guid>release-guid</podcast:guid><podcast:medium>music</podcast:medium></channel></rss>";
    s.connector
        .write("release.xml", release.as_bytes(), &Expected::Absent)
        .unwrap();
    let release_id = s
        .collection
        .add_feed(
            Some("https://music.example/release.xml"),
            Some((ConnectorId(1), "release.xml")),
        )
        .unwrap();
    pipeline::refresh(&mut s.collection, s.connector.as_ref(), release_id).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), release_id).unwrap();
    pipeline::edit_draft(&s.collection, release_id, |feed| {
        feed.podcast_guid = Some("release-guid-new".to_owned());
        feed.title = Some("New Album".to_owned());
    })
    .unwrap();
    let mut draft = pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let draft_xml = String::from_utf8(draft.draft_xml).unwrap().replace(
        "  </channel>",
        "    <podcast:remoteItem feedGuid=\"release-guid-new\" feedUrl=\"https://music.example/release.xml\" medium=\"music\" />\n  </channel>",
    );
    draft.draft_xml = draft_xml.into_bytes();
    s.collection.save_draft(s.feed, &draft).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let change = diff
        .fields
        .iter()
        .find(|group| group.name.as_deref() == Some("remote_items"))
        .and_then(|group| group.changes.first())
        .expect("ADR 0246 item 5: fix diff_planned in crates/core/src/pipeline.rs");
    assert_eq!(
        change.entry.as_deref(),
        Some("New Album"),
        "ADR 0246 item 5: fix diff_planned in crates/core/src/pipeline.rs"
    );
}

#[test]
fn a_link_and_credit_get_the_feed_address_after_the_verified_upload() {
    let s = setup();
    let mut draft = pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let xml = String::from_utf8(draft.draft_xml).unwrap().replace(
        "  </channel>",
        "    <podcast:remoteItem feedGuid=\"manual-feed-guid\" medium=\"music\" />\n\
         <podcast:person feedGuid=\"manual-feed-guid\">Ann</podcast:person>\n  </channel>",
    );
    draft.draft_xml = xml.into_bytes();
    let before =
        studio_core::feed::Feed::read(&Document::parse_bytes(&draft.draft_xml).unwrap()).unwrap();
    assert_eq!(
        before.remote_items[0].value.feed_url, None,
        "ADR 0293 item 31: a link without a known address has no feedUrl. Keep the address optional in the core."
    );
    s.collection.save_draft(s.feed, &draft).unwrap();

    let changed = pipeline::fill_feed_url(
        &s.collection,
        "manual-feed-guid",
        "https://site.example/new.xml",
    )
    .unwrap();
    assert_eq!(
        changed,
        vec![s.feed],
        "ADR 0293 item 32: report each draft that now needs its own Review. Fix pipeline::fill_feed_url."
    );
    let after = s.collection.draft(s.feed).unwrap().unwrap();
    let after =
        studio_core::feed::Feed::read(&Document::parse_bytes(&after.draft_xml).unwrap()).unwrap();
    assert_eq!(
        after.remote_items[0].value.feed_url.as_deref(),
        Some("https://site.example/new.xml"),
        "ADR 0293 item 32: fill each matching draft link when the address is verified. Fix pipeline::fill_feed_url."
    );
    assert_eq!(
        after.persons[0].value.feed_url.as_deref(),
        Some("https://site.example/new.xml"),
    );
    assert!(
        s.collection.draft(s.feed).unwrap().is_some(),
        "ADR 0293 item 32: keep each changed draft for its own Review. Do not write it."
    );
}

#[test]
fn a_link_that_loses_its_title_uses_the_named_collection_feed_title() {
    let publisher_xml = FEED.replace(
        "  </channel>",
        "    <podcast:remoteItem feedGuid=\"release-guid\" feedUrl=\"https://music.example/release.xml\" medium=\"music\" title=\"Old Link\" />\n  </channel>",
    );
    let mut s = setup_with(&publisher_xml);
    let release = "<?xml version=\"1.0\"?><rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Release Album</title><podcast:guid>release-guid</podcast:guid><podcast:medium>music</podcast:medium></channel></rss>";
    s.connector
        .write("release.xml", release.as_bytes(), &Expected::Absent)
        .unwrap();
    let release_id = s
        .collection
        .add_feed(
            Some("https://music.example/release.xml"),
            Some((ConnectorId(1), "release.xml")),
        )
        .unwrap();
    pipeline::refresh(&mut s.collection, s.connector.as_ref(), release_id).unwrap();
    let mut draft = pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let draft_xml = String::from_utf8(draft.draft_xml)
        .unwrap()
        .replace(" title=\"Old Link\"", " rel=\"artist\"");
    draft.draft_xml = draft_xml.into_bytes();
    s.collection.save_draft(s.feed, &draft).unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let change = diff
        .fields
        .iter()
        .find(|group| group.name.as_deref() == Some("remote_items"))
        .and_then(|group| group.changes.iter().find(|change| change.path == "rel"))
        .expect("ADR 0246 item 5: fix name_review_links in crates/core/src/pipeline.rs");
    assert_eq!(
        change.entry.as_deref(),
        Some("Release Album"),
        "ADR 0246 item 5: fix name_review_links in crates/core/src/pipeline.rs"
    );
}

#[test]
fn review_names_a_linked_credit_by_its_role_and_not_by_the_feed_title() {
    let mut s = setup_with(&FEED.replace(
        "  </channel>",
        "    <podcast:person role=\"vocalist\" feedGuid=\"person-guid\">Ann</podcast:person>\n  </channel>",
    ));
    let person = "<?xml version=\"1.0\"?><rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Ann Smith</title><podcast:guid>person-guid</podcast:guid><podcast:medium>person</podcast:medium></channel></rss>";
    s.connector
        .write("ann.xml", person.as_bytes(), &Expected::Absent)
        .unwrap();
    let person_feed = s
        .collection
        .add_feed(
            Some("https://music.example/ann.xml"),
            Some((ConnectorId(1), "ann.xml")),
        )
        .unwrap();
    pipeline::refresh(&mut s.collection, s.connector.as_ref(), person_feed).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        let ann = feed
            .persons
            .iter_mut()
            .find(|entry| entry.value.name == "Ann")
            .unwrap();
        ann.value.img = Some("https://music.example/ann.jpg".into());
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let change = diff
        .fields
        .iter()
        .flat_map(|group| &group.changes)
        .find(|change| change.path.ends_with("img"))
        .expect("the credit has a changed picture");
    assert_eq!(change.name.as_deref(), Some("Ann"));
    assert_eq!(change.entry.as_deref(), Some("vocalist"));
}

fn change_live_item(s: &Setup) {
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.live_items[0].value.item.title = Some("Show changed".to_owned());
    })
    .unwrap();
}

#[test]
fn a_changed_live_stream_with_a_different_type_stops_the_write() {
    let mut s = setup_live_item();
    change_live_item(&s);
    let streams = StreamAnswer {
        live: true,
        server_type: Some("audio/mpeg"),
        cause: None,
    };
    let diff = pipeline::diff_checked(
        &s.collection,
        &s.hosts,
        &s.library,
        &streams,
        s.feed,
        Language::En,
    )
    .unwrap();
    assert_eq!(diff.stream_problems.len(), 1);
    assert_eq!(
        diff.stream_problems[0].text,
        "The feed gives AAC, but the stream server sends MP3. Apps cannot play this stream."
    );
    assert_eq!(
        diff.stream_problems[0].server_type.as_deref(),
        Some("audio/mpeg")
    );
    assert_eq!(
        diff.stream_problems[0].server_type_label.as_deref(),
        Some("MP3")
    );

    let error = pipeline::write_draft_signed_checked(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        pipeline::LinkCheck::Check(&ScriptedReader::empty()),
        &streams,
        s.feed,
        &diff.id,
        &[],
        1_800_000_000,
        None,
    )
    .unwrap_err();
    assert_eq!(error.to_string(), diff.stream_problems[0].text);
}

#[test]
fn a_stream_that_is_not_live_warns_but_the_write_completes() {
    let mut s = setup_live_item();
    change_live_item(&s);
    let streams = StreamDown;
    let diff = pipeline::diff_checked(
        &s.collection,
        &s.hosts,
        &s.library,
        &streams,
        s.feed,
        Language::En,
    )
    .unwrap();
    assert_eq!(diff.stream_problems.len(), 1);
    assert_eq!(
        diff.stream_problems[0].text,
        "Studio could not check the stream: The stream server answered with status 404."
    );
    assert_eq!(diff.stream_problems[0].server_type_label, None);
    assert_eq!(diff.stream_problems[0].server_type, None);
    pipeline::write_draft_signed_checked(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        pipeline::LinkCheck::Check(&ScriptedReader::empty()),
        &streams,
        s.feed,
        &diff.id,
        &[],
        1_800_000_000,
        None,
    )
    .unwrap();
}

#[test]
fn aliases_of_one_stream_type_agree_in_the_diff() {
    let feed = FEED
        .replace(
            "  </channel>",
            "    <podcast:liveItem status=\"pending\" start=\"2026-11-12T10:00:00Z\">\n      <title>Show</title>\n      <guid>live-1</guid>\n      <enclosure url=\"https://streams.example/live.mp3\" type=\"audio/mpeg\" length=\"0\" />\n      <podcast:contentLink href=\"https://music.example/show\" />\n    </podcast:liveItem>\n  </channel>",
        );
    let s = setup_with(&feed);
    change_live_item(&s);
    let streams = StreamAnswer {
        live: true,
        server_type: Some("audio/mp3"),
        cause: None,
    };
    let diff = pipeline::diff_checked(
        &s.collection,
        &s.hosts,
        &s.library,
        &streams,
        s.feed,
        Language::En,
    )
    .unwrap();
    assert_eq!(diff.stream_problems.len(), 0);
}

#[test]
fn an_approved_draft_writes_the_file_and_keeps_a_snapshot() {
    let mut s = setup();
    assert_eq!(s.collection.item_guids(s.feed).unwrap(), ["track-1"]);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.title = Some("Album (Deluxe)".into());
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(diff.changed);
    assert!(diff.unified.contains("-    <title>Album</title>"));
    assert!(diff.unified.contains("+    <title>Album (Deluxe)</title>"));

    let version = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert_eq!(
        live(&s),
        FEED.replace("<title>Album</title>", "<title>Album (Deluxe)</title>")
    );
    let row = s.collection.feed(s.feed).unwrap();
    assert_eq!(row.last_version, Some(version));
    assert_eq!(row.title.as_deref(), Some("Album (Deluxe)"));
    assert!(s.collection.draft(s.feed).unwrap().is_none());
    let snapshots = s.collection.snapshots(s.feed).unwrap();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        s.collection.snapshot_xml(s.feed, snapshots[0].id).unwrap(),
        FEED.as_bytes()
    );
}

#[test]
fn a_write_gives_the_rss_image_the_address_of_itunes_image() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.rss_image = Some(RssImage {
            url: Some("https://music.example/logo.png".into()),
            ..RssImage::default()
        });
        f.image = Some("https://music.example/cover.png".into());
    })
    .unwrap();
    // The draft keeps the two addresses, so the editor can show both.
    let (draft, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    assert_eq!(
        draft.rss_image.unwrap().url.as_deref(),
        Some("https://music.example/logo.png")
    );

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(
        diff.unified
            .contains("+      <url>https://music.example/cover.png</url>")
    );
    assert!(!diff.unified.contains("logo.png"));
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    let written = Feed::read(&Document::parse(&live(&s)).unwrap()).unwrap();
    assert_eq!(
        written.rss_image.unwrap().url.as_deref(),
        Some("https://music.example/cover.png")
    );
    assert_eq!(
        written.image.as_deref(),
        Some("https://music.example/cover.png")
    );
}

#[test]
fn a_draft_that_changed_after_the_approval_does_not_write() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("One".into())).unwrap();
    let approved = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed)
        .unwrap()
        .id;
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Two".into())).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &approved,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::DiffNotApproved);
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &DiffId::new("x"),
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::DiffNotApproved);
    assert_eq!(live(&s), FEED);
    assert_eq!(s.collection.snapshots(s.feed).unwrap(), Vec::new());
}

#[test]
fn a_file_that_changed_on_the_host_after_the_draft_started_does_not_write() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let started = s.collection.draft_started_at(s.feed).unwrap();
    assert!(started.is_some());
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Mine".into())).unwrap();
    assert_eq!(
        s.collection.draft_started_at(s.feed).unwrap(),
        started,
        "ADR 0186 item 3: an edit keeps the start time of the draft. Fix: put_draft keeps started_at while the base is the same."
    );
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let theirs = FEED.replace("Track One", "Track One (edited elsewhere)");
    fs::write(s.dir.path().join("album.xml"), &theirs).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Conflict);
    // ADR 0186 items 2 and 3: with no lastBuildDate, the file time of the
    // host is the time of the change.
    let modified = fs::metadata(s.dir.path().join("album.xml"))
        .unwrap()
        .modified()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    assert_eq!(
        error.conflict_times(),
        Some((started, Some(i64::try_from(modified).unwrap())))
    );
    assert_eq!(live(&s), theirs);
    assert_eq!(s.collection.snapshots(s.feed).unwrap(), Vec::new());
    assert!(s.collection.draft(s.feed).unwrap().is_some());
}

#[test]
fn read_again_moves_a_draft_with_no_edits_and_keeps_each_other_draft() {
    let mut s = setup();
    let path = s.dir.path().join("album.xml");
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();

    // A draft with no edits gets the new file (ADR 0007 item 6).
    let outside = FEED.replace("<title>", "<title>Outside ");
    fs::write(&path, &outside).unwrap();
    pipeline::refresh(&mut s.collection, s.connector.as_ref(), s.feed).unwrap();
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(
        draft.draft_xml,
        outside.as_bytes(),
        "ADR 0007 item 6: Read Again moves a draft with no edits to the new file. Fix: call move_unedited_draft in pipeline::refresh."
    );
    assert_eq!(draft.base_xml, outside.as_bytes());
    assert_eq!(
        draft.base_version,
        s.collection.feed(s.feed).unwrap().last_version
    );

    // Review makes a signing plan and no edit, so the draft still moves.
    pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let after_review = FEED.replace("<title>", "<title>Review ");
    fs::write(&path, &after_review).unwrap();
    pipeline::refresh(&mut s.collection, s.connector.as_ref(), s.feed).unwrap();
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(
        draft.draft_xml,
        after_review.as_bytes(),
        "ADR 0007 item 6: a Review is not an edit. Fix: do not count a signing plan in move_unedited_draft."
    );

    // A draft with a move keeps its base.
    s.collection
        .set_draft_feed_move(s.feed, ConnectorId(1), "album.xml", None)
        .unwrap();
    let moved = FEED.replace("<title>", "<title>Moved ");
    fs::write(&path, &moved).unwrap();
    pipeline::refresh(&mut s.collection, s.connector.as_ref(), s.feed).unwrap();
    let kept = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(kept.base_xml, after_review.as_bytes());
    s.collection.remove_draft_feed_move(s.feed).unwrap();

    // A draft with an edit keeps its edit and its base.
    let mut edited = kept;
    edited.draft_xml = FEED.replace("<title>", "<title>Edit ").into_bytes();
    s.collection.save_draft(s.feed, &edited).unwrap();
    fs::write(&path, FEED.replace("<title>", "<title>Later ")).unwrap();
    pipeline::refresh(&mut s.collection, s.connector.as_ref(), s.feed).unwrap();
    assert_eq!(s.collection.draft(s.feed).unwrap().unwrap(), edited);
}

#[test]
fn a_merge_keeps_the_edit_takes_the_outside_change_and_the_write_passes() {
    let mut s = setup();
    let path = s.dir.path().join("album.xml");
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Mine".into())).unwrap();
    let outside = FEED.replace("Track One", "Track One (outside)");
    fs::write(&path, &outside).unwrap();

    let (plan, version, revision) =
        pipeline::merge_plan(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    assert_eq!(plan.conflicts.len(), 0);
    let none = std::collections::BTreeMap::new();
    let merge = |version: &str, revision: &str| {
        pipeline::merge_draft(
            &s.collection,
            s.connector.as_ref(),
            s.feed,
            version,
            revision,
            &none,
        )
    };
    assert_eq!(
        merge("old", &revision).unwrap_err().kind(),
        PipelineErrorKind::Conflict,
        "ADR 0129 item 6: a plan of an earlier file does not apply."
    );
    let before = s.collection.draft(s.feed).unwrap();
    assert_eq!(
        merge(version.as_str(), "old").unwrap_err().kind(),
        PipelineErrorKind::StaleRevision,
        "A plan of an earlier draft does not apply."
    );
    assert_eq!(s.collection.draft(s.feed).unwrap(), before);

    pipeline::merge_draft(
        &s.collection,
        s.connector.as_ref(),
        s.feed,
        version.as_str(),
        &revision,
        &none,
    )
    .unwrap();
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(
        draft.base_xml,
        outside.as_bytes(),
        "ADR 0129 item 3: the hosted file becomes the base."
    );
    let text = String::from_utf8(draft.draft_xml).unwrap();
    assert!(
        text.contains("<title>Mine</title>"),
        "ADR 0129 item 1: an edit stays.\n{text}"
    );
    assert!(
        text.contains("Track One (outside)"),
        "ADR 0129 item 1: the outside change comes in.\n{text}"
    );

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert!(live(&s).contains("<title>Mine</title>"));
    assert!(live(&s).contains("Track One (outside)"));
}

#[test]
fn taking_an_outside_change_handles_each_start_case() {
    let mut s = setup();
    assert_eq!(
        pipeline::take_outside_change(&mut s.collection, s.connector.as_ref(), s.feed)
            .unwrap()
            .0,
        pipeline::OutsideTake::Same,
        "ADR 0288 item 1: an unchanged file gives same. Fix: compare the hosted version with the recorded version."
    );

    let path = s.dir.path().join("album.xml");
    let outside = FEED.replace("<title>Album</title>", "<title>Outside</title>");
    fs::write(&path, &outside).unwrap();
    assert_eq!(
        pipeline::take_outside_change(&mut s.collection, s.connector.as_ref(), s.feed)
            .unwrap()
            .0,
        pipeline::OutsideTake::Taken,
        "ADR 0288 item 2: a feed with no draft takes the file. Fix: call refresh."
    );
    assert!(
        s.collection.feed(s.feed).unwrap().last_version.is_some(),
        "ADR 0288 item 2: the taken file version is recorded. Fix: refresh the collection state."
    );

    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Mine".into());
    })
    .unwrap();
    let outside = outside.replace("Track One", "Track One outside");
    fs::write(&path, &outside).unwrap();
    assert_eq!(
        pipeline::take_outside_change(&mut s.collection, s.connector.as_ref(), s.feed)
            .unwrap()
            .0,
        pipeline::OutsideTake::Merged,
        "ADR 0288 item 3: non-conflicting edits merge at the start. Fix: apply the merge and refresh the feed."
    );
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(
        draft.base_xml,
        outside.as_bytes(),
        "ADR 0288 item 3: the hosted file becomes the base. Fix: save the hosted version as the draft base."
    );
    assert!(
        String::from_utf8(draft.draft_xml.clone())
            .unwrap()
            .contains("Track One outside"),
        "ADR 0288 item 3: the hosted edit enters the draft. Fix: apply the merge."
    );
    assert!(
        String::from_utf8(draft.draft_xml.clone())
            .unwrap()
            .contains("<title>Mine</title>"),
        "ADR 0288 item 3: the edit of the user stays. Fix: apply the merge with the draft side of each edit."
    );

    let changed = outside.replace("<title>Outside</title>", "<title>Theirs</title>");
    fs::write(&path, changed).unwrap();
    let before = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(
        pipeline::take_outside_change(&mut s.collection, s.connector.as_ref(), s.feed)
            .unwrap()
            .0,
        pipeline::OutsideTake::Choose,
        "ADR 0288 item 4: a conflict waits for a choice. Fix: leave the draft unchanged and give choose."
    );
    assert_eq!(
        s.collection.draft(s.feed).unwrap().unwrap(),
        before,
        "ADR 0288 item 4: a conflict changes nothing. Fix: do not save the read or the draft."
    );
}

#[test]
fn the_start_step_takes_a_changed_title_and_duration() {
    let mut s = setup();
    let path = s.dir.path().join("album.xml");
    let outside = FEED
        .replace(
            "<rss version=\"2.0\"",
            "<rss version=\"2.0\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"",
        )
        .replace("<title>Album</title>", "<title>Outside</title>")
        .replace(
            "<guid>track-1</guid>",
            "<guid>track-1</guid><itunes:duration>12:34</itunes:duration>",
        )
        .replace("</channel>", "<generator>Wavlake</generator></channel>");
    fs::write(&path, &outside).unwrap();

    assert_eq!(
        pipeline::take_outside_change(&mut s.collection, s.connector.as_ref(), s.feed)
            .unwrap()
            .0,
        pipeline::OutsideTake::Taken,
        "ADR 0315 item 7: keep the start-step result."
    );
}

#[test]
fn the_start_step_merges_a_changed_duration() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Mine".into());
    })
    .unwrap();
    let outside = FEED
        .replace(
            "<rss version=\"2.0\"",
            "<rss version=\"2.0\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"",
        )
        .replace(
            "<guid>track-1</guid>",
            "<guid>track-1</guid><itunes:duration>12:34</itunes:duration>",
        )
        .replace("</channel>", "<generator>Wavlake</generator></channel>");
    fs::write(s.dir.path().join("album.xml"), &outside).unwrap();

    assert_eq!(
        pipeline::take_outside_change(&mut s.collection, s.connector.as_ref(), s.feed)
            .unwrap()
            .0,
        pipeline::OutsideTake::Merged,
        "ADR 0315 item 7: keep the start-step result."
    );
}

#[test]
fn the_start_step_takes_a_changed_title() {
    let mut s = setup();
    let outside = FEED.replace("<title>Album</title>", "<title>Outside</title>");
    fs::write(s.dir.path().join("album.xml"), &outside).unwrap();

    assert_eq!(
        pipeline::take_outside_change(&mut s.collection, s.connector.as_ref(), s.feed)
            .unwrap()
            .0,
        pipeline::OutsideTake::Taken,
        "ADR 0315 item 7: keep the start-step result."
    );
}

#[test]
fn the_start_merge_keeps_a_feed_move() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    s.collection
        .set_draft_feed_move(s.feed, ConnectorId(1), "new-album.xml", None)
        .unwrap();
    let outside = FEED.replace("Track One", "Track One outside");
    fs::write(s.dir.path().join("album.xml"), &outside).unwrap();
    assert_eq!(
        pipeline::take_outside_change(&mut s.collection, s.connector.as_ref(), s.feed)
            .unwrap()
            .0,
        pipeline::OutsideTake::Merged,
        "ADR 0288 item 3 and ADR 0129 item 7: a feed move stays through a merge. Fix: keep move state when saving the merged draft."
    );
    assert!(
        s.collection.draft_feed_move(s.feed).unwrap().is_some(),
        "ADR 0129 item 7: the feed move stays. Fix: do not clear the move when applying the merge."
    );
}

#[test]
fn a_merge_with_a_field_that_both_sides_changed_needs_a_choice() {
    let s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Mine".into())).unwrap();
    let before = s.collection.draft(s.feed).unwrap().unwrap();
    let title = Feed::read(&Document::parse(FEED).unwrap())
        .unwrap()
        .title
        .unwrap();
    fs::write(
        s.dir.path().join("album.xml"),
        FEED.replace(&format!("<title>{title}</title>"), "<title>Theirs</title>"),
    )
    .unwrap();
    let (plan, version, revision) =
        pipeline::merge_plan(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    assert_eq!(plan.conflicts.len(), 1);
    assert_eq!(plan.conflicts[0].id, "title");
    let error = pipeline::merge_draft(
        &s.collection,
        s.connector.as_ref(),
        s.feed,
        version.as_str(),
        &revision,
        &std::collections::BTreeMap::new(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::InvalidModel);
    assert_eq!(
        s.collection.draft(s.feed).unwrap().unwrap(),
        before,
        "ADR 0129 item 5: a refused merge changes nothing."
    );
    let choices =
        std::collections::BTreeMap::from([("title".to_owned(), studio_core::merge::Side::Hosted)]);
    let row = pipeline::merge_draft(
        &s.collection,
        s.connector.as_ref(),
        s.feed,
        version.as_str(),
        &revision,
        &choices,
    )
    .unwrap();
    assert!(
        String::from_utf8(row.draft_xml)
            .unwrap()
            .contains("<title>Theirs</title>")
    );
}

#[test]
fn a_correction_encodes_only_the_addresses_of_releases_and_only_on_request() {
    let spaced = FEED.replace(
        "</channel>",
        "<podcast:remoteItem feedGuid=\"g1\" feedUrl=\"https://a.example/b c/d e.xml\" medium=\"music\"/><podcast:remoteItem feedGuid=\"g2\" feedUrl=\"https://a.example/p q.xml\" medium=\"publisher\"/></channel>",
    );
    let s = setup_with(&spaced);
    let row = pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    assert_eq!(
        row.draft_xml,
        spaced.as_bytes(),
        "ADR 0023 item 9: Studio makes no change without the button."
    );
    let current = pipeline::draft_model(&s.collection, s.feed).unwrap().1;
    let row = pipeline::encode_link_spaces(&s.collection, s.feed, &current).unwrap();
    let text = String::from_utf8(row.draft_xml).unwrap();
    assert!(
        text.contains("https://a.example/b%20c/d%20e.xml"),
        "ADR 0023 item 9: each space of a release address is encoded.\n{text}"
    );
    assert!(
        text.contains("https://a.example/p q.xml"),
        "A link that the notice does not count does not change.\n{text}"
    );
    let again = pipeline::draft_model(&s.collection, s.feed).unwrap().1;
    let error = pipeline::encode_link_spaces(&s.collection, s.feed, &again).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::InvalidOperation);
}

#[test]
fn a_rollback_is_a_draft_from_a_snapshot_with_its_own_diff() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.items.clear()).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert!(!live(&s).contains("track-1"));
    assert_eq!(
        s.collection.item_guids(s.feed).unwrap(),
        Vec::<String>::new()
    );

    let snapshot = s.collection.snapshots(s.feed).unwrap()[0].id;
    pipeline::draft_from_snapshot(&s.collection, s.connector.as_ref(), s.feed, snapshot).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(diff.unified.contains("+      <guid>track-1</guid>"));
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert_eq!(live(&s), FEED);
    assert_eq!(s.collection.item_guids(s.feed).unwrap(), ["track-1"]);
    assert_eq!(s.collection.snapshots(s.feed).unwrap().len(), 2);
}

#[test]
fn a_feed_without_a_connector_is_read_only() {
    let mut s = setup();
    let read_only = s
        .collection
        .add_feed(Some("https://elsewhere.example/feed.xml"), None)
        .unwrap();
    let error = pipeline::start_draft(&s.collection, s.connector.as_ref(), read_only).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::ReadOnly);
}

/// A connector and a collection with no feed yet, for the new-feed tests
/// (ADR 0032 items 6 to 9).
fn new_setup() -> (
    tempfile::TempDir,
    Collection,
    Box<dyn Connector>,
    ConnectorId,
    Hosts,
    Library,
) {
    let dir = tempfile::tempdir().unwrap();
    let folder = LocalFolder::new(dir.path(), Some("https://music.example".into()));
    let collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
    let connector_id = collection
        .add_connector(LocalFolder::KIND, "Home folder", &folder.config(), None)
        .unwrap();
    collection
        .set_host_layout_value(
            connector_id,
            r#"{"kind":"found","media":"{artist}/{release}","feed_inside":false}"#,
            true,
        )
        .unwrap();
    let connector = connector::from_row(
        &collection.connector(connector_id).unwrap(),
        None,
        &studio_core::net::NetPolicy::Open,
    )
    .unwrap();
    let mut hosts = Hosts::new();
    hosts.insert(connector_id, Box::new(folder));
    let library = Library::open(dir.path().join("library")).unwrap();
    (dir, collection, connector, connector_id, hosts, library)
}

#[test]
fn a_new_publisher_feed_has_the_publisher_medium_in_its_draft_and_row() {
    let (_dir, mut collection, connector, connector_id, _hosts, _library) = new_setup();
    let id = pipeline::new_feed(
        &mut collection,
        connector.as_ref(),
        connector_id,
        "label.xml",
        "New Label",
        "New Label",
        "publisher",
    )
    .unwrap();
    let (model, _revision) = pipeline::draft_model(&collection, id).unwrap();
    assert_eq!(model.medium.as_deref(), Some("publisher"));
    assert_eq!(
        collection.feed(id).unwrap().medium.as_deref(),
        Some("publisher")
    );
}

#[test]
fn a_second_new_feed_with_the_path_of_an_unwritten_feed_is_refused() {
    let (_dir, mut collection, connector, connector_id, _hosts, _library) = new_setup();
    let make = |collection: &mut Collection| {
        pipeline::new_feed(
            collection,
            connector.as_ref(),
            connector_id,
            "sink-or-swim-ep.xml",
            "Sink or Swim (EP)",
            "Sara Jade",
            "music",
        )
    };
    make(&mut collection).unwrap();
    let error = make(&mut collection).unwrap_err();
    assert_eq!(
        error.kind(),
        studio_core::pipeline::PipelineErrorKind::FileExists,
        "Finding 62: a feed of the file host has the path already, and its first write puts its file there. Fix the path check of new_feed_with."
    );
}

#[test]
fn a_new_feed_makes_a_draft_with_no_hosted_file() {
    let (dir, mut collection, connector, connector_id, _hosts, _library) = new_setup();
    let id = pipeline::new_feed(
        &mut collection,
        connector.as_ref(),
        connector_id,
        "my-album.xml",
        "New Album",
        "New Artist",
        "music",
    )
    .unwrap();
    // The folder has no file before the write.
    assert!(!dir.path().join("my-album.xml").exists());

    let (model, _revision) = pipeline::draft_model(&collection, id).unwrap();
    assert_eq!(model.title.as_deref(), Some("New Album"));
    assert_eq!(model.author.as_deref(), Some("New Artist"));
    assert_eq!(
        model.podcast_guid.as_deref(),
        Some(podcast_guid_for_url("https://music.example/my-album.xml").as_str())
    );
    assert_eq!(model.medium.as_deref(), Some("music"));
    assert_eq!(model.language.as_deref(), Some("en"));

    let row = collection.feed(id).unwrap();
    assert_eq!(
        row.public_url.as_deref(),
        Some("https://music.example/my-album.xml")
    );
    assert_eq!(row.connector_id, Some(connector_id));
    assert_eq!(row.path.as_deref(), Some("my-album.xml"));

    // On 2026-10-23 the review of task 017 found a new file on one line.
    // A later diff then showed the full file for each edit. The file has
    // the XML declaration, and each channel element is on its own line.
    let draft = collection.draft(id).unwrap().unwrap();
    let xml = String::from_utf8(draft.draft_xml).unwrap();
    assert!(
        xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"),
        "{xml}"
    );
    assert!(
        xml.contains("\n    <channel>\n        <title>New Album</title>\n"),
        "{xml}"
    );
}

#[test]
fn a_copy_replaces_op3_and_leaves_out_source_host_values() {
    let source = format!(
        "<rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Source</title><link>https://www.wavlake.com/artist</link><podcast:guid>{OP3_GUID}</podcast:guid><item><title>One</title><enclosure url=\"https://op3.dev/e,pg={OP3_GUID}/one.mp3\"/><podcast:value><podcast:valueRecipient name=\"Wavlake\" type=\"node\" address=\"03ae\" customKey=\"16180339\" customValue=\"one\" split=\"100\"/><podcast:valueRecipient name=\"Artist\" type=\"node\" address=\"02bb\" customKey=\"artist\" customValue=\"same\" split=\"20\"/></podcast:value></item><item><title>Two</title><enclosure url=\"https://op3.dev/e,pg={OP3_GUID}/two.mp3\"/><podcast:value><podcast:valueRecipient name=\"Wavlake\" type=\"node\" address=\"03ae\" customKey=\"16180339\" customValue=\"two\" split=\"100\"/><podcast:valueRecipient name=\"Artist\" type=\"node\" address=\"02bb\" customKey=\"artist\" customValue=\"same\" split=\"20\"/></podcast:value></item></channel></rss>"
    );
    let doc = Document::parse(&source).unwrap();
    let source_feed = Feed::read(&doc).unwrap();
    let values = pipeline::source_host_values(
        &source_feed,
        "https://www.wavlake.com/feed.xml",
        Language::En,
    );
    assert_eq!(
        values.len(),
        2,
        "ADR 0291 item 7: find the website and the per-track Wavlake recipient; fix source_host_values."
    );
    assert_eq!(
        values[0].id, "website",
        "ADR 0291 item 7: identify the source website; fix source_host_values."
    );
    assert_eq!(
        values[1].track_count, 2,
        "ADR 0291 item 7: count tracks for the source recipient; fix source_host_values."
    );
    assert_eq!(
        values[1].text, "Wavlake",
        "ADR 0291 item 9: name the recipient by its name; fix source_host_values."
    );
    let one_track = Feed::read(
        &Document::parse(
            &source
                .replacen("<item><title>Two</title>", "<skip><title>Two</title>", 1)
                .replace(
                    "</podcast:value></item></channel>",
                    "</podcast:value></skip></channel>",
                ),
        )
        .unwrap(),
    )
    .unwrap();
    assert!(
        pipeline::source_host_values(&one_track, "https://www.wavlake.com/feed.xml", Language::En)
            .iter()
            .all(|value| value.id == "website"),
        "ADR 0291 item 7: one track cannot show a different customValue in each track; fix source_host_values."
    );
    assert!(
        !values.iter().any(|value| value.text.contains("02bb")),
        "ADR 0291 item 7: keep an account with one customValue per track outside the source group; fix source_host_values."
    );

    let (_dir, collection, connector, connector_id, _hosts, _library) = new_setup();
    let first = pipeline::FirstValues {
        copy: Some(source_feed),
        leave_out: vec!["website".to_owned(), values[1].id.clone()],
        ..pipeline::FirstValues::default()
    };
    let id = pipeline::new_feed_with(
        &collection,
        connector.as_ref(),
        connector_id,
        "copied.xml",
        "Copy",
        "Artist",
        "music",
        &first,
    )
    .unwrap();
    let (copy, _) = pipeline::draft_model(&collection, id).unwrap();
    let new_guid = copy.podcast_guid.as_deref().unwrap();
    for item in &copy.items {
        let url = item
            .value
            .enclosure
            .as_ref()
            .and_then(|enclosure| enclosure.url.as_deref())
            .unwrap();
        assert!(
            url.contains(&format!("pg={new_guid}/")),
            "ADR 0291 item 8: replace the source GUID in each OP3 prefix; fix new_feed_with."
        );
        assert!(
            !url.contains(OP3_GUID),
            "ADR 0291 item 8: do not keep the source GUID in an OP3 prefix; fix new_feed_with."
        );
        let recipients = &item.value.values[0].value.recipients;
        assert_eq!(
            recipients.len(),
            1,
            "ADR 0291 item 10: leave out only the selected recipient and keep other recipients; fix new_feed_with."
        );
        assert_eq!(
            recipients[0].value.address.as_deref(),
            Some("02bb"),
            "ADR 0291 item 10: preserve the split and recipient that the user keeps; fix new_feed_with."
        );
    }
    assert_eq!(
        copy.link, None,
        "ADR 0291 item 10: leave out the selected website; fix new_feed_with."
    );
}

#[test]
fn a_copy_leaves_out_the_fee_of_the_source_host() {
    let recipients = r#"<podcast:valueRecipient name="Wavlake" type="lnaddress" address="wavlake@wavlake.com" split="1"/>
        <podcast:valueRecipient name="Artist" type="lnaddress" address="artist@strike.me" split="8"/>
        <podcast:valueRecipient type="lnaddress" address="fee@com" split="1"/>"#;
    let xml = format!(
        r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Source</title>
        <podcast:value>{recipients}</podcast:value>
        <item><title>One</title><podcast:value>{recipients}</podcast:value></item>
        <item><title>Two</title><podcast:value>{recipients}</podcast:value></item>
        </channel></rss>"#
    );
    let feed = Feed::read(&Document::parse(&xml).unwrap()).unwrap();
    let values =
        pipeline::source_host_values(&feed, "https://feeds.wavlake.com/feed.xml", Language::En);
    assert_eq!(values.len(), 1, "ADR 0346: find only the source fee.");
    assert!(values[0].fee);
    assert_eq!(
        values[0].text,
        "Wavlake · 10.0\u{a0}% · wavlake@wavlake.com"
    );
    assert_eq!(values[0].track_count, 2);
    assert_eq!(pipeline::other_recipient_count(&feed, &values), 6);
    for host in ["wavlake.com", "FEEDS.WAVLAKE.COM"] {
        assert_eq!(
            pipeline::source_host_values(&feed, &format!("https://{host}/feed.xml"), Language::En)
                .len(),
            1
        );
    }
    for host in ["notwavlake.com", "wavlake.com.example", "strike.example"] {
        assert_eq!(
            pipeline::source_host_values(&feed, &format!("https://{host}/feed.xml"), Language::En),
            vec![]
        );
    }
    let (_dir, collection, connector, connector_id, _hosts, _library) = new_setup();
    for leave_out in [vec![values[0].id.clone()], vec![]] {
        let excluded = !leave_out.is_empty();
        let first = pipeline::FirstValues {
            copy: Some(feed.clone()),
            leave_out,
            ..pipeline::FirstValues::default()
        };
        let id = pipeline::new_feed_with(
            &collection,
            connector.as_ref(),
            connector_id,
            if excluded {
                "without-fee.xml"
            } else {
                "with-fee.xml"
            },
            "Copy",
            "Artist",
            "music",
            &first,
        )
        .unwrap();
        let (copy, _) = pipeline::draft_model(&collection, id).unwrap();
        for block in copy
            .values
            .iter()
            .chain(copy.items.iter().flat_map(|item| &item.value.values))
        {
            let recipients = &block.value.recipients;
            assert_eq!(recipients.len(), if excluded { 2 } else { 3 });
            assert!(
                recipients
                    .iter()
                    .any(|recipient| recipient.value.address.as_deref()
                        == Some("artist@strike.me")
                        && recipient.value.split.as_deref() == Some("8"))
            );
        }
    }
}

#[test]
fn a_source_fee_that_matches_both_rules_shows_once() {
    let xml = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Source</title>
        <item><podcast:value><podcast:valueRecipient name="Wavlake" type="node" address="wavlake@wavlake.com" customKey="key" customValue="one" split="10"/><podcast:valueRecipient name="Artist" type="node" address="02bb" split="90"/></podcast:value></item>
        <item><podcast:value><podcast:valueRecipient name="Wavlake" type="node" address="wavlake@wavlake.com" customKey="key" customValue="two" split="10"/><podcast:valueRecipient name="Artist" type="node" address="02bb" split="90"/></podcast:value></item>
        </channel></rss>"#;
    let feed = Feed::read(&Document::parse(xml).unwrap()).unwrap();
    let values =
        pipeline::source_host_values(&feed, "https://feeds.wavlake.com/feed.xml", Language::En);
    assert_eq!(values.len(), 1, "ADR 0346: show each fee once.");
    assert!(values[0].fee);
    assert_eq!(
        values[0].text,
        "Wavlake · 10.0\u{a0}% · wavlake@wavlake.com"
    );
}

/// The configuration of a bucket with no base address. The bucket is on the
/// fake server, so no test sends a request to the network.
fn bucket_config(server: &FakeS3) -> S3Config {
    S3Config {
        endpoint: server.url(),
        region: "us-east-1".to_owned(),
        bucket: "bk".to_owned(),
        url_style: S3UrlStyle::Path,
        prefix: String::new(),
        base_url: None,
    }
}

/// Open the bucket of `bucket_config`.
fn open_bucket(server: &FakeS3) -> S3Bucket {
    S3Bucket::new(
        bucket_config(server),
        S3Credentials::new("AKIDEXAMPLE", "secret"),
    )
    .unwrap()
}

#[test]
fn a_new_feed_on_a_bucket_with_no_public_address_gets_a_placeholder_guid() {
    let server = FakeS3::start("bk");
    let dir = tempfile::tempdir().unwrap();
    let mut collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
    let config = serde_json::to_string(&bucket_config(&server)).unwrap();
    let connector_id = collection
        .add_connector(S3Bucket::KIND, "Bucket", &config, None)
        .unwrap();
    let id = pipeline::new_feed(
        &mut collection,
        &open_bucket(&server),
        connector_id,
        "my-album.xml",
        "New Album",
        "New Artist",
        "music",
    )
    .unwrap();
    assert_eq!(collection.feed(id).unwrap().public_url, None);
    let (feed, _) = pipeline::draft_model(&collection, id).unwrap();
    let guid = feed.podcast_guid.unwrap_or_default();
    assert!(
        pipeline::has_placeholder_guid(&guid),
        "ADR 0122 item 5: the feed has a placeholder GUID, got {guid}"
    );
}

#[test]
fn a_new_feed_at_a_path_with_a_file_gives_an_error() {
    let (dir, mut collection, connector, connector_id, _hosts, _library) = new_setup();
    fs::write(dir.path().join("taken.xml"), b"<rss/>").unwrap();
    let error = pipeline::new_feed(
        &mut collection,
        connector.as_ref(),
        connector_id,
        "taken.xml",
        "New Album",
        "New Artist",
        "music",
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::FileExists);
}

#[test]
fn the_diff_of_a_new_feed_adds_the_full_file_and_the_write_puts_it() {
    let (dir, mut collection, connector, connector_id, hosts, library) = new_setup();
    let id = pipeline::new_feed(
        &mut collection,
        connector.as_ref(),
        connector_id,
        "my-album.xml",
        "New Album",
        "New Artist",
        "music",
    )
    .unwrap();
    let diff = pipeline::diff(&collection, &hosts, &library, id).unwrap();
    assert!(diff.changed);
    // The live file is absent, so the diff adds the full file and removes
    // nothing.
    assert!(diff.unified.contains("+<rss"));
    assert!(!diff.unified.contains("\n-<"));

    let version = pipeline::write_draft(
        &mut collection,
        &hosts,
        &library,
        &PassAll,
        &ScriptedReader::empty(),
        id,
        &diff.id,
    )
    .unwrap();
    let bytes = fs::read(dir.path().join("my-album.xml")).unwrap();
    let read_feed = Feed::read(&Document::parse_bytes(&bytes).unwrap()).unwrap();
    assert_eq!(read_feed.title.as_deref(), Some("New Album"));
    assert_eq!(read_feed.author.as_deref(), Some("New Artist"));
    let row = collection.feed(id).unwrap();
    assert_eq!(row.last_version, Some(version));
    assert!(collection.draft(id).unwrap().is_none());
}

#[test]
fn a_file_put_by_another_tool_before_the_write_of_a_new_feed_gives_a_conflict() {
    let (dir, mut collection, connector, connector_id, hosts, library) = new_setup();
    let id = pipeline::new_feed(
        &mut collection,
        connector.as_ref(),
        connector_id,
        "my-album.xml",
        "New Album",
        "New Artist",
        "music",
    )
    .unwrap();
    let diff = pipeline::diff(&collection, &hosts, &library, id).unwrap();
    // A different tool puts a file at the path before Studio writes it.
    fs::write(
        dir.path().join("my-album.xml"),
        b"<rss><channel><title>Other</title></channel></rss>",
    )
    .unwrap();
    let error = pipeline::write_draft(
        &mut collection,
        &hosts,
        &library,
        &PassAll,
        &ScriptedReader::empty(),
        id,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Conflict);
    assert!(collection.draft(id).unwrap().is_some());
}

#[test]
fn release_path_gives_the_file_next_to_the_feed_file_with_no_extension() {
    assert_eq!(
        pipeline::release_path("album/my-album.xml", "01 A.mp3"),
        "album/my-album/01 A.mp3"
    );
    assert_eq!(
        pipeline::release_path("my-album.xml", "a.mp3"),
        "my-album/a.mp3"
    );
}

#[test]
fn host_file_matches_gives_absent_same_and_different() {
    let dir = tempfile::tempdir().unwrap();
    let folder = LocalFolder::new(dir.path(), Some("https://music.example".into()));
    let local_dir = tempfile::tempdir().unwrap();
    let local = local_dir.path().join("a.mp3");
    fs::write(&local, b"music").unwrap();

    assert_eq!(
        pipeline::host_file_matches(&folder, "album/a.mp3", &local).unwrap(),
        pipeline::HostFile::Absent
    );

    folder
        .write("album/a.mp3", b"music", &Expected::Absent)
        .unwrap();
    assert_eq!(
        pipeline::host_file_matches(&folder, "album/a.mp3", &local).unwrap(),
        pipeline::HostFile::Same
    );

    fs::write(&local, b"different").unwrap();
    assert_eq!(
        pipeline::host_file_matches(&folder, "album/a.mp3", &local).unwrap(),
        pipeline::HostFile::Different
    );
}

// Task 021e removes the pending-file store and the `draft_files` table:
// the import route already writes directly into the release folder
// (task 021d), and `migrate::into_library` moves each pending file of a
// collection from before the library. The tests of that move are in
// `studio_core::migrate`.

// ---- The import into the library, and host operations (ADR 0036) ----

/// Import a file into the release folder of the feed of `s`. The caller
/// gives the feed a release folder first.
fn import_file(s: &Setup, name: &str, bytes: &[u8]) -> pipeline::ImportedFile {
    let source_dir = tempfile::tempdir().unwrap();
    let source = source_dir.path().join("source");
    fs::write(&source, bytes).unwrap();
    pipeline::import_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        name,
        "audio/mpeg",
        None,
    )
    .unwrap()
}

/// Give the draft of `s` an item whose enclosure is at the current
/// planned address of a library file, so the draft refers to it
/// (ADR 0036 item 10). Gives the planned path.
fn reference_planned(s: &Setup, file_id: LibraryFileId) -> inventory::PlannedPath {
    let feed_row = s.collection.feed(s.feed).unwrap();
    let file = s.collection.library_file(file_id).unwrap();
    let planned = inventory::planned_path(&s.collection, &s.hosts, &feed_row, &file).unwrap();
    let url = planned.url.clone().unwrap();
    let item = Item {
        title: Some(file.path.clone()),
        enclosure: Some(Enclosure {
            url: Some(url),
            length: Some(file.size.to_string()),
            media_type: Some(file.media_type.clone()),
        }),
        ..Item::default()
    };
    pipeline::edit_draft(&s.collection, s.feed, move |f| {
        f.items.push(Entry::new(item));
    })
    .unwrap();
    planned
}

#[test]
fn an_import_puts_the_file_in_the_release_folder_and_repeats_on_the_same_row() {
    let s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();

    let source_dir = tempfile::tempdir().unwrap();
    let source = source_dir.path().join("01.mp3");
    fs::write(&source, b"one").unwrap();
    let imported = pipeline::import_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        "01.mp3",
        "audio/mpeg",
        None,
    )
    .unwrap();
    assert_eq!(
        imported.planned.url.as_deref(),
        Some("https://music.example/album/01.mp3")
    );
    assert!(!source.exists(), "the import moves the source file");
    assert_eq!(fs::read(s.library.path("album", "01.mp3")).unwrap(), b"one");
    let file = s.collection.library_file(imported.library_file_id).unwrap();
    assert_eq!(file.size, 3);
    assert!(file.local);

    // An import of the same bytes at the same name again gives the same
    // row, with no second copy (ADR 0036 item 5).
    let source_2 = source_dir.path().join("01-again.mp3");
    fs::write(&source_2, b"one").unwrap();
    let imported_again = pipeline::import_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source_2,
        "01.mp3",
        "audio/mpeg",
        None,
    )
    .unwrap();
    assert_eq!(imported_again.library_file_id, imported.library_file_id);
    assert_eq!(s.collection.library_files(s.feed).unwrap().len(), 1);
}

#[test]
fn an_import_without_a_release_folder_gives_no_folder() {
    let s = setup();
    let source_dir = tempfile::tempdir().unwrap();
    let source = source_dir.path().join("01.mp3");
    fs::write(&source, b"one").unwrap();
    let error = pipeline::import_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        "01.mp3",
        "audio/mpeg",
        None,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::NoFolder);
}

#[test]
fn an_import_of_a_different_file_at_a_name_in_use_gives_file_exists() {
    let s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    import_file(&s, "01.mp3", b"one");

    let source_dir = tempfile::tempdir().unwrap();
    let second = source_dir.path().join("b.mp3");
    fs::write(&second, b"a different recording").unwrap();
    let error = pipeline::import_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &second,
        "01.mp3",
        "audio/mpeg",
        None,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::FileExists);
    assert!(second.exists(), "a refused import does not move the source");
}

#[test]
fn a_draft_that_refers_to_an_imported_file_gives_one_upload_until_it_is_on_the_host() {
    let s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();

    let imported = import_file(&s, "01.mp3", b"one");
    let planned = reference_planned(&s, imported.library_file_id);
    assert_eq!(planned, imported.planned);

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 1);
    let upload = &diff.operations[0];
    assert_eq!(upload.kind, OperationKind::Upload);
    assert_eq!(upload.library_file_id, Some(imported.library_file_id.0));
    assert_eq!(upload.path, planned.path);
    assert_eq!(upload.url, planned.url);
    assert_eq!(upload.size, 3);
    assert_eq!(
        diff.files,
        [DiffFile {
            path: "01.mp3".to_owned(),
            size: 3,
            media_type: "audio/mpeg".to_owned(),
        }]
    );

    // The file goes on the host with the same bytes, and a scan records
    // it. The diff then gives no upload (ADR 0036 item 10).
    s.connector
        .write(&planned.path, b"one", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, planned.connector_id).unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations, Vec::new());
    assert_eq!(diff.files, Vec::new());
}

#[test]
fn imported_transcript_is_in_the_diff_and_written_to_the_host() {
    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let source = s.dir.path().join("lyrics.txt");
    let bytes = b"These are the lyrics.";
    fs::write(&source, bytes).unwrap();
    let imported = pipeline::import_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        "lyrics.txt",
        "text/plain",
        None,
    )
    .unwrap();
    let address = imported.planned.url.clone().unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0]
            .value
            .transcripts
            .push(Entry::new(studio_core::feed::Transcript {
                url: Some(address.clone()),
                media_type: Some("text/plain".to_owned()),
                ..Default::default()
            }));
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(
        diff.operations
            .iter()
            .any(|op| op.kind == OperationKind::Upload
                && op.library_file_id == Some(imported.library_file_id.0))
    );
    assert!(diff.files.iter().any(|file| file.path == "lyrics.txt"));
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    let hosted = fs::read(s.dir.path().join(&imported.planned.path)).unwrap();
    assert_eq!(sha2::Sha256::digest(&hosted), sha2::Sha256::digest(bytes));
    let xml = s.connector.read("album.xml").unwrap().unwrap();
    let feed = Feed::read(&Document::parse_bytes(&xml.bytes).unwrap()).unwrap();
    assert_eq!(
        feed.items[0].value.transcripts[0].value.url.as_deref(),
        Some(address.as_str())
    );
}

/// A write meets a file at the planned path that the inventory has no
/// record of, for example the copy from before of a return to an earlier
/// host. A file with the SHA-256 of the library file is the file of the
/// upload (ADR 0034 item 2).
#[test]
fn an_upload_uses_a_file_with_the_same_bytes_that_the_inventory_does_not_know() {
    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let imported = import_file(&s, "01.mp3", b"one");
    let planned = reference_planned(&s, imported.library_file_id);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 1);

    s.connector
        .write(&planned.path, b"one", &Expected::Absent)
        .unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .expect(
        "ADR 0034 item 2: a file with the SHA-256 of the library file is the file of the upload. \
         Fix: compare the SHA-256 in put_uploads_and_copies before FileExists.",
    );
    let library_sha = s
        .collection
        .library_file(imported.library_file_id)
        .unwrap()
        .sha256;
    let row = s
        .collection
        .host_file(planned.connector_id, &planned.path)
        .unwrap()
        .unwrap();
    assert!(library_sha.is_some());
    assert_eq!(row.sha256, library_sha);
}

/// A different file at the planned path stops the write, and the file
/// does not change (ADR 0034 item 3).
#[test]
fn an_upload_does_not_replace_a_different_file_that_the_inventory_does_not_know() {
    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let imported = import_file(&s, "01.mp3", b"one");
    let planned = reference_planned(&s, imported.library_file_id);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();

    s.connector
        .write(&planned.path, b"two", &Expected::Absent)
        .unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::FileExists);
    assert_eq!(
        s.connector.read(&planned.path).unwrap().unwrap().bytes,
        b"two"
    );
}

/// A draft that refers to a copy of a library file on a different host
/// uses that copy. The file needs no upload to its own host
/// (ADR 0036 item 10).
#[test]
fn a_draft_that_refers_to_a_copy_gives_no_upload() {
    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();

    // A second host already has the bytes of the track, at a path that
    // is not where Studio plans to put the library file.
    let second_dir = tempfile::tempdir().unwrap();
    let second_folder = LocalFolder::new(second_dir.path(), Some("https://second.example".into()));
    second_folder
        .write("legacy/01.mp3", b"one", &Expected::Absent)
        .unwrap();
    let second_id = s
        .collection
        .add_connector(LocalFolder::KIND, "Second", &second_folder.config(), None)
        .unwrap();
    s.hosts.insert(second_id, Box::new(second_folder));
    inventory::scan(&s.collection, &s.hosts, second_id).unwrap();

    let imported = import_file(&s, "01.mp3", b"one");
    let copy_url = s.hosts.get(second_id).unwrap().public_url("legacy/01.mp3");
    let item = Item {
        title: Some("01.mp3".to_owned()),
        enclosure: Some(Enclosure {
            url: copy_url,
            length: Some("3".to_owned()),
            media_type: Some("audio/mpeg".to_owned()),
        }),
        ..Item::default()
    };
    pipeline::edit_draft(&s.collection, s.feed, move |f| {
        f.items.push(Entry::new(item));
    })
    .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(diff.operations.is_empty(), "{:?}", diff.operations);
    assert_ne!(imported.planned.connector_id, second_id);
}

#[test]
fn a_copy_draft_operation_gives_a_copy_when_the_host_does_not_have_the_file() {
    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();

    let imported = import_file(&s, "01.mp3", b"one");

    let second_dir = tempfile::tempdir().unwrap();
    let second_folder = LocalFolder::new(second_dir.path(), Some("https://second.example".into()));
    let second_id = s
        .collection
        .add_connector(LocalFolder::KIND, "Second", &second_folder.config(), None)
        .unwrap();
    s.hosts.insert(second_id, Box::new(second_folder));
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Copy,
            Some(imported.library_file_id),
            second_id,
            "01.mp3",
        )
        .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let copies: Vec<_> = diff
        .operations
        .iter()
        .filter(|op| op.kind == OperationKind::Copy)
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].connector_id, second_id);
    assert_eq!(copies[0].path, "01.mp3");
    assert_eq!(copies[0].library_file_id, Some(imported.library_file_id.0));
    assert_eq!(
        copies[0].url.as_deref(),
        Some("https://second.example/01.mp3")
    );
}

#[test]
fn a_copy_of_a_remote_file_waits_for_its_download_and_the_write_refuses_it() {
    use std::sync::atomic::AtomicBool;
    use studio_core::download;
    use studio_core::web::Web;

    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();

    // The bytes are on the first host. The library has only a remote row.
    fs::create_dir_all(s.dir.path().join("album")).unwrap();
    fs::write(s.dir.path().join("album/01.mp3"), b"one").unwrap();
    let first = *s.hosts.ids().collect::<Vec<_>>().first().unwrap();
    inventory::scan(&s.collection, &s.hosts, first).unwrap();
    let id = s
        .collection
        .add_library_file(
            s.feed,
            "01.mp3",
            3,
            None,
            "audio/mpeg",
            false,
            Some("https://music.example/album/01.mp3"),
            None,
        )
        .unwrap();

    let second_dir = tempfile::tempdir().unwrap();
    let second_folder = LocalFolder::new(second_dir.path(), Some("https://second.example".into()));
    let second_id = s
        .collection
        .add_connector(LocalFolder::KIND, "Second", &second_folder.config(), None)
        .unwrap();
    s.hosts.insert(second_id, Box::new(second_folder));
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Copy,
            Some(id),
            second_id,
            "01.mp3",
        )
        .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let copies: Vec<_> = diff
        .operations
        .iter()
        .filter(|op| op.kind == OperationKind::Copy)
        .collect();
    assert_eq!(copies.len(), 1);
    assert!(copies[0].waiting);

    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::WaitingForDownload);
    assert!(!second_dir.path().join("01.mp3").exists());
    assert!(!live(&s).contains("second.example"));

    // The download reads the file through the first host. The write then
    // puts the copy.
    let file = s.collection.library_file(id).unwrap();
    let source = download::source_of(&s.collection, &s.hosts, &file)
        .unwrap()
        .unwrap();
    let (part, version) =
        download::part_path(&s.collection, &s.library, "album", id, &source).unwrap();
    download::fetch(
        &s.hosts,
        &Web::new(),
        &source,
        &part,
        studio_core::web::FileTransfer {
            max_bytes: u64::MAX,
            min_free_bytes: 0,
            version: version.as_deref(),
            record_version: &mut |version| download::record_version(&s.collection, id, version),
            progress: &mut |_, _| {},
            stop: &AtomicBool::new(false),
        },
    )
    .unwrap();
    let facts = download::hash_part(&part).unwrap();
    download::finish(&s.collection, &s.library, &file, &part, &facts).unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(diff.operations.iter().all(|op| !op.waiting));
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert_eq!(fs::read(second_dir.path().join("01.mp3")).unwrap(), b"one");
}

#[test]
fn a_delete_draft_operation_gives_a_delete_unless_the_draft_refers_to_the_file() {
    let s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();

    s.connector
        .write("stray.jpg", b"stray", &Expected::Absent)
        .unwrap();
    s.connector
        .write("cover.jpg", b"cover", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();

    let cover_url = s.connector.public_url("cover.jpg").unwrap();
    pipeline::edit_draft(&s.collection, s.feed, move |f| f.image = Some(cover_url)).unwrap();

    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "stray.jpg",
        )
        .unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "cover.jpg",
        )
        .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let deletes: Vec<&str> = diff
        .operations
        .iter()
        .filter(|op| op.kind == OperationKind::Delete)
        .map(|op| op.path.as_str())
        .collect();
    assert_eq!(deletes, ["stray.jpg"]);
    assert_eq!(diff.blocked.len(), 1);
    assert_eq!(diff.blocked[0].path, "cover.jpg");
    assert_eq!(diff.blocked[0].feed_titles, ["Album".to_owned()]);
}

#[test]
fn a_remote_file_is_not_an_upload_in_the_diff() {
    let s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    // The planned address of this file is in the draft, but the file has
    // no bytes in the library.
    s.collection
        .add_library_file(
            s.feed,
            "01.mp3",
            0,
            None,
            "audio/mpeg",
            false,
            Some("https://music.example/album/01.mp3"),
            None,
        )
        .unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.items[0].value.enclosure = Some(Enclosure {
            url: Some("https://music.example/album/01.mp3".into()),
            length: Some("1".into()),
            media_type: Some("audio/mpeg".into()),
        });
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations, Vec::new());
    assert_eq!(diff.files, Vec::new());
}

#[test]
fn the_diff_id_changes_when_a_host_operation_changes() {
    let s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();

    let first = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed)
        .unwrap()
        .id;

    let imported = import_file(&s, "01.mp3", b"one");
    reference_planned(&s, imported.library_file_id);

    let second = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed)
        .unwrap()
        .id;
    assert_ne!(first, second);
}

// ---- The write of each host operation (ADR 0036 items 14 to 16) ----

#[test]
fn a_release_with_a_separate_files_host_writes_all_files_there() {
    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();

    // A second host, for the second track.
    let second_dir = tempfile::tempdir().unwrap();
    let second_folder = LocalFolder::new(second_dir.path(), Some("https://second.example".into()));
    let second_id = s
        .collection
        .add_connector(LocalFolder::KIND, "Second", &second_folder.config(), None)
        .unwrap();
    s.hosts.insert(second_id, Box::new(second_folder));
    s.collection
        .set_files_connector(s.feed, Some(second_id))
        .unwrap();

    let track_a = import_file(&s, "01.mp3", b"one");
    reference_planned(&s, track_a.library_file_id);

    let track_b = import_file(&s, "02.mp3", b"two");
    let planned_b = reference_planned(&s, track_b.library_file_id);
    assert_eq!(planned_b.connector_id, second_id);
    assert_eq!(planned_b.path, "album/02.mp3");

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 2);

    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();

    assert_eq!(
        fs::read(second_dir.path().join("album/01.mp3")).unwrap(),
        b"one"
    );
    assert_eq!(
        fs::read(second_dir.path().join("album/02.mp3")).unwrap(),
        b"two"
    );

    // The library XML has the same bytes as the hosted feed file.
    let hosted = live(&s);
    let library_xml = fs::read_to_string(s.library.path("album", "album.xml")).unwrap();
    assert_eq!(hosted, library_xml);

    let feed = Feed::read(&Document::parse(&hosted).unwrap()).unwrap();
    let urls: Vec<&str> = feed
        .items
        .iter()
        .filter_map(|item| item.value.enclosure.as_ref())
        .filter_map(|enclosure| enclosure.url.as_deref())
        .collect();
    assert!(urls.contains(&"https://second.example/album/01.mp3"));
    assert!(urls.contains(&"https://second.example/album/02.mp3"));
}

#[test]
fn a_changed_library_file_gets_a_hash_name_and_the_write_deletes_the_old_file_after_the_feed() {
    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();

    // The first write puts the track at its clean path, and the feed
    // refers to it there.
    let old = import_file(&s, "01.mp3", b"one");
    let planned_old = reference_planned(&s, old.library_file_id);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert!(s.dir.path().join(&planned_old.path).exists());

    // The track changes: a new library file row takes the same path in
    // the release folder, with different bytes.
    s.collection
        .remove_library_file(old.library_file_id)
        .unwrap();
    let source_dir = tempfile::tempdir().unwrap();
    let new_source = source_dir.path().join("01-new.mp3");
    fs::write(&new_source, b"one (re-recorded)").unwrap();
    let (new_size, new_sha) = s.library.put_file("album", "01.mp3", &new_source).unwrap();
    let new_id = s
        .collection
        .add_library_file(
            s.feed,
            "01.mp3",
            new_size,
            Some(&new_sha),
            "audio/mpeg",
            true,
            None,
            None,
        )
        .unwrap();
    let feed_row = s.collection.feed(s.feed).unwrap();
    let new_file = s.collection.library_file(new_id).unwrap();
    let planned_new =
        inventory::planned_path(&s.collection, &s.hosts, &feed_row, &new_file).unwrap();
    // The clean path already has the old file, so Studio uses the hash
    // name of the new one instead.
    assert_ne!(planned_new.path, planned_old.path);
    assert!(planned_new.path.contains(&new_sha[..8]));

    // The draft now points its track at the new address, and asks for
    // the deletion of the old one.
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let old_url = planned_old.url.clone().unwrap();
    let new_url = planned_new.url.clone().unwrap();
    pipeline::edit_draft(&s.collection, s.feed, move |f| {
        for item in &mut f.items {
            if let Some(enclosure) = item.value.enclosure.as_mut()
                && enclosure.url.as_deref() == Some(old_url.as_str())
            {
                enclosure.url = Some(new_url.clone());
            }
        }
    })
    .unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            planned_old.connector_id,
            &planned_old.path,
        )
        .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 2);

    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();

    // The new file is on the host, at its hash name.
    assert_eq!(
        fs::read(s.dir.path().join(&planned_new.path)).unwrap(),
        b"one (re-recorded)"
    );
    // The write deleted the old file, after the feed was written with the
    // new address.
    assert!(!s.dir.path().join(&planned_old.path).exists());
    assert!(live(&s).contains(&planned_new.url.unwrap()));
}

#[test]
fn a_delete_for_a_file_that_a_different_feed_refers_to_does_not_delete_it() {
    let mut s = setup();
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();

    // A shared cover file, already on the host.
    s.connector
        .write("shared/cover.jpg", b"cover", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();
    let cover_url = s.connector.public_url("shared/cover.jpg").unwrap();

    // A second feed of the library refers to the shared file.
    let second = pipeline::new_feed(
        &mut s.collection,
        s.connector.as_ref(),
        connector_id,
        "second.xml",
        "Second Album",
        "Second Artist",
        "music",
    )
    .unwrap();
    s.collection.set_feed_folder(second, "second").unwrap();
    let cover_for_second = cover_url.clone();
    pipeline::edit_draft(&s.collection, second, move |f| {
        f.image = Some(cover_for_second);
    })
    .unwrap();
    let diff_second = pipeline::diff(&s.collection, &s.hosts, &s.library, second).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        second,
        &diff_second.id,
    )
    .unwrap();

    // The first feed drafts a deletion of the shared file.
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "shared/cover.jpg",
        )
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations, Vec::new());
    assert_eq!(diff.blocked.len(), 1);
    assert_eq!(diff.blocked[0].feed_titles, ["Second Album".to_owned()]);

    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();

    assert!(s.dir.path().join("shared/cover.jpg").exists());
}

#[test]
fn a_host_file_that_changed_after_the_scan_stops_the_deletion_with_conflict() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();

    s.connector
        .write("stray.jpg", b"stray", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.title = Some("Album (Deluxe)".into());
    })
    .unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "stray.jpg",
        )
        .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 1);

    // The file changes on the host after the scan, so its stamp is not
    // the one that the inventory has.
    let current_version = s.connector.read("stray.jpg").unwrap().unwrap().version;
    s.connector
        .write(
            "stray.jpg",
            b"stray, but changed",
            &Expected::Version(current_version),
        )
        .unwrap();

    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Conflict);

    // The feed file is already written, with the title change.
    assert!(live(&s).contains("Album (Deluxe)"));
    assert!(s.dir.path().join("stray.jpg").exists());
}

/// A connector that gives a wrong size for one path in `stat`, as if a
/// host had cut an upload (ADR 0043 item 7). It panics in `read` for the
/// path `no_read`, to show that the confirmation does not read a file.
struct CheckedHost {
    inner: LocalFolder,
    wrong_size: Option<String>,
    missing: Option<(String, std::sync::atomic::AtomicBool)>,
    no_read: Option<String>,
}

impl Connector for CheckedHost {
    fn read(&self, path: &str) -> Result<Option<connector::FileRead>, connector::ConnectorError> {
        assert_ne!(
            Some(path),
            self.no_read.as_deref(),
            "the confirmation must not read {path}"
        );
        self.inner.read(path)
    }

    fn write(
        &self,
        path: &str,
        bytes: &[u8],
        expected: &Expected,
    ) -> Result<connector::Version, connector::ConnectorError> {
        self.inner.write(path, bytes, expected)
    }

    fn public_url(&self, path: &str) -> Option<String> {
        self.inner.public_url(path)
    }

    fn list(&self) -> Result<connector::FileList, connector::ConnectorError> {
        self.inner.list()
    }

    fn stat(&self, path: &str) -> Result<Option<connector::ListedFile>, connector::ConnectorError> {
        if let Some((missing, seen)) = &self.missing
            && path == missing
            && seen.swap(true, std::sync::atomic::Ordering::Relaxed)
        {
            return Ok(None);
        }
        let mut listed = self.inner.stat(path)?;
        if let Some(file) = listed.as_mut()
            && Some(path) == self.wrong_size.as_deref()
        {
            file.size += 1;
        }
        Ok(listed)
    }

    fn delete(
        &self,
        path: &str,
        expected: &connector::Stamp,
    ) -> Result<(), connector::ConnectorError> {
        self.inner.delete(path, expected)
    }
}

/// An address check that fails for the addresses in `failing`.
struct FailOn {
    failing: Vec<String>,
}

impl AddressCheck for FailOn {
    fn check(&self, url: &str) -> Result<(), String> {
        if self.failing.iter().any(|failing| failing == url) {
            Err("answered with status 404".to_owned())
        } else {
            Ok(())
        }
    }
}

/// A draft with an upload, a title edit and a deletion of `stray.jpg`.
struct UploadAndDelete {
    connector_id: ConnectorId,
    upload_path: String,
    upload_url: String,
    diff_id: DiffId,
}

fn upload_and_delete(s: &mut Setup) -> UploadAndDelete {
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();

    let imported = import_file(s, "01.mp3", b"one");
    let planned = reference_planned(s, imported.library_file_id);
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.title = Some("Album (Deluxe)".into());
    })
    .unwrap();

    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.connector
        .write("stray.jpg", b"stray", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "stray.jpg",
        )
        .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 2);
    UploadAndDelete {
        connector_id,
        upload_url: planned.url.clone().unwrap(),
        upload_path: planned.path,
        diff_id: diff.id,
    }
}

/// Write the draft of `upload_and_delete` and check the error kind. The
/// deletion of the same write must not occur.
fn write_that_does_not_pass(
    s: &mut Setup,
    draft: &UploadAndDelete,
    addresses: &dyn AddressCheck,
    expected: PipelineErrorKind,
) {
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        addresses,
        &ScriptedReader::empty(),
        s.feed,
        &draft.diff_id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), expected);

    // The feed file is already written, and the upload is on the host.
    // The deletion did not run.
    assert!(live(s).contains("Album (Deluxe)"));
    assert_eq!(
        fs::read(s.dir.path().join(&draft.upload_path)).unwrap(),
        b"one"
    );
    assert!(s.dir.path().join("stray.jpg").exists());
}

#[test]
fn stat_with_a_different_size_stops_the_write_before_the_deletions() {
    let mut s = setup();
    let draft = upload_and_delete(&mut s);
    let inner = LocalFolder::new(s.dir.path(), Some("https://music.example".into()));
    s.hosts.insert(
        draft.connector_id,
        Box::new(CheckedHost {
            inner,
            missing: None,
            wrong_size: Some(draft.upload_path.clone()),
            no_read: None,
        }),
    );
    write_that_does_not_pass(&mut s, &draft, &PassAll, PipelineErrorKind::NotVerified);
}

#[test]
fn a_missing_written_file_stops_the_write_before_the_deletions() {
    let mut s = setup();
    let draft = upload_and_delete(&mut s);
    let inner = LocalFolder::new(s.dir.path(), Some("https://music.example".into()));
    s.hosts.insert(
        draft.connector_id,
        Box::new(CheckedHost {
            inner,
            wrong_size: None,
            missing: Some((
                draft.upload_path.clone(),
                std::sync::atomic::AtomicBool::new(false),
            )),
            no_read: None,
        }),
    );
    write_that_does_not_pass(&mut s, &draft, &PassAll, PipelineErrorKind::NotVerified);
}

#[test]
fn a_public_address_that_fails_the_check_stops_the_write_before_the_deletions() {
    let mut s = setup_with_public_checks();
    let draft = upload_and_delete(&mut s);
    let addresses = FailOn {
        failing: vec![draft.upload_url.clone()],
    };
    write_that_does_not_pass(&mut s, &draft, &addresses, PipelineErrorKind::NotReachable);
}

#[test]
fn a_feed_address_that_fails_the_check_stops_the_write_before_the_deletions() {
    let mut s = setup_with_public_checks();
    let draft = upload_and_delete(&mut s);
    let addresses = FailOn {
        failing: vec!["https://music.example/album.xml".to_owned()],
    };
    write_that_does_not_pass(&mut s, &draft, &addresses, PipelineErrorKind::NotReachable);
}

#[test]
fn after_a_write_that_does_not_pass_the_draft_starts_from_the_written_feed() {
    let mut s = setup_with_public_checks();
    let draft = upload_and_delete(&mut s);
    let draft_xml = s.collection.draft(s.feed).unwrap().unwrap().draft_xml;
    let addresses = FailOn {
        failing: vec![draft.upload_url.clone()],
    };
    write_that_does_not_pass(&mut s, &draft, &addresses, PipelineErrorKind::NotReachable);

    // The base of the draft is the written version. The draft XML stays.
    let kept = s.collection.draft(s.feed).unwrap().unwrap();
    let written = s
        .connector
        .read("album.xml")
        .unwrap()
        .expect("the feed file is on the host");
    assert_eq!(kept.base_version, Some(written.version));
    assert_eq!(kept.base_xml, written.bytes);
    assert_eq!(kept.draft_xml, draft_xml);

    // The draft keeps the deletion and has one confirmation.
    let operations = s.collection.draft_operations(s.feed).unwrap();
    let kinds: Vec<_> = operations
        .iter()
        .map(|o| (o.kind, o.path.as_str()))
        .collect();
    assert_eq!(
        kinds,
        [
            (DraftOperationKind::Delete, "stray.jpg"),
            (DraftOperationKind::Confirm, draft.upload_path.as_str()),
        ]
    );

    // The inventory knows the upload, so the next diff shows a confirm
    // operation and no upload.
    let next = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let next_kinds: Vec<_> = next.operations.iter().map(|o| o.kind).collect();
    assert_eq!(next_kinds, [OperationKind::Delete, OperationKind::Confirm]);
    assert_ne!(next.id, draft.diff_id);
}

#[test]
fn a_second_write_after_a_write_that_does_not_pass_confirms_again_and_deletes() {
    let mut s = setup_with_public_checks();
    let draft = upload_and_delete(&mut s);
    let addresses = FailOn {
        failing: vec![draft.upload_url.clone()],
    };
    write_that_does_not_pass(&mut s, &draft, &addresses, PipelineErrorKind::NotReachable);

    // The diff ID from before the failed write is not current.
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &draft.diff_id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::DiffNotApproved);

    // The new diff, with an address check that passes, does the deletion.
    let next = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &next.id,
    )
    .unwrap();
    assert!(!s.dir.path().join("stray.jpg").exists());
    assert_eq!(
        fs::read(s.dir.path().join(&draft.upload_path)).unwrap(),
        b"one"
    );
    assert!(s.collection.draft(s.feed).unwrap().is_none());
    assert_eq!(s.collection.draft_operations(s.feed).unwrap(), Vec::new());
}

#[test]
fn a_confirmation_compares_the_host_file_with_the_library_file() {
    let mut s = setup_with_public_checks();
    let draft = upload_and_delete(&mut s);
    let addresses = FailOn {
        failing: vec![draft.upload_url.clone()],
    };
    write_that_does_not_pass(&mut s, &draft, &addresses, PipelineErrorKind::NotReachable);

    // The confirmation keeps the library file of the upload.
    let operations = s.collection.draft_operations(s.feed).unwrap();
    let confirm = operations
        .iter()
        .find(|o| o.kind == DraftOperationKind::Confirm)
        .unwrap();
    assert!(confirm.library_file_id.is_some());

    // The host cuts the upload, and a scan records the new size. The
    // next write compares the host file with the library file, so it
    // does not pass, and the deletion does not occur.
    fs::write(s.dir.path().join(&draft.upload_path), b"on").unwrap();
    inventory::scan(&s.collection, &s.hosts, draft.connector_id).unwrap();
    let next = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &next.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::NotVerified);
    assert!(s.dir.path().join("stray.jpg").exists());
}

#[test]
fn the_confirmation_does_not_read_the_uploaded_file() {
    let mut s = setup();
    let draft = upload_and_delete(&mut s);
    let inner = LocalFolder::new(s.dir.path(), Some("https://music.example".into()));
    s.hosts.insert(
        draft.connector_id,
        Box::new(CheckedHost {
            inner,
            missing: None,
            wrong_size: None,
            no_read: Some(draft.upload_path.clone()),
        }),
    );
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &draft.diff_id,
    )
    .unwrap();
    assert!(!s.dir.path().join("stray.jpg").exists());
}

// ---- A move of the feed XML (ADR 0204 items 16 to 20) ----

const MOVE_FEED: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\">
  <channel>
    <title>Album</title>
    <atom:link href=\"https://a.example/album.xml\" rel=\"self\" type=\"application/rss+xml\"/>
    <podcast:guid>917393e3-1b1e-5cef-ace4-edaa54e1f810</podcast:guid>
    <podcast:medium>music</podcast:medium>
    <item>
      <title>Track One</title>
      <guid>track-1</guid>
    </item>
  </channel>
</rss>
";

type Redirects = std::sync::Arc<std::sync::Mutex<Vec<(String, String)>>>;

/// A local folder that can make a redirect. It records each redirect.
struct RedirectingFolder {
    inner: LocalFolder,
    redirects: Redirects,
}

impl Connector for RedirectingFolder {
    fn read(&self, path: &str) -> Result<Option<connector::FileRead>, connector::ConnectorError> {
        self.inner.read(path)
    }
    fn write(
        &self,
        path: &str,
        bytes: &[u8],
        expected: &Expected,
    ) -> Result<connector::Version, connector::ConnectorError> {
        self.inner.write(path, bytes, expected)
    }
    fn public_url(&self, path: &str) -> Option<String> {
        self.inner.public_url(path)
    }
    fn list(&self) -> Result<connector::FileList, connector::ConnectorError> {
        self.inner.list()
    }
    fn stat(&self, path: &str) -> Result<Option<connector::ListedFile>, connector::ConnectorError> {
        self.inner.stat(path)
    }
    fn delete(
        &self,
        path: &str,
        expected: &connector::Stamp,
    ) -> Result<(), connector::ConnectorError> {
        self.inner.delete(path, expected)
    }
    fn can_redirect(&self) -> bool {
        true
    }
    fn set_redirect(&self, path: &str, to_url: &str) -> Result<(), connector::ConnectorError> {
        self.redirects
            .lock()
            .unwrap()
            .push((path.to_owned(), to_url.to_owned()));
        Ok(())
    }
}

struct MoveSetup {
    dir_a: tempfile::TempDir,
    dir_b: tempfile::TempDir,
    collection: Collection,
    hosts: Hosts,
    library: Library,
    feed: FeedId,
    a: ConnectorId,
    b: ConnectorId,
    redirects: Redirects,
}

fn move_setup(redirecting: bool) -> MoveSetup {
    move_setup_with_address(redirecting, Some("https://a.example"))
}

fn move_setup_with_address(redirecting: bool, address: Option<&str>) -> MoveSetup {
    let dir_a = tempfile::tempdir().unwrap();
    let dir_b = tempfile::tempdir().unwrap();
    let folder_a = LocalFolder::new(dir_a.path(), address.map(str::to_owned));
    let folder_b = LocalFolder::new(dir_b.path(), Some("https://b.example".into()));
    let feed_xml = if address.is_some() {
        MOVE_FEED.to_owned()
    } else {
        MOVE_FEED.replace(
            "    <atom:link href=\"https://a.example/album.xml\" rel=\"self\" type=\"application/rss+xml\"/>\n",
            "",
        )
    };
    folder_a
        .write("album.xml", feed_xml.as_bytes(), &Expected::Absent)
        .unwrap();
    let mut collection = Collection::open(&dir_a.path().join("collection.sqlite")).unwrap();
    let a = collection
        .add_connector(LocalFolder::KIND, "A", &folder_a.config(), None)
        .unwrap();
    let b = collection
        .add_connector(LocalFolder::KIND, "B", &folder_b.config(), None)
        .unwrap();
    let redirects: Redirects = Redirects::default();
    let reader = connector::from_row(
        &collection.connector(a).unwrap(),
        None,
        &studio_core::net::NetPolicy::Open,
    )
    .unwrap();
    let mut hosts = Hosts::new();
    if redirecting {
        hosts.insert(
            a,
            Box::new(RedirectingFolder {
                inner: folder_a,
                redirects: redirects.clone(),
            }),
        );
    } else {
        hosts.insert(a, Box::new(folder_a));
    }
    hosts.insert(b, Box::new(folder_b));
    let library = Library::open(dir_a.path().join("library")).unwrap();
    let feed_url = address.map(|address| format!("{address}/album.xml"));
    let feed = collection
        .add_feed(feed_url.as_deref(), Some((a, "album.xml")))
        .unwrap();
    pipeline::refresh(&mut collection, reader.as_ref(), feed).unwrap();
    collection.set_feed_folder(feed, "album").unwrap();
    library
        .write_feed_xml("album", "album.xml", feed_xml.as_bytes())
        .unwrap();
    pipeline::start_draft(&collection, reader.as_ref(), feed).unwrap();
    MoveSetup {
        dir_a,
        dir_b,
        collection,
        hosts,
        library,
        feed,
        a,
        b,
        redirects,
    }
}

/// The body that the new host serves at `url` after the write of the draft
/// of `feed`: stage 2 of ADR 0126 passes when the destination serves it.
fn destination_body(
    collection: &Collection,
    feed: FeedId,
    url: &str,
) -> studio_core::move_link::FeedBody {
    let draft = collection.draft(feed).unwrap().unwrap();
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml).unwrap()).unwrap();
    studio_core::move_link::FeedBody::of(&feed, url.to_owned())
}

/// A reader that serves the draft of `feed` at `url`.
fn destination_reader(collection: &Collection, feed: FeedId, url: &str) -> ScriptedReader {
    ScriptedReader::empty().with_body(url, destination_body(collection, feed, url))
}

#[test]
fn a_feed_move_puts_the_feed_on_the_new_host_and_a_pointer_file_on_the_old_host() {
    let mut s = move_setup(false);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let moved = diff.feed_move.clone().unwrap();
    assert_eq!(moved.method, pipeline::FeedMoveMethod::Pointer);
    assert_eq!(moved.url.as_deref(), Some("https://b.example/album.xml"));
    assert_eq!(
        moved.from_url.as_deref(),
        Some("https://a.example/album.xml")
    );
    assert_eq!(diff.announce_skip, None);
    assert_eq!(
        announced(&diff),
        [("https://a.example/album.xml".to_owned(), true)],
        "ADR 0189 item 1: plan one announcement for the address before the move. Fix: select from_url.",
    );

    let reader = destination_reader(&s.collection, s.feed, "https://b.example/album.xml");
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        s.feed,
        &diff.id,
    )
    .unwrap();

    let on_b = fs::read_to_string(s.dir_b.path().join("album.xml")).unwrap();
    assert!(on_b.contains("href=\"https://b.example/album.xml\""));
    assert!(
        on_b.contains("new-feed-url>https://b.example/album.xml</"),
        "Stophammer ADR 0083 section 2 and ADR 0128 item 1: the feed on the new host names its own URL by itunes:new-feed-url. Fix: set the tag in set_feed_host."
    );
    let on_a = fs::read_to_string(s.dir_a.path().join("album.xml")).unwrap();
    assert!(on_a.contains("new-feed-url>https://b.example/album.xml</"));
    let row = s.collection.feed(s.feed).unwrap();
    assert_eq!(row.connector_id, Some(s.b));
    assert_eq!(
        row.files_connector_id,
        Some(s.a),
        "ADR 0204 item 16: the files of a moved feed keep their host"
    );
    assert_eq!(row.path.as_deref(), Some("album.xml"));
    assert_eq!(
        row.public_url.as_deref(),
        Some("https://b.example/album.xml")
    );
    assert_eq!(
        row.podcast_guid.as_deref(),
        Some("917393e3-1b1e-5cef-ace4-edaa54e1f810")
    );
    let in_library = fs::read(s.library.path("album", "album.xml")).unwrap();
    assert_eq!(in_library, on_b.as_bytes());
    assert!(s.collection.is_feed_pointer(s.a, "album.xml").unwrap());
    assert!(s.collection.draft(s.feed).unwrap().is_none());
    assert!(s.collection.draft_feed_move(s.feed).unwrap().is_none());
}

#[test]
fn a_host_that_can_redirect_gets_a_redirect_and_keeps_its_file_with_no_pointer() {
    let mut s = move_setup(true);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(
        diff.feed_move.as_ref().unwrap().method,
        pipeline::FeedMoveMethod::Redirect
    );
    let reader = destination_reader(&s.collection, s.feed, "https://b.example/album.xml");
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        s.feed,
        &diff.id,
    )
    .unwrap();

    assert_eq!(
        *s.redirects.lock().unwrap(),
        [(
            "album.xml".to_owned(),
            "https://b.example/album.xml".to_owned()
        )]
    );
    let on_a = fs::read_to_string(s.dir_a.path().join("album.xml")).unwrap();
    assert_eq!(on_a, MOVE_FEED);
    assert!(!s.collection.is_feed_pointer(s.a, "album.xml").unwrap());
    assert_eq!(s.collection.feed(s.feed).unwrap().connector_id, Some(s.b));
}

#[test]
fn a_move_to_a_host_with_a_file_at_the_path_gives_file_exists() {
    let s = move_setup(false);
    fs::write(s.dir_b.path().join("album.xml"), b"other").unwrap();
    inventory::scan(&s.collection, &s.hosts, s.b).unwrap();
    let error = pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::FileExists);
    assert!(s.collection.draft_feed_move(s.feed).unwrap().is_none());
}

#[test]
fn a_file_put_on_the_new_host_after_the_diff_stops_the_write_with_file_exists() {
    let mut s = move_setup(false);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    fs::write(s.dir_b.path().join("album.xml"), b"other").unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::FileExists);
    let on_a = fs::read_to_string(s.dir_a.path().join("album.xml")).unwrap();
    assert_eq!(on_a, MOVE_FEED);
    assert_eq!(s.collection.feed(s.feed).unwrap().connector_id, Some(s.a));
}

#[test]
fn a_write_that_stopped_after_the_new_host_got_the_feed_can_finish_the_move() {
    let mut s = move_setup(false);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    // A write that stopped after its second step left the draft XML on
    // host B, and host A has no pointer yet.
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    fs::write(s.dir_b.path().join("album.xml"), &draft.draft_xml).unwrap();

    let reader = destination_reader(&s.collection, s.feed, "https://b.example/album.xml");
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        s.feed,
        &diff.id,
    )
    .unwrap();

    let on_a = fs::read_to_string(s.dir_a.path().join("album.xml")).unwrap();
    assert!(on_a.contains("new-feed-url>https://b.example/album.xml</"));
    assert_eq!(s.collection.feed(s.feed).unwrap().connector_id, Some(s.b));
}

#[test]
fn a_deletion_of_the_feed_xml_of_a_feed_is_blocked() {
    let s = move_setup(false);
    s.collection
        .add_draft_operation(s.feed, DraftOperationKind::Delete, None, s.a, "album.xml")
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(
        diff.operations
            .iter()
            .all(|op| op.kind != pipeline::OperationKind::Delete)
    );
    assert_eq!(diff.blocked.len(), 1);
    assert_eq!(diff.blocked[0].path, "album.xml");
    assert_eq!(diff.blocked[0].feed_titles.len(), 1);
    assert!(!diff.blocked[0].pointer);
}

#[test]
fn the_host_of_the_feed_removes_the_move_and_puts_the_self_link_back() {
    let s = move_setup(false);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    let (feed, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    assert_eq!(feed.self_url(), Some("https://b.example/album.xml"));
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.a).unwrap();
    assert!(s.collection.draft_feed_move(s.feed).unwrap().is_none());
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(draft.draft_xml, draft.base_xml);
}

#[test]
fn a_discard_of_the_draft_removes_the_feed_move() {
    let s = move_setup(false);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    assert!(pipeline::draft_changed(&s.collection, s.feed).unwrap());
    pipeline::discard_draft(&s.collection, s.feed).unwrap();
    assert!(s.collection.draft_feed_move(s.feed).unwrap().is_none());
}

#[test]
fn a_deletion_of_a_pointer_file_is_blocked() {
    let mut s = move_setup(false);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let reader = destination_reader(&s.collection, s.feed, "https://b.example/album.xml");
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        s.feed,
        &diff.id,
    )
    .unwrap();

    let reader = connector::from_row(
        &s.collection.connector(s.b).unwrap(),
        None,
        &studio_core::net::NetPolicy::Open,
    )
    .unwrap();
    pipeline::start_draft(&s.collection, reader.as_ref(), s.feed).unwrap();
    s.collection
        .add_draft_operation(s.feed, DraftOperationKind::Delete, None, s.a, "album.xml")
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations, Vec::new());
    assert_eq!(diff.blocked.len(), 1);
    assert!(diff.blocked[0].pointer);
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert!(s.dir_a.path().join("album.xml").exists());
}

// ---- The finish step (ADR 0050 items 7 to 9) ----

/// A connector that wraps a local folder and records each change call as
/// text. It can fail its first `finish`, and it can give kept blobs.
struct Recorder {
    inner: LocalFolder,
    log: Arc<Mutex<Vec<String>>>,
    fail_first_finish: Mutex<bool>,
    blobs: Option<Vec<KeptBlob>>,
}

impl Recorder {
    fn note(&self, text: String) {
        self.log.lock().unwrap().push(text);
    }
}

impl Connector for Recorder {
    fn read(&self, path: &str) -> Result<Option<FileRead>, ConnectorError> {
        self.inner.read(path)
    }
    fn write(
        &self,
        path: &str,
        bytes: &[u8],
        expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        self.note(format!("write {path}"));
        self.inner.write(path, bytes, expected)
    }
    fn write_from(
        &self,
        path: &str,
        reader: &mut dyn Read,
        length: u64,
        expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        self.note(format!("write {path}"));
        self.inner.write_from(path, reader, length, expected)
    }
    fn sha256(&self, path: &str) -> Result<Option<String>, ConnectorError> {
        self.inner.sha256(path)
    }
    fn public_url(&self, path: &str) -> Option<String> {
        self.inner.public_url(path)
    }
    fn list(&self) -> Result<FileList, ConnectorError> {
        self.inner.list()
    }
    fn stat(&self, path: &str) -> Result<Option<ListedFile>, ConnectorError> {
        self.inner.stat(path)
    }
    fn delete(&self, path: &str, expected: &Stamp) -> Result<(), ConnectorError> {
        self.note(format!("delete {path}"));
        self.inner.delete(path, expected)
    }
    fn finish(&self) -> Result<(), ConnectorError> {
        let mut fail = self.fail_first_finish.lock().unwrap();
        if *fail {
            *fail = false;
            self.note("finish failed".to_owned());
            return Err(ConnectorError::new(
                ConnectorErrorKind::Io,
                "the test finish fails",
            ));
        }
        self.note("finish".to_owned());
        Ok(())
    }
    fn kept_blobs(&self) -> Option<Vec<KeptBlob>> {
        self.blobs.clone()
    }
}

/// Replace the host of `s` with a [`Recorder`] on the same folder. Gives
/// the log of the recorder.
fn record_host(
    s: &mut Setup,
    fail_first_finish: bool,
    blobs: Option<Vec<KeptBlob>>,
) -> Arc<Mutex<Vec<String>>> {
    let connector_id = s.collection.connectors().unwrap()[0].id;
    let log = Arc::new(Mutex::new(Vec::new()));
    s.hosts.insert(
        connector_id,
        Box::new(Recorder {
            inner: LocalFolder::new(s.dir.path(), Some("https://music.example".into())),
            log: Arc::clone(&log),
            fail_first_finish: Mutex::new(fail_first_finish),
            blobs,
        }),
    );
    log
}

/// Write a draft with one track, and then make a draft with a changed
/// track (new upload) and a deletion of the old file. Gives the approved
/// diff ID, the path of the new file and the path of the old file.
fn draft_with_upload_and_deletion(s: &mut Setup) -> (DiffId, String, String) {
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let old = import_file(s, "01.mp3", b"one");
    let planned_old = reference_planned(s, old.library_file_id);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();

    s.collection
        .remove_library_file(old.library_file_id)
        .unwrap();
    let source_dir = tempfile::tempdir().unwrap();
    let new_source = source_dir.path().join("01-new.mp3");
    fs::write(&new_source, b"one (re-recorded)").unwrap();
    let (new_size, new_sha) = s.library.put_file("album", "01.mp3", &new_source).unwrap();
    let new_id = s
        .collection
        .add_library_file(
            s.feed,
            "01.mp3",
            new_size,
            Some(&new_sha),
            "audio/mpeg",
            true,
            None,
            None,
        )
        .unwrap();
    let feed_row = s.collection.feed(s.feed).unwrap();
    let new_file = s.collection.library_file(new_id).unwrap();
    let planned_new =
        inventory::planned_path(&s.collection, &s.hosts, &feed_row, &new_file).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let old_url = planned_old.url.clone().unwrap();
    let new_url = planned_new.url.clone().unwrap();
    pipeline::edit_draft(&s.collection, s.feed, move |f| {
        for item in &mut f.items {
            if let Some(enclosure) = item.value.enclosure.as_mut()
                && enclosure.url.as_deref() == Some(old_url.as_str())
            {
                enclosure.url = Some(new_url.clone());
            }
        }
    })
    .unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            planned_old.connector_id,
            &planned_old.path,
        )
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    (diff.id, planned_new.path, planned_old.path)
}

#[test]
fn a_write_calls_finish_after_the_feed_xml_and_again_after_the_deletions() {
    let mut s = setup();
    let (diff_id, new_path, old_path) = draft_with_upload_and_deletion(&mut s);
    let log = record_host(&mut s, false, None);
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff_id,
    )
    .unwrap();
    assert_eq!(
        *log.lock().unwrap(),
        [
            format!("write {new_path}"),
            "write album.xml".to_owned(),
            "finish".to_owned(),
            format!("delete {old_path}"),
            "finish".to_owned(),
        ]
    );
}

#[test]
fn a_host_with_no_deletion_gets_one_finish_only() {
    let mut s = setup();
    let log = record_host(&mut s, false, None);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("New".into())).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert_eq!(
        *log.lock().unwrap(),
        ["write album.xml".to_owned(), "finish".to_owned()]
    );
}

#[test]
fn a_failed_finish_gives_an_error_and_keeps_the_draft_and_the_feed_state() {
    let mut s = setup();
    let before = s.collection.feed(s.feed).unwrap().last_version;
    let log = record_host(&mut s, true, None);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("New".into())).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Connector);
    assert_eq!(
        *log.lock().unwrap(),
        ["write album.xml".to_owned(), "finish failed".to_owned()]
    );
    assert!(s.collection.draft(s.feed).unwrap().is_some());
    let row = s.collection.feed(s.feed).unwrap();
    assert_eq!(row.last_version, before);
    assert_eq!(row.title.as_deref(), Some("Album"));
}

#[test]
fn a_host_that_gives_kept_blobs_has_them_in_the_collection_after_the_write() {
    let mut s = setup();
    let blobs = vec![KeptBlob {
        path: "album/01.mp3".to_owned(),
        sha256: "ab".repeat(32),
        size: 3,
    }];
    record_host(&mut s, false, Some(blobs.clone()));
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("New".into())).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    let connector_id = s.collection.connectors().unwrap()[0].id;
    assert_eq!(s.collection.kept_blobs(connector_id).unwrap(), blobs);
}

// ---- A feed on an nsite host (ADR 0048) ----

/// A shared nsite host, so that the draft reads and the write use one view.
struct SharedHost(Arc<NsiteHost>);

impl Connector for SharedHost {
    fn read(&self, path: &str) -> Result<Option<FileRead>, ConnectorError> {
        self.0.read(path)
    }
    fn write(
        &self,
        path: &str,
        bytes: &[u8],
        expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        self.0.write(path, bytes, expected)
    }
    fn write_from(
        &self,
        path: &str,
        reader: &mut dyn Read,
        length: u64,
        expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        self.0.write_from(path, reader, length, expected)
    }
    fn sha256(&self, path: &str) -> Result<Option<String>, ConnectorError> {
        self.0.sha256(path)
    }
    fn public_url(&self, path: &str) -> Option<String> {
        self.0.public_url(path)
    }
    fn planned_url(&self, path: &str, sha256: Option<&str>) -> Option<String> {
        self.0.planned_url(path, sha256)
    }
    fn plan_events(
        &self,
        changes: &HostChanges,
        plan_time: u64,
    ) -> Result<Vec<PlannedEvent>, ConnectorError> {
        self.0.plan_events(changes, plan_time)
    }
    fn finish(&self) -> Result<(), ConnectorError> {
        self.0.finish()
    }
    fn list(&self) -> Result<FileList, ConnectorError> {
        self.0.list()
    }
    fn stat(&self, path: &str) -> Result<Option<ListedFile>, ConnectorError> {
        self.0.stat(path)
    }
    fn delete(&self, path: &str, expected: &Stamp) -> Result<(), ConnectorError> {
        self.0.delete(path, expected)
    }
}

#[test]
fn a_feed_on_an_nsite_host_writes_an_upload_and_a_deletion_with_two_manifests() {
    let relays = [TestRelay::start(), TestRelay::start()];
    let blossoms = [TestBlossom::start(), TestBlossom::start()];
    let secret_hex = "01".repeat(32);
    let keys = studio_core::nostr_events::parse_secret_key(&secret_hex).unwrap();
    let config = serde_json::json!({
        "public_key": keys.public_key().to_hex(),
        "d": "album",
        "relays": relays.iter().map(TestRelay::url).collect::<Vec<_>>(),
        "servers": blossoms.iter().map(TestBlossom::url).collect::<Vec<_>>(),
        "signing": "vault",
    })
    .to_string();
    let secret = serde_json::json!({ "secret_key": secret_hex })
        .to_string()
        .into_bytes();
    let host =
        Arc::new(NsiteHost::from_config(&config, Some(&secret), Signing::default()).unwrap());
    host.write("album.xml", FEED.as_bytes(), &Expected::Absent)
        .unwrap();
    host.finish().unwrap();

    let dir = tempfile::tempdir().unwrap();
    let mut collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
    let connector_id = collection
        .add_connector(NsiteHost::KIND, "Site", &config, None)
        .unwrap();
    let mut hosts = Hosts::new();
    hosts.insert(connector_id, Box::new(SharedHost(Arc::clone(&host))));
    let library = Library::open(dir.path().join("library")).unwrap();
    let feed = collection
        .add_feed(
            host.public_url("album.xml").as_deref(),
            Some((connector_id, "album.xml")),
        )
        .unwrap();
    let connector: Box<dyn Connector> = Box::new(SharedHost(Arc::clone(&host)));
    pipeline::refresh(&mut collection, connector.as_ref(), feed).unwrap();
    let mut s = Setup {
        dir,
        collection,
        connector,
        hosts,
        library,
        feed,
    };

    // The draft writes an upload first. The second draft uploads a changed
    // file and deletes the old file.
    let (diff_id, new_path, old_path) = draft_with_upload_and_deletion(&mut s);
    let before: Vec<usize> = relays.iter().map(TestRelay::received).collect();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff_id,
    )
    .unwrap();
    for (relay, before) in relays.iter().zip(before) {
        assert_eq!(relay.received() - before, 2);
    }
    assert!(blossoms.iter().all(|b| b.deletes().is_empty()));

    // A new connector on the same site sees the new file and not the old.
    let reader = NsiteHost::from_config(&config, Some(&secret), Signing::default()).unwrap();
    assert!(reader.read(&new_path).unwrap().is_some());
    assert!(reader.read(&old_path).unwrap().is_none());
    let feed_xml = reader.read("album.xml").unwrap().unwrap();
    assert!(
        String::from_utf8(feed_xml.bytes)
            .unwrap()
            .contains(&new_path)
    );
}

// ---- The signing plan (ADR 0050 items 10 to 13) ----

/// An nsite site on two test relays and two test servers, with a feed that
/// has a draft.
struct SigningSite {
    relays: [TestRelay; 2],
    blossoms: [TestBlossom; 2],
    config: String,
    secret: Vec<u8>,
    keys: nostr::prelude::Keys,
    // The folder stays while the site exists.
    _dir: tempfile::TempDir,
    collection: Collection,
    library: Library,
    feed: FeedId,
    vault: bool,
}

impl SigningSite {
    /// A host of the site with the events that the user signed.
    fn host(&self, signing: Signing) -> Arc<NsiteHost> {
        let secret = self.vault.then_some(self.secret.as_slice());
        Arc::new(NsiteHost::from_config(&self.config, secret, signing).unwrap())
    }

    /// A host set that has the site as the only host.
    fn hosts(&self, signing: Signing) -> Hosts {
        let mut hosts = Hosts::new();
        hosts.insert(
            self.collection.connectors().unwrap()[0].id,
            Box::new(SharedHost(self.host(signing))),
        );
        hosts
    }

    /// The number of events that the relays got.
    fn received(&self) -> Vec<usize> {
        self.relays.iter().map(TestRelay::received).collect()
    }

    fn write(
        &mut self,
        diff_id: &DiffId,
        plan_time: Option<u64>,
        signed: &[nostr::prelude::Event],
        now: u64,
    ) -> Result<Version, pipeline::PipelineError> {
        let hosts = self.hosts(Signing {
            plan_time,
            signed: signed.to_owned(),
        });
        pipeline::write_draft_signed(
            &mut self.collection,
            &hosts,
            &self.library,
            &PassAll,
            pipeline::LinkCheck::Check(&ScriptedReader::empty()),
            self.feed,
            diff_id,
            signed,
            now,
            None,
        )
    }

    /// The events of a diff, signed with the key of the site.
    fn sign_all(&self, diff: &pipeline::Diff) -> Vec<nostr::prelude::Event> {
        diff.events
            .iter()
            .map(|e| {
                studio_core::nostr_events::sign_with_keys(e.event.clone(), &self.keys).unwrap()
            })
            .collect()
    }

    fn diff_at(&self, now: u64) -> pipeline::Diff {
        let hosts = self.hosts(Signing::default());
        pipeline::diff_at(&self.collection, &hosts, &self.library, self.feed, now).unwrap()
    }

    /// The IDs of the events that the first relay keeps.
    fn manifests(&self) -> Vec<nostr::prelude::EventId> {
        self.relays[0].events().iter().map(|e| e.id).collect()
    }

    /// The number of blobs on each server.
    fn blob_counts(&self) -> Vec<usize> {
        self.blossoms.iter().map(|b| b.blobs().len()).collect()
    }
}

fn time_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn signing_site(mode: &str) -> SigningSite {
    let relays = [TestRelay::start(), TestRelay::start()];
    let blossoms = [TestBlossom::start(), TestBlossom::start()];
    let secret_hex = "01".repeat(32);
    let keys = studio_core::nostr_events::parse_secret_key(&secret_hex).unwrap();
    let config_for = |mode: &str| {
        serde_json::json!({
            "public_key": keys.public_key().to_hex(),
            "d": "album",
            "relays": relays.iter().map(TestRelay::url).collect::<Vec<_>>(),
            "servers": blossoms.iter().map(TestBlossom::url).collect::<Vec<_>>(),
            "signing": mode,
        })
        .to_string()
    };
    let secret = serde_json::json!({ "secret_key": secret_hex })
        .to_string()
        .into_bytes();
    // The seed host has the key, so that it can write the first feed XML.
    let seed =
        NsiteHost::from_config(&config_for("vault"), Some(&secret), Signing::default()).unwrap();
    seed.write("album.xml", FEED.as_bytes(), &Expected::Absent)
        .unwrap();
    seed.finish().unwrap();

    let config = config_for(mode);
    let dir = tempfile::tempdir().unwrap();
    let mut collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
    let connector_id = collection
        .add_connector(NsiteHost::KIND, "Site", &config, None)
        .unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let feed = collection
        .add_feed(
            seed.public_url("album.xml").as_deref(),
            Some((connector_id, "album.xml")),
        )
        .unwrap();
    let site = SigningSite {
        relays,
        blossoms,
        config,
        secret,
        keys,
        _dir: dir,
        collection,
        library,
        feed,
        vault: mode == "vault",
    };
    let connector = SharedHost(site.host(Signing::default()));
    let mut site = site;
    pipeline::refresh(&mut site.collection, &connector, feed).unwrap();
    pipeline::start_draft(&site.collection, &connector, feed).unwrap();
    pipeline::edit_draft(&site.collection, feed, |f| {
        f.title = Some("Album (Deluxe)".into());
    })
    .unwrap();
    site
}

fn event_ids(diff: &pipeline::Diff) -> Vec<String> {
    diff.events
        .iter()
        .map(|e| e.event.compute_id().to_hex())
        .collect()
}

#[test]
fn a_signer_diff_gives_planned_events_with_the_same_ids_each_time() {
    let site = signing_site("signer");
    let now = time_now();
    let first = site.diff_at(now);
    assert!(!first.events.is_empty());
    assert!(first.events.iter().all(|e| e.user_signs));
    let second = site.diff_at(now + 5);
    assert_eq!(first.id, second.id);
    assert_eq!(event_ids(&first), event_ids(&second));
}

#[test]
fn a_signer_write_with_no_signed_events_changes_nothing_on_a_host() {
    let mut site = signing_site("signer");
    let now = time_now();
    let diff = site.diff_at(now);
    let plan_time = site
        .collection
        .signing_plan(site.feed)
        .unwrap()
        .map(|p| p.1);
    let before = (site.received(), site.blob_counts());
    let error = site.write(&diff.id, plan_time, &[], now).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::SignatureMissing);
    assert_eq!((site.received(), site.blob_counts()), before);
}

#[test]
fn a_signer_write_with_the_signed_events_publishes_the_manifest() {
    let mut site = signing_site("signer");
    let now = time_now();
    let diff = site.diff_at(now);
    let signed = site.sign_all(&diff);
    let plan_time = site
        .collection
        .signing_plan(site.feed)
        .unwrap()
        .map(|p| p.1);
    let manifests = site.manifests();
    let blobs = site.blob_counts();
    site.write(&diff.id, plan_time, &signed, now).unwrap();
    assert_ne!(site.manifests(), manifests);
    assert!(site.blob_counts().iter().zip(blobs).all(|(a, b)| *a > b));
    assert_eq!(site.collection.signing_plan(site.feed).unwrap(), None);
}

#[test]
fn a_planned_event_signed_by_a_different_key_gives_signature_invalid() {
    let mut site = signing_site("signer");
    let now = time_now();
    let diff = site.diff_at(now);
    let other =
        nostr::prelude::Keys::new(nostr::prelude::SecretKey::from_hex(&"02".repeat(32)).unwrap());
    let signed: Vec<_> = diff
        .events
        .iter()
        .map(|e| {
            let unsigned = nostr::prelude::UnsignedEvent::new(
                other.public_key(),
                e.event.created_at,
                e.event.kind,
                e.event.tags.clone(),
                e.event.content.clone(),
            );
            studio_core::nostr_events::sign_with_keys(unsigned, &other).unwrap()
        })
        .collect();
    let plan_time = site
        .collection
        .signing_plan(site.feed)
        .unwrap()
        .map(|p| p.1);
    let before = (site.received(), site.blob_counts());
    let error = site.write(&diff.id, plan_time, &signed, now).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::SignatureInvalid);
    assert_eq!((site.received(), site.blob_counts()), before);
}

#[test]
fn a_signed_event_with_a_wrong_signature_gives_signature_invalid() {
    let mut site = signing_site("signer");
    let now = time_now();
    let diff = site.diff_at(now);
    let mut signed = site.sign_all(&diff);
    // The first event gets the signature of the second event.
    let wrong = signed[1].sig;
    let first = &signed[0];
    signed[0] = nostr::prelude::Event::new(
        first.id,
        first.pubkey,
        first.created_at,
        first.kind,
        first.tags.clone(),
        first.content.clone(),
        wrong,
    );
    let plan_time = site
        .collection
        .signing_plan(site.feed)
        .unwrap()
        .map(|p| p.1);
    let before = (site.received(), site.blob_counts());
    let error = site.write(&diff.id, plan_time, &signed, now).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::SignatureInvalid);
    assert_eq!((site.received(), site.blob_counts()), before);
}

#[test]
fn a_write_at_the_end_of_the_plan_gives_plan_expired() {
    let mut site = signing_site("signer");
    let now = time_now();
    let diff = site.diff_at(now);
    let signed = site.sign_all(&diff);
    let plan_time = site
        .collection
        .signing_plan(site.feed)
        .unwrap()
        .map(|p| p.1)
        .unwrap();
    let before = (site.received(), site.blob_counts());
    let error = site
        .write(&diff.id, None, &signed, plan_time + 3600)
        .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::PlanExpired);
    assert_eq!((site.received(), site.blob_counts()), before);
}

#[test]
fn a_diff_55_minutes_after_the_first_diff_gives_a_new_plan_time() {
    let site = signing_site("signer");
    let now = time_now();
    let first = site.diff_at(now);
    assert_eq!(
        site.collection.signing_plan(site.feed).unwrap(),
        Some((first.id.as_str().to_owned(), now))
    );
    let same = site.diff_at(now + 40 * 60);
    assert_eq!(event_ids(&first), event_ids(&same));
    let later = site.diff_at(now + 55 * 60);
    assert_eq!(first.id, later.id);
    assert_eq!(
        site.collection.signing_plan(site.feed).unwrap(),
        Some((first.id.as_str().to_owned(), now + 55 * 60))
    );
    assert_ne!(event_ids(&first), event_ids(&later));
}

#[test]
fn a_vault_write_needs_no_signed_events() {
    let mut site = signing_site("vault");
    let now = time_now();
    let diff = site.diff_at(now);
    assert!(diff.events.iter().all(|e| !e.user_signs));
    let plan_time = site
        .collection
        .signing_plan(site.feed)
        .unwrap()
        .map(|p| p.1);
    let manifests = site.manifests();
    site.write(&diff.id, plan_time, &[], now).unwrap();
    assert_ne!(site.manifests(), manifests);
}

#[test]
fn a_write_to_a_local_folder_host_needs_no_plan() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.title = Some("Album (Deluxe)".into());
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(diff.events.is_empty());
    s.collection.remove_signing_plan(s.feed).unwrap();
    pipeline::write_draft_signed(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        pipeline::LinkCheck::Check(&ScriptedReader::empty()),
        s.feed,
        &diff.id,
        &[],
        time_now(),
        None,
    )
    .unwrap();
    assert!(live(&s).contains("Album (Deluxe)"));
}

fn announced(diff: &pipeline::Diff) -> Vec<(String, bool)> {
    diff.announcements
        .iter()
        .map(|item| (item.url.clone(), item.podping))
        .collect()
}

fn deferred(collection: &Collection, feed: FeedId) -> Vec<serde_json::Value> {
    collection
        .setting(&format!("folder_announcement_{}", feed.0))
        .unwrap()
        .unwrap()["planned"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn a_write_to_a_public_folder_keeps_one_announcement_for_the_address_check() {
    let mut s = setup();
    edit_title(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.announce_skip, None);
    assert_eq!(
        announced(&diff),
        [("https://music.example/album.xml".to_owned(), true)]
    );
    write_s(&mut s, &diff.id).unwrap();
    assert_eq!(queued(&s.collection, s.feed), 0);
    let planned = deferred(&s.collection, s.feed);
    assert_eq!(planned.len(), 1);
    assert_eq!(planned[0]["url"], "https://music.example/album.xml");
    assert_eq!(planned[0]["podping"], true);
}

fn temporary_area(base_url: Option<String>) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let mut collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
    let connector_id = collection
        .add_connector(
            connector::TEMPORARY_KIND,
            "Temporary area",
            &serde_json::json!({ "base_url": base_url }).to_string(),
            None,
        )
        .unwrap();
    let root = dir.path().join("temporary");
    let connector: Box<dyn Connector> = Box::new(LocalFolder::new(&root, base_url.clone()));
    let mut hosts = Hosts::new().with_temporary_root(Some(root.clone()));
    hosts.insert(connector_id, Box::new(LocalFolder::new(root, base_url)));
    let feed = pipeline::new_feed(
        &mut collection,
        connector.as_ref(),
        connector_id,
        "album.xml",
        "Album",
        "Artist",
        "music",
    )
    .unwrap();
    collection.set_feed_folder(feed, "album").unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    Setup {
        dir,
        collection,
        connector,
        hosts,
        library,
        feed,
    }
}

#[test]
fn temporary_area_review_reads_the_site_only_for_files_absent_from_the_area() {
    use studio_core::feed_reads::{TemporaryFiles, WebFileReads};
    use studio_core::review;

    let server = TestServer::start(vec![("/music/site.jpg", 200, b"art".to_vec())]);
    let s = temporary_area(Some(server.url("/music")));
    s.connector
        .write("album/local art.jpg", b"art", &Expected::Absent)
        .unwrap();
    let local = server.url("/music/album/local%20art.jpg");
    let missing_url = server.url("/music/missing.jpg");
    let public = server.url("/music/site.jpg");
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.image = Some(local.clone());
        feed.rss_image = Some(RssImage {
            url: Some(public.clone()),
            ..RssImage::default()
        });
        feed.items.push(Entry::new(Item {
            enclosure: Some(Enclosure {
                url: Some(missing_url.clone()),
                ..Enclosure::default()
            }),
            ..Item::default()
        }));
    })
    .unwrap();
    let (feed, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    let temporary = TemporaryFiles::for_feed(&s.collection, &s.hosts, s.feed, &feed).unwrap();
    let reads = WebFileReads::with_web(Web::new());
    let mut missing = [(local.clone(), 404), (public.clone(), 404)]
        .into_iter()
        .collect();
    temporary.update_missing(&reads, &mut missing);

    let warnings = review::missing_file_rows(&feed, &missing, &[], Language::En);
    assert_eq!(warnings.len(), 1);
    assert_eq!(
        warnings[0].level,
        studio_core::feed_check::FindingLevel::Warning
    );
    assert_eq!(
        warnings[0].finding.url.as_deref(),
        Some(missing_url.as_str())
    );
    assert_eq!(server.requests("/music/album/local%20art.jpg"), 0);
    assert!(server.requests("/music/missing.jpg") > 0);
    assert!(server.requests("/music/site.jpg") > 0);
}

#[test]
fn temporary_area_review_reads_an_address_with_an_encoded_slash() {
    use studio_core::feed_reads::{TemporaryFiles, WebFileReads};

    let server = TestServer::start(Vec::new());
    let s = temporary_area(Some(server.url("/music")));
    s.connector
        .write("album/track.mp3", b"audio", &Expected::Absent)
        .unwrap();
    let path = "/music/album%2Ftrack.mp3";
    let address = server.url(path);
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items.push(Entry::new(Item {
            enclosure: Some(Enclosure {
                url: Some(address.clone()),
                ..Enclosure::default()
            }),
            ..Item::default()
        }));
    })
    .unwrap();
    let (feed, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    let temporary = TemporaryFiles::for_feed(&s.collection, &s.hosts, s.feed, &feed).unwrap();
    let mut missing = std::collections::HashMap::new();
    temporary.update_missing(&WebFileReads::with_web(Web::new()), &mut missing);

    assert!(server.requests(path) > 0);
    assert_eq!(missing.get(&address), Some(&404));
    let warnings = studio_core::review::missing_file_rows(&feed, &missing, &[], Language::En);
    assert_eq!(warnings.len(), 1);
    assert_eq!(
        warnings[0].level,
        studio_core::feed_check::FindingLevel::Warning
    );
    assert_eq!(warnings[0].finding.url.as_deref(), Some(address.as_str()));
}

#[test]
fn a_temporary_area_keeps_unchecked_audio_across_writes_until_it_matches() {
    use studio_core::manual_upload;

    let server = TestServer::start(Vec::new());
    let mut s = temporary_area(Some(server.url("/music")));
    let audio = import_file(&s, "track.mp3", b"audio");
    let planned = reference_planned(&s, audio.library_file_id);
    let feed_path = "album/album.xml";
    let audio_path = "album/track.mp3";
    let web = Web::new();
    let reader = WebFeedReader::with_web(web.clone());
    let write = |s: &mut Setup| {
        let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
        pipeline::write_draft(
            &mut s.collection,
            &s.hosts,
            &s.library,
            &web,
            &reader,
            s.feed,
            &diff.id,
        )
        .unwrap();
        let mut paths = manual_upload::saved_folder_package(&s.collection, s.feed)
            .unwrap()
            .into_iter()
            .map(|file| file.path)
            .collect::<Vec<_>>();
        paths.sort();
        paths
    };

    assert_eq!(planned.path, audio_path);
    assert_eq!(write(&mut s), [feed_path, audio_path]);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Second title".into());
    })
    .unwrap();
    assert_eq!(write(&mut s), [feed_path, audio_path]);

    server.set(&format!("/music/{audio_path}"), 200, b"audio".to_vec());
    let result = manual_upload::check_upload(
        &mut s.collection,
        Hosts::new(),
        &s.library,
        &web,
        &reader,
        s.feed,
        None,
    )
    .unwrap();
    assert!(
        result
            .rows
            .iter()
            .any(|row| row.path == audio_path && row.matches)
    );

    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Third title".into());
    })
    .unwrap();
    assert_eq!(write(&mut s), [feed_path]);
}

#[test]
fn a_kept_file_of_a_temporary_area_follows_a_changed_final_address() {
    use studio_core::manual_upload;

    let server = TestServer::start(Vec::new());
    let mut s = temporary_area(Some(server.url("/music/old")));
    let audio = import_file(&s, "track.mp3", b"audio");
    reference_planned(&s, audio.library_file_id);
    let web = Web::new();
    let reader = WebFeedReader::with_web(web.clone());
    let write = |s: &mut Setup| {
        let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
        pipeline::write_draft(
            &mut s.collection,
            &s.hosts,
            &s.library,
            &web,
            &reader,
            s.feed,
            &diff.id,
        )
        .unwrap();
        manual_upload::saved_folder_package(&s.collection, s.feed)
            .unwrap()
            .into_iter()
            .find(|file| file.path == "album/track.mp3")
            .and_then(|file| file.address)
    };
    assert_eq!(
        write(&mut s),
        Some(server.url("/music/old/album/track.mp3"))
    );

    // The new address is a parent of the first address.
    let second = server.url("/music");
    let area = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.collection
        .set_connector_config(area, &serde_json::json!({ "base_url": second }).to_string())
        .unwrap();
    let root = s.dir.path().join("temporary");
    s.connector = Box::new(LocalFolder::new(&root, Some(second.clone())));
    s.hosts = Hosts::new().with_temporary_root(Some(root.clone()));
    s.hosts
        .insert(area, Box::new(LocalFolder::new(root, Some(second))));
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Second title".into());
    })
    .unwrap();
    assert_eq!(write(&mut s), Some(server.url("/music/album/track.mp3")));
}

#[test]
fn adding_and_renaming_files_in_a_temporary_area_do_not_request_the_final_address() {
    use studio_core::host_files::{self, Move};

    let server = TestServer::start(Vec::new());
    let s = temporary_area(Some(server.url("/music")));
    let id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    let row = s.collection.connector(id).unwrap();
    let web = Web::new();
    host_files::add(
        &row,
        s.connector.as_ref(),
        &web,
        "song.mp3",
        &mut b"audio".as_slice(),
        5,
    )
    .unwrap();
    host_files::move_unused(
        &row,
        s.connector.as_ref(),
        &web,
        &[Move {
            from: "song.mp3".into(),
            to: "album/track.mp3".into(),
            feeds: vec![],
        }],
    )
    .unwrap();
    assert_eq!(
        s.connector.stat("album/track.mp3").unwrap().unwrap().size,
        5
    );
    assert!(s.connector.stat("song.mp3").unwrap().is_none());
    assert_eq!(server.total_requests(), 0);
}

#[test]
fn a_temporary_area_with_a_final_address_writes_locally_and_announces_after_check() {
    use studio_core::manual_upload;

    let server = TestServer::start(Vec::new());
    let mut s = temporary_area(Some(server.url("/music")));
    let imported = import_file(&s, "track.mp3", b"audio");
    let planned = reference_planned(&s, imported.library_file_id);
    let feed_path = "/music/album/album.xml";
    let audio_path = "/music/album/track.mp3";
    assert_eq!(planned.url, Some(server.url(audio_path)));
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let folder = diff.folder_upload.as_ref().unwrap();
    assert_eq!(folder.address, server.url(feed_path));
    let web = Web::new();
    let reader = WebFeedReader::with_web(web.clone());
    let before = server.total_requests();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &web,
        &reader,
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert_eq!(
        server.total_requests(),
        before,
        "ADR 0360 item 2: the write makes no request to the final address."
    );
    let root = s.dir.path().join("temporary");
    let written = fs::read(root.join("album/album.xml")).unwrap();
    assert_eq!(written, s.collection.written_xml(s.feed).unwrap().unwrap());
    assert_eq!(fs::read(root.join("album/track.mp3")).unwrap(), b"audio");
    assert_eq!(queued(&s.collection, s.feed), 0);

    let package =
        manual_upload::package(&s.collection, &s.hosts, &s.library, &web, s.feed, true).unwrap();
    let mut bytes = Vec::new();
    manual_upload::write_zip(&package, &mut bytes).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(zip.len(), 2);
    for (path, expected) in [
        ("album/album.xml", written.as_slice()),
        ("album/track.mp3", b"audio"),
    ] {
        let mut entry = zip.by_name(path).unwrap();
        assert_eq!(entry.compression(), zip::CompressionMethod::Stored);
        let mut actual = Vec::new();
        entry.read_to_end(&mut actual).unwrap();
        assert_eq!(actual, expected);
    }
    assert_eq!(server.total_requests(), before);

    // The held announcement waits for the check, also when the area has no
    // final address any more.
    let row = s.collection.feed(s.feed).unwrap();
    let area = s.collection.connector(row.connector_id.unwrap()).unwrap();
    assert!(manual_upload::temporary_upload_pending(&s.collection, &row).unwrap());
    s.collection.set_connector_config(area.id, "{}").unwrap();
    assert!(manual_upload::temporary_upload_pending(&s.collection, &row).unwrap());
    s.collection
        .set_connector_config(area.id, &area.config)
        .unwrap();

    for (bytes, expected) in [(b"old feed".as_slice(), 0), (written.as_slice(), 1)] {
        server.set(feed_path, 200, bytes.to_vec());
        let result = manual_upload::check_upload(
            &mut s.collection,
            Hosts::new(),
            &s.library,
            &web,
            &reader,
            s.feed,
            None,
        )
        .unwrap();
        assert_eq!(result.matched, expected);
        assert_eq!(queued(&s.collection, s.feed), expected);
    }
    let announcements = announce::recent(&s.collection, s.feed).unwrap();
    assert_eq!(announcements[0].url, server.url(feed_path));
    let row = s.collection.feed(s.feed).unwrap();
    assert!(!manual_upload::temporary_upload_pending(&s.collection, &row).unwrap());
}

#[test]
fn a_temporary_area_without_a_final_address_keeps_its_placeholder_and_writes_locally() {
    let mut s = temporary_area(None);
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    let placeholder = Feed::read(&Document::parse_bytes(&draft.draft_xml).unwrap())
        .unwrap()
        .podcast_guid
        .unwrap();
    assert!(placeholder.starts_with("pending-"));
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(diff.folder_upload.is_none());
    assert_eq!(diff.announce_skip, Some(AnnounceSkip::NoAddress));
    write_s(&mut s, &diff.id).unwrap();
    let bytes = fs::read(s.dir.path().join("temporary/album/album.xml")).unwrap();
    let feed = Feed::read(&Document::parse_bytes(&bytes).unwrap()).unwrap();
    assert_eq!(feed.podcast_guid, Some(placeholder));
    assert_eq!(queued(&s.collection, s.feed), 0);
}

fn queued(collection: &Collection, feed: FeedId) -> usize {
    announce::recent(collection, feed).unwrap().len()
}

fn edit_title(s: &Setup) {
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Changed".into())).unwrap();
}

fn write_s(s: &mut Setup, id: &DiffId) -> Result<(), pipeline::PipelineError> {
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        id,
    )
    .map(|_| ())
}

#[test]
fn a_write_of_a_feed_with_a_public_address_queues_one_announcement() {
    let mut s = setup_with_public_checks();
    edit_title(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.announce_skip, None);
    assert_eq!(
        announced(&diff),
        [("https://music.example/album.xml".to_owned(), true)]
    );
    write_s(&mut s, &diff.id).unwrap();
    let rows = announce::recent(&s.collection, s.feed).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].state, AnnouncementState::Waiting);
    assert_eq!(rows[0].url, "https://music.example/album.xml");
    assert!(rows[0].podping);
}

#[test]
fn the_first_write_of_a_hidden_feed_queues_no_announcement() {
    let mut s = setup_with_public_checks();
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.feed = pipeline::new_feed(
        &mut s.collection,
        s.connector.as_ref(),
        connector_id,
        "new.xml",
        "New release",
        "Artist",
        "music",
    )
    .unwrap();
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(draft.base_xml.as_slice(), b"");
    pipeline::edit_draft(&s.collection, s.feed, |feed| feed.set_hidden(true)).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    // Review names the cause, and offers no podping (ADR 0346 item 4).
    assert_eq!(diff.announce_skip, Some(AnnounceSkip::FeedHidden));
    assert_eq!(announced(&diff), []);
    write_s(&mut s, &diff.id).unwrap();
    let row = s.collection.feed(s.feed).unwrap();
    assert!(row.public_url.is_some());
    let written = s.connector.read(&row.path.unwrap()).unwrap().unwrap();
    let feed = Feed::read(&Document::parse_bytes(&written.bytes).unwrap()).unwrap();
    assert!(feed.hidden());
    assert_eq!(queued(&s.collection, s.feed), 0);
}

#[test]
fn hidden_writes_announce_only_when_the_hidden_state_changes() {
    let mut s = setup_with_public_checks();
    for (hidden, title, expected) in [
        (true, "Hidden", 1),
        (true, "Still hidden", 0),
        (false, "Visible", 1),
    ] {
        for row in announce::recent(&s.collection, s.feed).unwrap() {
            s.collection
                .set_announcement_state(row.id, AnnouncementState::Sent)
                .unwrap();
        }
        let before = queued(&s.collection, s.feed);
        pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
        pipeline::edit_draft(&s.collection, s.feed, |feed| {
            feed.set_hidden(hidden);
            feed.title = Some(title.into());
        })
        .unwrap();
        let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
        write_s(&mut s, &diff.id).unwrap();
        let rows = announce::recent(&s.collection, s.feed).unwrap();
        assert_eq!(rows.len() - before, expected);
        assert_eq!(announced(&diff).len(), expected);
        assert_eq!(
            rows.iter()
                .filter(|row| row.state == AnnouncementState::Waiting && row.podping)
                .count(),
            expected
        );
    }
}

#[test]
fn with_the_choice_off_the_diff_gives_off_and_the_write_queues_nothing() {
    let mut s = setup();
    announce::AnnounceSettings { enabled: false }
        .save(&s.collection)
        .unwrap();
    edit_title(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.announce_skip, Some(AnnounceSkip::Off));
    assert_eq!(announced(&diff), []);
    write_s(&mut s, &diff.id).unwrap();
    assert_eq!(queued(&s.collection, s.feed), 0);
}

#[test]
fn only_deletions_give_feed_unchanged_and_no_announcement() {
    let s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.connector
        .write("stray.jpg", b"stray", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "stray.jpg",
        )
        .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.announce_skip, Some(AnnounceSkip::FeedUnchanged));
    assert_eq!(announced(&diff), []);
}

#[test]
fn a_feed_change_and_deletion_keep_the_announcement() {
    let s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.connector
        .write("stray.jpg", b"stray", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Changed".into());
    })
    .unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "stray.jpg",
        )
        .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.announce_skip, None);
    assert_eq!(
        announced(&diff),
        [("https://music.example/album.xml".to_owned(), true)]
    );
}

#[test]
fn refused_deletions_do_not_give_feed_unchanged() {
    let s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.connector
        .write("cover.jpg", b"cover", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();
    let cover_url = s.connector.public_url("cover.jpg").unwrap();
    pipeline::edit_draft(&s.collection, s.feed, move |feed| {
        feed.image = Some(cover_url);
    })
    .unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "cover.jpg",
        )
        .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.blocked.len(), 1);
    assert_ne!(diff.announce_skip, Some(AnnounceSkip::FeedUnchanged));
}

#[test]
fn a_write_records_its_time_and_the_outside_check_links_the_podping_to_it() {
    let mut s = setup_with_public_checks();
    edit_title(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
    let first = s.collection.feed_write(s.feed).unwrap().expect(
        "ADR 0175 item 10: a write records its time. Fix: call record_feed_write in the write.",
    );
    let row = s.collection.feed(s.feed).unwrap();
    let found = studio_core::outside::last_write(&s.collection, &row)
        .unwrap()
        .expect("the write planned a podping");
    assert_eq!(found.written_at, first.written_at);
    assert_eq!(found.build_date, first.build_date);
}

#[test]
fn a_feed_and_a_host_with_no_public_address_give_no_address_and_the_write_succeeds() {
    let server = FakeS3::start("bk");
    let dir = tempfile::tempdir().unwrap();
    open_bucket(&server)
        .write("album.xml", FEED.as_bytes(), &Expected::Absent)
        .unwrap();
    let config = serde_json::to_string(&bucket_config(&server)).unwrap();
    let mut collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
    let connector_id = collection
        .add_connector(S3Bucket::KIND, "Bucket", &config, None)
        .unwrap();
    let connector: Box<dyn Connector> = Box::new(open_bucket(&server));
    let mut hosts = Hosts::new();
    hosts.insert(connector_id, Box::new(open_bucket(&server)));
    let library = Library::open(dir.path().join("library")).unwrap();
    let feed = collection
        .add_feed(None, Some((connector_id, "album.xml")))
        .unwrap();
    pipeline::refresh(&mut collection, connector.as_ref(), feed).unwrap();
    pipeline::start_draft(&collection, connector.as_ref(), feed).unwrap();
    pipeline::edit_draft(&collection, feed, |f| f.title = Some("Changed".into())).unwrap();
    let diff = pipeline::diff(&collection, &hosts, &library, feed).unwrap();
    assert_eq!(diff.announce_skip, Some(AnnounceSkip::NoAddress));
    assert_eq!(announced(&diff), []);
    pipeline::write_draft(
        &mut collection,
        &hosts,
        &library,
        &PassAll,
        &ScriptedReader::empty(),
        feed,
        &diff.id,
    )
    .unwrap();
    assert_eq!(queued(&collection, feed), 0);
}

#[test]
fn a_public_feed_read_distinguishes_an_http_error_from_no_answer() {
    let server = TestServer::start(vec![
        ("/gone.xml", 404, Vec::new()),
        (
            "/page.xml",
            200,
            b"<html><body>No feed</body></html>".to_vec(),
        ),
    ]);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let offline = format!("http://{}/album.xml", listener.local_addr().unwrap());
    drop(listener);
    let web = Web::new();
    let mut collection = Collection::open_in_memory().unwrap();
    for (url, kind) in [
        (
            server.url("/gone.xml"),
            PipelineErrorKind::PublicAddressStatus,
        ),
        // An answer that is not a feed is not a network error (item 17).
        (server.url("/page.xml"), PipelineErrorKind::InvalidFeed),
        (offline, PipelineErrorKind::Network),
    ] {
        let feed = collection.add_feed(Some(&url), None).unwrap();
        let error = pipeline::refresh_public(&mut collection, &web, feed).unwrap_err();
        assert_eq!(error.kind(), kind, "{error}");
        if kind == PipelineErrorKind::PublicAddressStatus {
            assert!(error.to_string().contains(&url), "{error}");
            assert!(error.to_string().contains("status 404"), "{error}");
        }
    }
}

#[test]
fn a_connector_read_of_a_public_address_keeps_the_http_status() {
    use studio_core::connector::{
        ConnectorErrorKind, ManualHost, ManualHostConfig, PublicFeedRead, PublicFeedReads,
    };
    // ADR 0360 items 16 and 17.
    let server = TestServer::start(vec![("/gone.xml", 404, Vec::new())]);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let offline = format!("http://{}/album.xml", listener.local_addr().unwrap());
    drop(listener);
    let gone = server.url("/gone.xml");
    let read = |path: &str, address: &str| PublicFeedRead {
        path: path.into(),
        address: address.into(),
        guid: None,
    };
    let host = ManualHost::new(ManualHostConfig::default()).reading(PublicFeedReads {
        web: Some(Web::new()),
        feeds: vec![read("gone.xml", &gone), read("offline.xml", &offline)],
    });
    let error = host.read("gone.xml").unwrap_err();
    assert_eq!(error.kind(), ConnectorErrorKind::PublicAddressStatus);
    assert!(error.to_string().contains(&gone), "{error}");
    assert!(error.to_string().contains("status 404"), "{error}");
    assert_eq!(
        pipeline::PipelineError::from(error).kind(),
        PipelineErrorKind::PublicAddressStatus
    );
    let error = host.read("offline.xml").unwrap_err();
    assert_eq!(error.kind(), ConnectorErrorKind::Unavailable);
}

#[test]
fn a_bucket_write_distinguishes_an_http_error_from_no_answer() {
    let bucket = FakeS3::start("bk");
    let public = TestServer::start(Vec::new());
    let no_answer = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let offline = format!("http://{}", no_answer.local_addr().unwrap());
    drop(no_answer);
    for (base, kind) in [
        (public.url("/music"), PipelineErrorKind::PublicAddressStatus),
        (offline, PipelineErrorKind::NotReachable),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
        let config = S3Config {
            base_url: Some(base),
            ..bucket_config(&bucket)
        };
        let connector_id = collection
            .add_connector(
                S3Bucket::KIND,
                "Bucket",
                &serde_json::to_string(&config).unwrap(),
                None,
            )
            .unwrap();
        let connector = S3Bucket::new(config, S3Credentials::new("AKIDEXAMPLE", "secret")).unwrap();
        let path = format!("feed-{}.xml", uuid::Uuid::new_v4());
        let feed = pipeline::new_feed(
            &mut collection,
            &connector,
            connector_id,
            &path,
            "Album",
            "Artist",
            "music",
        )
        .unwrap();
        let url = collection.feed(feed).unwrap().public_url.unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(connector_id, Box::new(connector));
        let library = Library::open(dir.path().join("library")).unwrap();
        let diff = pipeline::diff(&collection, &hosts, &library, feed).unwrap();
        let web = Web::new();
        let error = pipeline::write_draft(
            &mut collection,
            &hosts,
            &library,
            &web,
            &ScriptedReader::empty(),
            feed,
            &diff.id,
        )
        .unwrap_err();
        assert_eq!(error.kind(), kind, "{error}");
        assert!(error.to_string().contains(&url), "{error}");
        if kind == PipelineErrorKind::PublicAddressStatus {
            assert!(error.to_string().contains("HTTP status 404"), "{error}");
            // The step of the page refers to "that address".
            assert_eq!(
                error.message().shown(musicindex_language::Language::En),
                Some(format!("{url} answered with HTTP status 404.")),
                "ADR 0360 item 16: give each failed address to Message::joined"
            );
        }
    }
}

#[test]
fn a_folder_feed_move_keeps_the_address_from_before_for_its_check() {
    let mut s = move_setup(false);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(
        announced(&diff),
        [("https://a.example/album.xml".to_owned(), true)],
        "ADR 0189 item 1: plan one announcement for the address before the move. Fix: select from_url.",
    );
    let reader = destination_reader(&s.collection, s.feed, "https://b.example/album.xml");
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert_eq!(queued(&s.collection, s.feed), 0);
    assert_eq!(
        deferred(&s.collection, s.feed)[0]["url"],
        "https://a.example/album.xml"
    );
}

#[test]
fn a_feed_move_without_an_old_address_plans_the_new_address() {
    let s = move_setup_with_address(false, None);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(
        announced(&diff),
        [("https://b.example/album.xml".to_owned(), true)],
        "ADR 0189 item 2: plan one announcement of the new address. Fix: fall back to url."
    );
}

#[test]
fn a_granted_write_announces_with_the_choice_off() {
    let mut s = setup_with_public_checks();
    announce::AnnounceSettings { enabled: false }
        .save(&s.collection)
        .unwrap();
    let guid = write_granted_show(&mut s);
    assert_eq!(
        queued(&s.collection, s.feed),
        0,
        "The first write follows the choice."
    );
    granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap();
    assert!(
        queued(&s.collection, s.feed) > 0,
        "ADR 0136 item 6: a granted write always announces. Check plan_announcements in pipeline.rs."
    );
}

#[test]
fn a_change_of_a_setting_after_the_diff_gives_diff_not_approved() {
    let mut s = setup();
    edit_title(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    announce::AnnounceSettings { enabled: false }
        .save(&s.collection)
        .unwrap();
    let error = write_s(&mut s, &diff.id).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::DiffNotApproved);
    assert_eq!(queued(&s.collection, s.feed), 0);
}

#[test]
fn a_write_that_stops_with_conflict_queues_nothing() {
    let mut s = setup();
    edit_title(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    // A different tool changes the live file after the draft started.
    fs::write(
        s.dir.path().join("album.xml"),
        b"<rss><channel><title>Other</title></channel></rss>",
    )
    .unwrap();
    let error = write_s(&mut s, &diff.id).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Conflict);
    assert_eq!(queued(&s.collection, s.feed), 0);
}

#[test]
fn podcast_write_preserves_each_episode_bytes() {
    let source = FEED.replace("<podcast:medium>music</podcast:medium>", "<podcast:medium>podcast</podcast:medium>")
        .replace("  </channel>", "    <item><title>Second</title><guid>episode-2</guid><!-- keep --></item>\n  </channel>");
    let items = |xml: &str| -> Vec<String> {
        xml.split("<item>")
            .skip(1)
            .map(|part| format!("<item>{}</item>", part.split_once("</item>").unwrap().0))
            .collect()
    };
    let before = items(&source);
    let mut s = setup_with(&source);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Changed podcast".into());
        let mut show = studio_core::live::new_live_item("Show", "2026-11-01T10:00:00Z");
        show.item.enclosure = Some(Enclosure {
            url: Some("https://example.com/live.mp3".into()),
            media_type: Some("audio/mpeg".into()),
            ..Default::default()
        });
        feed.live_items.push(Entry::new(show));
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
    assert_eq!(items(&live(&s)), before);
}

const PODCAST_PUBLISHER: &str =
    "<podcast:publisher><!-- keep --><podcast:remoteItem feedGuid='page' /></podcast:publisher>";

fn draft_writer_source(medium: &str, content: &str) -> String {
    format!(
        "<rss xmlns:podcast='https://podcastindex.org/namespace/1.0' xmlns:itunes='http://www.itunes.com/dtds/podcast-1.0.dtd'><channel><title>Feed</title><podcast:medium>{medium}</podcast:medium>{content}</channel></rss>"
    )
}

fn draft_writer_edit(
    source: &str,
    change: impl FnOnce(&mut Feed),
) -> Result<(Feed, String), pipeline::PipelineError> {
    let mut collection = Collection::open_in_memory().unwrap();
    let id = collection.add_feed(None, None).unwrap();
    let draft = studio_core::collection::DraftRow {
        base_version: None,
        base_xml: source.as_bytes().to_vec(),
        draft_xml: source.as_bytes().to_vec(),
    };
    collection.save_draft(id, &draft).unwrap();
    let (model, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut sent = serde_json::from_value(serde_json::to_value(model).unwrap()).unwrap();
    change(&mut sent);
    let result = pipeline::replace_model(&collection, id, &revision, sent);
    let xml = collection.draft(id).unwrap().unwrap().draft_xml;
    if result.is_err() {
        assert_eq!(xml, draft.draft_xml);
    }
    result.map(|(saved, _)| (saved, String::from_utf8(xml).unwrap()))
}

fn assert_draft_writer_refusal(
    result: Result<(Feed, String), pipeline::PipelineError>,
    message: &str,
) {
    let error = result.unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::InvalidModel);
    assert!(error.to_string().contains(message), "{error}");
}

const EPISODE_CORPUS: &str = include_str!("corpus/homegrownhits-podcast-homegrown-hits.xml");

#[test]
fn a_bad_time_split_does_not_stop_the_write() {
    let block = "<podcast:value><podcast:valueTimeSplit/></podcast:value>";
    let source = draft_writer_source(
        "podcast",
        &format!("<item><guid>episode</guid>{block}</item>"),
    );
    let mut s = setup_with(&source);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Edited podcast".into());
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    let hosted = live(&s);
    assert!(hosted.contains("<title>Edited podcast</title>"));
    assert!(hosted.contains(block));
}

#[test]
fn podcast_edit_changes_only_the_title_date_and_audio_address() {
    let source = EPISODE_CORPUS;
    let (_, xml) = draft_writer_edit(source, |feed| {
        let item = &mut feed.items[0].value;
        item.title = Some("Edited episode title".into());
        item.pub_date_time = Some("2026-12-04T16:20:00-05:00".into());
        item.enclosure.as_mut().unwrap().url =
            Some("https://files.example/edited-episode.mp3".into());
    })
    .unwrap();
    let expected = source
        .replacen(
            "<title>Homegrown Hits - Episode 161</title>",
            "<title>Edited episode title</title>",
            1,
        )
        .replacen(
            "<pubDate>Thu, 03 Dec 2026 16:20:00 -0500</pubDate>",
            "<pubDate>Fri, 04 Dec 2026 16:20:00 -0500</pubDate>",
            1,
        )
        .replacen(
            concat!(
                "<enclosure url=\"https://feed.homegrownhits.xyz/assets/episodes/episode-161.mp3\"\r\n",
                "        length=\"177540174\" type=\"audio/mpeg\" />",
            ),
            "<enclosure url=\"https://files.example/edited-episode.mp3\" length=\"177540174\" type=\"audio/mpeg\" />",
            1,
        );
    assert_eq!(xml.len(), expected.len());
    assert_eq!(
        xml.bytes().zip(expected.bytes()).position(|(a, b)| a != b),
        None
    );
}

#[test]
fn podcast_recipient_edit_keeps_song_payment_bytes() {
    let source = EPISODE_CORPUS;
    let (saved, xml) = draft_writer_edit(source, |feed| {
        let block = &mut feed.items[0].value.values[0].value;
        block.recipients[0].value.name = Some("Edited recipient".into());
    })
    .unwrap();
    assert_eq!(
        saved.items[0].value.values[0]
            .value
            .recipients
            .iter()
            .filter(|entry| entry.value.name.as_deref() == Some("Edited recipient"))
            .count(),
        1
    );
    let song_payments = |xml: &str| {
        let (_, episode) = xml.split_once("<item>").unwrap();
        let (episode, _) = episode.split_once("</item>").unwrap();
        episode
            .split("<podcast:valueTimeSplit ")
            .skip(1)
            .map(|split| {
                split
                    .split_once("</podcast:valueTimeSplit>")
                    .unwrap()
                    .0
                    .to_owned()
            })
            .collect::<Vec<_>>()
    };
    let before = song_payments(source);
    assert_eq!(before.len(), 13);
    assert_eq!(song_payments(&xml), before);
}

#[test]
fn podcast_permits_add_and_remove_and_refuses_a_new_sequence() {
    let source = draft_writer_source(
        "PODCAST",
        "<item><title>One</title><guid>one</guid></item><item><title>Two</title><guid>two</guid></item>",
    );
    let (saved, _) =
        draft_writer_edit(&source, |f| f.items[0].title = Some("Edited".into())).unwrap();
    assert_eq!(saved.items[0].title.as_deref(), Some("Edited"));
    assert_eq!(saved.items[0].guid.as_deref(), Some("one"));
    let (removed, _) = draft_writer_edit(&source, |feed| {
        feed.items.remove(0);
    })
    .unwrap();
    assert_eq!(removed.items.len(), 1);
    assert_eq!(removed.items[0].guid.as_deref(), Some("two"));
    let (added, _) = draft_writer_edit(&source, |feed| {
        feed.items.push(Entry::new(Item::default()));
    })
    .unwrap();
    assert_eq!(added.items.len(), 3);
    assert_draft_writer_refusal(
        draft_writer_edit(&source, |feed| feed.items.swap(0, 1)),
        "sequence",
    );
}

#[test]
fn podcast_add_and_remove_change_only_the_episode_lines() {
    fn remove_keys(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(map) => {
                map.remove("key");
                map.values_mut().for_each(remove_keys);
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(remove_keys),
            _ => {}
        }
    }

    let source = EPISODE_CORPUS;
    let first = source.find("<item>").unwrap();
    let line_start = source[..first].rfind('\n').unwrap() + 1;
    let end = first + source[first..].find("</item>").unwrap() + "</item>".len();
    let line_end = end + source[end..].find('\n').unwrap() + 1;
    let mut collection = Collection::open_in_memory().unwrap();
    let id = collection.add_feed(None, None).unwrap();
    collection
        .save_draft(
            id,
            &studio_core::collection::DraftRow {
                base_version: None,
                base_xml: source.as_bytes().to_vec(),
                draft_xml: source.as_bytes().to_vec(),
            },
        )
        .unwrap();
    let (mut model, revision) = pipeline::draft_model(&collection, id).unwrap();
    let removed = model.items.remove(0);
    let (_, revision) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert_eq!(
        collection.draft(id).unwrap().unwrap().draft_xml,
        [&source[..line_start], &source[line_end..]]
            .concat()
            .into_bytes()
    );

    let (mut model, _) = pipeline::draft_model(&collection, id).unwrap();
    let mut value = serde_json::to_value(removed).unwrap();
    remove_keys(&mut value);
    model
        .items
        .insert(0, serde_json::from_value(value).unwrap());
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert_eq!(
        collection.draft(id).unwrap().unwrap().draft_xml,
        source.as_bytes()
    );

    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let (saved, xml) = draft_writer_edit(source, |feed| {
        feed.items.insert(
            0,
            Entry::new(Item {
                title: Some("New episode".into()),
                ..Item::default()
            }),
        );
    })
    .unwrap();
    let last = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let item = &saved.items[0];
    assert_eq!(
        uuid::Uuid::parse_str(item.guid.as_deref().unwrap())
            .unwrap()
            .get_version_num(),
        4
    );
    let date = studio_core::datetime::parse_rfc2822(item.pub_date.as_deref().unwrap()).unwrap();
    assert!((before..=last).contains(&u64::try_from(date.seconds).unwrap()));
    assert_eq!((&item.episode, &item.itunes_episode), (&None, &None));
    let second =
        xml[xml.find("</item>").unwrap()..].find("<item>").unwrap() + xml.find("</item>").unwrap();
    let added_end = xml[..second].rfind('\n').unwrap() + 1;
    assert_eq!([&xml[..line_start], &xml[added_end..]].concat(), source);
}

#[test]
fn podcast_writes_episode_numbers_to_the_source_elements() {
    let number = "42";
    let season = "3";
    for (tags, expected) in [
        ("", [Some(number), Some(number), Some(season), Some(season)]),
        (
            "<itunes:episode>12.5</itunes:episode><itunes:season>1</itunes:season>",
            [None, Some(number), None, Some(season)],
        ),
        (
            "<podcast:episode display='X'>12.5</podcast:episode><podcast:season name='Winter'>1</podcast:season>",
            [Some(number), None, Some(season), None],
        ),
    ] {
        let source = draft_writer_source(
            "podcast",
            &format!(
                "<item><guid>one</guid>{tags}<itunes:episodeType>Unusual</itunes:episodeType></item>"
            ),
        );
        assert_eq!(draft_writer_edit(&source, |_| {}).unwrap().1, source);
        let (saved, xml) = draft_writer_edit(&source, |feed| {
            feed.items[0].episode_number_edit = Some(number.into());
            feed.items[0].season_number_edit = Some(season.into());
            feed.items[0].itunes_episode_type = Some("trailer".into());
        })
        .unwrap();
        let item = &saved.items[0];
        assert_eq!(
            [
                item.episode.as_deref(),
                item.itunes_episode.as_deref(),
                item.season.as_ref().map(|season| season.value.as_str()),
                item.itunes_season.as_deref()
            ],
            expected
        );
        assert_eq!(item.itunes_episode_type.as_deref(), Some("trailer"));
        if tags.contains("display") {
            assert!(xml.contains("display='X'>42</podcast:episode>"));
            assert!(xml.contains("name='Winter'>3</podcast:season>"));
        }
        let (cleared, _) = draft_writer_edit(&xml, |feed| {
            feed.items[0].episode_number_edit = Some(String::new());
        })
        .unwrap();
        assert_eq!(
            (&cleared.items[0].episode, &cleared.items[0].itunes_episode),
            (&None, &None)
        );
        for value in ["0", "-1", "1.5", "2e1"] {
            assert_draft_writer_refusal(
                draft_writer_edit(&source, |feed| {
                    feed.items[0].episode_number_edit = Some(value.into());
                }),
                "whole episode number",
            );
        }
    }
    let no_type = draft_writer_source("podcast", "<item><guid>one</guid></item>");
    assert_eq!(
        draft_writer_edit(&no_type, |feed| {
            feed.items[0].itunes_episode_type = Some("full".into());
        })
        .unwrap()
        .1,
        no_type
    );
}

#[test]
fn podcast_batch_dates_put_the_newest_episode_at_the_selected_end() {
    let source = draft_writer_source(
        "podcast",
        "<item><guid>one</guid></item><item><guid>two</guid></item>",
    );
    for first in [true, false] {
        let (saved, _) = draft_writer_edit(&source, |feed| {
            let mut items = ["First file", "Last file"].map(|title| {
                Entry::new(Item {
                    title: Some(title.into()),
                    ..Item::default()
                })
            });
            let start = if first {
                items.reverse();
                0
            } else {
                feed.items.len()
            };
            feed.items.splice(start..start, items);
        })
        .unwrap();
        let d = |place: usize| saved.items[place].pub_date_time.as_deref().unwrap();
        if first {
            assert!(d(0) > d(1));
        } else {
            assert!(d(3) > d(2));
        }
    }
}

#[test]
fn finding_230_podcast_keeps_its_publisher() {
    let source = draft_writer_source("podcast", PODCAST_PUBLISHER);
    let (_, xml) = draft_writer_edit(&source, |f| f.title = Some("Edited".into())).unwrap();
    assert!(xml.contains(PODCAST_PUBLISHER));
    assert_draft_writer_refusal(
        draft_writer_edit(&source, |f| {
            f.publisher.as_mut().unwrap().remote_items[0].feed_guid = Some("other".into());
        }),
        "publisher",
    );
    assert_draft_writer_refusal(
        draft_writer_edit(&source, |f| f.publisher = None),
        "publisher",
    );
    assert_draft_writer_refusal(
        draft_writer_edit(&draft_writer_source("podcast", ""), |f| {
            let publisher = Feed::read(&Document::parse(&source).unwrap())
                .unwrap()
                .publisher
                .unwrap();
            f.publisher = Some(studio_core::feed::Publisher {
                remote_items: vec![Entry::new(publisher.remote_items[0].value.clone())],
            });
        }),
        "publisher",
    );
}

#[test]
fn finding_230_playlist_can_keep_local_items_and_cannot_add_them() {
    let source = draft_writer_source(
        "musicL",
        "<item><guid>track</guid></item><podcast:liveItem><guid>show</guid></podcast:liveItem>",
    );
    let (saved, _) = draft_writer_edit(&source, |f| {
        f.items[0].title = Some("Track".into());
        f.live_items[0].item.title = Some("Show".into());
    })
    .unwrap();
    assert_eq!(saved.items[0].title.as_deref(), Some("Track"));
    assert_eq!(saved.live_items[0].item.title.as_deref(), Some("Show"));
    assert_draft_writer_refusal(
        draft_writer_edit(&source, |f| f.items.push(Entry::new(Item::default()))),
        "item",
    );
    assert_draft_writer_refusal(
        draft_writer_edit(&source, |f| {
            f.live_items
                .push(Entry::new(studio_core::feed::LiveItem::default()));
        }),
        "liveItem",
    );
    assert_draft_writer_refusal(
        draft_writer_edit(&source.replace("musicL", "MUSICL"), |f| {
            f.items.push(Entry::new(Item::default()));
        }),
        "item",
    );
}

#[test]
fn finding_230_playlist_can_correct_present_duplicates_and_cannot_add_one() {
    let source = draft_writer_source(
        "musicL",
        "<podcast:remoteItem feedGuid=' Feed-A ' itemGuid='Track'/><podcast:remoteItem feedGuid='feed-a' itemGuid='Track'/><podcast:remoteItem feedGuid='feed-a'/>",
    );
    let remote = |feed: &str, item: Option<&str>| {
        Entry::new(studio_core::feed::RemoteItem {
            feed_guid: Some(feed.into()),
            item_guid: item.map(str::to_owned),
            ..Default::default()
        })
    };
    let (saved, _) = draft_writer_edit(&source, |f| {
        f.remote_items[1].title = Some("Edited".into());
        f.remote_items.swap(0, 1);
        f.remote_items.push(remote("FEED-A", None));
        f.remote_items.push(remote("feed-a", Some("track")));
    })
    .unwrap();
    assert_eq!(saved.remote_items.len(), 5);
    assert_eq!(saved.remote_items[0].title.as_deref(), Some("Edited"));
    let (saved, _) = draft_writer_edit(&source, |f| f.remote_items.truncate(1)).unwrap();
    assert_eq!(saved.remote_items.len(), 1);
    assert_draft_writer_refusal(
        draft_writer_edit(&source, |f| {
            f.remote_items.push(remote("FEED-A", Some("Track")));
        }),
        "feedGuid and itemGuid",
    );
    let source = draft_writer_source(
        "musicL",
        "<podcast:remoteItem feedGuid='feed-a' itemGuid='Track'/> <podcast:remoteItem feedGuid='feed-b' itemGuid='Track'/>",
    );
    assert_draft_writer_refusal(
        draft_writer_edit(&source, |f| {
            f.remote_items[1].feed_guid = Some(" FEED-A ".into());
        }),
        "feedGuid and itemGuid",
    );
}

#[test]
fn finding_230_unchanged_tracks_keep_both_source_numbers() {
    let numbers =
        "<podcast:episode display='A1'> 08 </podcast:episode><itunes:episode>3</itunes:episode>";
    let source = draft_writer_source(
        "music",
        &format!("<item><guid>one</guid>{numbers}</item><item><guid>two</guid></item>"),
    );
    let (saved, xml) = draft_writer_edit(&source, |f| {
        f.items[0].episode = None;
        f.items[0].itunes_episode = Some("99".into());
        f.items[1].episode = Some("99".into());
        f.items[1].itunes_episode = Some("99".into());
    })
    .unwrap();
    assert_eq!(saved.items[0].episode.as_deref(), Some("08"));
    assert_eq!(saved.items[0].itunes_episode.as_deref(), Some("3"));
    assert_eq!(saved.items[1].episode, None);
    assert_eq!(saved.items[1].itunes_episode, None);
    assert!(xml.contains(numbers));
}

#[test]
fn undo_can_put_back_a_duplicate_track_of_the_hosted_playlist() {
    let track = "<podcast:remoteItem feedGuid='feed-a' itemGuid='Track'/>";
    let source = draft_writer_source("musicL", &format!("{track}{track}"));
    let mut collection = Collection::open_in_memory().unwrap();
    let id = collection.add_feed(None, None).unwrap();
    let draft = studio_core::collection::DraftRow {
        base_version: None,
        base_xml: source.as_bytes().to_vec(),
        draft_xml: source.as_bytes().to_vec(),
    };
    collection.save_draft(id, &draft).unwrap();
    let (mut model, revision) = pipeline::draft_model(&collection, id).unwrap();
    model.remote_items.pop();
    let (mut model, revision) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let again = Entry::new(model.remote_items[0].value.clone());
    model.remote_items.push(again.clone());
    let (mut model, revision) = pipeline::replace_model(&collection, id, &revision, model)
        .expect("ADR 0375 item 5: Undo puts back a removed track");
    assert_eq!(model.remote_items.len(), 2);
    model.remote_items.push(again);
    let error = pipeline::replace_model(&collection, id, &revision, model).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::InvalidModel);
}

#[test]
fn a_draft_save_clears_only_the_unchanged_subcategory_of_a_renamed_category() {
    let source = r#"<rss xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd"><channel>
      <itunes:category text="Arts"><itunes:category text="Books"/></itunes:category>
      <itunes:category text="Arts"><itunes:category text="Design"/></itunes:category>
      <itunes:category text="News"><itunes:category text="Politics"/></itunes:category>
    </channel></rss>"#;
    let s = setup_with(source);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (mut draft, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    draft.categories[0].text = Some("Music".into());
    draft.categories[1].text = Some("Sports".into());
    draft.categories[1].subcategory.as_mut().unwrap().text = Some("Football".into());
    let (saved, _) = pipeline::replace_model(&s.collection, s.feed, &revision, draft).unwrap();
    assert_eq!(saved.categories[0].subcategory, None);
    for (index, text) in [(1, "Football"), (2, "Politics")] {
        assert_eq!(
            saved.categories[index]
                .subcategory
                .as_ref()
                .unwrap()
                .text
                .as_deref(),
            Some(text)
        );
    }
}

#[test]
fn category_merge_preserves_unknown_xml_from_the_matching_side() {
    use std::collections::BTreeMap;

    let source = r#"<rss xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd"><channel>
      <title>Base</title>
      <itunes:category text="Arts" extra="base"><itunes:category text="Books"/><inner/></itunes:category>
      <itunes:category text="Music" extra="draft"><other/></itunes:category>
    </channel></rss>"#;
    let s = setup_with(source);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (mut draft, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    draft.categories[0].subcategory.as_mut().unwrap().text = Some("Design".into());
    draft.categories[1].text = Some("Technology".into());
    pipeline::replace_model(&s.collection, s.feed, &revision, draft).unwrap();
    fs::write(
        s.dir.path().join("album.xml"),
        source
            .replace(">Base<", ">Hosted<")
            .replace("extra=\"base\"", "extra=\"hosted\""),
    )
    .unwrap();
    let (plan, version, revision) =
        pipeline::merge_plan(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    assert_eq!(plan.conflicts, []);
    let merged = pipeline::merge_draft(
        &s.collection,
        s.connector.as_ref(),
        s.feed,
        version.as_str(),
        &revision,
        &BTreeMap::new(),
    )
    .unwrap();
    let xml = String::from_utf8(merged.draft_xml).unwrap();
    assert!(xml.contains(r#"<itunes:category text="Arts" extra="hosted"><itunes:category text="Design"/><inner/></itunes:category>"#));
    assert!(xml.contains(
        r#"<itunes:category text="Technology" extra="draft"><other/></itunes:category>"#
    ));
}

#[test]
fn podcast_merge_preserves_hosted_sequence_and_episode_numbers() {
    let item = |guid: &str, number: &str| {
        format!("<item><guid>{guid}</guid><itunes:episode>{number}</itunes:episode></item>")
    };
    let one = item("one", "1.5");
    let two = item("two", "20");
    let three = item("three", "30");
    let s = setup_with(&draft_writer_source("podcast", &format!("{one}{two}")));
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (mut draft, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    draft.items[1].episode_number_edit = Some("21".into());
    draft.items.insert(
        0,
        Entry::new(Item {
            title: Some("Mine".into()),
            ..Item::default()
        }),
    );
    pipeline::replace_model(&s.collection, s.feed, &revision, draft).unwrap();
    fs::write(
        s.dir.path().join("album.xml"),
        draft_writer_source("podcast", &format!("{three}{two}{one}")),
    )
    .unwrap();
    let (plan, version, revision) =
        pipeline::merge_plan(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    assert_eq!(plan.conflicts, []);
    let merged = pipeline::merge_draft(
        &s.collection,
        s.connector.as_ref(),
        s.feed,
        version.as_str(),
        &revision,
        &std::collections::BTreeMap::new(),
    )
    .unwrap();
    let model = Feed::read(&Document::parse_bytes(&merged.draft_xml).unwrap()).unwrap();
    assert_eq!(model.items[0].title.as_deref(), Some("Mine"));
    let rest = model.items[1..]
        .iter()
        .map(|item| (item.guid.as_deref(), item.itunes_episode.as_deref()))
        .collect::<Vec<_>>();
    assert_eq!(
        rest,
        [
            (Some("three"), Some("30")),
            (Some("two"), Some("21")),
            (Some("one"), Some("1.5"))
        ]
    );
    assert!(model.items.iter().all(|item| item.episode.is_none()));
}

#[test]
fn a_merge_keeps_the_track_number_that_the_user_selected() {
    let item = |guid: &str, number: u8| {
        format!(
            "<item><title>{guid}</title><guid>{guid}</guid><podcast:episode>{number}</podcast:episode></item>"
        )
    };
    let feed = |items: &str| draft_writer_source("music", items);
    let s = setup_with(&feed(&(item("a", 1) + &item("b", 2))));
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.items.swap(0, 1);
        f.items[0].episode = Some("1".into());
        f.items[1].episode = Some("2".into());
    })
    .unwrap();
    fs::write(
        s.dir.path().join("album.xml"),
        feed(&(item("b", 7) + &item("a", 2))),
    )
    .unwrap();
    let (plan, version, revision) =
        pipeline::merge_plan(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let choices: std::collections::BTreeMap<_, _> = plan
        .conflicts
        .iter()
        .map(|field| (field.id.clone(), studio_core::merge::Side::Mine))
        .collect();
    assert_eq!(choices.len(), 1, "{:?}", choices.keys());
    let row = pipeline::merge_draft(
        &s.collection,
        s.connector.as_ref(),
        s.feed,
        version.as_str(),
        &revision,
        &choices,
    )
    .unwrap();
    let merged =
        Feed::read(&Document::parse(&String::from_utf8(row.draft_xml).unwrap()).unwrap()).unwrap();
    assert_eq!(merged.items[0].guid.as_deref(), Some("b"));
    assert_eq!(
        merged.items[0].episode.as_deref(),
        Some("1"),
        "ADR 0370 item 43: the merge keeps the selected value"
    );
}

#[test]
fn finding_230_live_items_keep_source_numbers_when_tracks_move() {
    let source = draft_writer_source(
        "music",
        "<item><guid>one</guid></item><item><guid>two</guid></item><podcast:liveItem><guid>show</guid><podcast:episode>7</podcast:episode></podcast:liveItem>",
    );
    let (saved, _) = draft_writer_edit(&source, |f| {
        f.items.swap(0, 1);
        f.live_items[0].item.episode = None;
        f.live_items[0].item.itunes_episode = Some("99".into());
    })
    .unwrap();
    assert_eq!(saved.items[0].episode.as_deref(), Some("1"));
    assert_eq!(saved.items[1].itunes_episode.as_deref(), Some("2"));
    assert_eq!(saved.live_items[0].item.episode.as_deref(), Some("7"));
    assert_eq!(saved.live_items[0].item.itunes_episode, None);
}

#[test]
fn a_live_item_with_no_stream_does_not_write() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        let mut show = studio_core::live::new_live_item("Show", "2026-11-01T10:00:00Z");
        show.content_links.push(Entry::new(ContentLink {
            href: Some("https://example.com/show".into()),
            label: "Watch".into(),
        }));
        f.live_items.push(Entry::new(show));
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::BadLiveItem);
    assert!(
        error
            .to_string()
            .contains("This show has no stream address.")
    );
    assert_eq!(live(&s), FEED);
    assert_eq!(s.collection.snapshots(s.feed).unwrap(), Vec::new());
}

#[test]
fn a_live_item_with_a_stream_and_no_content_link_writes() {
    let mut s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        let mut show = studio_core::live::new_live_item("Show", "2026-11-01T10:00:00Z");
        show.item.enclosure = Some(Enclosure {
            url: Some("https://example.com/live.mp3".into()),
            media_type: Some("audio/mpeg".into()),
            ..Default::default()
        });
        f.live_items.push(Entry::new(show));
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_or_else(|e| {
        panic!("ADR 0161 item 4: a live item with a stream and no content link must write: {e}")
    });
    assert_ne!(live(&s), FEED);
}

// ---- Show grants (task 033e, ADR 0303 items 46 to 52) ----

/// The start and the end of the show of the grant tests.
const SHOW_START: &str = "2026-11-01T10:00:00Z";
const SHOW_END: &str = "2026-11-01T12:00:00Z";

/// A time during the show, in seconds since the Unix epoch.
fn during_show() -> u64 {
    u64::try_from(studio_core::datetime::parse_time(SHOW_START).unwrap()).unwrap() + 60
}

/// The live value origin of the active app of the grant tests.
const APP_ORIGIN: &str = "wss://example.com";

/// Make an active connected app with a new key (ADR 0110 item 10). Gives its
/// ID.
fn new_app(s: &Setup) -> i64 {
    let secret = loop {
        let mut bytes = [0_u8; 32];
        getrandom::fill(&mut bytes).unwrap();
        if let Ok(secret) = nostr::prelude::SecretKey::from_slice(&bytes) {
            break secret;
        }
    };
    let key = nostr::prelude::Keys::new(secret).public_key().to_hex();
    let (_, code) = studio_core::apps::start_pairing(&s.collection, "Show tool").unwrap();
    studio_core::apps::pair(&s.collection, &code, &key, APP_ORIGIN)
        .unwrap()
        .id
}

/// A draft with a pending live item with a content link.
fn draft_with_show(s: &Setup) -> String {
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let mut show = studio_core::live::new_live_item("Show", SHOW_START);
    show.end = Some(SHOW_END.into());
    show.item.enclosure = Some(Enclosure {
        url: Some("https://example.com/live.mp3".into()),
        media_type: Some("audio/mpeg".into()),
        ..Default::default()
    });
    show.content_links.push(Entry::new(ContentLink {
        href: Some("https://example.com/show".into()),
        label: "Watch".into(),
    }));
    let guid = show.item.guid.clone().unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.live_items.push(Entry::new(show));
    })
    .unwrap();
    guid
}

/// Write a draft with a pending live item and its draft grant. Gives the
/// `guid` of the live item.
fn write_granted_show(s: &mut Setup) -> String {
    let guid = draft_with_show(s);
    let app = new_app(s);
    grant::record(&s.collection, s.feed, app, APP_ORIGIN, 1).unwrap();
    let diff =
        pipeline::diff_at(&s.collection, &s.hosts, &s.library, s.feed, during_show()).unwrap();
    pipeline::write_draft_signed(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        pipeline::LinkCheck::Check(&ScriptedReader::empty()),
        s.feed,
        &diff.id,
        &[],
        during_show(),
        None,
    )
    .unwrap();
    guid
}

fn hosted_feed(s: &Setup) -> Feed {
    Feed::read(&Document::parse(&live(s)).unwrap()).unwrap()
}

fn granted(
    s: &mut Setup,
    guid: &str,
    change: &GrantChange,
    now: u64,
) -> Result<Version, pipeline::PipelineError> {
    let active_grant = grant::grants(&s.collection, s.feed).unwrap()[0].id;
    pipeline::write_granted(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &StreamLive,
        active_grant,
        guid,
        change,
        "Show tool",
        None,
        now,
    )
}

#[test]
fn a_granted_write_refuses_a_hosted_feed_guid_change() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let current = s.connector.read("album.xml").unwrap().unwrap();
    let mut hosted = Feed::read(&Document::parse_bytes(&current.bytes).unwrap()).unwrap();
    hosted.podcast_guid = Some("outside-guid".to_owned());
    let mut doc = Document::parse_bytes(&current.bytes).unwrap();
    hosted.write_hosted(&mut doc, None).unwrap();
    let bytes = doc.write().into_bytes();
    s.connector
        .write("album.xml", &bytes, &Expected::Version(current.version))
        .unwrap();
    let error = granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::GuidChangeRefused);
    assert_eq!(
        error.to_string(),
        "ADR 0249 item 5: a connected app cannot change the feed GUID"
    );
}

#[test]
fn a_granted_go_live_with_a_stream_that_is_not_live_is_refused_and_recorded() {
    // ADR 0162 item 7: the granted change to `live` gets the check of the
    // stream, and the hosted file does not change.
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let before = live(&s);

    let active_grant = grant::grants(&s.collection, s.feed).unwrap()[0].id;
    let error = pipeline::write_granted(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &StreamDown,
        active_grant,
        &guid,
        &GrantChange::GoLive,
        "Show tool",
        None,
        during_show(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::StreamNotLive);
    assert_eq!(
        error.to_string(),
        "Studio cannot go live, because the stream is not live: The stream server answered with status 404."
    );
    assert_eq!(live(&s), before);
    assert!(s.collection.draft(s.feed).unwrap().is_none());
    let active = grant::grant(&s.collection, grant_id(&s)).unwrap().unwrap();
    let writes = grant::writes(&s.collection, active.id).unwrap();
    assert_eq!(
        writes.last().unwrap().cause.as_deref(),
        Some("stream_not_live")
    );

    // The same show goes live when the stream is live.
    granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap();
    assert!(live(&s).contains("status=\"live\""));

    // The change to `ended` has no check.

    let active_grant = grant::grants(&s.collection, s.feed).unwrap()[0].id;
    pipeline::write_granted(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &StreamDown,
        active_grant,
        &guid,
        &GrantChange::End,
        "Show tool",
        None,
        during_show(),
    )
    .unwrap();
    assert!(live(&s).contains("status=\"ended\""));
}

#[test]
fn a_granted_write_refuses_a_live_stream_with_a_different_type() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let before = live(&s);
    let streams = StreamAnswer {
        live: true,
        server_type: Some("audio/aac"),
        cause: None,
    };

    let active_grant = grant::grants(&s.collection, s.feed).unwrap()[0].id;
    let error = pipeline::write_granted(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &streams,
        active_grant,
        &guid,
        &GrantChange::SetLiveValue {
            uri: "wss://example.com/value".to_owned(),
            protocol: "socket.io".to_owned(),
        },
        "Show tool",
        None,
        during_show(),
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "The feed gives MP3, but the stream server sends AAC. Apps cannot play this stream."
    );
    assert_eq!(live(&s), before);
    assert!(s.collection.draft(s.feed).unwrap().is_none());
}

#[test]
fn a_granted_write_makes_no_read_and_gets_no_refusal_of_stage_1() {
    // ADR 0126 item 26. The hosted feed has a tag that names a URL that
    // nothing serves. A write of the user refuses it. A granted write
    // changes no link, makes no read and passes.
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let with_tag = live(&s).replace(
        "<podcast:medium>",
        "<itunes:new-feed-url xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\">https://gone.example/f.xml</itunes:new-feed-url><podcast:medium>",
    );
    fs::write(s.dir.path().join("album.xml"), with_tag).unwrap();
    granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap();
    assert!(live(&s).contains("status=\"live\""));
    assert!(live(&s).contains("https://gone.example/f.xml"));

    edit_title(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let before = live(&s);
    let reader = ScriptedReader::empty();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::BadMoveLink);
    assert_eq!(reader.reads(), ["https://gone.example/f.xml"]);
    assert_eq!(live(&s), before);
}

#[test]
fn granted_writes_go_live_set_the_live_value_and_end_the_show() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let now = during_show();
    granted(&mut s, &guid, &GrantChange::GoLive, now).unwrap();
    assert!(live(&s).contains("status=\"live\""));
    let set = GrantChange::SetLiveValue {
        uri: "wss://example.com/value".into(),
        protocol: "socket.io".into(),
    };
    granted(&mut s, &guid, &set, now + 1).unwrap();
    assert!(live(&s).contains("wss://example.com/value"));
    granted(
        &mut s,
        &guid,
        &GrantChange::RemoveLiveValue { protocol: None },
        now + 2,
    )
    .unwrap();
    assert!(!live(&s).contains("liveValue"));
    granted(&mut s, &guid, &set, now + 3).unwrap();
    granted(&mut s, &guid, &GrantChange::End, now + 4).unwrap();
    let xml = live(&s);
    assert!(xml.contains("status=\"ended\""), "{xml}");
    let expected_end = studio_core::datetime::format_rfc3339(studio_core::datetime::Moment {
        seconds: i64::try_from(now + 4).unwrap(),
        offset_minutes: 0,
    });
    assert!(
        xml.contains(&format!("end=\"{expected_end}\"")),
        "ADR 0304 item 14: a granted end must set the end time in the same write. Fix the granted change."
    );
    assert!(xml.contains(&guid));
    assert!(xml.contains("wss://example.com/value"));
    // Each granted write keeps a snapshot and leaves no draft.
    assert_eq!(s.collection.snapshots(s.feed).unwrap().len(), 6);
    assert!(s.collection.draft(s.feed).unwrap().is_none());

    let record = grant::grant(&s.collection, grant_id(&s)).unwrap().unwrap();
    assert_eq!(record.ended_at, None);
    let changes: Vec<String> = grant::writes(&s.collection, record.id)
        .unwrap()
        .into_iter()
        .map(|w| {
            assert_eq!(w.app_name, "Show tool");
            w.change
        })
        .collect();
    assert_eq!(
        changes,
        [
            "go_live",
            "set_live_value",
            "remove_live_value",
            "set_live_value",
            "end"
        ]
    );
    let error = granted(
        &mut s,
        &guid,
        &GrantChange::RemoveLiveValue { protocol: None },
        now + 5,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::BadStatus);
}

#[test]
fn a_live_value_off_the_origin_of_the_grant_is_refused_and_listed() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let before = live(&s);
    let now = during_show();

    let hint = "ADR 0110 item 26: pipeline::write_granted must refuse this live value with InvalidLiveValue. Call live::check_granted_live_value before the write.";
    for (uri, protocol) in [
        ("wss://evil.example/value", "socket.io"),
        ("ws://example.com/value", "socket.io"),
        ("https://example.com/value", "socket.io"),
        ("wss://example.com:8443/value", "socket.io"),
        ("wss://example.com/value", "socket io"),
        ("wss://example.com/value", ""),
        ("wss://example.com/value", &"p".repeat(33)),
    ] {
        let change = GrantChange::SetLiveValue {
            uri: uri.into(),
            protocol: protocol.into(),
        };
        let error = granted(&mut s, &guid, &change, now).unwrap_err();
        assert_eq!(
            error.kind(),
            PipelineErrorKind::InvalidLiveValue,
            "{uri} {protocol}: {hint}"
        );
    }
    assert_eq!(live(&s), before);
    assert!(s.collection.draft(s.feed).unwrap().is_none());
    let record = grant::grant(&s.collection, grant_id(&s)).unwrap().unwrap();
    let list = grant::writes(&s.collection, record.id).unwrap();
    assert_eq!(
        list.len(),
        7,
        "each refused write must add an entry (ADR 0110 item 43)"
    );
    assert!(
        list.iter()
            .all(|w| w.cause.as_deref() == Some("live_value_invalid"))
    );
    assert!(
        list.iter()
            .all(|w| w.change == "set_live_value" && w.app_name == "Show tool")
    );
    // A value on the origin is written.
    let ok = GrantChange::SetLiveValue {
        uri: "wss://example.com/value".into(),
        protocol: "socket.io".into(),
    };
    granted(&mut s, &guid, &ok, now + 1).unwrap();
    assert!(live(&s).contains("wss://example.com/value"));
}

#[test]
fn a_refused_granted_write_adds_its_cause_to_the_list_of_granted_writes() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let record = grant::grant(&s.collection, grant_id(&s)).unwrap().unwrap();
    // A draft with changes.
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Changed".into())).unwrap();
    let error = granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::DraftOpen);
    // A removed feed grant is not active.
    let end = u64::try_from(studio_core::datetime::parse_time(SHOW_END).unwrap()).unwrap();
    grant::end(
        &s.collection,
        record.id,
        i64::try_from(end).unwrap(),
        "user_removed",
    )
    .unwrap();
    let error = granted(&mut s, &guid, &GrantChange::GoLive, end + 24 * 3600 + 1).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::GrantNotActive);
    let list = grant::writes(&s.collection, record.id).unwrap();
    let causes: Vec<_> = list.iter().map(|w| w.cause.as_deref()).collect();
    assert_eq!(
        causes,
        [Some("draft_with_changes"), Some("grant_ended")],
        "ADR 0110 item 43: a refused granted write must add its cause. Call grant::add_refusal in write_granted."
    );
    assert!(
        list.iter()
            .all(|w| w.app_name == "Show tool" && w.change == "go_live")
    );
}

#[test]
fn an_active_grant_and_a_draft_with_changes_give_grant_blocked_by_draft() {
    let mut s = setup();
    let _guid = write_granted_show(&mut s);
    let hosted = live(&s).into_bytes();
    let blocked = |s: &Setup, now: u64| {
        pipeline::grant_blocked_by_draft(&s.collection, s.feed, &hosted, now).unwrap()
    };
    assert_eq!(blocked(&s, during_show()), None, "no draft");
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    assert_eq!(blocked(&s, during_show()), None, "a draft with no change");
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Changed".into())).unwrap();
    let found = blocked(&s, during_show()).expect("the state grant_blocked_by_draft");
    assert_eq!(
        found.state, "grant_blocked_by_draft",
        "ADR 0110 item 42: the feed state must give grant_blocked_by_draft"
    );
    assert_eq!(found.app_name, "Show tool");
    assert_eq!(found.show_title, None);
    assert_eq!(found.start, None);
    let end = u64::try_from(studio_core::datetime::parse_time(SHOW_END).unwrap()).unwrap();
    assert!(
        blocked(&s, end + 24 * 3600 + 1).is_some(),
        "a feed grant has no time limit"
    );
    // An ended grant gives no state.
    let record = grant::grant(&s.collection, grant_id(&s)).unwrap().unwrap();
    grant::end(&s.collection, record.id, 1, "user_removed").unwrap();
    assert_eq!(blocked(&s, during_show()), None);
}

#[test]
fn a_change_of_the_title_with_a_granted_write_gives_not_covered() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let before = live(&s);
    let snapshots = s.collection.snapshots(s.feed).unwrap().len();

    let active_grant = grant::grants(&s.collection, s.feed).unwrap()[0].id;
    let error = pipeline::write_granted_edit(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        active_grant,
        &guid,
        |feed| {
            feed.live_items[0].value.status = Some("live".into());
            feed.title = Some("Album (Live)".into());
            Ok(())
        },
        during_show(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::NotCovered);
    assert_eq!(live(&s), before);
    assert_eq!(s.collection.snapshots(s.feed).unwrap().len(), snapshots);
    // The draft of the grant goes out.
    assert!(s.collection.draft(s.feed).unwrap().is_none());
    assert_eq!(s.collection.signing_plan(s.feed).unwrap(), None);
}

#[test]
fn a_granted_write_while_the_user_has_a_changed_draft_gives_draft_open() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let before = live(&s);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.title = Some("Album (Deluxe)".into());
    })
    .unwrap();
    let draft = s.collection.draft(s.feed).unwrap();
    let error = granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::DraftOpen);
    assert_eq!(s.collection.draft(s.feed).unwrap(), draft);
    assert_eq!(live(&s), before);
}

#[test]
fn a_host_operation_blocks_a_granted_write_and_an_empty_draft_goes_out() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);

    // A draft with the bytes of the hosted file and nothing else goes out.
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap();
    assert!(s.collection.draft(s.feed).unwrap().is_none());

    // A host operation is also a change.
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            s.collection.feed(s.feed).unwrap().connector_id.unwrap(),
            "old.mp3",
        )
        .unwrap();
    let error = granted(&mut s, &guid, &GrantChange::End, during_show()).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::DraftOpen);
    assert_eq!(s.collection.draft_operations(s.feed).unwrap().len(), 1);
}

#[test]
fn a_bad_status_change_and_a_locked_vault_leave_no_draft() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let error = granted(&mut s, &guid, &GrantChange::End, during_show()).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::BadStatus);
    assert!(s.collection.draft(s.feed).unwrap().is_none());

    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    let mut locked = Hosts::new();
    locked.insert_locked(connector_id);

    let active_grant = grant::grants(&s.collection, s.feed).unwrap()[0].id;
    let error = pipeline::write_granted(
        &mut s.collection,
        &locked,
        &s.library,
        &PassAll,
        &StreamLive,
        active_grant,
        &guid,
        &GrantChange::GoLive,
        "Show tool",
        None,
        during_show(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::VaultLocked);
    assert!(s.collection.draft(s.feed).unwrap().is_none());
    assert!(live(&s).contains("status=\"pending\""));
}

#[test]
fn a_user_write_that_removes_a_live_item_keeps_the_feed_grant() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.live_items.clear()).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    let record = grant::grant(&s.collection, grant_id(&s)).unwrap().unwrap();
    assert!(record.ended_at.is_none());
    let error = granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::NoItem);
}

const OLD: &str = "https://music.example/old.png";
const OTHER: &str = "https://music.example/other.png";
const NEW: &str = "https://music.example/new.png";

fn rss_image(url: &str) -> RssImage {
    RssImage {
        url: Some(url.into()),
        title: Some("Cover title".into()),
        ..RssImage::default()
    }
}

/// Give the draft the cover tags, send the model with `image` changed by
/// `change`, and give the model that the draft has afterwards.
fn save_cover(rss: Option<RssImage>, image: Option<&str>, change: impl FnOnce(&mut Feed)) -> Feed {
    let s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.rss_image = rss;
        f.image = image.map(str::to_owned);
    })
    .unwrap();
    let (mut sent, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    change(&mut sent);
    pipeline::replace_model(&s.collection, s.feed, &revision, sent).unwrap();
    pipeline::draft_model(&s.collection, s.feed).unwrap().0
}

#[test]
fn a_demu_draft_keeps_only_the_rss_image_for_a_new_cover() {
    let saved = save_cover(Some(rss_image(OLD)), None, |f| f.image = Some(NEW.into()));
    assert_eq!(saved.image, None);
    assert_eq!(saved.rss_image, Some(rss_image(NEW)));
}

#[test]
fn a_draft_with_only_itunes_image_gets_the_new_address_there() {
    let saved = save_cover(None, Some(OLD), |f| f.image = Some(NEW.into()));
    assert_eq!(saved.image.as_deref(), Some(NEW));
    assert_eq!(saved.rss_image, None);
}

#[test]
fn a_draft_with_both_tags_gets_the_new_address_in_both() {
    let saved = save_cover(Some(rss_image(OLD)), Some(OLD), |f| {
        f.image = Some(NEW.into());
    });
    assert_eq!(saved.image.as_deref(), Some(NEW));
    assert_eq!(saved.rss_image, Some(rss_image(NEW)));
}

#[test]
fn a_draft_with_two_addresses_keeps_both_when_image_does_not_change() {
    let saved = save_cover(Some(rss_image(OTHER)), Some(OLD), |_| {});
    assert_eq!(saved.image.as_deref(), Some(OLD));
    assert_eq!(saved.rss_image, Some(rss_image(OTHER)));
}

#[test]
fn the_rss_address_in_image_gives_both_tags_that_address() {
    let saved = save_cover(Some(rss_image(OTHER)), Some(OLD), |f| {
        f.image = Some(OTHER.into());
    });
    assert_eq!(saved.image.as_deref(), Some(OTHER));
    assert_eq!(saved.rss_image, Some(rss_image(OTHER)));
}

#[test]
fn a_draft_with_no_cover_tag_gets_itunes_image_for_a_new_cover() {
    let saved = save_cover(None, None, |f| f.image = Some(NEW.into()));
    assert_eq!(saved.image.as_deref(), Some(NEW));
    assert_eq!(saved.rss_image, None);
}

#[test]
fn an_empty_image_removes_both_cover_tags() {
    let saved = save_cover(Some(rss_image(OLD)), Some(OLD), |f| {
        f.image = Some(String::new());
    });
    assert_eq!(saved.image, None);
    assert_eq!(saved.rss_image, None);
}

#[test]
fn an_empty_image_removes_the_rss_image_of_a_demu_draft() {
    let saved = save_cover(Some(rss_image(OLD)), None, |f| {
        f.image = Some(String::new());
    });
    assert_eq!(saved.image, None);
    assert_eq!(saved.rss_image, None);
}

#[test]
fn a_demu_draft_with_no_image_does_not_change() {
    let saved = save_cover(Some(rss_image(OLD)), None, |f| f.image = None);
    assert_eq!(saved.image, None);
    assert_eq!(saved.rss_image, Some(rss_image(OLD)));
}

/// Give the draft the explicit texts, send the model changed by `change`,
/// and give the model that the draft has afterwards.
fn save_explicit(
    channel: Option<&str>,
    item: Option<&str>,
    change: impl FnOnce(&mut Feed),
) -> Feed {
    let s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.explicit = channel.map(str::to_owned);
        f.items[0].explicit = item.map(str::to_owned);
    })
    .unwrap();
    let (mut sent, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    change(&mut sent);
    pipeline::replace_model(&s.collection, s.feed, &revision, sent).unwrap();
    pipeline::draft_model(&s.collection, s.feed).unwrap().0
}

fn send_channel(value: &str) -> impl FnOnce(&mut Feed) {
    let value = value.to_owned();
    move |f| f.explicit = Some(value)
}

#[test]
fn a_sent_boolean_over_a_yes_or_no_draft_keeps_the_form_of_the_draft() {
    let saved = save_explicit(Some("no"), None, send_channel("true"));
    assert_eq!(saved.explicit.as_deref(), Some("yes"));
    let saved = save_explicit(Some("Yes"), None, send_channel("false"));
    assert_eq!(saved.explicit.as_deref(), Some("No"));
    let saved = save_explicit(Some(" YES "), None, send_channel("false"));
    assert_eq!(saved.explicit.as_deref(), Some("No"));
    let saved = save_explicit(Some("nO"), None, send_channel("true"));
    assert_eq!(saved.explicit.as_deref(), Some("yes"));
}

#[test]
fn a_sent_boolean_keeps_its_value_over_another_form_or_no_draft_value() {
    let saved = save_explicit(Some("false"), None, send_channel("true"));
    assert_eq!(saved.explicit.as_deref(), Some("true"));
    let saved = save_explicit(None, None, send_channel("true"));
    assert_eq!(saved.explicit.as_deref(), Some("true"));
}

#[test]
fn the_explicit_of_an_item_follows_the_same_rules() {
    let saved = save_explicit(None, Some("no"), |f| {
        f.items[0].explicit = Some("true".into());
    });
    assert_eq!(saved.items[0].explicit.as_deref(), Some("yes"));
    let saved = save_explicit(None, Some("Yes"), |f| {
        f.items[0].explicit = Some("false".into());
    });
    assert_eq!(saved.items[0].explicit.as_deref(), Some("No"));
    let saved = save_explicit(None, Some("false"), |f| {
        f.items[0].explicit = Some("true".into());
    });
    assert_eq!(saved.items[0].explicit.as_deref(), Some("true"));
}

#[test]
fn a_new_item_keeps_its_sent_explicit() {
    let saved = save_explicit(None, Some("no"), |f| {
        f.items.push(Entry::new(Item {
            explicit: Some("true".into()),
            ..Item::default()
        }));
    });
    assert_eq!(saved.items[1].explicit.as_deref(), Some("true"));
    assert_eq!(saved.items[0].explicit.as_deref(), Some("no"));
}

#[test]
fn a_sent_null_removes_the_explicit_and_adds_none() {
    let saved = save_explicit(Some("no"), Some("no"), |f| {
        f.explicit = None;
        f.items[0].explicit = None;
    });
    assert_eq!(saved.explicit, None);
    assert_eq!(saved.items[0].explicit, None);
    let saved = save_explicit(None, None, |_| {});
    assert_eq!(saved.explicit, None);
    assert_eq!(saved.items[0].explicit, None);
}

// ---- Nostr keys (task 051a, ADR 0074) ----

/// The hexadecimal key and the `npub` of one test key.
fn test_key() -> (String, String) {
    let parts = studio_core::nostr_events::secret_key_parts(&"01".repeat(32)).unwrap();
    let npub = studio_core::nostr_events::key_ids(&parts.public_key)
        .unwrap()
        .npub;
    (parts.public_key, npub)
}

/// A feed with one person key, one feed key and one track person.
fn key_feed(person_key: &str, feed_key: &str) -> String {
    FEED.replace(
        "    <podcast:medium>",
        &format!(
            "    <podcast:person role=\"artist\" npub=\"{person_key}\">Ann</podcast:person>
    <podcast:txt purpose=\"npub\">{feed_key}</podcast:txt>
    <podcast:medium>"
        ),
    )
}

fn draft_xml(s: &Setup) -> String {
    String::from_utf8(s.collection.draft(s.feed).unwrap().unwrap().draft_xml).unwrap()
}

/// Start a draft of `feed_xml`, send the model changed by `change`, and
/// give the setup.
fn save_keys(feed_xml: &str, change: impl FnOnce(&mut Feed)) -> Setup {
    let s = setup_with(feed_xml);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (mut sent, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    change(&mut sent);
    pipeline::replace_model(&s.collection, s.feed, &revision, sent).unwrap();
    s
}

#[test]
fn a_sent_hexadecimal_key_of_a_new_person_becomes_the_npub() {
    let (hex, npub) = test_key();
    let s = save_keys(FEED, |f| {
        f.persons.push(Entry::new(studio_core::feed::Person {
            name: "Ann".into(),
            npub: Some(hex),
            ..Default::default()
        }));
    });
    let (saved, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    assert_eq!(saved.persons[0].npub.as_deref(), Some(npub.as_str()));
}

#[test]
fn a_sent_nprofile_in_the_feed_key_becomes_the_npub() {
    let (hex, npub) = test_key();
    let key = nostr::prelude::PublicKey::from_hex(&hex).unwrap();
    let nprofile = nostr::nips::nip19::ToBech32::to_bech32(&nostr::nips::nip19::Nip19Profile::new(
        key,
        Vec::new(),
    ))
    .unwrap();
    let s = save_keys(&key_feed(&npub, "old"), |f| {
        f.txts[0].value.value = nprofile;
    });
    let (saved, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    assert_eq!(saved.txts[0].value.value, npub);
}

#[test]
fn a_key_that_the_user_did_not_change_stays_as_it_is_also_when_it_is_bad() {
    let (hex, npub) = test_key();
    // The hexadecimal form is valid but is not the `npub` form.
    let s = save_keys(&key_feed(&hex, "bad key"), |f| {
        f.title = Some("Album 2".into());
    });
    let (saved, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    assert_eq!(saved.persons[0].npub.as_deref(), Some(hex.as_str()));
    assert_eq!(saved.txts[0].value.value, "bad key");
    assert_eq!(saved.bad_keys(Language::En).len(), 2);
    assert_ne!(hex, npub);
}

#[test]
fn an_edit_of_one_person_key_changes_only_that_attribute() {
    let (hex, npub) = test_key();
    let before = key_feed("old", &npub);
    let s = save_keys(&before, |f| f.persons[0].npub = Some(hex));
    assert_eq!(
        draft_xml(&s),
        before.replace("npub=\"old\"", &format!("npub=\"{npub}\""))
    );
}

#[test]
fn the_write_refuses_a_new_bad_key_but_not_a_bad_key_of_the_hosted_feed() {
    let (_, npub) = test_key();
    let hosted = key_feed("hosted bad", &npub);
    let mut s = save_keys(&hosted, |f| f.title = Some("Album 2".into()));
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .expect("a hosted bad key does not stop the write");

    let mut s = save_keys(&hosted, |f| f.persons[0].npub = Some("new bad".into()));
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .expect_err("a new bad key stops the write");
    assert_eq!(error.kind(), PipelineErrorKind::BadKey);
    assert!(error.to_string().contains("persons/0/npub"));
}

// ---- A feed with no host (task 046a, ADR 0067) ----

/// A local HTTP server that gives one feed file. It records each request
/// as the method and the path.
struct FeedServer {
    address: String,
    body: Arc<Mutex<Vec<u8>>>,
    requests: Arc<Mutex<Vec<String>>>,
}

fn feed_server(body: &str) -> FeedServer {
    use std::io::Write;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let body = Arc::new(Mutex::new(body.as_bytes().to_vec()));
    let requests = Arc::new(Mutex::new(Vec::new()));
    let (served, seen) = (body.clone(), requests.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut head = [0_u8; 4096];
            let Ok(length) = stream.read(&mut head) else {
                continue;
            };
            let text = String::from_utf8_lossy(&head[..length]).into_owned();
            let mut line = text.lines().next().unwrap_or("").split(' ');
            let request = format!(
                "{} {}",
                line.next().unwrap_or(""),
                line.next().unwrap_or("")
            );
            seen.lock().unwrap().push(request);
            let bytes = served.lock().unwrap().clone();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/rss+xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                bytes.len()
            );
            let _ = stream.write_all(&bytes);
        }
    });
    FeedServer {
        address,
        body,
        requests,
    }
}

struct PublicSetup {
    dir: tempfile::TempDir,
    collection: Collection,
    hosts: Hosts,
    library: Library,
    web: studio_core::web::Web,
    server: FeedServer,
    feed: FeedId,
    target: ConnectorId,
    xml: String,
}

fn public_setup() -> PublicSetup {
    public_setup_with_folder(false)
}

fn public_setup_with_folder(initial_folder: bool) -> PublicSetup {
    let dir = tempfile::tempdir().unwrap();
    let probe = feed_server("");
    let url = format!("{}/album.xml", probe.address);
    let xml = MOVE_FEED.replace("https://a.example/album.xml", &url);
    *probe.body.lock().unwrap() = xml.as_bytes().to_vec();
    let web = studio_core::web::Web::new();
    let mut collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
    let folder = LocalFolder::new(dir.path().join("target"), Some("https://b.example".into()));
    let target = collection
        .add_connector(LocalFolder::KIND, "B", &folder.config(), None)
        .unwrap();
    let mut hosts = Hosts::new();
    hosts.insert(target, Box::new(folder));
    let library = Library::open(dir.path().join("library")).unwrap();
    collection
        .set_setting("library_root", &serde_json::json!(library.root()))
        .unwrap();
    let feed = collection.add_feed(Some(&url), None).unwrap();
    if initial_folder {
        collection.set_feed_folder(feed, "album").unwrap();
    }
    pipeline::refresh_public(&mut collection, &web, feed).unwrap();
    if !initial_folder {
        collection.set_feed_folder(feed, "album").unwrap();
    }
    library
        .write_feed_xml("album", "album.xml", xml.as_bytes())
        .unwrap();
    probe.requests.lock().unwrap().clear();
    PublicSetup {
        dir,
        collection,
        hosts,
        library,
        web,
        server: probe,
        feed,
        target,
        xml,
    }
}

fn public_edit(s: &PublicSetup) {
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.title = Some("Album (Deluxe)".into());
    })
    .unwrap();
}

fn public_write(s: &mut PublicSetup, id: &DiffId) -> Result<Version, pipeline::PipelineError> {
    // A move serves the draft at the new address (ADR 0126 item 15).
    let reader = match s.collection.draft_feed_move(s.feed).unwrap() {
        Some(moved) => {
            let url = s
                .hosts
                .get(moved.connector_id)
                .unwrap()
                .public_url(&moved.path);
            match url {
                Some(url) => destination_reader(&s.collection, s.feed, &url),
                None => ScriptedReader::empty(),
            }
        }
        None => ScriptedReader::empty(),
    };
    pipeline::write_public_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        &s.web,
        s.feed,
        id,
    )
}

#[test]
fn a_public_draft_has_the_release_folder_xml_as_its_base() {
    let s = public_setup();
    let row = s.collection.feed(s.feed).unwrap();
    let draft = pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    assert_eq!(draft.base_xml, s.xml.as_bytes());
    assert_eq!(draft.draft_xml, s.xml.as_bytes());
    assert_eq!(draft.base_version, row.last_version);
    assert!(draft.base_version.is_some());
}

#[test]
fn a_public_draft_refuses_a_feed_with_a_host_and_a_different_release_folder_xml() {
    let s = setup();
    let error = pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Conflict);
    assert!(error.to_string().contains("has a file host"));

    let p = public_setup();
    p.library
        .write_feed_xml("album", "album.xml", b"<rss/>")
        .unwrap();
    let error = pipeline::start_public_draft(&p.collection, &p.library, p.feed).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::FolderNotRead);
    assert!(error.to_string().contains("different feed XML"));
    assert!(p.collection.draft(p.feed).unwrap().is_none());
    assert_eq!(
        p.library.read_feed_xml("album", "album.xml").unwrap(),
        b"<rss/>"
    );
}

#[test]
fn the_diff_of_a_public_draft_gives_the_unified_diff_and_no_move() {
    let s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    public_edit(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(diff.changed);
    assert!(diff.unified.contains("+    <title>Album (Deluxe)</title>"));
    assert!(diff.feed_move.is_none());
    assert_eq!(diff.blocked.len(), 0);
}

#[test]
fn the_write_of_a_public_draft_with_no_host_choice_refuses_with_read_only() {
    let mut s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    public_edit(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = public_write(&mut s, &diff.id).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::ReadOnly);
    assert!(error.to_string().contains("choose a file host"));
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::ReadOnly);
}

#[test]
fn a_host_choice_of_a_public_draft_gives_the_path_the_self_link_and_a_move_with_no_method() {
    let s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.target).unwrap();
    let chosen = s.collection.draft_feed_move(s.feed).unwrap().unwrap();
    assert_eq!(chosen.connector_id, s.target);
    assert_eq!(chosen.path, "album/album.xml");
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml).unwrap()).unwrap();
    assert_eq!(feed.self_url(), Some("https://b.example/album/album.xml"));
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let moved = diff.feed_move.unwrap();
    assert_eq!(moved.method, pipeline::FeedMoveMethod::None);
    assert_eq!(moved.method.as_str(), "none");
    assert_eq!(moved.path, "album/album.xml");
    assert_eq!(
        moved.url.as_deref(),
        Some("https://b.example/album/album.xml")
    );
    assert_eq!(
        moved.from_url,
        s.collection.feed(s.feed).unwrap().public_url
    );
}

#[test]
fn a_host_choice_on_a_target_with_a_file_at_the_path_gives_file_exists() {
    let s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    s.collection
        .put_host_file(s.target, "album/album.xml", 1, &Stamp::new("1"))
        .unwrap();
    let error =
        pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.target).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::FileExists);
}

#[test]
fn clear_feed_host_removes_the_move_and_gives_the_self_link_of_the_base() {
    let s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.target).unwrap();
    pipeline::clear_feed_host(&s.collection, s.feed).unwrap();
    assert!(s.collection.draft_feed_move(s.feed).unwrap().is_none());
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(draft.draft_xml, draft.base_xml);
}

#[test]
fn the_write_of_a_moved_public_draft_puts_the_feed_on_the_target_and_nothing_at_the_address() {
    let mut s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    public_edit(&s);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.target).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(
        announced(&diff)
            .iter()
            .map(|(url, _)| url.as_str())
            .collect::<Vec<_>>(),
        [format!("{}/album.xml", s.server.address).as_str()],
        "ADR 0189 item 1: use the address before the move. Fix: select from_url.",
    );
    s.server.requests.lock().unwrap().clear();
    let version = public_write(&mut s, &diff.id).unwrap();

    let on_target = fs::read_to_string(s.dir.path().join("target/album/album.xml")).unwrap();
    assert!(on_target.contains("Album (Deluxe)"));
    assert!(on_target.contains("href=\"https://b.example/album/album.xml\""));
    let requests = s.server.requests.lock().unwrap().clone();
    assert_ne!(requests.len(), 0);
    assert!(
        requests.iter().all(|r| r == "GET /album.xml"),
        "the old address gets only reads: {requests:?}"
    );
    let row = s.collection.feed(s.feed).unwrap();
    assert_eq!(row.connector_id, Some(s.target));
    assert_eq!(row.path.as_deref(), Some("album/album.xml"));
    assert_eq!(
        row.public_url.as_deref(),
        Some("https://b.example/album/album.xml")
    );
    assert_eq!(row.files_connector_id, Some(s.target));
    assert_eq!(row.last_version, Some(version));
    assert_eq!(
        row.podcast_guid.as_deref(),
        Some("917393e3-1b1e-5cef-ace4-edaa54e1f810")
    );
    assert_eq!(s.collection.item_guids(s.feed).unwrap(), ["track-1"]);
    assert!(s.collection.draft(s.feed).unwrap().is_none());
    assert!(s.collection.draft_feed_move(s.feed).unwrap().is_none());
    let in_library = fs::read(s.library.path("album", "album.xml")).unwrap();
    assert_eq!(in_library, on_target.as_bytes());
    assert_eq!(
        deferred(&s.collection, s.feed).len(),
        1,
        "The folder write keeps the announcement of the address before the move."
    );
}

#[test]
fn a_moved_public_draft_that_fails_stage_2_keeps_a_placed_file_and_the_next_write_replaces_it() {
    let mut s = public_setup();
    let snapshots = s.collection.snapshots(s.feed).unwrap();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    public_edit(&s);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.target).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    // ADR 0126 item 14: the destination serves nothing, so stage 2 refuses.
    let reader = ScriptedReader::empty();
    let error = pipeline::write_public_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        &s.web,
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::BadMoveLink, "{error}");
    assert_eq!(reader.waits(), 2);
    let target_file = s.dir.path().join("target/album/album.xml");
    assert!(
        fs::read_to_string(&target_file)
            .unwrap()
            .contains("Album (Deluxe)")
    );
    assert!(s.collection.feed(s.feed).unwrap().connector_id.is_none());
    assert!(s.collection.draft_feed_move(s.feed).unwrap().is_some());
    assert_eq!(
        s.collection.snapshots(s.feed).unwrap(),
        snapshots,
        "ADR 0370 item 22. Keep the first public snapshot after the failed move."
    );
    assert!(
        s.collection
            .is_placed_feed_file(s.target, "album/album.xml", s.feed)
            .unwrap()
    );

    // A repair changes the bytes. The next write replaces the placed file.
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.title = Some("Album (Repaired)".into());
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    public_write(&mut s, &diff.id).unwrap();
    assert!(
        fs::read_to_string(&target_file)
            .unwrap()
            .contains("Album (Repaired)")
    );
    assert_eq!(
        s.collection.feed(s.feed).unwrap().connector_id,
        Some(s.target)
    );
    assert!(
        !s.collection
            .is_placed_feed_file(s.target, "album/album.xml", s.feed)
            .unwrap()
    );
}

#[test]
fn a_public_file_that_changed_after_the_draft_started_gives_conflict_and_writes_nothing() {
    let mut s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    public_edit(&s);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.target).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    *s.server.body.lock().unwrap() = s.xml.replace("Album", "Changed").into_bytes();
    let error = public_write(&mut s, &diff.id).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Conflict);
    assert!(!s.dir.path().join("target/album/album.xml").exists());
    assert!(s.collection.feed(s.feed).unwrap().connector_id.is_none());

    // ADR 0370 item 38: the user merges the edits into the public file, and
    // the write then passes.
    let (plan, version, revision) =
        pipeline::merge_plan_public(&s.collection, &s.web, s.feed).unwrap();
    assert_eq!(plan.conflicts.len(), 1);
    assert_eq!(plan.conflicts[0].id, "title");
    let choices = [("title".to_owned(), studio_core::merge::Side::Mine)].into();
    pipeline::merge_draft_public(
        &s.collection,
        &s.web,
        s.feed,
        version.as_str(),
        &revision,
        &choices,
    )
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    public_write(&mut s, &diff.id).unwrap();
    let written = fs::read_to_string(s.dir.path().join("target/album/album.xml")).unwrap();
    assert!(written.contains("Album (Deluxe)"), "{written}");
}

#[test]
fn a_write_of_a_public_draft_needs_the_web_of_the_caller() {
    let mut s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.target).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::ReadOnly);
    assert!(!s.dir.path().join("target/album/album.xml").exists());
}

#[test]
fn an_upload_of_a_public_draft_goes_to_the_target_after_the_host_choice() {
    let mut s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    s.collection
        .add_library_file(
            s.feed,
            "cover.jpg",
            11,
            Some("abc"),
            "image/jpeg",
            true,
            None,
            None,
        )
        .unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| {
        f.image = Some("https://b.example/album/cover.jpg".into());
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 0);
    assert_eq!(diff.blocked.len(), 0);
    let error = public_write(&mut s, &diff.id).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::ReadOnly);

    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.target).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.blocked.len(), 0);
    assert_eq!(diff.operations.len(), 1);
    assert_eq!(diff.operations[0].kind, OperationKind::Upload);
    assert_eq!(diff.operations[0].connector_id, s.target);
    assert_eq!(diff.operations[0].path, "album/cover.jpg");
}

#[test]
fn a_linked_draft_with_the_same_bytes_on_the_host_takes_the_version_of_the_host() {
    let s = public_setup();
    let draft = pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.target).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let host = LocalFolder::new(dir.path(), Some("https://c.example".into()));
    let written = host
        .write("album.xml", &draft.base_xml, &Expected::Absent)
        .unwrap();
    let linked = s
        .collection
        .add_connector(LocalFolder::KIND, "C", &host.config(), None)
        .unwrap();
    s.collection
        .set_feed_connector(s.feed, linked, "album.xml")
        .unwrap();
    pipeline::rebase_linked_draft(&s.collection, &host, s.feed).unwrap();
    assert!(s.collection.draft_feed_move(s.feed).unwrap().is_none());
    let kept = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(kept.base_version, Some(written));
    assert_eq!(kept.draft_xml, kept.base_xml);
}

#[test]
fn a_linked_draft_with_different_bytes_on_the_host_gives_a_conflict_at_the_write() {
    let mut s = public_setup();
    let draft = pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    public_edit(&s);
    let dir = tempfile::tempdir().unwrap();
    let host = LocalFolder::new(dir.path(), Some("https://c.example".into()));
    host.write(
        "album.xml",
        b"<rss version=\"2.0\"><channel/></rss>",
        &Expected::Absent,
    )
    .unwrap();
    let linked = s
        .collection
        .add_connector(LocalFolder::KIND, "C", &host.config(), None)
        .unwrap();
    let mut hosts = Hosts::new();
    hosts.insert(linked, Box::new(host));
    s.collection
        .set_feed_connector(s.feed, linked, "album.xml")
        .unwrap();
    pipeline::rebase_linked_draft(&s.collection, hosts.get(linked).unwrap(), s.feed).unwrap();
    let kept = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(kept.base_version, draft.base_version);
    let diff = pipeline::diff(&s.collection, &hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Conflict);
}

#[test]
fn a_granted_write_of_a_feed_with_no_connector_stays_refused() {
    let mut s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();

    let active_grant = -1;
    let result = pipeline::write_granted(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &StreamLive,
        active_grant,
        "live-1",
        &GrantChange::GoLive,
        "Show tool",
        None,
        time_now(),
    );
    assert!(result.is_err());
    assert!(!s.dir.path().join("target").exists());
}

/// The address of `plain` with the OP3 prefix of a feed (ADR 0076).
fn op3_form(plain: &str) -> String {
    format!(
        "https://op3.dev/e,pg=917393e3-1b1e-5cef-ace4-edaa54e1f810/{}",
        plain.strip_prefix("https://").unwrap_or(plain)
    )
}

/// Give the draft of `s` an item whose enclosure has the OP3 prefix and
/// the planned address of a library file.
fn reference_planned_with_prefix(s: &Setup, file_id: LibraryFileId) -> inventory::PlannedPath {
    let feed_row = s.collection.feed(s.feed).unwrap();
    let file = s.collection.library_file(file_id).unwrap();
    let planned = inventory::planned_path(&s.collection, &s.hosts, &feed_row, &file).unwrap();
    let url = op3_form(planned.url.as_deref().unwrap());
    let item = Item {
        title: Some(file.path.clone()),
        enclosure: Some(Enclosure {
            url: Some(url),
            length: Some(file.size.to_string()),
            media_type: Some(file.media_type.clone()),
        }),
        ..Item::default()
    };
    pipeline::edit_draft(&s.collection, s.feed, move |f| {
        f.items.push(Entry::new(item));
    })
    .unwrap();
    planned
}

#[test]
fn the_plan_of_the_write_finds_a_prefixed_enclosure_by_its_plain_address() {
    let s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let imported = import_file(&s, "01.mp3", b"one");
    let planned = reference_planned_with_prefix(&s, imported.library_file_id);

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 1);
    assert_eq!(diff.operations[0].kind, OperationKind::Upload);
    assert_eq!(diff.operations[0].url, planned.url);
}

#[test]
fn library_file_in_use_finds_a_file_that_a_prefixed_enclosure_refers_to() {
    let s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let imported = import_file(&s, "01.mp3", b"one");
    let file = s.collection.library_file(imported.library_file_id).unwrap();
    assert!(!pipeline::library_file_in_use(&s.collection, &s.hosts, &file).unwrap());

    reference_planned_with_prefix(&s, imported.library_file_id);
    assert!(pipeline::library_file_in_use(&s.collection, &s.hosts, &file).unwrap());
}

#[test]
fn the_deletion_check_blocks_a_file_that_a_prefixed_enclosure_refers_to() {
    let s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.connector
        .write("song.mp3", b"song", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();
    let song_url = op3_form(&s.connector.public_url("song.mp3").unwrap());
    pipeline::edit_draft(&s.collection, s.feed, move |f| {
        f.items.push(Entry::new(Item {
            enclosure: Some(Enclosure {
                url: Some(song_url),
                length: Some("4".into()),
                media_type: Some("audio/mpeg".into()),
            }),
            ..Item::default()
        }));
    })
    .unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "song.mp3",
        )
        .unwrap();

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations, Vec::new());
    assert_eq!(diff.blocked.len(), 1);
    assert_eq!(diff.blocked[0].path, "song.mp3");
    assert_eq!(diff.blocked[0].feed_titles, ["Album".to_owned()]);
}

#[test]
fn a_delete_for_a_file_that_a_different_feed_refers_to_with_a_prefix_does_not_delete_it() {
    let mut s = setup();
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.connector
        .write("shared/song.mp3", b"song", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();
    let song_url = op3_form(&s.connector.public_url("shared/song.mp3").unwrap());

    // A second feed of the library refers to the shared file with the
    // OP3 prefix.
    let second = pipeline::new_feed(
        &mut s.collection,
        s.connector.as_ref(),
        connector_id,
        "second.xml",
        "Second Album",
        "Second Artist",
        "music",
    )
    .unwrap();
    s.collection.set_feed_folder(second, "second").unwrap();
    pipeline::edit_draft(&s.collection, second, move |f| {
        f.items.push(Entry::new(Item {
            enclosure: Some(Enclosure {
                url: Some(song_url),
                length: Some("4".into()),
                media_type: Some("audio/mpeg".into()),
            }),
            ..Item::default()
        }));
    })
    .unwrap();
    let diff_second = pipeline::diff(&s.collection, &s.hosts, &s.library, second).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        second,
        &diff_second.id,
    )
    .unwrap();

    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "shared/song.mp3",
        )
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations, Vec::new());
    assert_eq!(diff.blocked.len(), 1);
    assert_eq!(diff.blocked[0].feed_titles, ["Second Album".to_owned()]);
}

const OP3_GUID: &str = "917393e3-1b1e-5cef-ace4-edaa54e1f810";

/// A feed with one `item` for each address in `urls`, an alternate
/// enclosure, an item image and a live item.
fn op3_feed(urls: &[&str]) -> String {
    let mut items = String::new();
    for (n, url) in urls.iter().enumerate() {
        let _ = write!(
            items,
            "<item><title>T{n}</title><guid>t-{n}</guid>\
             <enclosure url=\"{url}\" length=\"1\" type=\"audio/mpeg\"/>\
             <podcast:alternateEnclosure type=\"audio/flac\" length=\"2\">\
             <podcast:source uri=\"https://music.example/t{n}.flac\"/>\
             </podcast:alternateEnclosure>\
             <itunes:image href=\"https://music.example/t{n}.jpg\"/></item>"
        );
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" \
         xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"><channel>\
         <title>Album</title><podcast:guid>{OP3_GUID}</podcast:guid>\
         <podcast:medium>music</podcast:medium>{items}\
         <podcast:liveItem status=\"pending\"><title>Show</title><guid>live-1</guid>\
         <enclosure url=\"https://music.example/live.mp3\" length=\"1\" type=\"audio/mpeg\"/>\
         </podcast:liveItem></channel></rss>"
    )
}

const PLAIN_ONE: &str = "https://music.example/one.mp3";
const PLAIN_TWO: &str = "https://music.example/two.mp3";
const PREFIXED_ONE: &str =
    "https://op3.dev/e,pg=917393e3-1b1e-5cef-ace4-edaa54e1f810/music.example/one.mp3";
const PREFIXED_TWO: &str =
    "https://op3.dev/e,pg=917393e3-1b1e-5cef-ace4-edaa54e1f810/music.example/two.mp3";

/// Send the draft model of an album changed by `change`, and give the model
/// that the draft has afterwards.
fn save_op3(urls: &[&str], change: impl FnOnce(&mut Feed)) -> Feed {
    let s = setup_with(&op3_feed(urls));
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (mut sent, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    change(&mut sent);
    pipeline::replace_model(&s.collection, s.feed, &revision, sent).unwrap();
    pipeline::draft_model(&s.collection, s.feed).unwrap().0
}

fn track_urls(feed: &Feed) -> Vec<String> {
    feed.items
        .iter()
        .map(|i| i.value.enclosure.as_ref().unwrap().url.clone().unwrap())
        .collect()
}

#[test]
fn the_op3_switch_starts_on_only_when_each_track_has_the_prefix() {
    let model = |urls: &[&str]| {
        let s = setup_with(&op3_feed(urls));
        pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
        pipeline::draft_model(&s.collection, s.feed).unwrap().0
    };
    assert!(model(&[PREFIXED_ONE, PREFIXED_TWO]).op3);
    assert!(!model(&[PREFIXED_ONE, PLAIN_TWO]).op3);
    assert!(!model(&[PLAIN_ONE, PLAIN_TWO]).op3);
    assert!(!model(&[]).op3);
}

#[test]
fn a_sent_op3_true_adds_the_prefix_with_the_feed_guid_to_each_track() {
    let saved = save_op3(&[PLAIN_ONE, PREFIXED_TWO], |f| f.op3 = true);
    assert_eq!(track_urls(&saved), [PREFIXED_ONE, PREFIXED_TWO]);
    assert!(saved.op3);
}

#[test]
fn a_sent_op3_false_over_true_removes_each_prefix() {
    let saved = save_op3(&[PREFIXED_ONE, PREFIXED_TWO], |f| f.op3 = false);
    assert_eq!(track_urls(&saved), [PLAIN_ONE, PLAIN_TWO]);
    assert!(!saved.op3);
}

#[test]
fn a_sent_op3_false_over_a_mixed_set_changes_no_address() {
    let saved = save_op3(&[PREFIXED_ONE, PLAIN_TWO], |f| f.op3 = false);
    assert_eq!(track_urls(&saved), [PREFIXED_ONE, PLAIN_TWO]);
}

#[test]
fn an_undo_of_the_op3_switch_gives_the_earlier_mixed_addresses() {
    let s = setup_with(&op3_feed(&[PREFIXED_ONE, PLAIN_TWO]));
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (earlier, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    let mut on = earlier.clone();
    on.op3 = true;
    let (_, revision) = pipeline::replace_model(&s.collection, s.feed, &revision, on).unwrap();
    pipeline::replace_model(&s.collection, s.feed, &revision, earlier).unwrap();
    let restored = pipeline::draft_model(&s.collection, s.feed).unwrap().0;
    assert_eq!(
        track_urls(&restored),
        [PREFIXED_ONE, PLAIN_TWO],
        "ADR 0372 item 61: an Undo of the switch sends the earlier addresses. Keep them in apply_op3."
    );
}

#[test]
fn a_track_added_while_op3_is_on_gets_the_prefix() {
    let saved = save_op3(&[PREFIXED_ONE], |f| {
        f.items.push(Entry::new(Item {
            title: Some("New".into()),
            enclosure: Some(Enclosure {
                url: Some(PLAIN_TWO.into()),
                length: Some("1".into()),
                media_type: Some("audio/mpeg".into()),
            }),
            ..Item::default()
        }));
    });
    assert_eq!(track_urls(&saved), [PREFIXED_ONE, PREFIXED_TWO]);
}

#[test]
fn the_op3_switch_changes_only_the_enclosure_of_a_track() {
    let before = save_op3(&[PLAIN_ONE], |_| {});
    let saved = save_op3(&[PLAIN_ONE], |f| f.op3 = true);
    assert_eq!(
        saved.items[0].value.alternate_enclosures,
        before.items[0].value.alternate_enclosures
    );
    assert_eq!(saved.items[0].value.image, before.items[0].value.image);
    assert_eq!(saved.live_items, before.live_items);
}

/// A feed with one track whose `pubDate` is `date`.
fn dated_feed(date: &str) -> String {
    FEED.replace(
        "<guid>track-1</guid>",
        &format!("<guid>track-1</guid>\n      <pubDate>{date}</pubDate>"),
    )
}

const DATED: &str = "Fri, 6 Feb 2026 09:54:10 +0000";

fn assert_item_field_undo(live_item: bool, field: &str, edit: impl FnOnce(&mut Item)) {
    let xml = timed_feed("4:21").replace(
        "<guid>track-1</guid>",
        "<guid>track-1</guid><pubDate>Fri, 6 Feb 2026 09:54:10 GMT</pubDate>",
    );
    let (xml, owner) = if live_item {
        (
            xml.replace(
                "<item>",
                "<podcast:liveItem status=\"pending\" start=\"2026-11-12T10:00:00Z\">",
            )
            .replace("</item>", "</podcast:liveItem>"),
            "live_items/0/item",
        )
    } else {
        (xml, "items/0")
    };
    let s = setup_with(&xml);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (source, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    let mut sent = source.clone();
    edit(if live_item {
        &mut sent.live_items[0].item
    } else {
        &mut sent.items[0].value
    });
    let (current, revision) =
        pipeline::replace_model(&s.collection, s.feed, &revision, sent).unwrap();
    let place = format!("{owner}/{field}");
    assert!(
        studio_core::review::changed_places(&source, &current)
            .fields
            .contains(&place)
    );
    let restored = studio_core::review::put_back_place(&source, &current, &place).unwrap();
    let (saved, _) = pipeline::replace_model(&s.collection, s.feed, &revision, restored).unwrap();
    assert!(
        !studio_core::review::changed_places(&source, &saved)
            .fields
            .contains(&place)
    );
    assert_eq!(draft_xml(&s), xml);
}

#[test]
fn field_undo_restores_item_publication_date() {
    assert_item_field_undo(false, "pub_date", |item| {
        item.pub_date_time = Some("2026-10-30T20:00:00+01:00".into());
    });
}

#[test]
fn field_undo_restores_live_item_publication_date() {
    assert_item_field_undo(true, "pub_date", |item| {
        item.pub_date_time = Some("2026-10-30T20:00:00+01:00".into());
    });
}

#[test]
fn field_undo_restores_item_duration() {
    assert_item_field_undo(false, "duration", |item| item.duration_seconds = Some(42));
}

#[test]
fn field_undo_restores_live_item_duration() {
    assert_item_field_undo(true, "duration", |item| item.duration_seconds = Some(42));
}

#[test]
fn toolbar_undo_restores_an_unreadable_item_date_and_clear_removes_it() {
    let date = "Date from the source";
    let xml = dated_feed(date).replace(
        "</channel>",
        &format!("<podcast:liveItem status=\"pending\" start=\"2026-11-12T10:00:00Z\"><guid>show</guid><pubDate>{date}</pubDate></podcast:liveItem></channel>"),
    );
    let s = setup_with(&xml);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (source, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    let mut sent = source.clone();
    for item in [&mut sent.items[0].value, &mut sent.live_items[0].item] {
        assert_eq!(item.pub_date_time, None);
        item.pub_date = None;
        item.pub_date_time = Some("2026-10-30T20:00:00+01:00".into());
    }
    let (_, revision) = pipeline::replace_model(&s.collection, s.feed, &revision, sent).unwrap();
    let (mut restored, revision) =
        pipeline::replace_model(&s.collection, s.feed, &revision, source).unwrap();
    assert_eq!(draft_xml(&s), xml);

    for item in [
        &mut restored.items[0].value,
        &mut restored.live_items[0].item,
    ] {
        item.pub_date = None;
        item.pub_date_time = None;
    }
    pipeline::replace_model(&s.collection, s.feed, &revision, restored).unwrap();
    assert!(!draft_xml(&s).contains("pubDate"));
}

#[test]
fn the_same_pub_date_time_keeps_the_bytes_of_pub_date() {
    let s = save_keys(&dated_feed(DATED), |f| {
        f.title = Some("Album 2".into());
        // The sent `pub_date` does not count.
        f.items[0].pub_date = Some("Mon, 1 Jan 2001 00:00:00 +0000".into());
    });
    let xml = draft_xml(&s);
    assert!(
        xml.contains(&format!("<pubDate>{DATED}</pubDate>")),
        "{xml}"
    );
}

#[test]
fn a_new_pub_date_time_writes_rfc_2822_text_with_the_sent_offset() {
    let s = save_keys(&dated_feed(DATED), |f| {
        f.items[0].pub_date_time = Some("2026-10-30T20:00:00+01:00".into());
    });
    let xml = draft_xml(&s);
    assert!(
        xml.contains("<pubDate>Fri, 30 Oct 2026 20:00:00 +0100</pubDate>"),
        "{xml}"
    );
}

#[test]
fn a_null_pub_date_time_removes_pub_date() {
    let s = save_keys(&dated_feed(DATED), |f| {
        f.items[0].pub_date_time = None;
    });
    assert!(!draft_xml(&s).contains("pubDate"));
}

#[test]
fn a_new_track_gets_pub_date_from_a_sent_time() {
    let s = save_keys(FEED, |f| {
        f.items.push(Entry::new(Item {
            title: Some("Two".into()),
            pub_date: Some("ignored".into()),
            pub_date_time: Some("2026-10-30T20:00:00+01:00".into()),
            ..Item::default()
        }));
    });
    let xml = draft_xml(&s);
    assert!(
        xml.contains("<pubDate>Fri, 30 Oct 2026 20:00:00 +0100</pubDate>"),
        "{xml}"
    );
    assert!(!xml.contains("ignored"));
}

#[test]
fn a_pub_date_that_is_not_a_time_stays_when_the_sent_time_is_null() {
    let s = save_keys(&dated_feed("yesterday"), |f| {
        assert_eq!(f.items[0].pub_date_time, None);
        f.title = Some("Album 2".into());
    });
    assert!(draft_xml(&s).contains("<pubDate>yesterday</pubDate>"));
}

#[test]
fn a_pub_date_time_with_no_zone_gives_invalid_model_and_the_draft_stays() {
    let s = setup_with(&dated_feed(DATED));
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let before = draft_xml(&s);
    let (mut sent, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    sent.items[0].pub_date_time = Some("2026-10-30T20:00".into());
    let error = pipeline::replace_model(&s.collection, s.feed, &revision, sent).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::InvalidModel);
    assert_eq!(draft_xml(&s), before);
}

/// A feed with one track whose `itunes:duration` is `text`.
fn timed_feed(text: &str) -> String {
    FEED.replace(
        "xmlns:podcast=",
        "xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\" xmlns:podcast=",
    )
    .replace(
        "<guid>track-1</guid>",
        &format!("<guid>track-1</guid>\n      <itunes:duration>{text}</itunes:duration>"),
    )
}

#[test]
fn the_same_duration_seconds_keeps_the_bytes_of_itunes_duration() {
    for text in ["261", "4:21", "00:04:21", "261.9"] {
        let s = save_keys(&timed_feed(text), |f| {
            assert_eq!(f.items[0].duration_seconds, Some(261));
            f.title = Some("Album 2".into());
            // The sent `duration` does not count.
            f.items[0].duration = Some("9:99".into());
        });
        let xml = draft_xml(&s);
        assert!(
            xml.contains(&format!("<itunes:duration>{text}</itunes:duration>")),
            "{xml}"
        );
    }
}

#[test]
fn a_new_duration_seconds_writes_hh_mm_ss() {
    let s = save_keys(&timed_feed("4:21"), |f| {
        f.items[0].duration_seconds = Some(3723);
    });
    let xml = draft_xml(&s);
    assert!(
        xml.contains("<itunes:duration>01:02:03</itunes:duration>"),
        "{xml}"
    );
}

#[test]
fn a_null_duration_seconds_removes_itunes_duration() {
    let s = save_keys(&timed_feed("4:21"), |f| {
        f.items[0].duration_seconds = None;
    });
    assert!(!draft_xml(&s).contains("itunes:duration"));
}

#[test]
fn a_new_track_gets_itunes_duration_from_the_sent_seconds_or_none() {
    let s = save_keys(&timed_feed("4:21"), |f| {
        f.items.push(Entry::new(Item {
            title: Some("Two".into()),
            duration: Some("ignored".into()),
            duration_seconds: Some(5),
            ..Item::default()
        }));
        f.items.push(Entry::new(Item {
            title: Some("Three".into()),
            duration: Some("ignored".into()),
            ..Item::default()
        }));
    });
    let xml = draft_xml(&s);
    assert!(
        xml.contains("<itunes:duration>00:00:05</itunes:duration>"),
        "{xml}"
    );
    assert_eq!(xml.matches("itunes:duration>").count(), 4, "{xml}");
    assert!(!xml.contains("ignored"));
}

#[test]
fn a_duration_that_is_not_readable_stays_when_the_sent_seconds_are_null() {
    let s = save_keys(&timed_feed("soon"), |f| {
        assert_eq!(f.items[0].duration_seconds, None);
        f.title = Some("Album 2".into());
    });
    assert!(draft_xml(&s).contains("<itunes:duration>soon</itunes:duration>"));
}

// ---- The build date (ADR 0127, task 092b) ----

/// 2026-10-30 20:00:00 UTC.
const T0: i64 = 1_793_390_400;
const YEAR: i64 = 365 * 86_400;

fn stamp(seconds: i64) -> String {
    studio_core::datetime::format_rfc2822(studio_core::datetime::Moment {
        seconds,
        offset_minutes: 0,
    })
}

fn ck(seconds: i64) -> studio_core::checked_time::CheckedTime {
    studio_core::checked_time::CheckedTime {
        seconds,
        computer_ahead_seconds: 0,
    }
}

fn date_of(bytes: &[u8]) -> Option<String> {
    Feed::read(&Document::parse_bytes(bytes).unwrap())
        .unwrap()
        .last_build_date
}

fn draft_bytes(s: &Setup) -> Vec<u8> {
    s.collection.draft(s.feed).unwrap().unwrap().draft_xml
}

/// The feed with a build date after the title.
fn with_build_date(date: &str) -> String {
    FEED.replace(
        "    <title>Album</title>\n",
        &format!("    <title>Album</title>\n    <lastBuildDate>{date}</lastBuildDate>\n"),
    )
}

fn assert_not_earlier(kind: &str, dates: &[Option<String>]) {
    let seconds = |date: &Option<String>| {
        date.as_deref()
            .map(|text| studio_core::datetime::parse_rfc2822(text).unwrap().seconds)
    };
    for pair in dates.windows(2) {
        let (before, after) = (seconds(&pair[0]), seconds(&pair[1]));
        assert!(
            before.is_none() || (after.is_some() && after >= before),
            "Stophammer ADR 0053 section 3 and ADR 0127: the {kind} gave the date {:?} after the date {:?}. The index refuses an earlier date. Fix: give the write its date through pipeline::set_build_date.",
            pair[1],
            pair[0]
        );
    }
}

/// Edit the title, give the draft its date at `checked`, and write it.
/// Gives the `lastBuildDate` of the live file.
fn dated_write(s: &mut Setup, title: &str, checked: Option<i64>) -> Option<String> {
    if s.collection.draft(s.feed).unwrap().is_none() {
        pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    }
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some(title.into())).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, checked.map(ck)).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(s, &diff.id).unwrap();
    date_of(live(s).as_bytes())
}

#[test]
fn a_save_with_no_edit_gives_no_date_and_the_bytes_stay() {
    let s = setup();
    let base = pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |_| {}).unwrap();
    let (model, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    pipeline::replace_model(&s.collection, s.feed, &revision, model).unwrap();
    assert_eq!(draft_bytes(&s), base.base_xml);
    let state = pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert_eq!(state, pipeline::BuildDateState::default());
    assert_eq!(draft_bytes(&s), base.base_xml);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(!diff.changed);
}

#[test]
fn a_diff_of_a_changed_draft_sets_the_date_one_time() {
    let s = setup();
    edit_title(&s);
    let first = pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert!(first.set);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(
        diff.unified
            .contains(&format!("<lastBuildDate>{}</lastBuildDate>", stamp(T0))),
        "{}",
        diff.unified
    );
    // A later diff keeps the date and the ID (ADR 0127 item 5).
    let again = pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0 + 60))).unwrap();
    assert!(again.set);
    let second = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.id, second.id);
    assert_eq!(date_of(&draft_bytes(&s)), Some(stamp(T0)));
}

#[test]
fn the_next_save_with_the_revision_of_the_editor_passes_after_a_diff() {
    let s = setup();
    edit_title(&s);
    let (model, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert!(date_of(&draft_bytes(&s)).is_some());
    let mut sent = model;
    sent.title = Some("Changed again".into());
    let (saved, new_revision) =
        pipeline::replace_model(&s.collection, s.feed, &revision, sent).unwrap();
    assert_eq!(saved.title.as_deref(), Some("Changed again"));
    // The edit after the diff goes back to the date of the base. The next
    // diff sets the date again.
    assert_eq!(date_of(&draft_bytes(&s)), None);
    let (_, current) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    assert_eq!(new_revision, current);
}

#[test]
fn a_sent_model_cannot_change_the_build_date() {
    let s = setup_with(&with_build_date("Mon, 01 Jun 2026 08:00:00 +0000"));
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    for sent_date in [Some("Tue, 02 Jun 2026 08:00:00 +0000".to_owned()), None] {
        let (mut model, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
        model.last_build_date = sent_date;
        model.title = Some("Changed".into());
        let (saved, _) = pipeline::replace_model(&s.collection, s.feed, &revision, model).unwrap();
        assert_eq!(
            saved.last_build_date.as_deref(),
            Some("Mon, 01 Jun 2026 08:00:00 +0000")
        );
    }
    // A sent date with no other edit changes nothing at all.
    let before = draft_bytes(&s);
    let (mut model, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    model.last_build_date = Some("Tue, 02 Jun 2026 08:00:00 +0000".into());
    pipeline::replace_model(&s.collection, s.feed, &revision, model).unwrap();
    assert_eq!(draft_bytes(&s), before);
}

#[test]
fn an_edit_that_the_user_undoes_gives_the_bytes_of_the_base() {
    let s = setup();
    let base = pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Changed".into())).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert!(date_of(&draft_bytes(&s)).is_some());
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Album".into())).unwrap();
    assert_eq!(draft_bytes(&s), base.base_xml);
    let state = pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert_eq!(state, pipeline::BuildDateState::default());
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(!diff.unified.contains("lastBuildDate"));
}

#[test]
fn a_clock_two_years_ahead_with_a_correct_server_gives_the_server_time_and_the_notice() {
    let s = setup();
    edit_title(&s);
    let computer = T0 + 2 * YEAR;
    let mut keeper = studio_core::checked_time::TimeKeeper::new();
    keeper.record("api", T0, computer);
    let checked = keeper.checked(computer).unwrap();
    let state = pipeline::set_build_date(&s.collection, s.feed, Some(checked)).unwrap();
    assert!(state.set);
    assert_eq!(state.clock_ahead_seconds, Some(2 * YEAR));
    assert_eq!(date_of(&draft_bytes(&s)), Some(stamp(T0)));
}

#[test]
fn a_server_two_years_ahead_with_a_correct_clock_gives_the_computer_time() {
    let s = setup();
    edit_title(&s);
    let mut keeper = studio_core::checked_time::TimeKeeper::new();
    keeper.record("api", T0 + 2 * YEAR, T0);
    let state = pipeline::set_build_date(&s.collection, s.feed, keeper.checked(T0)).unwrap();
    assert!(state.set);
    assert_eq!(state.clock_ahead_seconds, None);
    assert_eq!(date_of(&draft_bytes(&s)), Some(stamp(T0)));
}

#[test]
fn with_no_server_answer_the_draft_keeps_the_base_date_and_the_write_completes() {
    let old = "Mon, 01 Jun 2026 08:00:00 +0000";
    let mut s = setup_with(&with_build_date(old));
    edit_title(&s);
    let state = pipeline::set_build_date(&s.collection, s.feed, None).unwrap();
    assert_eq!(
        state,
        pipeline::BuildDateState {
            no_server: true,
            ..pipeline::BuildDateState::default()
        }
    );
    assert_eq!(date_of(&draft_bytes(&s)), Some(old.to_owned()));
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
    assert_eq!(date_of(live(&s).as_bytes()), Some(old.to_owned()));
}

#[test]
fn a_feed_with_no_date_stays_with_no_date_when_no_server_answers() {
    let mut s = setup();
    assert_eq!(dated_write(&mut s, "Changed", None), None);
}

#[test]
fn a_clock_behind_the_base_does_not_set_the_date_back() {
    let old = stamp(T0 + 1000);
    let s = setup_with(&with_build_date(&old));
    edit_title(&s);
    let state = pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert_eq!(state.later_base.as_deref(), Some(old.as_str()));
    assert!(!state.set);
    assert_eq!(date_of(&draft_bytes(&s)), Some(old));
}

#[test]
fn a_base_date_that_the_core_cannot_read_gets_a_new_date() {
    let s = setup_with(&with_build_date("yesterday"));
    edit_title(&s);
    let state = pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert!(state.set);
    assert_eq!(date_of(&draft_bytes(&s)), Some(stamp(T0)));
}

#[test]
fn a_feed_with_no_element_gets_one_and_a_feed_with_one_keeps_its_position() {
    let s = setup();
    edit_title(&s);
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    let text = String::from_utf8(draft_bytes(&s)).unwrap();
    assert_eq!(text.matches("<lastBuildDate>").count(), 1);

    let dated = setup_with(&with_build_date(&stamp(T0 - 1000)));
    edit_title(&dated);
    pipeline::set_build_date(&dated.collection, dated.feed, Some(ck(T0))).unwrap();
    let text = String::from_utf8(draft_bytes(&dated)).unwrap();
    assert_eq!(text.matches("<lastBuildDate>").count(), 1);
    assert!(
        text.contains(&format!(
            "<title>Changed</title>\n    <lastBuildDate>{}</lastBuildDate>\n    <podcast:guid>",
            stamp(T0)
        )),
        "{text}"
    );
}

#[test]
fn a_write_of_only_file_operations_sets_no_date() {
    let s = setup();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            s.collection.feed(s.feed).unwrap().connector_id.unwrap(),
            "old-file.mp3",
        )
        .unwrap();
    let state = pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert_eq!(state, pipeline::BuildDateState::default());
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(!diff.unified.contains("lastBuildDate"));
    assert!(!diff.operations.is_empty() || !diff.blocked.is_empty());
}

#[test]
fn a_roll_back_gets_a_date_and_no_date_goes_back() {
    let mut s = setup();
    let first = dated_write(&mut s, "Second", Some(T0));
    let second = dated_write(&mut s, "Third", Some(T0 + 100));
    let snapshot = s.collection.snapshots(s.feed).unwrap()[0].id;
    pipeline::draft_from_snapshot(&s.collection, s.connector.as_ref(), s.feed, snapshot).unwrap();
    // The snapshot has no date, so the roll back keeps the date of its base
    // until the diff.
    assert_eq!(date_of(&draft_bytes(&s)), second);
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0 + 200))).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
    let third = date_of(live(&s).as_bytes());
    assert_eq!(third, Some(stamp(T0 + 200)));
    assert_not_earlier("roll back", &[first, second, third.clone()]);

    // A roll back at a checked time before the base date keeps the base date.
    let snapshot = s.collection.snapshots(s.feed).unwrap()[1].id;
    pipeline::draft_from_snapshot(&s.collection, s.connector.as_ref(), s.feed, snapshot).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
    assert_not_earlier("roll back", &[third, date_of(live(&s).as_bytes())]);
}

#[test]
fn a_snapshot_that_differs_only_in_the_date_is_no_roll_back() {
    let mut s = setup();
    dated_write(&mut s, "Second", Some(T0));
    // The live file now has the date T0. A snapshot of it would have
    // the same XML apart from the date.
    let base = pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let older = String::from_utf8(base.base_xml.clone())
        .unwrap()
        .replace(&stamp(T0), &stamp(T0 - 500));
    let id = s
        .collection
        .add_snapshot(
            s.feed,
            &base.base_version.clone().unwrap(),
            older.as_bytes(),
        )
        .unwrap();
    pipeline::draft_from_snapshot(&s.collection, s.connector.as_ref(), s.feed, id).unwrap();
    assert_eq!(draft_bytes(&s), base.base_xml);
}

#[test]
fn two_new_feeds_get_a_date_at_their_first_diff() {
    let (dir, mut collection, connector, connector_id, hosts, library) = new_setup();
    let id = pipeline::new_feed(
        &mut collection,
        connector.as_ref(),
        connector_id,
        "one.xml",
        "One",
        "Artist",
        "music",
    )
    .unwrap();
    let draft = collection.draft(id).unwrap().unwrap();
    assert_eq!(date_of(&draft.draft_xml), None);
    pipeline::edit_draft(&collection, id, |_| {}).unwrap();
    pipeline::set_build_date(&collection, id, Some(ck(T0))).unwrap();
    assert_eq!(
        date_of(&collection.draft(id).unwrap().unwrap().draft_xml),
        Some(stamp(T0))
    );
    let second = pipeline::new_feed(
        &mut collection,
        connector.as_ref(),
        connector_id,
        "two.xml",
        "Two",
        "Artist",
        "music",
    )
    .unwrap();
    assert_eq!(
        date_of(&collection.draft(second).unwrap().unwrap().draft_xml),
        None
    );
    let mut written = Vec::new();
    for (feed, name, at) in [(id, "one.xml", T0), (second, "two.xml", T0 + 10)] {
        pipeline::set_build_date(&collection, feed, Some(ck(at))).unwrap();
        let diff = pipeline::diff(&collection, &hosts, &library, feed).unwrap();
        pipeline::write_draft(
            &mut collection,
            &hosts,
            &library,
            &PassAll,
            &ScriptedReader::empty(),
            feed,
            &diff.id,
        )
        .unwrap();
        written.push(date_of(&fs::read(dir.path().join(name)).unwrap()));
    }
    assert_eq!(written, [Some(stamp(T0)), Some(stamp(T0 + 10))]);
    assert_not_earlier("two new feeds", &written);
}

#[test]
fn a_feed_move_gives_the_pointer_file_the_date_of_its_draft_and_a_later_write_a_later_date() {
    let mut s = move_setup(false);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let reader = destination_reader(&s.collection, s.feed, "https://b.example/album.xml");
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        s.feed,
        &diff.id,
    )
    .unwrap();
    let on_a = fs::read(s.dir_a.path().join("album.xml")).unwrap();
    let on_b = fs::read(s.dir_b.path().join("album.xml")).unwrap();
    assert_eq!(date_of(&on_a), Some(stamp(T0)), "the pointer file");
    assert_eq!(date_of(&on_b), Some(stamp(T0)));

    // A later write on the new host.
    let b_host = s.hosts.get(s.b).unwrap();
    pipeline::start_draft(&s.collection, b_host, s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Later".into())).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0 + 3600))).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    let later = date_of(&fs::read(s.dir_b.path().join("album.xml")).unwrap());
    assert_not_earlier("feed move", &[date_of(&on_a), later.clone()]);
    assert_eq!(later, Some(stamp(T0 + 3600)));
}

#[test]
fn a_retry_of_a_stopped_move_finds_the_same_bytes() {
    let mut s = move_setup(false);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    fs::write(s.dir_b.path().join("album.xml"), &draft.draft_xml).unwrap();
    // The retry takes a later checked time, and the bytes stay.
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0 + 600))).unwrap();
    let retry = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.id, retry.id);
    assert_eq!(s.collection.draft(s.feed).unwrap().unwrap(), draft);
    let reader = destination_reader(&s.collection, s.feed, "https://b.example/album.xml");
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        s.feed,
        &retry.id,
    )
    .unwrap();
    assert_eq!(
        fs::read(s.dir_b.path().join("album.xml")).unwrap(),
        draft.draft_xml
    );
}

#[test]
fn a_refusal_of_stage_2_then_a_repair_then_the_next_write_completes() {
    let mut s = move_setup(false);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.b).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::BadMoveLink, "{error}");
    let placed = date_of(&fs::read(s.dir_b.path().join("album.xml")).unwrap());
    assert_eq!(placed, Some(stamp(T0)));

    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Repaired".into())).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0 + 10))).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let reader = destination_reader(&s.collection, s.feed, "https://b.example/album.xml");
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        s.feed,
        &diff.id,
    )
    .unwrap();
    let done = date_of(&fs::read(s.dir_b.path().join("album.xml")).unwrap());
    assert_not_earlier("repair after a refusal", &[placed, done]);
}

/// [`granted`] with a checked time.
fn granted_at(
    s: &mut Setup,
    guid: &str,
    change: &GrantChange,
    checked: Option<i64>,
) -> Result<Version, pipeline::PipelineError> {
    let active_grant = grant::grants(&s.collection, s.feed).unwrap()[0].id;
    pipeline::write_granted(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &StreamLive,
        active_grant,
        guid,
        change,
        "Show tool",
        checked.map(ck),
        during_show(),
    )
}

#[test]
fn a_granted_write_sets_the_date_and_changes_only_the_live_item_and_the_date() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let before = hosted_feed(&s);
    assert_eq!(before.last_build_date, None);
    granted_at(&mut s, &guid, &GrantChange::GoLive, Some(T0)).unwrap();
    let after = hosted_feed(&s);
    assert_eq!(after.last_build_date, Some(stamp(T0)));
    assert!(grant::covered(&before, &after, &guid, T0));
    assert!(live(&s).contains("status=\"live\""));

    // A covered change with a different other element still fails.
    let mut other = after.clone();
    other.title = Some("Other".into());
    assert!(!grant::covered(&before, &other, &guid, T0));
    // The check ignores the date, and only the date.
    let mut only_date = before.clone();
    only_date.last_build_date = Some(stamp(T0 + 1));
    assert!(grant::covered(&before, &only_date, &guid, T0));

    // A checked time before the date in the file keeps the date.
    let second = granted_at(&mut s, &guid, &GrantChange::End, Some(T0 - 100));
    second.unwrap();
    assert_not_earlier(
        "granted write",
        &[after.last_build_date, hosted_feed(&s).last_build_date],
    );
}

// ADR 0265: the generator follows the path of the build date.

/// The feed with a tag of a different tool after the title.
fn with_generator(tag: &str) -> String {
    FEED.replace(
        "    <title>Album</title>\n",
        &format!("    <title>Album</title>\n    <generator>{tag}</generator>\n"),
    )
}

fn generator_of(bytes: &[u8]) -> Option<String> {
    Feed::read(&Document::parse_bytes(bytes).unwrap())
        .unwrap()
        .generator
}

#[test]
fn adr_0265_a_save_with_no_edit_gives_no_tag_and_the_bytes_stay() {
    let s = setup_with(&with_generator("MSP 2.0 - Music Side Project Studio"));
    let base = pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (model, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    pipeline::replace_model(&s.collection, s.feed, &revision, model).unwrap();
    assert_eq!(
        draft_bytes(&s),
        base.base_xml,
        "ADR 0265 item 4: a read and a write with no edit must keep the bytes. Do not set the generator in a save."
    );
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert_eq!(
        draft_bytes(&s),
        base.base_xml,
        "ADR 0265 item 4: a draft with no change gets no tag."
    );
    let plain = setup();
    pipeline::start_draft(&plain.collection, plain.connector.as_ref(), plain.feed).unwrap();
    pipeline::set_build_date(&plain.collection, plain.feed, Some(ck(T0))).unwrap();
    assert_eq!(generator_of(&draft_bytes(&plain)), None);
}

#[test]
fn adr_0265_the_diff_of_a_changed_draft_replaces_the_tag_in_its_position() {
    for checked in [Some(ck(T0)), None] {
        let s = setup_with(&with_generator("MSP 2.0 - Music Side Project Studio"));
        edit_title(&s);
        pipeline::set_build_date(&s.collection, s.feed, checked).unwrap();
        let text = String::from_utf8(draft_bytes(&s)).unwrap();
        assert!(
            text.contains(&format!(
                "<title>Changed</title>\n    <generator>{GENERATOR}</generator>\n    <podcast:guid>"
            )),
            "ADR 0265 item 6: the diff of a changed feed must set the generator. Set it in pipeline::set_build_date. {text}"
        );
        assert_eq!(text.matches("<generator>").count(), 1);
        let first = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
        pipeline::set_build_date(&s.collection, s.feed, checked).unwrap();
        let second = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
        assert_eq!(
            first.id, second.id,
            "ADR 0265 item 8: a second diff must keep the tag and the diff ID. Save the draft only when the tag changes."
        );
    }
}

#[test]
fn adr_0265_a_changed_feed_with_no_tag_gets_one_element_in_the_position_of_adr_0012() {
    let s = setup();
    edit_title(&s);
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    let text = String::from_utf8(draft_bytes(&s)).unwrap();
    assert_eq!(text.matches("<generator>").count(), 1, "{text}");
    assert!(
        text.contains(&format!(
            "</podcast:medium>\n    <generator>{GENERATOR}</generator>\n"
        )) && text.find("<generator>") < text.find("<item>"),
        "ADR 0265 item 10: a feed with no tag gets one in the position of ADR 0012 item 3. Write it in Feed::write_hosted. {text}"
    );
}

#[test]
fn adr_0265_after_a_diff_the_next_save_with_its_revision_passes() {
    let s = setup();
    edit_title(&s);
    let (_, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    let (mut model, after) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    assert_eq!(
        revision, after,
        "ADR 0265 item 8: the revision must ignore the tag. Remove generator in pipeline::without_stamp."
    );
    model.title = Some("Changed again".into());
    pipeline::replace_model(&s.collection, s.feed, &revision, model).unwrap();
}

#[test]
fn adr_0265_an_edit_that_the_user_undoes_gives_the_bytes_of_the_base() {
    let s = setup_with(&with_generator("MSP 2.0 - Music Side Project Studio"));
    let base = pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Changed".into())).unwrap();
    pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert_eq!(generator_of(&draft_bytes(&s)).as_deref(), Some(GENERATOR));
    pipeline::edit_draft(&s.collection, s.feed, |f| f.title = Some("Album".into())).unwrap();
    assert_eq!(
        draft_bytes(&s),
        base.base_xml,
        "ADR 0265 item 9: an undone edit must give the bytes of the base. Restore the tag in pipeline::with_base_stamp."
    );
    let state = pipeline::set_build_date(&s.collection, s.feed, Some(ck(T0))).unwrap();
    assert_eq!(state, pipeline::BuildDateState::default());
    assert_eq!(
        draft_bytes(&s),
        base.base_xml,
        "ADR 0265 item 9: set_build_date must add no tag."
    );
}

#[test]
fn adr_0265_a_sent_model_cannot_change_the_tag() {
    let s = setup_with(&with_generator("MSP 2.0 - Music Side Project Studio"));
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    for sent in [Some("Other tool".to_owned()), None] {
        let (mut model, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
        model.generator = sent;
        model.title = Some("Changed".into());
        let (saved, _) = pipeline::replace_model(&s.collection, s.feed, &revision, model).unwrap();
        assert_eq!(
            saved.generator.as_deref(),
            Some("MSP 2.0 - Music Side Project Studio"),
            "ADR 0265 item 1: a model from the UI must not change the generator. Keep the value of the draft in pipeline::replace_model."
        );
    }
}

#[test]
fn adr_0265_a_granted_write_sets_the_tag_and_the_grant_covers_it() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let before = hosted_feed(&s);
    assert_eq!(before.generator, None);
    granted_at(&mut s, &guid, &GrantChange::GoLive, None).unwrap();
    let after = hosted_feed(&s);
    assert_eq!(
        after.generator.as_deref(),
        Some(GENERATOR),
        "ADR 0265 item 11: a granted write must set the generator. Set it in step 3 of pipeline::write_granted."
    );
    assert!(
        grant::covered(&before, &after, &guid, T0),
        "ADR 0265 item 11: grant::covered must ignore the generator."
    );
}

#[test]
fn adr_0265_the_grant_check_ignores_only_the_tag_and_the_live_item() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let before = hosted_feed(&s);
    let mut tagged = before.clone();
    tagged.generator = Some(GENERATOR.to_owned());
    assert!(
        grant::covered(&before, &tagged, &guid, T0),
        "ADR 0265 item 11: grant::covered must be true when only the generator differs. Make it equal in grant::covered."
    );
    tagged.title = Some("Other".into());
    assert!(!grant::covered(&before, &tagged, &guid, T0));
}

#[test]
fn a_granted_write_with_no_server_answer_completes_with_no_new_date() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    granted_at(&mut s, &guid, &GrantChange::GoLive, None).unwrap();
    assert_eq!(hosted_feed(&s).last_build_date, None);
    assert!(live(&s).contains("status=\"live\""));
}

fn grant_id(s: &Setup) -> i64 {
    grant::grants(&s.collection, s.feed).unwrap()[0].id
}

#[test]
fn a_granted_write_ignores_a_locked_media_host_and_plans_no_file_operation() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let media = s
        .collection
        .add_connector("sftp", "Media", "{}", Some("media-secret"))
        .unwrap();
    s.collection
        .set_files_connector(s.feed, Some(media))
        .unwrap();
    s.collection
        .add_library_file(
            s.feed,
            "track.mp3",
            123,
            None,
            "audio/mpeg",
            false,
            Some("https://media.example/track.mp3"),
            None,
        )
        .unwrap();
    s.hosts.insert_locked(media);
    granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap();
    assert!(live(&s).contains("status=\"live\""));
    assert_eq!(s.collection.draft_operations(s.feed).unwrap(), Vec::new());
}

#[test]
fn a_granted_write_refuses_a_change_of_the_channel_value_block() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let grant = grant_id(&s);
    let before = live(&s);
    let error = pipeline::write_granted_edit(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        grant,
        &guid,
        |feed| {
            feed.values
                .push(Entry::new(studio_core::feed::ValueBlock::default()));
            Ok(())
        },
        during_show(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::NotCovered);
    assert_eq!(live(&s), before);
}

#[test]
fn each_granted_write_queues_an_announcement_with_announcements_disabled() {
    let mut s = setup_with_public_checks();
    write_granted_show(&mut s);
    announce::AnnounceSettings { enabled: false }
        .save(&s.collection)
        .unwrap();
    for row in announce::recent(&s.collection, s.feed).unwrap() {
        s.collection
            .set_announcement_state(row.id, AnnouncementState::Sent)
            .unwrap();
    }
    let initial = announce::recent(&s.collection, s.feed).unwrap().len();
    let created_guid = studio_core::live::new_live_item("", "").item.guid.unwrap();
    let fields = studio_core::live::LiveItemFields::from_live(&hosted_feed(&s).live_items[0]);
    for (offset, change) in [
        GrantChange::Create(Box::new(fields)),
        GrantChange::Change(Box::new(studio_core::live::LiveItemPatch {
            title: studio_core::live::FieldPatch::Set("Prepared show".into()),
            ..Default::default()
        })),
        GrantChange::SetLiveValue {
            uri: "wss://example.com/value".into(),
            protocol: "socket.io".into(),
        },
        GrantChange::RemoveLiveValue { protocol: None },
        GrantChange::GoLive,
        GrantChange::End,
        GrantChange::Delete,
    ]
    .into_iter()
    .enumerate()
    {
        granted(&mut s, &created_guid, &change, during_show()).unwrap();
        let rows = announce::recent(&s.collection, s.feed).unwrap();
        assert_eq!(rows.len(), initial + offset + 1);
        let waiting: Vec<_> = rows
            .iter()
            .filter(|r| r.state == AnnouncementState::Waiting)
            .collect();
        assert_eq!(waiting.len(), 1);
        assert!(waiting[0].podping);
        s.collection
            .set_announcement_state(waiting[0].id, AnnouncementState::Sent)
            .unwrap();
    }
}

#[test]
fn a_granted_write_preserves_different_channel_images() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let images = r#"<itunes:image xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd" href="https://example.com/itunes.jpg"/><image><url>https://example.com/rss.jpg</url><title>RSS cover</title><link>https://example.com</link></image>"#;
    let xml = live(&s).replace("<channel>", &format!("<channel>{images}"));
    fs::write(s.dir.path().join("album.xml"), &xml).unwrap();
    let before = hosted_feed(&s);
    granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap();
    let after = hosted_feed(&s);
    assert_eq!(after.image, before.image);
    assert_eq!(after.rss_image, before.rss_image);
    assert!(live(&s).contains(images));
}

#[test]
fn a_feed_delete_blocks_a_granted_write_and_keeps_its_marker() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    s.collection.set_draft_feed_delete(s.feed).unwrap();
    let draft = s.collection.draft(s.feed).unwrap();
    let before = live(&s);
    let error = granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::DraftOpen);
    assert!(s.collection.has_draft_feed_delete(s.feed).unwrap());
    assert_eq!(s.collection.draft(s.feed).unwrap(), draft);
    assert_eq!(live(&s), before);
}

#[test]
fn an_empty_draft_does_not_block_a_granted_write_after_an_outside_change() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let xml = live(&s).replace("<title>Album</title>", "<title>Outside title</title>");
    fs::write(s.dir.path().join("album.xml"), xml).unwrap();
    granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap();
    assert_eq!(hosted_feed(&s).title.as_deref(), Some("Outside title"));
    assert_eq!(
        hosted_feed(&s).live_items[0].status.as_deref(),
        Some("live")
    );
    assert!(s.collection.draft(s.feed).unwrap().is_none());
}

#[test]
fn a_write_ends_feed_grants_only_when_it_hides_the_feed() {
    let hidden = FEED.replace("</channel>", "<podcast:block>yes</podcast:block></channel>");
    for (source, end_cause) in [(hidden.as_str(), None), (FEED, Some("feed_retired"))] {
        let mut s = setup_with(source);
        let was_hidden = hosted_feed(&s).hidden();
        assert_eq!(was_hidden, end_cause.is_none());
        let grant_id = grant::record(&s.collection, s.feed, new_app(&s), APP_ORIGIN, 1)
            .unwrap()
            .id;
        pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
        pipeline::edit_draft(&s.collection, s.feed, |feed| {
            feed.title = Some("Changed".into());
            if !was_hidden {
                feed.set_hidden(true);
            }
        })
        .unwrap();
        let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
        write_s(&mut s, &diff.id).unwrap();
        assert!(hosted_feed(&s).hidden());
        let grant = grant::grant(&s.collection, grant_id).unwrap().unwrap();
        assert_eq!(grant.ended_at.is_some(), end_cause.is_some());
        assert_eq!(grant.end_cause.as_deref(), end_cause);
    }

    // The first write of a feed that hides it also ends the grant, so that a
    // hidden feed has no active feed grant (ADR 0328 items 2 and 3).
    let mut s = setup();
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.feed = pipeline::new_feed(
        &mut s.collection,
        s.connector.as_ref(),
        connector_id,
        "new.xml",
        "New release",
        "Artist",
        "music",
    )
    .unwrap();
    let grant_id = grant::record(&s.collection, s.feed, new_app(&s), APP_ORIGIN, 1)
        .unwrap()
        .id;
    pipeline::edit_draft(&s.collection, s.feed, |feed| feed.set_hidden(true)).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
    let grant = grant::grant(&s.collection, grant_id).unwrap().unwrap();
    assert_eq!(grant.end_cause.as_deref(), Some("feed_retired"));

    // A failed confirmation leaves the hidden file on the host, and the next
    // write does not see the change. Thus the grant ends at the failure.
    let mut s = setup_with_public_checks();
    let grant_id = grant::record(&s.collection, s.feed, new_app(&s), APP_ORIGIN, 1)
        .unwrap()
        .id;
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| feed.set_hidden(true)).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &FailOn {
            failing: vec!["https://music.example/album.xml".to_owned()],
        },
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::NotReachable);
    assert!(hosted_feed(&s).hidden());
    let grant = grant::grant(&s.collection, grant_id).unwrap().unwrap();
    assert_eq!(grant.end_cause.as_deref(), Some("feed_retired"));

    // The next write sends the podping of the change to hidden (ADR 0346
    // item 6), and each write after it sends none.
    assert_eq!(queued(&s.collection, s.feed), 0);
    // Also a write of only a deletion sends it.
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.connector
        .write("stray.jpg", b"stray", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "stray.jpg",
        )
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(
        announced(&diff),
        [("https://music.example/album.xml".to_owned(), true)]
    );
    write_s(&mut s, &diff.id).unwrap();
    assert_eq!(queued(&s.collection, s.feed), 1);
    edit_title(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.announce_skip, Some(AnnounceSkip::FeedHidden));
}

#[test]
fn a_deletion_that_fails_after_a_hide_ends_the_grant_and_keeps_the_announcement() {
    let mut s = setup_with_public_checks();
    let grant_id = grant::record(&s.collection, s.feed, new_app(&s), APP_ORIGIN, 1)
        .unwrap()
        .id;
    let connector_id = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    let stamp = s
        .connector
        .write("stray.jpg", b"stray", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, connector_id).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| feed.set_hidden(true)).unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            connector_id,
            "stray.jpg",
        )
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    // The file changes after the scan, so its deletion fails.
    s.connector
        .write("stray.jpg", b"changed", &Expected::Version(stamp))
        .unwrap();
    let error = write_s(&mut s, &diff.id).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Conflict);
    assert!(hosted_feed(&s).hidden());
    let grant = grant::grant(&s.collection, grant_id).unwrap().unwrap();
    assert_eq!(grant.end_cause.as_deref(), Some("feed_retired"));

    // The user discards the draft. The next write sends the podping of the
    // change to hidden.
    pipeline::discard_draft(&s.collection, s.feed).unwrap();
    s.collection.delete_draft(s.feed).unwrap();
    edit_title(&s);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(
        announced(&diff),
        [("https://music.example/album.xml".to_owned(), true)]
    );
    write_s(&mut s, &diff.id).unwrap();
    assert_eq!(queued(&s.collection, s.feed), 1);
}

#[test]
fn undo_of_feed_removal_keeps_its_grant_ended() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let id = grant_id(&s);
    studio_core::people::remove_feed(&s.collection, s.feed).unwrap();
    studio_core::people::undo_delete(&s.collection).unwrap();
    let grant = grant::grant(&s.collection, id).unwrap().unwrap();
    assert!(grant.ended_at.is_some());
    assert_eq!(grant.end_cause.as_deref(), Some("feed_removed"));
    let before = live(&s);
    let error = granted(&mut s, &guid, &GrantChange::GoLive, during_show()).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::GrantNotActive);
    assert_eq!(live(&s), before);
}

#[test]
fn an_interrupted_approval_has_no_active_grant() {
    let s = setup();
    let app = new_app(&s);
    let pending = grant::begin_approval(&s.collection, s.feed, app, APP_ORIGIN, 1).unwrap();
    assert_eq!(grant::open_grants(&s.collection).unwrap(), Vec::new());
    let path = s.dir.path().join("collection.sqlite");
    drop(s.collection);
    let collection = Collection::open(&path).unwrap();
    assert_eq!(grant::open_grants(&collection).unwrap(), Vec::new());
    assert!(
        grant::grant_for(&collection, s.feed, app)
            .unwrap()
            .is_none()
    );
    let active = grant::finish_approval(&collection, pending).unwrap();
    assert!(active.ended_at.is_none());
    assert_eq!(
        grant::grant_for(&collection, s.feed, app).unwrap(),
        Some(active)
    );
}

#[test]
fn public_read_updates_the_folder_and_only_an_unedited_draft() {
    for edited in [None, Some(false), Some(true)] {
        let mut s = public_setup();
        if let Some(edited) = edited {
            pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
            if edited {
                public_edit(&s);
            }
        }
        let before = s.collection.draft(s.feed).unwrap();
        let hosted = s.xml.replace("Album", "Hosted Album");
        *s.server.body.lock().unwrap() = hosted.as_bytes().to_vec();
        pipeline::refresh_public(&mut s.collection, &s.web, s.feed).unwrap();
        let folder = s.library.read_feed_xml("album", "album.xml").unwrap();
        if edited == Some(true) {
            assert_eq!(folder, s.xml.as_bytes());
            let after = s.collection.draft(s.feed).unwrap().unwrap();
            let before = before.unwrap();
            assert_eq!(after.base_xml, before.base_xml);
            assert_eq!(after.draft_xml, before.draft_xml);
            assert_eq!(after.base_version, before.base_version);
        } else {
            assert_eq!(folder, hosted.as_bytes());
            let draft = if edited.is_none() {
                pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap()
            } else {
                s.collection.draft(s.feed).unwrap().unwrap()
            };
            assert_eq!(draft.base_xml, hosted.as_bytes());
            assert_eq!(draft.draft_xml, hosted.as_bytes());
            assert_eq!(
                draft.base_version,
                s.collection.feed(s.feed).unwrap().last_version
            );
        }
        assert_eq!(s.server.requests.lock().unwrap().len(), 1);
    }
}

#[test]
fn public_read_preserves_a_written_copy_and_the_user_selects_its_draft() {
    use pipeline::FolderCopyChoice;
    for choice in [
        FolderCopyChoice::KeepMyCopy,
        FolderCopyChoice::UseHostedFile,
    ] {
        let mut s = public_setup();
        let initial_snapshots = s.collection.snapshots(s.feed).unwrap();
        let copy_version = s.collection.feed(s.feed).unwrap().last_version.unwrap();
        s.collection.record_feed_write(s.feed, 1, None).unwrap();
        s.collection
            .record_written_xml(s.feed, s.xml.as_bytes())
            .unwrap();
        let hosted = s.xml.replace("Album", "Hosted Album");
        *s.server.body.lock().unwrap() = hosted.as_bytes().to_vec();
        pipeline::refresh_public(&mut s.collection, &s.web, s.feed).unwrap();
        assert_eq!(
            s.library.read_feed_xml("album", "album.xml").unwrap(),
            s.xml.as_bytes()
        );
        let row = s.collection.feed(s.feed).unwrap();
        assert_eq!(
            pipeline::public_comparison_base(&s.collection, Some(&s.library), &row)
                .unwrap()
                .and_then(|feed| feed.title)
                .as_deref(),
            Some("Hosted Album"),
            "ADR 0370 item 22. Keep the public version when the release folder keeps the written copy."
        );
        let earlier_snapshots = initial_snapshots;
        let initial_snapshots = s.collection.snapshots(s.feed).unwrap();
        assert_eq!(initial_snapshots.len(), earlier_snapshots.len() + 1);
        let error = pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::FolderCopyNotUploaded);
        assert!(s.collection.draft(s.feed).unwrap().is_none());
        let latest = hosted.replace("Hosted Album", "Latest Album");
        *s.server.body.lock().unwrap() = latest.as_bytes().to_vec();
        let draft =
            pipeline::resolve_folder_copy(&mut s.collection, &s.library, &s.web, s.feed, choice)
                .unwrap();
        assert_eq!(draft.base_xml, latest.as_bytes());
        assert_eq!(
            draft.base_version,
            s.collection.feed(s.feed).unwrap().last_version
        );
        let expected = match choice {
            FolderCopyChoice::KeepMyCopy => s.xml.as_bytes(),
            FolderCopyChoice::UseHostedFile => latest.as_bytes(),
        };
        assert_eq!(draft.draft_xml, expected);
        assert_eq!(
            s.library.read_feed_xml("album", "album.xml").unwrap(),
            expected
        );
        let snapshots = s.collection.snapshots(s.feed).unwrap();
        match choice {
            FolderCopyChoice::KeepMyCopy => assert_eq!(
                snapshots, initial_snapshots,
                "ADR 0370 item 22. Keep the first public snapshot when the user keeps the written copy."
            ),
            FolderCopyChoice::UseHostedFile => {
                assert_eq!(
                    snapshots.len(),
                    initial_snapshots.len() + 1,
                    "ADR 0370 item 22. Keep both the first public snapshot and the recovery copy."
                );
                assert_eq!(snapshots[1..], initial_snapshots);
                assert_eq!(snapshots[0].version, copy_version);
                assert_eq!(
                    s.collection.snapshot_xml(s.feed, snapshots[0].id).unwrap(),
                    s.xml.as_bytes()
                );
            }
        }
        assert_eq!(s.server.requests.lock().unwrap().len(), 2);
    }
}

#[test]
fn an_outside_read_updates_a_public_folder() {
    let mut s = public_setup();
    let row = s.collection.feed(s.feed).unwrap();
    let hosted = s.xml.replace("Album", "Hosted Album");
    *s.server.body.lock().unwrap() = hosted.as_bytes().to_vec();
    let read =
        studio_core::discover::read_public(&s.web, row.public_url.as_deref().unwrap()).unwrap();
    assert!(studio_core::outside::follow_move_read(&mut s.collection, &row, &read).unwrap());
    assert_eq!(
        s.library.read_feed_xml("album", "album.xml").unwrap(),
        hosted.as_bytes()
    );
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    assert_eq!(s.server.requests.lock().unwrap().len(), 1);
}

fn import_replacement(s: &Setup, replaces: &str) -> pipeline::ImportedFile {
    let source_dir = tempfile::tempdir_in("../../target").unwrap();
    let source = source_dir.path().join("Mix.mp3");
    fs::write(&source, b"new recording").unwrap();
    pipeline::import_replacement_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        "Mix.mp3",
        "audio/mpeg",
        Some(replaces),
    )
    .unwrap()
}

const AUDIO_ADDRESS: &str = "https://music.example/album/Old.mp3";

fn audio_replacement_setup(shared: bool) -> Setup {
    audio_replacement_setup_with_kind(shared, LocalFolder::KIND)
}

fn audio_replacement_setup_with_kind(shared: bool, kind: &str) -> Setup {
    let enclosure =
        format!("<enclosure url=\"{AUDIO_ADDRESS}\" type=\"audio/mpeg\" length=\"3\" />");
    let mut xml = FEED.replace(
        "<guid>track-1</guid>",
        &format!("<guid>track-1</guid>{enclosure}"),
    );
    if shared {
        xml = xml.replace(
            "</channel>",
            &format!("<item><guid>track-2</guid>{enclosure}</item></channel>"),
        );
    }
    let s = setup_with_kind(&xml, kind);
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    s.connector
        .write("album/Old.mp3", b"old", &Expected::Absent)
        .unwrap();
    fs::create_dir_all(s.library.path("album", "")).unwrap();
    fs::write(s.library.path("album", "Old.mp3"), b"old").unwrap();
    let sha = sha2::Sha256::digest(b"old")
        .iter()
        .fold(String::new(), |mut text, byte| {
            write!(text, "{byte:02x}").unwrap();
            text
        });
    s.collection
        .add_library_file(
            s.feed,
            "Old.mp3",
            3,
            Some(&sha),
            "audio/mpeg",
            true,
            Some(AUDIO_ADDRESS),
            None,
        )
        .unwrap();
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    inventory::scan(&s.collection, &s.hosts, host).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    s
}

fn select_audio(s: &Setup, track: usize, name: &str, bytes: &[u8]) -> pipeline::ImportedFile {
    let source = s.dir.path().join("incoming-audio");
    fs::write(&source, bytes).unwrap();
    let file = pipeline::import_replacement_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        name,
        "audio/mpeg",
        Some(AUDIO_ADDRESS),
    )
    .unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[track].value.enclosure = Some(Enclosure {
            url: file.planned.url.clone(),
            length: Some(bytes.len().to_string()),
            media_type: Some("audio/mpeg".into()),
        });
    })
    .unwrap();
    file
}

fn write_audio(s: &mut Setup) -> Result<Version, pipeline::PipelineError> {
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
}

#[test]
fn same_address_audio_replacement_writes_and_renames_the_library_file() {
    let mut s = audio_replacement_setup(false);
    let file = select_audio(&s, 0, "New.mp3", b"new recording");
    assert_eq!(file.planned.url.as_deref(), Some(AUDIO_ADDRESS));
    assert_eq!(
        fs::read(s.library.path("album", "Old.mp3")).unwrap(),
        b"old"
    );
    let staged = s.collection.library_file(file.library_file_id).unwrap();
    assert!(staged.path.starts_with("New."));
    s.collection = Collection::open(&s.dir.path().join("collection.sqlite")).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.audio_replacements, ["album/Old.mp3"]);
    let log = record_host(&mut s, false, None);
    write_audio(&mut s).unwrap();
    let changes = log.lock().unwrap();
    let audio = changes
        .iter()
        .position(|line| line == "write album/Old.mp3")
        .unwrap();
    let feed = changes
        .iter()
        .position(|line| line == "write album.xml")
        .unwrap();
    assert!(audio < feed);
    assert_eq!(
        s.connector.read("album/Old.mp3").unwrap().unwrap().bytes,
        b"new recording"
    );
    assert_eq!(
        fs::read(s.library.path("album", "Old.mp3")).unwrap(),
        b"new recording"
    );
    assert!(!s.library.path("album", &staged.path).exists());
    let files = s.collection.library_files(s.feed).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "Old.mp3");
    let written = s.connector.read("album.xml").unwrap().unwrap();
    let model = Feed::read(&Document::parse_bytes(&written.bytes).unwrap()).unwrap();
    assert_eq!(model.items[0].value.guid.as_deref(), Some("track-1"));
    assert_eq!(
        model.items[0]
            .value
            .enclosure
            .as_ref()
            .unwrap()
            .length
            .as_deref(),
        Some("13")
    );
}

#[test]
fn same_address_audio_replacement_stops_after_an_outside_file_change() {
    let mut s = audio_replacement_setup(false);
    select_audio(&s, 0, "New.mp3", b"new recording");
    let before = s.connector.read("album.xml").unwrap().unwrap();
    fs::write(s.dir.path().join("album/Old.mp3"), b"outside recording").unwrap();
    let error = write_audio(&mut s).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Conflict);
    assert_eq!(s.connector.read("album.xml").unwrap().unwrap(), before);
    assert_eq!(
        s.connector.read("album/Old.mp3").unwrap().unwrap().bytes,
        b"outside recording"
    );
    assert_eq!(
        fs::read(s.library.path("album", "Old.mp3")).unwrap(),
        b"old"
    );
}

#[test]
fn same_address_audio_replacement_discard_keeps_the_old_master() {
    let s = audio_replacement_setup(false);
    let file = select_audio(&s, 0, "New.mp3", b"new recording");
    let path = s
        .collection
        .library_file(file.library_file_id)
        .unwrap()
        .path;
    pipeline::discard_draft(&s.collection, s.feed).unwrap();
    s.collection.delete_draft(s.feed).unwrap();
    assert_eq!(
        fs::read(s.library.path("album", "Old.mp3")).unwrap(),
        b"old"
    );
    assert_eq!(
        fs::read(s.library.path("album", &path)).unwrap(),
        b"new recording"
    );
    assert_eq!(
        s.connector.read("album/Old.mp3").unwrap().unwrap().bytes,
        b"old"
    );
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    assert_eq!(
        pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed)
            .unwrap()
            .audio_replacements,
        Vec::<String>::new()
    );
}

#[test]
fn same_address_audio_with_unchanged_feed_facts_keeps_the_draft_changed() {
    let s = audio_replacement_setup(false);
    let source = s.dir.path().join("equal-length-audio");
    fs::write(&source, b"new").unwrap();
    pipeline::import_replacement_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        "New.mp3",
        "audio/mpeg",
        Some(AUDIO_ADDRESS),
    )
    .unwrap();
    let draft = s.collection.draft(s.feed).unwrap().unwrap();
    assert_eq!(draft.draft_xml, draft.base_xml);
    assert!(pipeline::draft_changed(&s.collection, s.feed).unwrap());
    assert!(pipeline::draft_edited(&s.collection, s.feed).unwrap());
    assert_eq!(
        pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed)
            .unwrap()
            .audio_replacements,
        ["album/Old.mp3"]
    );
}

#[test]
fn catalog_undo_keeps_a_later_audio_replacement_with_unchanged_feed_facts() {
    // ADR 0383 item 99. The step started the draft.
    let s = audio_replacement_setup(false);
    let title = pipeline::draft_model(&s.collection, s.feed)
        .unwrap()
        .0
        .title;
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Step".into());
    })
    .unwrap();
    studio_core::change_set::record_page_move_change_set(
        &s.collection,
        &[(s.feed, None)],
        &[],
        &[],
    )
    .unwrap();
    let source = s.dir.path().join("equal-length-audio");
    fs::write(&source, b"new").unwrap();
    pipeline::import_replacement_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        "New.mp3",
        "audio/mpeg",
        Some(AUDIO_ADDRESS),
    )
    .unwrap();
    undo_last_catalog_step(&s.collection).unwrap();
    assert_eq!(
        pipeline::draft_model(&s.collection, s.feed)
            .unwrap()
            .0
            .title,
        title
    );
    assert_eq!(
        pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed)
            .unwrap()
            .audio_replacements,
        ["album/Old.mp3"]
    );
}

#[test]
fn shared_audio_replacements_get_two_new_addresses_and_keep_the_old_file() {
    let mut s = audio_replacement_setup(true);
    let first = select_audio(&s, 0, "First.mp3", b"first replacement");
    let second = select_audio(&s, 1, "Second.mp3", b"second replacement");
    assert_ne!(first.planned.url.as_deref(), Some(AUDIO_ADDRESS));
    assert_ne!(second.planned.url.as_deref(), Some(AUDIO_ADDRESS));
    assert_ne!(first.planned.url, second.planned.url);
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            host,
            "album/Old.mp3",
        )
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.blocked.len(), 1);
    assert_eq!(diff.blocked[0].path, "album/Old.mp3");
    write_audio(&mut s).unwrap();
    assert_eq!(
        s.connector.read("album/Old.mp3").unwrap().unwrap().bytes,
        b"old"
    );
    assert_eq!(
        s.connector
            .read(&first.planned.path)
            .unwrap()
            .unwrap()
            .bytes,
        b"first replacement"
    );
    assert_eq!(
        s.connector
            .read(&second.planned.path)
            .unwrap()
            .unwrap()
            .bytes,
        b"second replacement"
    );
}

#[test]
fn a_different_audio_extension_uses_a_new_address_and_deletes_the_old_copy() {
    let mut s = audio_replacement_setup(false);
    let file = select_audio(&s, 0, "New.ogg", b"new recording");
    assert_ne!(file.planned.url.as_deref(), Some(AUDIO_ADDRESS));
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            host,
            "album/Old.mp3",
        )
        .unwrap();
    write_audio(&mut s).unwrap();
    assert!(s.connector.read("album/Old.mp3").unwrap().is_none());
    assert_eq!(
        s.connector.read(&file.planned.path).unwrap().unwrap().bytes,
        b"new recording"
    );
}

#[test]
fn an_audio_address_in_another_feed_or_its_draft_gets_a_new_address() {
    for (in_draft, missing_guid) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut s = audio_replacement_setup(false);
        let mut xml = if in_draft {
            FEED.to_owned()
        } else {
            FEED.replace("<guid>track-1</guid>", &format!("<guid>other-track</guid><enclosure url=\"{AUDIO_ADDRESS}\" type=\"audio/mpeg\" length=\"3\" />"))
        };
        if missing_guid {
            xml = xml.replace("<guid>other-track</guid>", "");
        }
        s.connector
            .write("other.xml", xml.as_bytes(), &Expected::Absent)
            .unwrap();
        let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
        let other = s
            .collection
            .add_feed(
                Some("https://music.example/other.xml"),
                Some((host, "other.xml")),
            )
            .unwrap();
        if in_draft {
            pipeline::start_draft(&s.collection, s.connector.as_ref(), other).unwrap();
            pipeline::edit_draft(&s.collection, other, |feed| {
                if missing_guid {
                    feed.items[0].value.guid = None;
                }
                feed.items[0].value.enclosure = Some(Enclosure {
                    url: Some(AUDIO_ADDRESS.into()),
                    length: Some("3".into()),
                    media_type: Some("audio/mpeg".into()),
                });
            })
            .unwrap();
        }
        let file = select_audio(&s, 0, "New.mp3", b"new recording");
        assert_ne!(file.planned.url.as_deref(), Some(AUDIO_ADDRESS));
        write_audio(&mut s).unwrap();
        assert_eq!(
            s.connector.read("album/Old.mp3").unwrap().unwrap().bytes,
            b"old"
        );
    }
}

#[test]
fn an_audio_address_shared_after_selection_stops_before_the_write() {
    let mut s = audio_replacement_setup(false);
    select_audio(&s, 0, "New.mp3", b"new recording");
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        let mut item = feed.items[0].value.clone();
        item.guid = Some("other-track".into());
        feed.items.push(Entry::new(item));
    })
    .unwrap();
    assert_eq!(
        write_audio(&mut s).unwrap_err().kind(),
        PipelineErrorKind::Conflict
    );
    assert_eq!(
        s.connector.read("album/Old.mp3").unwrap().unwrap().bytes,
        b"old"
    );
}

#[test]
fn an_unreadable_collection_feed_gives_the_audio_a_new_address() {
    let mut s = audio_replacement_setup(false);
    s.collection
        .add_feed(Some("https://unreadable.example/feed.xml"), None)
        .unwrap();
    let file = select_audio(&s, 0, "New.mp3", b"new recording");
    assert_ne!(file.planned.url.as_deref(), Some(AUDIO_ADDRESS));
    write_audio(&mut s).unwrap();
    assert_eq!(
        s.connector.read("album/Old.mp3").unwrap().unwrap().bytes,
        b"old"
    );
}

#[test]
fn an_unrecorded_library_file_is_kept_when_audio_gets_a_new_address() {
    let s = audio_replacement_setup(false);
    let old = s.collection.library_files(s.feed).unwrap()[0].id;
    s.collection.remove_library_file(old).unwrap();
    let file = select_audio(&s, 0, "Old.mp3", b"new recording");
    assert_ne!(file.planned.url.as_deref(), Some(AUDIO_ADDRESS));
    assert_ne!(
        s.collection
            .library_file(file.library_file_id)
            .unwrap()
            .path,
        "Old.mp3"
    );
    assert_eq!(
        fs::read(s.library.path("album", "Old.mp3")).unwrap(),
        b"old"
    );
}

#[test]
fn identical_pending_audio_for_different_tracks_gets_separate_library_files() {
    let mut s = audio_replacement_setup(false);
    let second_address = "https://music.example/album/Second.mp3";
    s.connector
        .write("album/Second.mp3", b"old second", &Expected::Absent)
        .unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        let mut item = feed.items[0].value.clone();
        item.guid = Some("track-2".into());
        item.enclosure.as_mut().unwrap().url = Some(second_address.into());
        feed.items.push(Entry::new(item));
    })
    .unwrap();
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    inventory::scan(&s.collection, &s.hosts, host).unwrap();
    let first = select_audio(&s, 0, "New.mp3", b"new recording");
    let source = s.dir.path().join("same-recording");
    fs::write(&source, b"new recording").unwrap();
    let second = pipeline::import_replacement_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        "New.mp3",
        "audio/mpeg",
        Some(second_address),
    )
    .unwrap();
    assert_ne!(first.library_file_id, second.library_file_id);
    assert_ne!(second.planned.url.as_deref(), Some(second_address));
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[1].value.enclosure.as_mut().unwrap().url = second.planned.url.clone();
        feed.items[1].value.enclosure.as_mut().unwrap().length = Some("13".into());
    })
    .unwrap();
    write_audio(&mut s).unwrap();
    assert_eq!(
        s.connector.read("album/Old.mp3").unwrap().unwrap().bytes,
        b"new recording"
    );
    assert_eq!(
        s.connector.read("album/Second.mp3").unwrap().unwrap().bytes,
        b"old second"
    );
    assert_eq!(
        s.connector
            .read(&second.planned.path)
            .unwrap()
            .unwrap()
            .bytes,
        b"new recording"
    );
}

#[test]
fn a_manual_audio_replacement_names_the_old_file_in_its_upload_row() {
    use studio_core::connector::{ManualHost, ManualHostConfig};
    let mut s = audio_replacement_setup(false);
    let manual = ManualHost::new(ManualHostConfig::default());
    let connector = s
        .collection
        .add_connector("manual", "By hand", &manual.config(), None)
        .unwrap();
    s.hosts.insert(connector, Box::new(manual));
    s.collection
        .set_feed_location(
            s.feed,
            connector,
            "album.xml",
            Some("https://music.example/album.xml"),
        )
        .unwrap();
    s.collection
        .set_files_connector(s.feed, Some(connector))
        .unwrap();
    let file = select_audio(&s, 0, "New.mp3", b"new recording");
    assert_ne!(file.planned.url.as_deref(), Some(AUDIO_ADDRESS));
    let rows =
        studio_core::manual_upload::refresh_rows(&s.collection, &s.hosts, s.feed, Vec::new())
            .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].replaces.as_deref(), Some(AUDIO_ADDRESS));
    assert_eq!(rows[0].file_id, file.library_file_id.0);
}

struct CorruptAudio(LocalFolder);

impl Connector for CorruptAudio {
    fn read(&self, path: &str) -> Result<Option<FileRead>, ConnectorError> {
        self.0.read(path)
    }
    fn write(
        &self,
        path: &str,
        bytes: &[u8],
        expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        if std::path::Path::new(path)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("mp3"))
        {
            self.0.write(path, b"bad recording", expected)
        } else {
            self.0.write(path, bytes, expected)
        }
    }
    fn public_url(&self, path: &str) -> Option<String> {
        self.0.public_url(path)
    }
    fn list(&self) -> Result<FileList, ConnectorError> {
        self.0.list()
    }
    fn stat(&self, path: &str) -> Result<Option<ListedFile>, ConnectorError> {
        self.0.stat(path)
    }
    fn delete(&self, path: &str, expected: &Stamp) -> Result<(), ConnectorError> {
        self.0.delete(path, expected)
    }
}

#[test]
fn same_address_audio_confirmation_checks_the_hash_before_the_feed_write() {
    let mut s = audio_replacement_setup(false);
    select_audio(&s, 0, "New.mp3", b"new recording");
    let before = s.connector.read("album.xml").unwrap().unwrap();
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.hosts.insert(
        host,
        Box::new(CorruptAudio(LocalFolder::new(
            s.dir.path(),
            Some("https://music.example".into()),
        ))),
    );
    assert_eq!(
        write_audio(&mut s).unwrap_err().kind(),
        PipelineErrorKind::NotVerified
    );
    assert_eq!(s.connector.read("album.xml").unwrap().unwrap(), before);
    assert_eq!(
        fs::read(s.library.path("album", "Old.mp3")).unwrap(),
        b"old"
    );
}

#[test]
fn lossless_audio_replacement_keeps_both_addresses() {
    let mut s = audio_replacement_setup(false);
    let flac_address = "https://music.example/album/Old.flac";
    s.connector
        .write("album/Old.flac", b"old flac", &Expected::Absent)
        .unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].value.alternate_enclosures =
            studio_core::feed::lossless_pair(AUDIO_ADDRESS, 3, flac_address, 8);
    })
    .unwrap();
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    inventory::scan(&s.collection, &s.hosts, host).unwrap();
    let mp3 = select_audio(&s, 0, "New.mp3", b"new mp3 recording");
    let source = s.dir.path().join("incoming-flac");
    fs::write(&source, b"new flac recording").unwrap();
    let flac = pipeline::import_replacement_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        "New.flac",
        "audio/flac",
        Some(AUDIO_ADDRESS),
    )
    .unwrap();
    assert_eq!(mp3.planned.url.as_deref(), Some(AUDIO_ADDRESS));
    assert_eq!(flac.planned.url.as_deref(), Some(flac_address));
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].value.alternate_enclosures =
            studio_core::feed::lossless_pair(AUDIO_ADDRESS, 17, flac_address, 18);
    })
    .unwrap();
    assert_eq!(
        pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed)
            .unwrap()
            .audio_replacements
            .len(),
        2
    );
    write_audio(&mut s).unwrap();
    assert_eq!(
        s.connector.read("album/Old.mp3").unwrap().unwrap().bytes,
        b"new mp3 recording"
    );
    assert_eq!(
        s.connector.read("album/Old.flac").unwrap().unwrap().bytes,
        b"new flac recording"
    );
    assert_eq!(
        fs::read(s.library.path("album", "Old.flac")).unwrap(),
        b"new flac recording"
    );
}

#[test]
fn blossom_audio_replacement_uses_a_new_address() {
    use studio_core::connector::BlossomHost;
    let server = TestBlossom::start();
    let secret_hex = "01".repeat(32);
    let keys = studio_core::nostr_events::parse_secret_key(&secret_hex).unwrap();
    let config = serde_json::json!({ "public_key": keys.public_key().to_hex(), "servers": [server.url()], "signing": "vault" }).to_string();
    let secret = serde_json::json!({ "secret_key": secret_hex }).to_string();
    let host = BlossomHost::from_config(
        &config,
        Some(secret.as_bytes()),
        Vec::new(),
        Signing::default(),
    )
    .unwrap();
    host.write("Old.mp3", b"old", &Expected::Absent).unwrap();
    let old_address = host.public_url("Old.mp3").unwrap();
    let xml = FEED.replace("<guid>track-1</guid>", &format!("<guid>track-1</guid><enclosure url=\"{old_address}\" type=\"audio/mpeg\" length=\"3\" />"));
    let mut s = setup_with(&xml);
    let connector = s
        .collection
        .add_connector("blossom", "Blossom", &config, None)
        .unwrap();
    s.hosts.insert(connector, Box::new(host));
    s.collection
        .set_files_connector(s.feed, Some(connector))
        .unwrap();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    inventory::scan(&s.collection, &s.hosts, connector).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let file = import_replacement(&s, &old_address);
    assert_ne!(file.planned.url.as_deref(), Some(old_address.as_str()));
    assert_ne!(file.planned.path, "Old.mp3");
    assert_eq!(
        pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed)
            .unwrap()
            .audio_replacements,
        Vec::<String>::new()
    );
}

#[test]
fn two_replacement_imports_keep_the_first_path_and_review_upload() {
    let s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    for path in ["A/Old.mp3", "Z/Old.mp3"] {
        s.connector.write(path, b"old", &Expected::Absent).unwrap();
    }
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    inventory::scan(&s.collection, &s.hosts, host).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let first = import_replacement(&s, "https://music.example/A/Old.mp3");
    reference_planned(&s, first.library_file_id);
    let second = import_replacement(&s, "https://music.example/Z/Old.mp3");
    reference_planned(&s, second.library_file_id);
    assert_eq!(first.library_file_id, second.library_file_id);
    assert_eq!(first.planned.path, "A/Mix.mp3");
    assert_eq!(second.planned, first.planned);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 1);
    assert_eq!(diff.operations[0].path, first.planned.path);
}

#[test]
fn a_stored_host_change_keeps_the_import_path_and_the_pending_move_path() {
    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    s.connector
        .write("Old/Old.mp3", b"old", &Expected::Absent)
        .unwrap();
    let source = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    inventory::scan(&s.collection, &s.hosts, source).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let imported = import_replacement(&s, "pending:Old/Old.mp3");
    assert_eq!(imported.planned.path, "Old/Mix.mp3");
    let target_dir = tempfile::tempdir_in("../../target").unwrap();
    let target_folder = LocalFolder::new(target_dir.path(), Some("https://target.example".into()));
    target_folder
        .write("Old/Old.mp3", b"other", &Expected::Absent)
        .unwrap();
    let target = s
        .collection
        .add_connector("local", "Target", &target_folder.config(), None)
        .unwrap();
    s.hosts.insert(target, Box::new(target_folder));
    inventory::scan(&s.collection, &s.hosts, target).unwrap();
    let row = s.collection.feed(s.feed).unwrap();
    let file = s.collection.library_file(imported.library_file_id).unwrap();
    let moved = inventory::planned_path_on(&s.collection, &s.hosts, &row, &file, target).unwrap();
    assert_eq!(moved.path, "album/Mix.mp3");
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Copy,
            Some(file.id),
            target,
            &moved.path,
        )
        .unwrap();
    s.collection
        .set_files_connector(s.feed, Some(target))
        .unwrap();
    let row = s.collection.feed(s.feed).unwrap();
    assert_eq!(
        inventory::planned_path(&s.collection, &s.hosts, &row, &file).unwrap(),
        moved
    );
    assert_eq!(
        inventory::planned_path_on(&s.collection, &s.hosts, &row, &file, source).unwrap(),
        imported.planned
    );
    reference_planned(&s, file.id);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 1);
    assert_eq!(diff.operations[0].path, moved.path);
}

#[test]
fn a_written_replacement_keeps_its_path_after_the_predecessor_is_deleted() {
    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    for (path, bytes) in [
        ("Other/Old.mp3", b"old!"),
        ("Songs/One.mp3", b"one!"),
        ("Songs/Two.mp3", b"two!"),
    ] {
        s.connector.write(path, bytes, &Expected::Absent).unwrap();
        s.collection
            .add_library_file(
                s.feed,
                path.rsplit('/').next().unwrap(),
                4,
                None,
                "audio/mpeg",
                false,
                Some(&format!("https://music.example/{path}")),
                None,
            )
            .unwrap();
    }
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    inventory::scan(&s.collection, &s.hosts, host).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let imported = import_replacement(&s, "https://music.example/Other/Old.mp3");
    assert_eq!(imported.planned.path, "Other/Mix.mp3");
    reference_planned(&s, imported.library_file_id);
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            host,
            "Other/Old.mp3",
        )
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert!(s.connector.read("Other/Old.mp3").unwrap().is_none());
    let row = s.collection.feed(s.feed).unwrap();
    let file = s.collection.library_file(imported.library_file_id).unwrap();
    let planned = inventory::planned_path(&s.collection, &s.hosts, &row, &file).unwrap();
    assert_eq!(planned.path, imported.planned.path);
    assert!(planned.on_host);
    assert!(file.local);
}

fn song_sha256() -> String {
    sha2::Sha256::digest(b"song")
        .iter()
        .fold(String::with_capacity(64), |mut text, byte| {
            write!(text, "{byte:02x}").unwrap();
            text
        })
}

fn pending_song_copy(
    keeps_source_path: bool,
) -> (
    Setup,
    tempfile::TempDir,
    ConnectorId,
    LibraryFileId,
    inventory::PlannedPath,
) {
    let mut s = setup_with_public_checks();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    let source_host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    let target_dir = tempfile::tempdir_in("../../target").unwrap();
    let target_folder = LocalFolder::new(target_dir.path(), Some("https://target.example".into()));
    let target = s
        .collection
        .add_connector("local", "Target", &target_folder.config(), None)
        .unwrap();
    for (name, bytes) in [("Art.jpg", b"art"), ("Other.jpg", b"pic")] {
        let path = format!("Existing/{name}");
        target_folder
            .write(&path, bytes, &Expected::Absent)
            .unwrap();
        s.collection
            .add_library_file(
                s.feed,
                name,
                3,
                None,
                "image/jpeg",
                false,
                Some(&format!("https://target.example/{path}")),
                None,
            )
            .unwrap();
    }
    s.hosts.insert(target, Box::new(target_folder));
    inventory::scan(&s.collection, &s.hosts, target).unwrap();
    let source_url = "https://music.example/Old/Song.mp3";
    let id = s
        .collection
        .add_library_file(
            s.feed,
            "Song.mp3",
            4,
            None,
            "audio/mpeg",
            false,
            Some(source_url),
            None,
        )
        .unwrap();
    if keeps_source_path {
        s.collection
            .keep_library_file_path(id, source_host, "Old/Song.mp3")
            .unwrap();
    }
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let row = s.collection.feed(s.feed).unwrap();
    let remote = s.collection.library_file(id).unwrap();
    let copy = inventory::planned_path_on(&s.collection, &s.hosts, &row, &remote, target).unwrap();
    assert_eq!(copy.path, "album/Song.mp3");
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Copy,
            Some(id),
            target,
            &copy.path,
        )
        .unwrap();
    (s, target_dir, target, id, copy)
}

#[test]
fn a_completed_copy_or_move_keeps_its_path_after_the_operation_is_removed() {
    completed_copy_or_move_keeps_its_path(false, false);
}

#[test]
fn a_confirmed_copy_or_move_keeps_its_path_during_recovery_and_after_completion() {
    completed_copy_or_move_keeps_its_path(true, false);
}

#[test]
fn recovery_keeps_the_target_path_of_a_copy_that_needs_no_upload() {
    completed_copy_or_move_keeps_its_path(true, true);
}

fn completed_copy_or_move_keeps_its_path(recovers: bool, already_on_host: bool) {
    for moves_files in [false, true] {
        for keeps_source_path in [false, true] {
            let (mut s, _target_dir, target, id, copy) = pending_song_copy(keeps_source_path);
            let source_host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
            if moves_files {
                s.collection
                    .set_files_connector(s.feed, Some(target))
                    .unwrap();
            }
            let url = copy.url.clone().unwrap();
            pipeline::edit_draft(&s.collection, s.feed, |feed| {
                feed.items.push(Entry::new(Item {
                    title: Some("Song".to_owned()),
                    enclosure: Some(Enclosure {
                        url: Some(url),
                        length: Some("4".to_owned()),
                        media_type: Some("audio/mpeg".to_owned()),
                    }),
                    ..Item::default()
                }));
            })
            .unwrap();
            let path = s.library.path("album", "Song.mp3");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"song").unwrap();
            let sha256 = song_sha256();
            s.collection
                .set_library_file_local(id, 4, &sha256, None)
                .unwrap();
            if already_on_host {
                s.hosts
                    .get(target)
                    .unwrap()
                    .write(&copy.path, b"song", &Expected::Absent)
                    .unwrap();
                inventory::scan(&s.collection, &s.hosts, target).unwrap();
            }
            let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
            let diff = if recovers {
                if already_on_host {
                    fail_feed_confirmation_with_existing_copy(&mut s, id, &copy, &diff);
                } else {
                    fail_copy_confirmation(&mut s, id, &copy, &diff.id);
                }
                pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap()
            } else {
                diff
            };
            pipeline::write_draft(
                &mut s.collection,
                &s.hosts,
                &s.library,
                &PassAll,
                &ScriptedReader::empty(),
                s.feed,
                &diff.id,
            )
            .unwrap();
            assert_eq!(s.collection.draft_operations(s.feed).unwrap(), Vec::new());
            let row = s.collection.feed(s.feed).unwrap();
            let file = s.collection.library_file(id).unwrap();
            assert_eq!(
                file.source_url.as_deref(),
                Some("https://music.example/Old/Song.mp3")
            );
            let planned =
                inventory::planned_path_on(&s.collection, &s.hosts, &row, &file, target).unwrap();
            assert_eq!(planned.path, copy.path);
            assert_eq!(planned.url, copy.url);
            assert!(planned.on_host);
            if keeps_source_path {
                assert_eq!(
                    inventory::planned_path_on(&s.collection, &s.hosts, &row, &file, source_host)
                        .unwrap()
                        .path,
                    "Old/Song.mp3"
                );
            }
            if moves_files {
                let host = s.hosts.get(target).unwrap();
                let stamp = host.stat(&copy.path).unwrap().unwrap().stamp;
                host.delete(&copy.path, &stamp).unwrap();
                inventory::scan(&s.collection, &s.hosts, target).unwrap();
                pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
                let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
                assert!(
                    diff.operations
                        .iter()
                        .any(|operation| operation.kind == OperationKind::Upload
                            && operation.connector_id == target
                            && operation.path == copy.path)
                );
            }
        }
    }
}

fn fail_feed_confirmation_with_existing_copy(
    s: &mut Setup,
    id: LibraryFileId,
    copy: &inventory::PlannedPath,
    diff: &pipeline::Diff,
) {
    assert!(
        !diff
            .operations
            .iter()
            .any(|op| op.library_file_id == Some(id.0))
    );
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &FailOn {
            failing: vec!["https://music.example/album.xml".to_owned()],
        },
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::NotReachable);
    assert_eq!(s.collection.draft_operations(s.feed).unwrap(), Vec::new());
    let row = s.collection.feed(s.feed).unwrap();
    let file = s.collection.library_file(id).unwrap();
    assert_eq!(
        inventory::planned_path_on(&s.collection, &s.hosts, &row, &file, copy.connector_id)
            .unwrap(),
        inventory::PlannedPath {
            on_host: true,
            ..copy.clone()
        }
    );
}

fn fail_copy_confirmation(
    s: &mut Setup,
    id: LibraryFileId,
    copy: &inventory::PlannedPath,
    diff_id: &DiffId,
) {
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &FailOn {
            failing: vec![copy.url.clone().unwrap()],
        },
        &ScriptedReader::empty(),
        s.feed,
        diff_id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::NotReachable);
    let operations = s.collection.draft_operations(s.feed).unwrap();
    assert!(operations.iter().any(|operation| {
        operation.kind == DraftOperationKind::Confirm
            && operation.library_file_id == Some(id)
            && operation.connector_id == copy.connector_id
            && operation.path == copy.path
    }));
    let row = s.collection.feed(s.feed).unwrap();
    let file = s.collection.library_file(id).unwrap();
    let planned =
        inventory::planned_path_on(&s.collection, &s.hosts, &row, &file, copy.connector_id)
            .unwrap();
    assert_eq!(planned.path, copy.path);
    assert!(planned.on_host);
}

#[test]
fn deleting_a_host_copy_removes_its_folder_evidence_only_on_that_host() {
    deleted_copy_removes_folder_evidence(None, true);
}

#[test]
fn deleting_a_downloaded_host_copy_removes_its_source_folder_evidence() {
    for source in [
        "https://music.example/Old/Song.mp3",
        "https://op3.dev/e/music.example/Old/Song.mp3",
        "pending:Old/Song.mp3",
    ] {
        for keeps_path in [false, true] {
            deleted_copy_removes_folder_evidence(Some(source), keeps_path);
        }
    }
}

fn prepare_deleted_song(
    s: &Setup,
    host: ConnectorId,
    source_url: Option<&str>,
    keeps_path: bool,
) -> LibraryFileId {
    if let Some(source_url) = source_url {
        let path = s.library.path("album", "Song.mp3");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"song").unwrap();
        let sha256 = song_sha256();
        let file = s
            .collection
            .add_library_file(
                s.feed,
                "Song.mp3",
                4,
                Some(&sha256),
                "audio/mpeg",
                true,
                Some(source_url),
                None,
            )
            .unwrap();
        if keeps_path {
            s.collection
                .keep_library_file_path(file, host, "Old/Song.mp3")
                .unwrap();
        }
        file
    } else {
        let source = s.dir.path().join("song-upload.mp3");
        fs::write(&source, b"song").unwrap();
        let imported = pipeline::import_into_library(
            &s.collection,
            &s.library,
            &s.hosts,
            s.feed,
            &source,
            "Song.mp3",
            "audio/mpeg",
            None,
        )
        .unwrap();
        assert_eq!(imported.planned.path, "Old/Song.mp3");
        imported.library_file_id
    }
}

fn deleted_copy_removes_folder_evidence(source_url: Option<&str>, keeps_path: bool) {
    let mut s = setup_with(&FEED.replace(
        "<guid>track-1</guid>",
        r#"<guid>track-1</guid><enclosure url="https://music.example/Old/Song.mp3" length="4" type="audio/mpeg"/>"#,
    ));
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    let other = s
        .collection
        .add_connector("local", "Other", "{}", None)
        .unwrap();
    s.connector
        .write("Old/Song.mp3", b"song", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, host).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let file = prepare_deleted_song(&s, host, source_url, keeps_path);
    s.collection
        .keep_library_file_path(file, other, "Old/Song.mp3")
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, host).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].value.enclosure = None;
    })
    .unwrap();
    s.collection
        .add_draft_operation(
            s.feed,
            DraftOperationKind::Delete,
            None,
            host,
            "Old/Song.mp3",
        )
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(
        diff.operations
            .iter()
            .any(|op| op.kind == OperationKind::Delete)
    );
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
    assert!(s.connector.stat("Old/Song.mp3").unwrap().is_none());
    s.collection = Collection::open(&s.dir.path().join("collection.sqlite")).unwrap();
    assert!(s.collection.library_file(file).unwrap().local);
    assert_eq!(
        s.collection
            .library_file(file)
            .unwrap()
            .source_url
            .as_deref(),
        source_url
    );
    assert_eq!(
        fs::read(s.library.path("album", "Song.mp3")).unwrap(),
        b"song"
    );
    let paths = s.collection.library_file_paths(s.feed).unwrap();
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].connector_id, other);
    s.connector
        .write("Old/Song.mp3", b"unrelated", &Expected::Absent)
        .unwrap();
    inventory::scan(&s.collection, &s.hosts, host).unwrap();
    let row = s.collection.feed(s.feed).unwrap();
    let deleted_file = s.collection.library_file(file).unwrap();
    assert_eq!(
        inventory::planned_path(&s.collection, &s.hosts, &row, &deleted_file)
            .unwrap()
            .path,
        "album/Song.mp3"
    );
    let source = s.dir.path().join("new-upload.mp3");
    fs::write(&source, b"new").unwrap();
    let imported = pipeline::import_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        s.feed,
        &source,
        "New.mp3",
        "audio/mpeg",
        None,
    )
    .unwrap();
    let row = s.collection.feed(s.feed).unwrap();
    let file = s.collection.library_file(imported.library_file_id).unwrap();
    assert_eq!(
        inventory::planned_path(&s.collection, &s.hosts, &row, &file)
            .unwrap()
            .path,
        "album/New.mp3"
    );
}

#[test]
fn a_host_address_move_checks_the_new_file_before_its_announcement() {
    use studio_core::{address, manual_upload};
    let mut s = setup();
    edit_title(&s);
    let first = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &first.id).unwrap();
    let before = s.collection.written_xml(s.feed).unwrap().unwrap();
    let server = studio_core::testing::TestServer::start(Vec::new());
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    address::prepare_host_address_move(&s.collection, s.feed, &server.url("/new")).unwrap();
    let movement = address::host_address_move(&s.collection, s.feed)
        .unwrap()
        .unwrap();
    let pointer = Feed::read(&Document::parse_bytes(&movement.pointer_bytes).unwrap()).unwrap();
    assert_eq!(pointer.new_feed_url.as_deref(), Some(movement.url.as_str()));
    assert_eq!(
        pointer.title,
        Feed::read(&Document::parse_bytes(&before).unwrap())
            .unwrap()
            .title
    );
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(announced(&diff), [(movement.url.clone(), true)]);
    let mut package =
        manual_upload::folder_package(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(package.len(), 1);
    assert_eq!(
        package[0].address.as_deref(),
        Some("https://music.example/album.xml")
    );
    // Use a local server for the earlier address check.
    package[0].address = Some(server.url("/old/album.xml"));
    write_s(&mut s, &diff.id).unwrap();
    manual_upload::record_folder_package(&s.collection, &s.hosts, s.feed, package).unwrap();
    let web = studio_core::web::Web::new();
    let check_upload = |s: &mut Setup| {
        let mut hosts = Hosts::new();
        let row = s.collection.feed(s.feed).unwrap();
        hosts.insert(
            row.connector_id.unwrap(),
            Box::new(LocalFolder::new(s.dir.path(), Some(server.url("/new")))),
        );
        manual_upload::check_upload(
            &mut s.collection,
            hosts,
            &s.library,
            &web,
            &ScriptedReader::empty(),
            s.feed,
            None,
        )
        .unwrap();
    };
    let pointer = String::from_utf8(movement.pointer_bytes.clone())
        .unwrap()
        .replace("Changed", "Earlier title");
    server.set(
        "/old/album.xml",
        200,
        pointer
            .replace(&movement.url, &server.url("/wrong"))
            .into_bytes(),
    );
    let files = manual_upload::saved_folder_package(&s.collection, s.feed).unwrap();
    assert!(!manual_upload::check_package(&web, &files)[0].matches);
    server.set("/old/album.xml", 200, pointer.into_bytes());
    let files = manual_upload::saved_folder_package(&s.collection, s.feed).unwrap();
    let checks = manual_upload::check_package(&web, &files);
    assert!(checks[0].matches);
    assert!(!checks[1].matches);
    check_upload(&mut s);
    assert_eq!(queued(&s.collection, s.feed), 0);
    server.set(
        "/new/album.xml",
        200,
        s.collection.written_xml(s.feed).unwrap().unwrap(),
    );
    check_upload(&mut s);
    let rows = announce::recent(&s.collection, s.feed).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].url, movement.url);
    check_upload(&mut s);
    assert_eq!(queued(&s.collection, s.feed), 1);
}

#[test]
fn a_host_address_move_completes_after_a_failed_confirmation_and_retry() {
    use studio_core::address;
    let mut s = setup_with_kind(FEED, "sftp");
    edit_title(&s);
    let first = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &first.id).unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let url = "https://new.example/album.xml";
    address::prepare_host_address_move(&s.collection, s.feed, "https://new.example").unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let reader = destination_reader(&s.collection, s.feed, url);
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &FailOn {
            failing: vec![url.to_owned()],
        },
        &reader,
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::NotReachable);
    assert!(s.collection.draft_feed_move(s.feed).unwrap().is_none());
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    assert!(
        s.collection
            .connector(host)
            .unwrap()
            .config
            .contains("music.example")
    );
    let retry = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &retry.id).unwrap();
    assert!(
        s.collection
            .connector(host)
            .unwrap()
            .config
            .contains("new.example")
    );
    assert!(
        address::host_address_move(&s.collection, s.feed)
            .unwrap()
            .unwrap()
            .completed
    );
}

#[test]
fn a_refused_same_path_address_move_restores_the_file_before_retry_or_discard() {
    use studio_core::address;
    for discard in [false, true] {
        let mut s = setup_with_kind(FEED, "sftp");
        edit_title(&s);
        let first = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
        write_s(&mut s, &first.id).unwrap();
        let before = s.connector.read("album.xml").unwrap().unwrap().bytes;
        pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
        address::prepare_host_address_move(&s.collection, s.feed, "https://new.example").unwrap();
        let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
        let error = write_s(&mut s, &diff.id).unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::BadMoveLink);
        assert_eq!(
            s.connector.read("album.xml").unwrap().unwrap().bytes,
            before
        );
        let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
        assert!(
            !s.collection
                .is_placed_feed_file(host, "album.xml", s.feed)
                .unwrap()
        );
        if discard {
            pipeline::discard_draft(&s.collection, s.feed).unwrap();
            assert_eq!(
                s.connector.read("album.xml").unwrap().unwrap().bytes,
                before
            );
        } else {
            let retry = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
            let reader = destination_reader(&s.collection, s.feed, "https://new.example/album.xml");
            pipeline::write_draft(
                &mut s.collection,
                &s.hosts,
                &s.library,
                &PassAll,
                &reader,
                s.feed,
                &retry.id,
            )
            .unwrap();
            assert_ne!(
                s.connector.read("album.xml").unwrap().unwrap().bytes,
                before
            );
        }
    }
}

#[test]
fn track_image_and_transcript_imports_use_the_track_name() {
    use studio_core::media::{self, ImportPlace};
    let s = setup();
    let image = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/media/image.png");
    let source = s.dir.path().join("words.srt");
    fs::write(&source, "1\n00:00:00,000 --> 00:00:01,000\nWords\n").unwrap();
    for (path, original, place, expected) in [
        (
            &image,
            "Art.png",
            ImportPlace::TrackImage {
                position: 5,
                title: "Peak Agentic Christmas".into(),
                name: None,
            },
            "05-peak-agentic-christmas.png",
        ),
        (
            &image,
            "Art.png",
            ImportPlace::TrackImage {
                position: 5,
                title: "Peak Agentic Christmas".into(),
                name: Some("My Art".into()),
            },
            "my-art.png",
        ),
        (
            &image,
            "Art.png",
            ImportPlace::TrackImage {
                position: 5,
                title: "Peak Agentic Christmas".into(),
                name: Some("  ".into()),
            },
            "05-peak-agentic-christmas.png",
        ),
        (
            &image,
            "Art.png",
            ImportPlace::Cover {
                name: Some("../../My Art!".into()),
            },
            "my-art.png",
        ),
        (
            &source,
            "words.srt",
            ImportPlace::Transcript {
                position: 5,
                title: "Peak Agentic Christmas".into(),
                name: None,
            },
            "05-peak-agentic-christmas.srt",
        ),
    ] {
        let mut imported = media::inspect(path, original).unwrap();
        pipeline::name_import(&s.collection, &s.library, s.feed, &mut imported, &place).unwrap();
        assert_eq!(imported.file_name, expected);
    }
}

#[test]
fn typed_import_names_keep_the_extension_and_resolve_folder_collisions() {
    use studio_core::media::{self, ImportPlace};
    let s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    let folder = s.library.path("album", "");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("my-art.png"), b"other bytes").unwrap();
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/media/image.png");
    let place = ImportPlace::Image {
        name: Some("My Art".into()),
    };
    let mut imported = media::inspect(&source, "Picture.PNG").unwrap();
    pipeline::name_import(&s.collection, &s.library, s.feed, &mut imported, &place).unwrap();
    assert_eq!(imported.file_name, "my-art-2.png");
    fs::copy(source, folder.join(&imported.file_name)).unwrap();
    let mut same = media::inspect(&imported.path, "Picture.PNG").unwrap();
    pipeline::name_import(&s.collection, &s.library, s.feed, &mut same, &place).unwrap();
    assert_eq!(same.file_name, imported.file_name);
}

#[test]
fn missing_file_repair_uploads_the_same_bytes_at_the_feed_address() {
    let mut s = audio_replacement_setup(false);
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    inventory::host_sha(&s.collection, &s.hosts, host, "album/Old.mp3").unwrap();
    let path = "album/Old.mp3";
    fs::remove_file(s.dir.path().join(path)).unwrap();
    let (feed, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    let missing = std::collections::HashMap::from([(AUDIO_ADDRESS.to_owned(), 404)]);
    let mut findings = studio_core::missing_file::findings(&feed, &missing, Language::En);
    studio_core::missing_file::set_repairs(
        &s.collection,
        &s.hosts,
        &s.library,
        s.feed,
        &mut findings,
        Language::En,
    )
    .unwrap();
    assert_eq!(
        findings[0].repair,
        Some(studio_core::feed_check::RepairKind::UploadTheFile)
    );
    assert!(
        studio_core::missing_file::repair(
            &s.collection,
            &s.hosts,
            &s.library,
            s.feed,
            AUDIO_ADDRESS
        )
        .unwrap()
    );
    assert!(
        studio_core::missing_file::repair(
            &s.collection,
            &s.hosts,
            &s.library,
            s.feed,
            AUDIO_ADDRESS
        )
        .unwrap()
    );
    assert_eq!(s.collection.draft_operations(s.feed).unwrap().len(), 1);
    assert!(!s.dir.path().join(path).exists());
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let rows =
        studio_core::review::missing_file_rows(&feed, &missing, &diff.operations, Language::En);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].level, studio_core::feed_check::FindingLevel::Notice);
    assert_eq!(
        rows[0].text,
        format!("Studio uploads {AUDIO_ADDRESS} with this write.")
    );
    write_audio(&mut s).unwrap();
    let hosted = fs::read(s.dir.path().join(path)).unwrap();
    assert_eq!(sha2::Sha256::digest(&hosted), sha2::Sha256::digest(b"old"));
    s.hosts.insert_locked(ConnectorId(-1));
    studio_core::missing_file::set_repairs(
        &s.collection,
        &s.hosts,
        &s.library,
        s.feed,
        &mut findings,
        Language::En,
    )
    .unwrap();
}

#[test]
fn a_missing_file_with_no_library_bytes_warns_and_does_not_stop_the_write() {
    let mut s = audio_replacement_setup(false);
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    inventory::host_sha(&s.collection, &s.hosts, host, "album/Old.mp3").unwrap();
    fs::remove_file(s.dir.path().join("album/Old.mp3")).unwrap();
    fs::remove_file(s.library.path("album", "Old.mp3")).unwrap();
    let (feed, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    let missing = std::collections::HashMap::from([(AUDIO_ADDRESS.to_owned(), 410)]);
    let mut findings = studio_core::missing_file::findings(&feed, &missing, Language::En);
    studio_core::missing_file::set_repairs(
        &s.collection,
        &s.hosts,
        &s.library,
        s.feed,
        &mut findings,
        Language::En,
    )
    .unwrap();
    assert_eq!(
        findings[0].repair,
        Some(studio_core::feed_check::RepairKind::ChooseAFile)
    );
    assert!(
        !studio_core::missing_file::repair(
            &s.collection,
            &s.hosts,
            &s.library,
            s.feed,
            AUDIO_ADDRESS
        )
        .unwrap()
    );
    let rows = studio_core::review::missing_file_rows(&feed, &missing, &[], Language::En);
    assert_eq!(
        rows[0].level,
        studio_core::feed_check::FindingLevel::Warning
    );
    assert_eq!(
        rows[0].text,
        format!("{AUDIO_ADDRESS} is not on the file host.")
    );
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Changed title".into());
    })
    .unwrap();
    write_audio(&mut s).unwrap();
    assert!(!s.dir.path().join("album/Old.mp3").exists());
}

#[test]
fn undo_of_missing_file_repair_keeps_inventory_and_writes_without_upload() {
    let mut s = audio_replacement_setup(false);
    let path = "album/Old.mp3";
    fs::remove_file(s.dir.path().join(path)).unwrap();
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    let before = s.collection.host_file(host, path).unwrap();
    let paths = s.collection.library_file_paths(s.feed).unwrap();
    assert!(
        studio_core::missing_file::repair(
            &s.collection,
            &s.hosts,
            &s.library,
            s.feed,
            AUDIO_ADDRESS
        )
        .unwrap()
    );
    assert_eq!(s.collection.host_file(host, path).unwrap(), before);
    assert_eq!(s.collection.library_file_paths(s.feed).unwrap(), paths);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert!(
        diff.operations
            .iter()
            .any(|op| op.kind == pipeline::OperationKind::Upload)
    );
    let operation = s.collection.draft_operations(s.feed).unwrap().remove(0);
    s.collection
        .remove_draft_operation(s.feed, operation.id)
        .unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.title = Some("Changed title".into());
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    assert_eq!(diff.operations.len(), 0);
    write_audio(&mut s).unwrap();
    assert!(!s.dir.path().join(path).exists());
}

const MOVED_AUDIO: &str = "https://music.example/album/New.mp3";

fn file_move(s: &Setup) -> bool {
    studio_core::file_address::add(
        &s.collection,
        &s.hosts,
        &s.library,
        s.feed,
        AUDIO_ADDRESS,
        MOVED_AUDIO,
    )
    .unwrap()
    .is_some()
}

#[test]
fn file_address_facts_check_the_host_library_status_and_planned_copy() {
    use studio_core::feed_reads::{ScriptedFileReads, ScriptedIndexReads};
    use studio_core::file_address::{self, Status};
    let s = audio_replacement_setup(false);
    let index = ScriptedIndexReads::empty().with_feed(Ok(None));
    for (code, expected) in [
        (404, Status::Missing { http_status: 404 }),
        (410, Status::Missing { http_status: 410 }),
        (200, Status::Present),
        (500, Status::Unknown),
    ] {
        let inputs = file_address::inputs(
            &s.collection,
            &s.hosts,
            &s.library,
            s.feed,
            AUDIO_ADDRESS,
            MOVED_AUDIO,
        )
        .unwrap();
        let files = ScriptedFileReads::empty().with_status(MOVED_AUDIO, code);
        let (facts, _) = file_address::read(&inputs, &files, &index);
        assert!(facts.movable);
        assert_eq!(facts.status, expected);
        assert_eq!(files.reads(), [MOVED_AUDIO]);
    }
    for (old, new) in [
        (AUDIO_ADDRESS, "https://other.example/New.mp3"),
        ("https://music.example/not-in-library.mp3", MOVED_AUDIO),
    ] {
        let inputs =
            file_address::inputs(&s.collection, &s.hosts, &s.library, s.feed, old, new).unwrap();
        let (facts, _) = file_address::read(&inputs, &ScriptedFileReads::empty(), &index);
        assert!(!facts.movable);
        assert!(
            file_address::add(&s.collection, &s.hosts, &s.library, s.feed, old, new)
                .unwrap()
                .is_none()
        );
    }
    assert!(file_move(&s));
    let inputs = file_address::inputs(
        &s.collection,
        &s.hosts,
        &s.library,
        s.feed,
        AUDIO_ADDRESS,
        MOVED_AUDIO,
    )
    .unwrap();
    let (facts, _) = file_address::read(
        &inputs,
        &ScriptedFileReads::empty().with_status(MOVED_AUDIO, 404),
        &index,
    );
    assert_eq!(facts.status, Status::Present);
}

/// Put `url` in the audio field of the first track of the draft.
fn set_audio(s: &Setup, url: &str) {
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].value.enclosure.as_mut().unwrap().url = Some(url.into());
    })
    .unwrap();
}

/// The planned operations of the draft, as kind and path.
fn planned_moves(s: &Setup) -> Vec<(studio_core::collection::DraftOperationKind, String)> {
    let operations = s.collection.draft_operations(s.feed).unwrap();
    operations
        .into_iter()
        .map(|op| (op.kind, op.path))
        .collect()
}

#[test]
fn a_second_address_change_moves_the_file_from_its_real_place() {
    use studio_core::collection::DraftOperationKind::{Copy, Hold};
    use studio_core::file_address;
    let second = "https://music.example/album/Second.mp3";
    let old = "album/Old.mp3".to_owned();
    // The first change is kept with no move. Then the second change moves the file.
    let s = audio_replacement_setup(false);
    set_audio(&s, second);
    let add = |s: &Setup, old: &str, new: &str| {
        file_address::add(&s.collection, &s.hosts, &s.library, s.feed, old, new).unwrap()
    };
    let remove = |s: &Setup, old: &str, new: &str, replaced: &file_address::Replaced| {
        let (hosts, library) = (&s.hosts, &s.library);
        file_address::remove(&s.collection, hosts, library, s.feed, old, new, replaced).unwrap();
    };
    let replaced = add(&s, MOVED_AUDIO, second).expect("ADR 0384 item 130");
    assert_eq!(replaced, file_address::Replaced::default());
    assert_eq!(
        planned_moves(&s),
        [(Copy, "album/Second.mp3".to_owned()), (Hold, old.clone())]
    );
    remove(&s, MOVED_AUDIO, second, &replaced);
    assert_eq!(planned_moves(&s), []);

    // A second move takes the place of the first one.
    set_audio(&s, MOVED_AUDIO);
    let first = add(&s, AUDIO_ADDRESS, MOVED_AUDIO).unwrap();
    set_audio(&s, second);
    let replaced = add(&s, MOVED_AUDIO, second).unwrap();
    let moves = |s: &Setup| {
        let mut moves = planned_moves(s);
        moves.sort_by(|one, two| one.1.cmp(&two.1));
        moves
    };
    let hold = (Hold, old);
    assert_eq!(
        moves(&s),
        [hold.clone(), (Copy, "album/Second.mp3".to_owned())]
    );

    // The undo of the second move gives the first move back (ADR 0375 item 9).
    assert_eq!(replaced.copies, [MOVED_AUDIO]);
    remove(&s, MOVED_AUDIO, second, &replaced);
    set_audio(&s, MOVED_AUDIO);
    assert_eq!(moves(&s), [(Copy, "album/New.mp3".to_owned()), hold]);
    remove(&s, AUDIO_ADDRESS, MOVED_AUDIO, &first);
    assert_eq!(planned_moves(&s), []);
}

#[test]
fn the_undo_of_a_file_move_keeps_an_older_hold() {
    use studio_core::collection::DraftOperationKind::Hold;
    use studio_core::file_address;
    let s = audio_replacement_setup(false);
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    s.collection
        .add_hold_operation(s.feed, host, "album/Old.mp3", host, 3)
        .unwrap();
    set_audio(&s, MOVED_AUDIO);
    let (hosts, library) = (&s.hosts, &s.library);
    let (old, new) = (AUDIO_ADDRESS, MOVED_AUDIO);
    let replaced = file_address::add(&s.collection, hosts, library, s.feed, old, new)
        .unwrap()
        .unwrap();
    assert!(replaced.hold);
    // The undo of an equal second move keeps the first move.
    let first = planned_moves(&s);
    let again = file_address::add(&s.collection, hosts, library, s.feed, old, new)
        .unwrap()
        .unwrap();
    file_address::remove(&s.collection, hosts, library, s.feed, old, new, &again).unwrap();
    assert_eq!(planned_moves(&s).len(), first.len());
    file_address::remove(&s.collection, hosts, library, s.feed, old, new, &replaced).unwrap();
    assert_eq!(planned_moves(&s), [(Hold, "album/Old.mp3".to_owned())]);
}

#[test]
fn a_second_address_change_gives_no_move_when_the_source_is_not_certain() {
    let old = "https://music.example/not-in-library.mp3";
    let is_movable = |s: &Setup, old: &str| {
        let (hosts, library) = (&s.hosts, &s.library);
        studio_core::file_address::add(&s.collection, hosts, library, s.feed, old, MOVED_AUDIO)
            .unwrap()
            .is_some()
    };
    // The file is still in the feed.
    let s = audio_replacement_setup(false);
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].value.enclosure.as_mut().unwrap().url = Some(MOVED_AUDIO.into());
        feed.items[0].value.image = Some(AUDIO_ADDRESS.into());
    })
    .unwrap();
    assert!(!is_movable(&s, old));
    // A new field also has the new address.
    let s = audio_replacement_setup(false);
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].value.enclosure.as_mut().unwrap().url = Some(MOVED_AUDIO.into());
        feed.items[0].value.image = Some(MOVED_AUDIO.into());
    })
    .unwrap();
    assert!(!is_movable(&s, old));
    // An item with no GUID also has the new address.
    let s = audio_replacement_setup(false);
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].value.enclosure.as_mut().unwrap().url = Some(MOVED_AUDIO.into());
        let mut item = feed.items[0].clone();
        item.value.guid = None;
        feed.items.push(item);
    })
    .unwrap();
    assert!(!is_movable(&s, old));
    // Only the OP3 prefix changed.
    let s = audio_replacement_setup(false);
    set_audio(&s, MOVED_AUDIO);
    assert!(!is_movable(&s, &format!("https://op3.dev/e/{MOVED_AUDIO}")));
    assert!(is_movable(&s, old));
}

#[test]
fn a_staged_lossless_file_gets_its_names_with_no_conversion() {
    use studio_core::media::{self, ImportPlace};
    let s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    let folder = s.library.path("album", "");
    fs::create_dir_all(&folder).unwrap();
    let media_folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/media");
    let place = ImportPlace::Track {
        position: 1,
        title: "Song".into(),
        name: None,
    };
    for name in ["tagged.wav", "tagged.flac"] {
        // A number sign in the name does not hide the file type.
        let brought = name.replace("tagged", "Song #1");
        let inspected = media::inspect(&media_folder.join(name), &brought).unwrap();
        let plan = |facts: &mut media::Imported, reserved: &[String]| {
            pipeline::name_staged_import(&s.collection, &s.library, s.feed, facts, &place, reserved)
                .unwrap()
        };
        let mut facts = inspected.clone();
        assert!(plan(&mut facts, &[]));
        assert_eq!(facts.file_name, "01-song.mp3");
        assert_eq!(facts.lossless.unwrap().file_name, "01-song.flac");
        let mut facts = inspected.clone();
        assert!(plan(&mut facts, &["01-song.mp3".to_owned()]));
        assert_eq!(facts.file_name, "01-song-2.mp3");
        // Only the bytes of the new FLAC file show if this is the same file.
        fs::write(folder.join("01-song.flac"), b"other bytes").unwrap();
        let mut facts = inspected.clone();
        assert!(!plan(&mut facts, &[]));
        assert_eq!(facts, inspected);
        fs::remove_file(folder.join("01-song.flac")).unwrap();
    }
}

#[test]
fn file_address_read_failure_gives_unknown() {
    use studio_core::feed_reads::{FileReads, Probe, ScriptedIndexReads};
    struct Failed;
    impl FileReads for Failed {
        fn facts(&self, _: &str) -> (Option<u16>, Result<Option<u64>, String>) {
            (None, Err("No answer".into()))
        }
        fn size(&self, _: &str) -> Result<Option<u64>, String> {
            Err("No answer".into())
        }
        fn probe(&self, _: &str) -> Result<Option<Probe>, String> {
            Err("No answer".into())
        }
    }
    let s = audio_replacement_setup(false);
    let inputs = studio_core::file_address::inputs(
        &s.collection,
        &s.hosts,
        &s.library,
        s.feed,
        AUDIO_ADDRESS,
        MOVED_AUDIO,
    )
    .unwrap();
    let (facts, _) =
        studio_core::file_address::read(&inputs, &Failed, &ScriptedIndexReads::empty());
    assert_eq!(facts.status, studio_core::file_address::Status::Unknown);
    assert!(!facts.index_has_old);
}

#[test]
fn file_address_move_is_idempotent_and_write_keeps_the_old_copy() {
    let mut s = audio_replacement_setup(false);
    assert!(file_move(&s));
    let before = s.collection.draft_operations(s.feed).unwrap();
    assert!(file_move(&s));
    assert_eq!(s.collection.draft_operations(s.feed).unwrap(), before);
    assert_eq!(before.len(), 2);
    assert_eq!(
        before[0].kind,
        studio_core::collection::DraftOperationKind::Copy
    );
    assert_eq!(
        before[1].kind,
        studio_core::collection::DraftOperationKind::Hold
    );
    assert!(!s.dir.path().join("album/New.mp3").exists());
    assert_eq!(s.collection.old_copies(s.feed).unwrap(), Vec::new());
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].value.enclosure.as_mut().unwrap().url = Some(MOVED_AUDIO.into());
    })
    .unwrap();
    write_audio(&mut s).unwrap();
    assert_eq!(
        fs::read(s.dir.path().join("album/New.mp3")).unwrap(),
        b"old"
    );
    assert_eq!(
        fs::read(s.dir.path().join("album/Old.mp3")).unwrap(),
        b"old"
    );
    let old = s.collection.old_copies(s.feed).unwrap();
    assert_eq!(old.len(), 1);
    assert_eq!(old[0].path, "album/Old.mp3");
    assert_eq!(old[0].wait_days, studio_core::moves::DEFAULT_WAIT_DAYS);
}

#[test]
fn file_address_remove_and_operation_undo_write_without_a_move() {
    for operation in [None, Some(0), Some(1)] {
        let mut s = audio_replacement_setup(false);
        assert!(file_move(&s));
        if let Some(operation) = operation {
            let copy = s.collection.draft_operations(s.feed).unwrap()[operation].id;
            assert!(
                studio_core::file_address::undo_operation(
                    &s.collection,
                    &s.hosts,
                    &s.library,
                    s.feed,
                    copy
                )
                .unwrap()
            );
        } else {
            studio_core::file_address::remove(
                &s.collection,
                &s.hosts,
                &s.library,
                s.feed,
                AUDIO_ADDRESS,
                MOVED_AUDIO,
                &studio_core::file_address::Replaced::default(),
            )
            .unwrap();
            studio_core::file_address::remove(
                &s.collection,
                &s.hosts,
                &s.library,
                s.feed,
                AUDIO_ADDRESS,
                MOVED_AUDIO,
                &studio_core::file_address::Replaced::default(),
            )
            .unwrap();
        }
        assert_eq!(s.collection.draft_operations(s.feed).unwrap(), Vec::new());
        edit_title(&s);
        let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
        assert_eq!(diff.operations.len(), 0);
        write_audio(&mut s).unwrap();
        assert!(!s.dir.path().join("album/New.mp3").exists());
        assert_eq!(s.collection.old_copies(s.feed).unwrap(), Vec::new());
    }
}

#[test]
fn file_address_review_warns_only_for_a_held_feed_and_an_address_in_the_base() {
    use studio_core::feed_reads::{ScriptedFileReads, ScriptedIndexReads};
    let s = audio_replacement_setup(false);
    assert!(file_move(&s));
    for held in [false, true] {
        let record = held.then_some(studio_core::musicindex::IndexFeed {
            url: None,
            title: None,
            last_build_date: None,
            medium: None,
        });
        let index = ScriptedIndexReads::empty().with_feed(Ok(record));
        let inputs = studio_core::file_address::inputs(
            &s.collection,
            &s.hosts,
            &s.library,
            s.feed,
            AUDIO_ADDRESS,
            MOVED_AUDIO,
        )
        .unwrap();
        let (facts, net) =
            studio_core::file_address::read(&inputs, &ScriptedFileReads::empty(), &index);
        assert_eq!(facts.index_has_old, held);
        let rows = studio_core::review::file_move_rows(
            &s.collection,
            &s.hosts,
            s.feed,
            Some(&net),
            Language::En,
        )
        .unwrap();
        assert_eq!(rows.len(), usize::from(held));
        if held {
            assert_eq!(
                rows[0].level,
                studio_core::feed_check::FindingLevel::Warning
            );
            assert_eq!(
                rows[0].text,
                "Music Index has this file at the old address. Apps can get an error until Music Index reads the changed feed."
            );
            let absent = studio_core::file_address::inputs(
                &s.collection,
                &s.hosts,
                &s.library,
                s.feed,
                "https://music.example/absent.mp3",
                MOVED_AUDIO,
            )
            .unwrap();
            assert!(
                !studio_core::file_address::read(&absent, &ScriptedFileReads::empty(), &index)
                    .0
                    .index_has_old
            );
        }
    }
}

#[test]
fn file_address_write_checks_the_new_copy_before_it_records_the_old_copy() {
    struct RefuseNew;
    impl pipeline::AddressCheck for RefuseNew {
        fn check(&self, url: &str) -> Result<(), String> {
            if url == MOVED_AUDIO {
                Err("No file at this address".into())
            } else {
                Ok(())
            }
        }
    }
    let mut s = audio_replacement_setup_with_kind(false, "test");
    assert!(file_move(&s));
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].value.enclosure.as_mut().unwrap().url = Some(MOVED_AUDIO.into());
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &RefuseNew,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), pipeline::PipelineErrorKind::NotReachable);
    assert_eq!(
        fs::read(s.dir.path().join("album/Old.mp3")).unwrap(),
        b"old"
    );
    assert_eq!(
        fs::read(s.dir.path().join("album/New.mp3")).unwrap(),
        b"old"
    );
    assert_eq!(s.collection.old_copies(s.feed).unwrap(), Vec::new());
    write_audio(&mut s).unwrap();
    assert_eq!(s.collection.old_copies(s.feed).unwrap().len(), 1);
}

#[test]
fn file_address_remove_and_undo_preserve_other_moves_of_the_same_file() {
    use studio_core::file_address;
    const SECOND_OLD: &str = "https://music.example/album/Second.mp3";
    const SECOND_NEW: &str = "https://music.example/album/Other.mp3";
    for selected in [None, Some(0), Some(1)] {
        let s = audio_replacement_setup(false);
        let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
        s.connector
            .write("album/Second.mp3", b"old", &Expected::Absent)
            .unwrap();
        inventory::scan(&s.collection, &s.hosts, host).unwrap();
        inventory::host_sha(&s.collection, &s.hosts, host, "album/Second.mp3").unwrap();
        assert!(file_move(&s));
        assert!(
            file_address::add(
                &s.collection,
                &s.hosts,
                &s.library,
                s.feed,
                SECOND_OLD,
                SECOND_NEW
            )
            .unwrap()
            .is_some()
        );
        let before = s.collection.draft_operations(s.feed).unwrap();
        if let Some(selected) = selected {
            assert!(
                file_address::undo_operation(
                    &s.collection,
                    &s.hosts,
                    &s.library,
                    s.feed,
                    before[selected].id
                )
                .unwrap()
            );
        } else {
            file_address::remove(
                &s.collection,
                &s.hosts,
                &s.library,
                s.feed,
                AUDIO_ADDRESS,
                MOVED_AUDIO,
                &studio_core::file_address::Replaced::default(),
            )
            .unwrap();
        }
        let after = s.collection.draft_operations(s.feed).unwrap();
        assert!(after.contains(&before[2]));
        assert!(after.contains(&before[3]));
        assert_eq!(after.len(), if selected.is_some() { 3 } else { 2 });
        if let Some(selected) = selected {
            assert!(!after.contains(&before[selected]));
            assert!(after.contains(&before[1 - selected]));
        }
    }
}

#[test]
fn file_address_record_without_local_bytes_moves_from_the_host() {
    use studio_core::feed_reads::{ScriptedFileReads, ScriptedIndexReads};
    let mut s = audio_replacement_setup(false);
    let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
    inventory::host_sha(&s.collection, &s.hosts, host, "album/Old.mp3").unwrap();
    let file = s.collection.library_files(s.feed).unwrap().remove(0);
    s.collection.set_library_file_remote(file.id).unwrap();
    fs::remove_file(s.library.path("album", "Old.mp3")).unwrap();
    s.collection
        .set_asset_rules(
            Some(studio_core::collection::AssetRules {
                incoming: s.dir.path().join("incoming"),
            }),
            1,
        )
        .unwrap();
    let inputs = studio_core::file_address::inputs(
        &s.collection,
        &s.hosts,
        &s.library,
        s.feed,
        AUDIO_ADDRESS,
        MOVED_AUDIO,
    )
    .unwrap();
    assert!(
        studio_core::file_address::read(
            &inputs,
            &ScriptedFileReads::empty(),
            &ScriptedIndexReads::empty()
        )
        .0
        .movable
    );
    assert!(file_move(&s));
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].value.enclosure.as_mut().unwrap().url = Some(MOVED_AUDIO.into());
    })
    .unwrap();
    write_audio(&mut s).unwrap();
    assert_eq!(
        fs::read(s.dir.path().join("album/New.mp3")).unwrap(),
        b"old"
    );
    assert_eq!(
        fs::read(s.dir.path().join("album/Old.mp3")).unwrap(),
        b"old"
    );
    assert_eq!(s.collection.old_copies(s.feed).unwrap().len(), 1);
    assert!(!s.library.path("album", "Old.mp3").exists());
}

#[test]
fn file_address_removal_needs_no_bytes_or_library_record() {
    for remove_record in [false, true] {
        let s = audio_replacement_setup(false);
        assert!(file_move(&s));
        fs::remove_file(s.library.path("album", "Old.mp3")).unwrap();
        if remove_record {
            let file = s.collection.library_files(s.feed).unwrap().remove(0);
            s.collection.remove_library_file(file.id).unwrap();
        }
        studio_core::file_address::remove(
            &s.collection,
            &s.hosts,
            &s.library,
            s.feed,
            AUDIO_ADDRESS,
            MOVED_AUDIO,
            &studio_core::file_address::Replaced::default(),
        )
        .unwrap();
        assert_eq!(s.collection.draft_operations(s.feed).unwrap(), Vec::new());
    }
}

#[test]
fn file_address_planned_upload_uses_stored_facts_without_a_host_read() {
    use studio_core::feed_reads::{ScriptedFileReads, ScriptedIndexReads};
    use studio_core::file_address::{self, Status};
    for explicit_copy in [false, true] {
        let mut s = audio_replacement_setup(false);
        let host = s.collection.feed(s.feed).unwrap().connector_id.unwrap();
        let path = if explicit_copy {
            "album/New.mp3"
        } else {
            "album/Old.mp3"
        };
        let address = if explicit_copy {
            MOVED_AUDIO
        } else {
            AUDIO_ADDRESS
        };
        if explicit_copy {
            assert!(file_move(&s));
            s.connector.write(path, b"old", &Expected::Absent).unwrap();
            inventory::scan(&s.collection, &s.hosts, host).unwrap();
        }
        assert!(
            s.collection
                .host_file(host, path)
                .unwrap()
                .unwrap()
                .sha256
                .is_none()
        );
        s.hosts.insert(
            host,
            Box::new(CheckedHost {
                inner: LocalFolder::new(s.dir.path(), Some("https://music.example".into())),
                wrong_size: None,
                missing: None,
                no_read: Some(path.into()),
            }),
        );
        let inputs = file_address::inputs(
            &s.collection,
            &s.hosts,
            &s.library,
            s.feed,
            AUDIO_ADDRESS,
            address,
        )
        .unwrap();
        let (facts, _) = file_address::read(
            &inputs,
            &ScriptedFileReads::empty().with_status(address, 404),
            &ScriptedIndexReads::empty(),
        );
        assert_eq!(facts.status, Status::Present);
        let mut findings = studio_core::missing_file::findings(
            &pipeline::draft_model(&s.collection, s.feed).unwrap().0,
            &std::collections::HashMap::from([(address.to_owned(), 404)]),
            Language::En,
        );
        studio_core::missing_file::set_repairs(
            &s.collection,
            &s.hosts,
            &s.library,
            s.feed,
            &mut findings,
            Language::En,
        )
        .unwrap();
        assert!(
            s.collection
                .host_file(host, path)
                .unwrap()
                .unwrap()
                .sha256
                .is_none()
        );
    }
}

fn assert_stream_alternate(s: &Setup, guid: &str, address: &str, media_type: &str) {
    let xml = live(s);
    assert!(xml.contains("<podcast:alternateEnclosure"), "{xml}");
    assert!(xml.contains("<podcast:source"), "{xml}");
    assert!(xml.contains("<enclosure"), "{xml}");
    assert!(xml.contains("<podcast:contentLink"), "{xml}");
    let feed = Feed::read(&Document::parse(&xml).unwrap()).unwrap();
    let show = feed
        .live_items
        .iter()
        .find(|item| item.item.guid.as_deref() == Some(guid))
        .unwrap();
    let stream = show.item.enclosure.as_ref().unwrap();
    assert_eq!(stream.url.as_deref(), Some(address));
    assert_eq!(stream.media_type.as_deref(), Some(media_type));
    assert_eq!(
        show.content_links[0].href.as_deref(),
        Some("https://example.com/show")
    );
    assert_eq!(show.content_links[0].label, "Watch");
    assert_eq!(show.item.alternate_enclosures.len(), 1);
    let alternate = &show.item.alternate_enclosures[0];
    assert_eq!(alternate.media_type.as_deref(), Some(media_type));
    assert_eq!(alternate.default.as_deref(), Some("true"));
    assert_eq!(alternate.sources.len(), 1);
    assert_eq!(alternate.sources[0].uri.as_deref(), Some(address));
    assert_eq!(alternate.sources[0].content_type, None);
    assert_eq!(
        (
            &alternate.length,
            &alternate.bitrate,
            &alternate.title,
            &alternate.rel
        ),
        (&None, &None, &None, &None)
    );
}

#[test]
fn adr_0353_editor_title_change_adds_the_stream_alternate() {
    let mut s = setup_with_live_without_alternate();
    let guid = hosted_feed(&s).live_items[0].item.guid.clone().unwrap();
    let before = hosted_feed(&s).live_items[0].value.clone();
    assert_eq!(before.item.alternate_enclosures, Vec::new());
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (model, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    let mut model: Feed = serde_json::from_value(serde_json::to_value(model).unwrap()).unwrap();
    model.live_items[0].item.title = Some("Changed show".into());
    pipeline::replace_model(&s.collection, s.feed, &revision, model).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
    assert_stream_alternate(&s, &guid, "https://example.com/live.mp3", "audio/mpeg");
    let after = hosted_feed(&s).live_items[0].value.clone();
    assert_eq!(after.item.enclosure, before.item.enclosure);
    assert_eq!(after.content_links, before.content_links);
}

#[test]
fn adr_0353_editor_change_of_another_item_keeps_the_live_item_bytes() {
    let mut s = setup();
    write_granted_show(&mut s);
    let before = live(&s);
    let show_bytes = |xml: &str| {
        let start = xml.find("<podcast:liveItem").unwrap();
        let end =
            xml[start..].find("</podcast:liveItem>").unwrap() + start + "</podcast:liveItem>".len();
        xml[start..end].to_owned()
    };
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (model, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    let mut model: Feed = serde_json::from_value(serde_json::to_value(model).unwrap()).unwrap();
    model.items[0].value.title = Some("Changed track".into());
    pipeline::replace_model(&s.collection, s.feed, &revision, model).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
    assert_eq!(show_bytes(&live(&s)), show_bytes(&before));
}

#[test]
fn adr_0353_granted_create_and_stream_patch_keep_the_alternate() {
    use studio_core::live::{FieldPatch, LiveEnclosure, LiveItemFields, LiveItemPatch};
    let mut s = setup();
    write_granted_show(&mut s);
    let fields = LiveItemFields::from_live(&hosted_feed(&s).live_items[0]);
    let guid = studio_core::live::new_live_item("", "").item.guid.unwrap();
    granted(
        &mut s,
        &guid,
        &GrantChange::Create(Box::new(fields)),
        during_show(),
    )
    .unwrap();
    assert_stream_alternate(&s, &guid, "https://example.com/live.mp3", "audio/mpeg");
    let patch = LiveItemPatch {
        enclosure: FieldPatch::Set(LiveEnclosure {
            url: Some("https://example.com/next.m3u8".into()),
            media_type: Some("application/x-mpegURL".into()),
            length: Some("0".into()),
        }),
        ..Default::default()
    };
    let grant = grant_id(&s);
    pipeline::write_granted(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &StreamAnswer {
            live: true,
            server_type: Some("application/x-mpegURL"),
            cause: None,
        },
        grant,
        &guid,
        &GrantChange::Change(Box::new(patch)),
        "Show tool",
        None,
        during_show(),
    )
    .unwrap();
    assert_stream_alternate(
        &s,
        &guid,
        "https://example.com/next.m3u8",
        "application/x-mpegURL",
    );
}

#[test]
fn adr_0353_granted_title_and_status_changes_add_the_alternate() {
    for change in [
        GrantChange::Change(Box::new(studio_core::live::LiveItemPatch {
            title: studio_core::live::FieldPatch::Set("Changed".into()),
            ..Default::default()
        })),
        GrantChange::GoLive,
    ] {
        let mut s = setup();
        let guid = write_granted_show(&mut s);
        granted(&mut s, &guid, &change, during_show()).unwrap();
        assert_stream_alternate(&s, &guid, "https://example.com/live.mp3", "audio/mpeg");
    }
}

#[test]
fn adr_0353_grant_refuses_an_unrelated_alternate_enclosure() {
    let mut s = setup();
    let guid = write_granted_show(&mut s);
    let grant = grant_id(&s);
    let before = live(&s);
    let error = pipeline::write_granted_edit(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        grant,
        &guid,
        |feed| {
            feed.live_items[0]
                .item
                .alternate_enclosures
                .push(Entry::new(studio_core::feed::AlternateEnclosure {
                    media_type: Some("audio/aac".into()),
                    ..Default::default()
                }));
            Ok(())
        },
        during_show(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::NotCovered);
    assert_eq!(live(&s), before);
}

#[test]
fn adr_0353_editor_new_item_uses_no_previous_item_at_its_position() {
    let mut s = setup_with_live_without_alternate();
    let old_guid = hosted_feed(&s).live_items[0].item.guid.clone().unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let (mut model, revision) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    let fields = studio_core::live::LiveItemFields::from_live(&model.live_items[0]);
    let mut new = studio_core::live::new_live_item("", "");
    let guid = new.item.guid.clone().unwrap();
    fields.apply(&mut new);
    model.live_items.insert(0, Entry::new(new));
    let (saved, _) = pipeline::replace_model(&s.collection, s.feed, &revision, model).unwrap();
    assert_eq!(saved.live_items[1].item.alternate_enclosures, Vec::new());
    assert_eq!(
        saved.live_items[1].item.guid.as_deref(),
        Some(old_guid.as_str())
    );
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
    assert_stream_alternate(&s, &guid, "https://example.com/live.mp3", "audio/mpeg");
}

#[test]
fn adr_0353_grant_refuses_changes_to_generated_alternate_values() {
    for field in ["source", "type", "default", "title"] {
        let mut s = setup();
        let guid = write_granted_show(&mut s);
        let grant = grant_id(&s);
        let before = live(&s);
        let error = pipeline::write_granted_edit(
            &mut s.collection,
            &s.hosts,
            &s.library,
            &PassAll,
            grant,
            &guid,
            |feed| {
                let old = feed.live_items[0].value.clone();
                let show = &mut feed.live_items[0].value;
                show.item.title = Some("Changed".into());
                studio_core::live::keep_stream_alternate(Some(&old), show);
                let alternate = &mut show.item.alternate_enclosures[0].value;
                match field {
                    "source" => {
                        alternate.sources[0].value.uri = Some("https://other.example/live".into());
                    }
                    "type" => alternate.media_type = Some("audio/aac".into()),
                    "default" => alternate.default = None,
                    "title" => alternate.title = Some("Other".into()),
                    _ => unreachable!(),
                }
                Ok(())
            },
            during_show(),
        )
        .unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::NotCovered, "{field}");
        assert_eq!(live(&s), before);
    }
}

#[test]
fn f230_a_second_finish_failure_leaves_blob_records_unchanged() {
    let mut s = setup();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    let blobs = vec![KeptBlob {
        path: "album.xml".into(),
        sha256: "ab".repeat(32),
        size: 3,
    }];
    let main = s.collection.connectors().unwrap()[0].id;
    let main_log = record_host(&mut s, false, Some(blobs.clone()));
    let media_dir = tempfile::tempdir().unwrap();
    let media_host = LocalFolder::new(media_dir.path(), Some("https://media.example".into()));
    let media = s
        .collection
        .add_connector(LocalFolder::KIND, "Media", &media_host.config(), None)
        .unwrap();
    let media_log = Arc::new(Mutex::new(Vec::new()));
    s.hosts.insert(
        media,
        Box::new(Recorder {
            inner: media_host,
            log: Arc::clone(&media_log),
            fail_first_finish: Mutex::new(true),
            blobs: Some(blobs),
        }),
    );
    s.collection
        .set_files_connector(s.feed, Some(media))
        .unwrap();
    let file = import_file(&s, "01.mp3", b"one");
    reference_planned(&s, file.library_file_id);
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Connector);
    assert_eq!(main_log.lock().unwrap().last().unwrap(), "finish");
    assert_eq!(media_log.lock().unwrap().last().unwrap(), "finish failed");
    assert_eq!(
        s.collection.kept_blobs(main).unwrap(),
        Vec::<KeptBlob>::new()
    );
    assert_eq!(
        s.collection.kept_blobs(media).unwrap(),
        Vec::<KeptBlob>::new()
    );
}

#[test]
fn f230_a_new_credit_cannot_reuse_a_hosted_bad_key() {
    let (_, npub) = test_key();
    let mut s = save_keys(&key_feed("hosted bad", &npub), |feed| {
        feed.persons.push(Entry::new(studio_core::feed::Person {
            name: "New credit".into(),
            npub: Some("hosted bad".into()),
            ..Default::default()
        }));
    });
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::BadKey);
    assert!(error.to_string().contains("persons/1/npub"));
}

#[test]
fn f230_a_moved_track_keeps_its_hosted_bad_key() {
    let xml = FEED.replace(
        "</channel>",
        "<item><title>Another track</title><guid>track-2</guid><podcast:person npub=\"hosted bad\">Ann</podcast:person></item></channel>",
    );
    let mut s = save_keys(&xml, |feed| feed.items.rotate_right(1));
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &ScriptedReader::empty(),
        s.feed,
        &diff.id,
    )
    .unwrap();
}

#[test]
fn f230_a_changed_title_of_a_track_without_a_guid_keeps_its_hosted_bad_key() {
    let xml = FEED.replace(
        "</channel>",
        "<item><title>No GUID</title><podcast:person npub=\"hosted bad\">Ann</podcast:person></item></channel>",
    );
    let mut s = save_keys(&xml, |feed| {
        let track = feed.items.last_mut().unwrap();
        assert_eq!(track.guid, None);
        track.title = Some("New title".into());
    });
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
}

#[test]
fn f230_core_edits_add_alternates_to_changed_and_new_live_items() {
    let s = setup_with_live_without_alternate();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        let mut new = feed.live_items[0].value.clone();
        new.item.guid = Some("new-show".into());
        feed.live_items[0].item.title = Some("Changed show".into());
        feed.live_items.insert(0, Entry::new(new));
    })
    .unwrap();
    let (feed, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
    assert_eq!(feed.live_items.len(), 2);
    for show in feed.live_items {
        assert_eq!(show.item.alternate_enclosures.len(), 1);
        assert_eq!(
            show.item.alternate_enclosures[0].default.as_deref(),
            Some("true")
        );
    }
}

#[test]
fn f230_core_edit_of_a_track_keeps_the_hosted_live_item() {
    let s = setup_with_live_without_alternate();
    let before = live(&s);
    let start = before.find("<podcast:liveItem").unwrap();
    let end = before.find("</podcast:liveItem>").unwrap() + "</podcast:liveItem>".len();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0].title = Some("Changed track".into());
    })
    .unwrap();
    assert!(draft_xml(&s).contains(&before[start..end]));
}

fn setup_with_live_without_alternate() -> Setup {
    setup_with(&FEED.replace(
        "</channel>",
        &format!(
            r#"<podcast:liveItem status="pending" start="{SHOW_START}" end="{SHOW_END}">
    <title>Show</title>
    <guid>old-show</guid>
    <enclosure url="https://example.com/live.mp3" type="audio/mpeg"/>
    <podcast:contentLink href="https://example.com/show">Watch</podcast:contentLink>
</podcast:liveItem></channel>"#
        ),
    ))
}

#[test]
fn f230_a_role_change_keeps_a_hosted_bad_key_but_an_added_credit_cannot_repeat_it() {
    let xml = FEED.replace(
        "</item>",
        r#"<podcast:person group="music" role="artist" npub="hosted bad">Ann</podcast:person></item>"#,
    );
    let mut s = save_keys(&xml, |feed| {
        feed.items[0].persons[0].role = Some("composer".into());
    });
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    write_s(&mut s, &diff.id).unwrap();
    assert_eq!(
        hosted_feed(&s).items[0].persons[0].role.as_deref(),
        Some("composer")
    );

    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
    pipeline::edit_draft(&s.collection, s.feed, |feed| {
        feed.items[0]
            .persons
            .push(Entry::new(studio_core::feed::Person {
                name: "Another credit".into(),
                npub: Some("hosted bad".into()),
                ..Default::default()
            }));
    })
    .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let error = write_s(&mut s, &diff.id).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::BadKey);
    assert!(error.to_string().contains("items/0/persons/1/npub"));
}

#[test]
fn f230_5b_public_read_saves_the_first_and_unchanged_comparison_base() {
    for unchanged in [false, true] {
        let server = feed_server(FEED);
        let url = format!("{}/album.xml", server.address);
        let web = studio_core::web::Web::new();
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(Some(&url), None).unwrap();
        if unchanged {
            let read = studio_core::discover::read_public(&web, &url).unwrap();
            collection
                .record_state(id, &read.feed, &read.version)
                .unwrap();
        }
        for _ in 0..2 {
            pipeline::refresh_public(&mut collection, &web, id).unwrap();
            let row = collection.feed(id).unwrap();
            assert!(
                pipeline::public_comparison_base(&collection, None, &row)
                    .unwrap()
                    .is_some(),
                "ADR 0370 item 22. Save the comparison base for the first and unchanged reads."
            );
            assert_eq!(
                collection.snapshots(id).unwrap().len(),
                1,
                "ADR 0370 item 22. Keep one snapshot of each public version."
            );
        }
    }
}

#[test]
fn f230_5b_public_read_saves_the_folder_copy_before_replacement() {
    let mut s = public_setup();
    let edited = s.xml.replace("Album", "Local Album");
    s.library
        .write_feed_xml("album", "album.xml", edited.as_bytes())
        .unwrap();
    let hosted = s.xml.replace("Album", "Hosted Album");
    *s.server.body.lock().unwrap() = hosted.as_bytes().to_vec();
    pipeline::refresh_public(&mut s.collection, &s.web, s.feed).unwrap();
    let snapshots = s.collection.snapshots(s.feed).unwrap();
    assert!(
        snapshots.iter().any(
            |snapshot| s.collection.snapshot_xml(s.feed, snapshot.id).unwrap() == edited.as_bytes()
        ),
        "ADR 0370 item 22. Save the local bytes before replacing the folder copy."
    );
    assert_eq!(
        s.library.read_feed_xml("album", "album.xml").unwrap(),
        hosted.as_bytes()
    );
}

#[test]
fn f230_5b_comparison_uses_the_base_of_the_last_version() {
    let s = public_setup_with_folder(true);
    let mut row = s.collection.feed(s.feed).unwrap();
    let library = Some(&s.library);
    let base = |row: &studio_core::collection::FeedRow| {
        pipeline::public_comparison_base(&s.collection, library, row).unwrap()
    };
    assert_eq!(base(&row).unwrap().title.as_deref(), Some("Album"));

    let changed = s.xml.replace("Album", "Local Album");
    let draft = pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    s.library
        .write_feed_xml("album", "album.xml", changed.as_bytes())
        .unwrap();
    assert_eq!(
        base(&row).unwrap().title.as_deref(),
        Some("Album"),
        "ADR 0370 item 22. Use the matching draft base when the library copy changed."
    );

    row.last_version = Some(studio_core::connector::Version::new("\"opaque-etag\""));
    assert!(
        base(&row).is_none(),
        "ADR 0370 item 22. Refuse a stale draft and a library copy without the last version."
    );
    s.collection
        .save_draft(
            s.feed,
            &DraftRow {
                base_version: row.last_version.clone(),
                ..draft
            },
        )
        .unwrap();
    s.collection
        .add_snapshot(
            s.feed,
            row.last_version.as_ref().unwrap(),
            changed.as_bytes(),
        )
        .unwrap();
    assert_eq!(
        base(&row).unwrap().title.as_deref(),
        Some("Local Album"),
        "ADR 0370 item 22. Prefer the snapshot with the last version."
    );
}

#[test]
fn f230_5b_comparison_checks_the_written_copy_version() {
    let s = public_setup_with_folder(true);
    let mut row = s.collection.feed(s.feed).unwrap();
    s.collection.record_feed_write(s.feed, 1, None).unwrap();
    s.collection
        .record_written_xml(s.feed, s.xml.as_bytes())
        .unwrap();
    assert!(
        pipeline::public_comparison_base(&s.collection, None, &row)
            .unwrap()
            .is_some(),
        "ADR 0370 item 22. Accept the written copy with the last version."
    );
    row.last_version = Some(studio_core::connector::Version::new("\"opaque-etag\""));
    assert!(
        pipeline::public_comparison_base(&s.collection, None, &row)
            .unwrap()
            .is_none(),
        "ADR 0370 item 22. Refuse a written copy without a verified version."
    );
}

#[test]
fn f230_6a_public_write_conflict_reports_both_times() {
    let mut s = public_setup();
    pipeline::start_public_draft(&s.collection, &s.library, s.feed).unwrap();
    public_edit(&s);
    pipeline::set_feed_host(&s.collection, &s.hosts, None, s.feed, s.target).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, s.feed).unwrap();
    let build_date = "Fri, 30 Oct 2026 20:00:00 +0000";
    *s.server.body.lock().unwrap() = s
        .xml
        .replace(
            "</channel>",
            &format!("<lastBuildDate>{build_date}</lastBuildDate></channel>"),
        )
        .into_bytes();
    let started = s.collection.draft_started_at(s.feed).unwrap();
    assert!(started.is_some());
    let error = public_write(&mut s, &diff.id).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::Conflict);
    assert_eq!(error.conflict_times(), Some((started, Some(1_793_390_400))));
}

#[test]
fn a_connector_read_updates_the_folder_and_keeps_it_with_an_edited_draft() {
    let mut s = setup();
    s.collection
        .set_setting("library_root", &serde_json::json!(s.library.root()))
        .unwrap();
    s.collection.set_feed_folder(s.feed, "album").unwrap();
    let mut previous = FEED.as_bytes().to_vec();
    s.library
        .write_feed_xml("album", "album.xml", &previous)
        .unwrap();
    pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();

    for (title, update) in [("New", true), ("Later", false), ("Latest", true)] {
        let file = s.connector.read("album.xml").unwrap().unwrap();
        let bytes = FEED.replace("<title>Album</title>", &format!("<title>{title}</title>"));
        s.connector
            .write(
                "album.xml",
                bytes.as_bytes(),
                &Expected::Version(file.version),
            )
            .unwrap();
        pipeline::refresh(&mut s.collection, s.connector.as_ref(), s.feed).unwrap();
        if update {
            previous = bytes.into_bytes();
        }
        assert_eq!(
            s.library.read_feed_xml("album", "album.xml").unwrap(),
            previous
        );
        if title == "New" {
            pipeline::edit_draft(&s.collection, s.feed, |feed| {
                feed.title = Some("Draft".into());
            })
            .unwrap();
        } else if title == "Later" {
            let draft = s.collection.draft(s.feed).unwrap().unwrap();
            s.collection
                .save_draft(
                    s.feed,
                    &DraftRow {
                        draft_xml: draft.base_xml.clone(),
                        ..draft
                    },
                )
                .unwrap();
            s.collection.record_feed_write(s.feed, 1, None).unwrap();
            s.collection.record_written_xml(s.feed, &previous).unwrap();
        }
    }
}

mod fix_384 {
    use super::*;
    use std::collections::BTreeMap;
    use studio_core::{media::ImportPlace, merge::Side, review};

    fn model(xml: &str) -> Feed {
        Feed::read(&Document::parse(xml).unwrap()).unwrap()
    }

    fn save(collection: &Collection, id: FeedId, sent: Feed) -> Feed {
        let (_, revision) = pipeline::draft_model(collection, id).unwrap();
        pipeline::replace_model(collection, id, &revision, sent)
            .unwrap()
            .0
    }

    fn draft(xml: &str) -> (Collection, FeedId) {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        collection
            .save_draft(
                id,
                &studio_core::collection::DraftRow {
                    base_version: None,
                    draft_xml: xml.as_bytes().to_vec(),
                    base_xml: xml.as_bytes().to_vec(),
                },
            )
            .unwrap();
        (collection, id)
    }

    fn strip_keys(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(map) => {
                map.remove("key");
                map.values_mut().for_each(strip_keys);
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(strip_keys),
            _ => {}
        }
    }

    fn undo_removal(collection: &Collection, id: FeedId, mut sent: Feed) -> Feed {
        let removed = Entry::new(sent.items.remove(0).value);
        let mut saved = save(collection, id, sent);
        let mut value = serde_json::to_value(removed).unwrap();
        strip_keys(&mut value);
        saved
            .items
            .insert(0, serde_json::from_value(value).unwrap());
        saved.op3 =
            model(std::str::from_utf8(&collection.draft(id).unwrap().unwrap().base_xml).unwrap())
                .op3;
        save(collection, id, saved)
    }

    fn xml(collection: &Collection, id: FeedId) -> String {
        String::from_utf8(collection.draft(id).unwrap().unwrap().draft_xml).unwrap()
    }

    #[test]
    fn fix2_merge_declares_the_namespace_of_a_draft_episode() {
        let source = "<rss xmlns:podcast='https://podcastindex.org/namespace/1.0'><channel><title>Feed</title><podcast:medium>podcast</podcast:medium></channel></rss>";
        let s = setup_with(source);
        pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
        let (mut sent, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
        sent.items.push(Entry::new(Item {
            title: Some("Trailer".into()),
            itunes_episode_type: Some("trailer".into()),
            ..Item::default()
        }));
        save(&s.collection, s.feed, sent);
        let mut draft = s.collection.draft(s.feed).unwrap().unwrap();
        draft.draft_xml = String::from_utf8(draft.draft_xml)
            .unwrap()
            .replace("<rss ", "<rss xmlns:meta='urn:draft' ")
            .replace("<item>", "<item meta:note='keep'>")
            .into_bytes();
        s.collection.save_draft(s.feed, &draft).unwrap();
        fs::write(
            s.dir.path().join("album.xml"),
            source
                .replace("<rss ", "<rss xmlns:meta='urn:host' ")
                .replace("<title>Feed</title>", "<title>Hosted</title>"),
        )
        .unwrap();
        let (plan, version, revision) =
            pipeline::merge_plan(&s.collection, s.connector.as_ref(), s.feed).unwrap();
        assert!(plan.conflicts.is_empty(), "{plan:?}");
        let merged = pipeline::merge_draft(
            &s.collection,
            s.connector.as_ref(),
            s.feed,
            version.as_str(),
            &revision,
            &BTreeMap::new(),
        )
        .unwrap();
        let merged_xml = std::str::from_utf8(&merged.draft_xml).unwrap();
        let feed = model(merged_xml);
        assert_eq!(feed.title.as_deref(), Some("Hosted"));
        assert_eq!(
            feed.items[0].itunes_episode_type.as_deref(),
            Some("trailer")
        );
        assert!(merged_xml.contains("xmlns:meta='urn:host'"), "{merged_xml}");
        assert!(
            merged_xml.contains("<item meta:note=\"keep\" xmlns:meta=\"urn:draft\">"),
            "{merged_xml}"
        );
    }

    #[test]
    fn fix2_switching_off_op3_with_a_new_item_removes_the_existing_prefixes() {
        for (medium, new_url) in [
            ("music", "https://music.example/three.mp3"),
            ("podcast", PLAIN_TWO),
        ] {
            let source = op3_feed(&[PREFIXED_ONE, PREFIXED_TWO]).replace(
                "<podcast:medium>music",
                &format!("<podcast:medium>{medium}"),
            );
            let (collection, id) = draft(&source);
            let mut sent = model(&source);
            assert!(sent.op3);
            sent.op3 = false;
            sent.items.push(Entry::new(Item {
                enclosure: Some(Enclosure {
                    url: Some(new_url.into()),
                    ..Enclosure::default()
                }),
                ..Item::default()
            }));
            let saved = save(&collection, id, sent);
            assert_eq!(
                track_urls(&saved),
                [PLAIN_ONE, PLAIN_TWO, new_url],
                "{medium}"
            );
        }
    }

    #[test]
    fn fix2_undo_of_a_season_name_keeps_the_earlier_number_edit() {
        let source = draft_writer_source(
            "podcast",
            "<item><guid>a</guid><itunes:season>3</itunes:season></item>",
        );
        let (collection, id) = draft(&source);
        let mut sent = model(&source);
        sent.items[0].season_number_edit = Some("4".into());
        let numbered = save(&collection, id, sent);
        let mut named = numbered.clone();
        named.items[0].season = Some(studio_core::feed::Season {
            value: String::new(),
            name: Some("Winter".into()),
        });
        let saved = save(&collection, id, named);
        assert_eq!(saved.items[0].season.as_ref().unwrap().value, "4");

        let undone = save(&collection, id, numbered);
        assert!(undone.items[0].season.is_none());
        assert_eq!(undone.items[0].itunes_season.as_deref(), Some("4"));
    }

    #[test]
    fn fix2_merge_keeps_number_elements_of_the_side_that_changed_them() {
        let both = "<podcast:episode>3</podcast:episode><itunes:episode>3</itunes:episode><podcast:season>3</podcast:season><itunes:season>3</itunes:season>";
        let itunes = "<itunes:episode>3</itunes:episode><itunes:season>3</itunes:season>";
        let podcast = |title, elements| {
            model(&draft_writer_source(
                "podcast",
                &format!("<item><guid>a</guid><title>{title}</title>{elements}</item>"),
            ))
        };
        let base = podcast("A", both);
        for (mine, hosted) in [
            (podcast("Edited", both), podcast("A", itunes)),
            (podcast("Edited", itunes), podcast("A", both)),
        ] {
            let merged =
                studio_core::merge::merge(&base, &mine, &hosted, &BTreeMap::new()).unwrap();
            assert!(merged.plan.conflicts.is_empty(), "{:?}", merged.plan);
            let feed: Feed = serde_json::from_value(merged.model).unwrap();
            let item = &feed.items[0];
            assert_eq!(item.title.as_deref(), Some("Edited"));
            assert!(item.episode.is_none());
            assert_eq!(item.itunes_episode.as_deref(), Some("3"));
            assert!(item.season.is_none());
            assert_eq!(item.itunes_season.as_deref(), Some("3"));
        }
    }

    #[test]
    fn fix2_undo_restores_an_episode_before_a_new_episode_and_the_comment() {
        let source = draft_writer_source(
            "podcast",
            "<item><guid>a</guid></item><item><guid>b</guid></item><!-- end -->",
        );
        let (collection, id) = draft(&source);
        let mut sent = model(&source);
        sent.items.push(Entry::new(Item {
            guid: Some("c".into()),
            ..Item::default()
        }));
        let mut saved = save(&collection, id, sent);
        let before_removal = xml(&collection, id);
        let restored = Entry::new(saved.items.remove(1).value);
        let mut saved = save(&collection, id, saved);
        saved.items.insert(1, restored);
        let saved = save(&collection, id, saved);
        assert_eq!(
            saved
                .items
                .iter()
                .map(|item| item.guid.as_deref().unwrap())
                .collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert_eq!(xml(&collection, id), before_removal);
    }

    #[test]
    fn undo_preserves_unedited_payment_elements() {
        let recipient = "<podcast:valueRecipient address='second' split='10' custom='keep' />";
        let split = "<podcast:valueTimeSplit startTime='10' duration='2' custom='keep'><podcast:remoteItem feedGuid='song' /></podcast:valueTimeSplit>";
        let source = draft_writer_source(
            "podcast",
            &format!(
                "<item><guid>a</guid><podcast:value type='lightning' method='keysend'><podcast:valueRecipient address='first' split='90'/>{recipient}{split}</podcast:value></item>"
            ),
        );
        let (collection, id) = draft(&source);
        let mut sent = model(&source);
        sent.items[0].values[0].recipients[0].split = Some("80".into());
        let saved = save(&collection, id, sent);
        let feed = undo_removal(&collection, id, saved);
        let restored = xml(&collection, id);
        assert!(restored.contains(split), "{restored}");
        assert!(restored.contains(recipient), "{restored}");
        assert_eq!(
            feed.items[0].values[0].recipients[0].split.as_deref(),
            Some("80")
        );
    }

    fn episodes(guid: &str) -> String {
        draft_writer_source(
            "podcast",
            &format!(
                "<item><title>A</title>{guid}<itunes:episode>10</itunes:episode><enclosure url='https://example.org/a.mp3'/><podcast:chapters url='a.json'/></item><item><title>B</title>{guid}<itunes:episode>20</itunes:episode><enclosure url='https://example.org/b.mp3'/><podcast:chapters url='b.json'/></item>"
            ),
        )
    }

    #[test]
    fn undo_restores_the_source_text_element_with_its_attribute() {
        let source = draft_writer_source(
            "podcast",
            "<item><title>Episode</title><guid>ep-1</guid><podcast:episode display='Special'>12</podcast:episode></item>",
        );
        let (collection, id) = draft(&source);
        let mut sent = model(&source);
        sent.items[0].episode_number_edit = Some(String::new());
        let mut saved = save(&collection, id, sent);
        assert!(!xml(&collection, id).contains("<podcast:episode "));
        saved.items[0].episode = Some("12".into());
        save(&collection, id, saved);
        assert_eq!(xml(&collection, id), source);
    }

    #[test]
    fn undo_restores_the_season_with_its_unknown_attribute() {
        let source = draft_writer_source(
            "podcast",
            "<item><title>Episode</title><guid>ep-1</guid><podcast:season custom='A'>2</podcast:season></item>",
        );
        let (collection, id) = draft(&source);
        let mut sent = model(&source);
        sent.items[0].season = None;
        let mut saved = save(&collection, id, sent);
        assert!(!xml(&collection, id).contains("<podcast:season "));
        saved.items[0].season = model(&source).items[0].season.clone();
        save(&collection, id, saved);
        assert_eq!(xml(&collection, id), source);
    }

    #[test]
    fn undo_restores_an_element_only_for_the_value_of_the_host() {
        let source = draft_writer_source(
            "podcast",
            "<item><title>Episode</title><guid>ep-1</guid><description source='host'>Text<note/></description><enclosure url='https://example.org/old.mp3' length='1' type='audio/mpeg' asset='old'/></item>",
        );
        let (collection, id) = draft(&source);
        let mut sent = model(&source);
        sent.items[0].description = None;
        sent.items[0].enclosure = None;
        let mut saved = save(&collection, id, sent);
        let cleared = xml(&collection, id);
        assert!(!cleared.contains("<enclosure") && !cleared.contains("source='host'"));
        saved.items[0].description = model(&source).items[0].description.clone();
        saved.items[0].enclosure = model(&source).items[0].enclosure.clone();
        let mut other = saved.clone();
        other.items[0].enclosure.as_mut().unwrap().url = Some("https://example.org/new.mp3".into());
        save(&collection, id, other);
        let replaced = xml(&collection, id);
        assert!(
            replaced.contains("new.mp3") && !replaced.contains("asset="),
            "{replaced}"
        );
        assert!(
            replaced.contains("<description source='host'>Text<note/></description>"),
            "{replaced}"
        );
    }

    #[test]
    fn a_new_live_show_does_not_take_the_attributes_of_an_episode_with_its_guid() {
        let episode = "<item><title>Episode</title><guid>same</guid><itunes:explicit custom='A'>yes</itunes:explicit></item>";
        let show = "<podcast:liveItem status='pending' start='2027-02-01T20:00:00Z'><title>Show</title><guid>same</guid><itunes:explicit>no</itunes:explicit></podcast:liveItem>";
        let source = draft_writer_source("podcast", episode);
        let (collection, id) = draft(&source);
        let mut sent = model(&source);
        let shows = model(&draft_writer_source("podcast", show)).live_items;
        sent.live_items = shows
            .into_iter()
            .map(|entry| studio_core::feed::Entry::new(entry.value))
            .collect();
        save(&collection, id, sent);
        let written = xml(&collection, id);
        assert!(written.contains("<podcast:liveItem"), "{written}");
        assert_eq!(written.matches("custom='A'").count(), 1, "{written}");
    }

    #[test]
    fn undo_restores_the_edited_episode_without_a_unique_guid() {
        for guid in ["", "<guid>same</guid>"] {
            let source = episodes(guid);
            let (collection, id) = draft(&source);
            let mut sent = model(&source);
            sent.items[0].title = Some("New title".into());
            let saved = save(&collection, id, sent);
            let before = xml(&collection, id);
            let restored = undo_removal(&collection, id, saved);
            assert_eq!(restored.items[0].guid, model(&source).items[0].guid);
            assert_eq!(xml(&collection, id), before);
        }
    }

    #[test]
    fn review_and_put_back_use_the_remaining_episode() {
        for guid in ["", "<guid>same</guid>"] {
            let source = episodes(guid);
            let (collection, id) = draft(&source);
            let mut sent = model(&source);
            sent.items.remove(0);
            let saved = save(&collection, id, sent);
            let original = model(&source);
            let clean = review::changed_places(&original, &saved);
            assert!(clean.fields.is_empty(), "{clean:?}");
            let review = review::review(source.as_bytes(), xml(&collection, id).as_bytes());
            assert_eq!(review.fields.len(), 1);
            let mut sent = saved;
            sent.items[0].episode_number_edit = Some("30".into());
            let saved = save(&collection, id, sent);
            let restored =
                review::put_back_place(&original, &saved, "items/0/itunes_episode").unwrap();
            assert_eq!(restored.items[0].itunes_episode.as_deref(), Some("20"));
        }
    }

    #[test]
    fn merge_preserves_edited_episodes_without_unique_guids() {
        for guid in ["", "<guid>same</guid>"] {
            let source = episodes(guid);
            let s = setup_with(&source);
            pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
            let (mut sent, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
            sent.items[0].title = Some("New title".into());
            save(&s.collection, s.feed, sent);
            fs::write(
                s.dir.path().join("album.xml"),
                source.replace("<title>Feed</title>", "<title>Hosted</title>"),
            )
            .unwrap();
            let (plan, version, revision) =
                pipeline::merge_plan(&s.collection, s.connector.as_ref(), s.feed).unwrap();
            assert!(plan.conflicts.is_empty(), "{plan:?}");
            let merged = pipeline::merge_draft(
                &s.collection,
                s.connector.as_ref(),
                s.feed,
                version.as_str(),
                &revision,
                &BTreeMap::new(),
            )
            .unwrap();
            let xml = String::from_utf8(merged.draft_xml).unwrap();
            assert!(xml.contains("<title>New title</title>"), "{xml}");
            assert!(xml.contains("<podcast:chapters url='a.json'/>"), "{xml}");
        }
    }

    #[test]
    fn ambiguous_episode_merge_keeps_the_xml_of_the_selected_draft() {
        let source = draft_writer_source(
            "podcast",
            "<item><title>Same</title><podcast:chapters url='a.json'/></item><item><title>Same</title><podcast:chapters url='b.json'/></item>",
        );
        let s = setup_with(&source);
        pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
        let (mut sent, _) = pipeline::draft_model(&s.collection, s.feed).unwrap();
        sent.items[1].title = Some("New title".into());
        save(&s.collection, s.feed, sent);
        let hosted = source.replace("<title>Feed</title>", "<title>Hosted</title>");
        fs::write(s.dir.path().join("album.xml"), &hosted).unwrap();
        let (plan, version, revision) =
            pipeline::merge_plan(&s.collection, s.connector.as_ref(), s.feed).unwrap();
        assert_eq!(plan.conflicts.len(), 1, "{plan:?}");
        let choices = BTreeMap::from([(plan.conflicts[0].id.clone(), Side::Mine)]);
        let merged = pipeline::merge_draft(
            &s.collection,
            s.connector.as_ref(),
            s.feed,
            version.as_str(),
            &revision,
            &choices,
        )
        .unwrap();
        let xml = String::from_utf8(merged.draft_xml).unwrap();
        assert!(
            xml.contains("<item><title>Same</title><podcast:chapters url='a.json'/></item>"),
            "{xml}"
        );
        assert!(
            xml.contains("<item><title>New title</title><podcast:chapters url='b.json'/></item>"),
            "{xml}"
        );
    }

    #[test]
    fn undo_converts_the_edited_date_and_duration() {
        let source = draft_writer_source(
            "podcast",
            "<item><guid>a</guid><pubDate>01 Jan 2027 10:00:00 +0000</pubDate><itunes:duration>12</itunes:duration></item>",
        );
        let (collection, id) = draft(&source);
        let mut sent = model(&source);
        sent.items[0].pub_date_time = Some("2027-01-02T10:00:00Z".into());
        sent.items[0].pub_date = None;
        sent.items[0].duration_seconds = Some(34);
        sent.items[0].duration = None;
        let saved = undo_removal(&collection, id, sent);
        assert_eq!(
            saved.items[0].pub_date_time.as_deref(),
            Some("2027-01-02T10:00:00+00:00")
        );
        assert_eq!(saved.items[0].duration_seconds, Some(34));
    }

    #[test]
    fn a_season_name_uses_the_itunes_number() {
        let source = draft_writer_source(
            "podcast",
            "<item><guid>a</guid><itunes:season>3</itunes:season></item>",
        );
        let (_, xml) = draft_writer_edit(&source, |sent| {
            sent.items[0].season = Some(studio_core::feed::Season {
                name: Some("Winter".into()),
                value: String::new(),
            });
        })
        .unwrap();
        assert!(
            xml.contains("<podcast:season name=\"Winter\">3</podcast:season>"),
            "{xml}"
        );
    }

    #[test]
    fn put_back_keeps_the_itunes_number_with_a_season_name() {
        let source = draft_writer_source(
            "podcast",
            "<item><guid>a</guid><itunes:season>3</itunes:season></item>",
        );
        let (collection, id) = draft(&source);
        let mut sent = model(&source);
        sent.items[0].season = Some(studio_core::feed::Season {
            name: Some("Winter".into()),
            value: String::new(),
        });
        let mut saved = save(&collection, id, sent);
        saved.items[0].season_number_edit = Some("4".into());
        let saved = save(&collection, id, saved);
        let restored =
            review::put_back_place(&model(&source), &saved, "items/0/itunes_season").unwrap();
        let saved = save(&collection, id, restored);
        assert_eq!(saved.items[0].itunes_season.as_deref(), Some("3"));
        assert_eq!(saved.items[0].season.as_ref().unwrap().value, "3");
        assert_eq!(
            saved.items[0].season.as_ref().unwrap().name.as_deref(),
            Some("Winter")
        );
    }

    #[test]
    fn merge_gives_one_choice_for_each_number() {
        let numbers = |p, i| {
            format!(
                "<item><guid>a</guid><podcast:episode>{p}</podcast:episode><itunes:episode>{i}</itunes:episode><podcast:season name='Winter'>{p}</podcast:season><itunes:season>{i}</itunes:season></item>"
            )
        };
        let podcast = |p, i| model(&draft_writer_source("podcast", &numbers(p, i)));
        let base = podcast(1, 1);
        let mine = podcast(2, 2);
        let hosted = podcast(1, 3);
        let plan = studio_core::merge::merge(&base, &mine, &hosted, &BTreeMap::new())
            .unwrap()
            .plan;
        assert_eq!(plan.conflicts.len(), 2, "{plan:?}");
        let choices = plan
            .conflicts
            .into_iter()
            .map(|field| (field.id, Side::Hosted))
            .collect();
        let merged = studio_core::merge::merge(&base, &mine, &hosted, &choices).unwrap();
        let feed: Feed = serde_json::from_value(merged.model).unwrap();
        let item = &feed.items[0];
        assert_eq!(item.episode.as_deref(), Some("3"));
        assert_eq!(item.itunes_episode.as_deref(), Some("3"));
        assert_eq!(item.season.as_ref().unwrap().value, "3");
        assert_eq!(item.itunes_season.as_deref(), Some("3"));
    }

    #[test]
    fn undo_removal_keeps_the_other_op3_prefix() {
        for medium in ["podcast", "music"] {
            let source = draft_writer_source(
                medium,
                "<item><guid>a</guid><enclosure url='https://example.org/a.mp3'/></item><item><guid>b</guid><enclosure url='https://op3.dev/e/example.org/b.mp3'/></item>",
            );
            let (collection, id) = draft(&source);
            let restored = undo_removal(&collection, id, model(&source));
            assert_eq!(
                restored.items[1].enclosure,
                model(&source).items[1].enclosure,
                "{medium}"
            );
        }
    }

    #[test]
    fn sequence_check_includes_a_remaining_episode_without_a_guid() {
        let source = episodes("");
        let (collection, id) = draft(&source);
        let mut sent = model(&source);
        let removed = Entry::new(sent.items.remove(0).value);
        let (_, revision) = pipeline::draft_model(&collection, id).unwrap();
        let (_, revision) = pipeline::replace_model(&collection, id, &revision, sent).unwrap();
        let (mut saved, _) = pipeline::draft_model(&collection, id).unwrap();
        saved.items.push(removed);
        let error = pipeline::replace_model(&collection, id, &revision, saved).unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::InvalidModel);
        assert!(error.to_string().contains("sequence"), "{error}");
    }

    #[test]
    fn episode_import_names_have_no_position() {
        let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/media");
        let s = setup_with(&episodes(""));
        pipeline::start_draft(&s.collection, s.connector.as_ref(), s.feed).unwrap();
        let transcript = s.dir.path().join("words.srt");
        fs::write(&transcript, "1\n00:00:00,000 --> 00:00:01,000\nWords\n").unwrap();
        let title = || "Episode Title".to_owned();
        for (path, place, expected) in [
            (
                fixtures.join("tagged.mp3"),
                ImportPlace::Track {
                    position: 5,
                    title: title(),
                    name: None,
                },
                "episode-title.mp3",
            ),
            (
                fixtures.join("image.png"),
                ImportPlace::TrackImage {
                    position: 5,
                    title: title(),
                    name: None,
                },
                "episode-title.png",
            ),
            (
                transcript,
                ImportPlace::Transcript {
                    position: 5,
                    title: title(),
                    name: None,
                },
                "episode-title.srt",
            ),
        ] {
            let mut imported =
                studio_core::media::inspect(&path, path.file_name().unwrap().to_str().unwrap())
                    .unwrap();
            pipeline::name_import(&s.collection, &s.library, s.feed, &mut imported, &place)
                .unwrap();
            assert_eq!(imported.file_name, expected);
        }
    }

    #[test]
    fn undo_restores_an_episode_before_an_intervening_comment() {
        for gap in ["<!-- Keep -->", "<other/>"] {
            let source = draft_writer_source(
                "podcast",
                &format!(
                    "\n  <item><guid>a</guid></item>\n  {gap}\n  <item><guid>b</guid></item>\n"
                ),
            );
            let (collection, id) = draft(&source);
            undo_removal(&collection, id, model(&source));
            assert_eq!(xml(&collection, id), source);
        }
    }
}
