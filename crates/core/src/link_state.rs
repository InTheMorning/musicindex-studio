//! The words of a link state, from the shared library (ADR 0333 items 1
//! and 2).
//!
//! Studio writes no label and no help text of a link state. This module
//! takes them from `musicindex_publisher::link_state` and gives them to the
//! UI with each row that has a link state.

use musicindex_publisher::link_state::{LinkMarker, LinkState};
use musicindex_publisher::roles::KnownRole;
use serde::Serialize;

/// The marker of a link state, as the UI shows it (ADR 0333 item 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Marker {
    /// A filled dot.
    Filled,
    /// A hollow dot.
    Hollow,
    /// A hollow dot and the word "claim".
    HollowWithClaim,
    /// No dot.
    None,
}

impl From<LinkMarker> for Marker {
    fn from(marker: LinkMarker) -> Self {
        match marker {
            LinkMarker::Filled => Self::Filled,
            LinkMarker::Hollow => Self::Hollow,
            LinkMarker::HollowWithClaim => Self::HollowWithClaim,
            LinkMarker::None => Self::None,
        }
    }
}

/// The words of the link state of one row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkStateWords {
    /// The label of the state, for example "Claim".
    pub label: &'static str,
    /// The help text of the state. The UI uses it as the tooltip and as the
    /// accessible description of the row (ADR 0333 item 6).
    pub help_text: &'static str,
    /// The marker of the state.
    pub marker: Marker,
    /// The role words, for example "Label". Empty when the row has no role.
    pub role_text: String,
    /// The words of the state with no role word, for example "claim".
    /// Empty for a confirmed row. The UI shows them after the role words,
    /// in the muted color (ADR 0333 item 7).
    pub state_text: String,
    /// The full row text, for example "Label · claim". A row with no role
    /// word gives the label of its state.
    pub row_text: String,
}

impl LinkStateWords {
    /// The words of `state` for a row with the roles `roles`. A role is a
    /// role word of the index, for example `label` or `hosting`.
    #[must_use]
    pub fn new<S: AsRef<str>>(state: LinkState, roles: &[S]) -> Self {
        let role_text = role_text(roles);
        let row_text = if role_text.is_empty() {
            state.label().to_owned()
        } else {
            state.row_text(&role_text)
        };
        let state_text = state.row_text("");
        Self {
            label: state.label(),
            help_text: state.help_text(),
            marker: state.marker().into(),
            role_text,
            state_text,
            row_text,
        }
    }
}

/// The screen words of the roles, joined with " · ". A word that is not a
/// known role stays as it is.
fn role_text<S: AsRef<str>>(roles: &[S]) -> String {
    roles
        .iter()
        .map(|role| {
            let role = role.as_ref();
            match KnownRole::from_word(role) {
                Some(known) => known.screen_word(),
                None => role,
            }
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_come_from_the_shared_library() {
        let claim = LinkStateWords::new(LinkState::Claim, &["label"]);
        assert_eq!(claim.label, LinkState::Claim.label());
        assert_eq!(claim.help_text, LinkState::Claim.help_text());
        assert_eq!(claim.row_text, LinkState::Claim.row_text("Label"));
        assert_eq!(claim.row_text, "Label · claim");
        assert_eq!(claim.role_text, "Label");
        assert_eq!(claim.state_text, "claim");
        assert_eq!(claim.marker, Marker::HollowWithClaim);
    }

    #[test]
    fn an_agreed_value_with_a_space_is_one_role() {
        let message = "musicindex ADR 0158 R-AGREED-1: each agreed value is one role. \
                       Do not divide a role value in role_text.";
        let words = LinkStateWords::new(LinkState::Confirmed, &["artist", "record label"]);
        assert_eq!(words.role_text, "Artist · record label", "{message}");
        assert_eq!(words.row_text, "Artist · record label", "{message}");
    }

    #[test]
    fn each_state_gives_its_row_text() {
        let confirmed = LinkStateWords::new(LinkState::Confirmed, &["artist", "hosting"]);
        assert_eq!(confirmed.row_text, "Artist · Publisher");
        assert_eq!(confirmed.state_text, "");
        assert_eq!(confirmed.marker, Marker::Filled);
        let inferred = LinkStateWords::new(LinkState::RoleFromRelease, &["artist"]);
        assert_eq!(inferred.row_text, "Artist · role from the release");
        assert_eq!(inferred.state_text, "role from the release");
        assert_eq!(inferred.marker, Marker::Hollow);
        let claim = LinkStateWords::new::<&str>(LinkState::Claim, &[]);
        assert_eq!(claim.row_text, "Claim");
        assert_eq!(claim.role_text, "");
        assert_eq!(claim.state_text, "claim");
    }
}
