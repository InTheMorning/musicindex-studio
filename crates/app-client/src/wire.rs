//! The wire shapes of the `/app/v1/` routes (ADR 0110). The server tasks
//! align with this module. A change of a shape changes this module in the
//! same commit.
//!
//! | Route | Request body | Response body |
//! | --- | --- | --- |
//! | `POST /app/v1/pair` | [`PairRequest`] | [`WhoAmI`] |
//! | `GET /app/v1/whoami` | none | [`WhoAmI`] |
//! | `GET /app/v1/feeds` | none | array of [`FeedGrant`] |
//! | `GET /app/v1/feeds/{grant_id}/wrapper` | none | [`Wrapper`] |
//! | `GET /app/v1/feeds/{grant_id}/live-items` | none | array of [`LiveItem`] |
//! | `POST /app/v1/feeds/{grant_id}/live-items` | [`LiveItemFields`] and key | [`Created`] |
//! | `PATCH /app/v1/feeds/{grant_id}/live-items/{guid}` | [`LiveItemPatch`] and key | [`WriteResult`] |
//! | `POST /app/v1/feeds/{grant_id}/live-items/{guid}/status` | [`StatusRequest`] | [`WriteResult`] |
//! | `PUT /app/v1/feeds/{grant_id}/live-items/{guid}/live-value` | [`LiveValueRequest`] | [`WriteResult`] |
//! | `DELETE /app/v1/feeds/{grant_id}/live-items/{guid}/live-value` | [`GrantKeyRequest`] | [`WriteResult`] |
//! | `DELETE /app/v1/feeds/{grant_id}/live-items/{guid}` | key | [`WriteResult`] |
//!
//! An error answer has the body `{"error":{"code":"...","message":"..."}}`.

use serde::{Deserialize, Serialize};

/// Body of `POST /app/v1/pair`. The code is the normalized code of 8
/// characters. The body is signed (ADR 0110 item 10).
#[derive(Serialize)]
pub struct PairRequest<'a> {
    /// The pairing code.
    pub code: &'a str,
    /// The live value origin of the app (ADR 0110 item 24).
    pub live_value_origin: &'a str,
}

/// Body of `GET /app/v1/whoami` and of the answer to the pairing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct WhoAmI {
    /// The ID of the app in Studio.
    #[serde(default)]
    pub id: i64,
    /// The name that the user gave the app.
    #[serde(default)]
    pub name: String,
    /// The state of the app, for example `active`.
    #[serde(default)]
    pub state: Option<String>,
    /// The live value origin of the app.
    #[serde(default)]
    pub live_value_origin: Option<String>,
    /// The short form of the public key, for the user to compare.
    #[serde(default)]
    pub short_key: Option<String>,
}

/// A live value of a show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveValue {
    /// The address where the listeners get the live value.
    pub uri: String,
    /// The protocol, 1 to 32 letters, digits, `.` or `-`.
    pub protocol: String,
}

/// One feed grant of the connected app.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct FeedGrant {
    /// The grant ID for each route.
    pub grant_id: i64,
    /// The feed ID in Studio.
    pub feed_id: i64,
    /// The title of the feed.
    pub feed_title: Option<String>,
    /// The GUID of the feed.
    pub feed_guid: Option<String>,
    /// The fixed live value origin.
    pub live_value_origin: String,
}

/// A live item and its permitted fields.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct LiveItem {
    /// The permanent item GUID.
    pub guid: String,
    /// The current status.
    pub status: String,
    /// The editable fields.
    #[serde(flatten)]
    pub fields: LiveItemFields,
    /// Each live value of the item.
    #[serde(default)]
    pub live_values: Vec<LiveValue>,
}

/// The answer to a successful creation.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Created {
    /// The new UUID v4 GUID.
    pub guid: String,
    /// The result of the write.
    #[serde(flatten)]
    pub result: WriteResult,
}

/// Body of `GET /app/v1/feeds/{grant_id}/wrapper` (ADR 0110 item 23).
#[derive(Debug, Clone, Deserialize)]
pub struct Wrapper {
    /// The public key of the random sender key, as hexadecimal text.
    pub sender: String,
    /// The NIP-44 version 2 ciphertext of the grant vault key.
    pub ciphertext: String,
}

/// Body of `POST /app/v1/feeds/{grant_id}/live-items/{guid}/status`.
#[derive(Serialize)]
pub struct StatusRequest<'a> {
    /// `live` or `ended`.
    pub status: &'a str,
    /// The grant vault key (ADR 0110 item 23).
    pub grant_key: &'a str,
}

/// Body of `PUT /app/v1/feeds/{grant_id}/live-items/{guid}/live-value`.
#[derive(Serialize)]
pub struct LiveValueRequest<'a> {
    /// The address on the live value origin.
    pub uri: &'a str,
    /// The protocol.
    pub protocol: &'a str,
    /// The grant vault key.
    pub grant_key: &'a str,
}

/// Body of `DELETE /app/v1/feeds/{grant_id}/live-items/{guid}/live-value`.
#[derive(Serialize)]
pub struct GrantKeyRequest<'a> {
    /// The protocol to remove. With none, remove each live value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<&'a str>,
    /// The grant vault key.
    pub grant_key: &'a str,
}

/// The answer of a write.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct WriteResult {
    /// The version of the feed after the write.
    #[serde(default)]
    pub version: Option<String>,
    /// The status of the live item after the write.
    #[serde(default)]
    pub status: Option<String>,
    /// The live value after the write.
    #[serde(default)]
    pub live_value: Option<LiveValue>,
    /// Each live value in the feed sequence.
    #[serde(default)]
    pub live_values: Vec<LiveValue>,
}

/// The body of an error answer.
#[derive(Deserialize)]
pub(crate) struct ErrorBody {
    pub error: ErrorDetail,
}

/// The error object of an error answer.
#[derive(Deserialize)]
pub(crate) struct ErrorDetail {
    pub code: String,
    #[serde(default)]
    pub details: Option<serde_json::Value>,
}

/// The fields that a feed grant permits (ADR 0328 item 6).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LiveItemFields {
    /// The title.
    pub title: Option<String>,
    /// The description.
    pub description: Option<String>,
    /// The image address.
    pub image: Option<String>,
    /// The start time with its time zone.
    pub start: Option<String>,
    /// The end time with its time zone.
    pub end: Option<String>,
    /// The stream enclosure.
    pub enclosure: Option<LiveEnclosure>,
    /// The content link.
    pub content_link: Option<LiveContentLink>,
    /// The item payment block.
    pub value: Option<LiveItemValue>,
}

/// One field of a JSON merge patch (RFC 7396, ADR 0328 item 6).
///
/// [`FieldPatch::Keep`] leaves the field out of the body, so Studio keeps the
/// value. [`FieldPatch::Clear`] sends `null`, so Studio removes the value.
/// [`FieldPatch::Set`] sends the new value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum FieldPatch<T> {
    /// Keep the value.
    #[default]
    Keep,
    /// Remove the value.
    Clear,
    /// Replace the value.
    Set(T),
}

impl<T> FieldPatch<T> {
    /// Is the field left out of the body?
    #[must_use]
    pub const fn is_keep(&self) -> bool {
        matches!(self, Self::Keep)
    }
}

impl<T> From<Option<T>> for FieldPatch<T> {
    /// `Some` sets the value, and `None` keeps it.
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Keep, Self::Set)
    }
}

impl<T: Serialize> Serialize for FieldPatch<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Keep | Self::Clear => serializer.serialize_none(),
            Self::Set(value) => serializer.serialize_some(value),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for FieldPatch<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Option::<T>::deserialize(deserializer)?.map_or(Self::Clear, Self::Set))
    }
}

/// The body of `PATCH /app/v1/feeds/{grant_id}/live-items/{guid}`: a JSON
/// merge patch of the fields of ADR 0328 item 6. Studio answers 400
/// `field_required`, with the field name in `details.field`, when the patch
/// clears the title, the start or the enclosure. A cleared `value` makes the
/// item use the value block of the channel.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveItemPatch {
    /// The title. It cannot be cleared.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub title: FieldPatch<String>,
    /// The description.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub description: FieldPatch<String>,
    /// The image address.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub image: FieldPatch<String>,
    /// The start time with its time zone. It cannot be cleared.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub start: FieldPatch<String>,
    /// The end time with its time zone.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub end: FieldPatch<String>,
    /// The stream enclosure. It cannot be cleared.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub enclosure: FieldPatch<LiveEnclosure>,
    /// The content link.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub content_link: FieldPatch<LiveContentLink>,
    /// The item payment block.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub value: FieldPatch<LiveItemValue>,
}

impl From<LiveItemFields> for LiveItemPatch {
    /// Each field that is `Some` is set, and each other field is kept.
    fn from(fields: LiveItemFields) -> Self {
        Self {
            title: fields.title.into(),
            description: fields.description.into(),
            image: fields.image.into(),
            start: fields.start.into(),
            end: fields.end.into(),
            enclosure: fields.enclosure.into(),
            content_link: fields.content_link.into(),
            value: fields.value.into(),
        }
    }
}

/// The stream of a live item.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveEnclosure {
    /// The stream address.
    pub url: Option<String>,
    /// The media type.
    #[serde(rename = "type")]
    pub media_type: Option<String>,
    /// The length in bytes.
    pub length: Option<String>,
}

/// A link to the live show page.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveContentLink {
    /// The page address.
    pub url: Option<String>,
    /// The link text.
    pub text: Option<String>,
}

/// The payment block of a live item.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveItemValue {
    /// The payment type.
    #[serde(rename = "type")]
    pub value_type: Option<String>,
    /// The payment method.
    pub method: Option<String>,
    /// The suggested amount.
    pub suggested: Option<String>,
    /// The payment recipients.
    #[serde(default)]
    pub recipients: Vec<LiveRecipient>,
}

/// One payment recipient.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveRecipient {
    /// The recipient name.
    pub name: Option<String>,
    /// The recipient type.
    #[serde(rename = "type")]
    pub recipient_type: Option<String>,
    /// The payment address.
    pub address: Option<String>,
    /// The share of the payment.
    pub split: Option<String>,
    /// Whether the recipient takes a fee.
    pub fee: Option<String>,
    /// The custom record key.
    pub custom_key: Option<String>,
    /// The custom record value.
    pub custom_value: Option<String>,
}
