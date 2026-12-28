//! Person feed drafts and credit links on a local file host.

use musicindex_language::Language;
use studio_core::change_set::{self, Cause, Outcome, RecipientKey};
use studio_core::collection::{Collection, ConnectorId, DraftRow, FeedId, PublisherRole};
use studio_core::connector::{
    Connector, Expected, LocalFolder, ManualHost, ManualHostConfig, Version,
};
use studio_core::feed::Feed;
use studio_core::inventory::Hosts;
use studio_core::keysend::{Lookup, LookupStatus};
use studio_core::library::Library;
use studio_core::move_link::ScriptedReader;
use studio_core::musicindex::MusicIndex;
use studio_core::people::{self, LinkEvidence, PageMarker, Person, PersonFields, PersonId};
use studio_core::person_feed::{self, FeedLink, MakePersonFeed, PersonFeedChange, Section};
use studio_core::pipeline::{self, AddressCheck, PipelineError, PipelineErrorKind};
use studio_core::testing::TestServer;
use studio_core::web::Web;
use studio_core::xml::Document;

const ANN: &str = r#"<podcast:person role="vocalist" group="music">Ann</podcast:person>"#;
const VALUE: &str = "<podcast:value method='keysend' type='lightning'><podcast:valueRecipient split='75' address='node' type='node'/></podcast:value>";

struct Studio {
    dir: tempfile::TempDir,
    collection: Collection,
    library: Library,
    host: LocalFolder,
    host_id: ConnectorId,
    person: PersonId,
}

fn xml(name: &str, medium: &str, children: &str) -> String {
    format!(
        r#"<rss version="2.0" xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>{name}</title><podcast:guid>{name}-guid</podcast:guid><podcast:medium>{medium}</podcast:medium>{children}</channel></rss>"#
    )
}

fn parse(bytes: &[u8]) -> Feed {
    Feed::read(&Document::parse_bytes(bytes).unwrap()).unwrap()
}

impl Studio {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let collection = Collection::open_in_memory().unwrap();
        let host = LocalFolder::new(
            dir.path().join("host"),
            Some("https://music.example".into()),
        );
        std::fs::create_dir(dir.path().join("host")).unwrap();
        let host_id = collection
            .add_connector(LocalFolder::KIND, "Home folder", &host.config(), None)
            .unwrap();
        let person = people::add_person(
            &collection,
            &PersonFields {
                name: "Ann".into(),
                img: "https://music.example/ann.jpg".into(),
                href: "https://music.example/ann".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        collection
            .set_setting(
                "library_root",
                &serde_json::json!(dir.path().join("library")),
            )
            .unwrap();
        Self {
            dir,
            collection,
            library,
            host,
            host_id,
            person,
        }
    }

    fn add(&mut self, name: &str, medium: &str, children: &str) -> FeedId {
        let path = format!("{name}.xml");
        let xml = xml(name, medium, children);
        self.host
            .write(&path, xml.as_bytes(), &Expected::Absent)
            .unwrap();
        let id = self
            .collection
            .add_feed(
                self.host.public_url(&path).as_deref(),
                Some((self.host_id, &path)),
            )
            .unwrap();
        self.collection.set_feed_folder(id, name).unwrap();
        pipeline::refresh(&mut self.collection, &self.host, id).unwrap();
        id
    }

    fn page(&mut self, name: &str, children: &str) -> FeedId {
        let id = self.add(name, "publisher", children);
        self.collection
            .set_publisher_roles(id, &[PublisherRole::Artist], true)
            .unwrap();
        people::add_member(&self.collection, self.person, id).unwrap();
        id
    }

    fn person(&self) -> Person {
        people::person(&self.collection, self.person).unwrap()
    }

    fn start(&self, id: FeedId) -> Result<(), String> {
        pipeline::start_draft(&self.collection, &self.host, id)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// Read the model of the file on the host.
    fn hosted(&self, id: FeedId) -> Feed {
        let path = self.collection.feed(id).unwrap().path.unwrap();
        parse(&self.host.read(&path).unwrap().unwrap().bytes)
    }

    /// Remove the copy that `add` saved, so that Studio has no copy of the feed.
    fn forget_copy(&self, id: FeedId) {
        let row = self.collection.feed(id).unwrap();
        let file = self.library.path(&row.folder.unwrap(), &row.path.unwrap());
        std::fs::remove_file(file).unwrap();
    }

    fn request(&self, releases: Vec<FeedId>) -> MakePersonFeed {
        MakePersonFeed {
            confirmed: true,
            host: self.host_id,
            path: "ann.xml".into(),
            revision: person_feed::sheet_values(&self.collection, &self.person(), Language::En)
                .unwrap()
                .revision,
            picture: false,
            websites: Vec::new(),
            npubs: Vec::new(),
            member_pages: Vec::new(),
            releases,
            payment: false,
        }
    }

    fn make(&self, request: &MakePersonFeed) -> change_set::ChangeSet {
        person_feed::make_person_feed(
            &self.collection,
            &mut |id| self.start(id),
            self.person,
            request,
            &self.host,
            Language::En,
        )
        .unwrap()
    }

    fn add_credit(&self, release: FeedId) -> change_set::ChangeSet {
        person_feed::add_to_person_feed(
            &self.collection,
            &mut |id| self.start(id),
            self.person,
            release,
        )
        .unwrap()
    }

    fn draft(&self, id: FeedId) -> Feed {
        pipeline::draft_model(&self.collection, id).unwrap().0
    }

    fn write(&mut self, id: FeedId) {
        self.try_write(id).unwrap();
    }

    fn try_write(&mut self, id: FeedId) -> Result<Version, PipelineError> {
        let mut hosts = Hosts::default();
        hosts.insert(self.host_id, Box::new(self.host.clone()));
        let diff = pipeline::diff(&self.collection, &hosts, &self.library, id).unwrap();
        pipeline::write_draft(
            &mut self.collection,
            &hosts,
            &self.library,
            &LocalAddress,
            &ScriptedReader::empty(),
            id,
            &diff.id,
        )
    }

    fn discard(&self, set: i64) {
        change_set::discard_change_set(&self.collection, set).unwrap();
    }
}

struct LocalAddress;

impl AddressCheck for LocalAddress {
    fn check(&self, _url: &str) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn confirmation_is_required_and_the_record_keeps_the_text_and_time() {
    let studio = Studio::new();
    let mut request = studio.request(Vec::new());
    request.confirmed = false;
    let error = person_feed::make_person_feed(
        &studio.collection,
        &mut |_| panic!("Started a draft"),
        studio.person,
        &request,
        &studio.host,
        Language::En,
    )
    .unwrap_err();
    assert!(error.to_string().contains("Confirm permission"));
    assert_eq!(studio.collection.feeds().unwrap(), []);
    request.confirmed = true;
    let set = studio.make(&request);
    let record = person_feed::person_feed(&studio.collection, studio.person)
        .unwrap()
        .unwrap();
    assert_eq!(record.feed_id, set.feeds[0].feed_id);
    assert_eq!(
        record.confirmation,
        "I am Ann, or Ann asked me to keep their feed."
    );
    assert!(record.confirmed_at > 0);
    assert!(matches!(
        people::page_markers(&studio.collection, &studio.person(), Language::En).unwrap().as_slice(),
        [PageMarker::PersonFeed { feed_id, text }] if *feed_id == record.feed_id && text == "Person feed"
    ));
}

#[test]
fn half_a_keeps_other_credits_and_value_bytes_and_half_b_lists_the_channel() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", &format!(
        r#"{ANN}<podcast:person feedGuid="other-guid">Ann</podcast:person><podcast:person>Ben</podcast:person>{VALUE}<item><guid>track</guid>{ANN}{VALUE}</item>"#
    ));
    let set = studio.make(&studio.request(vec![release]));
    assert!(!set.feeds[0].had_draft);
    let id = set.feeds[0].feed_id;
    let person = studio.draft(id);
    assert_eq!(person.medium.as_deref(), Some("person"));
    assert!(person.podcast_guid.is_some());
    assert_eq!(person.items, []);
    assert_eq!(person.values, []);
    assert!(person.author.is_none());
    assert!(person.explicit.is_none());
    assert_eq!(person.remote_items.len(), 1);
    let listing = &person.remote_items[0].value;
    assert_eq!(listing.feed_guid.as_deref(), Some("Album-guid"));
    assert!(listing.item_guid.is_none());
    assert_eq!(listing.role.as_deref(), Some("vocalist"));
    assert_eq!(listing.group.as_deref(), Some("music"));
    let model = studio.draft(release);
    for credit in [
        &model.persons[0].value,
        &model.items[0].value.persons[0].value,
    ] {
        assert_eq!(credit.feed_guid, person.podcast_guid);
        assert_eq!(
            credit.feed_url,
            studio.collection.feed(id).unwrap().public_url
        );
    }
    assert_eq!(
        model.persons[1].value.feed_guid.as_deref(),
        Some("other-guid")
    );
    assert!(model.persons[2].value.feed_guid.is_none());
    let bytes = studio.collection.draft(release).unwrap().unwrap().draft_xml;
    assert_eq!(String::from_utf8(bytes).unwrap().matches(VALUE).count(), 2);
}

#[test]
fn track_and_live_credits_give_item_links_and_a_missing_guid_lists_the_release() {
    let mut studio = Studio::new();
    let scoped = studio.add("Scoped", "music", &format!(
        r#"<item><guid>first</guid>{ANN}</item><item><guid>second</guid>{ANN}</item><podcast:liveItem status="ended"><guid>live</guid>{ANN}</podcast:liveItem>"#
    ));
    let no_guid = studio.add(
        "NoGuid",
        "music",
        &format!(
            "<item><guid>first</guid>{ANN}</item><item><podcast:person>Ann</podcast:person></item>"
        ),
    );
    let set = studio.make(&studio.request(vec![scoped, no_guid]));
    let person = studio.draft(set.feeds[0].feed_id);
    let items: Vec<_> = person
        .remote_items
        .iter()
        .map(|item| item.value.item_guid.as_deref())
        .collect();
    assert_eq!(items, [Some("first"), Some("second"), Some("live"), None]);
    let full = &person.remote_items[3].value;
    assert_eq!(full.feed_guid.as_deref(), Some("NoGuid-guid"));
    assert!(full.role.is_none() && full.group.is_none());
    for (_, credit) in studio.draft(scoped).credit_places() {
        assert_eq!(credit.feed_guid, person.podcast_guid);
        assert!(credit.feed_url.is_some());
    }
}

#[test]
fn role_and_group_require_agreement_in_the_scope() {
    let mut studio = Studio::new();
    let release = studio.add(
        "Album",
        "music",
        &format!(r#"{ANN}<podcast:person role="vocalist" group="production">Ann</podcast:person>"#),
    );
    let unnamed = studio.add("NoRole", "music", "<podcast:person>Ann</podcast:person>");
    let set = studio.make(&studio.request(vec![release, unnamed]));
    let listings = studio.draft(set.feeds[0].feed_id).remote_items;
    assert_eq!(listings.len(), 2);
    for (listing, guid) in listings.iter().zip(["Album-guid", "NoRole-guid"]) {
        assert_eq!(listing.value.feed_guid.as_deref(), Some(guid));
        assert!(listing.value.role.is_none() && listing.value.group.is_none());
    }
}

#[test]
fn a_release_with_no_model_uses_its_recorded_version_or_is_unread() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", ANN);
    studio.forget_copy(release);
    let sheet = |studio: &Studio| {
        person_feed::sheet_values(&studio.collection, &studio.person(), Language::En).unwrap()
    };

    let values = sheet(&studio);
    assert_eq!(values.releases, []);
    assert_eq!(values.unread, ["Album"]);
    let state = person_feed::credit_link_states(&studio.collection, &studio.person(), Language::En)
        .unwrap();
    let message = "ADR 0335 item 12. Give a link state for an indexed credit with no copy.";
    assert_eq!(state[0].state.label, "Not read", "{message}");
    assert_eq!(
        state[0].state.help_text, "Studio cannot read a copy of this feed.",
        "{message}"
    );

    let old = xml("Album", "music", "").into_bytes();
    studio.collection.set_feed_folder(release, "album").unwrap();
    std::fs::create_dir(studio.library.path("album", "")).unwrap();
    std::fs::write(studio.library.path("album", "Album.xml"), &old).unwrap();
    let values = sheet(&studio);
    assert_eq!(
        values.unread,
        ["Album"],
        "ADR 0335 item 5. Refuse a copy with an older content version."
    );
    let states =
        person_feed::credit_link_states(&studio.collection, &studio.person(), Language::En)
            .unwrap();
    assert_eq!(
        states[0].state.label, "Not read",
        "ADR 0335 item 12. Use the index when the folder copy is older."
    );
    studio
        .collection
        .record_state(
            release,
            &studio.hosted(release),
            &Version::new("opaque-version"),
        )
        .unwrap();
    studio.collection.set_feed_folder(release, "album").unwrap();
    assert!(
        sheet(&studio).unread.is_empty(),
        "Keep a local copy when the version cannot be compared with its bytes."
    );
    pipeline::refresh(&mut studio.collection, &studio.host, release).unwrap();

    let row = studio.collection.feed(release).unwrap();
    let file = studio.host.read(row.path.as_deref().unwrap()).unwrap();
    studio
        .collection
        .add_snapshot(release, &row.last_version.unwrap(), &file.unwrap().bytes)
        .unwrap();
    std::fs::write(studio.library.path("album", "Album.xml"), &old).unwrap();
    let values = sheet(&studio);
    assert_eq!(
        values.releases.first().map(|row| row.feed_id),
        Some(release),
        "ADR 0335 item 5. Prefer the current recorded version to an older local copy."
    );
    assert_eq!(values.unread.len(), 0);
    let linked = studio.add(
        "Linked",
        "music",
        r#"<podcast:person feedGuid="outside-person" role="vocalist">Ann</podcast:person>"#,
    );
    studio.forget_copy(linked);
    let states =
        person_feed::credit_link_states(&studio.collection, &studio.person(), Language::En)
            .unwrap();
    let state = states.iter().find(|state| state.feed_id == linked).unwrap();
    assert_eq!(
        state.state.label, "Claim",
        "ADR 0335 item 12. Use a link that the index already records."
    );
}

#[test]
fn member_pages_get_one_channel_credit_and_a_member_listing() {
    let mut studio = Studio::new();
    let band = studio.page("Band", "");
    let credited = studio.page("Credited", ANN);
    let no_role = studio.page("NoRole", "<podcast:person>Ann</podcast:person>");
    let mut request = studio.request(Vec::new());
    request.member_pages = vec![band, credited, no_role];
    let sheet =
        person_feed::sheet_values(&studio.collection, &studio.person(), Language::En).unwrap();
    assert_eq!(
        sheet
            .member_pages
            .iter()
            .map(|page| page.role.as_deref())
            .collect::<Vec<_>>(),
        [Some("band member"), Some("vocalist"), None]
    );
    assert_eq!(sheet.member_pages[0].group.as_deref(), Some("music"));
    assert_eq!(sheet.member_pages[0].group_hint, None);
    let list = person_feed::write_list(
        &studio.collection,
        &studio.person(),
        &request,
        &studio.host,
        Language::En,
    )
    .unwrap();
    assert_eq!(
        list.lines,
        [
            "A new feed: Ann (person)",
            "Band: Ann as a band member",
            "Credited: the credit of Ann gets the address of the person feed.",
            "NoRole: the credit of Ann gets the address of the person feed."
        ]
    );
    let set = studio.make(&request);
    let person = studio.draft(set.feeds[0].feed_id);
    for listing in &person.remote_items {
        assert_eq!(listing.value.rel.as_deref(), Some("member"));
        assert_eq!(listing.value.medium.as_deref(), Some("publisher"));
        assert!(listing.value.feed_guid.is_some());
        assert!(listing.value.feed_url.is_some());
    }
    assert_eq!(person.remote_items.len(), 3);
    for (id, role) in [
        (band, Some("band member")),
        (credited, Some("vocalist")),
        (no_role, None),
    ] {
        let page = studio.draft(id);
        assert_eq!(page.persons.len(), 1);
        assert_eq!(page.persons[0].value.role.as_deref(), role);
        assert_eq!(page.persons[0].value.feed_guid, person.podcast_guid);
        assert!(page.persons[0].value.feed_url.is_some());
    }
}

#[test]
fn a_member_group_changes_the_sheet_revision() {
    let mut studio = Studio::new();
    let page = studio.page("Band", "");
    let set_group = |group: &str| {
        people::change_person(
            &studio.collection,
            studio.person,
            &PersonFields {
                name: "Ann".into(),
                usual_role: "Editor".into(),
                usual_group: group.into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
    };
    set_group("Writing");
    let mut request = studio.request(Vec::new());
    request.member_pages = vec![page];
    set_group("Video Post-Production");
    let sheet =
        person_feed::sheet_values(&studio.collection, &studio.person(), Language::En).unwrap();
    let message =
        "ADR 0335 items 5 and 9. Show the effective member group and refuse a stale group.";
    assert_eq!(
        sheet.member_pages[0].group.as_deref(),
        Some("video post-production"),
        "{message}"
    );
    assert_eq!(
        sheet.member_pages[0].group_hint.as_deref(),
        Some("Video Post-Production"),
        "{message}"
    );
    let error = person_feed::make_person_feed(
        &studio.collection,
        &mut |id| studio.start(id),
        studio.person,
        &request,
        &studio.host,
        Language::En,
    )
    .unwrap_err();
    assert_eq!(
        error.kind(),
        PipelineErrorKind::PersonFeedSheetChanged,
        "{message}"
    );
}

#[test]
fn busy_feeds_and_failed_starts_get_neither_half() {
    let mut studio = Studio::new();
    let busy = studio.add("Busy", "music", ANN);
    let failed = studio.add("Failed", "music", ANN);
    let operation = change_set::PersonOperation::Correct {
        key: None,
        payment: false,
        picture: true,
        website: false,
        role: false,
        other_payees: false,
    };
    change_set::make_person_change_set(
        &studio.collection,
        &mut |id| studio.start(id),
        studio.person,
        &operation,
        &[busy],
    )
    .unwrap();
    let busy_snapshot = studio.collection.draft(busy).unwrap();
    let request = studio.request(vec![busy, failed]);
    let set = person_feed::make_person_feed(
        &studio.collection,
        &mut |id| {
            studio.start(id)?;
            Err("The host is unavailable.".into())
        },
        studio.person,
        &request,
        &studio.host,
        Language::En,
    )
    .unwrap();
    assert_eq!(studio.draft(set.feeds[0].feed_id).remote_items, []);
    assert_eq!(studio.collection.draft(busy).unwrap(), busy_snapshot);
    assert!(matches!(
        set.feeds
            .iter()
            .find(|row| row.feed_id == busy)
            .unwrap()
            .outcome,
        Outcome::NotChanged {
            cause: Cause::InOpenChangeSet,
            ..
        }
    ));
    assert!(studio.collection.draft(failed).unwrap().is_none());
}

#[test]
fn an_invalid_draft_of_one_feed_does_not_stop_the_page_of_a_person() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", ANN);
    let broken = studio.add("Broken", "music", ANN);
    let band = studio.page("Band", "");
    let label = studio.page("Label", "");
    let mut request = studio.request(vec![release]);
    request.member_pages = vec![band];
    studio.make(&request);
    for id in [broken, label] {
        studio
            .collection
            .save_draft(
                id,
                &DraftRow {
                    base_version: None,
                    base_xml: vec![],
                    draft_xml: b"<rss><channel>".to_vec(),
                },
            )
            .unwrap();
    }
    let section = person_feed::section(&studio.collection, studio.person, Language::En).unwrap();
    assert!(
        matches!(section, Section::PersonFeed { pages, .. } if pages.len() == 1 && pages[0].title.as_deref() == Some("Band"))
    );
    let (_, states) =
        person_feed::credits(&studio.collection, &studio.person(), Language::En).unwrap();
    let label_of = |id| {
        states
            .iter()
            .find(|state| state.feed_id == id)
            .unwrap()
            .state
            .label
            .as_str()
    };
    assert_eq!(label_of(broken), "Not read");
    assert_ne!(label_of(release), "Not read");
    let sheet =
        person_feed::sheet_values(&studio.collection, &studio.person(), Language::En).unwrap();
    assert_eq!(sheet.unread, ["Broken"]);
}

#[test]
fn an_invalid_draft_in_the_middle_rolls_back_the_feed_record_and_drafts() {
    let mut studio = Studio::new();
    let first = studio.add("First", "music", ANN);
    let second = studio.add("Second", "music", ANN);
    let result = person_feed::make_person_feed(
        &studio.collection,
        &mut |id| {
            if id == second {
                studio
                    .collection
                    .save_draft(
                        id,
                        &DraftRow {
                            base_version: None,
                            base_xml: vec![],
                            draft_xml: b"invalid".to_vec(),
                        },
                    )
                    .unwrap();
                Ok(())
            } else {
                studio.start(id)
            }
        },
        studio.person,
        &studio.request(vec![first, second]),
        &studio.host,
        Language::En,
    );
    assert!(result.is_err());
    assert_eq!(studio.collection.feeds().unwrap().len(), 2);
    assert_eq!(studio.collection.change_set_rows().unwrap(), []);
    assert!(
        person_feed::person_feed(&studio.collection, studio.person)
            .unwrap()
            .is_none()
    );
    for id in [first, second] {
        assert!(studio.collection.draft(id).unwrap().is_none());
    }
}

#[test]
fn discard_removes_the_new_feed_only_before_any_write() {
    for written in [None, Some(false), Some(true)] {
        let mut studio = Studio::new();
        let release = studio.add("Album", "music", ANN);
        studio.start(release).unwrap();
        let before = studio.collection.draft(release).unwrap();
        let set = studio.make(&studio.request(vec![release]));
        let person_feed_id = set.feeds[0].feed_id;
        let refusal = people::remove_feed(&studio.collection, person_feed_id).unwrap_err();
        assert_eq!(
            refusal.change_set_id(),
            Some(set.id),
            "ADR 0335 item 8. Refuse separate removal while the release names the new person feed."
        );
        assert_eq!(
            refusal.to_string(),
            "This person feed is part of open changes. Discard those changes first."
        );
        if written == Some(true) {
            studio.write(person_feed_id);
        } else if written == Some(false) {
            let before = studio.host.read("Album.xml").unwrap().unwrap().bytes;
            let refused = studio.try_write(release).unwrap_err();
            let message = "ADR 0335 item 8. Refuse the release write before the person feed write.";
            assert_eq!(
                refused.kind(),
                PipelineErrorKind::PersonFeedNotWritten,
                "{message}"
            );
            assert_eq!(
                refused.to_string(),
                "Write the person feed of Ann first.",
                "{message}"
            );
            assert_eq!(
                studio.host.read("Album.xml").unwrap().unwrap().bytes,
                before,
                "{message}"
            );
        }
        studio.discard(set.id);
        let record = person_feed::person_feed(&studio.collection, studio.person).unwrap();
        assert_eq!(record.is_some(), written == Some(true));
        assert_eq!(
            studio.collection.feed(person_feed_id).is_ok(),
            written == Some(true)
        );
        assert!(studio.collection.draft(person_feed_id).unwrap().is_none());
        assert_eq!(studio.collection.draft(release).unwrap(), before);
    }
}

#[test]
fn a_release_requires_the_person_feed_after_people_removal_or_merge() {
    for merge in [false, true] {
        let mut studio = Studio::new();
        let release = studio.add("Album", "music", ANN);
        let set = studio.make(&studio.request(vec![release]));
        let target = set.feeds[0].feed_id;
        if merge {
            let other = people::add_person(
                &studio.collection,
                &PersonFields {
                    name: "Bea".into(),
                    ..PersonFields::default()
                },
            )
            .unwrap();
            let other_feed = studio.add("Bea", "person", "");
            person_feed::set_person_feed(&studio.collection, other, other_feed, "Bea asked me.")
                .unwrap();
            people::merge_people(&studio.collection, other, studio.person).unwrap();
        } else {
            people::remove_person(&studio.collection, studio.person).unwrap();
        }
        assert_eq!(
            person_feed::person_of_feed(&studio.collection, target).unwrap(),
            None
        );
        pipeline::edit_draft(&studio.collection, target, |model| {
            model.title = Some("About Ann".into());
        })
        .unwrap();
        let error = studio.try_write(release).unwrap_err();
        let message =
            "ADR 0335 items 8, 22 and 23. Use the open change set after the People link is gone.";
        assert_eq!(
            error.kind(),
            PipelineErrorKind::PersonFeedNotWritten,
            "{message}"
        );
        assert_eq!(
            error.to_string(),
            "Write the person feed of About Ann first.",
            "{message}"
        );
        studio.write(target);
        studio.write(release);
    }
}

#[test]
fn a_hosted_release_that_names_an_unwritten_person_feed_can_be_deleted() {
    let mut studio = Studio::new();
    let target = studio.make(&studio.request(Vec::new())).feeds[0].feed_id;
    let guid = studio.draft(target).podcast_guid.unwrap();
    let release = studio.add(
        "Album",
        "music",
        &format!(r#"<podcast:person feedGuid="{guid}">Ann</podcast:person>"#),
    );
    let mut hosts = Hosts::default();
    hosts.insert(studio.host_id, Box::new(studio.host.clone()));
    studio_core::feed_delete::start_delete_draft(
        &studio.collection,
        &hosts,
        &studio.library,
        release,
        false,
    )
    .unwrap();
    studio
        .try_write(release)
        .expect("ADR 0335 item 8. A feed deletion publishes no new credit link.");
    assert!(studio.host.read("Album.xml").unwrap().is_none());
}

#[test]
fn additions_restore_both_drafts_on_discard_and_leave_the_existing_feed() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", ANN);
    let created = studio.make(&studio.request(Vec::new()));
    let id = created.feeds[0].feed_id;
    studio.write(id);
    let added = studio.add_credit(release);
    let plan = added.write_plan(|feed| Some(if feed == id { "person" } else { "music" }));
    assert_eq!(
        plan.follows[&id],
        [release],
        "An existing person feed follows the releases."
    );
    assert_eq!(studio.draft(id).remote_items.len(), 1);
    assert_eq!(
        studio.draft(release).persons[0].value.feed_guid,
        studio.draft(id).podcast_guid
    );
    studio.discard(added.id);
    assert!(studio.collection.feed(id).is_ok());
    for id in [id, release] {
        assert!(studio.collection.draft(id).unwrap().is_none());
    }
}

#[test]
fn new_credits_follow_item_scope_declines_and_other_feed_links() {
    let mut studio = Studio::new();
    let album = studio.add(
        "Album",
        "music",
        &format!("<item><guid>first</guid>{ANN}</item>"),
    );
    let another = studio.add("Another", "music", ANN);
    let elsewhere = studio.add(
        "Elsewhere",
        "music",
        r#"<podcast:person feedGuid="another-feed">Ann</podcast:person>"#,
    );
    let set = studio.make(&studio.request(vec![album]));
    let person_feed_id = set.feeds[0].feed_id;
    studio.write(person_feed_id);
    studio.write(album);
    let new = || {
        person_feed::new_credits(&studio.collection, &studio.person(), Language::En)
            .unwrap()
            .rows
    };
    let rows = new();
    assert_eq!(rows.len(), 1, "{elsewhere:?}");
    assert_eq!(rows[0].feed_id, another);
    assert_eq!(
        rows[0].text, "Another credits Ann as Vocalist",
        "musicindex ADR 0162 R-LANG-10 item 4: give the role through roles::role_name in crates/core/src/person_feed.rs."
    );
    let decline = |release| person_feed::decline_credit(&studio.collection, studio.person, release);
    let invalid = decline(elsewhere).unwrap_err();
    assert_eq!(
        invalid.kind(),
        PipelineErrorKind::InvalidOperation,
        "ADR 0335 item 11. Refuse a decline for a credit that Studio does not offer."
    );
    assert!(!person_feed::is_declined(&studio.collection, studio.person, elsewhere).unwrap());
    decline(another).unwrap();
    decline(another).unwrap();
    assert_eq!(new(), []);
    studio.start(album).unwrap();
    pipeline::edit_draft(&studio.collection, album, |feed| {
        let credit = feed.items[0].value.persons[0].value.clone();
        feed.items
            .push(studio_core::feed::Entry::new(studio_core::feed::Item {
                guid: Some("second".into()),
                persons: vec![studio_core::feed::Entry::new(credit)],
                ..studio_core::feed::Item::default()
            }));
    })
    .unwrap();
    let rows = new();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].feed_id, album);
    let set = studio.add_credit(album);
    assert_eq!(studio.draft(person_feed_id).remote_items.len(), 2);
    studio.discard(set.id);
    pipeline::edit_draft(&studio.collection, album, |feed| {
        feed.items[1].value.guid = None;
    })
    .unwrap();
    studio.add_credit(album);
    let listings = studio.draft(person_feed_id).remote_items;
    assert_eq!(listings.len(), 1);
    assert!(listings[0].value.item_guid.is_none());
}

#[test]
fn credit_offers_skip_open_changes_and_agree_with_credit_states() {
    let mut studio = Studio::new();
    let another = studio.add("Another", "music", ANN);
    let set = studio.make(&studio.request(Vec::new()));
    let person_feed_id = set.feeds[0].feed_id;
    let offers = |studio: &Studio| {
        person_feed::new_credits(&studio.collection, &studio.person(), Language::En).unwrap()
    };
    assert!(
        offers(&studio).rows.is_empty(),
        "ADR 0335 item 11. Omit offers when the person feed has an open change."
    );
    studio.write(person_feed_id);
    let busy = change_set::make_person_change_set(
        &studio.collection,
        &mut |id| studio.start(id),
        studio.person,
        &change_set::PersonOperation::Correct {
            key: None,
            payment: false,
            picture: true,
            website: false,
            role: false,
            other_payees: false,
        },
        &[another],
    )
    .unwrap();
    assert!(
        offers(&studio).rows.is_empty(),
        "ADR 0335 item 11. Omit offers when the release has an open change."
    );
    studio.discard(busy.id);
    let (offers, states) =
        person_feed::credits(&studio.collection, &studio.person(), Language::En).unwrap();
    assert_eq!(offers.rows[0].feed_id, another);
    assert!(states.iter().any(|state| state.feed_id == another));
}

#[test]
fn write_list_counts_changed_rows_and_uses_the_article_of_the_member_role() {
    for release_count in [1, 2] {
        let mut studio = Studio::new();
        let releases: Vec<_> = (0..release_count)
            .map(|index| studio.add(&format!("Album{index}"), "MuSiC", ANN))
            .collect();
        studio.add("Publisher", "PUBLISHER", ANN);
        let band = studio.page("Band", "");
        people::change_person(
            &studio.collection,
            studio.person,
            &PersonFields {
                name: "Ann".into(),
                usual_role: "engineer".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        studio.start(releases[0]).unwrap();
        pipeline::edit_draft(&studio.collection, releases[0], |feed| {
            feed.title = Some("  ".into());
        })
        .unwrap();
        let sheet =
            person_feed::sheet_values(&studio.collection, &studio.person(), Language::En).unwrap();
        assert_eq!(
            sheet.release_count, release_count,
            "ADR 0335 item 5. Offer only releases in any letter case."
        );
        assert_eq!(
            sheet.releases[0].title, "Album0",
            "ADR 0335 item 5. Use the recorded title when the draft title is blank."
        );
        let mut request = studio.request(releases);
        request.member_pages = vec![band];
        let list = person_feed::write_list(
            &studio.collection,
            &studio.person(),
            &request,
            &studio.host,
            Language::En,
        )
        .unwrap();
        assert_eq!(list.count, release_count + 2);
        assert_eq!(list.lines[0], "A new feed: Ann (person)");
        let word = if release_count == 1 {
            "release"
        } else {
            "releases"
        };
        assert_eq!(
            list.lines[1],
            format!(
                "{release_count} {word}: the credit of Ann gets the address of the person feed. No split changes."
            )
        );
        assert_eq!(list.lines[2], "Band: Ann as an engineer");
        let set = studio.make(&request);
        let target = set.feeds[0].feed_id;
        let mut order = vec![target];
        order.extend(request.releases.iter().copied());
        order.push(band);
        let plan = set.write_plan(|id| {
            if id == band {
                Some("publisher")
            } else if id == target {
                Some("person")
            } else {
                Some("MuSiCl")
            }
        });
        let message =
            "ADR 0335 item 8. Order the person feed, releases and publisher pages in the core.";
        assert_eq!(plan.order, order, "{message}");
        assert_eq!(plan.requires[&band], [target], "{message}");
        assert_eq!(plan.follows[&band], request.releases, "{message}");
        assert!(!plan.follows.contains_key(&target), "{message}");
        assert_eq!(
            list.count,
            set.feeds
                .iter()
                .filter(|row| row.outcome.is_changed())
                .count()
        );
        let mut without_target = set.clone();
        without_target.feeds.retain(|row| row.feed_id != target);
        assert!(
            without_target
                .write_plan(|_| Some("music"))
                .requires
                .is_empty(),
            "Finding 255, ADR 0377 item 70. A release must not wait for a person feed with no row."
        );
    }
}

#[test]
fn section_gives_the_host_listings_and_time_of_the_first_write() {
    let mut studio = Studio::new();
    let album = studio.add("Album", "music", ANN);
    let band = studio.page("Band", "");
    assert_eq!(
        person_feed::section(&studio.collection, studio.person, Language::En).unwrap(),
        Section::NoPersonFeed
    );
    let mut request = studio.request(vec![album]);
    request.member_pages = vec![band];
    let id = studio.make(&request).feeds[0].feed_id;
    for written in [false, true] {
        if written {
            studio.write(id);
        }
        let section =
            person_feed::section(&studio.collection, studio.person, Language::En).unwrap();
        let Section::PersonFeed {
            feed_id,
            host_name,
            written_at,
            release_count,
            pages,
        } = section
        else {
            panic!("Missing person feed");
        };
        assert_eq!(feed_id, id);
        assert_eq!(host_name.as_deref(), Some("Home folder"));
        assert_eq!(written_at.is_some(), written);
        assert_eq!(release_count, 1);
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].feed_id, Some(band));
        assert_eq!(pages[0].title.as_deref(), Some("Band"));
    }
}

#[test]
fn the_sheet_shows_the_default_node_payment_account_and_type() {
    let studio = Studio::new();
    let node_account = |value: &str| RecipientKey {
        address: "ann-node".into(),
        custom_key: Some("696969".into()),
        custom_value: Some(value.into()),
    };
    let sheet =
        || person_feed::sheet_values(&studio.collection, &studio.person(), Language::En).unwrap();
    let mut revision = None;
    for account in ["first", "second"] {
        let key = node_account(account);
        people::add_wallet(
            &studio.collection,
            studio.person,
            &key,
            "node",
            LinkEvidence::User,
        )
        .unwrap();
        people::set_default_address(&studio.collection, studio.person, Some(&key)).unwrap();
        let sheet = sheet();
        assert_eq!(sheet.payment_type.as_deref(), Some("node"));
        assert_eq!(sheet.payment, Some(key));
        assert_ne!(
            revision.as_ref(),
            Some(&sheet.revision),
            "ADR 0335 item 9. A change of account changes the revision."
        );
        revision = Some(sheet.revision);
    }
}

#[test]
fn the_profile_has_selected_websites_npub_picture_and_direct_payment() {
    let studio = Studio::new();
    let npub = studio_core::nostr_events::npub_text(&"01".repeat(32)).unwrap();
    people::add_key(&studio.collection, studio.person, &npub).unwrap();
    let key = RecipientKey {
        address: "ann@music.example".into(),
        custom_key: None,
        custom_value: None,
    };
    let node = RecipientKey {
        address: "ann-node".into(),
        custom_key: None,
        custom_value: None,
    };
    people::add_wallet(
        &studio.collection,
        studio.person,
        &node,
        "node",
        LinkEvidence::User,
    )
    .unwrap();
    studio
        .collection
        .set_keysend_lookup(&Lookup {
            address: key.address.clone(),
            pubkey: Some(node.address),
            custom_key: None,
            custom_value: None,
            status: LookupStatus::Found,
            checked_at: 1,
        })
        .unwrap();
    people::set_default_address(&studio.collection, studio.person, Some(&key)).unwrap();
    people::save_person(
        &studio.collection,
        studio.person,
        &people::PersonSave {
            websites: Some(vec![
                people::PersonValue {
                    value: "https://music.example/ann".into(),
                    source: None,
                    profile: None,
                },
                people::PersonValue {
                    value: "https://ann.example".into(),
                    source: None,
                    profile: None,
                },
            ]),
            ..people::PersonSave::default()
        },
    )
    .unwrap();
    let mut request = studio.request(Vec::new());
    request.picture = true;
    request.payment = true;
    request.npubs = vec![npub.clone()];
    request.websites = vec![
        "https://music.example/ann".into(),
        "https://ann.example".into(),
    ];
    let id = studio.make(&request).feeds[0].feed_id;
    let model = studio.draft(id);
    assert_eq!(model.title.as_deref(), Some("Ann"));
    assert!(model.atom_links.iter().any(|entry| {
        entry.value.rel.as_deref() == Some("alternate")
            && entry.value.href.as_deref() == Some("https://ann.example")
    }));
    assert_eq!(model.link.as_deref(), Some("https://music.example/ann"));
    assert_eq!(
        model.image.as_deref(),
        Some("https://music.example/ann.jpg")
    );
    assert_eq!(model.txts[0].value.purpose.as_deref(), Some("npub"));
    assert_eq!(model.txts[0].value.value, npub);
    assert_eq!(model.values.len(), 1);
    assert_eq!(model.values[0].value.recipients.len(), 1);
    let recipient = &model.values[0].value.recipients[0].value;
    assert_eq!(recipient.address.as_deref(), Some(key.address.as_str()));
    assert_eq!(recipient.split.as_deref(), Some("100"));
    assert_eq!(recipient.recipient_type.as_deref(), Some("lnaddress"));
}

#[test]
fn credit_states_use_both_halves_and_respect_the_scope_and_source() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", r#"
        <item><guid>a</guid><podcast:person feedGuid="ANN-GUID" role="VOCALIST">Ann</podcast:person></item>
        <item><guid>b</guid><podcast:person feedGuid="Ann-guid" role="drums">Ann</podcast:person></item>
        <item><guid>c</guid><podcast:person feedGuid="Ann-guid">Ann</podcast:person></item>
        <item><guid>d</guid><podcast:person>Ann</podcast:person></item>
        <item><guid>e</guid><podcast:person feedGuid="outside-guid">Ann</podcast:person></item>
        <item><guid>f</guid><podcast:person>Ann</podcast:person></item>
        <item><guid>g</guid><podcast:person feedGuid="Band-guid" role="vocalist">Ann</podcast:person></item>
        <item><guid>h</guid><podcast:person feedGuid="Label-guid" role="vocalist">Ann</podcast:person></item>
    "#);
    let entity = studio.add(
        "Ann",
        "person",
        r#"
        <podcast:remoteItem feedGuid="old-guid" feedUrl="https://music.example/Album.xml" itemGuid="a" role="vocalist"/>
        <podcast:remoteItem feedGuid="Album-guid" itemGuid="b" role="vocalist"/>
        <podcast:remoteItem feedGuid="Album-guid" itemGuid="c"/>
        <podcast:remoteItem feedGuid="Album-guid" itemGuid="d"/>
    "#,
    );
    person_feed::set_person_feed(&studio.collection, studio.person, entity, "Ann asked me.")
        .unwrap();
    studio.page(
        "Band",
        r#"<podcast:remoteItem feedGuid="Album-guid" itemGuid="g" role="vocalist"/>"#,
    );
    let label = studio.add(
        "Label",
        "publisher",
        r#"<podcast:remoteItem feedGuid="Album-guid" itemGuid="h" role="vocalist"/>"#,
    );
    studio
        .collection
        .set_publisher_roles(label, &[PublisherRole::Label], true)
        .unwrap();
    let states =
        person_feed::credit_link_states(&studio.collection, &studio.person(), Language::En)
            .unwrap();
    assert!(states.iter().all(|row| row.feed_id == release));
    let states: Vec<_> = states
        .iter()
        .map(|row| (row.state.label.as_str(), row.source.as_deref()))
        .collect();
    assert_eq!(
        states,
        [
            ("Confirmed", Some("person feed")),
            ("Role from the release", Some("person feed")),
            ("Role from the release", Some("person feed")),
            ("Claim", Some("person feed")),
            ("Claim", None),
            ("Name", None),
            ("Confirmed", Some("artist page")),
            ("Confirmed", Some("label page")),
        ]
    );
}

#[test]
fn a_feed_without_an_address_gets_guid_links_until_studio_can_fill_the_address() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", ANN);
    studio.host = LocalFolder::new(studio.dir.path().join("host"), None);
    let id = studio.make(&studio.request(vec![release])).feeds[0].feed_id;
    let guid = studio.draft(id).podcast_guid.unwrap();
    let draft = studio.draft(release);
    assert_eq!(
        draft.persons[0].value.feed_guid.as_deref(),
        Some(guid.as_str())
    );
    assert!(draft.persons[0].value.feed_url.is_none());
    pipeline::edit_draft(&studio.collection, release, |feed| {
        feed.persons[0].value.feed_guid = Some(guid.to_uppercase());
    })
    .unwrap();
    assert_eq!(
        pipeline::fill_feed_url(&studio.collection, &guid, "https://music.example/ann.xml")
            .unwrap(),
        [release]
    );
    assert_eq!(
        studio.draft(release).persons[0].value.feed_url.as_deref(),
        Some("https://music.example/ann.xml")
    );
}

#[test]
fn discard_keeps_the_person_feed_after_the_host_accepts_its_file() {
    let mut studio = Studio::new();
    let set = studio.make(&studio.request(Vec::new()));
    let id = set.feeds[0].feed_id;
    let mut draft = studio.collection.draft(id).unwrap().unwrap();
    let version = studio
        .host
        .write("ann.xml", &draft.draft_xml, &Expected::Absent)
        .unwrap();
    studio
        .collection
        .record_state(id, &studio.draft(id), &version)
        .unwrap();
    draft.base_version = Some(version);
    studio.collection.save_draft(id, &draft).unwrap();
    assert!(studio.collection.feed_write(id).unwrap().is_none());

    studio.discard(set.id);
    assert_eq!(studio.collection.draft(id).unwrap(), Some(draft));
    assert_eq!(
        person_feed::person_feed(&studio.collection, studio.person)
            .unwrap()
            .unwrap()
            .feed_id,
        id
    );
}

#[test]
fn discard_of_one_release_draft_does_not_keep_the_new_person_feed() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", ANN);
    for earlier_write in [false, true] {
        let set = studio.make(&studio.request(vec![release]));
        let id = set.feeds[0].feed_id;
        if earlier_write {
            studio
                .collection
                .record_feed_write(release, set.made_at - 1, None)
                .unwrap();
        }
        pipeline::discard_draft(&studio.collection, release).unwrap();
        studio.collection.delete_draft(release).unwrap();
        let closed = change_set::find_change_set(&studio.collection, set.id).unwrap();
        assert!(
            closed.feeds.iter().all(|row| row.feed_id != release),
            "Finding 255, ADR 0377 item 70. Discard removes the release row."
        );
        studio.discard(set.id);
        assert!(studio.collection.feed(id).is_err());
        assert!(
            person_feed::person_feed(&studio.collection, studio.person)
                .unwrap()
                .is_none()
        );
    }
}

#[test]
fn a_new_target_needs_an_unwritten_draft_without_a_base_version() {
    for state in ["hosted", "recorded write", "based draft", "no draft"] {
        let mut studio = Studio::new();
        let id = pipeline::new_feed_with(
            &studio.collection,
            &studio.host,
            studio.host_id,
            "ann.xml",
            "Ann",
            "",
            "person",
            &pipeline::FirstValues::default(),
        )
        .unwrap();
        let feed = studio.draft(id);
        let version = Version::new("accepted");
        let mut draft = studio.collection.draft(id).unwrap().unwrap();
        person_feed::set_person_feed(&studio.collection, studio.person, id, "Ann asked me.")
            .unwrap();
        match state {
            "hosted" => studio.collection.record_state(id, &feed, &version).unwrap(),
            "recorded write" => studio.collection.record_feed_write(id, 1, None).unwrap(),
            "based draft" => {
                draft.base_version = Some(version);
                studio.collection.save_draft(id, &draft).unwrap();
            }
            _ => studio.collection.delete_draft(id).unwrap(),
        }

        let operation = change_set::PersonOperation::LinkPersonFeed {
            target: PersonFeedChange {
                feed_id: Some(id),
                new: true,
                link: FeedLink {
                    guid: feed.podcast_guid.unwrap(),
                    url: None,
                    unstable_url: None,
                },
                member_pages: Vec::new(),
            },
        };
        let result = change_set::make_person_change_set(
            &studio.collection,
            &mut |_| panic!("Started a draft"),
            studio.person,
            &operation,
            &[id],
        );
        assert_eq!(
            result.unwrap_err().kind(),
            PipelineErrorKind::InvalidOperation,
            "{state}"
        );
        assert_eq!(studio.collection.change_set_rows().unwrap(), []);
    }
}

#[test]
fn url_only_credits_must_name_the_person_feed() {
    let mut studio = Studio::new();
    let elsewhere = r#"<podcast:person feedUrl="https://outside.example/person.xml" role="engineer">Ann</podcast:person>"#;
    let here = r#"<podcast:person feedUrl="https://music.example/Ann.xml" role="producer">Ann</podcast:person>"#;
    let outside = studio.add("Outside", "music", elsewhere);
    let both = studio.add("Both", "music", &format!("{elsewhere}{here}"));
    let matching = studio.add("Matching", "music", here);
    studio
        .collection
        .set_host_layout_value(studio.host_id, r#"{"kind":"flat"}"#, true)
        .unwrap();
    let page = studio.page("Page", &format!("{elsewhere}{here}"));
    let mut request = studio.request(vec![outside, both]);
    request.member_pages = vec![page];
    let sheet =
        person_feed::sheet_values(&studio.collection, &studio.person(), Language::En).unwrap();
    assert_eq!(sheet.releases.len(), 3);
    assert!(
        sheet
            .releases
            .iter()
            .all(|release| release.points_elsewhere)
    );
    let list = person_feed::write_list(
        &studio.collection,
        &studio.person(),
        &request,
        &studio.host,
        Language::En,
    )
    .unwrap();
    assert_eq!(list.count, 1);
    request.path = "people/Ann.xml".into();
    let list = person_feed::write_list(
        &studio.collection,
        &studio.person(),
        &request,
        &studio.host,
        Language::En,
    )
    .unwrap();
    let message = "ADR 0335 item 8. Count the credits that gain a GUID at the selected address.";
    assert_eq!(list.count, 3, "{message}");
    assert!(
        !list
            .releases
            .iter()
            .find(|row| row.feed_id == matching)
            .unwrap()
            .points_elsewhere,
        "{message}"
    );
    assert!(
        list.releases
            .iter()
            .find(|row| row.feed_id == outside)
            .unwrap()
            .points_elsewhere,
        "{message}"
    );
    let set = studio.make(&request);
    assert_eq!(list.count, set.changed_feed_count(), "{message}");
    studio.discard(set.id);

    let id = studio.add("Ann", "person", "");
    person_feed::set_person_feed(&studio.collection, studio.person, id, "Ann asked me.").unwrap();
    let sheet =
        person_feed::sheet_values(&studio.collection, &studio.person(), Language::En).unwrap();
    assert_eq!(sheet.member_pages[0].role.as_deref(), Some("producer"));
    let rows = person_feed::new_credits(&studio.collection, &studio.person(), Language::En)
        .unwrap()
        .rows;
    assert_eq!(
        rows.iter().map(|row| row.feed_id).collect::<Vec<_>>(),
        [both, matching]
    );
    studio.add_credit(both);
    let draft = studio.draft(both);
    assert_eq!(draft.persons[0].value.feed_guid, None);
    assert_eq!(
        draft.persons[1].value.feed_guid.as_deref(),
        Some("Ann-guid")
    );
    assert_eq!(
        studio.draft(id).remote_items[0].value.role.as_deref(),
        Some("producer")
    );
}

#[test]
fn releases_need_a_writable_feed_and_a_listing_address() {
    let mut studio = Studio::new();
    studio.host = LocalFolder::new(studio.dir.path().join("host"), None);
    let no_address = studio.add("WithoutAddress", "music", ANN);
    studio.start(no_address).unwrap();
    pipeline::edit_draft(&studio.collection, no_address, |feed| {
        feed.podcast_guid = None;
    })
    .unwrap();
    let model = studio.draft(no_address);
    studio
        .collection
        .record_state(no_address, &model, &Version::new("read"))
        .unwrap();
    let read_only = studio
        .collection
        .add_feed(Some("https://music.example/read.xml"), None)
        .unwrap();
    studio
        .collection
        .set_feed_folder(read_only, "Read")
        .unwrap();
    std::fs::create_dir(studio.library.path("Read", "")).unwrap();
    std::fs::write(
        studio.library.path("Read", "read.xml"),
        xml("Read", "music", ANN),
    )
    .unwrap();

    let sheet =
        person_feed::sheet_values(&studio.collection, &studio.person(), Language::En).unwrap();
    assert_eq!(sheet.releases, []);
    let set = studio.make(&studio.request(Vec::new()));
    let id = set.feeds[0].feed_id;
    studio.write(id);
    assert_eq!(
        person_feed::new_credits(&studio.collection, &studio.person(), Language::En)
            .unwrap()
            .rows,
        []
    );

    let before = studio.collection.draft(no_address).unwrap();
    let sets = studio.collection.change_set_rows().unwrap();
    let refusal = person_feed::add_to_person_feed(
        &studio.collection,
        &mut |id| studio.start(id),
        studio.person,
        no_address,
    )
    .unwrap_err();
    let message =
        "ADR 0335 items 10 and 11. Refuse a release that has no offer and keep no change set.";
    assert_eq!(
        refusal.kind(),
        PipelineErrorKind::InvalidOperation,
        "{message}"
    );
    assert_eq!(
        studio.collection.change_set_rows().unwrap(),
        sets,
        "{message}"
    );
    assert_eq!(studio.collection.draft(no_address).unwrap(), before);
    assert!(studio.collection.draft(id).unwrap().is_none());
    let offered = studio.add("Offered", "MuSiC", ANN);
    let refusal = person_feed::add_to_person_feed(
        &studio.collection,
        &mut |_| Err("Cannot start this draft.".into()),
        studio.person,
        offered,
    )
    .unwrap_err();
    let message = "ADR 0335 item 11. Keep no change set after a draft fails to start.";
    assert_eq!(
        refusal.kind(),
        PipelineErrorKind::InvalidOperation,
        "{message}"
    );
    assert_eq!(
        studio.collection.change_set_rows().unwrap(),
        sets,
        "{message}"
    );
    assert!(
        studio.collection.draft(offered).unwrap().is_none(),
        "{message}"
    );
    studio.collection.clear_feed_location(id).unwrap();
    let offers =
        person_feed::new_credits(&studio.collection, &studio.person(), Language::En).unwrap();
    assert_eq!(
        offers.count, 0,
        "ADR 0335 item 10. Give no offers for an unwritable person feed."
    );
}

#[test]
fn manual_person_feed_creation_and_preview_refuse_an_invalid_path() {
    let studio = Studio::new();
    let host = ManualHost::new(ManualHostConfig {
        keeps_names: false,
        ..ManualHostConfig::default()
    });
    let mut request = studio.request(Vec::new());
    request.host = studio
        .collection
        .add_connector(ManualHost::KIND, "Manual", &host.config(), None)
        .unwrap();
    request.path = r"people\ann.xml".into();
    let person = studio.person();
    let preview =
        person_feed::write_list(&studio.collection, &person, &request, &host, Language::En)
            .unwrap_err();
    let creation = person_feed::make_person_feed(
        &studio.collection,
        &mut |_| Ok(()),
        studio.person,
        &request,
        &host,
        Language::En,
    )
    .unwrap_err();
    assert_eq!(preview.kind(), PipelineErrorKind::InvalidPath);
    assert_eq!(creation.kind(), PipelineErrorKind::InvalidPath);
    assert!(
        studio.collection.feeds().unwrap().is_empty(),
        "An invalid manual path leaves no feed."
    );
}

#[test]
fn mixed_case_person_media_use_person_layout_and_skip_credit_changes() {
    let mut studio = Studio::new();
    let other = studio.add("Other", "PeRsOn", ANN);
    studio.start(other).unwrap();
    let mut row = studio.collection.feed(other).unwrap();
    row.path = Some("old/Other.xml".into());
    let paths = studio_core::host_layout::paths(
        &studio.collection,
        &row,
        &studio_core::host_layout::Layout::Release,
        "",
    )
    .unwrap();
    assert_eq!(
        paths.0, "Other.xml",
        "A person feed uses the person layout in any letter case."
    );
    let mut model = studio.draft(other);
    let set = studio.make(&studio.request(Vec::new()));
    let wallet = change_set::Wallet::single(set.recipient);
    let outcome = change_set::apply(&mut model, &wallet, &set.operation);
    assert!(
        !outcome.is_changed(),
        "A person feed does not get release credits in any letter case."
    );
}

#[test]
fn links_omit_addresses_from_a_manual_host_that_changes_them() {
    let mut studio = Studio::new();
    let release = studio.add(
        "Album",
        "music",
        &format!(
            r#"{ANN}<podcast:person feedUrl="https://music.example/Ann.xml">Ann</podcast:person>"#
        ),
    );
    let id = studio.add("Ann", "person", "");
    person_feed::set_person_feed(&studio.collection, studio.person, id, "Ann asked me.").unwrap();
    let manual = ManualHost::new(ManualHostConfig::default());
    let host = studio
        .collection
        .add_connector(ManualHost::KIND, "Manual", &manual.config(), None)
        .unwrap();
    for (feed, path) in [(id, "Ann.xml"), (release, "Album.xml")] {
        studio.start(feed).unwrap();
        let url = format!("https://music.example/{path}");
        studio
            .collection
            .set_feed_location(feed, host, path, Some(&url))
            .unwrap();
        assert_eq!(
            studio.collection.feed(feed).unwrap().public_url.as_deref(),
            Some(url.as_str())
        );
    }
    studio.add_credit(release);
    let draft = studio.draft(release);
    assert_eq!(
        draft.persons[0].value.feed_guid.as_deref(),
        Some("Ann-guid")
    );
    assert_eq!(draft.persons[0].value.feed_url, None);
    assert_eq!(
        draft.persons[1].value.feed_guid.as_deref(),
        Some("Ann-guid")
    );
    assert_eq!(
        draft.persons[1].value.feed_url.as_deref(),
        Some("https://music.example/Ann.xml")
    );
    let feed = studio.draft(id);
    assert_eq!(feed.remote_items.len(), 1);
    assert_eq!(
        feed.remote_items[0].value.feed_guid.as_deref(),
        Some("Album-guid")
    );
    assert_eq!(feed.remote_items[0].value.feed_url, None);
}

#[test]
fn listings_resolve_by_known_guid_then_by_address() {
    let mut studio = Studio::new();
    let album = studio.add("Album", "music", ANN);
    let other = studio.add("Other", "music", ANN);
    let band = studio.page("Band", "");
    let id = studio.add("Ann", "person", r#"
        <podcast:remoteItem feedGuid="unknown-guid" feedUrl="https://music.example/Album.xml"/>
        <podcast:remoteItem feedGuid="Album-guid"/>
        <podcast:remoteItem feedGuid="Other-guid" feedUrl="https://music.example/Album.xml"/>
        <podcast:remoteItem feedGuid="external-one" feedUrl="https://outside.example/feed.xml"/>
        <podcast:remoteItem feedGuid="external-two" feedUrl="https://outside.example/feed.xml"/>
        <podcast:remoteItem feedGuid="unknown-page" feedUrl="https://music.example/Band.xml" medium="publisher"/>
        <podcast:remoteItem feedGuid="Album-guid" feedUrl="https://music.example/Band.xml" medium="publisher"/>
    "#);
    person_feed::set_person_feed(&studio.collection, studio.person, id, "Ann asked me.").unwrap();

    let section = person_feed::section(&studio.collection, studio.person, Language::En).unwrap();
    let Section::PersonFeed {
        release_count,
        pages,
        ..
    } = section
    else {
        panic!("Missing person feed");
    };
    assert_eq!(release_count, 4);
    assert_eq!(
        pages.iter().map(|page| page.feed_id).collect::<Vec<_>>(),
        [Some(band), None]
    );

    studio.start(id).unwrap();
    pipeline::edit_draft(&studio.collection, id, |feed| {
        feed.remote_items.retain(|entry| {
            matches!(
                entry.value.feed_guid.as_deref(),
                Some("unknown-guid" | "Other-guid")
            )
        });
    })
    .unwrap();
    let new = person_feed::new_credits(&studio.collection, &studio.person(), Language::En)
        .unwrap()
        .rows;
    assert_eq!(new, []);
    let before = studio.collection.draft(id).unwrap();
    let refusal = person_feed::add_to_person_feed(
        &studio.collection,
        &mut |_| panic!("Started a draft"),
        studio.person,
        album,
    )
    .unwrap_err();
    assert_eq!(
        refusal.kind(),
        PipelineErrorKind::InvalidOperation,
        "ADR 0335 item 11. Refuse Add when the person feed already lists the credit."
    );
    assert_eq!(studio.collection.draft(id).unwrap(), before);
    assert!(studio.collection.draft(other).unwrap().is_none());
}

#[test]
fn listings_resolve_a_new_release_by_its_placeholder_guid() {
    let mut studio = Studio::new();
    let id = studio.add("Ann", "person", "");
    person_feed::set_person_feed(&studio.collection, studio.person, id, "Ann asked me.").unwrap();
    studio.host = LocalFolder::new(studio.dir.path().join("host"), None);
    let release = pipeline::new_feed_with(
        &studio.collection,
        &studio.host,
        studio.host_id,
        "album.xml",
        "Album",
        "",
        "music",
        &pipeline::FirstValues::default(),
    )
    .unwrap();
    pipeline::edit_draft(&studio.collection, release, |feed| {
        feed.persons = parse(xml("Album", "music", ANN).as_bytes()).persons;
        for credit in &mut feed.persons {
            *credit = studio_core::feed::Entry::new(credit.value.clone());
        }
    })
    .unwrap();
    let guid = studio.draft(release).podcast_guid;
    assert!(guid.as_deref().unwrap().starts_with("pending-"));
    studio.add_credit(release);
    let person = studio.draft(id);
    assert_eq!(person.remote_items.len(), 1);
    assert_eq!(person.remote_items[0].value.feed_guid, guid);
    assert_eq!(person.remote_items[0].value.feed_url, None);
    assert_eq!(
        person_feed::new_credits(&studio.collection, &studio.person(), Language::En)
            .unwrap()
            .rows,
        []
    );
}

#[test]
fn roles_and_groups_agree_after_index_normalization() {
    let mut studio = Studio::new();
    let release = studio.add(
        "Album",
        "music",
        r#"
        <podcast:person role="Audio  Engineer" group="Audio  Production">Ann</podcast:person>
        <podcast:person role="audio engineer" group="audio production">Ann</podcast:person>
    "#,
    );
    let id = studio.make(&studio.request(vec![release])).feeds[0].feed_id;
    let person = studio.draft(id);
    assert_eq!(person.remote_items.len(), 1);
    let listing = &person.remote_items[0].value;
    assert_eq!(listing.role.as_deref(), Some("Audio  Engineer"));
    assert_eq!(listing.group.as_deref(), Some("Audio  Production"));
    let states =
        person_feed::credit_link_states(&studio.collection, &studio.person(), Language::En)
            .unwrap();
    assert_eq!(
        states
            .iter()
            .map(|state| state.state.label.as_str())
            .collect::<Vec<_>>(),
        ["Confirmed", "Confirmed"]
    );
}

#[test]
fn a_link_to_a_feed_with_a_changed_medium_can_be_replaced() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", ANN);
    let old = studio.add(
        "Ann",
        "person",
        r#"<podcast:remoteItem feedGuid="Album-guid"/>"#,
    );
    person_feed::set_person_feed(&studio.collection, studio.person, old, "Ann asked me.").unwrap();
    let mut changed = studio.hosted(old);
    changed.medium = Some("podcast".into());
    studio
        .collection
        .record_state(old, &changed, &Version::new("changed"))
        .unwrap();
    assert_eq!(
        person_feed::person_feed(&studio.collection, studio.person)
            .unwrap()
            .unwrap()
            .feed_id,
        old
    );
    assert!(matches!(
        people::page_markers(&studio.collection, &studio.person(), Language::En)
            .unwrap()
            .as_slice(),
        [PageMarker::NoPersonFeed { .. }]
    ));
    assert_eq!(
        person_feed::section(&studio.collection, studio.person, Language::En).unwrap(),
        Section::NoPersonFeed
    );
    assert_eq!(
        person_feed::new_credits(&studio.collection, &studio.person(), Language::En)
            .unwrap()
            .rows,
        []
    );
    let states =
        person_feed::credit_link_states(&studio.collection, &studio.person(), Language::En)
            .unwrap();
    assert_eq!(states[0].state.label, "Name");
    let result = person_feed::add_to_person_feed(
        &studio.collection,
        &mut |_| panic!("Started a draft"),
        studio.person,
        release,
    );
    assert_eq!(
        result.unwrap_err().to_string(),
        "This person has no person feed."
    );

    let set = studio.make(&studio.request(vec![release]));
    let id = set.feeds[0].feed_id;
    assert_ne!(id, old);
    assert_eq!(
        person_feed::person_feed(&studio.collection, studio.person)
            .unwrap()
            .unwrap()
            .feed_id,
        id
    );
    assert!(
        person_feed::person_of_feed(&studio.collection, old)
            .unwrap()
            .is_none()
    );
    assert!(studio.collection.feed(old).is_ok());
}

#[test]
fn discard_keeps_the_person_feed_that_a_hosted_release_names() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", ANN);
    let set = studio.make(&studio.request(vec![release]));
    let id = set.feeds[0].feed_id;
    // The host has the file, but the check of an address failed. No write is recorded.
    let mut draft = studio.collection.draft(release).unwrap().unwrap();
    draft.base_version = Some(Version::new("accepted"));
    draft.base_xml.clone_from(&draft.draft_xml);
    studio.collection.save_draft(release, &draft).unwrap();
    assert!(studio.collection.feed_write(release).unwrap().is_none());

    studio.discard(set.id);
    assert!(studio.collection.draft(id).unwrap().is_some());
    assert!(
        person_feed::person_feed(&studio.collection, studio.person)
            .unwrap()
            .is_some()
    );
}

#[test]
fn a_write_after_the_discard_of_a_release_draft_does_not_keep_the_person_feed() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", ANN);
    let set = studio.make(&studio.request(vec![release]));
    let id = set.feeds[0].feed_id;
    pipeline::discard_draft(&studio.collection, release).unwrap();
    studio.start(release).unwrap();
    pipeline::edit_draft(&studio.collection, release, |feed| {
        feed.title = Some("New title".into());
    })
    .unwrap();
    studio.write(release);

    studio.discard(set.id);
    assert!(studio.collection.feed(id).is_err());
}

#[test]
fn separate_deletion_refuses_the_person_feed_after_a_guid_change() {
    let mut studio = Studio::new();
    studio.host = LocalFolder::new(studio.dir.path().join("host"), None);
    studio
        .collection
        .set_connector_config(studio.host_id, &studio.host.config())
        .unwrap();
    let release = studio.add("Album", "music", ANN);
    let set = studio.make(&studio.request(vec![release]));
    let target = set.feeds[0].feed_id;
    let refused = studio.collection.delete_feed(target).unwrap_err();
    assert_eq!(
        refused.change_set_id(),
        Some(set.id),
        "ADR 0335 item 8. The public deletion checks open changes."
    );
    let before = studio.draft(target).podcast_guid;
    studio.host = LocalFolder::new(
        studio.dir.path().join("host"),
        Some("https://music.example".into()),
    );
    studio
        .collection
        .set_connector_config(studio.host_id, &studio.host.config())
        .unwrap();
    let mut hosts = Hosts::default();
    hosts.insert(studio.host_id, Box::new(studio.host.clone()));
    pipeline::assign_real_guids(&studio.collection, &hosts, Some(&studio.library), &[target])
        .unwrap();
    let after = studio.draft(target).podcast_guid;
    assert_ne!(before, after);
    assert_eq!(studio.draft(release).persons[0].value.feed_guid, after);
    assert_eq!(studio.collection.feed(target).unwrap().podcast_guid, None);
    let refused = people::remove_feed(&studio.collection, target).unwrap_err();
    assert_eq!(
        refused.change_set_id(),
        Some(set.id),
        "ADR 0335 item 24. Use the new GUID of the draft."
    );
    studio.discard(set.id);
    assert!(studio.collection.draft(release).unwrap().is_none());
}

#[test]
fn a_draft_guid_that_the_collection_does_not_have_names_its_release() {
    let mut studio = Studio::new();
    let release = studio.add("Album", "music", ANN);
    let id = studio.add("Ann", "person", "");
    person_feed::set_person_feed(&studio.collection, studio.person, id, "Ann asked me.").unwrap();
    studio.start(release).unwrap();
    pipeline::edit_draft(&studio.collection, release, |feed| {
        feed.podcast_guid = Some("restored-guid".into());
    })
    .unwrap();
    let set = studio.add_credit(release);
    let listings = studio.draft(id).remote_items;
    assert_eq!(listings.len(), 1);
    assert_eq!(
        listings[0].value.feed_guid.as_deref(),
        Some("restored-guid")
    );
    let new = person_feed::new_credits(&studio.collection, &studio.person(), Language::En)
        .unwrap()
        .rows;
    assert_eq!(new, []);
    assert_eq!(set.feeds.len(), 2);
}

#[test]
fn a_member_page_without_a_guid_is_not_in_the_sheet() {
    let mut studio = Studio::new();
    let band = studio.page("Band", "");
    let no_guid = studio.page("NoGuid", "");
    studio.start(no_guid).unwrap();
    pipeline::edit_draft(&studio.collection, no_guid, |feed| feed.podcast_guid = None).unwrap();
    let sheet =
        person_feed::sheet_values(&studio.collection, &studio.person(), Language::En).unwrap();
    assert_eq!(
        sheet
            .member_pages
            .iter()
            .map(|page| page.feed_id)
            .collect::<Vec<_>>(),
        [band]
    );
}

#[test]
fn a_merge_replaces_a_link_that_does_not_count() {
    let mut studio = Studio::new();
    let old = studio.add("Ann", "person", "");
    let feed = studio.add("Lee", "person", "");
    let lee = people::add_person(
        &studio.collection,
        &PersonFields {
            name: "Lee".into(),
            ..PersonFields::default()
        },
    )
    .unwrap();
    person_feed::set_person_feed(&studio.collection, studio.person, old, "Ann asked me.").unwrap();
    person_feed::set_person_feed(&studio.collection, lee, feed, "Lee asked me.").unwrap();
    let mut changed = studio.hosted(old);
    changed.medium = Some("podcast".into());
    studio
        .collection
        .record_state(old, &changed, &Version::new("changed"))
        .unwrap();
    people::merge_people(&studio.collection, studio.person, lee).unwrap();
    let kept = |person| {
        person_feed::person_feed(&studio.collection, person)
            .unwrap()
            .map(|record| record.feed_id)
    };
    assert_eq!(kept(studio.person), Some(feed));
    people::undo_merge(&studio.collection, studio.person).unwrap();
    assert_eq!(kept(studio.person), Some(old));
    assert_eq!(kept(lee), Some(feed));
}

// ---- A person feed that Music Index has (ADR 0335 item 20) ----

const KNOWN_GUID: &str = "aaaaaaaa-0000-4000-8000-000000000001";

fn hit(guid: &str, npubs: &[&str], websites: &[&str]) -> serde_json::Value {
    serde_json::json!({
        "entity_type": "person", "entity_id": guid, "title": "Ann",
        "feed_url": "https://feeds.example/ann.xml", "npubs": npubs, "websites": websites
    })
}

#[test]
fn a_known_person_feed_has_a_key_or_a_website_of_the_person() {
    let mut studio = Studio::new();
    studio.add("album", "music", "");
    let npub = studio_core::nostr_events::npub_text(&"01".repeat(32)).unwrap();
    people::add_key(&studio.collection, studio.person, &npub).unwrap();
    let hits = serde_json::json!({ "data": [
        hit("by-key", &[&npub], &[]),
        hit("by-website", &[], &["http://music.example/ann/"]),
        hit("BY-KEY", &[], &["https://music.example/ann"]),
        hit("album-guid", &[&npub], &[]),
        hit("other", &["npub1other"], &["https://other.example/"]),
    ]});
    let server = TestServer::start(vec![("/v1/search", 200, hits.to_string().into_bytes())]);
    let index = MusicIndex::new(Web::new(), &server.url(""));
    let search = person_feed::KnownFeedSearch::new(&studio.collection, &studio.person()).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let found = search
        .read(&index, deadline, Language::En)
        .unwrap()
        .unwrap();
    assert_eq!(
        found
            .iter()
            .map(|feed| (feed.guid.as_str(), feed.host.as_str()))
            .collect::<Vec<_>>(),
        [("by-key", "feeds.example"), ("by-website", "feeds.example")],
        "ADR 0335 item 20. Keep one row for each feed outside the collection."
    );

    server.set("/v1/search", 503, Vec::new());
    assert!(search.read(&index, deadline, Language::En).is_err());
}

#[test]
fn link_this_feed_links_the_credits_and_makes_no_feed() {
    let mut studio = Studio::new();
    let album = studio.add("album", "music", "<podcast:person>Ann</podcast:person>");
    studio.add("other", "music", "<podcast:person>Bob</podcast:person>");
    let server = TestServer::start(Vec::new());
    let web = Web::new();
    let index = MusicIndex::new(web.clone(), &server.url(""));
    let address = server.url("/ann.xml");
    server.set(
        &format!("/v1/feeds/{KNOWN_GUID}"),
        200,
        serde_json::json!({ "data": { "feed_url": address } })
            .to_string()
            .into_bytes(),
    );
    let hosted = |guid: &str, medium: &str| {
        server.set("/ann.xml", 200, format!("<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>Ann</title><podcast:guid>{guid}</podcast:guid><podcast:medium>{medium}</podcast:medium></channel></rss>").into_bytes());
        person_feed::known_person_feed(&index, &web, KNOWN_GUID)
    };
    assert_eq!(
        hosted("another-guid", "person").unwrap_err().to_string(),
        "The file at this address has a different feed GUID."
    );
    assert_eq!(
        hosted(KNOWN_GUID, "music").unwrap_err().to_string(),
        "The file at this address is not a person feed."
    );
    let link = hosted(KNOWN_GUID, "person").unwrap();

    let feeds = studio.collection.feeds().unwrap().len();
    let set = person_feed::link_person_feed(
        &studio.collection,
        &mut |id| studio.start(id),
        studio.person,
        link,
    )
    .unwrap();
    assert_eq!(studio.collection.feeds().unwrap().len(), feeds);
    assert_eq!(
        set.feeds
            .iter()
            .map(|feed| feed.feed_id)
            .collect::<Vec<_>>(),
        [album]
    );
    let credit = &studio.draft(album).persons[0].value;
    assert_eq!(credit.feed_guid.as_deref(), Some(KNOWN_GUID));
    assert_eq!(credit.feed_url.as_deref(), Some(address.as_str()));
    studio.write(album);
    assert_eq!(
        studio.hosted(album).persons[0].value.feed_guid.as_deref(),
        Some(KNOWN_GUID)
    );
}

#[test]
fn a_search_past_its_time_limit_sends_no_request() {
    let mut studio = Studio::new();
    studio.add("album", "music", "");
    let npub = studio_core::nostr_events::npub_text(&"01".repeat(32)).unwrap();
    people::add_key(&studio.collection, studio.person, &npub).unwrap();
    let server = TestServer::start(Vec::new());
    let index = MusicIndex::new(Web::new(), &server.url(""));
    let search = person_feed::KnownFeedSearch::new(&studio.collection, &studio.person()).unwrap();
    assert_eq!(
        search
            .read(&index, std::time::Instant::now(), Language::En)
            .unwrap(),
        None
    );
    assert_eq!(server.total_requests(), 0);
}

#[test]
fn link_this_feed_refuses_a_feed_of_the_collection() {
    let mut studio = Studio::new();
    studio.add("album", "music", "<podcast:person>Ann</podcast:person>");
    studio.add("page", "person", "");
    let link = person_feed::FeedLink {
        guid: "PAGE-guid".to_owned(),
        url: Some("https://feeds.example/ann.xml".to_owned()),
        unstable_url: None,
    };
    let error = person_feed::link_person_feed(
        &studio.collection,
        &mut |id| studio.start(id),
        studio.person,
        link,
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "The collection has this feed. Close this sheet and open it again."
    );
}
