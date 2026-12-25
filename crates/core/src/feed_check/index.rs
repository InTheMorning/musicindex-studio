//! The findings about what the index holds (ADR 0175 items 3, 6, 10 and
//! 11). The check takes the facts as data and sends no request.

use musicindex_language::Language;

use super::{Facts, Finding, FindingKind, FindingLevel, same_but_spelling};
use crate::datetime;
use crate::feed::Feed;
use crate::musicindex::IndexCopy;
use crate::text::{self, Value};

/// What the index holds for a feed (ADR 0175 item 2). The caller sets it
/// from the reads of the index. A feed with no `podcast:guid` has no index
/// facts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexFacts {
    /// False when the index has no record of the feed.
    pub held: bool,
    /// The replacement GUID when the requested GUID was superseded (ADR 0249 item 11).
    pub superseded_by: Option<String>,
    /// The address of the feed in the index.
    pub feed_url: Option<String>,
    /// The `lastBuildDate` that the index read, in Unix seconds.
    pub last_build_date: Option<i64>,
    /// The copies of the feed.
    pub copies: Vec<IndexCopy>,
}

/// The line under the rows (ADR 0175 item 10). It is not a finding and it
/// does not change the count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IndexLine {
    /// The index has no record of the feed.
    NotHeld,
    /// The index does not hold the feed, and the feed is hidden from apps.
    /// Music Index does not take a hidden feed.
    NotHeldHidden,
    /// The index read a build time that is earlier than the last write.
    LastWriteNotRead,
}

/// Tell if Music Index read the last write, from the two build dates (ADR
/// 0175 item 10). A missing date gives `None`.
#[must_use]
pub fn index_read(index_date: Option<i64>, written_date: Option<i64>) -> Option<bool> {
    Some(index_date? >= written_date?)
}

impl IndexLine {
    /// The text for the user.
    #[must_use]
    pub fn text(self, language: Language) -> String {
        match self {
            Self::NotHeld => text::text(language, "index-not-held", &[]),
            Self::NotHeldHidden => text::text(language, "index-not-held-hidden", &[]),
            Self::LastWriteNotRead => text::text(language, "index-last-write-not-read", &[]),
        }
    }
}

/// The state of the line under the rows. `base_build_date` is the
/// `lastBuildDate` text of the feed that Studio last wrote. A date that
/// Studio cannot read gives no line. `hidden` is true when the draft is
/// hidden from apps.
#[must_use]
pub fn index_line(
    index: Option<&IndexFacts>,
    base_build_date: Option<&str>,
    hidden: bool,
) -> Option<IndexLine> {
    let index = index?;
    if index.superseded_by.is_some() {
        return None;
    }
    if !index.held {
        return Some(if hidden {
            IndexLine::NotHeldHidden
        } else {
            IndexLine::NotHeld
        });
    }
    let written = datetime::parse_rfc2822(base_build_date?).map(|date| date.seconds);
    (index_read(index.last_build_date, written) == Some(false))
        .then_some(IndexLine::LastWriteNotRead)
}

/// The report of ADR 0175 item 8. The user gives it to the operator of
/// Music Index. Studio sends no report. `public_address` is none when the
/// feed has no public address.
#[must_use]
pub fn copy_report(
    guid: Option<&str>,
    public_address: Option<&str>,
    copy_url: &str,
    language: Language,
) -> String {
    let no_guid = text::text(language, "value-guid-not-known", &[]);
    let no_address = text::text(language, "value-address-not-known", &[]);
    text::text(
        language,
        "copy-report",
        &[
            ("guid", Value::Text(guid.unwrap_or(&no_guid))),
            (
                "address",
                Value::Text(public_address.unwrap_or(&no_address)),
            ),
            ("url", Value::Text(copy_url)),
        ],
    )
}

/// The findings `index_address_differs` and `copy_other_recipients`.
pub(super) fn check_index(
    feed: &Feed,
    facts: &Facts,
    language: Language,
    found: &mut Vec<Finding>,
) {
    let Some(index) = facts.index.as_ref() else {
        return;
    };
    if let Some(new) = index.superseded_by.as_deref() {
        let not_known = text::text(language, "value-guid-not-known", &[]);
        let guid = feed.podcast_guid.as_deref().unwrap_or(&not_known);
        found.push(Finding {
            kind: FindingKind::IndexGuidChanged,
            level: FindingLevel::Warning,
            title: text::text(language, "title-index-guid-changed", &[]),
            reason: text::text(
                language,
                "reason-index-guid-changed",
                &[("new", Value::Text(new)), ("guid", Value::Text(guid))],
            ),
            entry: None,
            repair: None,
            second_repair: None,
            known_short: None,
            url: None,
            field: None,
            place: None,
            target_title: None,
        });
        return;
    }
    if !index.held {
        return;
    }
    if let (Some(public), Some(held)) = (facts.public_address.as_deref(), index.feed_url.as_deref())
        && held != public
        && !same_but_spelling(held, public)
    {
        found.push(Finding {
            kind: FindingKind::IndexAddressDiffers,
            level: FindingLevel::Notice,
            title: text::text(language, "title-index-address", &[]),
            reason: text::text(
                language,
                "reason-index-address",
                &[("held", Value::Text(held)), ("public", Value::Text(public))],
            ),
            entry: None,
            repair: None,
            second_repair: None,
            known_short: None,
            url: Some(held.to_owned()),
            field: None,
            place: None,
            target_title: None,
        });
    }
    for copy in index
        .copies
        .iter()
        .filter(|c| c.open && c.differs_recipients)
    {
        found.push(Finding {
            kind: FindingKind::CopyOtherRecipients,
            level: FindingLevel::Warning,
            title: text::text(language, "title-copy-pays-others", &[]),
            reason: text::text(
                language,
                "reason-copy-pays-others",
                &[("url", Value::Text(&copy.url))],
            ),
            entry: None,
            repair: None,
            second_repair: None,
            known_short: None,
            url: Some(copy.url.clone()),
            field: None,
            place: None,
            target_title: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::Feed;

    #[test]
    fn index_read_compares_build_dates_and_reports_missing_dates() {
        assert_eq!(index_read(Some(9), Some(10)), Some(false));
        assert_eq!(index_read(Some(10), Some(10)), Some(true));
        assert_eq!(index_read(Some(11), Some(10)), Some(true));
        assert_eq!(index_read(None, Some(10)), None);
        assert_eq!(index_read(Some(10), None), None);
    }

    const PUBLIC: &str = "https://music.example/feed.xml";

    fn held(url: Option<&str>) -> IndexFacts {
        IndexFacts {
            held: true,
            feed_url: url.map(str::to_owned),
            ..IndexFacts::default()
        }
    }

    fn found(index: Option<IndexFacts>, public: Option<&str>) -> Vec<Finding> {
        let facts = Facts {
            public_address: public.map(str::to_owned),
            index,
            ..Facts::default()
        };
        let mut found = Vec::new();
        check_index(&Feed::default(), &facts, Language::En, &mut found);
        found
    }

    #[test]
    fn a_superseded_guid_has_no_absent_line() {
        let index = IndexFacts {
            superseded_by: Some("replacement".into()),
            ..IndexFacts::default()
        };
        assert_eq!(index_line(Some(&index), None, false), None);
        assert_eq!(index_line(Some(&index), None, true), None);
    }

    #[test]
    fn a_superseded_guid_gives_the_index_guid_changed_warning() {
        let feed = Feed {
            podcast_guid: Some("g-1".to_owned()),
            ..Feed::default()
        };
        let facts = Facts {
            index: Some(IndexFacts {
                superseded_by: Some("g-2".to_owned()),
                ..IndexFacts::default()
            }),
            ..Facts::default()
        };
        let mut findings = Vec::new();
        check_index(&feed, &facts, Language::En, &mut findings);
        assert_eq!(findings.len(), 1, "ADR 0249 item 11: fix check_index");
        assert_eq!(
            findings[0].kind,
            FindingKind::IndexGuidChanged,
            "ADR 0249 item 11: fix check_index"
        );
        assert_eq!(
            findings[0].level,
            FindingLevel::Warning,
            "ADR 0249 item 11: fix check_index"
        );
        assert_eq!(
            findings[0].title, "Music Index changed the GUID of this feed",
            "ADR 0249 item 11: fix check_index"
        );
        assert_eq!(
            findings[0].reason, "Music Index now holds this feed as g-2. This draft has g-1.",
            "ADR 0249 item 11: fix check_index"
        );
        assert_eq!(
            findings[0].repair, None,
            "ADR 0249 item 11: fix check_index"
        );
    }

    fn kinds(found: &[Finding]) -> Vec<FindingKind> {
        found.iter().map(|f| f.kind).collect()
    }

    fn copy(open: bool, differs_recipients: bool) -> IndexCopy {
        IndexCopy {
            url: "https://mirror.example/feed.xml".to_owned(),
            open,
            differs_recipients,
        }
    }

    #[test]
    fn an_index_address_that_differs_gives_a_notice_with_no_repair() {
        let out = found(
            Some(held(Some("https://old.example/feed.xml"))),
            Some(PUBLIC),
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].kind, FindingKind::IndexAddressDiffers);
        assert_eq!(out[0].level, FindingLevel::Notice);
        assert_eq!(out[0].url.as_deref(), Some("https://old.example/feed.xml"));
        assert_eq!(out[0].repair, None);
    }

    #[test]
    fn an_equal_address_a_spelling_difference_and_missing_facts_give_no_finding() {
        assert_eq!(kinds(&found(Some(held(Some(PUBLIC))), Some(PUBLIC))), []);
        assert_eq!(
            kinds(&found(
                Some(held(Some("HTTPS://Music.Example:443/feed.xml"))),
                Some(PUBLIC)
            )),
            []
        );
        let not_held = IndexFacts {
            held: false,
            feed_url: Some("https://old.example/feed.xml".to_owned()),
            ..IndexFacts::default()
        };
        assert_eq!(kinds(&found(Some(not_held), Some(PUBLIC))), []);
        assert_eq!(kinds(&found(Some(held(None)), Some(PUBLIC))), []);
        assert_eq!(
            kinds(&found(
                Some(held(Some("https://old.example/feed.xml"))),
                None
            )),
            []
        );
        assert_eq!(kinds(&found(None, Some(PUBLIC))), []);
    }

    #[test]
    fn an_open_copy_with_other_recipients_gives_a_warning() {
        let mut index = held(Some(PUBLIC));
        index.copies = vec![copy(true, true)];
        let out = found(Some(index), Some(PUBLIC));
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].kind, FindingKind::CopyOtherRecipients);
        assert_eq!(out[0].level, FindingLevel::Warning);
        assert_eq!(out[0].title, "A copy pays other people");
        assert!(out[0].reason.contains("https://mirror.example/feed.xml"));
        assert_eq!(
            out[0].url.as_deref(),
            Some("https://mirror.example/feed.xml")
        );
        assert_eq!(out[0].entry, None);
        assert_eq!(out[0].repair, None);
    }

    #[test]
    fn a_closed_copy_and_a_copy_with_the_same_recipients_give_no_finding() {
        let mut index = held(Some(PUBLIC));
        index.copies = vec![copy(false, true), copy(true, false), copy(false, false)];
        assert_eq!(kinds(&found(Some(index), Some(PUBLIC))), []);
    }

    #[test]
    fn the_check_gives_the_index_findings_and_default_facts_give_none() {
        let mut feed = Feed {
            language: Some("en".to_owned()),
            ..Feed::default()
        };
        feed.atom_links
            .push(crate::feed::Entry::new(crate::feed::AtomLink {
                href: Some(PUBLIC.to_owned()),
                rel: Some("self".to_owned()),
                ..crate::feed::AtomLink::default()
            }));
        let mut index = held(Some("https://old.example/feed.xml"));
        index.copies = vec![copy(true, true)];
        let facts = Facts {
            public_address: Some(PUBLIC.to_owned()),
            index: Some(index),
            ..Facts::default()
        };
        let got: Vec<_> = super::super::check(&feed, &facts, Language::En)
            .iter()
            .map(|f| f.kind)
            .collect();
        assert_eq!(
            got,
            [
                FindingKind::IndexAddressDiffers,
                FindingKind::CopyOtherRecipients
            ]
        );
        assert_eq!(
            kinds(&super::super::check(&feed, &Facts::default(), Language::En)),
            []
        );
    }

    #[test]
    fn the_line_follows_the_index_record_and_the_build_times() {
        let base = Some("Fri, 6 Feb 2026 09:54:10 +0000");
        let at = datetime::parse_rfc2822("Fri, 6 Feb 2026 09:54:10 +0000")
            .unwrap()
            .seconds;
        let mut index = held(Some(PUBLIC));
        let not_held = IndexFacts::default();
        assert_eq!(
            index_line(Some(&not_held), base, false),
            Some(IndexLine::NotHeld)
        );
        assert_eq!(
            index_line(Some(&not_held), base, true),
            Some(IndexLine::NotHeldHidden)
        );
        assert_eq!(index_line(None, base, false), None);

        index.last_build_date = Some(at - 1);
        assert_eq!(
            index_line(Some(&index), base, false),
            Some(IndexLine::LastWriteNotRead)
        );
        index.last_build_date = Some(at);
        assert_eq!(index_line(Some(&index), base, false), None);
        index.last_build_date = Some(at + 5);
        assert_eq!(index_line(Some(&index), base, false), None);
        index.last_build_date = None;
        assert_eq!(index_line(Some(&index), base, false), None);
        index.last_build_date = Some(at - 1);
        assert_eq!(index_line(Some(&index), None, false), None);
        assert_eq!(index_line(Some(&index), Some("not a date"), false), None);
        assert_eq!(
            IndexLine::NotHeld.text(Language::En),
            "Music Index does not hold this feed yet."
        );
        assert_eq!(
            IndexLine::NotHeldHidden.text(Language::En),
            "Music Index does not hold this feed."
        );
        assert_eq!(
            IndexLine::LastWriteNotRead.text(Language::En),
            "Music Index has not read your last write yet."
        );
    }
}
