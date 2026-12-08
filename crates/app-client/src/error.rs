//! The errors of the client (ADR 0110 item 28).

use std::fmt;

/// An error of the client. No text of an error holds a pairing text, a signed
/// event or a key (ADR 0110 item 29).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The pairing text is not correct or expired, or the user selected Done
    /// before the pairing (`app_code_invalid`).
    CodeInvalid,
    /// A program used the pairing text in the last 15 minutes
    /// (`app_code_used`). A different program possibly used it.
    CodeUsed,
    /// The clock differs from the clock of Studio by more than 5 minutes.
    /// The difference is in seconds. A positive value means that Studio is
    /// ahead of the computer.
    ClockWrong(i64),
    /// Studio does not know the key, also after a clock correction
    /// (`app_signature_invalid`).
    SignatureInvalid,
    /// The app uses a token from before ADR 0110 (`app_key_required`).
    KeyRequired,
    /// A different account uses this key (`app_key_in_use`).
    KeyInUse,
    /// The live value is not on the live value origin, or its protocol is not
    /// permitted (`live_value_invalid`).
    LiveValueInvalid,
    /// The feed has a draft with changes that the user did not write
    /// (409 `draft_open`, ADR 0303 item 51). Studio writes no granted change
    /// while that draft exists. The refusal ends when the user writes or
    /// discards the draft in Studio. Studio saves each edit to the draft, so
    /// a save alone does not end it. The app can send the change again later.
    DraftWithChanges,
    /// The grant does not name this app, or the grant ended (404).
    NotGranted,
    /// The request key does not open the grant vault.
    GrantKeyStale,
    /// The grant vault lacks a required host secret.
    GrantVaultIncomplete,
    /// The feed has no such live item.
    NoItem,
    /// A live item cannot be deleted while live.
    ItemLive,
    /// The feed already has twenty pending live items.
    TooManyPending,
    /// The requested status change is not permitted.
    BadStatus,
    /// A live item field fails validation.
    LiveItemInvalid {
        /// The name of the field.
        field: String,
    },
    /// A change cleared a field that a live item needs (`field_required`).
    FieldRequired {
        /// The name of the field: `title`, `start` or `enclosure`.
        field: String,
    },
    /// More than 60 requests in one minute (`too_many_attempts`).
    TooManyAttempts,
    /// Studio did not answer, or the answer is not correct.
    Network(String),
    /// The text is not a pairing text.
    PairingTextInvalid(&'static str),
    /// The Studio origin is not `https` and not a loopback address.
    OriginInvalid(&'static str),
    /// The signer failed.
    Signer(String),
    /// Studio gave an error that this crate does not know.
    Other {
        /// The HTTP status.
        status: u16,
        /// The error code of Studio, or an empty text.
        code: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CodeInvalid => f.write_str(
                "the pairing text is not correct or it expired: ask the user for a new pairing text",
            ),
            Self::CodeUsed => f.write_str(
                "a program used this pairing text: a different program possibly used it, so the user must remove the app in Studio and make a new pairing text",
            ),
            Self::ClockWrong(seconds) => write!(
                f,
                "the clock of this computer differs from the clock of Studio by {seconds} seconds: turn on the automatic time of the computer"
            ),
            Self::SignatureInvalid => f.write_str(
                "Studio does not accept the key of this app: ask the user to connect the app again",
            ),
            Self::KeyRequired => f.write_str(
                "Studio needs an app key and not a token: ask the user to connect the app again",
            ),
            Self::KeyInUse => f.write_str(
                "a different account uses this key: make a new key and pair again",
            ),
            Self::LiveValueInvalid => f.write_str(
                "Studio refuses the live value: it is not on the live value origin or its protocol is not permitted",
            ),
            Self::DraftWithChanges => f.write_str(
                "the feed has a draft with changes in Studio: send the change again after the user writes or discards the draft",
            ),
            Self::NotGranted => f.write_str(
                "this app has no active feed grant. Stop the writes for this feed.",
            ),
            Self::GrantKeyStale => f.write_str("get the grant wrapper again"),
            Self::GrantVaultIncomplete => f.write_str("the grant vault lacks a required secret: open the vault in Studio one time"),
            Self::NoItem => f.write_str("the feed has no such live item"),
            Self::ItemLive => f.write_str("end the live item before its deletion"),
            Self::TooManyPending => f.write_str("the feed already has twenty pending live items"),
            Self::BadStatus => f.write_str("this status change is not permitted"),
            Self::LiveItemInvalid{field} => write!(f,"the live item field {field} is invalid"),
            Self::FieldRequired { field } => {
                write!(f, "a live item needs the field {field}, so it cannot be cleared")
            }
            Self::TooManyAttempts => {
                f.write_str("too many requests: wait one minute and send the request again")
            }
            Self::Network(why) => write!(f, "Studio did not answer correctly: {why}"),
            Self::PairingTextInvalid(why) => write!(f, "the pairing text is not correct: {why}"),
            Self::OriginInvalid(why) => write!(f, "the Studio origin is not accepted: {why}"),
            Self::Signer(why) => write!(f, "the signer failed: {why}"),
            Self::Other { status, code } => {
                write!(f, "Studio refused the request with status {status} {code}")
            }
        }
    }
}

impl std::error::Error for Error {}
