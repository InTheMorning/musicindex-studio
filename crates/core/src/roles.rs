//! The credit roles in a feed (ADR 0378 items 14 to 17).
//!
//! `musicindex_language::credit_roles` owns the role list and the names that
//! a reader sees (musicindex ADR 0162 R-LANG-10). This module gives the form
//! of a role in a feed. The draft save uses the list to write the group of a
//! role (see `apply_role_group` in the pipeline).
//!
//! A feed can give a group with hyphens, for example `video-post-production`.
//! `find_group` of the crate is the only comparison of a feed group with the
//! list (R-LANG-10 item 4). The UI gets its result from [`find`].

pub use musicindex_language::credit_roles::{find_group, groups, groups_of};

use musicindex_language::Language;
use musicindex_language::credit_roles::{RoleGroup, role_name};
use serde::Serialize;

/// The role of a feed for a sentence. `group` is the group in the feed.
///
/// An English sentence shows the role as the feed has it. The letter case of
/// a listed role in English is an open choice of the operator (musicindex
/// ADR 0162 R-LANG-10 item 4, task 381).
pub(crate) fn shown_role(role: &str, group: Option<&str>, language: Language) -> String {
    if language == Language::En {
        role.to_owned()
    } else {
        role_name(role, group, language)
    }
}

/// The form that Studio writes in a feed: lowercase text with no space at
/// each end (ADR 0112 item 5).
#[must_use]
pub fn wire(text: &str) -> String {
    text.trim().to_lowercase()
}

/// Normalize a role as the index does.
pub(crate) fn normalize_role(role: Option<&str>) -> Option<String> {
    let role = role?.trim();
    if role.is_empty() {
        return None;
    }
    Some(
        role.split_whitespace()
            .map(str::to_ascii_lowercase)
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// The group of the list for a role with the group text of a feed. It is the
/// group that the text names when that group holds the role, else the first
/// group with the role (R-LANG-10 item 5). A role that is not of the list
/// gives `None`.
pub(crate) fn group_of_role(role: &str, group: &str) -> Option<&'static RoleGroup> {
    let groups = groups_of(role);
    let named = find_group(group);
    groups
        .iter()
        .find(|entry| named.is_some_and(|named| named.name == entry.name))
        .or_else(|| groups.first())
        .copied()
}

/// The text that is equal for two groups with the same meaning.
pub(crate) fn group_key(group: Option<&str>) -> Option<String> {
    let group = group?;
    find_group(group).map_or_else(
        || normalize_role(Some(group)),
        |entry| Some(entry.name.to_owned()),
    )
}

/// The entry of the role menu for a credit. Both values are of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Choice {
    /// The English name of the group.
    pub group: &'static str,
    /// The English name of the role.
    pub role: &'static str,
}

/// What the list has for the role and the group of a credit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Found {
    /// The entry of the role menu. `None` for a role that is not of the list.
    pub choice: Option<Choice>,
    /// The English name of the group that the feed text names.
    pub group: Option<&'static str>,
}

/// Find the role and the group of a credit in the list.
#[must_use]
pub fn find(role: &str, group: &str) -> Found {
    let wanted = normalize_role(Some(role));
    let choice = group_of_role(role, group).and_then(|entry| {
        let role = entry
            .roles
            .iter()
            .find(|role| normalize_role(Some(role.name)) == wanted)?;
        Some(Choice {
            group: entry.name,
            role: role.name,
        })
    });
    Found {
        choice,
        group: find_group(group).map(|entry| entry.name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_role_in_a_sentence_uses_the_feed_group_and_keeps_an_unknown_role() {
        assert_eq!(shown_role("vocalist", None, Language::En), "vocalist");
        assert_eq!(
            shown_role("Field Recordist", Some("music"), Language::Fr),
            "Field Recordist"
        );
        for group in groups_of("editor") {
            let role = group.roles.iter().find(|role| role.name == "Editor");
            assert_eq!(
                Some(shown_role("editor", Some(&wire(group.name)), Language::Fr)),
                role.map(|role| role.shown_name(Language::Fr)),
                "musicindex ADR 0162 R-LANG-10 item 5: the feed group selects the name of Editor. Give the group to role_name."
            );
        }
    }

    #[test]
    fn a_group_with_hyphens_or_no_period_finds_its_menu_entry() {
        let video = Some("Video Post-Production");
        for text in ["video-post-production", "video  post production "] {
            let found = find(" editor ", text);
            assert_eq!(
                (found.choice.map(|choice| choice.group), found.group),
                (video, video),
                "musicindex ADR 0162 R-LANG-10 item 4: use find_group of musicindex-lib for {text}."
            );
        }
        assert_eq!(find("Field Recordist", "misc").group, Some("Misc."));
        assert_eq!(find("Field Recordist", "misc").choice, None);
        let first = find("editor", "Birds");
        assert_eq!(first.choice.map(|choice| choice.group), Some("Writing"));
        assert_eq!(first.group, None);
    }

    #[test]
    fn two_forms_of_a_group_have_the_same_key() {
        assert_eq!(
            group_key(Some("audio-production")),
            group_key(Some("Audio Production"))
        );
        assert_eq!(group_key(Some(" My  Group")), group_key(Some("my group")));
        assert_ne!(group_key(Some("writing")), group_key(Some("music")));
        assert_eq!(group_key(Some(" ")), None);
    }

    #[test]
    fn wire_gives_trimmed_lowercase() {
        assert_eq!(wire(" Audio Production "), "audio production");
    }
}
