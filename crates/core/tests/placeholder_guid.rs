//! Feeds on a file host with no public address get a placeholder GUID, and
//! the real GUID when the host gets a public address (ADR 0122).

use musicindex_language::Language;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use studio_core::announce;
use studio_core::collection::{Collection, ConnectorId, FeedId, PublisherRole};
use studio_core::connector::{
    Connector, ConnectorError, Expected, FileList, FileRead, ListedFile, LocalFolder, ManualHost,
    ManualHostConfig, Stamp, Version,
};
use studio_core::feed::{Enclosure, Entry, Feed, Item, LiveItem, Person, Podroll, RemoteItem};
use studio_core::guid::podcast_guid_for_url;
use studio_core::host_layout::OnSite;
use studio_core::inventory::Hosts;
use studio_core::library::Library;
use studio_core::move_link::ScriptedReader;
use studio_core::pipeline::{self, AddressCheck};
use studio_core::publisher;

/// An address check that passes each address. No test sends a request to
/// the network.
struct PassAll;

impl AddressCheck for PassAll {
    fn check(&self, _url: &str) -> Result<(), String> {
        Ok(())
    }
}

/// Two file hosts over two folders. `private` has no public address, and
/// `public` has the base address `https://music.example`.
struct Setup {
    dir: tempfile::TempDir,
    collection: Collection,
    hosts: Hosts,
    library: Library,
    private: ConnectorId,
    public: ConnectorId,
}

fn setup() -> Setup {
    let dir =
        tempfile::tempdir_in(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"))
            .unwrap();
    let private_root = dir.path().join("private");
    let public_root = dir.path().join("public");
    fs::create_dir_all(&private_root).unwrap();
    fs::create_dir_all(&public_root).unwrap();
    let private_folder = LocalFolder::new(private_root, None);
    let public_folder = LocalFolder::new(public_root, Some("https://music.example".into()));
    let collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
    let private = collection
        .add_connector(LocalFolder::KIND, "Private", &private_folder.config(), None)
        .unwrap();
    let public = collection
        .add_connector(LocalFolder::KIND, "Public", &public_folder.config(), None)
        .unwrap();
    for id in [private, public] {
        collection
            .set_host_layout_value(
                id,
                r#"{"kind":"found","media":"{artist}/{release}","feed_inside":false}"#,
                true,
            )
            .unwrap();
    }
    let mut hosts = Hosts::new();
    hosts.insert(private, Box::new(private_folder));
    hosts.insert(public, Box::new(public_folder));
    let library = Library::open(dir.path().join("library")).unwrap();
    Setup {
        dir,
        collection,
        hosts,
        library,
        private,
        public,
    }
}

/// A new album on the private folder.
fn new_album(s: &mut Setup, path: &str) -> FeedId {
    let connector = s.hosts.get(s.private).unwrap();
    pipeline::new_feed(
        &mut s.collection,
        connector,
        s.private,
        path,
        "Album",
        "Artist",
        "music",
    )
    .unwrap()
}

/// Add the manual file host used by these tests.
fn add_manual_host(s: &mut Setup) -> ConnectorId {
    let host = ManualHost::new(ManualHostConfig {
        keeps_address_on_replace: false,
        ..ManualHostConfig::default()
    });
    let id = s
        .collection
        .add_connector(ManualHost::KIND, "Manual", &host.config(), None)
        .unwrap();
    s.collection
        .set_host_layout_value(
            id,
            r#"{"kind":"found","media":"{artist}/{release}","feed_inside":false}"#,
            true,
        )
        .unwrap();
    s.hosts.insert(id, Box::new(host));
    id
}

/// A new artist page on the private folder, with the role artist.
fn new_artist(s: &mut Setup, path: &str) -> FeedId {
    let connector = s.hosts.get(s.private).unwrap();
    let id = pipeline::new_feed(
        &mut s.collection,
        connector,
        s.private,
        path,
        "Artist",
        "Artist",
        "publisher",
    )
    .unwrap();
    s.collection
        .set_publisher_roles(id, &[PublisherRole::Artist], true)
        .unwrap();
    id
}

/// A reader for the write of `id`. A pending move gets the draft at its new
/// address, as the new host serves it (ADR 0126 item 15).
fn serving(s: &Setup, id: FeedId) -> ScriptedReader {
    let Some(moved) = s.collection.draft_feed_move(id).unwrap() else {
        return ScriptedReader::empty();
    };
    let Some(url) = s
        .hosts
        .get(moved.connector_id)
        .unwrap()
        .public_url(&moved.path)
    else {
        return ScriptedReader::empty();
    };
    let (feed, _) = pipeline::draft_model(&s.collection, id).unwrap();
    ScriptedReader::empty().with_body(
        &url,
        studio_core::move_link::FeedBody::of(&feed, url.clone()),
    )
}

/// Write a new feed on the private folder, with its approved diff.
fn write_new(s: &mut Setup, id: FeedId) {
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, id).unwrap();
    let reader = serving(s, id);
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        id,
        &diff.id,
    )
    .unwrap();
}

/// Start a draft of a written feed on the private folder.
fn start(s: &Setup, id: FeedId) {
    let connector = s.hosts.get(s.private).unwrap();
    pipeline::start_draft(&s.collection, connector, id).unwrap();
}

fn draft_guid(s: &Setup, id: FeedId) -> Option<String> {
    pipeline::draft_model(&s.collection, id)
        .unwrap()
        .0
        .podcast_guid
}

#[test]
fn two_new_feeds_with_no_public_address_get_two_placeholder_guids() {
    let mut s = setup();
    let first = new_album(&mut s, "first.xml");
    let second = new_album(&mut s, "second.xml");
    let row = s.collection.feed(first).unwrap();
    assert_eq!(row.public_url, None);

    let (feed, _) = pipeline::draft_model(&s.collection, first).unwrap();
    let first_guid = feed.podcast_guid.expect("a new feed has a GUID");
    assert!(pipeline::has_placeholder_guid(&first_guid));
    assert!(
        feed.atom_links.is_empty(),
        "a feed with a placeholder GUID has no self link"
    );
    let second_guid = draft_guid(&s, second).expect("a new feed has a GUID");
    assert!(pipeline::has_placeholder_guid(&second_guid));
    assert_ne!(first_guid, second_guid, "each feed has its own placeholder");
}

#[test]
fn a_new_feed_has_a_self_link_with_the_exact_public_address() {
    let mut s = setup();
    let connector = s.hosts.get(s.public).unwrap();
    let id = pipeline::new_feed(
        &mut s.collection,
        connector,
        s.public,
        "Album.xml",
        "Album",
        "Artist",
        "music",
    )
    .unwrap();
    let (feed, _) = pipeline::draft_model(&s.collection, id).unwrap();
    assert_eq!(feed.self_url(), Some("https://music.example/Album.xml"));
    assert_eq!(feed.atom_links.len(), 1);

    let private = new_album(&mut s, "plain.xml");
    let (feed, _) = pipeline::draft_model(&s.collection, private).unwrap();
    assert_eq!(feed.self_url(), None);
}

#[test]
fn a_new_feed_on_a_manual_host_gets_a_random_guid_and_no_self_link() {
    let mut s = setup();
    let manual = add_manual_host(&mut s);
    let id = pipeline::new_feed(
        &mut s.collection,
        s.hosts.get(manual).unwrap(),
        manual,
        "album.xml",
        "Album",
        "Artist",
        "music",
    )
    .unwrap();
    let (feed, _) = pipeline::draft_model(&s.collection, id).unwrap();
    let guid = feed
        .podcast_guid
        .as_deref()
        .expect("the new feed has a GUID");
    let parsed = uuid::Uuid::parse_str(guid).unwrap();
    assert_eq!(
        parsed.get_version(),
        Some(uuid::Version::Random),
        "ADR 0293 item 6: a new manual feed needs a random version 4 GUID. Fix new_feed_with."
    );
    assert!(
        feed.self_url().is_none(),
        "ADR 0293 item 9: an unknown manual feed address has no self link. Fix new_feed_with."
    );
}

#[test]
fn a_placeholder_feed_moved_to_a_manual_host_gets_a_random_guid_and_relinks_drafts() {
    let mut s = setup();
    let artist = new_artist(&mut s, "artist.xml");
    let album = new_album(&mut s, "album.xml");
    publisher::link(&s.collection, artist, album, None).unwrap();
    write_new(&mut s, artist);
    write_new(&mut s, album);
    start(&s, artist);
    start(&s, album);
    let manual = add_manual_host(&mut s);

    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), artist, manual).unwrap();

    let guid = draft_guid(&s, artist).expect("the moved feed has a GUID");
    let parsed = uuid::Uuid::parse_str(&guid).unwrap();
    assert_eq!(
        parsed.get_version(),
        Some(uuid::Version::Random),
        "ADR 0293 item 8: a placeholder moved to a manual host needs a random version 4 GUID. Fix set_feed_host."
    );
    let (artist_feed, _) = pipeline::draft_model(&s.collection, artist).unwrap();
    assert!(
        artist_feed.self_url().is_none(),
        "ADR 0293 item 9: a manual feed with no known address has no self link. Fix set_feed_host."
    );
    let (album_feed, _) = pipeline::draft_model(&s.collection, album).unwrap();
    let link = &album_feed
        .publisher
        .as_ref()
        .expect("the album has publisher links")
        .remote_items[0]
        .value;
    assert_eq!(
        link.feed_guid.as_deref(),
        Some(guid.as_str()),
        "ADR 0293 item 8: drafts that name the placeholder must get the new GUID. Fix relink."
    );
    assert_eq!(
        link.feed_url, None,
        "ADR 0293 item 9: a manual feed without a known address gives no feedUrl. Fix relink."
    );
}

#[test]
fn a_feed_with_a_real_guid_keeps_it_when_moved_to_a_manual_host() {
    let mut s = setup();
    let album = new_album(&mut s, "album.xml");
    let guid = uuid::Uuid::new_v4().to_string();
    pipeline::edit_draft(&s.collection, album, |feed| {
        feed.podcast_guid = Some(guid.clone());
    })
    .unwrap();
    write_new(&mut s, album);
    start(&s, album);
    let manual = add_manual_host(&mut s);

    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), album, manual).unwrap();

    assert_eq!(
        draft_guid(&s, album).as_deref(),
        Some(guid.as_str()),
        "ADR 0293 item 7: a feed with a GUID keeps it when it moves to a manual host. Fix set_feed_host."
    );
}

#[test]
fn a_manual_host_move_pointer_uses_the_last_written_feed() {
    let mut s = setup();
    let id = new_album(&mut s, "artist/album.xml");
    let written = s.collection.draft(id).unwrap().unwrap().draft_xml;
    s.collection.record_feed_write(id, 1, None).unwrap();
    s.collection.record_written_xml(id, &written).unwrap();

    let (bytes, name) = studio_core::manual_upload::pointer_file(
        &s.collection,
        id,
        "https://new.example/artist/album.xml",
    )
    .unwrap();
    let document = studio_core::xml::Document::parse_bytes(&bytes).unwrap();
    let feed = Feed::read(&document).unwrap();
    assert_eq!(
        name, "album.xml",
        "ADR 0293 item 33: use the feed file name."
    );
    assert_eq!(
        feed.new_feed_url.as_deref(),
        Some("https://new.example/artist/album.xml"),
        "ADR 0293 item 33: derive the pointer from the last written feed. Fix manual_upload::pointer_file."
    );
}

#[test]
fn a_move_from_a_manual_host_keeps_its_old_file_and_writes_the_new_host() {
    let mut s = setup();
    let id = new_album(&mut s, "manual.xml");
    write_new(&mut s, id);
    let manual = add_manual_host(&mut s);
    s.collection
        .set_feed_location(
            id,
            manual,
            "manual.xml",
            Some("https://hand.example/manual.xml"),
        )
        .unwrap();
    pipeline::start_draft(&s.collection, s.hosts.get(manual).unwrap(), id).unwrap();

    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), id, s.public).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, id).unwrap();
    let reader = serving(&s, id);
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        id,
        &diff.id,
    )
    .unwrap();
    assert_eq!(s.collection.feed(id).unwrap().connector_id, Some(s.public));
    assert!(s.dir.path().join("private/manual.xml").exists());
    assert!(s.dir.path().join("public/manual.xml").exists());
}

#[test]
fn manual_delete_addresses_skip_a_file_used_by_another_feed() {
    let mut s = setup();
    let feed = new_album(&mut s, "feed.xml");
    let other = new_album(&mut s, "other.xml");
    let manual = add_manual_host(&mut s);
    s.collection
        .set_feed_location(
            feed,
            manual,
            "feed.xml",
            Some("https://manual.example/feed.xml"),
        )
        .unwrap();
    let audio = "https://manual.example/shared.mp3";
    let xml = format!(
        "<rss><channel><title>Album</title><item><enclosure url=\"{audio}\" length=\"1\" type=\"audio/mpeg\"/></item></channel></rss>"
    );
    for id in [feed, other] {
        s.collection.record_feed_write(id, 1, None).unwrap();
        s.collection.record_written_xml(id, xml.as_bytes()).unwrap();
        s.collection.delete_draft(id).unwrap();
    }
    let file = s
        .collection
        .add_library_file(
            feed,
            "shared.mp3",
            1,
            Some("sha"),
            "audio/mpeg",
            true,
            Some(audio),
            None,
        )
        .unwrap();
    s.collection
        .put_manual_host_file(manual, file, audio, 1, "audio/mpeg", "sha")
        .unwrap();

    let addresses =
        studio_core::manual_upload::delete_addresses(&s.collection, &s.hosts, feed, true).unwrap();
    assert_eq!(
        addresses,
        ["https://manual.example/feed.xml"],
        "ADR 0293 item 35: omit an asset that another feed uses and do not include pointer files. Fix manual_upload::delete_addresses."
    );
}

#[test]
fn a_manual_delete_uses_the_selected_file_addresses_for_its_check() {
    let mut s = setup();
    let feed = new_album(&mut s, "feed.xml");
    let manual = add_manual_host(&mut s);
    let server = studio_core::testing::TestServer::start(vec![
        ("/feed.xml", 200, b"feed".to_vec()),
        ("/selected.mp3", 200, b"selected".to_vec()),
        ("/other.mp3", 200, b"other".to_vec()),
    ]);
    let feed_url = server.url("/feed.xml");
    let selected_url = server.url("/selected.mp3");
    let other_url = server.url("/other.mp3");
    let selection =
        manual_file_selection(&mut s, feed, manual, &feed_url, &selected_url, &other_url);
    let addresses = studio_core::manual_upload::delete_addresses_with_selection(
        &s.collection,
        &s.hosts,
        feed,
        true,
        Some(&selection),
    )
    .unwrap();
    assert_eq!(
        addresses,
        [feed_url.clone(), selected_url.clone()],
        "ADR 0300 item 21: list only the selected manual file addresses. Fix delete_addresses_with_selection."
    );

    let web = studio_core::web::Web::new();
    let still_answers = studio_core::manual_upload::check_deleted_with_selection(
        &mut s.collection,
        &s.hosts,
        &web,
        feed,
        true,
        Some(&selection),
    )
    .unwrap();
    assert_eq!(
        still_answers,
        [feed_url, selected_url],
        "ADR 0300 item 21: check only the selected manual file addresses. Fix check_deleted_with_selection."
    );
    assert_eq!(
        server.requests("/feed.xml"),
        1,
        "ADR 0300 item 21: check the feed address. Fix check_deleted_with_selection."
    );
    assert_eq!(
        server.requests("/selected.mp3"),
        1,
        "ADR 0300 item 21: check the selected file address. Fix check_deleted_with_selection."
    );
    assert_eq!(
        server.requests("/other.mp3"),
        0,
        "ADR 0300 item 21: do not check an unselected file address. Fix check_deleted_with_selection."
    );
}

fn manual_file_selection(
    s: &mut Setup,
    feed: FeedId,
    manual: ConnectorId,
    feed_url: &str,
    selected_url: &str,
    other_url: &str,
) -> Vec<String> {
    s.collection
        .set_feed_location(feed, manual, "feed.xml", Some(feed_url))
        .unwrap();
    let xml = format!(
        "<rss><channel><title>Album</title><item><enclosure url=\"{selected_url}\" length=\"1\" type=\"audio/mpeg\"/><enclosure url=\"{other_url}\" length=\"1\" type=\"audio/mpeg\"/></item></channel></rss>"
    );
    s.collection.record_feed_write(feed, 1, None).unwrap();
    s.collection
        .record_written_xml(feed, xml.as_bytes())
        .unwrap();
    s.collection.delete_draft(feed).unwrap();
    for (name, address, hash) in [
        ("selected.mp3", selected_url, "selected"),
        ("other.mp3", other_url, "other"),
    ] {
        let file = s
            .collection
            .add_library_file(
                feed,
                name,
                1,
                Some(hash),
                "audio/mpeg",
                true,
                Some(address),
                None,
            )
            .unwrap();
        s.collection
            .put_manual_host_file(manual, file, address, 1, "audio/mpeg", hash)
            .unwrap();
    }
    vec![format!("{}:{selected_url}", manual.0)]
}

#[test]
fn a_write_of_a_placeholder_feed_puts_the_file_and_queues_no_announcement() {
    let mut s = setup();
    let id = new_album(&mut s, "my-album.xml");
    write_new(&mut s, id);
    assert!(s.dir.path().join("private/my-album.xml").exists());
    assert_eq!(announce::recent(&s.collection, id).unwrap().len(), 0);
}

#[test]
fn a_move_to_a_file_host_with_a_public_address_gives_the_real_guids_and_links() {
    let mut s = setup();
    let artist = new_artist(&mut s, "artist.xml");
    let album = new_album(&mut s, "album.xml");
    publisher::link(&s.collection, artist, album, None).unwrap();
    write_new(&mut s, artist);
    write_new(&mut s, album);
    start(&s, artist);
    start(&s, album);

    let album_url = "https://music.example/album.xml";
    let artist_url = "https://music.example/artist.xml";
    let album_guid = podcast_guid_for_url(album_url);
    let artist_guid = podcast_guid_for_url(artist_url);

    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), album, s.public).unwrap();
    let album_model: Feed = pipeline::draft_model(&s.collection, album).unwrap().0;
    assert_eq!(
        album_model.podcast_guid.as_deref(),
        Some(album_guid.as_str())
    );
    assert_eq!(
        album_model.self_url(),
        Some(album_url),
        "the moved feed has its real self link"
    );
    let artist_model = pipeline::draft_model(&s.collection, artist).unwrap().0;
    let channel_link = &artist_model.remote_items[0].value;
    assert_eq!(channel_link.feed_guid.as_deref(), Some(album_guid.as_str()));
    assert_eq!(channel_link.feed_url.as_deref(), Some(album_url));

    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), artist, s.public).unwrap();
    let artist_model = pipeline::draft_model(&s.collection, artist).unwrap().0;
    assert_eq!(
        artist_model.podcast_guid.as_deref(),
        Some(artist_guid.as_str())
    );
    let album_model = pipeline::draft_model(&s.collection, album).unwrap().0;
    let publisher_link = &album_model.publisher.as_ref().unwrap().remote_items[0].value;
    assert_eq!(
        publisher_link.feed_guid.as_deref(),
        Some(artist_guid.as_str())
    );
    assert_eq!(publisher_link.feed_url.as_deref(), Some(artist_url));
}

#[test]
fn a_new_public_address_gives_the_real_guid_to_each_feed_with_a_placeholder() {
    let mut s = setup();
    let album = new_album(&mut s, "album.xml");
    write_new(&mut s, album);
    start(&s, album);

    // The private folder gets a public address.
    let mut hosts = Hosts::new();
    hosts.insert(
        s.private,
        Box::new(LocalFolder::new(
            s.dir.path().join("private"),
            Some("https://private.example".into()),
        )),
    );
    let changed =
        pipeline::assign_real_guids(&s.collection, &hosts, Some(&s.library), &[album]).unwrap();
    assert_eq!(changed, [album]);
    let expected = podcast_guid_for_url("https://private.example/album.xml");
    assert_eq!(draft_guid(&s, album).as_deref(), Some(expected.as_str()));
}

#[test]
fn a_real_guid_replaces_the_placeholder_in_draft_credits_and_podroll() {
    let mut s = setup();
    let target = new_album(&mut s, "target.xml");
    let draft = new_album(&mut s, "draft.xml");
    let placeholder = draft_guid(&s, target).unwrap();
    pipeline::edit_draft(&s.collection, draft, |model| {
        let credit = || {
            Entry::new(Person {
                name: "Ann".into(),
                feed_guid: Some(placeholder.clone()),
                ..Person::default()
            })
        };
        model.persons = vec![
            credit(),
            Entry::new(Person {
                name: "Ben".into(),
                feed_guid: Some("another-feed".into()),
                ..Person::default()
            }),
        ];
        model.items.push(Entry::new(Item {
            guid: Some("track".into()),
            persons: vec![credit()],
            ..Item::default()
        }));
        model.live_items.push(Entry::new(LiveItem {
            item: Item {
                guid: Some("live".into()),
                persons: vec![credit()],
                ..Item::default()
            },
            ..LiveItem::default()
        }));
        model.podroll = Some(Podroll {
            remote_items: vec![Entry::new(RemoteItem {
                feed_guid: Some(placeholder.clone()),
                ..RemoteItem::default()
            })],
        });
    })
    .unwrap();

    let mut hosts = Hosts::new();
    hosts.insert(
        s.private,
        Box::new(LocalFolder::new(
            s.dir.path().join("private"),
            Some("https://private.example".into()),
        )),
    );
    let changed =
        pipeline::assign_real_guids(&s.collection, &hosts, Some(&s.library), &[target]).unwrap();
    assert!(changed.contains(&draft));
    let url = "https://private.example/target.xml";
    let guid = podcast_guid_for_url(url);
    let (model, _) = pipeline::draft_model(&s.collection, draft).unwrap();
    let credits = model.credit_places();
    assert_eq!(credits.len(), 4);
    for (_, credit) in credits
        .into_iter()
        .filter(|(_, credit)| credit.name == "Ann")
    {
        assert_eq!(credit.feed_guid.as_deref(), Some(guid.as_str()));
        assert_eq!(credit.feed_url.as_deref(), Some(url));
    }
    assert_eq!(
        model.persons[1].value.feed_guid.as_deref(),
        Some("another-feed")
    );
    let podroll = &model.podroll.unwrap().remote_items[0].value;
    assert_eq!(podroll.feed_guid.as_deref(), Some(guid.as_str()));
    assert_eq!(podroll.feed_url.as_deref(), Some(url));
}

/// A written feed has no draft. The real GUID still comes to it, and the
/// links in other written feeds change.
#[test]
fn a_written_feed_with_no_draft_gets_its_real_guid_and_its_links() {
    let mut s = setup();
    let artist = new_artist(&mut s, "artist.xml");
    let album = new_album(&mut s, "album.xml");
    publisher::link(&s.collection, artist, album, None).unwrap();
    write_new(&mut s, artist);
    write_new(&mut s, album);
    assert!(s.collection.draft(artist).unwrap().is_none());
    assert!(s.collection.draft(album).unwrap().is_none());

    // A move of the album changes the link in the written artist page.
    start(&s, album);
    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), album, s.public).unwrap();
    let album_url = "https://music.example/album.xml";
    let album_guid = podcast_guid_for_url(album_url);
    let artist_model = pipeline::draft_model(&s.collection, artist)
        .expect("the artist page gets a draft with the changed link")
        .0;
    let channel_link = &artist_model.remote_items[0].value;
    assert_eq!(channel_link.feed_guid.as_deref(), Some(album_guid.as_str()));
    assert_eq!(channel_link.feed_url.as_deref(), Some(album_url));
}

/// A written release has a credit that names a person feed with a placeholder
/// GUID. The release has no draft, and the caller gives no library.
#[test]
fn a_real_guid_comes_to_a_written_credit_without_a_library_copy() {
    let mut s = setup();
    let target = new_album(&mut s, "ann.xml");
    let release = new_album(&mut s, "release.xml");
    let placeholder = draft_guid(&s, target).unwrap();
    pipeline::edit_draft(&s.collection, release, |model| {
        // Only the credit has a placeholder GUID.
        model.podcast_guid = Some("0b2a2ad9-6a48-5e0c-9d6b-0a3c1f3f6d11".into());
        model.persons.push(Entry::new(Person {
            name: "Ann".into(),
            feed_guid: Some(placeholder.clone()),
            ..Person::default()
        }));
    })
    .unwrap();
    write_new(&mut s, release);
    assert!(s.collection.draft(release).unwrap().is_none());

    let mut hosts = Hosts::new();
    hosts.insert(
        s.private,
        Box::new(LocalFolder::new(
            s.dir.path().join("private"),
            Some("https://private.example".into()),
        )),
    );
    let changed = pipeline::assign_real_guids(&s.collection, &hosts, None, &[target]).unwrap();
    assert!(changed.contains(&release));
    let (model, _) = pipeline::draft_model(&s.collection, release).unwrap();
    let credit = model
        .persons
        .iter()
        .find(|entry| entry.value.name == "Ann")
        .unwrap();
    let url = "https://private.example/ann.xml";
    assert_eq!(credit.value.feed_url.as_deref(), Some(url));
    assert_eq!(
        credit.value.feed_guid.as_deref(),
        Some(podcast_guid_for_url(url).as_str())
    );
}

/// A new public address gives the real GUID to a written feed with no draft.
#[test]
fn a_new_public_address_gives_the_real_guid_to_a_written_feed_with_no_draft() {
    let mut s = setup();
    let album = new_album(&mut s, "album.xml");
    let other = new_album(&mut s, "other.xml");
    write_new(&mut s, album);
    write_new(&mut s, other);
    assert!(s.collection.draft(album).unwrap().is_none());

    let mut hosts = Hosts::new();
    hosts.insert(
        s.private,
        Box::new(LocalFolder::new(
            s.dir.path().join("private"),
            Some("https://private.example".into()),
        )),
    );
    let changed =
        pipeline::assign_real_guids(&s.collection, &hosts, Some(&s.library), &[album]).unwrap();
    assert_eq!(changed, [album], "only the named feed changes");
    let expected = podcast_guid_for_url("https://private.example/album.xml");
    assert_eq!(draft_guid(&s, album).as_deref(), Some(expected.as_str()));
    assert_eq!(
        pipeline::guid_change(&s.collection, album).unwrap(),
        None,
        "ADR 0249 item 2: a placeholder that gets its real GUID is not a GUID change. Check guid_change_of in pipeline.rs."
    );
    assert!(
        s.collection.draft(other).unwrap().is_none(),
        "a feed with no change gets no draft"
    );
}

/// Import one track into the release folder `folder` of `id`, and add it to
/// the draft. Gives the address of the track in the draft.
fn add_track(s: &mut Setup, id: FeedId, folder: &str) -> String {
    s.collection.set_feed_folder(id, folder).unwrap();
    add_named_track(s, id, "01 Song.mp3", b"music!!")
}

fn add_named_track(s: &mut Setup, id: FeedId, name: &str, bytes: &[u8]) -> String {
    let source = s.dir.path().join(name);
    fs::write(&source, bytes).unwrap();
    let imported = pipeline::import_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        id,
        &source,
        name,
        "audio/mpeg",
        None,
    )
    .unwrap();
    let url = imported.planned.url.clone().unwrap();
    let item = Item {
        title: Some("Song".to_owned()),
        enclosure: Some(Enclosure {
            url: Some(url.clone()),
            length: Some(bytes.len().to_string()),
            media_type: Some("audio/mpeg".to_owned()),
        }),
        ..Item::default()
    };
    pipeline::edit_draft(&s.collection, id, move |feed| {
        feed.items.push(Entry::new(item));
    })
    .unwrap();
    url
}

#[test]
fn a_track_on_a_folder_with_no_public_address_gets_a_placeholder_address() {
    let mut s = setup();
    let album = new_album(&mut s, "my-album.xml");
    let url = add_track(&mut s, album, "my-album");
    assert_eq!(url, "pending:my-album/01 Song.mp3");
    let (feed, _) = pipeline::draft_model(&s.collection, album).unwrap();
    assert!(
        feed.bad_addresses(Language::En).is_empty(),
        "a placeholder is no bad address"
    );

    write_new(&mut s, album);
    assert!(s.dir.path().join("private/my-album/01 Song.mp3").exists());
}

#[test]
fn a_move_to_a_public_host_changes_each_placeholder_address_to_its_public_address() {
    let mut s = setup();
    let album = new_album(&mut s, "album.xml");
    add_track(&mut s, album, "album");
    write_new(&mut s, album);
    start(&s, album);

    // The OP3 flag is read from the draft: it is on only when each enclosure
    // has the prefix. A placeholder track therefore has no OP3 setting here.
    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), album, s.public).unwrap();
    let plain = "https://music.example/album/01%20Song.mp3";
    let (feed, _) = pipeline::draft_model(&s.collection, album).unwrap();
    let url = feed.items[0]
        .value
        .enclosure
        .as_ref()
        .and_then(|enclosure| enclosure.url.clone())
        .unwrap();
    assert_eq!(url, plain);

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, album).unwrap();
    let reader = serving(&s, album);
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        album,
        &diff.id,
    )
    .unwrap();
    assert!(s.dir.path().join("public/album/01 Song.mp3").exists());
}

#[test]
fn a_track_imported_after_a_move_between_public_folders_is_uploaded_to_its_address() {
    let mut s = setup();
    let second_root = s.dir.path().join("second");
    fs::create_dir_all(&second_root).unwrap();
    let second_folder = LocalFolder::new(second_root, Some("https://second.example".into()));
    let second = s
        .collection
        .add_connector(LocalFolder::KIND, "Second", &second_folder.config(), None)
        .unwrap();
    s.hosts.insert(second, Box::new(second_folder));

    let album = pipeline::new_feed(
        &mut s.collection,
        s.hosts.get(s.public).unwrap(),
        s.public,
        "album.xml",
        "Album",
        "Artist",
        "music",
    )
    .unwrap();
    write_new(&mut s, album);
    let public = s.hosts.get(s.public).unwrap();
    pipeline::start_draft(&s.collection, public, album).unwrap();
    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), album, second).unwrap();

    // The track is imported after the move, so its address is on the first host.
    let url = add_track(&mut s, album, "album");
    assert_eq!(url, "https://music.example/album/01%20Song.mp3");

    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, album).unwrap();
    let reader = serving(&s, album);
    pipeline::write_draft(
        &mut s.collection,
        &s.hosts,
        &s.library,
        &PassAll,
        &reader,
        album,
        &diff.id,
    )
    .unwrap();
    assert!(s.dir.path().join("public/album/01 Song.mp3").exists());
    assert!(s.dir.path().join("second/album.xml").exists());
}

/// Start a draft of a written feed, when it has none. A draft that exists
/// keeps the changes that the core made to it.
fn ensure_draft(s: &Setup, id: FeedId) {
    if s.collection.draft(id).unwrap().is_none() {
        start(s, id);
    }
}

/// Move a written feed to the public folder, and write it (ADR 0122 item 8).
fn move_to_public_and_write(s: &mut Setup, id: FeedId) {
    ensure_draft(s, id);
    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), id, s.public).unwrap();
    write_new(s, id);
}

/// An artist page and an album on the private folder, both written, with
/// the album linked to the artist page. Each has a release folder.
fn linked_written_pages(s: &mut Setup) -> (FeedId, FeedId) {
    let artist = new_artist(s, "artist.xml");
    let album = new_album(s, "album.xml");
    publisher::link(&s.collection, artist, album, None).unwrap();
    s.collection.set_feed_folder(artist, "artist").unwrap();
    s.collection.set_feed_folder(album, "album").unwrap();
    write_new(s, artist);
    write_new(s, album);
    (artist, album)
}

/// The album is moved and written before the artist page moves. The album
/// then has its real GUID and no draft, and the artist page keeps its
/// placeholder GUID in the link of the album (ADR 0122 item 8).
#[test]
fn a_written_album_gets_the_real_guid_of_an_artist_page_that_moves_later() {
    let mut s = setup();
    let (artist, album) = linked_written_pages(&mut s);

    move_to_public_and_write(&mut s, album);
    assert!(s.collection.draft(album).unwrap().is_none());

    // The artist page moves after the write of the album.
    ensure_draft(&s, artist);
    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), artist, s.public).unwrap();

    let artist_url = "https://music.example/artist.xml";
    let artist_guid = podcast_guid_for_url(artist_url);
    let album_model = pipeline::draft_model(&s.collection, album)
        .expect("the written album gets a draft with the real link")
        .0;
    let link = &album_model.publisher.as_ref().unwrap().remote_items[0].value;
    assert_eq!(link.feed_guid.as_deref(), Some(artist_guid.as_str()));
    assert_eq!(link.feed_url.as_deref(), Some(artist_url));
}

/// A host that counts each read of a file. It gives the files of `inner`.
struct ReadCounter {
    inner: LocalFolder,
    reads: Arc<AtomicUsize>,
}

impl Connector for ReadCounter {
    fn read(&self, path: &str) -> Result<Option<FileRead>, ConnectorError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.inner.read(path)
    }

    fn write(
        &self,
        path: &str,
        bytes: &[u8],
        expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        self.inner.write(path, bytes, expected)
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
        self.inner.delete(path, expected)
    }
}

/// A written feed with a real GUID whose hosted copy names no placeholder
/// gets no draft, and the core reads no host file for it (ADR 0122 item 8).
#[test]
fn a_written_feed_with_a_real_guid_and_no_placeholder_link_reads_no_host_file() {
    let mut s = setup();
    let album = pipeline::new_feed(
        &mut s.collection,
        s.hosts.get(s.public).unwrap(),
        s.public,
        "album.xml",
        "Album",
        "Artist",
        "music",
    )
    .unwrap();
    s.collection.set_feed_folder(album, "album").unwrap();
    write_new(&mut s, album);

    let reads = Arc::new(AtomicUsize::new(0));
    let mut hosts = Hosts::new();
    hosts.insert(
        s.public,
        Box::new(ReadCounter {
            inner: LocalFolder::new(
                s.dir.path().join("public"),
                Some("https://music.example".into()),
            ),
            reads: Arc::clone(&reads),
        }),
    );
    for library in [None, Some(&s.library)] {
        let changed =
            pipeline::assign_real_guids(&s.collection, &hosts, library, &[album]).unwrap();
        assert!(changed.is_empty(), "no feed changes");
    }
    assert_eq!(
        reads.load(Ordering::SeqCst),
        0,
        "a feed with a real GUID and no placeholder link is not read on its host"
    );
    assert!(s.collection.draft(album).unwrap().is_none());
}

#[test]
fn a_link_to_a_manual_feed_has_an_address_only_when_the_host_keeps_it() {
    let mut s = setup();
    let id = new_album(&mut s, "album.xml");
    let manual = add_manual_host(&mut s);
    s.collection
        .set_feed_location(
            id,
            manual,
            "album.xml",
            Some("https://site.example/a-1.xml"),
        )
        .unwrap();
    let row = s.collection.feed(id).unwrap();
    assert_eq!(
        studio_core::manual_upload::link_url(&s.collection, &row).unwrap(),
        None,
        "ADR 0293 item 31: a link to a feed on a manual host that gives a new address at each upload has no feedUrl. Fix manual_upload::link_url."
    );

    let keeps = ManualHost::new(ManualHostConfig {
        keeps_address_on_replace: true,
        ..ManualHostConfig::default()
    });
    let kept = s
        .collection
        .add_connector(ManualHost::KIND, "Kept", &keeps.config(), None)
        .unwrap();
    s.hosts.insert(kept, Box::new(keeps));
    s.collection
        .set_feed_location(id, kept, "album.xml", Some("https://site.example/a-1.xml"))
        .unwrap();
    let row = s.collection.feed(id).unwrap();
    assert_eq!(
        studio_core::manual_upload::link_url(&s.collection, &row)
            .unwrap()
            .as_deref(),
        Some("https://site.example/a-1.xml"),
        "ADR 0293 item 31: a link to a feed on a manual host that keeps the address has its feedUrl. Fix manual_upload::link_url."
    );
}

#[test]
fn a_manual_draft_with_the_bytes_of_the_upload_needs_no_upload() {
    let mut s = setup();
    let id = new_album(&mut s, "album.xml");
    write_new(&mut s, id);
    let uploaded = std::fs::read(s.dir.path().join("private/album.xml")).unwrap();
    let manual = add_manual_host(&mut s);
    s.collection
        .set_feed_location(
            id,
            manual,
            "album.xml",
            Some("https://site.example/a-1.xml"),
        )
        .unwrap();
    s.collection.record_written_xml(id, &uploaded).unwrap();
    s.collection.delete_draft(id).unwrap();

    pipeline::start_draft(&s.collection, s.hosts.get(manual).unwrap(), id).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, id).unwrap();
    assert!(
        !diff.changed && diff.operations.is_empty() && diff.feed_move.is_none(),
        "ADR 0293 item 25: a draft with the bytes of the uploaded feed has no work, so Review offers no Upload by Hand. Fix pipeline::start_draft or pipeline::diff for a manual host."
    );
}

#[test]
fn the_manual_delete_list_has_each_earlier_address_of_the_feed() {
    let mut s = setup();
    let feed = new_album(&mut s, "feed.xml");
    let manual = add_manual_host(&mut s);
    s.collection
        .record_manual_feed_address(feed, "https://manual.example/feed-1.xml")
        .unwrap();
    s.collection
        .record_manual_feed_address(feed, "https://manual.example/feed-2.xml")
        .unwrap();
    s.collection
        .set_feed_location(
            feed,
            manual,
            "feed.xml",
            Some("https://manual.example/feed-2.xml"),
        )
        .unwrap();
    let xml = "<rss><channel><title>Album</title></channel></rss>";
    s.collection.record_feed_write(feed, 1, None).unwrap();
    s.collection
        .record_written_xml(feed, xml.as_bytes())
        .unwrap();
    s.collection.delete_draft(feed).unwrap();

    let addresses =
        studio_core::manual_upload::delete_addresses(&s.collection, &s.hosts, feed, false).unwrap();
    assert_eq!(
        addresses,
        [
            "https://manual.example/feed-2.xml",
            "https://manual.example/feed-1.xml"
        ],
        "ADR 0293 item 35: list the feed file at each address of an earlier upload. Fix manual_upload::delete_addresses."
    );
}

#[test]
fn a_manual_host_with_kept_names_uses_the_public_address_for_the_guid() {
    let mut s = setup();
    for base_url in [Some("https://music.example/pages/"), None] {
        let host = ManualHost::new(ManualHostConfig {
            keeps_names: true,
            base_url: base_url.map(str::to_owned),
            ..ManualHostConfig::default()
        });
        assert_eq!(
            host.public_url("artist/song one.mp3"),
            base_url.map(|_| "https://music.example/pages/artist/song%20one.mp3".to_owned())
        );
        assert!(host.public_url("../outside.xml").is_none());
        let connector = s
            .collection
            .add_connector(ManualHost::KIND, "Upload", &host.config(), None)
            .unwrap();
        let id = pipeline::new_feed(
            &mut s.collection,
            &host,
            connector,
            "artist.xml",
            "Artist",
            "Artist",
            "publisher",
        )
        .unwrap();
        let (feed, _) = pipeline::draft_model(&s.collection, id).unwrap();
        if base_url.is_some() {
            let address = "https://music.example/pages/artist.xml";
            assert_eq!(
                feed.podcast_guid.as_deref(),
                Some(podcast_guid_for_url(address).as_str())
            );
            assert_eq!(feed.self_url(), Some(address));
            assert_eq!(
                uuid::Uuid::parse_str(feed.podcast_guid.as_deref().unwrap())
                    .unwrap()
                    .get_version(),
                Some(uuid::Version::Sha1)
            );
            let row = s.collection.feed(id).unwrap();
            assert_eq!(
                studio_core::manual_upload::link_url(&s.collection, &row)
                    .unwrap()
                    .as_deref(),
                Some(address)
            );
        } else {
            assert!(pipeline::has_placeholder_guid(
                feed.podcast_guid.as_deref().unwrap()
            ));
            assert!(feed.self_url().is_none());
            let mut hosts = Hosts::new();
            hosts.insert(connector, Box::new(host));
            assert_eq!(
                pipeline::assign_real_guids(&s.collection, &hosts, None, &[id]).unwrap(),
                []
            );
            let public = ManualHost::new(ManualHostConfig {
                keeps_names: true,
                base_url: Some("https://music.example/pages".into()),
                ..ManualHostConfig::default()
            });
            hosts.insert(connector, Box::new(public));
            assert_eq!(
                pipeline::assign_real_guids(&s.collection, &hosts, None, &[id]).unwrap(),
                [id]
            );
            let (feed, _) = pipeline::draft_model(&s.collection, id).unwrap();
            assert_eq!(
                feed.podcast_guid,
                Some(podcast_guid_for_url(
                    "https://music.example/pages/artist.xml"
                ))
            );
        }
    }
}

fn new_named_manual_album(s: &mut Setup, base_url: &str) -> FeedId {
    let host = ManualHost::new(ManualHostConfig {
        keeps_names: true,
        base_url: Some(base_url.to_owned()),
        ..ManualHostConfig::default()
    });
    let connector = s
        .collection
        .add_connector(ManualHost::KIND, "Upload", &host.config(), None)
        .unwrap();
    s.collection
        .set_host_layout_value(
            connector,
            r#"{"kind":"found","media":"{artist}/{release}","feed_inside":false}"#,
            true,
        )
        .unwrap();
    let feed = pipeline::new_feed(
        &mut s.collection,
        &host,
        connector,
        "album.xml",
        "Album",
        "Artist",
        "music",
    )
    .unwrap();
    s.hosts.insert(connector, Box::new(host));
    feed
}

#[test]
fn manual_upload_lists_an_imported_transcript() {
    let mut s = setup();
    let feed = new_named_manual_album(&mut s, "https://music.example/");
    add_track(&mut s, feed, "album");
    let source = s.dir.path().join("lyrics.txt");
    fs::write(&source, b"lyrics").unwrap();
    let imported = pipeline::import_into_library(
        &s.collection,
        &s.library,
        &s.hosts,
        feed,
        &source,
        "lyrics.txt",
        "text/plain",
        None,
    )
    .unwrap();
    pipeline::edit_draft(&s.collection, feed, |model| {
        model.items[0]
            .value
            .transcripts
            .push(Entry::new(studio_core::feed::Transcript {
                url: imported.planned.url.clone(),
                media_type: Some("text/plain".to_owned()),
                ..Default::default()
            }));
    })
    .unwrap();
    let files = studio_core::manual_upload::files(&s.collection, &s.hosts, feed).unwrap();
    assert!(files.iter().any(|file| file.id == imported.library_file_id));
    let new_address = "https://music.example/new-lyrics.txt";
    studio_core::manual_upload::apply_addresses(
        &s.collection,
        feed,
        &[studio_core::manual_upload::AddressChange {
            file: imported.library_file_id,
            applied: imported.planned.url,
            address: new_address.to_owned(),
        }],
    )
    .unwrap();
    let (model, _) = pipeline::draft_model(&s.collection, feed).unwrap();
    assert_eq!(
        model.items[0].value.transcripts[0].value.url.as_deref(),
        Some(new_address)
    );
}

#[test]
fn a_new_named_manual_feed_starts_and_downloads_without_a_web_read() {
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let feed = new_named_manual_album(&mut s, &server.url(""));
    let web = studio_core::web::Web::new();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    assert_eq!(
        s.collection.draft(feed).unwrap().unwrap().base_xml,
        [] as [u8; 0]
    );
    let rows = studio_core::manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    assert_eq!(rows, [] as [studio_core::manual_upload::UploadRow; 0]);
    let (bytes, name) = studio_core::manual_upload::feed_download(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    assert_ne!(bytes, [] as [u8; 0]);
    assert_eq!(name, "album.xml");
    assert_eq!(server.requests("/album.xml"), 0);

    let mut draft = s.collection.draft(feed).unwrap().unwrap();
    draft.base_xml = bytes;
    s.collection.save_draft(feed, &draft).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    assert!(matches!(
        studio_core::manual_upload::start(
            &s.collection,
            &s.hosts,
            &s.library,
            &web,
            feed,
            diff.id.as_str()
        ),
        Err(studio_core::manual_upload::UploadError::LiveReadFailed)
    ));
    assert!(server.requests("/album.xml") > 0);
    server.set("/album.xml", 200, draft.base_xml.clone());
    studio_core::manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    server.set("/album.xml", 200, b"changed".to_vec());
    assert!(matches!(
        studio_core::manual_upload::feed_download(
            &s.collection,
            &s.hosts,
            &s.library,
            &web,
            feed,
            diff.id.as_str()
        ),
        Err(studio_core::manual_upload::UploadError::Pipeline(error))
            if error.kind() == studio_core::pipeline::PipelineErrorKind::Conflict
    ));
    assert!(matches!(
        studio_core::manual_upload::start(
            &s.collection,
            &s.hosts,
            &s.library,
            &web,
            feed,
            diff.id.as_str()
        ),
        Err(studio_core::manual_upload::UploadError::Pipeline(error))
            if error.kind() == studio_core::pipeline::PipelineErrorKind::Conflict
    ));
}

#[test]
fn an_import_on_a_named_manual_host_needs_an_upload_until_its_check_passes() {
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let feed = new_named_manual_album(&mut s, &server.url(""));
    let address = add_track(&mut s, feed, "album");
    let web = studio_core::web::Web::new();
    let files = studio_core::manual_upload::files(&s.collection, &s.hosts, feed).unwrap();
    assert_eq!(files.len(), 1);
    let file = files[0].clone();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    let rows = studio_core::manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].file_id, file.id.0);
    let path = address.strip_prefix(&server.url("")).unwrap();
    server.set(path, 200, b"wrong".to_vec());
    let result = studio_core::manual_upload::paste(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        file.id.0,
        &address,
    )
    .unwrap();
    assert_eq!(
        result.status,
        studio_core::manual_upload::RowStatus::Different
    );
    assert_eq!(
        studio_core::manual_upload::files(&s.collection, &s.hosts, feed)
            .unwrap()
            .len(),
        1
    );
    server.set(path, 200, b"music!!".to_vec());
    let result = studio_core::manual_upload::paste(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        file.id.0,
        &address,
    )
    .unwrap();
    assert_eq!(
        result.status,
        studio_core::manual_upload::RowStatus::Checked
    );
    assert_eq!(
        studio_core::manual_upload::files(&s.collection, &s.hosts, feed).unwrap(),
        [] as [studio_core::collection::LibraryFile; 0]
    );
    let host = s.collection.feed(feed).unwrap().connector_id.unwrap();
    s.collection
        .put_manual_host_file(
            host,
            file.id,
            &format!("{address}?old"),
            file.size,
            &file.media_type,
            file.sha256.as_deref().unwrap(),
        )
        .unwrap();
    assert_eq!(
        studio_core::manual_upload::files(&s.collection, &s.hosts, feed)
            .unwrap()
            .len(),
        1
    );
    s.collection
        .put_manual_host_file(
            host,
            file.id,
            &address,
            file.size,
            &file.media_type,
            "old hash",
        )
        .unwrap();
    s.collection
        .set_library_file_local(file.id, file.size, "new library hash", None)
        .unwrap();
    assert_eq!(
        studio_core::manual_upload::files(&s.collection, &s.hosts, feed)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn a_named_manual_host_rejects_another_address_with_the_same_bytes() {
    use studio_core::manual_upload::{self, RowStatus, UploadError};

    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let feed = new_named_manual_album(&mut s, &server.url(""));
    let address = add_track(&mut s, feed, "album");
    let web = studio_core::web::Web::new();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    let rows = manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    assert_eq!(rows[0].address.as_deref(), Some(address.as_str()));
    assert_eq!(rows[0].planned_address.as_deref(), Some(address.as_str()));
    server.set("/other.mp3", 200, b"music!!".to_vec());
    let result = manual_upload::paste(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        rows[0].file_id,
        &server.url("/other.mp3"),
    );
    assert!(matches!(result, Err(UploadError::WrongAddress)));
    assert_eq!(server.requests("/other.mp3"), 0);
    let view = manual_upload::view(&s.collection, &s.hosts, &s.library, feed).unwrap();
    assert_eq!(view.rows[0].status, RowStatus::WrongAddress);
    assert!(!view.files_done);
    assert!(matches!(
        manual_upload::accept(
            &s.collection,
            &s.hosts,
            &s.library,
            &web,
            feed,
            rows[0].file_id,
        ),
        Err(UploadError::FileNotDifferent)
    ));
    let (model, _) = pipeline::draft_model(&s.collection, feed).unwrap();
    assert_eq!(
        model.items[0].enclosure.as_ref().unwrap().url.as_deref(),
        Some(address.as_str())
    );
    let host = s.collection.feed(feed).unwrap().connector_id.unwrap();
    assert_eq!(
        s.collection.manual_host_files(host).unwrap(),
        [] as [studio_core::collection::ManualHostFile; 0]
    );
    let path = address.strip_prefix(&server.url("")).unwrap();
    server.set(path, 200, b"music!!".to_vec());
    let result = manual_upload::paste(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        rows[0].file_id,
        &address,
    )
    .unwrap();
    assert_eq!(result.status, RowStatus::Checked);
    let (model, _) = pipeline::draft_model(&s.collection, feed).unwrap();
    assert_eq!(
        model.items[0].enclosure.as_ref().unwrap().url.as_deref(),
        Some(address.as_str())
    );
}

fn accepted_named_manual_write(
    s: &mut Setup,
    server: &studio_core::testing::TestServer,
) -> (FeedId, studio_core::collection::LibraryFileId) {
    use studio_core::manual_upload::{self, RowStatus};
    let feed = new_named_manual_album(s, &server.url(""));
    let address = add_track(s, feed, "album");
    let web = studio_core::web::Web::new();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    let rows = manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let file = studio_core::collection::LibraryFileId(rows[0].file_id);
    server.set(
        address.strip_prefix(&server.url("")).unwrap(),
        200,
        b"changed music".to_vec(),
    );
    let result = manual_upload::paste(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        file.0,
        &address,
    )
    .unwrap();
    assert_eq!(result.status, RowStatus::Different);
    let result =
        manual_upload::accept(&s.collection, &s.hosts, &s.library, &web, feed, file.0).unwrap();
    assert_eq!(result.status, RowStatus::Accepted);
    let diff = result.diff_id.unwrap();
    let (bytes, _) = manual_upload::feed_download(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.as_str(),
    )
    .unwrap();
    let row = s.collection.feed(feed).unwrap();
    let url = row.public_url.unwrap();
    server.set(url.strip_prefix(&server.url("")).unwrap(), 200, bytes);
    let host = ManualHost::from_config(
        &s.collection
            .connector(row.connector_id.unwrap())
            .unwrap()
            .config,
    )
    .unwrap();
    manual_upload::write_feed(
        &mut s.collection,
        std::mem::take(&mut s.hosts),
        &s.library,
        &web,
        &ScriptedReader::empty(),
        feed,
        &url,
        diff.as_str(),
    )
    .unwrap();
    s.hosts.insert(row.connector_id.unwrap(), Box::new(host));
    (feed, file)
}

#[test]
fn an_accepted_named_manual_file_has_no_row_after_a_write_and_title_change() {
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let (feed, _) = accepted_named_manual_write(&mut s, &server);
    let connector = s.collection.feed(feed).unwrap().connector_id.unwrap();
    pipeline::start_draft(&s.collection, s.hosts.get(connector).unwrap(), feed).unwrap();
    let mut draft = s.collection.draft(feed).unwrap().unwrap();
    draft.draft_xml = String::from_utf8(draft.draft_xml)
        .unwrap()
        .replace("<title>Album</title>", "<title>New title</title>")
        .into_bytes();
    s.collection.save_draft(feed, &draft).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    let rows = studio_core::manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &studio_core::web::Web::new(),
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    assert_eq!(rows, [] as [studio_core::manual_upload::UploadRow; 0]);
}

#[test]
fn an_accepted_named_manual_file_needs_an_upload_after_its_library_hash_changes() {
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let (feed, file) = accepted_named_manual_write(&mut s, &server);
    s.collection
        .set_library_file_local(file, 9, "new library hash", None)
        .unwrap();
    let connector = s.collection.feed(feed).unwrap().connector_id.unwrap();
    pipeline::start_draft(&s.collection, s.hosts.get(connector).unwrap(), feed).unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    let rows = studio_core::manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &studio_core::web::Web::new(),
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].file_id, file.0);
}

#[test]
fn pasted_addresses_match_three_files_in_a_different_sequence() {
    use studio_core::manual_upload;
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let host = add_manual_host(&mut s);
    let feed = pipeline::new_feed(
        &mut s.collection,
        s.hosts.get(host).unwrap(),
        host,
        "album.xml",
        "Album",
        "Artist",
        "music",
    )
    .unwrap();
    s.collection.set_feed_folder(feed, "album").unwrap();
    let mut ids = Vec::new();
    for n in 0..3 {
        let name = format!("song{n}.mp3");
        let bytes = format!("music {n}").into_bytes();
        let source = s.dir.path().join(&name);
        fs::write(&source, &bytes).unwrap();
        let imported = pipeline::import_into_library(
            &s.collection,
            &s.library,
            &s.hosts,
            feed,
            &source,
            &name,
            "audio/mpeg",
            None,
        )
        .unwrap();
        ids.push(imported.library_file_id.0);
        let item = Item {
            title: Some(name.clone()),
            enclosure: Some(Enclosure {
                url: imported.planned.url,
                length: Some(bytes.len().to_string()),
                media_type: Some("audio/mpeg".into()),
            }),
            ..Item::default()
        };
        pipeline::edit_draft(&s.collection, feed, move |model| {
            model.items.push(Entry::new(item));
        })
        .unwrap();
        server.set(&format!("/{n}"), 200, bytes);
    }
    server.set("/unknown", 200, b"other bytes".to_vec());
    let web = studio_core::web::Web::new();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let results = manual_upload::paste_addresses(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        &format!(
            "{}\n{} {}",
            server.url("/2"),
            server.url("/0"),
            server.url("/unknown")
        ),
    )
    .unwrap();
    assert_eq!(
        results.iter().map(|row| row.file_id).collect::<Vec<_>>(),
        [Some(ids[2]), Some(ids[0]), None]
    );
    assert!(results[2].readable);
    let result = manual_upload::paste(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        ids[1],
        &server.url("/unknown"),
    )
    .unwrap();
    assert_eq!(result.status, manual_upload::RowStatus::Different);
    manual_upload::accept(&s.collection, &s.hosts, &s.library, &web, feed, ids[1]).unwrap();
    assert!(
        manual_upload::view(&s.collection, &s.hosts, &s.library, feed)
            .unwrap()
            .files_done
    );
}

#[test]
fn a_media_only_package_does_not_require_the_person_feed_write() {
    use studio_core::{manual_upload, people, person_feed};

    let mut s = setup();
    let manual = add_manual_host(&mut s);
    let feed = pipeline::new_feed(
        &mut s.collection,
        s.hosts.get(manual).unwrap(),
        manual,
        "album.xml",
        "Album",
        "",
        "music",
    )
    .unwrap();
    let other = pipeline::new_feed(
        &mut s.collection,
        s.hosts.get(s.public).unwrap(),
        s.public,
        "ann.xml",
        "Ann",
        "",
        "person",
    )
    .unwrap();
    let person = people::add_person(
        &s.collection,
        &people::PersonFields {
            name: "Ann".into(),
            ..people::PersonFields::default()
        },
    )
    .unwrap();
    person_feed::set_person_feed(&s.collection, person, other, "Ann asked me.").unwrap();
    let target = pipeline::draft_model(&s.collection, other)
        .unwrap()
        .0
        .podcast_guid;
    pipeline::edit_draft(&s.collection, feed, |model| {
        model.persons.push(Entry::new(Person {
            name: "Ann".into(),
            feed_guid: target,
            ..Person::default()
        }));
    })
    .unwrap();
    add_track(&mut s, feed, "album");
    let web = studio_core::web::Web::new();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    let rows = manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let files = manual_upload::package(&s.collection, &s.hosts, &s.library, &web, feed, true)
        .expect("ADR 0335 item 8. A media-only package publishes no new credit link.");
    assert_eq!(files.len(), 1);
    assert!(
        std::path::Path::new(&files[0].path)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("mp3"))
    );
    let server = studio_core::testing::TestServer::start(vec![]);
    server.set("/song.mp3", 200, b"music!!".to_vec());
    let checked = manual_upload::paste(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        rows[0].file_id,
        &server.url("/song.mp3"),
    )
    .unwrap();
    assert_eq!(checked.status, manual_upload::RowStatus::Checked);
    let reviewed = checked
        .diff_id
        .expect("The file address changes the reviewed feed.");
    manual_upload::start(&s.collection, &s.hosts, &s.library, &web, feed, &reviewed).unwrap();
    let view = manual_upload::view(&s.collection, &s.hosts, &s.library, feed).unwrap();
    assert!(view.feed_ready);
    let refused =
        manual_upload::package(&s.collection, &s.hosts, &s.library, &web, feed, true).unwrap_err();
    assert!(
        matches!(refused, manual_upload::UploadError::Pipeline(ref error)
        if error.kind() == pipeline::PipelineErrorKind::PersonFeedNotWritten),
        "{refused:?}"
    );
}

#[test]
fn an_upload_package_uses_the_planned_paths_and_store() {
    use studio_core::manual_upload;
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let feed = new_named_manual_album(&mut s, &server.url(""));
    add_track(&mut s, feed, "album");
    let web = studio_core::web::Web::new();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let files =
        manual_upload::package(&s.collection, &s.hosts, &s.library, &web, feed, true).unwrap();
    let row = s.collection.feed(feed).unwrap();
    let file = s.collection.library_files(feed).unwrap().remove(0);
    let planned = studio_core::inventory::planned_path_on(
        &s.collection,
        &s.hosts,
        &row,
        &file,
        row.connector_id.unwrap(),
    )
    .unwrap();
    assert_eq!(files[0].path, planned.path);
    let mut bytes = Vec::new();
    manual_upload::write_zip(&files, &mut bytes).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(zip.len(), files.len());
    for file in files {
        use std::io::Read as _;
        let mut entry = zip.by_name(&file.path).unwrap();
        assert_eq!(entry.compression(), zip::CompressionMethod::Stored);
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        assert_eq!(manual_upload::sha256(&bytes), file.sha256);
    }
}

#[test]
fn the_upload_check_names_the_only_file_that_does_not_match() {
    use studio_core::manual_upload::{self, PackageFile};
    let server = studio_core::testing::TestServer::start(vec![]);
    let files: Vec<_> = (0..7)
        .map(|n| {
            let path = format!("/file{n}");
            server.set(
                &path,
                200,
                if n == 4 {
                    b"different".to_vec()
                } else {
                    b"music".to_vec()
                },
            );
            PackageFile {
                pointer_url: None,
                path: path.clone(),
                source: None,
                bytes: None,
                sha256: manual_upload::sha256(b"music"),
                address: Some(server.url(&path)),
            }
        })
        .collect();
    let checks = manual_upload::check_package(&studio_core::web::Web::new(), &files);
    assert_eq!(checks.iter().filter(|row| row.matches).count(), 6);
    assert_eq!(
        checks
            .iter()
            .filter(|row| !row.matches)
            .map(|row| row.path.as_str())
            .collect::<Vec<_>>(),
        ["/file4"]
    );
}

/// Start the session of a host that keeps names, and serve each of its files.
fn start_named_upload(
    s: &Setup,
    server: &studio_core::testing::TestServer,
    feed: FeedId,
) -> (String, Vec<studio_core::manual_upload::PackageFile>) {
    use studio_core::manual_upload;
    let web = studio_core::web::Web::new();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let files =
        manual_upload::package(&s.collection, &s.hosts, &s.library, &web, feed, true).unwrap();
    for file in &files {
        let bytes = file
            .source
            .as_ref()
            .map(|source| fs::read(source).unwrap())
            .or_else(|| file.bytes.clone())
            .unwrap();
        server.set(
            file.address
                .as_ref()
                .unwrap()
                .strip_prefix(&server.url(""))
                .unwrap(),
            200,
            bytes,
        );
    }
    (diff.id.as_str().to_owned(), files)
}

#[test]
fn f230_6a_a_check_with_no_diff_reads_the_last_upload_and_records_no_write() {
    use studio_core::manual_upload;
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let feed = new_named_manual_album(&mut s, &server.url(""));
    add_track(&mut s, feed, "album");
    add_named_track(&mut s, feed, "02 Song.mp3", b"more music");
    let (shown, files) = start_named_upload(&s, &server, feed);
    let web = studio_core::web::Web::new();
    let row = s.collection.feed(feed).unwrap();
    let connector = s.collection.connector(row.connector_id.unwrap()).unwrap();
    let mut check = |diff_id: Option<&str>| {
        let mut hosts = Hosts::new();
        hosts.insert(
            connector.id,
            Box::new(ManualHost::from_config(&connector.config).unwrap()),
        );
        let reader = ScriptedReader::empty();
        let (collection, library) = (&mut s.collection, &s.library);
        manual_upload::check_upload(collection, hosts, library, &web, &reader, feed, diff_id)
            .unwrap()
    };
    let owner = "ADR 0366 item 39: a check with no shown diff compares the last written files. Use last_upload in manual_upload::check_upload.";
    let result = check(None);
    assert_eq!((result.count, result.written), (0, false), "{owner}");
    assert!(check(Some(&shown)).written);
    let result = check(None);
    assert_eq!(
        (result.matched, result.count, result.written),
        (files.len(), files.len(), false),
        "{owner}"
    );
    let audio = files[0].address.as_ref().unwrap();
    let path = audio.strip_prefix(&server.url("")).unwrap();
    server.set(path, 200, b"different".to_vec());
    let result = check(None);
    assert_eq!(
        (result.matched, result.count),
        (files.len() - 1, files.len()),
        "{owner}"
    );
}

#[test]
fn f230_6a_a_repeated_check_reads_each_file_again_until_the_write() {
    use studio_core::manual_upload;
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let feed = new_named_manual_album(&mut s, &server.url(""));
    add_track(&mut s, feed, "album");
    add_named_track(&mut s, feed, "02 Song.mp3", b"more music");
    let (shown, files) = start_named_upload(&s, &server, feed);
    let web = studio_core::web::Web::new();
    let row = s.collection.feed(feed).unwrap();
    let connector = s.collection.connector(row.connector_id.unwrap()).unwrap();
    let new_hosts = || {
        let mut hosts = Hosts::new();
        hosts.insert(
            connector.id,
            Box::new(ManualHost::from_config(&connector.config).unwrap()),
        );
        hosts
    };
    let view = manual_upload::view(&s.collection, &new_hosts(), &s.library, feed).unwrap();
    let address = files[0].address.as_ref().unwrap();
    let first = view
        .rows
        .iter()
        .find(|row| row.planned_address.as_ref() == Some(address))
        .unwrap();
    manual_upload::paste(
        &s.collection,
        &new_hosts(),
        &s.library,
        &web,
        feed,
        first.file_id,
        address,
    )
    .unwrap();
    // The user changes the address of the track and puts it back.
    for url in ["https://other.example/song.mp3", address] {
        let url = url.to_owned();
        pipeline::edit_draft(&s.collection, feed, move |feed| {
            feed.items[0].value.enclosure.as_mut().unwrap().url = Some(url);
        })
        .unwrap();
        manual_upload::view(&s.collection, &new_hosts(), &s.library, feed).unwrap();
    }
    server.set(
        address.strip_prefix(&server.url("")).unwrap(),
        404,
        Vec::new(),
    );
    let result = manual_upload::check_upload(
        &mut s.collection,
        new_hosts(),
        &s.library,
        &web,
        &ScriptedReader::empty(),
        feed,
        Some(&shown),
    )
    .unwrap();
    assert_eq!(
        (result.matched, result.count, result.written),
        (files.len() - 1, files.len(), false),
        "ADR 0366 item 15: a file that passed an earlier check needs a match again before the write. Keep applied_address in manual_upload::record_check."
    );
}

#[test]
fn f230_6a_a_discard_ends_the_upload_session() {
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let feed = new_named_manual_album(&mut s, &server.url(""));
    add_track(&mut s, feed, "album");
    start_named_upload(&s, &server, feed);
    assert!(s.collection.manual_upload_session(feed).unwrap().is_some());
    pipeline::discard_draft(&s.collection, feed).unwrap();
    assert!(
        s.collection.manual_upload_session(feed).unwrap().is_none(),
        "ADR 0366 item 25: a discard of the draft ends the upload session. Remove the session in pipeline::discard_draft."
    );
}

#[test]
fn f230_6a_the_last_upload_has_the_hash_of_an_accepted_file() {
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let (feed, _) = accepted_named_manual_write(&mut s, &server);
    let row = s.collection.feed(feed).unwrap();
    let connector = s.collection.connector(row.connector_id.unwrap()).unwrap();
    let mut hosts = Hosts::new();
    hosts.insert(
        connector.id,
        Box::new(ManualHost::from_config(&connector.config).unwrap()),
    );
    let result = studio_core::manual_upload::check_upload(
        &mut s.collection,
        hosts,
        &s.library,
        &studio_core::web::Web::new(),
        &ScriptedReader::empty(),
        feed,
        None,
    )
    .unwrap();
    assert_eq!(
        (result.matched, result.count),
        (2, 2),
        "ADR 0366 items 8 and 15: compare an accepted file with its hosted SHA-256. Use actual_sha256 in manual_upload::uploaded_files."
    );
}

#[test]
fn a_complete_named_upload_records_the_write_and_a_partial_upload_does_not() {
    use studio_core::manual_upload;
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let feed = new_named_manual_album(&mut s, &server.url(""));
    add_track(&mut s, feed, "album");
    let web = studio_core::web::Web::new();
    let (shown, files) = start_named_upload(&s, &server, feed);
    let (collection, library) = (&mut s.collection, &s.library);
    let mut hosts = Hosts::new();
    let row = collection.feed(feed).unwrap();
    let connector = collection.connector(row.connector_id.unwrap()).unwrap();
    hosts.insert(
        connector.id,
        Box::new(ManualHost::from_config(&connector.config).unwrap()),
    );
    server.set(
        files[0]
            .address
            .as_ref()
            .unwrap()
            .strip_prefix(&server.url(""))
            .unwrap(),
        200,
        b"not uploaded".to_vec(),
    );
    let result = manual_upload::check_upload(
        collection,
        hosts,
        library,
        &web,
        &ScriptedReader::empty(),
        feed,
        Some(&shown),
    )
    .unwrap();
    assert!(!result.written);
    assert!(collection.manual_upload_session(feed).unwrap().is_some());
    let bytes = fs::read(files[0].source.as_ref().unwrap()).unwrap();
    server.set(
        files[0]
            .address
            .as_ref()
            .unwrap()
            .strip_prefix(&server.url(""))
            .unwrap(),
        200,
        bytes,
    );
    let mut hosts = Hosts::new();
    hosts.insert(
        connector.id,
        Box::new(ManualHost::from_config(&connector.config).unwrap()),
    );
    let result = manual_upload::check_upload(
        collection,
        hosts,
        library,
        &web,
        &ScriptedReader::empty(),
        feed,
        Some(&shown),
    )
    .unwrap();
    assert!(result.written);
    assert_eq!(result.matched, result.count);
    assert!(collection.manual_upload_session(feed).unwrap().is_none());
    assert!(collection.written_xml(feed).unwrap().is_some());
}

#[test]
fn a_folder_upload_check_keeps_only_the_files_of_its_last_write() {
    use studio_core::manual_upload;
    let mut s = setup();
    let feed = new_album(&mut s, "album.xml");
    add_track(&mut s, feed, "album");
    let files = manual_upload::folder_package(&s.collection, &s.hosts, &s.library, feed).unwrap();
    assert_eq!(files.len(), 1);
    let track_path = files[0].path.clone();
    write_new(&mut s, feed);
    manual_upload::record_folder_package(&s.collection, &s.hosts, feed, files).unwrap();
    let saved = manual_upload::saved_folder_package(&s.collection, feed).unwrap();
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[0].path, track_path);
    assert_eq!(saved[1].path, "album.xml");
    start(&s, feed);
    pipeline::edit_draft(&s.collection, feed, |model| {
        model.title = Some("New title".into());
    })
    .unwrap();
    let files = manual_upload::folder_package(&s.collection, &s.hosts, &s.library, feed).unwrap();
    assert!(files.is_empty());
    write_new(&mut s, feed);
    manual_upload::record_folder_package(&s.collection, &s.hosts, feed, files).unwrap();
    let saved = manual_upload::saved_folder_package(&s.collection, feed).unwrap();
    assert_eq!(saved.len(), 1);
    assert_eq!(
        saved[0].sha256,
        manual_upload::sha256(&s.collection.written_xml(feed).unwrap().unwrap())
    );
}

#[test]
fn an_artist_upload_package_needs_no_release_folder() {
    use studio_core::manual_upload;
    let mut s = setup();
    let host = add_manual_host(&mut s);
    let feed = pipeline::new_feed(
        &mut s.collection,
        s.hosts.get(host).unwrap(),
        host,
        "artist.xml",
        "Artist",
        "Artist",
        "publisher",
    )
    .unwrap();
    s.collection
        .set_publisher_roles(feed, &[PublisherRole::Artist], true)
        .unwrap();
    assert!(s.collection.feed(feed).unwrap().folder.is_none());
    let web = studio_core::web::Web::new();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let files =
        manual_upload::package(&s.collection, &s.hosts, &s.library, &web, feed, true).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "artist.xml");
    assert!(files[0].source.is_none());
    assert!(files[0].bytes.is_some());
    let mut bytes = Vec::new();
    manual_upload::write_zip(&files, &mut bytes).unwrap();
    let zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(zip.len(), 1);
}

#[test]
fn identical_files_get_separate_pasted_addresses() {
    use studio_core::manual_upload;
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let host = add_manual_host(&mut s);
    let feed = pipeline::new_feed(
        &mut s.collection,
        s.hosts.get(host).unwrap(),
        host,
        "album.xml",
        "Album",
        "Artist",
        "music",
    )
    .unwrap();
    s.collection.set_feed_folder(feed, "album").unwrap();
    let mut ids = Vec::new();
    for name in ["first.mp3", "second.mp3"] {
        let source = s.dir.path().join(name);
        fs::write(&source, b"same music").unwrap();
        let imported = pipeline::import_into_library(
            &s.collection,
            &s.library,
            &s.hosts,
            feed,
            &source,
            name,
            "audio/mpeg",
            None,
        )
        .unwrap();
        ids.push(imported.library_file_id.0);
        pipeline::edit_draft(&s.collection, feed, move |model| {
            model.items.push(Entry::new(Item {
                title: Some(name.into()),
                enclosure: Some(Enclosure {
                    url: imported.planned.url,
                    length: Some("10".into()),
                    media_type: Some("audio/mpeg".into()),
                }),
                ..Item::default()
            }));
        })
        .unwrap();
    }
    assert_ne!(ids[0], ids[1]);
    server.set("/first", 200, b"same music".to_vec());
    server.set("/second", 200, b"same music".to_vec());
    let web = studio_core::web::Web::new();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let results = manual_upload::paste_addresses(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        &format!("{} {}", server.url("/first"), server.url("/second")),
    )
    .unwrap();
    assert_eq!(
        results.iter().map(|row| row.file_id).collect::<Vec<_>>(),
        vec![Some(ids[0]), Some(ids[1])]
    );
    let view = manual_upload::view(&s.collection, &s.hosts, &s.library, feed).unwrap();
    assert!(view.files_done);
    assert_eq!(
        view.rows[0].address.as_deref(),
        Some(server.url("/first").as_str())
    );
    assert_eq!(
        view.rows[1].address.as_deref(),
        Some(server.url("/second").as_str())
    );
}

#[test]
fn a_folder_upload_check_includes_copied_files_after_a_move() {
    use studio_core::manual_upload;
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let source = LocalFolder::new(
        s.dir.path().join("private"),
        Some("https://source.example".into()),
    );
    s.collection
        .set_connector_config(s.private, &source.config())
        .unwrap();
    s.hosts.insert(s.private, Box::new(source));
    let feed = new_album(&mut s, "album.xml");
    add_track(&mut s, feed, "album");
    write_new(&mut s, feed);
    start(&s, feed);
    let target = LocalFolder::new(s.dir.path().join("public"), Some(server.url("")));
    s.collection
        .set_connector_config(s.public, &target.config())
        .unwrap();
    s.hosts.insert(s.public, Box::new(target));
    pipeline::set_feed_host(&s.collection, &s.hosts, Some(&s.library), feed, s.public).unwrap();
    let file = s.collection.library_files(feed).unwrap().remove(0);
    let copied_path = "copied/Song.mp3";
    s.collection
        .add_draft_operation(
            feed,
            studio_core::collection::DraftOperationKind::Copy,
            Some(file.id),
            s.public,
            copied_path,
        )
        .unwrap();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    assert!(
        diff.operations
            .iter()
            .any(|operation| operation.kind == pipeline::OperationKind::Copy)
    );
    let files = manual_upload::folder_package(&s.collection, &s.hosts, &s.library, feed).unwrap();
    assert_eq!(files.len(), 1);
    write_new(&mut s, feed);
    manual_upload::record_folder_package(&s.collection, &s.hosts, feed, files).unwrap();
    let saved = manual_upload::saved_folder_package(&s.collection, feed).unwrap();
    assert_eq!(saved.len(), 2);
    for file in &saved {
        let bytes = fs::read(s.dir.path().join("public").join(&file.path)).unwrap();
        server.set(
            file.address
                .as_ref()
                .unwrap()
                .strip_prefix(&server.url(""))
                .unwrap(),
            200,
            bytes,
        );
    }
    let checks = manual_upload::check_package(&studio_core::web::Web::new(), &saved);
    assert!(checks.iter().all(|row| row.matches));
    for file in &saved {
        assert!(
            server.requests(
                file.address
                    .as_ref()
                    .unwrap()
                    .strip_prefix(&server.url(""))
                    .unwrap()
            ) > 0
        );
    }
}

#[test]
fn a_manual_file_list_keeps_the_last_pasted_address_check() {
    use studio_core::manual_upload::{self, RowStatus};
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut s = setup();
    let feed = new_named_manual_album(&mut s, &server.url(""));
    let address = add_track(&mut s, feed, "album");
    let web = studio_core::web::Web::new();
    let diff = pipeline::diff(&s.collection, &s.hosts, &s.library, feed).unwrap();
    let rows = manual_upload::start(
        &s.collection,
        &s.hosts,
        &s.library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let host = s.collection.feed(feed).unwrap().connector_id.unwrap();
    let path = address.strip_prefix(&server.url("")).unwrap();
    for (bytes, expected, state) in [
        (b"music!!".as_slice(), RowStatus::Checked, OnSite::Match),
        (
            b"different".as_slice(),
            RowStatus::Different,
            OnSite::NotAtAddress,
        ),
    ] {
        server.set(path, 200, bytes.to_vec());
        let result = manual_upload::paste(
            &s.collection,
            &s.hosts,
            &s.library,
            &web,
            feed,
            rows[0].file_id,
            &address,
        )
        .unwrap();
        assert_eq!(result.status, expected);
        let files = studio_core::host_layout::files(&s.collection, &s.hosts, host).unwrap();
        let file = files
            .values()
            .flatten()
            .find(|file| file.path.ends_with(&rows[0].path))
            .unwrap();
        assert_eq!(file.on_site, state);
    }
}
