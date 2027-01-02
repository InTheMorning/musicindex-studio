//! The check of a feed (ADR 0174 items 1 to 12).
//!
//! The check examines a feed and gives a list of findings. It sends no
//! request and changes nothing. The caller gathers the facts of the reads
//! and gives them as data in [`Facts`].

use std::collections::{BTreeMap, HashMap, HashSet};

use musicindex_language::Language;

use crate::collection::{Collection, PublisherRole, roles_from_rel};
use crate::feed::{Feed, Item, RemoteItem, ValueTimeSplit};
use crate::text::{self, Value};

mod index;

pub use index::{IndexFacts, IndexLine, copy_report, index_line, index_read};

/// The kind of a finding. Each kind is one row of the table in ADR 0174
/// item 7.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingKind {
    /// The file host answered with 404 or 410.
    MissingFile,
    /// A link has an unknown GUID and names a collection feed by address (ADR 0247 item 8).
    LinkGuidOld,
    /// The hosted feed GUID changed outside Studio (ADR 0249 item 6).
    GuidChangedOutside,
    /// The requested GUID was replaced in Music Index (ADR 0249 item 11).
    IndexGuidChanged,
    /// The feed has a public address and no self link.
    NoSelfLink,
    /// The self link differs from the public address.
    SelfLinkDiffers,
    /// The self link or the tag differs from the public address only in its
    /// spelling (item 12).
    SelfLinkSpelling,
    /// An enclosure or an image has an `http` address, and the `https`
    /// address gives the same file.
    HttpFile,
    /// An enclosure has no `length`, or `length` is 0.
    NoFileSize,
    /// The host gives a `Content-Length` that differs from `length`.
    WrongFileSize,
    /// A track has no `itunes:duration`.
    NoDuration,
    /// A track has no `pubDate` (ADR 0304 item 6).
    NoPubDate,
    /// A date text cannot be read (ADR 0304 item 9).
    DateNotRead,
    /// The tag names a URL, and the body at that URL names a third URL.
    MoveNotConfirmed,
    /// The feed has no `language`.
    NoLanguage,
    /// The index holds the feed at an address other than the public
    /// address (ADR 0175 item 3).
    IndexAddressDiffers,
    /// An open copy of the feed has other payment recipients (ADR 0175
    /// item 6).
    CopyOtherRecipients,
    /// The release has no artist page (ADR 0256 item 18).
    NoArtistPage,
    /// The playlist or show has no publisher page (ADR 0256 item 18).
    NoPublisherPage,
    /// A music release has no tracks or live items.
    NoTracks,
    /// A music release has no cover image.
    NoCover,
    /// A track has no enclosure.
    NoAudioFile,
    /// A music release has no payment recipient.
    NoRecipient,
    /// A recipient address matches the other recipient type.
    WrongAddressType,
    /// A recipient has a `fee` value that is not known. Studio reads it as
    /// not a fee (musicindex ADR 0101 R-FEED-6 item 3, ADR 0244 item 2).
    UnknownFee,
    /// An item has one or more defective time splits.
    BadTimeSplit,
    /// An address field has text with no `https://`, and the text with
    /// `https://` in front is a web address (ADR 0245 item 1).
    ShortAddress,
    /// A recommended music entry has no feed GUID (ADR 0268 item 14).
    PodrollNoGuid,
    /// A support link has no address (ADR 0309 item 2).
    NoSupportAddress,
}

/// How a finding asks for action (ADR 0174 item 3, ADR 0175 item 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingLevel {
    /// Review refuses the write until the user repairs it.
    Stop,
    /// The write can continue with this finding.
    Warning,
    /// The finding has a repair or a button that opens the field.
    Notice,
    /// The finding needs a value from the user.
    Question,
}

/// The repair that a finding offers (ADR 0174 item 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepairKind {
    /// Put a library file into the draft for an upload.
    UploadTheFile,
    /// Open the file sheet of the field.
    ChooseAFile,
    /// **Use the GUID of the linked feed** (ADR 0247 item 8).
    UseTheGuidOf,
    /// **Put Back** the known feed GUID (ADR 0249 item 6).
    PutBackGuid,
    /// **Keep the New GUID** (ADR 0249 item 6).
    KeepNewGuid,
    /// **Add the Link**.
    AddTheLink,
    /// **Use the Public Address**.
    UseThePublicAddress,
    /// **Use the https Address**.
    UseTheHttpsAddress,
    /// **Read the Size**.
    ReadTheSize,
    /// **Open the Track**.
    OpenTheTrack,
    /// **Use the Release Date** (ADR 0304 item 8).
    UseTheReleaseDate,
    /// **Correct the Date** (ADR 0304 item 10).
    CorrectTheDate,
    /// **Select a Language**.
    SelectALanguage,
    /// **Link a Page** (ADR 0256 item 19).
    LinkAPage,
    /// **Make It the Artist Link** (ADR 0252 item 4).
    MakeItTheArtistLink,
    /// **Add Tracks**.
    AddTracks,
    /// **Add a Cover**.
    AddACover,
    /// **Add a Recipient**.
    AddARecipient,
    /// **Use LNURL Address**.
    UseLnurlAddress,
    /// **Use Node Address**.
    UseNodeAddress,
    /// **Add https://** (ADR 0245 item 1).
    AddHttps,
    /// Find the feed GUID for a recommended music entry (ADR 0268 item 16).
    FindTheGuid,
    /// Remove a recommended music entry (ADR 0268 item 15).
    RemoveTheEntry,
}

/// The reason why a feed cannot be written under ADR 0256 item 21.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PageRefusal {
    /// A release has no artist page.
    NoArtistPage,
    /// A playlist or show has no publisher page.
    NoPublisherPage,
}

impl PageRefusal {
    /// The API code for this refusal.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NoArtistPage => "no_artist_page",
            Self::NoPublisherPage => "no_publisher_page",
        }
    }
}

/// Give the page-rule refusal for `feed`, or none when its links obey
/// ADR 0256 item 17.
#[must_use]
pub fn page_refusal(feed: &Feed) -> Option<PageRefusal> {
    if feed.medium.as_deref() == Some("publisher") {
        return None;
    }
    let publisher_links = feed
        .publisher
        .as_ref()
        .map_or(&[][..], |publisher| publisher.remote_items.as_slice());
    let has_publisher = publisher_links
        .iter()
        .any(|link| link.value.medium.as_deref() == Some("publisher"));
    if feed.medium.as_deref() == Some("musicL") {
        return (!has_publisher).then_some(PageRefusal::NoPublisherPage);
    }
    if feed.medium.as_deref() != Some("music") {
        return None;
    }
    if !feed.items.is_empty() || feed.live_items.is_empty() {
        let has_artist = publisher_links.iter().any(|link| {
            link.value.medium.as_deref() == Some("publisher")
                && link
                    .value
                    .rel
                    .as_deref()
                    .is_some_and(|rel| roles_from_rel(rel).contains(&PublisherRole::Artist))
        });
        (!has_artist).then_some(PageRefusal::NoArtistPage)
    } else {
        (!has_publisher).then_some(PageRefusal::NoPublisherPage)
    }
}

/// A warning about Music Index listing from ADR 0267 item 9
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IndexWarning {
    /// A music feed has no item and no channel payment split.
    NoTracksOrPaymentSplit,
}

impl IndexWarning {
    /// The API code for this warning
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NoTracksOrPaymentSplit => "no_tracks_or_payment_split",
        }
    }
}

/// Give the Music Index warning for `feed` (ADR 0267 item 9)
///
/// The Stophammer verifier `v4v_payment` owns the rule. This check copies only
/// the condition for no item and no channel `podcast:value`. It does not stop a write.
#[must_use]
pub fn index_warning(feed: &Feed) -> Option<IndexWarning> {
    (feed.medium.as_deref() == Some("music") && feed.items.is_empty() && feed.values.is_empty())
        .then_some(IndexWarning::NoTracksOrPaymentSplit)
}

/// Give the first publisher link with no role (ADR 0252 item 1).
///
/// # Examples
///
/// ```
/// let feed = studio_core::feed::Feed::default();
/// assert!(studio_core::feed_check::link_with_no_role(&feed).is_none());
/// ```
#[must_use]
pub fn link_with_no_role(feed: &Feed) -> Option<&RemoteItem> {
    feed.publisher
        .as_ref()?
        .remote_items
        .iter()
        .map(|entry| &entry.value)
        .find(|link| link.medium.as_deref() == Some("publisher") && link.rel.is_none())
}

/// Give the title of a publisher link (ADR 0252 item 3).
///
/// # Examples
///
/// ```
/// let link = studio_core::feed::RemoteItem::default();
/// assert_eq!(studio_core::feed_check::no_role_link_title(&link, &[]), None);
/// ```
#[must_use]
pub fn no_role_link_title(link: &RemoteItem, targets: &[LinkTarget]) -> Option<String> {
    targets
        .iter()
        .find(|target| {
            link.feed_guid.as_deref() == Some(target.guid.as_str())
                || (target.url.is_some() && link.feed_url == target.url)
        })
        .and_then(|target| target.title.clone())
        .or_else(|| link.title.clone())
        .or_else(|| link.feed_url.clone())
}

/// One finding of the check.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Finding {
    /// The kind of the finding.
    pub kind: FindingKind,
    /// The level of the finding.
    pub level: FindingLevel,
    /// The title for the user.
    pub title: String,
    /// The reason for the user.
    pub reason: String,
    /// The `guid` of the item that the finding is about. It is none for a
    /// finding about the feed.
    pub entry: Option<String>,
    /// The repair of the finding, when one exists.
    pub repair: Option<RepairKind>,
    /// The second repair when one exists (ADR 0249 item 6).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second_repair: Option<RepairKind>,
    /// The first eight characters of the known GUID (ADR 0249 item 6).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_short: Option<String>,
    /// The address that the finding names, when it names one. A repair
    /// changes only this address.
    pub url: Option<String>,
    /// The model path of the field that the finding names, when available.
    pub field: Option<String>,
    /// The place of that field in words for the user (ADR 0245 item 3).
    pub place: Option<String>,
    /// The title of the link target, when the finding names one (ADR 0247 item 8).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_title: Option<String>,
}

/// A collection feed that a remote item can name (ADR 0247 item 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkTarget {
    /// The current GUID of the target feed (ADR 0247 item 7).
    pub guid: String,
    /// The public address of the target feed (ADR 0247 item 7). A feed with
    /// no address stays a target, because a link can name its GUID.
    pub url: Option<String>,
    /// The current title of the target feed (ADR 0247 item 8).
    pub title: Option<String>,
}

/// A link with a changed GUID and its current target (ADR 0247 item 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldLink {
    /// The GUID in the link (ADR 0247 item 7).
    pub old_guid: String,
    /// The collection feed that the link names by address (ADR 0247 item 7).
    pub target: LinkTarget,
}

/// Read the link targets of the collection without a request (ADR 0247 item 7).
///
/// # Errors
///
/// Gives an error when the collection or a feed identity cannot be read (ADR 0247 item 7).
pub fn link_targets(
    collection: &Collection,
) -> Result<Vec<LinkTarget>, crate::pipeline::PipelineError> {
    collection
        .feeds()?
        .into_iter()
        .try_fold(Vec::new(), |mut targets, row| {
            let (guid, title) = crate::pipeline::feed_identity(collection, &row)?;
            if let Some(guid) = guid {
                let url = row.public_url;
                targets.push(LinkTarget { guid, url, title });
            }
            Ok(targets)
        })
}

/// Give links that need a new GUID in channel, podroll, publisher, and credit sequence.
#[must_use]
pub fn old_links(feed: &Feed, targets: &[LinkTarget]) -> Vec<OldLink> {
    let mut found = Vec::new();
    let publisher = !crate::medium_problem::is_podcast(feed.medium.as_deref());
    for (guid, url) in feed.feed_links(publisher) {
        if let Some(guid) = guid
            && let Some(target) = old_link_targets(guid, url, targets)
                .find(|target| !found.iter().any(|old: &OldLink| old.target == **target))
        {
            found.push(OldLink {
                old_guid: guid.to_owned(),
                target: target.clone(),
            });
        }
    }
    found
}

fn old_link_targets<'a>(
    guid: &str,
    url: Option<&'a str>,
    targets: &'a [LinkTarget],
) -> impl Iterator<Item = &'a LinkTarget> + use<'a> {
    let current = targets.iter().any(|target| target.guid == guid);
    targets.iter().filter(move |target| {
        !current
            && url
                .zip(target.url.as_deref())
                .is_some_and(|(url, target)| url == target || same_but_spelling(url, target))
    })
}

/// Correct old links in the selected target set (ADR 0247 item 7).
#[must_use]
pub fn correct_old_links(
    feed: &mut Feed,
    targets: &[LinkTarget],
    target_guid: Option<&str>,
) -> usize {
    let mut changed = 0;
    let publisher = !crate::medium_problem::is_podcast(feed.medium.as_deref());
    for (guid, url) in feed.feed_links_mut(publisher) {
        if let Some(old) = guid.as_deref()
            && let Some(target) = old_link_targets(old, url.as_deref(), targets)
                .find(|target| target_guid.is_none_or(|guid| guid == target.guid))
        {
            *guid = Some(target.guid.clone());
            changed += 1;
        }
    }
    changed
}

impl Finding {
    fn naming(mut self, url: &str) -> Self {
        self.url = Some(url.to_owned());
        self
    }
}

/// Give the reason of `finding` for a feed that Studio cannot write, when that
/// reason differs from [`Finding::reason`] (ADR 0256 item 21). Such a feed
/// gets no write, so the reason does not speak of the write. The kind and the
/// repair give the decision. Call this before a caller removes the repair.
#[must_use]
pub fn read_only_reason(finding: &Finding, language: Language) -> Option<String> {
    match finding.kind {
        FindingKind::NoPublisherPage => Some(String::new()),
        FindingKind::NoArtistPage if finding.repair == Some(RepairKind::MakeItTheArtistLink) => {
            let title = finding.target_title.as_deref().unwrap_or_default();
            Some(text::text(
                language,
                "reason-link-no-role-read-only",
                &[("title", Value::Text(title))],
            ))
        }
        FindingKind::NoArtistPage => {
            Some(text::text(language, "reason-no-artist-page-read-only", &[]))
        }
        _ => None,
    }
}

/// The facts that the caller gathers before the check (ADR 0174 item 4).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    /// The HTTP status of each missing file.
    pub missing_files: HashMap<String, u16>,
    /// The feeds that remote items can name (ADR 0247 item 8).
    pub link_targets: Vec<LinkTarget>,
    /// The public address of the feed.
    pub public_address: Option<String>,
    /// The links that [`crate::move_link::check`] refuses. The check gives
    /// no finding for them (ADR 0174 item 5).
    pub refused_links: Vec<String>,
    /// True when the draft changes the self link of the base. ADR 0126
    /// item 6 then gives its notice in Review, and the check gives no
    /// `self_link_differs` finding (ADR 0174 item 7).
    pub self_changed: bool,
    /// The `Content-Length` of each enclosure URL, from a read.
    pub content_lengths: HashMap<String, u64>,
    /// The `http` URLs whose `https` address gives the same file
    /// (ADR 0174 item 14).
    pub same_https: HashSet<String>,
    /// The chain that the read of the tag followed. The first URL is the
    /// tag. The last URL is the end of the chain. It is none when no read
    /// ran.
    pub move_chain: Option<Vec<String>>,
    /// What the index holds for the feed (ADR 0175 item 2). It is none when
    /// no read ran, and always none for a feed with no `podcast:guid`,
    /// because the check sends no request for such a feed.
    pub index: Option<IndexFacts>,
    /// The GUID that Studio keeps for this feed (ADR 0249 item 6).
    pub known_guid: Option<String>,
    /// The GUID of the last hosted read (ADR 0249 item 6).
    pub read_guid: Option<String>,
}

/// Examine `feed` and give its findings, with the texts in `language`. The
/// function sends no request and changes nothing.
#[expect(
    clippy::too_many_lines,
    reason = "The check keeps its finding sequence in one place"
)]
#[must_use]
pub fn check(feed: &Feed, facts: &Facts, language: Language) -> Vec<Finding> {
    let mut found = Vec::new();
    if let (Some(known), Some(read)) = (&facts.known_guid, &facts.read_guid)
        && !crate::pipeline::has_placeholder_guid(read)
        && read != known
        && feed.podcast_guid.as_deref() != Some(known.as_str())
    {
        let short: String = known.chars().take(8).collect();
        found.push(Finding {
            kind: FindingKind::GuidChangedOutside,
            level: FindingLevel::Warning,
            title: text::text(language, "title-guid-changed-outside", &[]),
            reason: text::text(
                language,
                "reason-guid-changed-outside",
                &[("known", Value::Text(known)), ("read", Value::Text(read))],
            ),
            entry: None,
            repair: Some(RepairKind::PutBackGuid),
            second_repair: Some(RepairKind::KeepNewGuid),
            known_short: Some(short),
            url: None,
            field: None,
            place: None,
            target_title: None,
        });
    }
    if let Some(refusal) = page_refusal(feed) {
        let (kind, title) = match refusal {
            PageRefusal::NoArtistPage => (
                FindingKind::NoArtistPage,
                text::text(language, "title-no-artist-page", &[]),
            ),
            PageRefusal::NoPublisherPage => (
                FindingKind::NoPublisherPage,
                text::text(language, "title-no-publisher-page", &[]),
            ),
        };
        let no_role_link = (kind == FindingKind::NoArtistPage)
            .then(|| link_with_no_role(feed))
            .flatten();
        let (reason, repair, second_repair, url, target_title) = if let Some(link) = no_role_link {
            let target_title = no_role_link_title(link, &facts.link_targets);
            let title = target_title.as_deref().unwrap_or_default();
            (
                text::text(
                    language,
                    "reason-link-no-role",
                    &[("title", Value::Text(title))],
                ),
                Some(RepairKind::MakeItTheArtistLink),
                Some(RepairKind::LinkAPage),
                link.feed_url.clone(),
                target_title,
            )
        } else {
            (
                match kind {
                    FindingKind::NoArtistPage => text::text(language, "reason-no-artist-page", &[]),
                    FindingKind::NoPublisherPage => {
                        text::text(language, "reason-no-publisher-page", &[])
                    }
                    _ => unreachable!(),
                },
                Some(RepairKind::LinkAPage),
                None,
                None,
                None,
            )
        };
        found.push(Finding {
            kind,
            level: FindingLevel::Stop,
            title,
            reason,
            entry: None,
            repair,
            second_repair,
            known_short: None,
            url,
            field: None,
            place: None,
            target_title,
        });
    }
    check_old_links(feed, facts, language, &mut found);
    if let Some(podroll) = &feed.podroll {
        for (index, entry) in podroll.remote_items.iter().enumerate() {
            if entry.value.feed_guid.as_deref().is_none_or(str::is_empty) {
                let has_url = entry
                    .value
                    .feed_url
                    .as_deref()
                    .is_some_and(|url| !url.is_empty());
                found.push(Finding {
                    kind: FindingKind::PodrollNoGuid,
                    level: FindingLevel::Warning,
                    title: text::text(
                        language,
                        "title-podroll-no-guid",
                        &[("number", Value::Text(&(index + 1).to_string()))],
                    ),
                    reason: text::text(language, "reason-podroll-no-guid", &[]),
                    entry: Some(index.to_string()),
                    repair: Some(if has_url {
                        RepairKind::FindTheGuid
                    } else {
                        RepairKind::RemoveTheEntry
                    }),
                    second_repair: has_url.then_some(RepairKind::RemoveTheEntry),
                    known_short: None,
                    url: entry.value.feed_url.clone(),
                    field: None,
                    place: None,
                    target_title: None,
                });
            }
        }
    }
    check_links(feed, facts, language, &mut found);
    check_release(feed, language, &mut found);
    check_move(feed, facts, language, &mut found);
    check_date_text(
        feed.pub_date.as_deref(),
        Some(&text::text(language, "name-the-feed", &[])),
        (None, Some("pub_date".into())),
        language,
        &mut found,
    );
    check_date_text(
        feed.last_build_date.as_deref(),
        None,
        (None, None),
        language,
        &mut found,
    );
    let podcast = crate::medium_problem::is_podcast(feed.medium.as_deref());
    let has_tracks = feed.medium.as_deref().is_none_or(|medium| {
        matches!(
            crate::medium_problem::edited_medium(medium),
            Some("music" | "musicL")
        )
    });
    for (index, entry) in feed.items.iter().enumerate() {
        let field = format!("items/{index}/pub_date");
        let title = entry.value.title.clone().unwrap_or_else(|| {
            if podcast {
                text::text(language, "name-an-episode", &[])
            } else {
                text::text(language, "name-a-track", &[])
            }
        });
        check_date_text(
            entry.value.pub_date.as_deref(),
            Some(&title),
            (entry.value.guid.clone(), Some(field.clone())),
            language,
            &mut found,
        );
        if entry.value.pub_date.is_none() {
            let mut finding = notice(
                FindingKind::NoPubDate,
                text::text(
                    language,
                    "title-no-pub-date",
                    &[("name", Value::Text(&title))],
                ),
                text::text(
                    language,
                    "reason-no-pub-date",
                    &[(
                        "kind",
                        Value::Text(if podcast { "episode" } else { "track" }),
                    )],
                ),
                entry.value.guid.clone(),
                Some(RepairKind::OpenTheTrack),
            );
            finding.field = Some(field);
            found.push(finding);
        }
        if !podcast {
            check_item(&entry.value, index, has_tracks, facts, language, &mut found);
        }
    }
    for (index, live) in feed.live_items.iter().enumerate() {
        let title = live
            .item
            .title
            .clone()
            .unwrap_or_else(|| text::text(language, "name-a-live-show", &[]));
        check_date_text(
            live.item.pub_date.as_deref(),
            Some(&title),
            (
                live.item.guid.clone(),
                Some(format!("live_items/{index}/item/pub_date")),
            ),
            language,
            &mut found,
        );
    }
    check_recipient_types(feed, language, &mut found);
    check_fee_values(feed, language, &mut found);
    check_time_splits(feed, podcast, language, &mut found);
    check_short_addresses(feed, language, &mut found);
    check_support_addresses(feed, language, &mut found);
    check_images(feed, facts, language, &mut found);
    index::check_index(feed, facts, language, &mut found);
    if feed.language.as_deref().is_none_or(|l| l.trim().is_empty()) {
        found.push(Finding {
            kind: FindingKind::NoLanguage,
            level: FindingLevel::Question,
            title: text::text(language, "title-no-language", &[]),
            reason: text::text(language, "reason-no-language", &[]),
            entry: None,
            repair: Some(RepairKind::SelectALanguage),
            second_repair: None,
            known_short: None,
            url: None,
            field: None,
            place: None,
            target_title: None,
        });
    }
    found.extend(crate::missing_file::findings(
        feed,
        &facts.missing_files,
        language,
    ));
    found
}

/// `name` is the name of the item or of the feed. `None` is the build date of
/// the feed.
fn check_date_text(
    text: Option<&str>,
    name: Option<&str>,
    (entry, field): (Option<String>, Option<String>),
    language: Language,
    found: &mut Vec<Finding>,
) {
    let Some(text) = text else { return };
    if crate::datetime::parse_rfc2822(text).is_some() {
        return;
    }
    let correction = crate::datetime::correct_rfc2822(text);
    let repair = if name.is_none() {
        None
    } else if correction.is_some() {
        Some(RepairKind::CorrectTheDate)
    } else {
        field
            .as_deref()
            .filter(|path| path.starts_with("items/"))
            .map(|_| RepairKind::OpenTheTrack)
    };
    let date = ("date", Value::Text(text));
    let (title, reason) = match name {
        None => (
            text::text(language, "title-build-date-not-read", &[]),
            text::text(language, "reason-build-date-not-read", &[date]),
        ),
        Some(name) => (
            text::text(
                language,
                "title-date-not-read",
                &[("name", Value::Text(name))],
            ),
            text::text(language, "reason-date-not-read", &[date]),
        ),
    };
    let mut finding = notice(FindingKind::DateNotRead, title, reason, entry, repair);
    // The finding keeps the corrected text in `url`, and the API gives it as
    // `correction` (ADR 0304 item 10).
    finding.url = correction;
    finding.field = field;
    found.push(finding);
}

fn notice(
    kind: FindingKind,
    title: String,
    reason: String,
    entry: Option<String>,
    repair: Option<RepairKind>,
) -> Finding {
    Finding {
        kind,
        level: FindingLevel::Notice,
        title,
        reason,
        entry,
        repair,
        second_repair: None,
        known_short: None,
        url: None,
        field: None,
        place: None,
        target_title: None,
    }
}

fn check_old_links(feed: &Feed, facts: &Facts, language: Language, found: &mut Vec<Finding>) {
    for link in old_links(feed, &facts.link_targets) {
        let name = link
            .target
            .title
            .clone()
            .or_else(|| link.target.url.clone())
            .unwrap_or_else(|| link.target.guid.clone());
        let finding = Finding {
            kind: FindingKind::LinkGuidOld,
            level: FindingLevel::Warning,
            title: text::text(
                language,
                "title-link-old-guid",
                &[("name", Value::Text(&name))],
            ),
            reason: text::text(
                language,
                "reason-link-old-guid",
                &[
                    ("old", Value::Text(&link.old_guid)),
                    ("name", Value::Text(&name)),
                    ("guid", Value::Text(&link.target.guid)),
                ],
            ),
            entry: None,
            repair: Some(RepairKind::UseTheGuidOf),
            second_repair: None,
            known_short: None,
            url: link.target.url,
            field: None,
            place: None,
            target_title: Some(name),
        };
        found.push(finding);
    }
}

fn check_release(feed: &Feed, language: Language, found: &mut Vec<Finding>) {
    if feed.medium.as_deref() != Some("music") {
        return;
    }
    if feed.items.is_empty() && feed.live_items.is_empty() {
        found.push(notice(
            FindingKind::NoTracks,
            text::text(language, "title-no-tracks", &[]),
            text::text(language, "reason-no-tracks", &[]),
            None,
            Some(RepairKind::AddTracks),
        ));
    }
    if feed.image.as_deref().is_none_or(str::is_empty)
        && feed
            .rss_image
            .as_ref()
            .and_then(|i| i.url.as_deref())
            .is_none_or(str::is_empty)
    {
        found.push(notice(
            FindingKind::NoCover,
            text::text(language, "title-no-cover", &[]),
            text::text(language, "reason-no-cover", &[]),
            None,
            Some(RepairKind::AddACover),
        ));
    }
    let has_recipient = feed.values.iter().any(|v| !v.value.recipients.is_empty())
        || feed.items.iter().any(|i| {
            i.value
                .values
                .iter()
                .any(|v| !v.value.recipients.is_empty())
        });
    if !has_recipient {
        found.push(notice(
            FindingKind::NoRecipient,
            text::text(language, "title-no-recipient", &[]),
            text::text(language, "reason-no-recipient", &[]),
            None,
            Some(RepairKind::AddARecipient),
        ));
    }
}

/// The part of the feed that holds a recipient.
#[derive(Clone, Copy)]
enum FeePlace<'a> {
    Feed,
    Track(usize, Option<&'a str>),
    Episode(Option<&'a str>),
    LiveShow(Option<&'a str>),
}

/// The reason of an unknown fee value. Each place has one message.
fn fee_reason(place: FeePlace<'_>, fee: &str, language: Language) -> String {
    let fee = ("fee", Value::Text(fee));
    match place {
        FeePlace::Feed => text::text(language, "reason-unknown-fee-feed", &[fee]),
        FeePlace::Track(number, title) => {
            let title = crate::feed::title_part(language, title, false);
            let values = [
                ("number", Value::Text(&number.to_string())),
                ("title", Value::Text(&title)),
                fee,
            ];
            text::text(language, "reason-unknown-fee-track", &values)
        }
        FeePlace::Episode(title) => {
            let title = crate::feed::title_part(language, title, true);
            let values = [("title", Value::Text(&title)), fee];
            text::text(language, "reason-unknown-fee-episode", &values)
        }
        FeePlace::LiveShow(title) => {
            let title = crate::feed::title_part(language, title, false);
            let values = [("title", Value::Text(&title)), fee];
            text::text(language, "reason-unknown-fee-live-show", &values)
        }
    }
}

/// Warn about each unknown fee value (ADR 0377 item 24).
fn check_fee_values(feed: &Feed, language: Language, found: &mut Vec<Finding>) {
    use crate::feed::{Entry, FeeReading, Recipient, ValueBlock};

    let mut check = |values: &[Entry<ValueBlock>], parent: &str, place: FeePlace<'_>| {
        let mut check_recipients = |recipients: &[Entry<Recipient>], path: &str| {
            for (index, recipient) in recipients.iter().enumerate() {
                let Some(fee) = recipient.fee.as_deref() else {
                    continue;
                };
                if FeeReading::of(Some(fee)) != FeeReading::Unknown {
                    continue;
                }
                let name = recipient
                    .name
                    .as_deref()
                    .filter(|name| !name.is_empty())
                    .map_or_else(
                        || text::text(language, "name-this-recipient", &[]),
                        str::to_owned,
                    );
                found.push(Finding {
                    kind: FindingKind::UnknownFee,
                    level: FindingLevel::Warning,
                    title: text::text(
                        language,
                        "title-unknown-fee",
                        &[("name", Value::Text(&name))],
                    ),
                    reason: fee_reason(place, fee, language),
                    entry: None,
                    repair: None,
                    second_repair: None,
                    known_short: None,
                    url: None,
                    field: Some(format!("{path}/recipients/{index}/fee")),
                    place: None,
                    target_title: None,
                });
            }
        };
        for (index, block) in values.iter().enumerate() {
            let path = format!("{parent}values/{index}");
            check_recipients(&block.recipients, &path);
            for (index, split) in block.time_splits.iter().enumerate() {
                check_recipients(&split.recipients, &format!("{path}/time_splits/{index}"));
            }
        }
    };
    check(&feed.values, "", FeePlace::Feed);
    let podcast = crate::medium_problem::is_podcast(feed.medium.as_deref());
    for (index, item) in feed.items.iter().enumerate() {
        let title = item.title.as_deref();
        let place = if podcast {
            FeePlace::Episode(title)
        } else {
            FeePlace::Track(index + 1, title)
        };
        check(&item.values, &format!("items/{index}/"), place);
    }
    for (index, live) in feed.live_items.iter().enumerate() {
        check(
            &live.item.values,
            &format!("live_items/{index}/item/"),
            FeePlace::LiveShow(live.item.title.as_deref()),
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum TimeSplitCause {
    Start,
    Duration,
    Recipient,
    FeedGuid,
    ItemEnd,
    Nested,
}

impl TimeSplitCause {
    fn code(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Duration => "duration",
            Self::Recipient => "recipient",
            Self::FeedGuid => "feed_guid",
            Self::ItemEnd => "item_end",
            Self::Nested => "nested",
        }
    }
}

fn time_split_cause(split: &ValueTimeSplit, end: Option<f64>) -> Option<TimeSplitCause> {
    let number = |value: Option<&str>| {
        value
            .and_then(|s| s.trim().parse::<f64>().ok())
            .filter(|n| n.is_finite())
    };
    let Some(start) = number(split.start_time.as_deref()).filter(|n| *n >= 0.0) else {
        return Some(TimeSplitCause::Start);
    };
    if number(split.duration.as_deref()).is_none_or(|n| n <= 0.0) {
        return Some(TimeSplitCause::Duration);
    }
    if split.remote_items.is_empty() && split.recipients.is_empty() {
        return Some(TimeSplitCause::Recipient);
    }
    if split.remote_items.iter().any(|remote| {
        remote
            .feed_guid
            .as_deref()
            .is_none_or(|guid| guid.trim().is_empty())
    }) {
        return Some(TimeSplitCause::FeedGuid);
    }
    end.filter(|end| start >= *end)
        .map(|_| TimeSplitCause::ItemEnd)
}

fn check_time_splits(feed: &Feed, podcast: bool, language: Language, found: &mut Vec<Finding>) {
    // A playlist and a publisher feed have no page for an item.
    let has_item_page = !feed.medium.as_deref().is_some_and(|medium| {
        ["musicl", "publisher"]
            .iter()
            .any(|kind| medium.eq_ignore_ascii_case(kind))
    });
    let mut check = |item: &Item, index, end, live| {
        let mut count = 0;
        let mut causes = BTreeMap::new();
        for split in item.values.iter().flat_map(|block| &block.time_splits) {
            if let Some(cause) = time_split_cause(split, end) {
                count += 1;
                causes.entry(cause).or_insert(split.start_time.as_deref());
            }
            // An inner time split is defective at each start time.
            if split.nested_time_splits > 0 {
                count += split.nested_time_splits;
                causes
                    .entry(TimeSplitCause::Nested)
                    .or_insert(split.start_time.as_deref());
            }
        }
        if count == 0 {
            return;
        }
        let name = item
            .title
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .map_or_else(
                || match (live, podcast) {
                    (true, _) => text::text(language, "name-a-live-show", &[]),
                    (false, true) => text::text(language, "name-an-episode", &[]),
                    (false, false) => text::text(language, "name-a-track", &[]),
                },
                str::to_owned,
            );
        let reasons = causes
            .into_iter()
            .map(|(cause, start)| {
                let split = if let Some(start) = start.filter(|start| !start.trim().is_empty()) {
                    text::text(
                        language,
                        "name-time-split-with-start",
                        &[("start", Value::Text(start))],
                    )
                } else {
                    text::text(language, "name-time-split", &[])
                };
                text::text(
                    language,
                    "reason-time-split",
                    &[
                        ("cause", Value::Text(cause.code())),
                        ("split", Value::Text(&split)),
                    ],
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        let mut finding = notice(
            FindingKind::BadTimeSplit,
            text::text(
                language,
                "title-bad-time-split",
                &[("name", Value::Text(&name)), ("count", Value::count(count))],
            ),
            reasons,
            item.guid.clone(),
            has_item_page.then_some(RepairKind::OpenTheTrack),
        );
        finding.field = Some(if live {
            format!("live_items/{index}/item/values")
        } else {
            format!("items/{index}/values")
        });
        found.push(finding);
    };
    for (index, item) in feed.items.iter().enumerate() {
        // A duration of 0 is a placeholder, so the end is not known.
        let end = item
            .duration
            .as_deref()
            .and_then(|duration| {
                let whole = crate::duration::parse_duration(duration)?;
                let fraction = duration
                    .trim()
                    .split_once('.')
                    .map_or("0", |(_, part)| part);
                format!("{whole}.{fraction}").parse::<f64>().ok()
            })
            .filter(|end| *end > 0.0);
        check(item, index, end, false);
    }
    for (index, live) in feed.live_items.iter().enumerate() {
        check(&live.item, index, None, true);
    }
}

/// One finding for each address field that lacks `https://` and that the
/// repair can complete (ADR 0245 items 1 and 2).
fn check_short_addresses(feed: &Feed, language: Language, found: &mut Vec<Finding>) {
    for bad in feed.bad_addresses(language) {
        if crate::feed::short_address_repair(&bad.value).is_none() {
            continue;
        }
        found.push(Finding {
            kind: FindingKind::ShortAddress,
            level: FindingLevel::Stop,
            title: text::text(
                language,
                "title-short-address",
                &[("place", Value::Text(&bad.place))],
            ),
            reason: text::text(
                language,
                "reason-short-address",
                &[("value", Value::Text(&bad.value))],
            ),
            entry: None,
            repair: Some(RepairKind::AddHttps),
            second_repair: None,
            known_short: None,
            url: Some(bad.value),
            field: Some(bad.field),
            place: Some(bad.place),
            target_title: None,
        });
    }
}

/// One finding with the level Stop for each support link with no address
/// (ADR 0309 item 2). The write refuses such a link (ADR 0309 item 3).
fn check_support_addresses(feed: &Feed, language: Language, found: &mut Vec<Finding>) {
    for empty in feed.empty_support_addresses(language) {
        let place = empty.link_place.as_deref().unwrap_or(&empty.place);
        found.push(Finding {
            kind: FindingKind::NoSupportAddress,
            level: FindingLevel::Stop,
            title: text::text(
                language,
                "title-no-support-address",
                &[("place", Value::Text(place))],
            ),
            reason: text::text(language, "reason-no-support-address", &[]),
            entry: None,
            repair: None,
            second_repair: None,
            known_short: None,
            url: None,
            field: Some(empty.field),
            place: Some(empty.place),
            target_title: None,
        });
    }
}

fn check_recipient_types(feed: &Feed, language: Language, found: &mut Vec<Finding>) {
    use crate::keysend::{AddressFormat, address_format};
    let mut seen = HashSet::new();
    let mut recipients = feed.values.iter().flat_map(|v| &v.value.recipients).chain(
        feed.items
            .iter()
            .flat_map(|i| i.value.values.iter().flat_map(|v| &v.value.recipients)),
    );
    for recipient in &mut recipients {
        let Some(address) = recipient.value.address.as_deref() else {
            continue;
        };
        let Some(format) = address_format(address) else {
            continue;
        };
        let is_wrong = matches!(
            (recipient.value.recipient_type.as_deref(), format),
            (Some("node"), AddressFormat::Lnurl) | (Some("lnaddress"), AddressFormat::Node)
        );
        if !is_wrong {
            continue;
        }
        if !seen.insert(address) {
            continue;
        }
        let value = [("address", Value::Text(address))];
        let (reason, repair) = match format {
            AddressFormat::Lnurl => (
                text::text(language, "reason-lnurl-address-in-node-type", &value),
                RepairKind::UseLnurlAddress,
            ),
            AddressFormat::Node => (
                text::text(language, "reason-node-address-in-lnurl-type", &value),
                RepairKind::UseNodeAddress,
            ),
        };
        let name = recipient
            .value
            .name
            .as_deref()
            .filter(|n| !n.is_empty())
            .map_or_else(
                || text::text(language, "name-this-recipient", &[]),
                str::to_owned,
            );
        let title = text::text(
            language,
            "title-wrong-address-type",
            &[("name", Value::Text(&name))],
        );
        found.push(
            notice(
                FindingKind::WrongAddressType,
                title,
                reason,
                None,
                Some(repair),
            )
            .naming(address),
        );
    }
}

fn is_refused(facts: &Facts, link: &str) -> bool {
    facts.refused_links.iter().any(|r| r == link)
}

/// The findings about the self link and the tag (items 7 and 12).
fn check_links(feed: &Feed, facts: &Facts, language: Language, found: &mut Vec<Finding>) {
    let Some(public) = facts.public_address.as_deref() else {
        return;
    };
    let Some(link) = feed.self_url() else {
        found.push(notice(
            FindingKind::NoSelfLink,
            text::text(language, "title-no-self-link", &[]),
            text::text(language, "reason-no-self-link", &[]),
            None,
            Some(RepairKind::AddTheLink),
        ));
        return;
    };
    let link_spelling = link != public && same_but_spelling(link, public);
    let tag = feed.new_feed_url.as_deref();
    let tag_spelling = tag.is_some_and(|t| t != public && same_but_spelling(t, public));
    if link != public && !link_spelling && !facts.self_changed && !is_refused(facts, link) {
        found.push(notice(
            FindingKind::SelfLinkDiffers,
            text::text(language, "title-self-link-differs", &[]),
            text::text(
                language,
                "reason-self-link-differs",
                &[("link", Value::Text(link)), ("public", Value::Text(public))],
            ),
            None,
            Some(RepairKind::UseThePublicAddress),
        ));
    }
    let spelling_link = link_spelling && !is_refused(facts, link);
    let spelling_tag = tag_spelling && tag.is_some_and(|t| !is_refused(facts, t));
    if spelling_link || spelling_tag {
        let reason = match (spelling_link, spelling_tag) {
            (true, true) => text::text(language, "reason-link-and-tag-spelling", &[]),
            (true, false) => text::text(language, "reason-self-link-spelling", &[]),
            _ => text::text(language, "reason-tag-spelling", &[]),
        };
        found.push(notice(
            FindingKind::SelfLinkSpelling,
            text::text(language, "title-address-spelling", &[]),
            reason,
            None,
            Some(RepairKind::UseThePublicAddress),
        ));
    }
}

/// The finding about the chain of the tag (item 13).
fn check_move(feed: &Feed, facts: &Facts, language: Language, found: &mut Vec<Finding>) {
    let (Some(tag), Some(chain)) = (feed.new_feed_url.as_deref(), facts.move_chain.as_ref()) else {
        return;
    };
    let Some(end) = chain.last() else {
        return;
    };
    if end == tag || is_refused(facts, tag) {
        return;
    }
    found.push(notice(
        FindingKind::MoveNotConfirmed,
        text::text(language, "title-move-not-confirmed", &[]),
        text::text(
            language,
            "reason-move-not-confirmed",
            &[
                ("tag", Value::Text(tag)),
                ("chain", Value::Text(&chain.join(" → "))),
            ],
        ),
        None,
        None,
    ));
}

/// The findings about one item (items 7 and 14).
fn check_item(
    item: &crate::feed::Item,
    index: usize,
    has_tracks: bool,
    facts: &Facts,
    language: Language,
    found: &mut Vec<Finding>,
) {
    let name = item
        .title
        .as_deref()
        .filter(|t| !t.trim().is_empty())
        .map_or_else(|| text::text(language, "name-a-track", &[]), str::to_owned);
    let name = [("name", Value::Text(&name))];
    let entry = item.guid.clone();
    let Some(enclosure) = &item.enclosure else {
        let mut finding = notice(
            FindingKind::NoAudioFile,
            text::text(language, "title-no-audio-file", &name),
            text::text(language, "reason-no-audio-file", &[]),
            entry,
            Some(RepairKind::OpenTheTrack),
        );
        finding.field = Some(format!("items/{index}/enclosure"));
        found.push(finding);
        return;
    };
    let length = enclosure.length.as_deref().map(str::trim);
    let size = length.and_then(|l| l.parse::<u64>().ok()).unwrap_or(0);
    if length.is_none_or(|l| l.is_empty() || l == "0") {
        let reason = if length == Some("0") {
            text::text(language, "reason-size-zero", &[])
        } else {
            text::text(language, "reason-size-absent", &[])
        };
        found.push(notice(
            FindingKind::NoFileSize,
            text::text(language, "title-no-file-size", &name),
            reason,
            entry.clone(),
            Some(RepairKind::ReadTheSize),
        ));
    } else if let Some(url) = enclosure.url.as_deref()
        && let Some(host_size) = facts.content_lengths.get(url)
        && *host_size != size
    {
        found.push(notice(
            FindingKind::WrongFileSize,
            text::text(language, "title-wrong-file-size", &name),
            text::text(
                language,
                "reason-wrong-file-size",
                &[
                    ("size", Value::Text(&size.to_string())),
                    ("host", Value::Text(&host_size.to_string())),
                ],
            ),
            entry.clone(),
            Some(RepairKind::ReadTheSize),
        ));
    }
    if let Some(url) = enclosure.url.as_deref()
        && facts.same_https.contains(url)
        && url.starts_with("http://")
    {
        found.push(
            notice(
                FindingKind::HttpFile,
                text::text(language, "title-http-file", &name),
                text::text(language, "reason-https-same-file", &[]),
                entry.clone(),
                Some(RepairKind::UseTheHttpsAddress),
            )
            .naming(url),
        );
    }
    if has_tracks && item.duration.as_deref().is_none_or(|d| d.trim().is_empty()) {
        let mut finding = notice(
            FindingKind::NoDuration,
            text::text(language, "title-no-duration", &name),
            text::text(language, "reason-no-duration", &[]),
            entry,
            Some(RepairKind::OpenTheTrack),
        );
        finding.field = Some(format!("items/{index}/duration"));
        found.push(finding);
    }
}

/// The finding about the image of the feed (item 14). The `itunes:image`
/// and the RSS image can name the same URL. That URL gives one finding.
fn check_images(feed: &Feed, facts: &Facts, language: Language, found: &mut Vec<Finding>) {
    let rss = feed.rss_image.as_ref().and_then(|i| i.url.as_deref());
    let mut urls = vec![feed.image.as_deref(), rss];
    urls.dedup();
    for url in urls.into_iter().flatten() {
        if url.starts_with("http://") && facts.same_https.contains(url) {
            found.push(
                notice(
                    FindingKind::HttpFile,
                    text::text(language, "title-http-image", &[]),
                    text::text(language, "reason-https-same-file", &[]),
                    None,
                    Some(RepairKind::UseTheHttpsAddress),
                )
                .naming(url),
            );
        }
    }
}

/// True when `a` and `b` differ only in spelling (ADR 0174 item 12). The
/// two URLs are equal after these changes: lowercase the scheme and the
/// host, remove the default port, and give an empty path the path `/`.
/// Equal text is not a spelling difference.
#[must_use]
pub fn same_but_spelling(a: &str, b: &str) -> bool {
    if a == b {
        return false;
    }
    matches!((normalize(a), normalize(b)), (Some(x), Some(y)) if x == y)
}

/// The spelling form of an absolute `http` or `https` URL, or none.
fn normalize(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let (userinfo, hostport) = authority
        .rsplit_once('@')
        .map_or(("", authority), |(u, h)| (u, h));
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if !p.contains(']') && p.bytes().all(|c| c.is_ascii_digit()) => (h, p),
        _ => (hostport, ""),
    };
    if host.is_empty() {
        return None;
    }
    let default = if scheme == "http" { "80" } else { "443" };
    let mut out = format!("{scheme}://");
    if !userinfo.is_empty() {
        out.push_str(userinfo);
        out.push('@');
    }
    out.push_str(&host.to_ascii_lowercase());
    if !port.is_empty() && port != default {
        out.push(':');
        out.push_str(port);
    }
    if !tail.starts_with('/') {
        out.push('/');
    }
    out.push_str(tail);
    Some(out)
}

/// Check an item value block with the release recipient checks, and give the
/// reason of the first problem in `language`.
#[must_use]
pub fn value_problem(block: &crate::feed::ValueBlock, language: Language) -> Option<String> {
    let feed = Feed {
        medium: Some("music".into()),
        values: vec![crate::feed::Entry::new(block.clone())],
        ..Feed::default()
    };
    let mut findings = Vec::new();
    check_recipient_types(&feed, language, &mut findings);
    check_release(&feed, language, &mut findings);
    findings
        .into_iter()
        .find(|f| {
            matches!(
                f.kind,
                FindingKind::WrongAddressType | FindingKind::NoRecipient
            )
        })
        .map(|finding| finding.reason)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::{
        AtomLink, Enclosure, Entry, Item, LiveItem, Publisher, Recipient, RemoteItem, RssImage,
        ValueBlock,
    };

    const PUBLIC: &str = "https://music.example/feed.xml";

    fn facts() -> Facts {
        Facts {
            public_address: Some(PUBLIC.to_owned()),
            ..Facts::default()
        }
    }

    #[test]
    fn a_support_link_with_no_address_stops_the_write() {
        use crate::feed::Funding;
        let mut feed = clean();
        feed.fundings.push(Entry::new(Funding {
            label: "Support me".to_owned(),
            url: None,
        }));
        feed.fundings.push(Entry::new(Funding {
            label: "Shop".to_owned(),
            url: Some("https://shop.example".to_owned()),
        }));
        let mut item = Item::default();
        item.fundings.push(Entry::new(Funding {
            url: Some("  ".to_owned()),
            ..Funding::default()
        }));
        feed.items.push(Entry::new(item));
        let found: Vec<_> = check(&feed, &facts(), Language::En)
            .into_iter()
            .filter(|f| f.kind == FindingKind::NoSupportAddress)
            .collect();
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found.iter().all(|f| f.level == FindingLevel::Stop));
        assert_eq!(found[0].field.as_deref(), Some("fundings/0/url"));
        assert_eq!(found[0].title, "Support link has no address");
        assert_eq!(found[1].field.as_deref(), Some("items/0/fundings/0/url"));
    }

    /// A feed with no condition of the table.
    fn clean() -> Feed {
        let mut feed = Feed {
            language: Some("en".to_owned()),
            ..Feed::default()
        };
        feed.atom_links.push(Entry::new(AtomLink {
            href: Some(PUBLIC.to_owned()),
            rel: Some("self".to_owned()),
            ..AtomLink::default()
        }));
        feed
    }

    #[test]
    fn outside_guid_change_gives_two_repairs_only_when_the_draft_has_not_put_it_back() {
        let mut feed = clean();
        feed.podcast_guid = Some("B-83685084-new".to_owned());
        let mut facts = facts();
        facts.known_guid = Some("A-83685084-known".to_owned());
        facts.read_guid = Some("B-83685084-new".to_owned());
        let found = check(&feed, &facts, Language::En);
        let finding = found
            .iter()
            .find(|f| f.kind == FindingKind::GuidChangedOutside)
            .expect("ADR 0249 item 6: fix check when changed GUID facts do not give a finding");
        assert_eq!(
            finding.level,
            FindingLevel::Warning,
            "ADR 0249 item 6: fix check level"
        );
        assert_eq!(
            finding.title, "The GUID changed outside Studio",
            "ADR 0249 item 6: fix check title"
        );
        assert_eq!(
            finding.reason,
            "Studio knows this feed as A-83685084-known. The hosted file now has B-83685084-new. Payments from other music feeds that name A-83685084-known stop. A second change has the same effect for feeds that name B-83685084-new.",
            "ADR 0249 item 6: fix check reason"
        );
        assert_eq!(
            finding.repair,
            Some(RepairKind::PutBackGuid),
            "ADR 0249 item 6: fix check first repair"
        );
        assert_eq!(
            finding.second_repair,
            Some(RepairKind::KeepNewGuid),
            "ADR 0249 item 6: fix check second repair"
        );
        assert_eq!(
            finding.known_short.as_deref(),
            Some("A-836850"),
            "ADR 0249 item 6: fix check short GUID"
        );

        feed.podcast_guid = facts.known_guid.clone();
        assert!(
            !check(&feed, &facts, Language::En)
                .iter()
                .any(|f| f.kind == FindingKind::GuidChangedOutside),
            "ADR 0249 item 6: fix check put-back condition"
        );
        feed.podcast_guid = facts.read_guid.clone();
        facts.read_guid = facts.known_guid.clone();
        assert!(
            !check(&feed, &facts, Language::En)
                .iter()
                .any(|f| f.kind == FindingKind::GuidChangedOutside),
            "ADR 0249 item 6: fix check equal GUID condition"
        );
        facts.read_guid = Some("pending-outside".to_owned());
        assert!(
            !check(&feed, &facts, Language::En)
                .iter()
                .any(|f| f.kind == FindingKind::GuidChangedOutside),
            "ADR 0249 item 6: fix check placeholder condition"
        );
        facts.read_guid = Some("B-83685084-new".to_owned());
        facts.known_guid = None;
        assert!(
            !check(&feed, &facts, Language::En)
                .iter()
                .any(|f| f.kind == FindingKind::GuidChangedOutside),
            "ADR 0249 item 6: fix check missing-known condition"
        );
    }

    #[test]
    fn podroll_entries_without_guids_give_warning_repairs_by_address() {
        let mut feed = clean();
        feed.podroll = Some(crate::feed::Podroll {
            remote_items: vec![
                Entry::new(RemoteItem {
                    feed_url: Some("https://a.example/feed.xml".into()),
                    ..RemoteItem::default()
                }),
                Entry::new(RemoteItem::default()),
            ],
        });
        let found: Vec<_> = check(&feed, &facts(), Language::En)
            .into_iter()
            .filter(|finding| finding.kind == FindingKind::PodrollNoGuid)
            .collect();
        assert_eq!(
            found.len(),
            2,
            "ADR 0268 item 14: give one Warning for each entry without a GUID"
        );
        assert_eq!(
            found[0].title,
            "Recommended music: entry 1 has no feed GUID"
        );
        assert_eq!(found[0].reason, "Apps cannot find this entry.");
        assert_eq!(found[0].level, FindingLevel::Warning);
        assert_eq!(found[0].repair, Some(RepairKind::FindTheGuid));
        assert_eq!(found[0].second_repair, Some(RepairKind::RemoveTheEntry));
        assert_eq!(found[1].repair, Some(RepairKind::RemoveTheEntry));
        assert_eq!(found[1].second_repair, None);
    }

    fn track(title: &str, length: Option<&str>, duration: Option<&str>) -> Entry<Item> {
        Entry::new(Item {
            title: Some(title.to_owned()),
            guid: Some(format!("guid-{title}")),
            pub_date: Some("Fri, 30 Oct 2026 20:00:00 +0000".to_owned()),
            enclosure: Some(Enclosure {
                url: Some(format!("http://files.example/{title}.mp3")),
                length: length.map(str::to_owned),
                media_type: Some("audio/mpeg".to_owned()),
            }),
            duration: duration.map(str::to_owned),
            ..Item::default()
        })
    }

    fn kinds(found: &[Finding]) -> Vec<FindingKind> {
        found.iter().map(|f| f.kind).collect()
    }

    fn publisher_link(rel: &str) -> Entry<RemoteItem> {
        Entry::new(RemoteItem {
            medium: Some("publisher".to_owned()),
            rel: Some(rel.to_owned()),
            ..RemoteItem::default()
        })
    }

    fn old_guid_link(guid: Option<&str>, url: Option<&str>) -> Entry<RemoteItem> {
        Entry::new(RemoteItem {
            feed_guid: guid.map(str::to_owned),
            feed_url: url.map(str::to_owned),
            title: Some("This Is It".to_owned()),
            medium: Some("music".to_owned()),
            rel: Some("artist".to_owned()),
            ..RemoteItem::default()
        })
    }

    fn old_link_facts() -> Facts {
        Facts {
            link_targets: vec![LinkTarget {
                guid: "new-guid".to_owned(),
                url: Some("https://host/a.xml".to_owned()),
                title: Some("This Is It".to_owned()),
            }],
            ..Facts::default()
        }
    }

    #[test]
    fn old_channel_link_gives_one_warning_and_duplicate_links_give_one_finding() {
        let mut feed = clean();
        feed.remote_items
            .push(old_guid_link(Some("old-guid"), Some("https://host/a.xml")));
        feed.remote_items
            .push(old_guid_link(Some("old-guid"), Some("https://host/a.xml")));
        let found: Vec<_> = check(&feed, &old_link_facts(), Language::En)
            .into_iter()
            .filter(|finding| finding.kind == FindingKind::LinkGuidOld)
            .collect();
        assert_eq!(
            found.len(),
            1,
            "ADR 0247 item 8: fix check_old_links to group links by target"
        );
        assert_eq!(
            found[0].level,
            FindingLevel::Warning,
            "ADR 0247 item 8: fix check_old_links level"
        );
        assert_eq!(
            found[0].title, "A link to This Is It has an old GUID",
            "ADR 0247 item 8: fix check_old_links title"
        );
        assert_eq!(
            found[0].reason,
            "The link names the GUID old-guid. The feed This Is It has the GUID new-guid.",
            "ADR 0247 item 8: fix check_old_links reason"
        );
        assert_eq!(
            found[0].url.as_deref(),
            Some("https://host/a.xml"),
            "ADR 0247 item 8: fix check_old_links URL"
        );
        assert_eq!(
            found[0].repair,
            Some(RepairKind::UseTheGuidOf),
            "ADR 0247 item 8: fix check_old_links repair"
        );
    }

    #[test]
    fn old_link_check_requires_an_unknown_guid_and_accepts_url_spelling() {
        let facts = old_link_facts();
        for (guid, url, expected) in [
            (Some("new-guid"), Some("https://host/a.xml"), false),
            (None, Some("https://host/a.xml"), false),
            (Some("old-guid"), Some("HTTPS://Host:443/a.xml"), true),
        ] {
            let mut feed = clean();
            feed.remote_items.push(old_guid_link(guid, url));
            let found = check(&feed, &facts, Language::En)
                .iter()
                .any(|finding| finding.kind == FindingKind::LinkGuidOld);
            assert_eq!(
                found, expected,
                "ADR 0247 item 7: fix old_links GUID and spelling checks"
            );
        }
    }

    #[test]
    fn old_link_check_reads_podroll_and_publisher_links() {
        for publisher in [false, true] {
            let link = old_guid_link(Some("old-guid"), Some("https://host/a.xml"));
            let mut feed = clean();
            if publisher {
                feed.publisher = Some(Publisher {
                    remote_items: vec![link],
                });
            } else {
                feed.podroll = Some(crate::feed::Podroll {
                    remote_items: vec![link],
                });
            }
            assert!(
                check(&feed, &old_link_facts(), Language::En)
                    .iter()
                    .any(|finding| finding.kind == FindingKind::LinkGuidOld),
                "ADR 0247 item 7: fix old_links traversal"
            );
        }
    }

    #[test]
    fn old_credit_links_give_one_finding_and_each_credit_gets_the_current_guid() {
        let facts = old_link_facts();
        let credit = || {
            Entry::new(crate::feed::Person {
                name: "Ann".into(),
                feed_guid: Some("old-guid".into()),
                feed_url: Some("https://host/a.xml".into()),
                ..Default::default()
            })
        };
        let mut feed = clean();
        feed.persons.push(credit());
        feed.items.push(Entry::new(Item {
            persons: vec![credit()],
            ..Item::default()
        }));
        feed.live_items.push(Entry::new(LiveItem {
            item: Item {
                persons: vec![credit()],
                ..Item::default()
            },
            ..LiveItem::default()
        }));
        assert_eq!(old_links(&feed, &facts.link_targets).len(), 1);
        assert_eq!(
            correct_old_links(&mut feed, &facts.link_targets, Some("new-guid")),
            3
        );
        assert_eq!(old_links(&feed, &facts.link_targets), [] as [OldLink; 0]);
        for (_, credit) in feed.credit_places() {
            assert_eq!(credit.feed_guid.as_deref(), Some("new-guid"));
            assert_eq!(credit.feed_url.as_deref(), Some("https://host/a.xml"));
        }
    }

    #[test]
    fn a_link_with_the_guid_of_a_feed_with_no_address_is_not_old() {
        let mut feed = clean();
        feed.persons.push(Entry::new(crate::feed::Person {
            name: "Ann".into(),
            feed_guid: Some("new-feed".into()),
            feed_url: Some("https://host/a.xml".into()),
            ..crate::feed::Person::default()
        }));
        let mut targets = old_link_facts().link_targets;
        assert_eq!(old_links(&feed, &targets).len(), 1);
        targets.push(LinkTarget {
            guid: "new-feed".into(),
            url: None,
            title: None,
        });
        assert_eq!(old_links(&feed, &targets), Vec::new());
        assert_eq!(correct_old_links(&mut feed, &targets, None), 0);
    }

    #[test]
    fn podcast_publisher_links_are_not_checked_or_corrected() {
        let mut feed = clean();
        feed.medium = Some("PODCAST".into());
        feed.publisher = Some(Publisher {
            remote_items: vec![old_guid_link(Some("old-guid"), Some("https://host/a.xml"))],
        });
        let before = feed.publisher.clone();
        let facts = old_link_facts();
        assert_eq!(old_links(&feed, &facts.link_targets), Vec::new());
        assert!(
            !check(&feed, &facts, Language::En)
                .iter()
                .any(|f| f.kind == FindingKind::LinkGuidOld)
        );
        assert_eq!(correct_old_links(&mut feed, &facts.link_targets, None), 0);
        assert_eq!(feed.publisher, before);
    }

    #[test]
    fn podcast_episodes_get_date_findings_and_live_show_is_checked() {
        let mut feed = clean();
        feed.medium = Some("podcast".into());
        feed.items.push(Entry::new(Item {
            guid: Some("episode-1".into()),
            enclosure: Some(Enclosure {
                url: Some("http://example.com/audio.mp3".into()),
                ..Enclosure::default()
            }),
            ..Item::default()
        }));
        feed.items.push(Entry::new(Item {
            guid: Some("episode-2".into()),
            pub_date: Some("Sat, 26 Sep 2026 4:20:00 GMT".into()),
            ..Item::default()
        }));
        feed.live_items.push(Entry::new(LiveItem {
            status: Some("pending".into()),
            ..LiveItem::default()
        }));
        let found = check(&feed, &facts(), Language::En);
        let episodes: Vec<_> = found
            .iter()
            .filter(|finding| finding.entry.is_some())
            .collect();
        assert_eq!(episodes.len(), 2);
        assert_eq!(episodes[0].kind, FindingKind::NoPubDate);
        assert_eq!(episodes[0].entry.as_deref(), Some("episode-1"));
        assert_eq!(episodes[0].repair, Some(RepairKind::OpenTheTrack));
        assert_eq!(episodes[1].kind, FindingKind::DateNotRead);
        assert_eq!(episodes[1].entry.as_deref(), Some("episode-2"));
        assert_eq!(episodes[1].repair, Some(RepairKind::CorrectTheDate));
        assert!(
            episodes
                .iter()
                .all(|finding| finding.level == FindingLevel::Notice)
        );
        assert!(
            crate::live::problems(&feed, Language::En)
                .iter()
                .any(|p| p.field == "stream")
        );
    }

    #[test]
    fn index_warning_checks_only_empty_music_without_channel_value() {
        let mut feed = clean();
        feed.medium = Some("music".to_owned());
        let warning = Some(IndexWarning::NoTracksOrPaymentSplit);
        assert_eq!(
            index_warning(&feed),
            warning,
            "ADR 0267 item 9: warn for an empty music feed. Change index_warning."
        );
        assert_eq!(
            IndexWarning::NoTracksOrPaymentSplit.code(),
            "no_tracks_or_payment_split",
            "ADR 0267 item 9: give the warning code. Change IndexWarning::code."
        );
        feed.live_items.push(Entry::new(LiveItem::default()));
        assert_eq!(
            index_warning(&feed),
            warning,
            "ADR 0267 item 9: live items do not count as items. Change index_warning."
        );
        feed.items.push(track("One", Some("1"), Some("1")));
        assert_eq!(
            index_warning(&feed),
            None,
            "ADR 0267 item 9: an item removes the warning. Change index_warning."
        );
        feed.items.clear();
        feed.values.push(Entry::new(ValueBlock::default()));
        assert_eq!(
            index_warning(&feed),
            None,
            "ADR 0267 item 9: a channel value removes the warning. Change index_warning."
        );
        feed.values.clear();
        for medium in [Some("publisher"), Some("musicL"), Some("podcast"), None] {
            feed.medium = medium.map(str::to_owned);
            assert_eq!(
                index_warning(&feed),
                None,
                "ADR 0267 item 9: warn only for music. Change index_warning."
            );
        }
    }

    #[test]
    fn page_findings_follow_adr_0213_for_releases_playlists_shows_and_publishers() {
        let mut release = clean();
        release.medium = Some("music".to_owned());
        release.items.push(track("One", Some("1"), Some("1")));
        let found = check(&release, &Facts::default(), Language::En);
        assert!(
            kinds(&found).contains(&FindingKind::NoArtistPage),
            "ADR 0256 item 18: add an artist page link to this release"
        );
        let finding = found
            .iter()
            .find(|f| f.kind == FindingKind::NoArtistPage)
            .unwrap();
        assert_eq!(
            finding.level,
            FindingLevel::Stop,
            "ADR 0256 item 19: show Link a Page as a repair"
        );
        assert_eq!(
            finding.repair,
            Some(RepairKind::LinkAPage),
            "ADR 0256 item 19: show Link a Page as a repair"
        );

        let mut empty_release = clean();
        empty_release.medium = Some("music".to_owned());
        assert_eq!(
            page_refusal(&empty_release),
            Some(PageRefusal::NoArtistPage),
            "ADR 0256 item 17: a music feed with no live show needs an artist page"
        );

        release.publisher = Some(Publisher {
            remote_items: vec![publisher_link("artist")],
        });
        assert_eq!(
            page_refusal(&release),
            None,
            "ADR 0256 item 17: a release with an artist link has no page refusal"
        );
        release.publisher = Some(Publisher {
            remote_items: vec![publisher_link("label")],
        });
        assert_eq!(
            page_refusal(&release),
            Some(PageRefusal::NoArtistPage),
            "ADR 0256 item 17: a label link does not satisfy the artist page rule"
        );

        let mut show = clean();
        show.medium = Some("music".to_owned());
        show.live_items.push(Entry::new(LiveItem::default()));
        assert_eq!(
            page_refusal(&show),
            Some(PageRefusal::NoPublisherPage),
            "ADR 0256 item 17: a show without a publisher link needs one"
        );
        assert_eq!(
            check(&show, &Facts::default(), Language::En)[0].level,
            FindingLevel::Stop
        );
        show.publisher = Some(Publisher {
            remote_items: vec![publisher_link("label")],
        });
        assert_eq!(
            page_refusal(&show),
            None,
            "ADR 0256 item 17: a show with a publisher link has no page refusal"
        );

        let mut playlist = clean();
        playlist.medium = Some("musicL".to_owned());
        assert_eq!(
            page_refusal(&playlist),
            Some(PageRefusal::NoPublisherPage),
            "ADR 0256 item 17: musicL without a publisher link needs one"
        );
        assert_eq!(
            check(&playlist, &Facts::default(), Language::En)[0].level,
            FindingLevel::Stop
        );
        playlist.publisher = Some(Publisher {
            remote_items: vec![publisher_link("hosting")],
        });
        assert_eq!(
            page_refusal(&playlist),
            None,
            "ADR 0256 item 17: musicL with a publisher link has no page refusal"
        );

        let mut publisher_feed = clean();
        publisher_feed.medium = Some("publisher".to_owned());
        assert_eq!(
            page_refusal(&publisher_feed),
            None,
            "ADR 0256 item 17: publisher feeds get no page finding"
        );
    }

    #[test]
    fn a_publisher_link_with_no_role_gets_its_title_and_artist_repair() {
        let mut feed = clean();
        feed.medium = Some("music".to_owned());
        feed.items.push(track("One", Some("1"), Some("1")));
        feed.publisher = Some(Publisher {
            remote_items: vec![
                Entry::new(RemoteItem {
                    medium: Some("publisher".to_owned()),
                    feed_guid: Some("target-guid".to_owned()),
                    feed_url: Some("https://artist.example/feed.xml".to_owned()),
                    title: Some("Source title".to_owned()),
                    ..RemoteItem::default()
                }),
                publisher_link("label"),
            ],
        });
        let facts = Facts {
            link_targets: vec![LinkTarget {
                guid: "target-guid".to_owned(),
                url: Some("https://artist.example/feed.xml".to_owned()),
                title: Some("Collection title".to_owned()),
            }],
            ..Facts::default()
        };
        let finding = check(&feed, &facts, Language::En)
            .into_iter()
            .find(|finding| finding.kind == FindingKind::NoArtistPage)
            .expect("ADR 0252 item 2: find the no-role artist page; fix check");
        assert_eq!(
            finding.reason,
            "The link to Collection title has no role. Studio cannot write it before the link.",
            "ADR 0252 item 3: use the collection title; fix check"
        );
        assert_eq!(
            finding.repair,
            Some(RepairKind::MakeItTheArtistLink),
            "ADR 0252 item 3: offer the artist-link repair; fix check"
        );
        assert_eq!(
            finding.second_repair,
            Some(RepairKind::LinkAPage),
            "ADR 0252 item 3: retain Link a Page; fix check"
        );
        assert_eq!(
            finding.url.as_deref(),
            Some("https://artist.example/feed.xml"),
            "ADR 0252 item 3: give the link address; fix check"
        );
        assert_eq!(
            finding.target_title.as_deref(),
            Some("Collection title"),
            "ADR 0252 item 3: give the target title; fix check"
        );
    }

    #[test]
    fn a_no_role_link_title_uses_the_source_title_then_the_feed_url() {
        let link = RemoteItem {
            medium: Some("publisher".to_owned()),
            title: Some("Source title".to_owned()),
            feed_url: Some("https://artist.example/feed.xml".to_owned()),
            ..RemoteItem::default()
        };
        assert_eq!(
            no_role_link_title(&link, &[]).as_deref(),
            Some("Source title"),
            "ADR 0252 item 3: use the link title; fix no_role_link_title"
        );
        let mut no_title = link.clone();
        no_title.title = None;
        assert_eq!(
            no_role_link_title(&no_title, &[]).as_deref(),
            Some("https://artist.example/feed.xml"),
            "ADR 0252 item 3: use the link address; fix no_role_link_title"
        );
    }

    #[test]
    fn a_feed_with_no_condition_gives_no_finding() {
        let mut feed = clean();
        feed.items.push(track("One", Some("100"), Some("3:00")));
        assert_eq!(kinds(&check(&feed, &facts(), Language::En)), []);
    }

    #[test]
    fn no_self_link_needs_a_public_address() {
        let mut feed = clean();
        feed.atom_links.clear();
        let found = check(&feed, &facts(), Language::En);
        assert_eq!(kinds(&found), [FindingKind::NoSelfLink]);
        assert_eq!(found[0].level, FindingLevel::Notice);
        assert_eq!(found[0].repair, Some(RepairKind::AddTheLink));
        assert_eq!(found[0].entry, None);
        assert_eq!(kinds(&check(&feed, &Facts::default(), Language::En)), []);
    }

    #[test]
    fn a_different_self_link_gives_a_finding() {
        let mut feed = clean();
        feed.set_self_url("https://other.example/feed.xml");
        let found = check(&feed, &facts(), Language::En);
        assert_eq!(kinds(&found), [FindingKind::SelfLinkDiffers]);
        assert_eq!(found[0].repair, Some(RepairKind::UseThePublicAddress));
        // A different path is not a spelling difference.
        feed.set_self_url("https://music.example/other.xml");
        assert_eq!(
            kinds(&check(&feed, &facts(), Language::En)),
            [FindingKind::SelfLinkDiffers]
        );
        // A draft that changes the self link gives no finding. Review gives
        // the notice of ADR 0126 item 6.
        let changed = Facts {
            self_changed: true,
            ..facts()
        };
        assert_eq!(kinds(&check(&feed, &changed, Language::En)), []);
    }

    #[test]
    fn a_spelling_difference_of_the_self_link_gives_its_own_finding() {
        let mut feed = clean();
        feed.set_self_url("HTTPS://Music.Example:443/feed.xml");
        let found = check(&feed, &facts(), Language::En);
        assert_eq!(kinds(&found), [FindingKind::SelfLinkSpelling]);
        assert_eq!(found[0].repair, Some(RepairKind::UseThePublicAddress));
    }

    #[test]
    fn a_spelling_difference_of_the_tag_gives_a_finding() {
        let mut feed = clean();
        feed.new_feed_url = Some("https://MUSIC.example/feed.xml".to_owned());
        assert_eq!(
            kinds(&check(&feed, &facts(), Language::En)),
            [FindingKind::SelfLinkSpelling]
        );
        // A tag that names the public address exactly is correct.
        feed.new_feed_url = Some(PUBLIC.to_owned());
        assert_eq!(kinds(&check(&feed, &facts(), Language::En)), []);
    }

    #[test]
    fn the_spelling_rule_has_three_changes() {
        let p = "https://music.example/feed.xml";
        assert!(same_but_spelling("HTTPS://music.example/feed.xml", p));
        assert!(same_but_spelling("https://MUSIC.Example/feed.xml", p));
        assert!(same_but_spelling("https://music.example:443/feed.xml", p));
        assert!(same_but_spelling(
            "http://a.example:80/x",
            "http://a.example/x"
        ));
        assert!(same_but_spelling(
            "https://music.example",
            "https://music.example/"
        ));
        // Equal text, a different path, a different port and a different scheme.
        assert!(!same_but_spelling(p, p));
        assert!(!same_but_spelling("https://music.example/other.xml", p));
        assert!(!same_but_spelling("https://music.example/Feed.xml", p));
        assert!(!same_but_spelling("https://music.example:8443/feed.xml", p));
        assert!(!same_but_spelling("http://music.example/feed.xml", p));
        assert!(!same_but_spelling("not a url", p));
    }

    #[test]
    fn a_refused_link_gives_no_finding() {
        let other = "https://other.example/feed.xml";
        let mut feed = clean();
        feed.set_self_url(other);
        let mut facts = facts();
        facts.refused_links.push(other.to_owned());
        assert_eq!(kinds(&check(&feed, &facts, Language::En)), []);

        let spelled = "https://MUSIC.example/feed.xml";
        feed.set_self_url(PUBLIC);
        feed.new_feed_url = Some(spelled.to_owned());
        facts.refused_links.push(spelled.to_owned());
        assert_eq!(kinds(&check(&feed, &facts, Language::En)), []);
    }

    #[test]
    fn a_missing_or_zero_size_gives_a_finding() {
        for (length, reason) in [
            (None, "The enclosure gives no size."),
            (Some("0"), "The enclosure gives the size 0."),
        ] {
            let mut feed = clean();
            feed.items.push(track("One", length, Some("3:00")));
            let found = check(&feed, &facts(), Language::En);
            assert_eq!(kinds(&found), [FindingKind::NoFileSize]);
            assert_eq!(found[0].title, "One has no file size");
            assert_eq!(found[0].reason, reason);
            assert_eq!(found[0].entry.as_deref(), Some("guid-One"));
            assert_eq!(found[0].repair, Some(RepairKind::ReadTheSize));
        }
    }

    #[test]
    fn a_track_with_no_duration_gives_a_finding() {
        let mut feed = clean();
        feed.items.push(track("One", Some("5"), None));
        feed.items.push(track("Two", Some("5"), Some("  ")));
        let found = check(&feed, &facts(), Language::En);
        assert_eq!(kinds(&found), [FindingKind::NoDuration; 2]);
        assert_eq!(
            found[0].reason,
            "Apps cannot show the length of this track."
        );
        assert_eq!(found[0].repair, Some(RepairKind::OpenTheTrack));
        // An item with no enclosure gives the audio file finding.
        let mut feed = clean();
        feed.items.push(Entry::new(Item {
            pub_date: Some("Fri, 30 Oct 2026 20:00:00 +0000".into()),
            ..Item::default()
        }));
        let found = check(&feed, &facts(), Language::En);
        assert_eq!(kinds(&found), [FindingKind::NoAudioFile]);
        assert_eq!(found[0].entry, None);
        assert_eq!(found[0].repair, Some(RepairKind::OpenTheTrack));
    }

    #[test]
    fn audio_and_duration_findings_name_the_item_path() {
        let mut feed = clean();
        for guid in [None, Some("same-guid"), Some("same-guid")] {
            let mut missing_audio = track("No audio", Some("5"), None);
            missing_audio.guid = guid.map(str::to_owned);
            missing_audio.enclosure = None;
            let mut missing_duration = track("No duration", Some("5"), None);
            missing_duration.guid = guid.map(str::to_owned);
            feed.items.extend([missing_audio, missing_duration]);
        }
        let findings = check(&feed, &facts(), Language::En);
        assert_eq!(
            findings
                .iter()
                .map(|finding| (finding.kind, finding.field.as_deref()))
                .collect::<Vec<_>>(),
            [
                (FindingKind::NoAudioFile, Some("items/0/enclosure")),
                (FindingKind::NoDuration, Some("items/1/duration")),
                (FindingKind::NoAudioFile, Some("items/2/enclosure")),
                (FindingKind::NoDuration, Some("items/3/duration")),
                (FindingKind::NoAudioFile, Some("items/4/enclosure")),
                (FindingKind::NoDuration, Some("items/5/duration")),
            ],
        );
    }

    #[test]
    fn date_findings_name_missing_and_unreadable_dates_and_leave_last_build_without_repair() {
        let mut feed = clean();
        feed.pub_date = Some("Sat, 26 Sep 2026 4:20:00 GMT".into());
        feed.last_build_date = Some("not a date".into());
        let mut missing = track("Missing", Some("5"), Some("3:00"));
        missing.value.pub_date = None;
        let mut unreadable = track("Unreadable", Some("5"), Some("3:00"));
        unreadable.value.pub_date = Some("not a date".into());
        feed.items.extend([missing, unreadable]);
        let found = check(&feed, &facts(), Language::En);
        let no_date = found
            .iter()
            .find(|finding| finding.kind == FindingKind::NoPubDate)
            .unwrap();
        assert_eq!(
            no_date.title, "Missing has no date",
            "ADR 0304 item 6: name the track with no pubDate; fix check."
        );
        let dates: Vec<_> = found
            .iter()
            .filter(|finding| finding.kind == FindingKind::DateNotRead)
            .collect();
        assert_eq!(
            dates.len(),
            3,
            "ADR 0304 item 9: check the channel, item and build dates; fix check."
        );
        assert!(
            dates
                .iter()
                .any(|finding| finding.repair == Some(RepairKind::CorrectTheDate)),
            "ADR 0304 item 10: offer correction for a one digit hour; fix check."
        );
        let build = dates
            .iter()
            .find(|finding| finding.title == "The build date of the feed cannot be read")
            .unwrap();
        assert_eq!(
            build.repair, None,
            "ADR 0304 item 10: a lastBuildDate has no repair; fix check."
        );
        assert!(
            build
                .reason
                .contains("next write gives this feed a new build date"),
            "ADR 0304 item 10: explain the next build date; fix check."
        );
        let unreadable = dates
            .iter()
            .find(|finding| finding.entry.as_deref() == Some("guid-Unreadable"))
            .unwrap();
        assert_eq!(
            unreadable.repair,
            Some(RepairKind::OpenTheTrack),
            "ADR 0304 item 11: an uncorrectable item date opens the track; fix check."
        );
    }

    #[test]
    fn release_findings_apply_only_to_music_releases() {
        let mut feed = clean();
        feed.medium = Some("music".into());
        let found = check(&feed, &facts(), Language::En);
        assert!(found.iter().any(|f| f.kind == FindingKind::NoTracks));
        assert!(found.iter().any(|f| f.kind == FindingKind::NoCover));
        assert!(found.iter().any(|f| f.kind == FindingKind::NoRecipient));
        feed.live_items.push(Entry::new(LiveItem::default()));
        assert!(
            !check(&feed, &facts(), Language::En)
                .iter()
                .any(|f| f.kind == FindingKind::NoTracks)
        );
        feed.medium = Some("podcast".into());
        let problems = crate::live::problems(&feed, Language::En);
        assert!(problems.iter().any(|problem| problem.field == "start"));
        assert!(problems.iter().any(|problem| problem.field == "stream"));
        assert_eq!(page_refusal(&feed), None);
        assert!(
            !check(&feed, &facts(), Language::En)
                .iter()
                .any(|f| matches!(
                    f.kind,
                    FindingKind::NoTracks | FindingKind::NoCover | FindingKind::NoRecipient
                ))
        );
    }

    #[test]
    fn recipient_type_finding_uses_the_inferred_format() {
        let mut feed = clean();
        let recipient = Recipient {
            name: Some("Payee".into()),
            recipient_type: Some("node".into()),
            address: Some("alice@example.com".into()),
            ..Recipient::default()
        };
        feed.values.push(Entry::new(ValueBlock {
            recipients: vec![Entry::new(recipient)],
            ..ValueBlock::default()
        }));
        let found = check(&feed, &facts(), Language::En);
        let finding = found
            .iter()
            .find(|f| f.kind == FindingKind::WrongAddressType)
            .unwrap();
        assert_eq!(finding.title, "Payee has the wrong address type");
        assert_eq!(
            finding.reason,
            "alice@example.com is an LNURL address. The type is Node address."
        );
        assert_eq!(finding.repair, Some(RepairKind::UseLnurlAddress));
    }

    #[test]
    fn recipient_with_no_recognized_address_format_gives_no_type_finding() {
        let mut feed = clean();
        let recipient = Recipient {
            recipient_type: Some("lnaddress".into()),
            address: Some("not an address".into()),
            ..Recipient::default()
        };
        feed.values.push(Entry::new(ValueBlock {
            recipients: vec![Entry::new(recipient)],
            ..ValueBlock::default()
        }));
        assert!(
            !check(&feed, &facts(), Language::En)
                .iter()
                .any(|finding| finding.kind == FindingKind::WrongAddressType)
        );
    }

    #[test]
    fn a_feed_with_no_language_gives_a_question() {
        for language in [None, Some(" ".to_owned())] {
            let mut feed = clean();
            feed.language = language;
            let found = check(&feed, &facts(), Language::En);
            assert_eq!(kinds(&found), [FindingKind::NoLanguage]);
            assert_eq!(found[0].level, FindingLevel::Question);
            assert_eq!(found[0].repair, Some(RepairKind::SelectALanguage));
        }
    }

    #[test]
    fn a_media_type_no_image_and_no_lock_give_no_finding() {
        let mut feed = clean();
        let mut item = track("One", Some("100"), Some("3:00"));
        item.value.enclosure.as_mut().unwrap().media_type = Some("audio/flac".to_owned());
        item.value.image = None;
        feed.items.push(item);
        feed.locked = None;
        assert_eq!(kinds(&check(&feed, &facts(), Language::En)), []);
    }

    #[test]
    fn a_split_sum_other_than_100_gives_no_finding() {
        let mut feed = clean();
        let recipient = |split: &str| {
            Entry::new(Recipient {
                name: Some("One".to_owned()),
                split: Some(split.to_owned()),
                ..Recipient::default()
            })
        };
        feed.values.push(Entry::new(ValueBlock {
            recipients: vec![recipient("7"), recipient("3"), recipient("1")],
            ..ValueBlock::default()
        }));
        assert_eq!(kinds(&check(&feed, &facts(), Language::En)), []);
    }

    #[test]
    fn an_http_image_gives_one_finding_for_one_address() {
        let url = "http://files.example/cover.jpg";
        let mut feed = clean();
        feed.image = Some(url.to_owned());
        feed.rss_image = Some(RssImage {
            url: Some(url.to_owned()),
            ..RssImage::default()
        });
        let mut facts = facts();
        assert_eq!(kinds(&check(&feed, &facts, Language::En)), []);
        facts.same_https.insert(url.to_owned());
        let found = check(&feed, &facts, Language::En);
        assert_eq!(kinds(&found), [FindingKind::HttpFile]);
        assert_eq!(found[0].repair, Some(RepairKind::UseTheHttpsAddress));
    }

    #[test]
    fn each_unknown_fee_names_its_field() {
        use crate::feed::{Recipient, ValueBlock};

        let mut feed = clean();
        for (i, name) in ["One", "Two"].into_iter().enumerate() {
            feed.items.push(track(name, Some("5"), Some("3:00")));
            feed.items[i].value.values.push(Entry::new(ValueBlock {
                recipients: vec![Entry::new(Recipient {
                    fee: Some("unknown".into()),
                    ..Recipient::default()
                })],
                ..ValueBlock::default()
            }));
        }
        let found = check(&feed, &facts(), Language::En);
        let reasons: Vec<_> = found
            .iter()
            .filter(|f| f.kind == FindingKind::UnknownFee)
            .map(|f| f.reason.as_str())
            .collect();
        assert!(reasons[0].starts_with("The fee value of track 1 “One” is “unknown”."));
        assert!(reasons[1].starts_with("The fee value of track 2 “Two” is “unknown”."));
        let mut podcast = feed.clone();
        podcast.medium = Some("podcast".into());
        assert!(check(&podcast, &facts(), Language::En).iter().any(|f| {
            f.reason
                .starts_with("The fee value of the episode “One” is “unknown”.")
        }));
        let fields: Vec<_> = found
            .iter()
            .filter(|f| f.kind == FindingKind::UnknownFee)
            .map(|f| f.field.as_deref().unwrap_or_default())
            .collect();
        assert_eq!(
            fields,
            [
                "items/0/values/0/recipients/0/fee",
                "items/1/values/0/recipients/0/fee"
            ]
        );
    }

    #[test]
    fn a_move_finding_gives_the_whole_chain_in_order() {
        let mut feed = clean();
        let chain = [
            "https://first.example/feed",
            "https://middle.example/feed",
            "https://last.example/feed",
        ];
        feed.new_feed_url = Some(chain[0].into());
        let mut facts = facts();
        facts.move_chain = Some(chain.map(str::to_owned).to_vec());
        let found = check(&feed, &facts, Language::En);
        let reason = &found
            .iter()
            .find(|f| f.kind == FindingKind::MoveNotConfirmed)
            .unwrap()
            .reason;
        let mut rest = reason.as_str();
        for url in chain {
            rest = rest.split_once(url).unwrap().1;
        }
    }

    #[test]
    fn a_publisher_item_has_no_track_duration_finding() {
        let mut feed = clean();
        feed.medium = Some("publisher".into());
        feed.items.push(track("One", Some("5"), None));
        assert!(!kinds(&check(&feed, &facts(), Language::En)).contains(&FindingKind::NoDuration));
        feed.medium = Some("MUSIC".into());
        assert!(kinds(&check(&feed, &facts(), Language::En)).contains(&FindingKind::NoDuration));
    }

    #[test]
    fn the_network_facts_give_their_findings() {
        let mut feed = clean();
        feed.new_feed_url = Some("https://new.example/feed.xml".to_owned());
        feed.items.push(track("One", Some("100"), Some("3:00")));
        let url = "http://files.example/One.mp3".to_owned();
        let mut facts = facts();
        assert_eq!(kinds(&check(&feed, &facts, Language::En)), []);
        facts.content_lengths.insert(url.clone(), 100);
        assert_eq!(kinds(&check(&feed, &facts, Language::En)), []);
        facts.content_lengths.insert(url.clone(), 120);
        facts.same_https.insert(url);
        facts.move_chain = Some(vec![
            "https://new.example/feed.xml".to_owned(),
            "https://third.example/feed.xml".to_owned(),
        ]);
        let found = check(&feed, &facts, Language::En);
        assert_eq!(
            kinds(&found),
            [
                FindingKind::MoveNotConfirmed,
                FindingKind::WrongFileSize,
                FindingKind::HttpFile
            ]
        );
        facts.move_chain = Some(vec!["https://new.example/feed.xml".to_owned()]);
        assert!(
            !kinds(&check(&feed, &facts, Language::En)).contains(&FindingKind::MoveNotConfirmed)
        );
    }
}
