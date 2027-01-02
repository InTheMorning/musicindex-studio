//! The feed check for time splits (ADR 0389 item 26).

use musicindex_language::Language;
use studio_core::feed::Feed;
use studio_core::feed_check::{Facts, Finding, FindingKind, FindingLevel, check};
use studio_core::xml::Document;

fn findings(source: &str) -> Vec<Finding> {
    let feed = Feed::read(&Document::parse(source).unwrap()).unwrap();
    check(&feed, &Facts::default(), Language::En)
        .into_iter()
        .filter(|finding| finding.kind == FindingKind::BadTimeSplit)
        .collect()
}

fn podcast(content: &str) -> String {
    format!(
        "<rss xmlns:podcast='https://podcastindex.org/namespace/1.0' xmlns:itunes='http://www.itunes.com/dtds/podcast-1.0.dtd'><channel><title>Podcast</title><podcast:medium>podcast</podcast:medium>{content}</channel></rss>"
    )
}

fn episode(blocks: &str) -> String {
    format!(
        "<item><title>Episode</title><guid>episode</guid><itunes:duration>1:00.5</itunes:duration>{blocks}</item>"
    )
}

const REMOTE: &str = "<podcast:remoteItem feedGuid='feed'/>";

#[test]
fn each_defective_time_split_gives_its_first_cause() {
    for (attrs, contents, cause) in [
        ("duration='1'", REMOTE, "finite start time"),
        ("startTime='-1' duration='0'", "", "finite start time"),
        ("startTime='NaN' duration='1'", REMOTE, "finite start time"),
        ("startTime='inf' duration='1'", REMOTE, "finite start time"),
        ("startTime='0'", REMOTE, "finite duration"),
        ("startTime='61' duration='0'", "", "finite duration"),
        ("startTime='0' duration='inf'", REMOTE, "finite duration"),
        ("startTime='0' duration='NaN'", REMOTE, "finite duration"),
        (
            "startTime='61' duration='1'",
            "",
            "no remote item and no recipient",
        ),
        (
            "startTime='61' duration='1'",
            "<podcast:remoteItem/>",
            "no feed GUID",
        ),
        (
            "startTime='61' duration='1'",
            "<podcast:remoteItem feedGuid=' '/>",
            "no feed GUID",
        ),
        ("startTime='60.5' duration='1'", REMOTE, "end of the item"),
    ] {
        let block = format!(
            "<podcast:value><podcast:valueTimeSplit {attrs}>{contents}</podcast:valueTimeSplit></podcast:value>"
        );
        let result = findings(&podcast(&episode(&block)));
        assert_eq!(result.len(), 1, "{attrs}");
        let finding = &result[0];
        assert_eq!(finding.level, FindingLevel::Notice);
        assert_eq!(finding.title, "Episode has 1 defective time split");
        assert_eq!(finding.entry.as_deref(), Some("episode"));
        assert_eq!(finding.field.as_deref(), Some("items/0/values"));
        assert!(finding.reason.contains(cause), "{}", finding.reason);
    }
}

#[test]
fn a_finding_counts_three_splits_and_gives_each_cause_once() {
    let result = findings(&podcast(&episode(
        "<podcast:value>
           <podcast:valueTimeSplit startTime='80' duration='1'/>
           <podcast:valueTimeSplit startTime='4'/>
         </podcast:value>
         <podcast:value>
           <podcast:valueTimeSplit startTime='9'/>
         </podcast:value>",
    )));
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].title, "Episode has 3 defective time splits");
    assert_eq!(
        result[0].reason,
        "The time split with start time “4” needs a finite duration of more than 0 seconds. The time split with start time “80” has no remote item and no recipient."
    );
}

#[test]
fn time_split_check_allows_overlap_and_ignores_feed_blocks_and_live_item_ends() {
    let block = format!(
        "<podcast:value>
           <podcast:valueTimeSplit startTime='59' duration='30' remotePercentage='invalid'>{REMOTE}</podcast:valueTimeSplit>
           <podcast:valueTimeSplit startTime='60.25' duration='30' remotePercentage='300'>{REMOTE}</podcast:valueTimeSplit>
           <podcast:valueTimeSplit startTime='59' duration='5'><podcast:valueRecipient/></podcast:valueTimeSplit>
         </podcast:value>"
    );
    let result = findings(&podcast(&format!(
        "<podcast:value><podcast:valueTimeSplit/></podcast:value>
         {}
         <podcast:liveItem><itunes:duration>3</itunes:duration>{block}</podcast:liveItem>
         <item>{block}</item>",
        episode(&block)
    )));
    assert_eq!(result.len(), 0, "{result:?}");
}

#[test]
fn a_duration_of_zero_or_bad_text_gives_no_end() {
    for duration in ["0", "00:00:00", "0.0", "unknown", ""] {
        let result = findings(&podcast(&format!(
            "<item><guid>episode</guid><itunes:duration>{duration}</itunes:duration>
               <podcast:value><podcast:valueTimeSplit startTime='5' duration='9'>{REMOTE}</podcast:valueTimeSplit></podcast:value>
             </item>"
        )));
        assert_eq!(result.len(), 0, "{duration}");
    }
}

#[test]
fn a_time_split_inside_a_time_split_is_defective() {
    let split = |inner: &str| {
        format!(
            "<podcast:valueTimeSplit startTime='5' duration='9'>{REMOTE}{inner}</podcast:valueTimeSplit>"
        )
    };
    let block = format!(
        "<podcast:value>{}</podcast:value>",
        split(&split(&split("")))
    );
    let result = findings(&podcast(&episode(&block)));
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].title, "Episode has 2 defective time splits");
    assert_eq!(
        result[0].reason,
        "The time split with start time “5” contains a different time split."
    );
}

#[test]
fn a_feed_with_no_item_page_gets_no_button() {
    let source = podcast(&episode(
        "<podcast:value><podcast:valueTimeSplit/></podcast:value>",
    ));
    for (medium, button) in [
        ("podcast", true),
        ("music", true),
        ("musicL", false),
        ("publisher", false),
    ] {
        let source = source.replace(
            ">podcast</podcast:medium>",
            &format!(">{medium}</podcast:medium>"),
        );
        let result = findings(&source);
        assert_eq!(result.len(), 1, "{medium}");
        assert_eq!(result[0].repair.is_some(), button, "{medium}");
    }
}

#[test]
fn a_live_item_gets_one_time_split_finding() {
    let result = findings(&podcast(
        "<podcast:liveItem><title>Live episode</title><guid>live</guid>
           <podcast:value><podcast:valueTimeSplit/></podcast:value>
         </podcast:liveItem>",
    ));
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].title, "Live episode has 1 defective time split");
    assert_eq!(result[0].field.as_deref(), Some("live_items/0/item/values"));
}

#[test]
fn homegrown_hits_has_five_episodes_with_defective_time_splits() {
    let result = findings(include_str!(
        "corpus/homegrownhits-podcast-homegrown-hits.xml"
    ));
    let titles = result
        .iter()
        .map(|finding| finding.title.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        titles,
        [
            "Homegrown Hits - Episode 157 has 2 defective time splits",
            "Homegrown Hits - Episode 80 has 2 defective time splits",
            "Homegrown Hits - Episode 78 has 1 defective time split",
            "Homegrown Hits - Episode 32 has 1 defective time split",
            "Homegrown Hits - Episode 15 has 10 defective time splits",
        ]
    );
}
