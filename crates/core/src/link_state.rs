//! The words of a link state, from the shared library (ADR 0333 items 1
//! and 2).
//!
//! Studio uses the shared words for link states. It also reports a missing local copy.

use musicindex_publisher::link_state::{LinkMarker, LinkState};
use musicindex_publisher::roles::agreed_values_label;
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
    pub(crate) fn not_read(roles: &[&str]) -> Self {
        const LABEL: &str = "Not read";
        let role_text = role_text(roles);
        let row_text = if role_text.is_empty() {
            LABEL.to_owned()
        } else {
            format!("{role_text} · not read")
        };
        Self {
            label: LABEL,
            help_text: "Studio cannot read a copy of this feed.",
            marker: Marker::None,
            role_text,
            state_text: "not read".into(),
            row_text,
        }
    }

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

/// The role label of the roles (musicindex ADR 0158 R-AGREED-2 items 1
/// and 2). `agreed_values_label` of the shared library owns the sequence and
/// the screen words. A row with no role gives an empty text.
fn role_text<S: AsRef<str>>(roles: &[S]) -> String {
    if roles.iter().all(|role| role.as_ref().trim().is_empty()) {
        return String::new();
    }
    agreed_values_label(roles).text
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
        let words = LinkStateWords::new(LinkState::Confirmed, &["record label", "artist"]);
        assert_eq!(words.role_text, "Artist · Record label", "{message}");
        assert_eq!(words.row_text, "Artist · Record label", "{message}");
    }

    #[test]
    fn the_role_label_follows_the_shared_sequence() {
        let message = "musicindex ADR 0158 R-AGREED-2 items 1 and 2: the known roles come first \
                       in the sequence of the shared library, then each other role from A to Z \
                       with a capital first letter. Use agreed_values_label in role_text.";
        let words = LinkStateWords::new(LinkState::Confirmed, &["studio", "host", "label"]);
        assert_eq!(words.role_text, "Label · Host · Studio", "{message}");
        let words = LinkStateWords::new(LinkState::Confirmed, &["curator", "hosting"]);
        assert_eq!(words.role_text, "Publisher · Curator", "{message}");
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
