//! Checks of the Inbox core (ADR 0356).

#[path = "common/catalog.rs"]
mod catalog_undo;

use catalog_undo::undo_last_catalog_step;
use musicindex_language::Language;
use serde_json::json;
use studio_core::address::AddressSource;
use studio_core::collection::{Collection, ConnectorId, FeedId, PublisherRole};
use studio_core::connector::{LocalFolder, Version};
use studio_core::feed::{Entry, Feed, Item, LiveItem, Publisher, RemoteItem};
use studio_core::guid::podcast_guid_for_url;
use studio_core::inbox::{self, Acceptance, LinkKind, Relation};
use studio_core::inventory::Hosts;
use studio_core::library::Library;
use studio_core::move_link::ScriptedReader;
use studio_core::musicindex::MusicIndex;
use studio_core::pipeline;
use studio_core::publisher::{self, MusicIndexRelease};
use studio_core::testing::TestServer;
use studio_core::web::Web;
use studio_core::xml::Document;

struct Setup {
    dir: tempfile::TempDir,
    collection: Collection,
    connector: LocalFolder,
    connector_id: ConnectorId,
    server: TestServer,
    index: MusicIndex,
    web: Web,
}

impl Setup {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let collection = Collection::open(&dir.path().join("collection.sqlite")).unwrap();
        let connector = LocalFolder::new(dir.path(), Some("https://music.example".into()));
        let connector_id = collection
            .add_connector("local", "Local", &connector.config(), None)
            .unwrap();
        let server = TestServer::start(Vec::new());
        let web = Web::new();
        let index = MusicIndex::new(web.clone(), &server.url(""));
        Self {
            dir,
            collection,
            connector,
            connector_id,
            server,
            index,
            web,
        }
    }

    fn feed(&mut self, path: &str, medium: &str) -> FeedId {
        let id = pipeline::new_feed(
            &mut self.collection,
            &self.connector,
            self.connector_id,
            path,
            path,
            "Artist",
            medium,
        )
        .unwrap();
        if medium == "publisher" {
            self.collection
                .set_publisher_roles(id, &[PublisherRole::Artist, PublisherRole::Label], true)
                .unwrap();
        }
        id
    }

    fn model(&self, id: FeedId) -> Feed {
        pipeline::draft_model(&self.collection, id).unwrap().0
    }

    fn guid(&self, id: FeedId) -> String {
        self.model(id).podcast_guid.unwrap()
    }

    fn problem(&self, id: FeedId, other: &str, path: &str, direction: &str) -> serde_json::Value {
        let page = self.model(id).medium.as_deref() == Some("publisher");
        json!({
            "kind":"waiting_link", "feed_guid":self.guid(id), "feed_url":null,
            "feed_title":"Own", "seen_at":1,
            "waiting_link": {
                "direction":direction, "feed_guid":other,
                "feed_url":self.server.url(path), "feed_title":"Other",
                "feed_medium":if page {"music"} else {"publisher"}, "track_guid":null, "rel":"artist"
            },
            "warning":null, "source_answer":null
        })
    }

    fn problem_page(&self, target: &str, rows: &[serde_json::Value], next: Option<&str>) {
        self.server.set(
            target,
            200,
            serde_json::to_vec(&json!({
                "data": rows, "pagination":{"cursor":next,"has_more":next.is_some()},
                "meta":{"api_version":"v1"}
            }))
            .unwrap(),
        );
    }

    fn candidate(&self, id: FeedId, other: &str, path: &str, rel: &str) {
        let page = self.model(id).medium.as_deref() == Some("publisher");
        let direction = if page {
            "music_to_publisher"
        } else {
            "publisher_to_music"
        };
        let mut row = self.problem(id, other, path, direction);
        row["waiting_link"]["rel"] = json!(rel);
        self.problem_page(
            &format!("/v1/feed-problems?guid={}", self.guid(id)),
            &[row],
            None,
        );
        self.hosted(id, other, path, rel, true);
    }

    fn add_side(&self, id: FeedId, other: &str, title: &str) {
        pipeline::edit_draft(&self.collection, id, |feed| {
            let item = Entry::new(RemoteItem {
                feed_guid: Some(other.into()),
                title: Some(title.into()),
                rel: Some("artist".into()),
                ..RemoteItem::default()
            });
            if feed.medium.as_deref() == Some("publisher") {
                feed.remote_items.push(item);
            } else {
                feed.publisher
                    .get_or_insert_with(Publisher::default)
                    .remote_items
                    .push(item);
            }
        })
        .unwrap();
    }

    fn hosted(&self, id: FeedId, other: &str, path: &str, rel: &str, present: bool) {
        let page = self.model(id).medium.as_deref() == Some("publisher");
        let link = if present {
            format!(
                "<podcast:remoteItem feedGuid=\"{}\" rel=\"{rel}\"/>",
                self.guid(id)
            )
        } else {
            String::new()
        };
        let side = if page {
            format!("<podcast:publisher>{link}</podcast:publisher>")
        } else {
            link
        };
        self.server.set(path, 200, format!("<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Other</title><podcast:guid>{other}</podcast:guid><podcast:medium>{}</podcast:medium>{side}</channel></rss>", if page {"music"} else {"publisher"}).into_bytes());
    }

    fn snapshot(&self) -> inbox::Snapshot {
        inbox::refresh(&self.collection, None, &self.index, &self.web).unwrap()
    }

    fn copy(&self, id: FeedId, guid: &str) {
        let address = self.server.url("/copy");
        self.collection
            .set_address(id, AddressSource::Read, Some(&address))
            .unwrap();
        self.hosted(id, guid, "/copy", "artist", false);
        self.hosted(id, guid, "/held", "artist", false);
        self.server.set(
            "/v1/feeds/by-url",
            200,
            serde_json::to_vec(&json!({
                "data": { "feed_guid": guid, "match": "copy", "matched_url": address }
            }))
            .unwrap(),
        );
        self.server.set(
            &format!("/v1/feeds/{guid}"),
            200,
            serde_json::to_vec(&json!({ "data": { "feed_url": self.server.url("/held") } }))
                .unwrap(),
        );
    }
}

const HELD_GUID: &str = "11111111-1111-4111-8111-111111111111";

#[test]
fn inbox_proves_a_held_guid_and_counts_it_with_waiting_links() {
    let mut s = Setup::new();
    let id = s.feed("release.xml", "music");
    s.candidate(id, "outside-page", "/outside-page", "artist");
    s.copy(id, HELD_GUID);
    let before = s.model(id);
    let result = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert_eq!(s.server.requests("/held"), 1);
    assert_eq!(result.to_confirm.len(), 1);
    assert_eq!(result.to_repair.len(), 1);
    assert_eq!(result.count, 2);
    let proof = &result.to_repair[0];
    assert_eq!(proof.feed.id, Some(id.0));
    assert_eq!(proof.feed.guid, HELD_GUID);
    assert_eq!(proof.feed.title, "Other");
    assert_eq!(
        proof.feed.url.as_deref(),
        Some(s.server.url("/copy").as_str())
    );
    assert_eq!(proof.held_address, s.server.url("/held"));
    assert_eq!(proof.held_host, "127.0.0.1");
    assert!(proof.checked_at > 0);
    assert_eq!(s.model(id), before);
}

#[test]
fn inbox_needs_the_same_guid_at_the_held_address() {
    let mut s = Setup::new();
    let id = s.feed("release.xml", "music");
    s.copy(id, HELD_GUID);
    s.server.set("/held", 404, Vec::new());
    assert!(s.snapshot().held_guids.is_empty());
    s.hosted(id, "different-guid", "/held", "artist", false);
    assert!(s.snapshot().held_guids.is_empty());
}

#[test]
fn inbox_excludes_a_redirect_or_move_tag_to_the_collection_feed() {
    let mut s = Setup::new();
    let id = s.feed("release.xml", "music");
    s.copy(id, HELD_GUID);
    let address = s.server.url("/copy");
    s.server.set("/held", 301, address.as_bytes().to_vec());
    assert!(s.snapshot().held_guids.is_empty());
    s.server.set("/held", 200, format!(
        "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"><channel><title>Other</title><podcast:guid>{HELD_GUID}</podcast:guid><itunes:new-feed-url>{address}</itunes:new-feed-url></channel></rss>"
    ).into_bytes());
    assert!(s.snapshot().held_guids.is_empty());
}

#[test]
fn inbox_excludes_a_held_address_in_the_collection() {
    let mut s = Setup::new();
    let id = s.feed("release.xml", "music");
    s.copy(id, HELD_GUID);
    s.collection
        .add_feed(Some(&s.server.url("/held")), None)
        .unwrap();
    assert!(s.snapshot().held_guids.is_empty());
}

#[test]
fn inbox_excludes_the_guid_of_the_collection_feed_address() {
    let mut s = Setup::new();
    let id = s.feed("release.xml", "music");
    s.copy(id, &podcast_guid_for_url(&s.server.url("/copy")));
    assert!(s.snapshot().held_guids.is_empty());
}

#[test]
fn inbox_keeps_and_shows_a_held_guid() {
    let mut s = Setup::new();
    let id = s.feed("release.xml", "music");
    s.copy(id, HELD_GUID);
    let set_kept = |keep| {
        inbox::keep_guid(
            &s.collection,
            &s.snapshot(),
            id,
            HELD_GUID,
            &s.server.url("/held"),
            keep,
        )
        .unwrap();
    };
    set_kept(true);
    let reopened = Collection::open(&s.dir.path().join("collection.sqlite")).unwrap();
    let kept = inbox::view(&reopened, None, &s.snapshot(), Language::En).unwrap();
    assert!(kept.to_repair.is_empty());
    assert_eq!(
        kept.not_shown_guids[0].cause.as_deref(),
        Some("You keep the GUID")
    );
    assert_eq!(kept.count, 0);
    set_kept(false);
    let shown = inbox::view(&reopened, None, &s.snapshot(), Language::En).unwrap();
    assert_eq!(shown.to_repair.len(), 1);
    assert!(shown.not_shown_guids.is_empty());
    assert_eq!(shown.count, 1);
}

#[test]
fn inbox_refresh_removes_the_row_when_the_hosted_guid_changes() {
    let mut s = Setup::new();
    let id = s.feed("release.xml", "music");
    s.copy(id, HELD_GUID);
    assert_eq!(s.snapshot().held_guids.len(), 1);
    s.hosted(id, "different-guid", "/copy", "artist", false);
    assert!(s.snapshot().held_guids.is_empty());
}

#[test]
fn inbox_keeps_waiting_links_when_the_guid_lookup_fails() {
    let mut s = Setup::new();
    let id = s.feed("release.xml", "music");
    s.candidate(id, "outside-page", "/outside-page", "artist");
    s.copy(id, HELD_GUID);
    for path in ["/v1/feeds/by-url", &format!("/v1/feeds/{HELD_GUID}")] {
        let first = s.snapshot();
        assert_eq!(first.held_guids.len(), 1);
        s.server.set(path, 503, Vec::new());
        let result = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
        assert_eq!(result.to_confirm.len(), 1);
        assert!(result.to_repair.is_empty());
        assert!(result.error.is_none());
        s.copy(id, HELD_GUID);
    }
}

#[test]
fn inbox_finds_both_kinds_from_outside() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    let release = s.feed("release.xml", "music");
    s.candidate(page, "outside-release", "/outside-release", "artist label");
    s.candidate(release, "outside-page", "/outside-page", "artist");
    let snapshot = s.snapshot();
    let french = inbox::view(&s.collection, None, &snapshot, Language::Fr).unwrap();
    assert_eq!(
        french.to_confirm[0].link.label, "Revendication",
        "musicindex ADR 0162 R-LANG-7 item 2: inbox::view makes the link words again in the language of the request."
    );
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(result.to_confirm.len(), 2);
    assert_eq!(result.to_confirm[0].key.kind, LinkKind::PageListsRelease);
    assert_eq!(
        result.to_confirm[0].roles,
        [PublisherRole::Artist, PublisherRole::Label]
    );
    assert_eq!(
        result.to_confirm[0].summary, "Album",
        "musicindex ADR 0080 R-WORD-1. Use the zero track count in inbox::view."
    );
    assert_eq!(result.to_confirm[0].link.row_text, "Artist · Label · claim");
    assert_eq!(result.to_confirm[1].summary, "Page");
    assert_eq!(result.to_confirm[1].link.row_text, "Artist · claim");
    // ADR 0333 item 7: a waiting link is a claim, with the words of the
    // shared library.
    assert_eq!(result.to_confirm[1].link.label, "Claim");
    assert_eq!(result.to_confirm[1].link.state_text, "claim");
    for link in &result.to_confirm {
        let (writer, other, verb) = match link.key.kind {
            LinkKind::PageListsRelease => (&link.page.title, &link.release.title, "lists"),
            LinkKind::ReleaseNamesPage => (&link.release.title, &link.page.title, "names"),
            LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease => {
                panic!("the collection has no person feed")
            }
        };
        assert!(
            link.your_side
                .starts_with(&format!("{writer} {verb} {other}")),
            "{}",
            link.your_side
        );
    }
    assert!(
        result.to_confirm[0]
            .your_side
            .ends_with(" as artist, label.")
    );
    assert_eq!(result.to_confirm[1].key.kind, LinkKind::ReleaseNamesPage);
    assert!(result.checked_at.is_some());
}

#[test]
fn inbox_candidate_uses_public_tracks_and_kept_kind() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    let release = s.feed("release.xml", "music");
    for (count, kept, expected) in [
        (1, None, "Single"),
        (3, None, "Album"),
        (1, Some("ep"), "EP"),
    ] {
        s.collection.set_release_kind(release, kept).unwrap();
        // The view shows a release of the collection only when the release
        // names the page. A release outside has only its public track count.
        let guid = if kept.is_some() {
            let page_guid = s.guid(page);
            pipeline::edit_draft(&s.collection, release, |feed| {
                feed.publisher = Some(Publisher {
                    remote_items: vec![Entry::new(RemoteItem {
                        feed_guid: Some(page_guid),
                        ..RemoteItem::default()
                    })],
                });
            })
            .unwrap();
            s.guid(release)
        } else {
            "outside".to_owned()
        };
        s.candidate(page, &guid, "/other", "artist");
        let page_guid = s.guid(page);
        let items = "<item><title>Track</title></item>".repeat(count);
        let xml = format!(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Other</title><podcast:guid>{guid}</podcast:guid><podcast:medium>music</podcast:medium><podcast:publisher><podcast:remoteItem feedGuid=\"{page_guid}\" rel=\"artist\"/></podcast:publisher>{items}</channel></rss>"
        );
        s.server.set("/other", 200, xml.into_bytes());
        let snapshot = s.snapshot();
        assert_eq!(
            inbox::view(&s.collection, None, &snapshot, Language::En)
                .unwrap()
                .to_confirm
                .first()
                .map(|link| link.summary.as_str()),
            Some(expected),
            "musicindex ADR 0080 R-WORD-1. Use the public count and the kept kind in inbox::view."
        );
    }
}

#[test]
fn inbox_reads_the_copy_at_the_address_of_an_inside_link() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    let release = s.feed("release.xml", "music");
    s.add_side(release, &s.guid(page), "Page");
    let copy = s.feed("copy.xml", "music");
    let (page_guid, guid) = (s.guid(page), s.guid(release));
    s.add_side(copy, &page_guid, "Page");
    pipeline::edit_draft(&s.collection, copy, |feed| {
        feed.podcast_guid = Some(guid.clone());
        feed.items.push(Entry::new(Item::default()));
    })
    .unwrap();
    s.collection
        .set_address(copy, AddressSource::Read, Some(&s.server.url("/inside")))
        .unwrap();
    s.collection.set_release_kind(release, Some("ep")).unwrap();
    s.candidate(page, &guid, "/inside", "artist");
    let snapshot = s.snapshot();
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(result.to_confirm.len(), 1);
    let link = &result.to_confirm[0];
    assert_eq!(
        (link.release.id, link.summary.as_str()),
        (Some(copy.0), "Single"),
        "ADR 0356 item 8. Select the feed at the address of the link first in inbox::view."
    );
}

/// ADR 0356 item 2: a link between two feeds of the collection is a waiting
/// link while one side is missing and Studio has no pending change of it.
#[test]
fn inbox_shows_an_inside_half_link_with_no_pending_change() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    let release = s.feed("release.xml", "music");
    s.add_side(release, &s.guid(page), "Page");
    s.candidate(page, &s.guid(release), "/inside", "artist");
    let snapshot = s.snapshot();
    assert_eq!(s.server.requests("/inside"), 1);
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(result.to_confirm.len(), 1);
    let link = &result.to_confirm[0];
    assert_eq!(link.key.kind, LinkKind::PageListsRelease);
    assert_eq!(link.relation, Relation::Own);
    assert_eq!(link.facts, Vec::<String>::new());
    assert_eq!(link.release.id, Some(release.0));
    assert_eq!(link.release.guid, s.guid(release));
    assert!(link.can_accept);
    assert!(link.cause.is_none());

    // The row shows a kind that the user keeps after the last read.
    let summary = |kind: Option<&str>| {
        s.collection.set_release_kind(release, kind).unwrap();
        let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
        result.to_confirm[0].summary.clone()
    };
    let fix = "musicindex ADR 0080 R-WORD-1. Read the kept kind again in inbox::view.";
    assert_eq!(summary(Some("ep")), "EP", "{fix}");
    assert_eq!(summary(None), "Album", "{fix}");

    // A pending change removes the side of the release: no row.
    let saved = s.collection.draft(release).unwrap().unwrap();
    pipeline::edit_draft(&s.collection, release, |feed| {
        feed.publisher.as_mut().unwrap().remote_items.clear();
    })
    .unwrap();
    assert!(
        inbox::view(&s.collection, None, &snapshot, Language::En)
            .unwrap()
            .to_confirm
            .is_empty()
    );
    s.collection.save_draft(release, &saved).unwrap();
    assert_eq!(
        inbox::view(&s.collection, None, &snapshot, Language::En)
            .unwrap()
            .to_confirm
            .len(),
        1
    );

    // A pending change writes the side of the page: no row.
    s.add_side(page, &s.guid(release), "Release");
    assert!(
        inbox::view(&s.collection, None, &snapshot, Language::En)
            .unwrap()
            .to_confirm
            .is_empty()
    );
}

#[test]
fn inbox_accepts_an_inside_half_link_into_the_own_draft() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    let release = s.feed("release.xml", "music");
    s.add_side(page, &s.guid(release), "Release");
    s.candidate(release, &s.guid(page), "/inside", "artist");
    let before = [s.model(page), s.model(release)];
    let snapshot = s.snapshot();
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(result.to_confirm.len(), 1);
    assert_eq!(result.to_confirm[0].key.kind, LinkKind::ReleaseNamesPage);
    assert_eq!(result.to_confirm[0].page.id, Some(page.0));
    let choice = Acceptance {
        key: result.to_confirm[0].key.clone(),
        roles: vec![PublisherRole::Artist],
    };
    assert_eq!(
        inbox::accept(&s.collection, None, &snapshot, &s.web, &[choice]).unwrap(),
        [release]
    );
    let side = s.model(release).publisher.unwrap().remote_items;
    assert_eq!(side.len(), 1);
    assert_eq!(side[0].feed_guid, Some(s.guid(page)));
    assert_eq!(side[0].rel.as_deref(), Some("artist"));
    assert_eq!(s.model(page).remote_items, before[0].remote_items);
    for (index, id) in [page, release].into_iter().enumerate() {
        assert_eq!(s.model(id).values, before[index].values);
    }
    assert!(
        inbox::view(&s.collection, None, &snapshot, Language::En)
            .unwrap()
            .to_confirm
            .is_empty()
    );
}

#[test]
fn accept_writes_no_title_for_a_feed_with_no_title() {
    for (medium, title) in [("music", "<title></title>"), ("publisher", "")] {
        let mut s = Setup::new();
        let id = s.feed("own.xml", medium);
        s.candidate(id, "outside", "/outside", "artist");
        let mut row = s.problem(
            id,
            "outside",
            "/outside",
            if medium == "publisher" {
                "music_to_publisher"
            } else {
                "publisher_to_music"
            },
        );
        row["waiting_link"]["feed_title"] = serde_json::Value::Null;
        let guid = s.guid(id);
        s.problem_page(&format!("/v1/feed-problems?guid={guid}"), &[row], None);
        let link = format!("<podcast:remoteItem feedGuid=\"{guid}\" rel=\"artist\"/>");
        let (other_medium, side) = if medium == "publisher" {
            (
                "music",
                format!("<podcast:publisher>{link}</podcast:publisher>"),
            )
        } else {
            ("publisher", link)
        };
        s.server.set("/outside", 200, format!("<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel>{title}<podcast:guid>outside</podcast:guid><podcast:medium>{other_medium}</podcast:medium>{side}</channel></rss>").into_bytes());
        let snapshot = s.snapshot();
        let shown = view(&s).to_confirm.remove(0);
        assert!(
            shown.sentence.contains("Untitled feed"),
            "{}",
            shown.sentence
        );
        let choice = Acceptance {
            key: shown.key,
            roles: vec![PublisherRole::Artist],
        };
        inbox::accept(&s.collection, None, &snapshot, &s.web, &[choice]).unwrap();
        let model = s.model(id);
        let written = if medium == "publisher" {
            &model.remote_items
        } else {
            &model.publisher.as_ref().unwrap().remote_items
        };
        assert_eq!(written[0].feed_guid.as_deref(), Some("outside"));
        assert_eq!(
            written[0].title, None,
            "The word for a feed with no title must not go into a feed."
        );
    }
}

#[test]
fn inbox_hides_a_link_missing_from_the_hosted_feed() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    s.candidate(page, "outside", "/outside", "artist");
    let verified = s.snapshot();
    inbox::decline(&s.collection, &verified.links[0].key, true).unwrap();
    s.hosted(page, "outside", "/outside", "artist", false);
    let snapshot = s.snapshot();
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert!(result.to_confirm.is_empty());
    assert!(result.not_shown.is_empty());
    assert_eq!(snapshot.unconfirmed.len(), 1);
    let record = &snapshot.unconfirmed[0];
    assert_eq!(record.key, verified.links[0].key);
    assert_eq!(
        record.other_url.as_deref(),
        Some(s.server.url("/outside").as_str())
    );
    assert_eq!(record.cause, "The public feed does not have this link.");
    let json = serde_json::to_value(result).unwrap();
    assert!(json.get("unconfirmed").is_none());
    assert!(!json.to_string().contains(record.cause));
    // The stored decline stays. The row comes back with the link.
    s.hosted(page, "outside", "/outside", "artist", true);
    let again = s.snapshot();
    assert!(again.unconfirmed.is_empty());
    let result = inbox::view(&s.collection, None, &again, Language::En).unwrap();
    assert!(result.to_confirm.is_empty());
    assert_eq!(result.not_shown[0].cause.as_deref(), Some("Declined"));
}

#[test]
fn inbox_reads_a_page_whose_index_medium_has_a_capital_letter() {
    let mut s = Setup::new();
    let release = s.feed("release.xml", "music");
    let mut row = s.problem(release, "outside", "/outside", "publisher_to_music");
    row["waiting_link"]["feed_medium"] = json!("Publisher");
    s.problem_page(
        &format!("/v1/feed-problems?guid={}", s.guid(release)),
        &[row],
        None,
    );
    s.hosted(release, "outside", "/outside", "artist", true);

    let snapshot = s.snapshot();
    assert!(snapshot.unconfirmed.is_empty());
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(result.to_confirm.len(), 1);
}

#[test]
fn inbox_log_address_has_no_credentials_and_no_query() {
    let mut s = Setup::new();
    let release = s.feed("release.xml", "music");
    let address =
        s.server
            .url("/outside?token=secret#part")
            .replacen("http://", "http://name:password@", 1);
    let mut row = s.problem(release, "outside", "/outside", "publisher_to_music");
    row["waiting_link"]["feed_url"] = json!(address);
    s.problem_page(
        &format!("/v1/feed-problems?guid={}", s.guid(release)),
        &[row],
        None,
    );

    let snapshot = s.snapshot();
    assert!(snapshot.links.is_empty());
    assert_eq!(
        snapshot.unconfirmed[0].other_url.as_deref(),
        Some(s.server.url("/outside").as_str())
    );
}

#[test]
fn inbox_skips_an_indexed_playlist_that_claims_a_release() {
    let mut s = Setup::new();
    let release = s.feed("release.xml", "music");
    let mut row = s.problem(release, "outside", "/outside", "publisher_to_music");
    row["waiting_link"]["feed_medium"] = json!("musicL");
    s.problem_page(
        &format!("/v1/feed-problems?guid={}", s.guid(release)),
        &[row],
        None,
    );
    s.hosted(release, "outside", "/outside", "artist", true);

    let snapshot = s.snapshot();
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert!(result.to_confirm.is_empty());
    assert!(result.not_shown.is_empty());
    assert!(snapshot.unconfirmed.is_empty());
    assert_eq!(s.server.requests("/outside"), 0);
}

#[test]
fn inbox_names_the_page_that_has_the_release_role() {
    let mut s = Setup::new();
    let release = s.feed("release.xml", "music");
    pipeline::edit_draft(&s.collection, release, |feed| {
        feed.publisher = Some(Publisher {
            remote_items: vec![Entry::new(RemoteItem {
                feed_guid: Some("existing".into()),
                title: Some("Existing Artist".into()),
                rel: Some("artist".into()),
                ..RemoteItem::default()
            })],
        });
    })
    .unwrap();
    s.candidate(release, "outside", "/outside", "artist");
    let snapshot = s.snapshot();
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert!(!result.to_confirm[0].can_accept);
    assert!(
        result.to_confirm[0]
            .blocked_by
            .as_ref()
            .unwrap()
            .contains("Existing Artist")
    );
    let before = s.collection.draft(release).unwrap();
    assert!(
        inbox::accept(
            &s.collection,
            None,
            &snapshot,
            &s.web,
            &[Acceptance {
                key: result.to_confirm[0].key.clone(),
                roles: vec![PublisherRole::Artist]
            }]
        )
        .is_err()
    );
    assert_eq!(s.collection.draft(release).unwrap(), before);
}

#[test]
fn inbox_accepts_only_selected_roles_and_preserves_value_blocks() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    let release = s.feed("release.xml", "music");
    for id in [page, release] {
        let mut draft = s.collection.draft(id).unwrap().unwrap();
        let xml = String::from_utf8(draft.draft_xml).unwrap().replace("</channel>", "<podcast:value type=\"lightning\" method=\"keysend\"><podcast:valueRecipient name=\"Paid\" address=\"abc\" type=\"node\" split=\"100\"/></podcast:value></channel>");
        draft.draft_xml = xml.into_bytes();
        s.collection.save_draft(id, &draft).unwrap();
    }
    let before = [s.model(page), s.model(release)];
    s.candidate(page, "outside-release", "/outside-release", "artist label");
    s.candidate(release, "outside-page", "/outside-page", "artist label");
    let snapshot = s.snapshot();
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    let choices = result
        .to_confirm
        .iter()
        .map(|link| Acceptance {
            key: link.key.clone(),
            roles: vec![PublisherRole::Label],
        })
        .collect::<Vec<_>>();
    assert_eq!(
        inbox::accept(&s.collection, None, &snapshot, &s.web, &choices).unwrap(),
        [page, release]
    );
    assert_eq!(s.model(page).remote_items[0].rel.as_deref(), Some("label"));
    assert_eq!(
        s.model(release).publisher.unwrap().remote_items[0]
            .rel
            .as_deref(),
        Some("label")
    );
    for (index, id) in [page, release].into_iter().enumerate() {
        assert_eq!(s.model(id).values, before[index].values);
        assert!(
            !s.dir
                .path()
                .join(if id == page {
                    "page.xml"
                } else {
                    "release.xml"
                })
                .exists()
        );
    }
    assert!(
        inbox::view(&s.collection, None, &snapshot, Language::En)
            .unwrap()
            .to_confirm
            .is_empty()
    );
}

#[test]
fn inbox_accept_rejects_stale_proof_and_unoffered_roles() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    s.candidate(page, "outside", "/outside", "artist");
    let snapshot = s.snapshot();
    let key = snapshot.links[0].key.clone();
    let before = s.collection.draft(page).unwrap();
    assert!(
        inbox::accept(
            &s.collection,
            None,
            &snapshot,
            &s.web,
            &[Acceptance {
                key: key.clone(),
                roles: vec![PublisherRole::Label]
            }]
        )
        .is_err()
    );
    s.hosted(page, "outside", "/outside", "artist", false);
    assert!(
        inbox::accept(
            &s.collection,
            None,
            &snapshot,
            &s.web,
            &[Acceptance {
                key,
                roles: vec![PublisherRole::Artist]
            }]
        )
        .is_err()
    );
    assert_eq!(s.collection.draft(page).unwrap(), before);
}

#[test]
fn inbox_hosted_reads_use_the_public_network_guard() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    s.candidate(page, "outside", "/outside", "artist");
    let snapshot = inbox::refresh(
        &s.collection,
        None,
        &s.index,
        &Web::with_policy(&studio_core::net::NetPolicy::public()),
    )
    .unwrap();
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert!(result.to_confirm.is_empty());
    assert!(result.not_shown.is_empty());
    assert_eq!(snapshot.unconfirmed.len(), 1);
    assert_eq!(
        snapshot.unconfirmed[0].cause,
        "Studio could not read the public feed."
    );
    assert_eq!(s.server.requests("/outside"), 0);
}

#[test]
fn inbox_accept_rolls_back_a_batch_when_a_later_link_fails() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    let release = s.feed("release.xml", "music");
    s.candidate(page, "outside-release", "/outside-release", "artist");
    s.candidate(release, "outside-page", "/outside-page", "label");
    let snapshot = s.snapshot();
    let choices = snapshot
        .links
        .iter()
        .map(|link| Acceptance {
            key: link.key.clone(),
            roles: link.roles.clone(),
        })
        .collect::<Vec<_>>();
    s.collection.delete_draft(release).unwrap();
    let before = s.collection.draft(page).unwrap();
    assert!(inbox::accept(&s.collection, None, &snapshot, &s.web, &choices).is_err());
    assert_eq!(s.collection.draft(page).unwrap(), before);
}

#[test]
fn inbox_accept_can_clear_all_roles_and_hides_an_old_guid() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    s.candidate(page, "outside", "/outside", "artist label");
    let snapshot = s.snapshot();
    let choices = [Acceptance {
        key: snapshot.links[0].key.clone(),
        roles: Vec::new(),
    }];
    assert_eq!(
        inbox::accept(&s.collection, None, &snapshot, &s.web, &choices).unwrap(),
        [page]
    );
    assert_eq!(s.model(page).remote_items[0].rel, None);
    pipeline::edit_draft(&s.collection, page, |feed| {
        feed.remote_items.clear();
        feed.podcast_guid = Some("changed-guid".into());
    })
    .unwrap();
    assert!(
        inbox::view(&s.collection, None, &snapshot, Language::En)
            .unwrap()
            .to_confirm
            .is_empty()
    );
}

#[test]
fn inbox_reads_all_problem_pages_and_ignores_other_rows() {
    let mut s = Setup::new();
    let page = s.feed("page.xml", "publisher");
    let target = format!("/v1/feed-problems?guid={}", s.guid(page));
    let valid = s.problem(page, "outside", "/outside", "music_to_publisher");
    let mut track = valid.clone();
    track["waiting_link"]["track_guid"] = json!("track-guid");
    let mut missing_track = valid.clone();
    missing_track["waiting_link"]
        .as_object_mut()
        .unwrap()
        .remove("track_guid");
    let mut unknown_kind = valid.clone();
    unknown_kind["kind"] = json!("future_problem");
    let mut null_link = valid.clone();
    null_link["waiting_link"] = json!(null);
    s.problem_page(
        &target,
        &[
            json!({"kind":"non_web_url","waiting_link":null,"warning":{"text":"Stored warning"}}),
            unknown_kind,
            null_link,
            track,
            missing_track,
            s.problem(page, "unknown", "/unknown", "future_direction"),
            s.problem(page, "wrong", "/wrong", "publisher_to_music"),
        ],
        Some("next page&2"),
    );
    // Stophammer ADR 0129: a page can be empty while `has_more` is true.
    s.problem_page(&format!("{target}&cursor=next%20page%262"), &[], Some("p3"));
    s.problem_page(&format!("{target}&cursor=p3"), &[valid], None);
    s.hosted(page, "outside", "/outside", "label", true);
    let result = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert_eq!(result.to_confirm.len(), 1);
    assert_eq!(result.to_confirm[0].roles, [PublisherRole::Label]);
    assert_eq!(s.server.requests("/v1/feed-problems"), 3);
    assert_eq!(s.server.requests("/unknown"), 0);
    assert_eq!(s.server.requests("/wrong"), 0);
}

#[test]
fn inbox_checks_directions_for_pages_albums_and_playlists() {
    for medium in ["publisher", "music", "musicL", "podcast"] {
        for direction in [
            "music_to_publisher",
            "publisher_to_music",
            "publisher_to_playlist",
        ] {
            let mut s = Setup::new();
            let id = s.feed("feed.xml", medium);
            let row = s.problem(id, "outside", "/outside", direction);
            s.problem_page(
                &format!("/v1/feed-problems?guid={}", s.guid(id)),
                &[row],
                None,
            );
            s.hosted(id, "outside", "/outside", "artist", true);
            let result = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
            let expected = match medium {
                "publisher" => direction == "music_to_publisher",
                "music" | "musicL" => direction != "music_to_publisher",
                _ => false,
            };
            assert_eq!(result.to_confirm.len(), usize::from(expected));
            assert_eq!(s.server.requests("/outside"), usize::from(expected));
        }
    }
}

#[test]
fn inbox_unknown_feed_is_empty_and_bad_pagination_is_an_error() {
    let s = Setup::new();
    assert!(s.index.waiting_links("unknown").unwrap().is_empty());
    s.problem_page("/v1/feed-problems?guid=repeat", &[], Some("same"));
    s.problem_page(
        "/v1/feed-problems?guid=repeat&cursor=same",
        &[],
        Some("same"),
    );
    assert!(s.index.waiting_links("repeat").is_err());
    s.server.set(
        "/v1/feed-problems?guid=missing-cursor",
        200,
        br#"{"data":[],"pagination":{"cursor":null,"has_more":true}}"#.to_vec(),
    );
    assert!(s.index.waiting_links("missing-cursor").is_err());
    s.problem_page("/v1/feed-problems?guid=failed-page", &[], Some("next"));
    s.server.set(
        "/v1/feed-problems?guid=failed-page&cursor=next",
        503,
        b"Unavailable".to_vec(),
    );
    assert!(s.index.waiting_links("failed-page").is_err());
}

#[test]
fn inbox_uses_the_written_file_instead_of_an_old_snapshot() {
    for medium in ["publisher", "music"] {
        for current_has_link in [false, true] {
            let mut s = Setup::new();
            let id = s.feed("feed.xml", medium);
            s.candidate(id, "outside", "/outside", "artist");
            let empty = s.collection.draft(id).unwrap().unwrap().draft_xml;
            s.add_side(id, "outside", "Other");
            let linked = s.collection.draft(id).unwrap().unwrap().draft_xml;
            let (current, old) = if current_has_link {
                (&linked, &empty)
            } else {
                (&empty, &linked)
            };
            s.collection
                .add_snapshot(id, &Version::new("old"), old)
                .unwrap();
            s.collection.record_feed_write(id, 1, None).unwrap();
            s.collection.record_written_xml(id, current).unwrap();
            s.collection.delete_draft(id).unwrap();
            let snapshot = s.snapshot();
            let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
            assert_eq!(result.to_confirm.len(), usize::from(!current_has_link));
            assert_eq!(snapshot.links.len(), 1);
        }
    }
}

#[test]
fn inbox_checks_release_roles_in_the_written_file() {
    let mut s = Setup::new();
    let id = s.feed("release.xml", "music");
    s.candidate(id, "outside", "/outside", "artist");
    let old = s.collection.draft(id).unwrap().unwrap().draft_xml;
    s.collection
        .add_snapshot(id, &Version::new("old"), &old)
        .unwrap();
    s.add_side(id, "existing", "Written Artist");
    let current = s.collection.draft(id).unwrap().unwrap().draft_xml;
    s.collection.record_feed_write(id, 1, None).unwrap();
    s.collection.record_written_xml(id, &current).unwrap();
    s.collection.delete_draft(id).unwrap();
    let result = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert_eq!(result.to_confirm.len(), 1);
    assert!(!result.to_confirm[0].can_accept);
    assert!(
        result.to_confirm[0]
            .blocked_by
            .as_ref()
            .unwrap()
            .contains("Written Artist")
    );
}

#[test]
fn inbox_uses_the_hosted_copy_of_an_imported_feed() {
    for medium in ["publisher", "music"] {
        let mut s = Setup::new();
        let id = s.feed("feed.xml", medium);
        s.candidate(id, "outside", "/outside", "artist");
        let library = Library::open(s.dir.path().join("library")).unwrap();
        let folder = library.create_folder("", "imported").unwrap();
        s.collection.set_feed_folder(id, &folder).unwrap();
        s.add_side(
            id,
            if medium == "publisher" {
                "outside"
            } else {
                "existing"
            },
            "Hosted Artist",
        );
        let bytes = s.collection.draft(id).unwrap().unwrap().draft_xml;
        library.write_feed_xml(&folder, "feed.xml", &bytes).unwrap();
        s.collection.delete_draft(id).unwrap();
        assert!(s.collection.written_xml(id).unwrap().is_none());
        assert_eq!(s.collection.snapshots(id).unwrap().len(), 0);
        let snapshot = inbox::refresh(&s.collection, Some(&library), &s.index, &s.web).unwrap();
        let result = inbox::view(&s.collection, Some(&library), &snapshot, Language::En).unwrap();
        if medium == "publisher" {
            assert!(result.to_confirm.is_empty());
        } else {
            assert_eq!(result.to_confirm.len(), 1);
            assert!(!result.to_confirm[0].can_accept);
            assert!(
                result.to_confirm[0]
                    .blocked_by
                    .as_ref()
                    .unwrap()
                    .contains("Hosted Artist")
            );
        }
    }
}

#[test]
fn inbox_accept_keeps_track_references_separate_from_feed_links() {
    for keep_track in [true, false] {
        let mut s = Setup::new();
        let page = s.feed("page.xml", "publisher");
        s.candidate(page, "outside", "/outside", "artist label");
        let track = RemoteItem {
            feed_guid: Some("outside".into()),
            item_guid: Some("track-guid".into()),
            rel: Some("artist".into()),
            title: Some("Track title".into()),
            medium: Some("music".into()),
            ..RemoteItem::default()
        };
        pipeline::edit_draft(&s.collection, page, |feed| {
            feed.remote_items.push(Entry::new(track.clone()));
        })
        .unwrap();
        let mut draft = s.collection.draft(page).unwrap().unwrap();
        draft.base_xml = draft.draft_xml.clone();
        s.collection.save_draft(page, &draft).unwrap();
        if !keep_track {
            pipeline::edit_draft(&s.collection, page, |feed| feed.remote_items.clear()).unwrap();
        }
        let snapshot = s.snapshot();
        assert_eq!(
            inbox::accept(
                &s.collection,
                None,
                &snapshot,
                &s.web,
                &[Acceptance {
                    key: snapshot.links[0].key.clone(),
                    roles: vec![PublisherRole::Label]
                }]
            )
            .unwrap(),
            [page]
        );
        let model = s.model(page);
        let tracks = model
            .remote_items
            .iter()
            .filter(|item| item.item_guid.is_some())
            .collect::<Vec<_>>();
        assert_eq!(tracks.len(), usize::from(keep_track));
        if keep_track {
            assert_eq!(tracks[0].value, track);
        }
        let links = model
            .remote_items
            .iter()
            .filter(|item| item.item_guid.is_none())
            .collect::<Vec<_>>();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].feed_guid.as_deref(), Some("outside"));
        assert_eq!(links[0].rel.as_deref(), Some("label"));
        assert!(
            inbox::view(&s.collection, None, &snapshot, Language::En)
                .unwrap()
                .to_confirm
                .is_empty()
        );
    }
}

impl Setup {
    fn outgoing(&mut self, medium: &str) -> FeedId {
        let id = self.feed("written.xml", medium);
        self.add_side(id, "outside", "Other");
        pipeline::edit_draft(&self.collection, id, |feed| {
            let items = if medium == "publisher" {
                &mut feed.remote_items
            } else {
                &mut feed.publisher.as_mut().unwrap().remote_items
            };
            items[0].value.feed_url = Some(self.server.url("/outside"));
            items[0].value.medium = Some(
                if medium == "publisher" {
                    "music"
                } else {
                    "publisher"
                }
                .into(),
            );
        })
        .unwrap();
        let xml = self.collection.draft(id).unwrap().unwrap().draft_xml;
        self.collection.record_feed_write(id, 1, None).unwrap();
        self.collection.record_written_xml(id, &xml).unwrap();
        let direction = if medium == "publisher" {
            "publisher_to_music"
        } else {
            "music_to_publisher"
        };
        let mut row = self.problem(id, &self.guid(id), "/own", direction);
        row["feed_guid"] = json!("outside");
        self.problem_page("/v1/feed-problems?guid=outside", &[row], None);
        self.hosted(id, "outside", "/outside", "artist", false);
        id
    }
}

#[test]
fn outgoing_reads_written_sides_and_excludes_collection_feeds() {
    for medium in ["publisher", "music", "musicL"] {
        let mut s = Setup::new();
        let id = s.outgoing(medium);
        pipeline::edit_draft(&s.collection, id, |feed| {
            feed.remote_items.clear();
            feed.publisher = None;
        })
        .unwrap();
        let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
        assert_eq!(view.waiting_for_them.len(), 1);
        let link = &view.waiting_for_them[0];
        assert_eq!(
            link.key.kind,
            if medium == "publisher" {
                LinkKind::ReleaseNamesPage
            } else {
                LinkKind::PageListsRelease
            }
        );
        assert_eq!(link.roles, [PublisherRole::Artist]);
        let words = link.link.as_ref().expect("the claim words");
        assert_eq!(words.label, "Claim");
        assert_eq!(words.row_text, "Artist · claim");
        assert!(link.sentence.contains(if medium == "publisher" {
            " lists "
        } else {
            " names "
        }));
        assert_eq!(s.server.requests("/v1/feed-problems"), 2);
        let other = s.feed(
            "other.xml",
            if medium == "publisher" {
                "music"
            } else {
                "publisher"
            },
        );
        pipeline::edit_draft(&s.collection, other, |feed| {
            feed.podcast_guid = Some("outside".into());
        })
        .unwrap();
        let model = s.model(other);
        s.collection
            .record_state(other, &model, &Version::new("written"))
            .unwrap();
        let xml = s.collection.draft(other).unwrap().unwrap().draft_xml;
        s.collection.record_written_xml(other, &xml).unwrap();
        let snapshot = s.snapshot();
        let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
        assert!(view.waiting_for_them.is_empty());
    }
}

#[test]
fn a_french_view_changes_no_stored_outgoing_row() {
    let mut s = Setup::new();
    s.outgoing("music");
    let snapshot = s.snapshot();
    let stored = || -> String {
        rusqlite::Connection::open(s.dir.path().join("collection.sqlite"))
            .unwrap()
            .query_row("SELECT payload FROM outgoing_links", [], |row| row.get(0))
            .unwrap()
    };
    let before = stored();
    assert!(before.contains("\"summary\":\"Page\""), "{before}");
    let view = inbox::view(&s.collection, None, &snapshot, Language::Fr).unwrap();
    let words = view.waiting_for_them[0]
        .link
        .as_ref()
        .expect("the claim words");
    assert_eq!(words.label, "Revendication");
    assert_eq!(
        stored(),
        before,
        "musicindex ADR 0162: the language of a request changes no stored value. \
         Write nothing to outgoing_links in inbox::view."
    );
    let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    let words = view.waiting_for_them[0]
        .link
        .as_ref()
        .expect("the claim words");
    assert_eq!(words.label, "Claim");
}

#[test]
fn inbox_outgoing_kind_uses_only_collection_data() {
    let mut s = Setup::new();
    s.outgoing("publisher");
    let snapshot = s.snapshot();
    let fix = "musicindex ADR 0080 R-WORD-1. Use only the collection data for the outgoing type.";
    let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(view.waiting_for_them[0].summary, "", "{fix}");

    let release = s.feed("other.xml", "music");
    pipeline::edit_draft(&s.collection, release, |feed| {
        feed.podcast_guid = Some("outside".into());
        feed.items.push(Entry::new(Item::default()));
    })
    .unwrap();
    let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(view.waiting_for_them[0].summary, "Single", "{fix}");
    s.collection.set_release_kind(release, Some("ep")).unwrap();
    let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(view.waiting_for_them[0].summary, "EP", "{fix}");

    // A second copy at the address of the link gives its own kind and tracks.
    let copy = s.feed("copy.xml", "music");
    pipeline::edit_draft(&s.collection, copy, |feed| {
        feed.podcast_guid = Some("outside".into());
        feed.items.push(Entry::new(Item::default()));
        feed.items.push(Entry::new(Item::default()));
    })
    .unwrap();
    s.collection
        .set_address(copy, AddressSource::Read, Some(&s.server.url("/outside")))
        .unwrap();
    let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(view.waiting_for_them[0].summary, "Album", "{fix}");
}

#[test]
fn inbox_outgoing_link_with_no_medium_has_no_type() {
    let mut s = Setup::new();
    let page = s.outgoing("publisher");
    let xml = String::from_utf8(s.collection.draft(page).unwrap().unwrap().draft_xml).unwrap();
    assert_eq!(xml.matches(" medium=\"music\"").count(), 1, "{xml}");
    s.collection
        .record_written_xml(page, xml.replace(" medium=\"music\"", "").as_bytes())
        .unwrap();
    let snapshot = s.snapshot();
    let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(
        view.waiting_for_them[0].summary, "",
        "musicindex ADR 0080 R-WORD-1 item 7. Give no word for an unknown medium in kind_word."
    );
}

#[test]
fn a_french_view_has_the_shared_words_in_english_sentences() {
    let mut s = Setup::new();
    let release = s.feed("release.xml", "music");
    claim_with_facts(&s, release, "");
    let snapshot = s.snapshot();
    let view = inbox::view(&s.collection, None, &snapshot, Language::Fr).unwrap();
    let link = &view.to_confirm[0];
    assert_eq!(link.link.label, "Revendication");
    assert!(
        link.accept_text.starts_with(
            "Middle Season lists this release, and apps show Middle Season as its artiste."
        ),
        "musicindex ADR 0162 R-LANG-4: the role word comes from the shared crate, and a message \
         with no French text stays English. Got: {}",
        link.accept_text
    );
    assert_eq!(link.proof, "Its hosted file lists your release.");

    let mut s = Setup::new();
    s.outgoing("music");
    let snapshot = s.snapshot();
    let view = inbox::view(&s.collection, None, &snapshot, Language::Fr).unwrap();
    let sentence = &view.waiting_for_them[0].sentence;
    assert!(
        sentence.contains(" names ") && sentence.ends_with(" as artiste."),
        "musicindex ADR 0162: inbox::view makes the sentence of a stored row again. Got: {sentence}"
    );
}

#[test]
fn a_stored_row_with_no_credit_name_uses_the_title_of_the_page() {
    let mut s = Setup::new();
    linked_release(&mut s, true, false, "");
    let record = format!("/v1/feeds/{PERSON_GUID}");
    let body = json!({ "data": { "feed_url": s.server.url("/ann"), "title": "Ann Lee Music" } });
    s.server
        .set(&record, 200, serde_json::to_vec(&body).unwrap());
    let snapshot = s.snapshot();
    let sentence = || {
        let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
        view.waiting_for_them[0].sentence.clone()
    };
    assert!(
        sentence().ends_with(" credits Ann Lee with a link to this person feed."),
        "{}",
        sentence()
    );
    // A row of an older version has no `credit` field.
    let database = rusqlite::Connection::open(s.dir.path().join("collection.sqlite")).unwrap();
    let changed = database
        .execute(
            "UPDATE outgoing_links SET payload = json_remove(payload, '$.credit')",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    assert!(
        sentence().ends_with(" credits Ann Lee Music with a link to this person feed."),
        "{}",
        sentence()
    );
}

#[test]
fn inbox_facts_have_the_plural_forms_of_their_counts() {
    let mut s = Setup::new();
    let release = s.feed("release.xml", "music");
    let other = s.feed("other.xml", "music");
    for (id, path) in [(release, "/own"), (other, "/other-own")] {
        s.collection
            .set_address(id, AddressSource::Read, Some(&s.server.url(path)))
            .unwrap();
    }
    claim_with_facts(
        &s,
        release,
        "<podcast:value type=\"lightning\" method=\"keysend\"><podcast:valueRecipient address=\"outside-a\" split=\"50\"/><podcast:valueRecipient address=\"outside-b\" split=\"50\"/></podcast:value>",
    );
    let view = view(&s);
    let facts = &view.to_confirm[0].facts;
    for expected in [
        "Feed on 127.0.0.1, the host of 2 of your feeds",
        "Its value block pays 2 addresses that are not yours",
    ] {
        assert!(facts.iter().any(|fact| fact == expected), "{facts:?}");
    }
}

#[test]
fn outgoing_confirmation_retention_and_failed_reads() {
    for medium in ["publisher", "music"] {
        let mut s = Setup::new();
        let id = s.outgoing(medium);
        s.snapshot();
        s.problem_page("/v1/feed-problems?guid=outside", &[], None);
        s.server.set("/outside", 503, b"Unavailable".to_vec());
        assert_eq!(
            inbox::view(&s.collection, None, &s.snapshot(), Language::En)
                .unwrap()
                .waiting_for_them
                .len(),
            1
        );
        s.hosted(id, "outside", "/outside", "artist", true);
        let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
        assert!(view.waiting_for_them.is_empty());
        assert!(view.confirmed[0].confirmed_at.is_some());
        rusqlite::Connection::open(s.dir.path().join("collection.sqlite"))
            .unwrap()
            .execute("UPDATE outgoing_links SET confirmed_at=1", [])
            .unwrap();
        assert!(
            inbox::view(&s.collection, None, &s.snapshot(), Language::En)
                .unwrap()
                .confirmed
                .is_empty()
        );
    }
}

#[test]
fn outgoing_contacts_and_address_only_request() {
    let mut s = Setup::new();
    s.outgoing("music");
    let key = inbox::view(&s.collection, None, &s.snapshot(), Language::En)
        .unwrap()
        .waiting_for_them[0]
        .key
        .clone();
    for (fields, expected) in [
        (
            "<itunes:owner><itunes:email>first@example.com (Name)</itunes:email></itunes:owner><managingEditor>second@example.com</managingEditor><link>https://example.com/</link>",
            Some("first@example.com"),
        ),
        (
            "<itunes:owner/><managingEditor>second@example.com (Name)</managingEditor><link>https://example.com/</link>",
            Some("second@example.com"),
        ),
        (
            "<webMaster>third@example.com</webMaster><link>https://example.com/</link>",
            Some("third@example.com"),
        ),
        ("<link>javascript:alert(1)</link>", None),
    ] {
        s.server.set("/outside", 200, format!("<rss xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Other</title><podcast:guid>outside</podcast:guid>{fields}</channel></rss>").into_bytes());
        let contact = inbox::contact(
            &inbox::ContactContext::new(&s.collection, &s.web, &s.index),
            &key,
            Language::En,
        )
        .unwrap();
        if let Some(email) = expected {
            assert_eq!(
                contact
                    .ways
                    .iter()
                    .map(|way| way.label.as_str())
                    .collect::<Vec<_>>(),
                ["Email", "Website", "Music Index"]
            );
            assert_eq!(contact.ways[0].address.as_deref(), Some(email));
            assert_eq!(contact.ways[0].url.as_deref(), Some(format!("mailto:{email}?subject=Confirm%20a%20link%20to%20Other&body=written.xml%20links%20to%20Other%20as%20artist.%20Studio%2C%20or%20each%20tool%20with%20an%20Inbox%2C%20can%20confirm%20it.").as_str()));
        } else {
            assert_eq!(contact.ways.len(), 1);
        }
        assert_eq!(
            contact.text,
            "written.xml links to Other as artist. Studio, or each tool with an Inbox, can confirm it."
        );
        let request = serde_json::to_value(contact.request).unwrap();
        assert_eq!(request.as_object().unwrap().len(), 4);
        assert_eq!(request["version"], 1);
        assert_eq!(request["feedGuid"], key.release_guid);
        assert_eq!(request["otherFeedGuid"], "outside");
        assert!(request["feedUrl"].as_str().is_some());
    }
    s.server.set("/outside", 503, b"Unavailable".to_vec());
    let contact = inbox::contact(
        &inbox::ContactContext::new(&s.collection, &s.web, &s.index),
        &key,
        Language::En,
    )
    .unwrap();
    assert_eq!(contact.ways[0].label, "Music Index");
    assert!(contact.error.unwrap().starts_with("Studio could not read"));
    assert!(contact.cause.is_some());
}

#[test]
fn outgoing_keeps_request_when_written_copy_is_missing() {
    let mut s = Setup::new();
    let id = s.outgoing("music");
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    let key = &view.waiting_for_them[0].key;
    inbox::requested(&s.collection, key, "email").unwrap();
    let before = inbox::view(&s.collection, None, &s.snapshot(), Language::En)
        .unwrap()
        .waiting_for_them[0]
        .requested_at;
    s.collection.record_written_xml(id, b"invalid xml").unwrap();
    s.problem_page("/v1/feed-problems?guid=outside", &[], None);
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert!(before.is_some());
    assert_eq!(view.waiting_for_them[0].requested_at, before);
}

#[test]
fn outgoing_guid_only_resolves_contact_address() {
    let mut s = Setup::new();
    let id = s.outgoing("music");
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.publisher.as_mut().unwrap().remote_items[0]
            .value
            .feed_url = None;
    })
    .unwrap();
    let xml = s.collection.draft(id).unwrap().unwrap().draft_xml;
    s.collection.record_written_xml(id, &xml).unwrap();
    s.server.set(
        "/v1/feeds/de",
        200,
        serde_json::to_vec(&json!({"data":{"feed_url":s.server.url("/outside"),"title":"Other"}}))
            .unwrap(),
    );
    s.server.set("/outside", 200, b"<rss xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Other</title><podcast:guid>outside</podcast:guid><itunes:owner><itunes:email>test@example.com</itunes:email></itunes:owner></channel></rss>".to_vec());
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert_eq!(
        view.waiting_for_them[0].page.url.as_deref(),
        Some(s.server.url("/outside").as_str())
    );
    assert_eq!(
        inbox::contact(
            &inbox::ContactContext::new(&s.collection, &s.web, &s.index),
            &view.waiting_for_them[0].key,
            Language::En
        )
        .unwrap()
        .ways[0]
            .label,
        "Email"
    );
    s.server.set("/v1/feeds/de", 503, b"Unavailable".to_vec());
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert_eq!(
        view.waiting_for_them[0].page.url.as_deref(),
        Some(s.server.url("/outside").as_str())
    );
}

#[test]
fn outgoing_confirmation_survives_an_old_index_answer() {
    let mut s = Setup::new();
    let id = s.outgoing("music");
    s.snapshot();
    s.problem_page("/v1/feed-problems?guid=outside", &[], None);
    s.hosted(id, "outside", "/outside", "artist", true);
    let confirmed = inbox::view(&s.collection, None, &s.snapshot(), Language::En)
        .unwrap()
        .confirmed[0]
        .confirmed_at;
    let mut row = s.problem(id, &s.guid(id), "/own", "music_to_publisher");
    row["feed_guid"] = json!("outside");
    s.problem_page("/v1/feed-problems?guid=outside", &[row], None);
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert!(view.waiting_for_them.is_empty());
    assert_eq!(view.confirmed[0].confirmed_at, confirmed);
}

#[test]
fn outgoing_email_encodes_address_and_body_line_breaks() {
    let mut s = Setup::new();
    s.outgoing("music");
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    let key = &view.waiting_for_them[0].key;
    rusqlite::Connection::open(s.dir.path().join("collection.sqlite"))
        .unwrap()
        .execute(
            "UPDATE outgoing_links SET payload = json_set(payload, '$.page.title', ?1)",
            ["Other\nPage\rName\r\nEnd"],
        )
        .unwrap();
    s.server.set("/outside", 200, b"<rss xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Other</title><podcast:guid>outside</podcast:guid><itunes:owner><itunes:email>unlikely?address@example.com</itunes:email></itunes:owner></channel></rss>".to_vec());
    let contact = inbox::contact(
        &inbox::ContactContext::new(&s.collection, &s.web, &s.index),
        key,
        Language::En,
    )
    .unwrap();
    let url = contact.ways[0].url.as_deref().unwrap();
    assert!(url.starts_with("mailto:unlikely%3Faddress@example.com?"));
    let body = url.split("&body=").nth(1).unwrap();
    assert_eq!(body.matches("%0D%0A").count(), 3);
    assert!(!body.replace("%0D%0A", "").contains("%0A"));
}

#[test]
fn outgoing_playlist_direction_and_unrelated_rows() {
    for (direction, other_guid, expected) in [
        ("publisher_to_playlist", false, 1),
        ("music_to_publisher", false, 0),
        ("publisher_to_playlist", true, 0),
    ] {
        let mut s = Setup::new();
        let id = s.outgoing("publisher");
        pipeline::edit_draft(&s.collection, id, |feed| {
            feed.remote_items[0].value.medium = Some("musicL".into());
        })
        .unwrap();
        let xml = s.collection.draft(id).unwrap().unwrap().draft_xml;
        s.collection.record_written_xml(id, &xml).unwrap();
        let guid = s.guid(id);
        let mut row = s.problem(
            id,
            if other_guid { "different" } else { &guid },
            "/own",
            direction,
        );
        row["feed_guid"] = json!("outside");
        s.problem_page("/v1/feed-problems?guid=outside", &[row], None);
        let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
        assert_eq!(view.waiting_for_them.len(), expected);
    }
}

#[test]
fn outgoing_index_errors_keep_rows_and_removed_written_sides_delete_rows() {
    let mut s = Setup::new();
    let id = s.outgoing("publisher");
    let snapshot = s.snapshot();
    let original = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    let key = &original.waiting_for_them[0].key;
    inbox::requested(&s.collection, key, "website").unwrap();
    s.server.set(
        "/v1/feed-problems?guid=outside",
        503,
        b"Unavailable".to_vec(),
    );
    assert!(inbox::refresh(&s.collection, None, &s.index, &s.web).is_err());
    let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(view.waiting_for_them.len(), 1);
    assert_eq!(
        view.waiting_for_them[0].requested_way.as_deref(),
        Some("Website")
    );
    pipeline::edit_draft(&s.collection, id, |feed| feed.remote_items.clear()).unwrap();
    let xml = s.collection.draft(id).unwrap().unwrap().draft_xml;
    s.collection.record_written_xml(id, &xml).unwrap();
    s.problem_page("/v1/feed-problems?guid=outside", &[], None);
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert!(view.waiting_for_them.is_empty());
    assert!(view.confirmed.is_empty());
}

#[test]
fn outgoing_drafts_do_not_create_rows_and_contact_text_omits_empty_roles() {
    let mut s = Setup::new();
    let id = s.outgoing("music");
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.publisher.as_mut().unwrap().remote_items[0].value.rel = None;
    })
    .unwrap();
    let xml = s.collection.draft(id).unwrap().unwrap().draft_xml;
    s.collection.record_written_xml(id, &xml).unwrap();
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    let contact = inbox::contact(
        &inbox::ContactContext::new(&s.collection, &s.web, &s.index),
        &view.waiting_for_them[0].key,
        Language::En,
    )
    .unwrap();
    assert_eq!(
        contact.text,
        "written.xml links to Other. Studio, or each tool with an Inbox, can confirm it."
    );
    assert!(
        serde_json::to_value(contact.request)
            .unwrap()
            .get("itemGuid")
            .is_none()
    );
    let mut draft_only = Setup::new();
    let id = draft_only.feed("draft.xml", "music");
    draft_only.add_side(id, "outside", "Other");
    let view = inbox::view(
        &draft_only.collection,
        None,
        &draft_only.snapshot(),
        Language::En,
    )
    .unwrap();
    assert!(view.waiting_for_them.is_empty());
}

fn nostr_keys(byte: u8) -> nostr::prelude::Keys {
    nostr::prelude::Keys::new(nostr::prelude::SecretKey::from_slice(&[byte; 32]).unwrap())
}

fn npub(keys: &nostr::prelude::Keys) -> String {
    use nostr::nips::nip19::ToBech32;
    keys.public_key().to_bech32().unwrap()
}

fn message_list(relay: &studio_core::testing::relay::TestRelay, receiver: &nostr::prelude::Keys) {
    use nostr::prelude::{Kind, Tag, Timestamp, UnsignedEvent};
    let event = UnsignedEvent::new(
        receiver.public_key(),
        Timestamp::from(100),
        Kind::Custom(10050),
        vec![Tag::parse(["relay", &relay.url()]).unwrap()],
        "",
    );
    relay.insert(studio_core::nostr_events::sign_with_keys(event, receiver).unwrap());
}

fn sender_vault(s: &Setup, keys: &nostr::prelude::Keys) -> studio_core::vault::OpenVault {
    let mut vault = studio_core::vault::OpenVault::create_with_no_wrapper().unwrap();
    vault
        .put(
            "nostr-host",
            serde_json::to_string(&json!({"secret_key": keys.secret_key().to_secret_hex()}))
                .unwrap()
                .as_bytes(),
        )
        .unwrap();
    s.collection
        .add_connector(
            "blossom",
            "Nostr host",
            &json!({"signing":"vault", "public_key": keys.public_key().to_hex()}).to_string(),
            Some("nostr-host"),
        )
        .unwrap();
    vault
}

fn written_key(s: &Setup, id: FeedId, keys: &nostr::prelude::Keys) {
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.txts = vec![Entry::new(studio_core::feed::Txt {
            purpose: Some("npub".into()),
            value: npub(keys),
        })];
    })
    .unwrap();
    s.collection.record_feed_write(id, 1, None).unwrap();
    s.collection
        .record_written_xml(id, &s.collection.draft(id).unwrap().unwrap().draft_xml)
        .unwrap();
}

fn receiver_feed(s: &Setup, receiver: Option<&nostr::prelude::Keys>) {
    let txt = receiver
        .map(|keys| format!("<podcast:txt purpose=\"npub\">{}</podcast:txt>", npub(keys)))
        .unwrap_or_default();
    s.server.set("/outside", 200, format!("<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Other</title><podcast:guid>outside</podcast:guid><managingEditor>other@example.com</managingEditor><link>https://example.com</link>{txt}</channel></rss>").into_bytes());
}

fn outgoing_key(s: &Setup) -> inbox::LinkKey {
    inbox::view(&s.collection, None, &s.snapshot(), Language::En)
        .unwrap()
        .waiting_for_them[0]
        .key
        .clone()
}

fn open_request(
    wrap: &nostr::prelude::Event,
    receiver: &nostr::prelude::Keys,
    sender: nostr::prelude::PublicKey,
    contact: &inbox::Contact,
) {
    use nostr::nips::nip44;
    use nostr::prelude::{Event, UnsignedEvent};
    assert!(wrap.verify().is_ok());
    assert_eq!(wrap.kind.as_u16(), 1059);
    assert_ne!(wrap.pubkey, sender);
    assert_eq!(wrap.tags.len(), 1);
    assert_eq!(
        wrap.tags.iter().next().unwrap().as_slice(),
        ["p", &receiver.public_key().to_hex()]
    );
    let seal: Event = serde_json::from_str(
        &nip44::decrypt(receiver.secret_key(), &wrap.pubkey, &wrap.content).unwrap(),
    )
    .unwrap();
    assert!(seal.verify().is_ok());
    assert_eq!(seal.kind.as_u16(), 13);
    assert_eq!(seal.pubkey, sender);
    assert!(seal.tags.is_empty());
    let rumor_json = nip44::decrypt(receiver.secret_key(), &sender, &seal.content).unwrap();
    let rumor: UnsignedEvent = serde_json::from_str(&rumor_json).unwrap();
    assert_eq!(rumor.id, Some(rumor.compute_id()));
    assert_eq!(rumor.pubkey, sender);
    assert_eq!(rumor.kind.as_u16(), 14);
    assert_eq!(rumor.content, contact.text);
    assert_eq!(rumor.tags.len(), 2);
    let request_tag = rumor
        .tags
        .iter()
        .find(|tag| tag.as_slice()[0] == "link_request")
        .unwrap();
    let request: serde_json::Value = serde_json::from_str(&request_tag.as_slice()[1]).unwrap();
    assert_eq!(request, serde_json::to_value(&contact.request).unwrap());
    assert_eq!(request.as_object().unwrap().len(), 4);
    let raw: serde_json::Value = serde_json::from_str(&rumor_json).unwrap();
    assert!(raw.get("sig").is_none());
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    for time in [wrap.created_at.as_secs(), seal.created_at.as_secs()] {
        assert!(time <= now && time >= now - 2 * 86400 - 5);
    }
}

#[test]
fn nostr_vault_request_has_the_three_events_and_records_only_an_accepted_send() {
    let mut s = Setup::new();
    let page = s.outgoing("publisher");
    let sender = nostr_keys(1);
    let receiver = nostr_keys(2);
    written_key(&s, page, &sender);
    receiver_feed(&s, Some(&receiver));
    let vault = sender_vault(&s, &sender);
    let relay = studio_core::testing::relay::TestRelay::start();
    message_list(&relay, &receiver);
    let key = outgoing_key(&s);
    let cx = inbox::ContactContext::new(&s.collection, &s.web, &s.index)
        .vault(Some(&vault))
        .lookup_relays(&[relay.url()]);
    let contact = inbox::contact(&cx, &key, Language::En).unwrap();
    assert_eq!(
        contact.ways.iter().map(|way| way.way).collect::<Vec<_>>(),
        ["email", "website", "nostr", "music_index"]
    );
    relay.refuse_events(Some("Request refused"));
    assert!(
        inbox::send(&cx, &key)
            .unwrap_err()
            .to_string()
            .contains("Request refused")
    );
    assert!(
        inbox::view(
            &s.collection,
            None,
            &inbox::Snapshot::default(),
            Language::En
        )
        .unwrap()
        .waiting_for_them[0]
            .requested_at
            .is_none()
    );
    relay.refuse_events(None);
    inbox::send(&cx, &key).unwrap();
    let wraps = relay
        .events()
        .into_iter()
        .filter(|event| event.kind.as_u16() == 1059)
        .collect::<Vec<_>>();
    assert_eq!(wraps.len(), 1);
    open_request(&wraps[0], &receiver, sender.public_key(), &contact);
    let contact = inbox::contact(&cx, &key, Language::En).unwrap();
    let way = contact
        .ways
        .iter()
        .find_map(|way| way.nostr.as_ref())
        .unwrap();
    assert_eq!(
        way.can_send_at,
        way.requested_at.map(|time| time + 7 * 86400)
    );
    assert!(inbox::send(&cx, &key).is_err());
    assert_eq!(relay.received(), 2);
}

#[test]
fn nostr_receiver_uses_the_index_key_when_the_file_has_no_channel_key() {
    let mut s = Setup::new();
    let page = s.outgoing("publisher");
    let sender = nostr_keys(1);
    let receiver = nostr_keys(2);
    written_key(&s, page, &sender);
    receiver_feed(&s, None);
    s.server.set(
        "/v1/feeds/de",
        200,
        serde_json::to_vec(
            &json!({"data":{"source_ids":[{"scheme":"nostr_npub","value":npub(&receiver)}]}}),
        )
        .unwrap(),
    );
    let vault = sender_vault(&s, &sender);
    let relay = studio_core::testing::relay::TestRelay::start();
    message_list(&relay, &receiver);
    let key = outgoing_key(&s);
    let cx = inbox::ContactContext::new(&s.collection, &s.web, &s.index)
        .vault(Some(&vault))
        .lookup_relays(&[relay.url()]);
    assert!(
        inbox::contact(&cx, &key, Language::En)
            .unwrap()
            .ways
            .iter()
            .any(|way| way.way == "nostr")
    );
    s.server.set("/v1/feeds/de", 500, vec![]);
    let contact = inbox::contact(&cx, &key, Language::En).unwrap();
    assert!(contact.error.is_none());
    assert!(contact.nostr_reason.is_none());
    assert!(!contact.ways.iter().any(|way| way.way == "nostr"));
}

#[test]
fn nostr_gives_each_unavailable_cause() {
    let mut s = Setup::new();
    let page = s.outgoing("publisher");
    let sender = nostr_keys(1);
    let receiver = nostr_keys(2);
    receiver_feed(&s, Some(&receiver));
    let relay = studio_core::testing::relay::TestRelay::start();
    let key = outgoing_key(&s);
    let read = |vault| {
        inbox::contact(
            &inbox::ContactContext::new(&s.collection, &s.web, &s.index)
                .vault(vault)
                .lookup_relays(&[relay.url()]),
            &key,
            Language::En,
        )
        .unwrap()
    };
    assert_eq!(
        read(None).nostr_reason.as_deref(),
        Some("Add a Nostr key to written.xml to send by Nostr.")
    );
    written_key(&s, page, &sender);
    assert_eq!(
        read(None).nostr_reason,
        Some(format!(
            "To send by Nostr, Studio needs the secret of {}. Add it to a file host, or connect a signer with that key.",
            musicindex_value::short_address(&npub(&sender))
        ))
    );
    let vault = sender_vault(&s, &sender);
    let contact = read(Some(&vault));
    assert_eq!(
        contact.nostr_reason.as_deref(),
        Some("Other has no list of relays for messages, so Studio cannot send by Nostr.")
    );
    assert!(!contact.ways.iter().any(|way| way.way == "nostr"));
}

#[test]
fn nostr_names_a_release_with_no_publisher_page_in_studio() {
    let receiver = nostr_keys(2);
    let relay = studio_core::testing::relay::TestRelay::start();
    let read = |s: &Setup| {
        inbox::contact(
            &inbox::ContactContext::new(&s.collection, &s.web, &s.index)
                .lookup_relays(&[relay.url()]),
            &outgoing_key(s),
            Language::En,
        )
        .unwrap()
    };
    let mut s = Setup::new();
    s.outgoing("music");
    receiver_feed(&s, Some(&receiver));
    assert_eq!(
        read(&s).nostr_reason.as_deref(),
        Some("Add a publisher page to written.xml to send by Nostr.")
    );
    let mut s = Setup::new();
    let release = s.outgoing("music");
    pipeline::edit_draft(&s.collection, release, |feed| {
        feed.publisher
            .as_mut()
            .unwrap()
            .remote_items
            .push(Entry::new(RemoteItem {
                feed_guid: Some("outside-host".into()),
                title: Some("Far Host".into()),
                rel: Some("hosting".into()),
                medium: Some("publisher".into()),
                ..RemoteItem::default()
            }));
    })
    .unwrap();
    let xml = s.collection.draft(release).unwrap().unwrap().draft_xml;
    s.collection.record_written_xml(release, &xml).unwrap();
    receiver_feed(&s, Some(&receiver));
    assert_eq!(
        read(&s).nostr_reason.as_deref(),
        Some(
            "Far Host is not in Studio. Studio sends by Nostr only from a publisher page in Studio."
        )
    );
}

#[test]
fn nostr_remote_signer_makes_the_same_request_and_vault_keys_take_priority() {
    use studio_core::net::NetPolicy;
    use studio_core::nip46::RemoteSigner;
    let mut s = Setup::new();
    let page = s.outgoing("publisher");
    let sender = nostr_keys(0x31);
    let receiver = nostr_keys(2);
    written_key(&s, page, &sender);
    receiver_feed(&s, Some(&receiver));
    let relay = studio_core::testing::relay::TestRelay::start();
    message_list(&relay, &receiver);
    let signer = studio_core::testing::signer::TestSigner::start(&relay.url());
    let (pending, uri) = RemoteSigner::nostrconnect(&[relay.url()], &NetPolicy::Open).unwrap();
    assert!(uri.contains("sign_event:13"));
    signer.connect(&uri);
    let remote = pending
        .wait(std::time::Instant::now() + std::time::Duration::from_secs(10))
        .unwrap();
    let key = outgoing_key(&s);
    let cx = inbox::ContactContext::new(&s.collection, &s.web, &s.index)
        .signer(Some(&remote))
        .lookup_relays(&[relay.url()]);
    let contact = inbox::contact(&cx, &key, Language::En).unwrap();
    inbox::send(&cx, &key).unwrap();
    let wrap = relay
        .events()
        .into_iter()
        .find(|event| event.kind.as_u16() == 1059)
        .unwrap();
    open_request(&wrap, &receiver, sender.public_key(), &contact);
    let methods = signer.methods();
    assert!(methods.contains(&"nip44_encrypt".to_string()));
    assert!(methods.contains(&"sign_event".to_string()));
    let vault = sender_vault(&s, &sender);
    let cx = cx.vault(Some(&vault));
    inbox::contact(&cx, &key, Language::En).unwrap();
    assert_eq!(signer.methods(), methods);
}

#[test]
fn nostr_uses_the_written_publisher_field_for_each_release() {
    let mut s = Setup::new();
    let receiver = nostr_keys(2);
    let relay = studio_core::testing::relay::TestRelay::start();
    message_list(&relay, &receiver);
    let mut expected = Vec::new();
    let mut vault = studio_core::vault::OpenVault::create_with_no_wrapper().unwrap();
    for n in [3, 4] {
        let page = s.feed(&format!("publisher-{n}.xml"), "publisher");
        let sender = nostr_keys(n);
        written_key(&s, page, &sender);
        let secret_ref = format!("host-{n}");
        vault
            .put(
                &secret_ref,
                serde_json::to_string(&json!({"secret_key":sender.secret_key().to_secret_hex()}))
                    .unwrap()
                    .as_bytes(),
            )
            .unwrap();
        s.collection
            .add_connector(
                "nsite",
                "Publisher host",
                "{\"signing\":\"vault\"}",
                Some(&secret_ref),
            )
            .unwrap();
        let release = s.feed(&format!("release-{n}.xml"), "music");
        s.add_side(release, "outside", "Other");
        pipeline::edit_draft(&s.collection, release, |feed| {
            let items = &mut feed.publisher.as_mut().unwrap().remote_items;
            items[0].value.feed_url = Some(s.server.url("/outside"));
            items.push(Entry::new(RemoteItem {
                feed_guid: Some(s.guid(page)),
                title: Some(format!("publisher-{n}.xml")),
                rel: Some("hosting".into()),
                medium: Some("publisher".into()),
                ..RemoteItem::default()
            }));
        })
        .unwrap();
        let bytes = s.collection.draft(release).unwrap().unwrap().draft_xml;
        s.collection.record_feed_write(release, 1, None).unwrap();
        s.collection.record_written_xml(release, &bytes).unwrap();
        let row = s.problem(release, &s.guid(release), "/own", "music_to_publisher");
        expected.push((release, sender, row));
    }
    s.problem_page(
        "/v1/feed-problems?guid=outside",
        &expected
            .iter()
            .map(|(_, _, row)| row.clone())
            .collect::<Vec<_>>(),
        None,
    );
    receiver_feed(&s, Some(&receiver));
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert_eq!(view.waiting_for_them.len(), 2);
    let cx = inbox::ContactContext::new(&s.collection, &s.web, &s.index)
        .vault(Some(&vault))
        .lookup_relays(&[relay.url()]);
    for (release, sender, _) in expected {
        let link = view
            .waiting_for_them
            .iter()
            .find(|link| link.release.id == Some(release.0))
            .unwrap();
        let contact = inbox::contact(&cx, &link.key, Language::En).unwrap();
        let way = contact
            .ways
            .iter()
            .find_map(|way| way.nostr.as_ref())
            .unwrap();
        assert_eq!(way.sender, musicindex_value::short_address(&npub(&sender)));
        assert!(way.sender_page.starts_with("publisher-"));
    }
}

#[test]
fn nostr_sends_to_only_three_relays_and_accepts_one_success() {
    use nostr::prelude::{Kind, Tag, Timestamp, UnsignedEvent};
    let mut s = Setup::new();
    let page = s.outgoing("publisher");
    let sender = nostr_keys(1);
    let receiver = nostr_keys(2);
    written_key(&s, page, &sender);
    receiver_feed(&s, Some(&receiver));
    let vault = sender_vault(&s, &sender);
    let relays = (0..4)
        .map(|_| studio_core::testing::relay::TestRelay::start())
        .collect::<Vec<_>>();
    relays[0].refuse_events(Some("Request refused"));
    let list = UnsignedEvent::new(
        receiver.public_key(),
        Timestamp::from(200),
        Kind::Custom(10050),
        relays
            .iter()
            .map(|relay| Tag::parse(["relay", &relay.url()]).unwrap())
            .collect::<Vec<_>>(),
        "",
    );
    relays[0].insert(studio_core::nostr_events::sign_with_keys(list, &receiver).unwrap());
    let key = outgoing_key(&s);
    let cx = inbox::ContactContext::new(&s.collection, &s.web, &s.index)
        .vault(Some(&vault))
        .lookup_relays(&[relays[0].url()]);
    inbox::send(&cx, &key).unwrap();
    assert_eq!(
        relays
            .iter()
            .map(studio_core::testing::relay::TestRelay::received)
            .collect::<Vec<_>>(),
        [1, 1, 1, 0]
    );
    assert_eq!(relays[1].events()[0].id, relays[2].events()[0].id);
    assert_eq!(
        inbox::view(
            &s.collection,
            None,
            &inbox::Snapshot::default(),
            Language::En
        )
        .unwrap()
        .waiting_for_them[0]
            .requested_way
            .as_deref(),
        Some("Nostr")
    );
}

fn claim_with_facts(s: &Setup, id: FeedId, extra: &str) {
    s.candidate(id, "outside", "/claim-facts", "artist");
    s.server.set("/claim-facts", 200, format!(
        "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Middle Season</title><podcast:guid>outside</podcast:guid><podcast:medium>publisher</podcast:medium><podcast:remoteItem feedGuid=\"{}\" rel=\"artist\"/>{extra}</channel></rss>",
        s.guid(id)
    ).into_bytes());
}

fn inbox_person(s: &Setup) -> studio_core::people::PersonId {
    studio_core::people::add_person(
        &s.collection,
        &studio_core::people::PersonFields {
            name: "Alice".into(),
            ..Default::default()
        },
    )
    .unwrap()
}

#[test]
fn inbox_stranger_facts_proof_and_artist_fold_survive_the_snapshot() {
    let mut s = Setup::new();
    let release = s.feed("release.xml", "music");
    claim_with_facts(
        &s,
        release,
        "<podcast:value type=\"lightning\" method=\"keysend\"><podcast:valueRecipient address=\"outside-wallet\" split=\"100\"/></podcast:value>",
    );
    let snapshot = s.snapshot();
    assert_eq!(s.server.requests("/claim-facts"), 1);
    let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    let link = &view.to_confirm[0];
    assert_eq!(link.relation, Relation::Stranger);
    assert_eq!(
        link.facts,
        [
            "Feed on 127.0.0.1. You have no feed on that host.",
            "No website, no Nostr key, no person in common with you",
            "Its value block pays 1 address that is not yours",
        ]
    );
    assert_eq!(link.proof, "Its hosted file lists your release.");
    assert_eq!(
        link.accept_text,
        "Middle Season lists this release, and apps show Middle Season as its artist. Accept only if Middle Season made it. No payment changes."
    );
    assert_eq!(
        link.decline_text,
        "Studio writes nothing. Middle Season still lists the release, but apps show it only as a claim."
    );
    let json = serde_json::to_value(link).unwrap();
    assert_eq!(json["relation"], "stranger");
    assert_eq!(json["facts"].as_array().unwrap().len(), 3);
    inbox::decline(&s.collection, &link.key, true).unwrap();
    let hidden = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert!(hidden.to_confirm.is_empty());
    assert_eq!(hidden.not_shown[0].cause.as_deref(), Some("Declined"));
    assert_eq!(
        serde_json::to_value(&hidden.not_shown[0]).unwrap()["accept_text"],
        json["accept_text"]
    );
    assert_eq!(hidden.not_shown[0].facts, link.facts);
    inbox::decline(&s.collection, &link.key, false).unwrap();
    let shown = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert!(shown.not_shown.is_empty());
    assert_eq!(shown.to_confirm[0].key, link.key);
    assert_eq!(s.server.requests("/claim-facts"), 1);
}

#[test]
fn inbox_known_by_host_has_host_facts_and_no_payee_line_without_a_block() {
    let mut s = Setup::new();
    let release = s.feed("release.xml", "music");
    s.collection
        .set_address(
            release,
            studio_core::address::AddressSource::Read,
            Some(&s.server.url("/own")),
        )
        .unwrap();
    claim_with_facts(&s, release, "");
    let snapshot = s.snapshot();
    let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    let link = &view.to_confirm[0];
    assert_eq!(link.relation, Relation::Known);
    assert_eq!(
        link.facts,
        [
            "Feed on 127.0.0.1, the host of 1 of your feeds",
            "No website, no Nostr key, no person in common with you",
        ]
    );
}

#[test]
fn inbox_known_by_channel_or_item_credit_name_or_nostr_key() {
    for place in ["channel", "item"] {
        for by_key in [false, true] {
            let mut s = Setup::new();
            let release = s.feed("release.xml", "music");
            let person = inbox_person(&s);
            studio_core::people::add_credit_name(&s.collection, person, "Alias", "").unwrap();
            let key = npub(&nostr_keys(4));
            studio_core::people::add_key(&s.collection, person, &key).unwrap();
            let credit = if by_key {
                format!("<podcast:person npub=\"{key}\">Other name</podcast:person>")
            } else {
                "<podcast:person>  ALIAS  </podcast:person>".into()
            };
            let extra = if place == "item" {
                format!("<item><title>Track</title>{credit}</item>")
            } else {
                credit
            };
            claim_with_facts(&s, release, &extra);
            let snapshot = s.snapshot();
            let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
            assert_eq!(view.to_confirm[0].relation, Relation::Known);
            assert_eq!(
                view.to_confirm[0].facts,
                [
                    "Feed on 127.0.0.1. You have no feed on that host.",
                    "Credits Alice from your People list",
                ]
            );
        }
    }
}

#[test]
fn inbox_known_by_wallet_has_payee_facts() {
    let mut s = Setup::new();
    let release = s.feed("release.xml", "music");
    let person = inbox_person(&s);
    studio_core::people::add_wallet(
        &s.collection,
        person,
        &studio_core::change_set::RecipientKey {
            address: "alice@example.com".into(),
            custom_key: None,
            custom_value: None,
        },
        "lnaddress",
        studio_core::people::LinkEvidence::User,
    )
    .unwrap();
    claim_with_facts(
        &s,
        release,
        "<podcast:value type=\"lightning\" method=\"lnaddress\"><podcast:valueRecipient address=\"alice@example.com\" split=\"100\"/></podcast:value>",
    );
    let snapshot = s.snapshot();
    let view = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(view.to_confirm[0].relation, Relation::Known);
    assert_eq!(
        view.to_confirm[0].facts,
        [
            "Feed on 127.0.0.1. You have no feed on that host.",
            "No website, no Nostr key, no person in common with you",
            "Its value block pays Alice",
        ]
    );
}

#[test]
fn inbox_failed_read_gives_no_row_even_on_a_known_host() {
    let mut s = Setup::new();
    let release = s.feed("release.xml", "music");
    s.collection
        .set_address(
            release,
            studio_core::address::AddressSource::Read,
            Some(&s.server.url("/own")),
        )
        .unwrap();
    claim_with_facts(&s, release, "");
    s.server.set("/claim-facts", 503, vec![]);
    let snapshot = s.snapshot();
    assert!(snapshot.links.is_empty());
    assert_eq!(snapshot.unconfirmed.len(), 1);
    assert_eq!(
        snapshot.unconfirmed[0].cause,
        "Studio could not read the public feed."
    );
}

#[test]
fn inbox_fold_texts_cover_both_kinds_and_the_four_catalog_roles() {
    for medium in ["publisher", "music"] {
        for (role, condition) in [
            ("artist", "made"),
            ("label", "released"),
            ("hosting", "publishes"),
            ("curator", "selected"),
        ] {
            let mut s = Setup::new();
            let id = s.feed("own.xml", medium);
            s.candidate(id, "outside", "/fold", role);
            let view = view(&s);
            let link = &view.to_confirm[0];
            assert!(link.accept_text.contains(condition));
            assert!(link.accept_text.ends_with("No payment changes."));
            assert!(link.decline_text.starts_with("Studio writes nothing."));
            assert!(link.decline_text.contains(if medium == "publisher" {
                "The release still names "
            } else {
                " still lists the release"
            }));
            assert_eq!(
                link.proof,
                if medium == "publisher" {
                    "Its hosted file names your page."
                } else {
                    "Its hosted file lists your release."
                }
            );
        }
    }
}

#[test]
fn a_hosted_link_confirms_while_the_index_still_reports_waiting() {
    let mut s = Setup::new();
    let id = s.outgoing("music");
    s.hosted(id, "outside", "/outside", "label", true);
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert_eq!(
        view.waiting_for_them.len(),
        1,
        "A different role is no link."
    );
    s.hosted(id, "outside", "/outside", "artist", true);
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert!(view.waiting_for_them.is_empty());
    assert!(view.confirmed[0].confirmed_at.is_some());
}

#[test]
fn a_hosted_link_confirms_at_the_first_read() {
    let mut s = Setup::new();
    let id = s.outgoing("music");
    s.hosted(id, "outside", "/outside", "artist", true);
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert!(view.waiting_for_them.is_empty());
    assert!(view.confirmed[0].confirmed_at.is_some());
}

#[test]
fn a_changed_role_ends_the_confirmation() {
    let mut s = Setup::new();
    let id = s.outgoing("music");
    s.hosted(id, "outside", "/outside", "artist", true);
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert_eq!(view.confirmed.len(), 1);
    let xml = s.collection.written_xml(id).unwrap().unwrap();
    let xml = String::from_utf8(xml).unwrap();
    assert!(xml.contains("rel=\"artist\""));
    s.collection
        .record_written_xml(
            id,
            xml.replace("rel=\"artist\"", "rel=\"label\"").as_bytes(),
        )
        .unwrap();
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert!(view.confirmed.is_empty());
    assert_eq!(view.waiting_for_them.len(), 1);
}

#[test]
fn nostr_explains_an_unreadable_sender_when_the_receiver_has_a_key() {
    let mut s = Setup::new();
    let page = s.outgoing("publisher");
    receiver_feed(&s, Some(&nostr_keys(2)));
    let key = outgoing_key(&s);
    s.collection
        .record_written_xml(page, b"unreadable")
        .unwrap();
    let contact = inbox::contact(
        &inbox::ContactContext::new(&s.collection, &s.web, &s.index),
        &key,
        Language::En,
    )
    .unwrap();
    assert!(
        contact
            .nostr_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("cannot read"))
    );
    assert!(!contact.ways.iter().any(|way| way.way == "nostr"));
}

// ADR 0383 item 151 and ADR 0386 item 22: one-way links

struct PassAll;

impl pipeline::AddressCheck for PassAll {
    fn check(&self, _url: &str) -> Result<(), String> {
        Ok(())
    }
}

const ADD: &str = "ADR 0383 item 151: correct add_releases_to_artist or the release verification.";
const WRITTEN: &str = "ADR 0386 item 22: correct record_written_links at the end of the write.";

impl Setup {
    fn release_xml(&self, path: &str, guid: &str, medium: &str, links: &str) {
        self.server.set(path, 200, format!("<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Night Drive</title><podcast:guid>{guid}</podcast:guid><podcast:medium>{medium}</podcast:medium>{links}</channel></rss>").into_bytes());
    }

    fn selected(&self, guid: &str, path: &str) -> MusicIndexRelease {
        MusicIndexRelease {
            feed_guid: guid.into(),
            feed_url: self.server.url(path),
        }
    }

    fn verified(&self, guid: &str, path: &str) -> RemoteItem {
        self.release_xml(path, guid, "music", "");
        publisher::verify_music_index_releases(&self.web, &[self.selected(guid, path)])
            .unwrap()
            .remove(0)
    }

    fn add(
        &self,
        page: FeedId,
        releases: &[FeedId],
        music_index: &[RemoteItem],
    ) -> Result<publisher::ArtistReleases, publisher::PublisherError> {
        publisher::add_releases_to_artist(
            &self.collection,
            None,
            page,
            releases,
            music_index,
            Language::En,
        )
    }

    fn write(&mut self, id: FeedId) {
        let mut hosts = Hosts::new();
        hosts.insert(self.connector_id, Box::new(self.connector.clone()));
        let library = Library::open(self.dir.path().join("library")).unwrap();
        let diff = pipeline::diff(&self.collection, &hosts, &library, id).unwrap();
        pipeline::write_draft(
            &mut self.collection,
            &hosts,
            &library,
            &PassAll,
            &ScriptedReader::empty(),
            id,
            &diff.id,
        )
        .unwrap();
    }

    fn start(&self, id: FeedId) {
        pipeline::start_draft(&self.collection, &self.connector, id).unwrap();
    }

    fn stored(&self) -> Vec<inbox::OutgoingLink> {
        inbox::view(
            &self.collection,
            None,
            &inbox::Snapshot::default(),
            Language::En,
        )
        .map(|view| {
            view.waiting_for_them
                .into_iter()
                .chain(view.confirmed)
                .collect()
        })
        .unwrap()
    }
}

#[test]
fn music_index_release_gets_its_values_from_the_hosted_feed() {
    let s = Setup::new();
    let item = s.verified("outside", "/drive.xml");
    assert_eq!(item.title.as_deref(), Some("Night Drive"), "{ADD}");
    assert_eq!(item.medium.as_deref(), Some("music"), "{ADD}");
    assert_eq!(item.feed_url, Some(s.server.url("/drive.xml")), "{ADD}");

    let refusal = |selected: &[MusicIndexRelease]| {
        publisher::verify_music_index_releases(&s.web, selected)
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        refusal(&[s.selected("different", "/drive.xml")]),
        "Studio cannot add Night Drive. Its feed has a different GUID than Music Index gives. Clear its check box.",
        "{ADD}"
    );
    // The letter case of the GUID and of the type is not important.
    s.release_xml("/case.xml", "OutSide", "Music", "");
    let item =
        &publisher::verify_music_index_releases(&s.web, &[s.selected("outside", "/case.xml")])
            .unwrap()[0];
    assert_eq!(item.feed_guid.as_deref(), Some("OutSide"), "{ADD}");
    s.release_xml("/page.xml", "outside", "publisher", "");
    assert_eq!(
        refusal(&[s.selected("outside", "/page.xml")]),
        "Studio cannot add Night Drive. Its feed does not have the type of a release. Clear its check box.",
        "{ADD}"
    );
    let absent = s.selected("outside", "/absent.xml");
    let error = publisher::verify_music_index_releases(&s.web, &[absent]).unwrap_err();
    assert!(error.to_string().contains("/absent.xml"), "{ADD}");
    assert!(error.detail().is_some(), "{ADD}");
    let many = vec![s.selected("outside", "/drive.xml"); 21];
    let reads = s.server.requests("/drive.xml");
    assert!(refusal(&many).contains("maximum of 20"), "{ADD}");
    assert_eq!(s.server.requests("/drive.xml"), reads, "{ADD}");
}

#[test]
fn music_index_release_changes_only_the_page_and_undo_removes_it() {
    let mut s = Setup::new();
    let page = s.feed("artist.xml", "publisher");
    let release = s.feed("release.xml", "music");
    let other = s.collection.draft(release).unwrap();
    let before = s.collection.draft(page).unwrap();
    let claim = "<podcast:publisher><podcast:remoteItem rel=\"artist\" feedGuid=\"elsewhere\"/></podcast:publisher>";
    s.release_xml("/drive.xml", "outside", "musicL", claim);
    let item =
        publisher::verify_music_index_releases(&s.web, &[s.selected("outside", "/drive.xml")])
            .unwrap()
            .remove(0);

    let result = s.add(page, &[], std::slice::from_ref(&item)).unwrap();
    assert_eq!(result.listed, ["Night Drive"], "{ADD}");
    let link = s.model(page).remote_items[0].value.clone();
    assert_eq!(link.feed_guid.as_deref(), Some("outside"), "{ADD}");
    assert_eq!(link.rel.as_deref(), Some("artist"), "{ADD}");
    assert_eq!(link.medium.as_deref(), Some("musicL"), "{ADD}");
    assert_eq!(s.collection.draft(release).unwrap(), other, "{ADD}");

    let listed = s.collection.draft(page).unwrap();
    let again = s.add(page, &[], std::slice::from_ref(&item)).unwrap();
    assert!(again.listed.is_empty(), "{ADD}");
    assert_eq!(s.collection.draft(page).unwrap(), listed, "{ADD}");

    undo_last_catalog_step(&s.collection).unwrap();
    assert_eq!(s.collection.draft(page).unwrap(), before, "{ADD}");

    // A link with no GUID matches by its address.
    let address = item.feed_url.clone();
    pipeline::edit_draft(&s.collection, page, |feed| {
        feed.remote_items.push(Entry::new(RemoteItem {
            feed_url: address,
            ..RemoteItem::default()
        }));
    })
    .unwrap();
    assert!(
        s.add(page, &[], &[item]).unwrap().listed.is_empty(),
        "{ADD}"
    );
}

#[test]
fn music_index_release_in_the_collection_stops_the_full_step() {
    let mut s = Setup::new();
    let page = s.feed("artist.xml", "publisher");
    let first = s.feed("first.xml", "music");
    let own = s.feed("own.xml", "music");
    let guid = s.guid(own);
    let item = s.verified(&guid, "/own-copy.xml");
    let outside = s.verified("outside", "/drive.xml");
    let drafts = |s: &Setup| [page, first, own].map(|id| s.collection.draft(id).unwrap());
    let before = drafts(&s);

    let error = s
        .add(page, &[first], &[outside.clone(), item.clone()])
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "own.xml is in your collection. Select it there.",
        "{ADD}"
    );
    assert_eq!(drafts(&s), before, "{ADD}");
    assert!(s.add(page, &[], &[]).is_err(), "{ADD}");
    assert!(
        s.add(page, &[], &[outside.clone(), outside]).is_err(),
        "{ADD}"
    );
    assert_eq!(drafts(&s), before, "{ADD}");

    // A read-only feed of the collection is permitted.
    rusqlite::Connection::open(s.dir.path().join("collection.sqlite"))
        .unwrap()
        .execute(
            "UPDATE feeds SET connector_id = NULL WHERE id = ?1",
            [own.0],
        )
        .unwrap();
    assert_eq!(s.add(page, &[], &[item]).unwrap().listed.len(), 1, "{ADD}");
}

#[test]
fn a_write_stores_the_new_link_and_a_refresh_confirms_it() {
    let mut s = Setup::new();
    let page = s.feed("artist.xml", "publisher");
    let guid = s.guid(page);
    let item = s.verified("outside", "/drive.xml");
    s.add(page, &[], &[item]).unwrap();
    assert!(s.stored().is_empty(), "{WRITTEN}");
    s.write(page);
    let links = s.stored();
    assert_eq!(links.len(), 1, "{WRITTEN}");
    assert_eq!(links[0].key.page_guid, guid, "{WRITTEN}");
    assert_eq!(links[0].key.release_guid, "outside", "{WRITTEN}");
    assert_eq!(links[0].key.kind, LinkKind::ReleaseNamesPage, "{WRITTEN}");
    assert_eq!(links[0].roles, [PublisherRole::Artist], "{WRITTEN}");
    assert_eq!(links[0].confirmed_at, None, "{WRITTEN}");

    // Music Index does not give the link. The hosted file of the release does.
    s.problem_page("/v1/feed-problems?guid=outside", &[], None);
    let claim = format!(
        "<podcast:publisher><podcast:remoteItem rel=\"artist\" feedGuid=\"{guid}\"/></podcast:publisher>"
    );
    s.release_xml("/drive.xml", "outside", "music", &claim);
    let view = inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap();
    assert_eq!(view.confirmed.len(), 1, "{WRITTEN}");
}

#[test]
fn a_write_keeps_the_request_of_a_stored_link_and_adds_only_new_links() {
    let mut s = Setup::new();
    let page = s.feed("artist.xml", "publisher");
    let item = s.verified("outside", "/drive.xml");
    s.add(page, &[], std::slice::from_ref(&item)).unwrap();
    s.write(page);
    let database = rusqlite::Connection::open(s.dir.path().join("collection.sqlite")).unwrap();
    database
        .execute(
            "UPDATE outgoing_links SET requested_at=5, requested_way='Email', confirmed_at=?1",
            [i64::MAX],
        )
        .unwrap();

    // A link that the written copy has already makes no row.
    database
        .execute("CREATE TABLE saved AS SELECT * FROM outgoing_links", [])
        .unwrap();
    database.execute("DELETE FROM outgoing_links", []).unwrap();
    s.start(page);
    pipeline::edit_draft(&s.collection, page, |feed| {
        feed.title = Some("New title".into());
    })
    .unwrap();
    s.write(page);
    assert!(s.stored().is_empty(), "{WRITTEN}");
    database
        .execute("INSERT INTO outgoing_links SELECT * FROM saved", [])
        .unwrap();

    // A link that returns keeps its request. A changed role removes the
    // confirmation.
    for role in ["", "label"] {
        s.start(page);
        pipeline::edit_draft(&s.collection, page, |feed| feed.remote_items.clear()).unwrap();
        s.write(page);
        s.start(page);
        s.add(page, &[], std::slice::from_ref(&item)).unwrap();
        if !role.is_empty() {
            pipeline::edit_draft(&s.collection, page, |feed| {
                feed.remote_items[0].value.rel = Some(role.into());
            })
            .unwrap();
        }
        s.write(page);
        let links = s.stored();
        assert_eq!(links.len(), 1, "{WRITTEN}");
        assert_eq!(links[0].requested_at, Some(5), "{WRITTEN}");
        assert_eq!(
            links[0].requested_way.as_deref(),
            Some("Email"),
            "{WRITTEN}"
        );
        assert_eq!(
            links[0].confirmed_at.is_some(),
            role.is_empty(),
            "{WRITTEN}"
        );
    }
}

#[test]
fn the_first_write_of_an_imported_feed_stores_only_the_new_link() {
    let mut s = Setup::new();
    let page = s.feed("artist.xml", "publisher");
    let old = s.verified("old", "/old.xml");
    s.add(page, &[], &[old]).unwrap();
    s.write(page);
    // An imported feed has no written copy. Its base has the old link.
    let database = rusqlite::Connection::open(s.dir.path().join("collection.sqlite")).unwrap();
    database
        .execute_batch("DELETE FROM outgoing_links; UPDATE feed_writes SET written_xml=NULL;")
        .unwrap();
    s.start(page);
    let new = s.verified("new", "/new.xml");
    s.add(page, &[], &[new]).unwrap();
    s.write(page);
    let links = s.stored();
    assert_eq!(links.len(), 1, "{WRITTEN}");
    assert_eq!(links[0].key.release_guid, "new", "{WRITTEN}");
}

#[test]
fn a_write_with_a_placeholder_guid_stores_no_link() {
    let mut s = Setup::new();
    let page = s.feed("artist.xml", "publisher");
    let guid = s.guid(page);
    let item = s.verified("outside", "/drive.xml");
    s.add(page, &[], &[item]).unwrap();
    for (own, count) in [("pending-1", 0), (guid.as_str(), 1)] {
        pipeline::edit_draft(&s.collection, page, |feed| {
            feed.podcast_guid = Some(own.into());
        })
        .unwrap();
        s.write(page);
        let links = s.stored();
        assert_eq!(links.len(), count, "{WRITTEN}");
        assert!(
            links.iter().all(|link| link.key.page_guid == guid),
            "{WRITTEN}"
        );
        s.start(page);
    }
}

// ---- The links of person feeds (ADR 0335 items 13, 14 and 18) ----

const PERSON_GUID: &str = "22222222-2222-4222-8222-222222222222";
const RELEASE_GUID: &str = "33333333-3333-4333-8333-333333333333";

fn credit(name: &str) -> Entry<studio_core::feed::Person> {
    Entry::new(studio_core::feed::Person {
        name: name.into(),
        ..studio_core::feed::Person::default()
    })
}

/// A release with a credit of Ann Lee on the channel and on each of two
/// tracks, a credit of Bob, and a value block.
fn credited_release(s: &mut Setup) -> FeedId {
    let id = s.feed("release.xml", "music");
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.podcast_guid = Some(RELEASE_GUID.into());
        feed.persons = vec![credit("Ann Lee"), credit("Bob")];
        feed.items = ["t1", "t2"]
            .map(|guid| {
                Entry::new(Item {
                    guid: Some(guid.into()),
                    persons: vec![credit("ann  lee")],
                    ..Item::default()
                })
            })
            .into();
        feed.values = vec![Entry::new(studio_core::feed::ValueBlock::default())];
    })
    .unwrap();
    id
}

impl Setup {
    /// The answer of `include=credit_links` for the release.
    fn credit_links(&self, rows: &[serde_json::Value]) {
        self.server.set(
            &format!("/v1/feeds/{RELEASE_GUID}?include=credit_links"),
            200,
            serde_json::to_vec(&json!({ "data": { "credit_links": rows } })).unwrap(),
        );
    }

    /// The record of the person feed in Music Index.
    fn person_record(&self) {
        self.server.set(
            &format!("/v1/feeds/{PERSON_GUID}"),
            200,
            serde_json::to_vec(&json!({
                "data": { "feed_url": self.server.url("/ann"), "title": "Ann Lee" }
            }))
            .unwrap(),
        );
    }

    /// The hosted person feed. `extra` goes into its channel.
    fn person_file(&self, guid: &str, medium: &str, title: &str, extra: &str) {
        self.server.set(
            "/ann",
            200,
            format!("<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>{title}</title><podcast:guid>{guid}</podcast:guid><podcast:medium>{medium}</podcast:medium>{extra}</channel></rss>").into_bytes(),
        );
    }
}

fn listing(item: Option<&str>) -> String {
    let item = item
        .map(|guid| format!(" itemGuid=\"{guid}\""))
        .unwrap_or_default();
    format!("<podcast:remoteItem feedGuid=\"{RELEASE_GUID}\"{item}/>")
}

/// The index row of a listing that has no credit. Its `target_medium` is the
/// medium of the release.
fn claim_link() -> serde_json::Value {
    json!({
        "work_feed_guid": RELEASE_GUID, "entity_feed_guid": PERSON_GUID, "half_a": null,
        "half_b": { "remote_feed_guid": RELEASE_GUID }, "target_medium": "music"
    })
}

fn claimed_release(s: &mut Setup, extra: &str) -> FeedId {
    let id = credited_release(s);
    s.credit_links(&[claim_link()]);
    s.person_record();
    s.person_file(PERSON_GUID, "person", "Ann Lee", extra);
    id
}

fn view(s: &Setup) -> inbox::Inbox {
    inbox::view(&s.collection, None, &s.snapshot(), Language::En).unwrap()
}

#[test]
fn inbox_shows_and_accepts_the_claim_of_a_person_feed() {
    let mut s = Setup::new();
    let id = claimed_release(&mut s, &listing(Some("t1")));
    let before = s.model(id);
    let snapshot = s.snapshot();
    let result = inbox::view(&s.collection, None, &snapshot, Language::En).unwrap();
    assert_eq!(result.count, 1);
    let link = &result.to_confirm[0];
    assert_eq!(link.key.kind, LinkKind::CreditNamesPerson);
    assert_eq!(link.key.page_guid, PERSON_GUID);
    assert_eq!(link.key.release_guid, RELEASE_GUID);
    assert_eq!(link.page.title, "Ann Lee");
    assert_eq!(
        link.sentence,
        "The person feed of Ann Lee lists release.xml."
    );
    assert_eq!(link.summary, "Person feed → your release · credit");
    assert_eq!(link.link.state_text, "claim");
    assert_eq!(link.proof, "Its hosted file lists your release.");
    assert_eq!(
        link.your_side,
        "The credit of Ann Lee on release.xml links to this person feed."
    );
    assert_eq!(
        link.accept_text,
        "Ann Lee lists this release, and apps show the credit of Ann Lee as confirmed. Accept only if this feed is the feed of the person that you credit. No payment changes."
    );
    assert_eq!(
        link.decline_text,
        "Studio writes nothing. The person feed still lists the release, but apps show it only as a claim."
    );
    assert!(link.roles.is_empty() && link.can_accept);
    assert_eq!(link.relation, Relation::Stranger);
    assert!(
        link.facts
            .contains(&"No website, no Nostr key, no person in common with you".into())
    );

    let changed = inbox::accept(
        &s.collection,
        None,
        &snapshot,
        &s.web,
        &[Acceptance {
            key: link.key.clone(),
            roles: Vec::new(),
        }],
    )
    .unwrap();
    assert_eq!(changed, [id]);
    let after = s.model(id);
    let linked = |person: &studio_core::feed::Person| {
        person.feed_guid.as_deref() == Some(PERSON_GUID)
            && person.feed_url.as_deref() == Some(s.server.url("/ann").as_str())
    };
    assert!(linked(&after.persons[0].value), "the channel credit");
    assert_eq!(after.persons[1], before.persons[1], "a different name");
    assert!(linked(&after.items[0].value.persons[0].value), "track t1");
    assert_eq!(
        after.items[1].value.persons, before.items[1].value.persons,
        "ADR 0335 item 13. A listing with an itemGuid covers that track."
    );
    assert_eq!(after.values, before.values, "no payment changes");
    assert!(view(&s).to_confirm.is_empty());
}

#[test]
fn inbox_shows_no_claim_without_a_matching_credit_or_a_proof() {
    // A different name.
    let mut s = Setup::new();
    claimed_release(&mut s, &listing(None));
    s.person_file(PERSON_GUID, "person", "Someone Else", &listing(None));
    let result = view(&s);
    assert!(result.to_confirm.is_empty() && result.not_shown.is_empty());

    // Each credit of the name has a link.
    let mut s = Setup::new();
    let id = claimed_release(&mut s, &listing(Some("t1")));
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.persons[0].value.feed_guid = Some("other".into());
        feed.items[0].value.persons[0].value.feed_url = Some("https://other.example/a".into());
    })
    .unwrap();
    assert!(view(&s).to_confirm.is_empty());

    // A person feed of the collection.
    let mut s = Setup::new();
    claimed_release(&mut s, &listing(None));
    let person = s.feed("person.xml", "person");
    pipeline::edit_draft(&s.collection, person, |feed| {
        feed.podcast_guid = Some(PERSON_GUID.to_ascii_uppercase());
    })
    .unwrap();
    assert!(view(&s).to_confirm.is_empty());
    assert_eq!(s.server.requests("/ann"), 0);

    // A hosted file with a different GUID.
    let mut s = Setup::new();
    claimed_release(&mut s, &listing(None));
    s.person_file(HELD_GUID, "person", "Ann Lee", &listing(None));
    let snapshot = s.snapshot();
    assert!(snapshot.links.is_empty());
    assert_eq!(
        snapshot.unconfirmed[0].cause,
        "The public feed does not have this link."
    );

    // A hosted file with a different medium gives no line in the log.
    let mut s = Setup::new();
    claimed_release(&mut s, &listing(None));
    s.person_file(PERSON_GUID, "publisher", "Ann Lee", &listing(None));
    let snapshot = s.snapshot();
    assert!(snapshot.links.is_empty() && snapshot.unconfirmed.is_empty());
}

#[test]
fn inbox_knows_a_person_feed_by_a_nostr_key_and_not_by_a_name() {
    let mut s = Setup::new();
    let keys = nostr_keys(7);
    let extra = format!(
        "<podcast:txt purpose=\"npub\">{}</podcast:txt>{}",
        npub(&keys),
        listing(None)
    );
    claimed_release(&mut s, &extra);
    let person = |name: &str| {
        studio_core::people::add_person(
            &s.collection,
            &studio_core::people::PersonFields {
                name: name.into(),
                nickname: String::new(),
                usual_role: String::new(),
                usual_group: String::new(),
                img: String::new(),
                href: String::new(),
                source: None,
            },
        )
        .unwrap()
    };
    person("Ann Lee");
    let friend = person("Friend");
    assert_eq!(
        view(&s).to_confirm[0].relation,
        Relation::Stranger,
        "ADR 0335 item 18. A name is no proof of a relation."
    );
    studio_core::people::add_key(&s.collection, friend, &npub(&keys)).unwrap();
    let result = view(&s);
    let link = &result.to_confirm[0];
    assert_eq!(link.relation, Relation::Known);
    assert!(
        link.facts
            .contains(&"Has a Nostr key of Friend from your People list".into()),
        "{:?}",
        link.facts
    );
}

#[test]
fn inbox_declines_and_shows_again_the_claim_of_a_person_feed() {
    let mut s = Setup::new();
    let id = claimed_release(&mut s, &listing(None));
    let before = s.model(id);
    let key = view(&s).to_confirm[0].key.clone();
    inbox::decline(&s.collection, &key, true).unwrap();
    let declined = view(&s);
    assert_eq!(declined.count, 0);
    assert_eq!(declined.not_shown[0].cause.as_deref(), Some("Declined"));
    inbox::decline(&s.collection, &key, false).unwrap();
    assert_eq!(view(&s).to_confirm.len(), 1);
    assert_eq!(s.model(id), before);
}

/// A written release whose channel credit of Ann Lee links to a person feed
/// that does not list it.
fn half_credit(s: &mut Setup, medium: &str) -> FeedId {
    let id = credited_release(s);
    let url = s.server.url("/ann");
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.persons[0].value.feed_guid = Some(PERSON_GUID.into());
        feed.persons[0].value.feed_url = Some(url.clone());
    })
    .unwrap();
    let xml = s.collection.draft(id).unwrap().unwrap().draft_xml;
    s.collection.record_feed_write(id, 1, None).unwrap();
    s.collection.record_written_xml(id, &xml).unwrap();
    s.credit_links(&[json!({
        "work_feed_guid": RELEASE_GUID, "entity_feed_guid": PERSON_GUID,
        "half_a": { "target_feed_guid": PERSON_GUID, "target_feed_url": url },
        "half_b": null, "target_medium": medium
    })]);
    s.person_record();
    s.person_file(PERSON_GUID, "person", "Ann Lee", "");
    id
}

#[test]
fn outgoing_waits_for_a_person_feed_until_it_lists_the_release() {
    let mut s = Setup::new();
    half_credit(&mut s, "publisher");
    assert!(view(&s).waiting_for_them.is_empty());

    let mut s = Setup::new();
    half_credit(&mut s, "person");
    let keys = nostr_keys(9);
    let result = view(&s);
    let link = &result.waiting_for_them[0];
    assert_eq!(link.key.kind, LinkKind::PersonListsRelease);
    assert_eq!(link.key.page_guid, PERSON_GUID);
    assert_eq!(link.page.title, "Ann Lee");
    assert_eq!(
        link.sentence,
        "release.xml credits Ann Lee with a link to this person feed."
    );
    assert_eq!(link.summary, "Person feed");
    assert_eq!(link.roles, Vec::new());

    let txt = format!(
        "<podcast:txt purpose=\"npub\">{}</podcast:txt>",
        npub(&keys)
    );
    s.person_file(PERSON_GUID, "person", "Ann Lee", &txt);
    let context = inbox::ContactContext::new(&s.collection, &s.web, &s.index);
    let contact = inbox::contact(&context, &link.key, Language::En).unwrap();
    assert_eq!(
        contact.nostr_reason.as_deref(),
        Some("Add a publisher page to release.xml to send by Nostr."),
        "ADR 0335 item 18. The key of the person feed is a contact item."
    );
    let request = serde_json::to_value(&contact.request).unwrap();
    assert_eq!(request["version"], 1);
    assert_eq!(request["feedGuid"], RELEASE_GUID);
    assert_eq!(request["otherFeedGuid"], PERSON_GUID);

    s.person_file(PERSON_GUID, "person", "Ann Lee", &listing(None));
    s.credit_links(&[]);
    let result = view(&s);
    assert!(result.waiting_for_them.is_empty());
    assert!(result.confirmed[0].confirmed_at.is_some());
}

/// Accept the first link of `snapshot`.
fn accept_first(s: &Setup, snapshot: &inbox::Snapshot) -> Result<Vec<FeedId>, inbox::InboxError> {
    inbox::accept(
        &s.collection,
        None,
        snapshot,
        &s.web,
        &[Acceptance {
            key: snapshot.links[0].key.clone(),
            roles: Vec::new(),
        }],
    )
}

/// The refusal of an accept that changes no draft.
fn refusal(s: &Setup, snapshot: &inbox::Snapshot, id: FeedId) -> String {
    let before = s.model(id);
    let message = accept_first(s, snapshot).unwrap_err().to_string();
    assert_eq!(s.model(id), before, "a refusal changes no draft");
    message
}

#[test]
fn accept_refuses_a_person_feed_that_changed_after_the_last_read() {
    const CHANGED: &str = "The person feed changed after the last read. Refresh the Inbox.";
    // The new title would link the credit of Bob.
    let mut s = Setup::new();
    let id = claimed_release(&mut s, &listing(None));
    let snapshot = s.snapshot();
    s.person_file(PERSON_GUID, "person", "Bob", &listing(None));
    assert_eq!(refusal(&s, &snapshot, id), CHANGED);

    // The new listing covers each track, and the old listing covered one.
    let mut s = Setup::new();
    let id = claimed_release(&mut s, &listing(Some("t1")));
    let snapshot = s.snapshot();
    s.person_file(PERSON_GUID, "person", "Ann Lee", &listing(None));
    assert_eq!(refusal(&s, &snapshot, id), CHANGED);
}

#[test]
fn accept_names_a_change_of_the_draft_of_the_release() {
    const CHANGED: &str =
        "The draft of release.xml changed after the last read. Refresh the Inbox.";
    // One credit of the claim got a different link.
    let mut s = Setup::new();
    let id = claimed_release(&mut s, &listing(None));
    let snapshot = s.snapshot();
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.persons[0].value.feed_guid = Some("other".into());
    })
    .unwrap();
    assert_eq!(refusal(&s, &snapshot, id), CHANGED);

    // No credit of the claim can get the link.
    let mut s = Setup::new();
    let id = claimed_release(&mut s, &listing(None));
    let snapshot = s.snapshot();
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.persons.clear();
        for item in &mut feed.items {
            item.value.persons.clear();
        }
    })
    .unwrap();
    assert_eq!(refusal(&s, &snapshot, id), CHANGED);
}

#[test]
fn accept_of_a_listing_with_no_item_guid_links_the_channel_and_each_track() {
    let mut s = Setup::new();
    let id = claimed_release(&mut s, &listing(None));
    let snapshot = s.snapshot();
    assert_eq!(accept_first(&s, &snapshot).unwrap(), [id]);
    let after = s.model(id);
    let linked = [
        &after.persons[0],
        &after.items[0].value.persons[0],
        &after.items[1].value.persons[0],
    ];
    assert!(
        linked
            .iter()
            .all(|credit| credit.value.feed_guid.as_deref() == Some(PERSON_GUID))
    );
    assert_eq!(after.persons[1].value.feed_guid, None, "a different name");
}

#[test]
fn accept_links_the_credit_of_a_live_item() {
    let mut s = Setup::new();
    let id = claimed_release(&mut s, &listing(Some("live")));
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.live_items = vec![Entry::new(LiveItem {
            status: Some("pending".into()),
            start: Some("2026-12-31T20:00:00Z".into()),
            end: Some("2026-12-31T21:00:00Z".into()),
            item: Item {
                guid: Some("live".into()),
                persons: vec![credit("Ann Lee")],
                ..Item::default()
            },
            content_links: Vec::new(),
            live_values: Vec::new(),
        })];
    })
    .unwrap();
    let snapshot = s.snapshot();
    assert_eq!(accept_first(&s, &snapshot).unwrap(), [id]);
    let after = s.model(id);
    assert_eq!(
        after.live_items[0].value.item.persons[0]
            .value
            .feed_guid
            .as_deref(),
        Some(PERSON_GUID)
    );
    assert_eq!(after.items[0].value.persons[0].value.feed_guid, None);
}

/// A written release whose credits of Ann Lee link to a person feed.
/// `channel` selects the channel credit, and `tracks` selects the credit of
/// each track. The person feed has `listings`.
fn linked_release(s: &mut Setup, channel: bool, tracks: bool, listings: &str) -> FeedId {
    let id = credited_release(s);
    let url = s.server.url("/ann");
    pipeline::edit_draft(&s.collection, id, |feed| {
        let link = |person: &mut studio_core::feed::Person| {
            person.feed_guid = Some(PERSON_GUID.into());
            person.feed_url = Some(url.clone());
        };
        if channel {
            link(&mut feed.persons[0].value);
        }
        if tracks {
            for item in &mut feed.items {
                link(&mut item.value.persons[0].value);
            }
        }
    })
    .unwrap();
    let xml = s.collection.draft(id).unwrap().unwrap().draft_xml;
    s.collection.record_feed_write(id, 1, None).unwrap();
    s.collection.record_written_xml(id, &xml).unwrap();
    s.credit_links(&[json!({
        "work_feed_guid": RELEASE_GUID, "entity_feed_guid": PERSON_GUID,
        "half_a": { "target_feed_guid": PERSON_GUID, "target_feed_url": url },
        "half_b": null, "target_medium": "person"
    })]);
    s.person_record();
    s.person_file(PERSON_GUID, "person", "Ann Lee", listings);
    id
}

#[test]
fn a_person_feed_confirms_a_row_only_when_it_lists_each_linked_credit() {
    let one = listing(Some("t1"));
    let both = format!("{one}{}", listing(Some("t2")));
    let all = listing(None);
    for (channel, tracks, listings, confirmed) in [
        (false, true, &one, false),
        (false, true, &both, true),
        (true, false, &one, false),
        (true, true, &both, false),
        (true, true, &all, true),
    ] {
        let mut s = Setup::new();
        linked_release(&mut s, channel, tracks, listings);
        let result = view(&s);
        assert_eq!(
            (result.confirmed.len(), result.waiting_for_them.len()),
            if confirmed { (1, 0) } else { (0, 1) },
            "channel {channel}, tracks {tracks}, listings {listings}"
        );
    }
}

#[test]
fn a_link_that_the_user_removed_is_not_confirmed() {
    // A credit link to a person feed.
    let mut s = Setup::new();
    let id = linked_release(&mut s, true, false, "");
    assert_eq!(view(&s).waiting_for_them.len(), 1);
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.persons[0].value.feed_guid = None;
        feed.persons[0].value.feed_url = None;
    })
    .unwrap();
    let xml = s.collection.draft(id).unwrap().unwrap().draft_xml;
    s.collection.record_written_xml(id, &xml).unwrap();
    s.person_file(PERSON_GUID, "person", "Ann Lee", &listing(None));
    let result = view(&s);
    assert!(result.waiting_for_them.is_empty() && result.confirmed.is_empty());

    // A publisher link, while Music Index still reports it as waiting.
    let mut s = Setup::new();
    let id = s.outgoing("publisher");
    assert_eq!(view(&s).waiting_for_them.len(), 1);
    pipeline::edit_draft(&s.collection, id, |feed| feed.remote_items.clear()).unwrap();
    let xml = s.collection.draft(id).unwrap().unwrap().draft_xml;
    s.collection.record_written_xml(id, &xml).unwrap();
    s.hosted(id, "outside", "/outside", "artist", true);
    let result = view(&s);
    assert!(result.waiting_for_them.is_empty() && result.confirmed.is_empty());
}

#[test]
fn a_failed_index_record_does_not_stop_the_refresh() {
    const OTHER_GUID: &str = "44444444-4444-4444-8444-444444444444";
    let mut s = Setup::new();
    claimed_release(&mut s, &listing(None));
    let mut other = claim_link();
    other["entity_feed_guid"] = json!(OTHER_GUID);
    s.credit_links(&[other, claim_link()]);
    s.server.set(
        &format!("/v1/feeds/{OTHER_GUID}"),
        503,
        b"Unavailable".to_vec(),
    );
    let snapshot = s.snapshot();
    assert_eq!(snapshot.links.len(), 1);
    assert_eq!(snapshot.unconfirmed.len(), 1);
    assert_eq!(
        snapshot.unconfirmed[0].cause,
        "Studio could not read the index record."
    );

    // A different credit of the release gives the address of the person feed.
    let mut s = Setup::new();
    let id = claimed_release(&mut s, &listing(None));
    let url = s.server.url("/ann");
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.persons[0].value.feed_guid = Some(PERSON_GUID.into());
        feed.persons[0].value.feed_url = Some(url);
    })
    .unwrap();
    s.server.set(
        &format!("/v1/feeds/{PERSON_GUID}"),
        503,
        b"Unavailable".to_vec(),
    );
    let snapshot = s.snapshot();
    assert_eq!(snapshot.links.len(), 1);
    assert!(snapshot.unconfirmed.is_empty());
}

#[test]
fn a_refresh_reads_each_person_feed_one_time() {
    const OTHER_RELEASE: &str = "55555555-5555-4555-8555-555555555555";
    let mut s = Setup::new();
    linked_release(&mut s, true, false, "");
    let id = s.feed("other.xml", "music");
    pipeline::edit_draft(&s.collection, id, |feed| {
        feed.podcast_guid = Some(OTHER_RELEASE.into());
        feed.persons = vec![credit("Ann Lee")];
    })
    .unwrap();
    s.server.set(
        &format!("/v1/feeds/{OTHER_RELEASE}?include=credit_links"),
        200,
        serde_json::to_vec(&json!({ "data": { "credit_links": [{
            "work_feed_guid": OTHER_RELEASE, "entity_feed_guid": PERSON_GUID, "half_a": null,
            "half_b": { "remote_feed_guid": OTHER_RELEASE }, "target_medium": "music"
        }] } }))
        .unwrap(),
    );
    s.person_file(
        PERSON_GUID,
        "person",
        "Ann Lee",
        &format!("<podcast:remoteItem feedGuid=\"{OTHER_RELEASE}\"/>"),
    );
    let result = view(&s);
    assert_eq!(result.to_confirm.len(), 1);
    assert_eq!(result.waiting_for_them.len(), 1);
    assert_eq!(s.server.requests(&format!("/v1/feeds/{PERSON_GUID}")), 1);
    assert_eq!(s.server.requests("/ann"), 1);
}

#[test]
fn a_publisher_record_of_music_index_is_no_claim_and_gets_no_read() {
    let mut s = Setup::new();
    claimed_release(&mut s, &listing(None));
    s.server.set(
        &format!("/v1/feeds/{PERSON_GUID}"),
        200,
        serde_json::to_vec(&json!({
            "data": { "feed_url": s.server.url("/ann"), "raw_medium": "publisher" }
        }))
        .unwrap(),
    );
    let snapshot = s.snapshot();
    assert!(snapshot.links.is_empty() && snapshot.unconfirmed.is_empty());
    assert_eq!(s.server.requests("/ann"), 0);
}

#[test]
fn a_release_that_studio_read_and_never_wrote_gets_a_claim() {
    let mut s = Setup::new();
    let id = s
        .collection
        .add_feed(Some(&s.server.url("/release.xml")), None)
        .unwrap();
    let xml = format!(
        "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Old</title><podcast:guid>{RELEASE_GUID}</podcast:guid><podcast:medium>music</podcast:medium><podcast:person>Ann Lee</podcast:person></channel></rss>"
    );
    let feed = Feed::read(&Document::parse_bytes(xml.as_bytes()).unwrap()).unwrap();
    let version = Version::new("read");
    s.collection.record_state(id, &feed, &version).unwrap();
    s.collection
        .add_snapshot(id, &version, xml.as_bytes())
        .unwrap();
    s.credit_links(&[claim_link()]);
    s.person_record();
    s.person_file(PERSON_GUID, "person", "Ann Lee", &listing(None));
    let result = view(&s);
    assert_eq!(result.to_confirm.len(), 1);
    let link = &result.to_confirm[0];
    assert_eq!(link.feed_id(), id);
    // The feed is on no file host, so Studio cannot accept the link.
    assert!(!link.can_accept);
    assert_eq!(
        link.blocked_by.as_deref(),
        Some("Old is not on a connected file host, so Studio cannot add the link.")
    );
}

#[test]
fn an_outgoing_row_goes_with_its_release() {
    for person in [true, false] {
        let mut s = Setup::new();
        let id = if person {
            linked_release(&mut s, true, false, "")
        } else {
            s.outgoing("music")
        };
        assert_eq!(view(&s).waiting_for_them.len(), 1);
        s.collection.delete_feed(id).unwrap();
        assert_eq!(view(&s).waiting_for_them.len(), 0, "person {person}");
    }
}

#[test]
fn an_index_error_keeps_the_title_of_an_outgoing_person_row() {
    let mut s = Setup::new();
    linked_release(&mut s, true, false, "");
    let record = format!("/v1/feeds/{PERSON_GUID}");
    let body = json!({ "data": { "feed_url": s.server.url("/ann"), "title": "Ann Lee Music" } });
    s.server
        .set(&record, 200, serde_json::to_vec(&body).unwrap());
    assert_eq!(view(&s).waiting_for_them[0].page.title, "Ann Lee Music");
    s.server.set(&record, 503, b"Unavailable".to_vec());
    assert_eq!(view(&s).waiting_for_them[0].page.title, "Ann Lee Music");
}
