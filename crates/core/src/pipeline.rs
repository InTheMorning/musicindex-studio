//! The write pipeline: draft, diff, write and snapshot (ADR 0007, ADR 0015).
//!
//! A write to a host occurs only through [`write_draft`], and only with the
//! ID of the diff that the user approved.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::path::Path;

use musicindex_language::Language;
use serde::Serialize;
use similar::TextDiff;

use crate::address::AddressSource;
use crate::announce::{self, AnnounceSettings, AnnounceSkip, PlannedAnnouncement, Timing};
use crate::change_set::is_fee;
use crate::checked_time::{BuildDateOutcome, CheckedTime, new_build_date};
use crate::collection::{
    Collection, CollectionError, ConnectorId, DraftFeedMove, DraftOperationKind, DraftRow, FeedId,
    FeedRow, FileMark, LibraryFile, LibraryFileId, SnapshotId,
};
use crate::connector::{
    Connector, ConnectorError, ConnectorErrorKind, Expected, HostChanges, PlannedDelete,
    PlannedWrite, Version,
};
use crate::digest::sha256_hex;
use crate::feed::{
    AtomLink, Entry, Feed, FeedError, GENERATOR, Item, Person, Recipient, RemoteItem, ValueBlock,
};
use crate::grant::{self, GrantChange};
use crate::guid::podcast_guid_for_url;
use crate::inventory::{self, Hosts, InventoryError, InventoryErrorKind};
use crate::library::{Library, file_stamp};
use crate::live::{self, LiveStatus};
use crate::media::{op3_prefix, plain_address};
use crate::medium_problem::is_podcast;
use crate::move_link::{
    self, BadMoveLink, CheckedLinks, FeedReader, LinkReport, OwnedDraftLinks, Repair, StageOne,
};
use crate::nostr_events::npub_text;
use crate::roles;
use crate::text::{self, Message, Value, Words};
use crate::xml::{Document, Element, ParseError};

mod check_repair;
pub use check_repair::{
    CheckInputs, Proof, Step, apply_check_repair, check_inputs, correct_medium, repair_step,
    run_step,
};

/// The kind of a [`PipelineError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PipelineErrorKind {
    /// The file host does not permit the action.
    FileActionUnsupported,
    /// A selected file is used by a feed.
    FileInUse,
    /// A selected file is the feed XML file.
    FeedFileMoveRefused,
    /// The feed has no connector or no path, so Studio cannot write it.
    ReadOnly,
    /// The collection has no such feed, copy or record, or the host has no such file.
    NotFound,
    /// A draft cannot start, because the host has no file at the path of the feed.
    FeedFileMissing,
    /// A web read failed.
    Network,
    /// The feed has no draft.
    NoDraft,
    /// The user did not confirm a feed GUID change (ADR 0249 item 4).
    GuidChangeUnconfirmed,
    /// A connected app tried to change a feed GUID (ADR 0249 item 5).
    GuidChangeRefused,
    /// The approved diff is not the current diff of the draft.
    DiffNotApproved,
    /// The sent model is from a revision of the draft that is not current
    /// (ADR 0022).
    StaleRevision,
    /// The profile or member pages changed after the person feed sheet opened.
    PersonFeedSheetChanged,
    /// A credit names a person feed with no written file.
    PersonFeedNotWritten,
    /// The sent model does not agree with the draft: a key that is not in
    /// the draft, or a changed GUID (ADR 0022).
    InvalidModel,
    /// An address field of the draft is not a correct web address
    /// (ADR 0023).
    BadAddress,
    /// A key field of the draft is not a Nostr key, and the hosted feed
    /// does not have the same text in a key field (ADR 0074 item 5).
    BadKey,
    /// A live item has no start, no stream, a stream type that is blank or
    /// does not agree with the stream address, or a bad status (ADR 0303
    /// item 4, ADR 0161).
    BadLiveItem,
    /// The feed has no such live item.
    NoItem,
    /// A live item cannot be deleted while live.
    ItemLive,
    /// The feed has twenty pending live items.
    TooManyPending,
    /// A granted live item field is invalid.
    LiveItemInvalid,
    /// A live value has a long address or protocol, or a control character
    /// (task 072d).
    InvalidLiveValue,
    /// The live file changed after the draft started.
    Conflict,
    /// A different file is at the path of a linked feed before its first write.
    HostPathHasOtherFile,
    /// A linked feed uses this path for its first write.
    HostPathOfFeed,
    /// The release folder holds a written copy that is not hosted.
    FolderCopyNotUploaded,
    /// The release folder does not hold the last read version.
    FolderNotRead,
    /// Music Index still holds the feed that Studio would delete.
    IndexHoldsFeed,
    /// The feed file is not a feed that Studio can read.
    InvalidFeed,
    /// The file host refuses the path.
    InvalidPath,
    /// The connector failed.
    Connector,
    /// The collection database failed.
    Collection,
    /// The connector gives no public address for the path of a feed that
    /// moves (ADR 0204).
    NoPublicAddress,
    /// A file already exists at the path of a new feed (ADR 0032 item 8),
    /// at the path of a pending file (ADR 0026 item 7), or at the name of
    /// a file of the release folder, with different bytes (ADR 0036
    /// item 5).
    FileExists,
    /// The feed has no release folder yet, so Studio cannot import a file
    /// into it (ADR 0036 item 5).
    NoFolder,
    /// Studio cannot get an answer from a public address.
    NotReachable,
    /// The public address answered with an HTTP error (ADR 0360 item 16).
    PublicAddressStatus,
    /// A written file is missing from its host or has a different size.
    NotVerified,
    /// The host can have the new file, and the replacement needs a retry.
    ReplacementIncomplete,
    /// A host operation of the draft waits for the download of a remote
    /// library file (ADR 0204 item 12).
    WaitingForDownload,
    /// The draft refers to a pending file that Studio removed from the
    /// server at the end of its 7 days (ADR 0105 item 10).
    FileMissing,
    /// A host needs a secret from the vault, and the vault is locked
    /// (ADR 0017).
    VaultLocked,
    /// The open vault does not have the key of this file host.
    HostKeyMissing,
    /// A host with "My signer" has a planned event that the user did not
    /// sign (ADR 0050 item 12).
    SignatureMissing,
    /// A signed event has a bad signature or a different public key
    /// (ADR 0050 item 12).
    SignatureInvalid,
    /// The signing plan of the feed is missing, or it expired. The user
    /// must review the diff again (ADR 0050 item 12).
    PlanExpired,
    /// The live item has no feed grant, or its grant ended (ADR 0303
    /// item 14).
    GrantNotActive,
    /// The feed has a draft with a change that the user can approve, so a
    /// granted write cannot occur (ADR 0303 item 51).
    DraftOpen,
    /// The granted change makes a change that the grant does not cover
    /// (ADR 0303 item 48).
    NotCovered,
    /// A change set operation is not valid: no part, no type, no address,
    /// or a value that the person does not have (ADR 0207, ADR 0203 item
    /// 20).
    InvalidOperation,
    /// A feed has unwritten changes in a different change set.
    InChangeSet,
    /// The status of the live item cannot change to the requested status
    /// (ADR 0303 item 40).
    BadStatus,
    /// The stream of a live item is not live, so a change to `live` is
    /// refused (ADR 0162 items 6 and 7).
    StreamNotLive,
    /// A link of the draft is not correct, so stage 1 refuses the write.
    /// [`PipelineError::bad_move_link`] gives the condition and each hop
    /// (ADR 0126 items 9 and 10).
    BadMoveLink,
}

/// An error from the write pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineError {
    kind: PipelineErrorKind,
    message: Message,
    bad_move_link: Option<Box<BadMoveLink>>,
    existing_file: Option<Box<ExistingFile>>,
    conflict_times: Option<(Option<i64>, Option<i64>)>,
    /// Boxed so that the error stays small.
    bad_fields: Option<Box<BadFields>>,
    feeds: Option<Box<FeedRefusal>>,
    live_field: Option<Box<str>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum FeedRefusal {
    ChangeSet(Vec<BlockedChangeSetFeed>),
    FileUsers(Vec<crate::host_files::FeedUse>),
}

/// A feed with unwritten changes in a different change set.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct BlockedChangeSetFeed {
    /// The feed ID.
    pub id: i64,
    /// The recorded feed title.
    pub title: Option<String>,
    /// The ID of the change set with unwritten changes.
    pub change_set_id: i64,
}

/// A change from the accepted feed GUID to the draft GUID (ADR 0249 item 3).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct GuidChange {
    /// The path that found this GUID change (ADR 0249 items 3, 8 and 9).
    pub kind: GuidChangeKind,
    /// The GUID that the user accepted before this draft (ADR 0249 item 3).
    pub known: String,
    /// The GUID in the draft (ADR 0249 item 3).
    pub new: String,
    /// The title in the draft, when it has one (ADR 0249 item 3).
    pub title: Option<String>,
}

/// The source of a feed GUID change in Review (ADR 0249 items 3, 8 and 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GuidChangeKind {
    /// The draft differs from the known GUID (ADR 0249 item 3).
    Feed,
    /// A move replaces a file with another GUID (ADR 0249 item 8).
    ReplacedFile,
    /// Music Index holds another GUID at the address (ADR 0249 item 9).
    IndexAddress,
}

/// The result of the Music Index address read (ADR 0249 item 9).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum IndexAtAddress {
    /// No address read was needed (ADR 0249 item 9).
    #[default]
    NotAsked,
    /// The read failed (ADR 0249 item 9).
    Unread,
    /// The index records found at the address (ADR 0249 item 9).
    Read(Vec<(String, String)>),
}

/// The model paths of a [`PipelineErrorKind::BadAddress`] error (ADR 0245
/// item 4).
#[derive(Debug, Clone, PartialEq, Eq)]
struct BadFields(Vec<String>);

/// The file that a [`PipelineErrorKind::FileExists`] refusal of a feed move
/// names (ADR 0178 item 4).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ExistingFile {
    /// The path of the file.
    pub path: String,
    /// The ID of the host that has the file.
    pub connector_id: i64,
    /// The name of that host.
    pub host: String,
    /// The title of the file when it is a feed.
    pub title: Option<String>,
    /// The `podcast:guid` of the file when it has one.
    pub guid: Option<String>,
    /// The size of the file in bytes.
    pub size: u64,
}

impl PipelineError {
    pub(crate) fn new(kind: PipelineErrorKind, message: impl Into<Message>) -> Self {
        Self {
            kind,
            message: message.into(),
            bad_move_link: None,
            existing_file: None,
            conflict_times: None,
            bad_fields: None,
            feeds: None,
            live_field: None,
        }
    }

    pub(crate) fn with_file_users(mut self, feeds: Vec<crate::host_files::FeedUse>) -> Self {
        self.feeds = Some(Box::new(FeedRefusal::FileUsers(feeds)));
        self
    }

    /// The feeds that prevent a file action
    #[must_use]
    pub fn file_users(&self) -> &[crate::host_files::FeedUse] {
        match self.feeds.as_deref() {
            Some(FeedRefusal::FileUsers(feeds)) => feeds,
            Some(FeedRefusal::ChangeSet(_)) | None => &[],
        }
    }

    /// The `FileExists` error of a feed move, with the file that it names
    /// (ADR 0178 item 4).
    fn file_exists(collection: &Collection, host: ConnectorId, path: &str, bytes: &[u8]) -> Self {
        let (title, guid) = feed_facts(bytes);
        let name = collection
            .connector(host)
            .map(|row| row.name)
            .unwrap_or_default();
        let mut error = Self::new(
            PipelineErrorKind::FileExists,
            format!("a file exists at {path} on the new file host already"),
        );
        error.existing_file = Some(Box::new(ExistingFile {
            path: path.to_owned(),
            connector_id: host.0,
            host: name,
            title,
            guid,
            size: bytes.len() as u64,
        }));
        error
    }

    /// The error of a refusal in stage 1 (ADR 0126 item 10).
    pub(crate) fn refused(refusal: BadMoveLink) -> Self {
        Self {
            kind: PipelineErrorKind::BadMoveLink,
            message: refusal.to_string().into(),
            bad_move_link: Some(Box::new(refusal)),
            existing_file: None,
            conflict_times: None,
            bad_fields: None,
            feeds: None,
            live_field: None,
        }
    }

    pub(crate) fn in_change_set(message: String, feeds: Vec<BlockedChangeSetFeed>) -> Self {
        let mut error = Self::new(PipelineErrorKind::InChangeSet, message);
        error.feeds = Some(Box::new(FeedRefusal::ChangeSet(feeds)));
        error
    }

    /// The feeds with unwritten changes in a different change set.
    #[must_use]
    pub fn blocked_feeds(&self) -> &[BlockedChangeSetFeed] {
        match self.feeds.as_deref() {
            Some(FeedRefusal::ChangeSet(feeds)) => feeds,
            Some(FeedRefusal::FileUsers(_)) | None => &[],
        }
    }

    fn invalid_live(field: impl Into<String>, message: impl Into<Message>) -> Self {
        let mut error = Self::new(PipelineErrorKind::LiveItemInvalid, message);
        error.live_field = Some(field.into().into_boxed_str());
        error
    }

    /// The field of a live item validation error.
    #[must_use]
    pub fn live_field(&self) -> Option<&str> {
        self.live_field.as_deref()
    }

    /// The message, with the text that the UI shows when it has one.
    #[must_use]
    pub fn message(&self) -> Message {
        self.message.clone()
    }

    /// The kind of the error.
    #[must_use]
    pub fn kind(&self) -> PipelineErrorKind {
        self.kind
    }

    /// The condition and each hop of a [`PipelineErrorKind::BadMoveLink`]
    /// error.
    #[must_use]
    pub fn bad_move_link(&self) -> Option<&BadMoveLink> {
        self.bad_move_link.as_deref()
    }

    /// The file of a [`PipelineErrorKind::FileExists`] error of a feed
    /// move, when the core could read it (ADR 0178 item 4).
    #[must_use]
    pub fn existing_file(&self) -> Option<&ExistingFile> {
        self.existing_file.as_deref()
    }

    /// The model paths of the fields of a [`PipelineErrorKind::BadAddress`]
    /// error (ADR 0245 item 4).
    #[must_use]
    pub fn bad_fields(&self) -> &[String] {
        self.bad_fields.as_deref().map_or(&[], |b| b.0.as_slice())
    }

    /// The draft start time and hosted file change time, in Unix seconds.
    #[must_use]
    pub fn conflict_times(&self) -> Option<(Option<i64>, Option<i64>)> {
        self.conflict_times
    }
}

impl fmt::Display for PipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for PipelineError {}

impl From<CollectionError> for PipelineError {
    fn from(error: CollectionError) -> Self {
        Self::new(PipelineErrorKind::Collection, error.message())
    }
}

impl From<ConnectorError> for PipelineError {
    fn from(error: ConnectorError) -> Self {
        let kind = match error.kind() {
            ConnectorErrorKind::InvalidPath => PipelineErrorKind::InvalidPath,
            ConnectorErrorKind::Conflict => PipelineErrorKind::Conflict,
            ConnectorErrorKind::HostPathHasOtherFile => PipelineErrorKind::HostPathHasOtherFile,
            ConnectorErrorKind::HostPathOfFeed => PipelineErrorKind::HostPathOfFeed,
            ConnectorErrorKind::SignatureMissing => PipelineErrorKind::SignatureMissing,
            ConnectorErrorKind::VaultLocked => PipelineErrorKind::VaultLocked,
            ConnectorErrorKind::HostKeyMissing => PipelineErrorKind::HostKeyMissing,
            ConnectorErrorKind::PublicAddressStatus => PipelineErrorKind::PublicAddressStatus,
            _ => PipelineErrorKind::Connector,
        };
        Self::new(kind, error.message())
    }
}

impl From<ParseError> for PipelineError {
    fn from(error: ParseError) -> Self {
        Self::new(PipelineErrorKind::InvalidFeed, error.to_string())
    }
}

impl From<FeedError> for PipelineError {
    fn from(error: FeedError) -> Self {
        Self::new(PipelineErrorKind::InvalidFeed, error.to_string())
    }
}

impl From<InventoryError> for PipelineError {
    fn from(error: InventoryError) -> Self {
        let kind = match error.kind() {
            InventoryErrorKind::Collection => PipelineErrorKind::Collection,
            InventoryErrorKind::VaultLocked => PipelineErrorKind::VaultLocked,
            InventoryErrorKind::HostKeyMissing => PipelineErrorKind::HostKeyMissing,
            InventoryErrorKind::UnknownHost
            | InventoryErrorKind::NoHost
            | InventoryErrorKind::Connector => PipelineErrorKind::Connector,
        };
        Self::new(kind, error.message())
    }
}

/// The ID of a diff: a hash of the base version and the draft bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DiffId(String);

impl DiffId {
    /// Make a diff ID from its text, as a client sends it back.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// The text of the ID.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Give the local library files that need a hand upload for this draft.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed, collection, or host cannot be read.
/// A library file that an upload of the write will put on a host
/// (ADR 0036 item 10). The UI review sheet reads [`Diff::files`].
///
/// Task 021c keeps this list until task 021g, which removes it in favor
/// of [`Diff::operations`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DiffFile {
    /// The path of the file in its release folder.
    pub path: String,
    /// The size of the file, in bytes.
    pub size: u64,
    /// The media type, such as `audio/mpeg`.
    pub media_type: String,
}

/// A Nostr event that the write signs, with no signature (ADR 0050
/// item 11).
#[derive(Debug, Clone)]
pub struct DiffEvent {
    /// The host that publishes the event.
    pub connector_id: ConnectorId,
    /// True for a host with "My signer": the user signs the event.
    pub user_signs: bool,
    /// The event, with no signature.
    pub event: nostr::prelude::UnsignedEvent,
}

impl DiffEvent {
    /// The event as a JSON object that a NIP-07 `signEvent` accepts, with
    /// its ID.
    #[must_use]
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "pubkey": self.event.pubkey.to_hex(),
            "created_at": self.event.created_at.as_secs(),
            "kind": self.event.kind.as_u16(),
            "tags": self
                .event
                .tags
                .iter()
                .map(|tag| tag.as_slice().to_vec())
                .collect::<Vec<_>>(),
            "content": self.event.content,
            "id": self.event.compute_id().to_hex(),
        })
    }
}

/// Read an event that the user signed, from its JSON text.
///
/// # Errors
///
/// Gives the reason as text when the text is not a correct Nostr event.
pub fn signed_event_from_json(json: &str) -> Result<nostr::prelude::Event, String> {
    nostr::prelude::Event::from_json(json).map_err(|error| error.to_string())
}

/// How long a signing plan lasts, in seconds. An authorization event of
/// a plan expires one hour after the plan time (ADR 0050 item 13).
const PLAN_LIFETIME: u64 = 3600;
/// A diff reuses its plan time while this many seconds or more remain
/// (ADR 0050 item 10).
const PLAN_REUSE_MARGIN: u64 = 600;
/// A write stops when fewer seconds than this remain in the plan.
const PLAN_WRITE_MARGIN: u64 = 60;

/// A line diff between the live file and the draft.
#[derive(Debug, Clone)]
pub struct Diff {
    /// The audio paths that the write replaces at the same address (ADR 0351).
    pub audio_replacements: Vec<String>,
    /// The public address move of this file host.
    pub host_address_move: Option<crate::address::HostAddressMove>,
    /// The ID that the user approves.
    pub id: DiffId,
    /// The diff in unified format.
    pub unified: String,
    /// True when the draft is different from the live file.
    pub changed: bool,
    /// Each library file that an upload of `operations` will put on a
    /// host (ADR 0036 item 10). Task 021g removes this field, in favor of
    /// `operations`.
    pub files: Vec<DiffFile>,
    /// Each upload, copy and deletion that the write does on a host
    /// (ADR 0036 item 14).
    pub operations: Vec<HostOperation>,
    /// Each deletion that Studio refuses because a feed refers to the
    /// file (ADR 0036 item 13).
    pub blocked: Vec<BlockedDelete>,
    /// The move of the feed XML to a different host, when the draft has
    /// one (ADR 0204 item 18).
    pub feed_move: Option<FeedMove>,
    /// Each announcement that the write puts into the queue
    /// (ADR 0303 items 21 to 23).
    pub announcements: Vec<PlannedAnnouncement>,
    /// The public folder file that waits for an upload check.
    pub folder_upload: Option<crate::manual_upload::FolderUpload>,
    /// The reason why `announcements` is empty, or `None` when it is not
    /// empty.
    pub announce_skip: Option<AnnounceSkip>,
    /// Each Nostr event that the write signs, with no signature
    /// (ADR 0050 item 11).
    pub events: Vec<DiffEvent>,
    /// The `guid` of each live item that the write gives a show grant: each
    /// grant of the draft for a `pending` live item of the draft
    /// (ADR 0303 item 46).
    pub grants: Vec<String>,
    /// The field changes of the draft, in groups (ADR 0114 item 1).
    pub fields: Vec<crate::review::FieldGroup>,
    /// Each line of the live file and the draft, with its marked parts
    /// (ADR 0114 item 6).
    pub lines: Vec<crate::review::DiffLine>,
    /// The number of changes that the field changes do not explain
    /// (ADR 0114 item 4).
    pub uncovered: usize,
    /// The generator text that Studio replaces, when it belongs to another tool (ADR 0291 item 17).
    pub replaced_generator: Option<String>,
    /// The stream checks of changed live items (ADR 0187).
    pub stream_problems: Vec<crate::live::LiveProblem>,
}

/// How the host from before points to the new address of the feed XML
/// (ADR 0204 item 18).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedMoveMethod {
    /// The host makes an HTTP 301 redirect.
    Redirect,
    /// Studio writes a pointer file with `itunes:new-feed-url`.
    Pointer,
    /// Studio writes nothing at the address before the move. The feed had
    /// no host, so Studio has no access to that address (ADR 0067
    /// item 8).
    None,
}

impl FeedMoveMethod {
    /// The text of the method, for the diff ID.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Redirect => "redirect",
            Self::Pointer => "pointer",
            Self::None => "none",
        }
    }
}

/// The move of the feed XML to a different host (ADR 0204 item 16
/// to 19).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct FeedMove {
    /// The new host.
    pub connector_id: ConnectorId,
    /// The path of the feed XML. It is the same on both hosts.
    pub path: String,
    /// The new address of the feed XML.
    pub url: Option<String>,
    /// The address of the feed XML before the move.
    pub from_url: Option<String>,
    /// How the host from before points to the new address.
    pub method: FeedMoveMethod,
    /// The file at the path on the new host is a pointer file of this feed,
    /// and the feed XML replaces it (ADR 0126 item 21).
    pub replaces_pointer: bool,
    /// The file at the path on the new host is an old copy of this feed,
    /// and the feed XML replaces it (ADR 0178 item 3).
    pub replaces_copy: bool,
    /// The different file at the path that the user chose to replace
    /// (ADR 0178 item 6).
    pub replaces_file: Option<FileMark>,
}

/// The kind of a [`HostOperation`] (ADR 0036 items 10 and 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    /// Put a library file on its host for the first time (ADR 0036
    /// item 10).
    Upload,
    /// Put a library file on a different host (ADR 0036 item 12).
    Copy,
    /// Delete a file from a host (ADR 0036 item 12).
    Delete,
    /// Make sure that the host gives a file that an earlier write put
    /// there (ADR 0043 item 9).
    Confirm,
    /// Keep the old copy of a moved file on its host. The write records it
    /// and changes nothing on the host (ADR 0148 item 7).
    Hold,
}

impl OperationKind {
    /// The text of the kind, for the diff ID.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Upload => "upload",
            Self::Copy => "copy",
            Self::Delete => "delete",
            Self::Confirm => "confirm",
            Self::Hold => "hold",
        }
    }
}

/// Request a public address, and give an error when the host does not
/// give a success status (ADR 0043 item 8).
pub trait AddressCheck {
    /// Request `url`.
    ///
    /// # Errors
    ///
    /// Gives the reason as text when the host does not give the file.
    fn check(&self, url: &str) -> Result<(), String>;

    /// Check the public address for an HTTP error.
    ///
    /// # Errors
    ///
    /// Gives a pipeline error for the failed check.
    fn check_public_address(&self, url: &str) -> Result<(), PipelineError> {
        self.check(url).map_err(|reason| {
            PipelineError::new(
                PipelineErrorKind::NotReachable,
                format!("{url} does not pass: {reason}"),
            )
        })
    }
}

/// An upload, a copy, a confirmation or a deletion that the write does
/// on a host (ADR 0036 item 14).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct HostOperation {
    /// The kind of operation.
    pub kind: OperationKind,
    /// The host.
    pub connector_id: ConnectorId,
    /// The path of the file on the host.
    pub path: String,
    /// The size of the file, in bytes.
    pub size: u64,
    /// The library file of an upload, a copy or a confirmation. `None`
    /// for a deletion.
    pub library_file_id: Option<i64>,
    /// The public address of the file, when the host gives one.
    pub url: Option<String>,
    /// The draft operation that gives this operation, so that the user can
    /// remove it. `None` for an upload, which comes from the draft itself.
    pub operation_id: Option<i64>,
    /// True when the library file is remote: its bytes are not in the
    /// library yet, and the write refuses the draft until the download is
    /// complete (ADR 0204 item 12).
    pub waiting: bool,
    /// True for the deletion of the feed file of a delete draft
    /// (ADR 0131 item 12). The review sheet shows a note for this row.
    pub deletes_feed_file: bool,
}

/// A deletion that Studio refuses because a feed refers to the file
/// (ADR 0036 item 13).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct BlockedDelete {
    /// The host.
    pub connector_id: ConnectorId,
    /// The path of the file on the host.
    pub path: String,
    /// The title of each feed that refers to the file. A feed with no
    /// title shows its ID instead.
    pub feed_titles: Vec<String>,
    /// The draft operation of the deletion, so that the user can remove it.
    pub operation_id: i64,
    /// True when the file is a pointer file of Studio. Studio keeps it:
    /// it tells the apps the new address of the feed (ADR 0204 item 20).
    pub pointer: bool,
}

/// The result of an import of a file into the library (ADR 0036 item 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedFile {
    /// The ID of the row of the library file.
    pub library_file_id: LibraryFileId,
    /// The path, the host and the address where Studio plans to put the
    /// file (ADR 0036 item 9).
    pub planned: inventory::PlannedPath,
}

/// The host and the path of a feed that Studio can write.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::ReadOnly`] when the feed has no connector or
/// no path.
fn writable(row: &FeedRow) -> Result<(ConnectorId, &str), PipelineError> {
    match (row.connector_id, row.path.as_deref()) {
        (Some(connector_id), Some(path)) => Ok((connector_id, path)),
        _ => Err(PipelineError::new(
            PipelineErrorKind::ReadOnly,
            format!(
                "feed {} has no connector, so Studio cannot write it",
                row.id.0
            ),
        )),
    }
}

/// Read the live feed from its host, and keep its facts in the collection.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed is read-only, the file does not
/// exist, or the file is not a feed.
pub fn refresh(
    collection: &mut Collection,
    connector: &dyn Connector,
    id: FeedId,
) -> Result<Feed, PipelineError> {
    let row = collection.feed(id)?;
    let (_, path) = writable(&row)?;
    let file = connector.read(path)?.ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::NotFound,
            format!("{path} does not exist on the file host"),
        )
    })?;
    refresh_from(collection, connector, &row, path, &file)
}

/// The part of [`refresh`] after the read: keep the facts of `file`, which
/// Studio read from `path`.
fn refresh_from(
    collection: &mut Collection,
    connector: &dyn Connector,
    row: &FeedRow,
    path: &str,
    file: &crate::connector::FileRead,
) -> Result<Feed, PipelineError> {
    let id = row.id;
    let feed = Feed::read(&Document::parse_bytes(&file.bytes)?)?;
    let reads_from_public_before_first_copy = if let Some(host) = row.connector_id {
        crate::address::is_temporary_feed_from_public(
            collection,
            &collection.connector(host)?,
            row,
        )?
    } else {
        false
    };
    collection.record_state(id, &feed, &file.version)?;
    crate::outside::record_read(collection, id, &file.bytes)?;
    collection.set_address(
        id,
        AddressSource::Folder,
        connector.public_url(path).as_deref(),
    )?;
    if !reads_from_public_before_first_copy {
        let name = path.rsplit('/').next().unwrap_or(path);
        // The user has not uploaded a written copy of a manual host yet.
        let keeps_written = connector.is_manual();
        // The feed has its host copy, so a library fault does not stop the read.
        if let Err(error) =
            sync_release_folder(collection, row, Some(name), &file.bytes, keeps_written)
        {
            eprintln!(
                "studio: Studio could not save the hosted copy of feed {} in its release folder: {error}",
                id.0
            );
        }
    }
    move_unedited_draft(collection, id, &file.bytes, &file.version)?;
    Ok(feed)
}

/// Move a draft with no edits to the file that Studio read (ADR 0007 item 6).
/// A draft with an edit, a host operation, a feed move, a draft file or a
/// show grant keeps its base, and the conflict check stops its write. A
/// signing plan is not an edit: each diff makes one, and the next diff makes
/// it again.
pub(crate) fn move_unedited_draft(
    collection: &Collection,
    id: FeedId,
    bytes: &[u8],
    version: &Version,
) -> Result<(), PipelineError> {
    if collection.draft(id)?.is_none() {
        return Ok(());
    }
    if draft_edited(collection, id)? {
        return Ok(());
    }
    collection.remove_signing_plan(id)?;
    collection.save_draft(
        id,
        &DraftRow {
            base_version: Some(version.clone()),
            base_xml: bytes.to_vec(),
            draft_xml: bytes.to_vec(),
        },
    )?;
    Ok(())
}

/// Tell if a draft has edits that a hosted read must keep (ADR 0007 item 6).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection cannot read the draft state.
pub fn draft_edited(collection: &Collection, id: FeedId) -> Result<bool, PipelineError> {
    let Some(draft) = collection.draft(id)? else {
        return Ok(false);
    };
    Ok(draft.base_version.is_none()
        || draft.draft_xml != draft.base_xml
        || collection.draft_feed_move(id)?.is_some()
        || !collection.draft_operations(id)?.is_empty()
        || crate::audio_replace::has_active(collection, id)?
        || !collection.draft_files(id)?.is_empty())
}

/// Read the public file and record its feed data (ADR 0370 item 22).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no public address, the read
/// fails, or the file is not a feed.
pub fn refresh_public(
    collection: &mut Collection,
    web: &crate::web::Web,
    id: FeedId,
) -> Result<Feed, PipelineError> {
    let row = collection.feed(id)?;
    let url = row.public_url.as_deref().ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::ReadOnly,
            format!("feed {} has no connector and no public address", id.0),
        )
    })?;
    let read = read_public_feed(web, url)?;
    collection.record_state(id, &read.feed, &read.version)?;
    crate::outside::record_read(collection, id, &read.bytes)?;
    collection.set_address(id, AddressSource::Read, Some(&read.url))?;
    sync_public_folder(collection, id, &read.bytes)?;
    save_public_snapshot(collection, id, &read)?;
    if row.connector_id.is_some() && collection.draft(id)?.is_none() {
        // The next draft of this feed starts from the connector copy, and that
        // copy can differ from the public file (ADR 0370 items 22 and 23).
        collection.save_draft(
            id,
            &DraftRow {
                base_version: Some(read.version.clone()),
                base_xml: read.bytes.clone(),
                draft_xml: read.bytes.clone(),
            },
        )?;
    } else {
        move_unedited_draft(collection, id, &read.bytes, &read.version)?;
    }
    Ok(read.feed)
}

/// Keep a snapshot of the public version when no snapshot, release folder or
/// written copy has that version (ADR 0370 item 22).
///
/// # Errors
///
/// Gives an error when the collection cannot read the feed or save the snapshot.
pub(crate) fn save_public_snapshot(
    collection: &Collection,
    id: FeedId,
    read: &crate::discover::PublicFeed,
) -> Result<(), CollectionError> {
    let row = collection.feed(id)?;
    if collection
        .snapshots(id)?
        .iter()
        .any(|snapshot| snapshot.version == read.version)
    {
        return Ok(());
    }
    let library = collection
        .library_root()?
        .and_then(|root| Library::open(root).ok());
    if content_copy(collection, library.as_ref(), &row, &read.version)?.is_none() {
        collection.add_snapshot(id, &read.version, &read.bytes)?;
    }
    Ok(())
}

/// The copy in the release folder, or else the written copy, whose bytes have
/// the content version `version`. The public reader and each host except S3
/// and R2 use a content version.
fn content_copy(
    collection: &Collection,
    library: Option<&Library>,
    row: &FeedRow,
    version: &crate::connector::Version,
) -> Result<Option<Vec<u8>>, CollectionError> {
    local_feed_copy(collection, library, row, |bytes| {
        (crate::digest::content_version(&bytes) == *version).then_some(bytes)
    })
}

pub(crate) fn local_feed_copy<T>(
    collection: &Collection,
    library: Option<&Library>,
    row: &FeedRow,
    read: impl Fn(Vec<u8>) -> Option<T>,
) -> Result<Option<T>, CollectionError> {
    let library_copy = library
        .zip(row.folder.as_deref())
        .and_then(|(library, folder)| {
            let path_name = row
                .path
                .as_deref()
                .map(|path| path.rsplit('/').next().unwrap_or(path));
            [path_name, public_file_name(row)]
                .into_iter()
                .flatten()
                .filter_map(|name| library.read_feed_xml(folder, name).ok())
                .find_map(&read)
        });
    match library_copy {
        Some(bytes) => Ok(Some(bytes)),
        None => Ok(collection.written_xml(row.id)?.and_then(read)),
    }
}

/// The bytes of the last recorded version of the file of `row`, when Studio has a copy.
///
/// # Errors
///
/// Gives an error when the collection cannot give its saved data.
pub(crate) fn recorded_copy(
    collection: &Collection,
    row: &FeedRow,
) -> Result<Option<Vec<u8>>, CollectionError> {
    recorded_copy_in(collection, row, || {
        Ok(collection
            .library_root()?
            .and_then(|root| Library::open(root).ok()))
    })
}

pub(crate) fn recorded_copy_in(
    collection: &Collection,
    row: &FeedRow,
    library: impl FnOnce() -> Result<Option<Library>, CollectionError>,
) -> Result<Option<Vec<u8>>, CollectionError> {
    if let Some(bytes) = collection.recorded_snapshot_xml(row)? {
        return Ok(Some(bytes));
    }
    let Some(version) = content_version_of(row) else {
        return Ok(None);
    };
    content_copy(collection, library()?.as_ref(), row, version)
}

pub(crate) fn content_version_of(row: &FeedRow) -> Option<&crate::connector::Version> {
    row.last_version.as_ref().filter(|version| {
        version
            .as_str()
            .strip_prefix("sha256:")
            .is_some_and(|hash| {
                hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
    })
}

/// Read the saved model of the last recorded version (ADR 0370 item 22).
///
/// # Errors
///
/// Gives an error when the collection cannot give its saved data.
pub fn public_comparison_base(
    collection: &Collection,
    library: Option<&Library>,
    row: &FeedRow,
) -> Result<Option<Feed>, CollectionError> {
    let Some(version) = row.last_version.as_ref() else {
        return Ok(None);
    };
    let bytes = if let Some(bytes) = collection.recorded_snapshot_xml(row)? {
        Some(bytes)
    } else if let Some(draft) = collection
        .draft(row.id)?
        .filter(|draft| draft.base_version.as_ref() == Some(version))
    {
        Some(draft.base_xml)
    } else {
        // An S3 or R2 ETag needs a snapshot or draft base with that ETag.
        content_copy(collection, library, row, version)?
    };
    Ok(bytes.and_then(|bytes| {
        let document = Document::parse_bytes(&bytes).ok()?;
        Feed::read(&document).ok()
    }))
}

pub(crate) fn read_public_feed(
    web: &crate::web::Web,
    url: &str,
) -> Result<crate::discover::PublicFeed, PipelineError> {
    use crate::discover::FailKind;

    crate::discover::read_feed(web, url).map_err(|failure| {
        // ADR 0360 items 16 and 17: only a read with no answer is a network
        // error.
        let kind = match failure.kind {
            FailKind::Gone | FailKind::ServerError => PipelineErrorKind::PublicAddressStatus,
            FailKind::NotAFeed | FailKind::TooLarge => PipelineErrorKind::InvalidFeed,
            _ => PipelineErrorKind::Network,
        };
        PipelineError::new(kind, failure.message)
    })
}

/// Update a public release folder when no written copy or edited draft needs it.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or the library fails.
pub(crate) fn sync_public_folder(
    collection: &Collection,
    id: FeedId,
    bytes: &[u8],
) -> Result<(), PipelineError> {
    let row = collection.feed(id)?;
    if row.connector_id.is_some() {
        return Ok(());
    }
    sync_release_folder(collection, &row, public_file_name(&row), bytes, true)
}

/// Save the hosted bytes in the release folder after a safe read (ADR 0384
/// item 5). `keeps_written` keeps a copy that Studio wrote.
fn sync_release_folder(
    collection: &Collection,
    row: &FeedRow,
    file_name: Option<&str>,
    bytes: &[u8],
    keeps_written: bool,
) -> Result<(), PipelineError> {
    let id = row.id;
    if collection.feed_host_delete(id)?.is_some() {
        return Ok(());
    }
    let (Some(folder), Some(file_name), Some(root)) =
        (row.folder.as_deref(), file_name, collection.library_root()?)
    else {
        return Ok(());
    };
    let library = Library::open(root).map_err(|error| folder_io_error(&error))?;
    let copy = match library.read_feed_xml(folder, file_name) {
        Ok(copy) => Some(copy),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(folder_io_error(&error)),
    };
    if copy.as_deref() == Some(bytes)
        || (keeps_written && copy.is_some() && copy == collection.written_xml(id)?)
        || draft_edited(collection, id)?
    {
        return Ok(());
    }
    if let Some(copy) = copy {
        collection.add_snapshot(id, &crate::digest::content_version(&copy), &copy)?;
    }
    library
        .write_feed_xml(folder, file_name, bytes)
        .map_err(|error| folder_io_error(&error))
}

fn folder_io_error(error: &std::io::Error) -> PipelineError {
    let kind = if error.kind() == std::io::ErrorKind::NotFound {
        PipelineErrorKind::NotFound
    } else {
        PipelineErrorKind::Connector
    };
    PipelineError::new(kind, error.to_string())
}

/// The result of taking a change from outside Studio (ADR 0288).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OutsideTake {
    /// The hosted file became the feed state.
    Taken,
    /// The hosted file merged into the draft.
    Merged,
    /// The draft needs a choice of the user.
    Choose,
    /// The hosted file is the recorded state.
    Same,
}

/// Take a hosted change at the start of a Studio session (ADR 0288 items 1
/// to 4). Studio reads the hosted file one time. With `Taken` or `Merged`,
/// the answer also gives the hosted feed.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the hosted file cannot be read or merged.
pub fn take_outside_change(
    collection: &mut Collection,
    connector: &dyn Connector,
    id: FeedId,
) -> Result<(OutsideTake, Option<Feed>), PipelineError> {
    let row = collection.feed(id)?;
    let (_, path) = writable(&row)?;
    let file = connector.read(path)?.ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::NotFound,
            format!("{path} does not exist on the file host"),
        )
    })?;
    let draft = collection.draft(id)?;
    if row.last_version.as_ref() == Some(&file.version)
        && draft
            .as_ref()
            .is_none_or(|draft| draft.base_version.as_ref() == Some(&file.version))
    {
        return Ok((OutsideTake::Same, None));
    }
    let edited = match draft {
        Some(draft) if draft_edited(collection, id)? => draft,
        _ => {
            // No draft, or a draft with no edits (item 2). `refresh_from`
            // moves a draft with no edits.
            let feed = refresh_from(collection, connector, &row, path, &file)?;
            return Ok((OutsideTake::Taken, Some(feed)));
        }
    };
    // A field that both sides changed waits for the user (item 4). The read
    // is not recorded, so that the check still gives "changed".
    let choices = BTreeMap::new();
    if !merged(&edited, &file.bytes, &choices)?
        .plan
        .conflicts
        .is_empty()
    {
        return Ok((OutsideTake::Choose, None));
    }
    apply_merge(collection, id, &edited, file.clone(), &choices)?;
    let feed = refresh_from(collection, connector, &row, path, &file)?;
    Ok((OutsideTake::Merged, Some(feed)))
}

/// Take a public change when the feed has no connector (ADR 0288 item 5).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the public feed cannot be read.
pub fn take_outside_change_public(
    collection: &mut Collection,
    web: &crate::web::Web,
    id: FeedId,
) -> Result<OutsideTake, PipelineError> {
    let row = collection.feed(id)?;
    if draft_edited(collection, id)? {
        return Ok(OutsideTake::Same);
    }
    let previous = row.last_version;
    refresh_public(collection, web, id)?;
    let current = collection.feed(id)?.last_version;
    if previous == current {
        Ok(OutsideTake::Same)
    } else {
        Ok(OutsideTake::Taken)
    }
}

/// The bytes, the version and the draft of a merge (ADR 0129).
fn merge_inputs(
    collection: &Collection,
    connector: &dyn Connector,
    id: FeedId,
) -> Result<(DraftRow, crate::connector::FileRead), PipelineError> {
    let row = collection.feed(id)?;
    let (_, path) = writable(&row)?;
    let draft = current_draft(collection, id)?;
    let file = connector.read(path)?.ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::NotFound,
            format!("{path} does not exist on the file host"),
        )
    })?;
    Ok((draft, file))
}

/// The inputs of [`merge_inputs`] for a feed with no connector. The hosted
/// file is the file at the public address of the feed.
fn public_merge_inputs(
    collection: &Collection,
    web: &crate::web::Web,
    id: FeedId,
) -> Result<(DraftRow, crate::connector::FileRead), PipelineError> {
    let draft = current_draft(collection, id)?;
    let read = read_public_base(&collection.feed(id)?, web)?;
    let file = crate::connector::FileRead {
        bytes: read.bytes,
        version: read.version,
        last_modified: None,
    };
    Ok((draft, file))
}

fn merged(
    draft: &DraftRow,
    hosted: &[u8],
    choices: &std::collections::BTreeMap<String, crate::merge::Side>,
) -> Result<crate::merge::Merged, PipelineError> {
    let read = |bytes: &[u8]| -> Result<Feed, PipelineError> {
        Ok(Feed::read(&Document::parse_bytes(bytes)?)?)
    };
    crate::merge::merge(
        &read(&draft.base_xml)?,
        &read(&draft.draft_xml)?,
        &read(hosted)?,
        choices,
    )
    .map_err(|message| PipelineError::new(PipelineErrorKind::InvalidModel, message))
}

/// What a merge of the hosted file into the draft does (ADR 0129 item 2). It
/// changes nothing. Gives the version of the hosted file and the revision of
/// the draft that the plan used.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed is read-only, the file does not
/// exist, or a file is not a feed.
pub fn merge_plan(
    collection: &Collection,
    connector: &dyn Connector,
    id: FeedId,
) -> Result<(crate::merge::MergePlan, Version, String), PipelineError> {
    plan_of(&merge_inputs(collection, connector, id)?)
}

/// Like [`merge_plan`], for a feed with no connector (ADR 0370 item 38). The
/// hosted file is the file at the public address.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the public feed cannot be read or merged.
pub fn merge_plan_public(
    collection: &Collection,
    web: &crate::web::Web,
    id: FeedId,
) -> Result<(crate::merge::MergePlan, Version, String), PipelineError> {
    plan_of(&public_merge_inputs(collection, web, id)?)
}

fn plan_of(
    (draft, file): &(DraftRow, crate::connector::FileRead),
) -> Result<(crate::merge::MergePlan, Version, String), PipelineError> {
    let plan = merged(draft, &file.bytes, &std::collections::BTreeMap::new())?.plan;
    Ok((plan, file.version.clone(), revision(draft)))
}

/// Merge the hosted file into the draft (ADR 0129 items 3 to 6). The hosted
/// file becomes the base of the draft. No write occurs, and the user reviews
/// the new draft.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::Conflict`] when the hosted file is not the
/// version of the plan, [`PipelineErrorKind::StaleRevision`] when the draft is
/// not the draft of the plan, and [`PipelineErrorKind::InvalidModel`] when a
/// field that both sides changed has no choice. The draft then does not change.
pub fn merge_draft(
    collection: &Collection,
    connector: &dyn Connector,
    id: FeedId,
    version: &str,
    sent_revision: &str,
    choices: &std::collections::BTreeMap<String, crate::merge::Side>,
) -> Result<DraftRow, PipelineError> {
    let inputs = merge_inputs(collection, connector, id)?;
    merge_checked(collection, id, inputs, version, sent_revision, choices)
}

/// Like [`merge_draft`], for a feed with no connector (ADR 0370 item 38). The
/// hosted file is the file at the public address.
///
/// # Errors
///
/// Gives the errors of [`merge_draft`].
pub fn merge_draft_public(
    collection: &Collection,
    web: &crate::web::Web,
    id: FeedId,
    version: &str,
    sent_revision: &str,
    choices: &std::collections::BTreeMap<String, crate::merge::Side>,
) -> Result<DraftRow, PipelineError> {
    let inputs = public_merge_inputs(collection, web, id)?;
    merge_checked(collection, id, inputs, version, sent_revision, choices)
}

fn merge_checked(
    collection: &Collection,
    id: FeedId,
    (draft, file): (DraftRow, crate::connector::FileRead),
    version: &str,
    sent_revision: &str,
    choices: &std::collections::BTreeMap<String, crate::merge::Side>,
) -> Result<DraftRow, PipelineError> {
    if revision(&draft) != sent_revision {
        return Err(PipelineError::new(
            PipelineErrorKind::StaleRevision,
            "the draft changed after this plan was made; examine the changes again",
        ));
    }
    if file.version.as_str() != version {
        return Err(PipelineError::new(
            PipelineErrorKind::Conflict,
            "the hosted file changed again; examine the changes again",
        ));
    }
    apply_merge(collection, id, &draft, file, choices)
}

/// The part of [`merge_draft`] after the read and the version check.
fn apply_merge(
    collection: &Collection,
    id: FeedId,
    draft: &DraftRow,
    file: crate::connector::FileRead,
    choices: &std::collections::BTreeMap<String, crate::merge::Side>,
) -> Result<DraftRow, PipelineError> {
    let result = merged(draft, &file.bytes, choices)?;
    if let Some(open) = result
        .plan
        .conflicts
        .iter()
        .find(|field| !choices.contains_key(&field.id))
    {
        return Err(PipelineError::new(
            PipelineErrorKind::InvalidModel,
            format!("select a value for {}", open.id),
        ));
    }
    let invalid = |message: String| PipelineError::new(PipelineErrorKind::InvalidModel, message);
    let mut sent: Feed =
        serde_json::from_value(result.model).map_err(|e| invalid(e.to_string()))?;
    let mut doc = Document::parse_bytes(&file.bytes)?;
    let current = Feed::read(&doc)?;
    sent.last_build_date.clone_from(&current.last_build_date);
    sent.generator.clone_from(&current.generator);
    sent.adopt(&current).map_err(|e| invalid(e.to_string()))?;
    if is_podcast(sent.medium.as_deref()) {
        for entry in &mut sent.items {
            if let Some(source) = entry.key().and_then(|key| current.items.get(key)) {
                entry.value.restore_lists(&source.value);
            }
        }
    }
    let mine_categories = result
        .plan
        .kept
        .iter()
        .any(|field| field.id == "categories")
        || (choices.get("categories") == Some(&crate::merge::Side::Mine)
            && result
                .plan
                .conflicts
                .iter()
                .any(|field| field.id == "categories"));
    if !result.mine_origins.is_empty() || mine_categories {
        let mine = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
        if mine_categories {
            for (entry, source) in sent.categories.iter_mut().zip(&mine.categories) {
                if entry.key().is_none() {
                    entry.restore_origin(source);
                }
            }
        }
        for (index, source) in result.mine_origins {
            let entry = &mut sent.items[index];
            let source = &mine.items[source];
            entry.restore_origin(source);
            entry.value.restore_lists(&source.value);
        }
    }
    number_tracks(&current, &mut sent);
    apply_op3(&current, &mut sent);
    let hosted = Document::parse_bytes(&file.bytes)?;
    sent.write_hosted(&mut doc, Some(&hosted))?;
    let row = DraftRow {
        base_version: Some(file.version),
        draft_xml: doc.write().into_bytes(),
        base_xml: file.bytes,
    };
    collection.save_draft(id, &row)?;
    Ok(row)
}

/// Start a draft from the live file, or the last saved write of a manual host.
/// It replaces an older draft.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed is read-only or Studio has no saved file.
pub fn start_draft(
    collection: &Collection,
    connector: &dyn Connector,
    id: FeedId,
) -> Result<DraftRow, PipelineError> {
    let row = collection.feed(id)?;
    let (_, path) = writable(&row)?;
    // A manual file host gives a file only at a known public address. With no
    // file there, the draft starts from the last verified write (ADR 0293
    // items 13 and 26).
    let file = match connector.read(path)? {
        Some(file) => Some(file),
        None if connector.is_manual() => {
            collection
                .written_xml(id)?
                .map(|bytes| crate::connector::FileRead {
                    version: crate::digest::content_version(&bytes),
                    bytes,
                    last_modified: None,
                })
        }
        None => None,
    }
    .ok_or_else(|| {
        PipelineError::new(
            if connector.is_manual() {
                PipelineErrorKind::NotFound
            } else {
                PipelineErrorKind::FeedFileMissing
            },
            if connector.is_manual() {
                "the collection has no saved copy of the manual feed".to_owned()
            } else {
                format!("{path} does not exist on the file host")
            },
        )
    })?;
    let draft = DraftRow {
        base_version: Some(file.version),
        base_xml: file.bytes.clone(),
        draft_xml: file.bytes,
    };
    collection.save_draft(id, &draft)?;
    Ok(draft)
}

/// The file name of a feed with no connector: the last segment of its
/// public address, as in [`crate::library::give_published_folder`].
fn public_file_name(row: &FeedRow) -> Option<&str> {
    let url = row.public_url.as_deref()?;
    let name = url.rsplit_once('/').map_or(url, |(_, name)| name);
    (!name.is_empty()).then_some(name)
}

/// Read the snapshot that holds the last copy of a deleted feed.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::NotFound`] when no snapshot has the last version.
pub(crate) fn deleted_feed_snapshot_xml(
    collection: &Collection,
    id: FeedId,
    last_version: Option<&crate::connector::Version>,
) -> Result<Vec<u8>, PipelineError> {
    let Some(last_version) = last_version else {
        return Err(PipelineError::new(
            PipelineErrorKind::NotFound,
            format!("feed {} has no snapshot of its missing last copy", id.0),
        ));
    };
    let snapshot = collection
        .snapshots(id)?
        .into_iter()
        .find(|snapshot| snapshot.version == *last_version)
        .ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::NotFound,
                format!("feed {} has no snapshot of its missing last copy", id.0),
            )
        })?;
    collection.snapshot_xml(id, snapshot.id).map_err(Into::into)
}

/// Start a draft of a feed with no connector from the feed XML in its
/// release folder. A deleted feed uses its snapshot with the last host version.
/// It replaces an older draft (ADR 0067 items 3 and 4).
///
/// # Errors
///
/// Gives [`PipelineErrorKind::Conflict`] when the feed has a host.
/// Gives [`PipelineErrorKind::FolderCopyNotUploaded`] for a written copy that is not hosted.
/// Gives [`PipelineErrorKind::FolderNotRead`] for a different folder version. Gives
/// [`PipelineErrorKind::NotFound`] when the feed has no release folder, no
/// public address, or no file in the folder.
pub fn start_public_draft(
    collection: &Collection,
    library: &Library,
    id: FeedId,
) -> Result<DraftRow, PipelineError> {
    let row = collection.feed(id)?;
    if row.connector_id.is_some() {
        return Err(PipelineError::new(
            PipelineErrorKind::Conflict,
            format!(
                "feed {} has a file host; start the draft from the file host",
                id.0
            ),
        ));
    }
    if collection.feed_host_delete(id)?.is_some() {
        let bytes = deleted_feed_snapshot_xml(collection, id, row.last_version.as_ref())?;
        let draft = DraftRow {
            base_version: row.last_version,
            base_xml: bytes.clone(),
            draft_xml: bytes,
        };
        collection.save_draft(id, &draft)?;
        return Ok(draft);
    }
    let (Some(folder), Some(file_name)) = (row.folder.as_deref(), public_file_name(&row)) else {
        return Err(PipelineError::new(
            PipelineErrorKind::NotFound,
            format!("feed {} has no release folder or no public address", id.0),
        ));
    };
    let bytes = library
        .read_feed_xml(folder, file_name)
        .map_err(|error| folder_io_error(&error))?;
    if Some(&crate::digest::content_version(&bytes)) != row.last_version.as_ref() {
        let kind = if collection.written_xml(id)?.as_deref() == Some(bytes.as_slice()) {
            PipelineErrorKind::FolderCopyNotUploaded
        } else {
            PipelineErrorKind::FolderNotRead
        };
        return Err(PipelineError::new(
            kind,
            "the release folder has a different feed XML; read the feed again",
        ));
    }
    let draft = DraftRow {
        base_version: row.last_version,
        base_xml: bytes.clone(),
        draft_xml: bytes,
    };
    collection.save_draft(id, &draft)?;
    Ok(draft)
}

/// The selection for a written release folder copy that is not hosted.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderCopyChoice {
    /// Keep the folder copy as the draft.
    KeepMyCopy,
    /// Keep a snapshot of the folder copy and use the hosted file.
    UseHostedFile,
}

/// Start a public draft after the user selects a release folder copy.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the copy changed, a draft exists, or a read or write fails.
pub fn resolve_folder_copy(
    collection: &mut Collection,
    library: &Library,
    web: &crate::web::Web,
    id: FeedId,
    choice: FolderCopyChoice,
) -> Result<DraftRow, PipelineError> {
    let row = collection.feed(id)?;
    if row.connector_id.is_some()
        || collection.draft(id)?.is_some()
        || collection.feed_host_delete(id)?.is_some()
    {
        return Err(PipelineError::new(
            PipelineErrorKind::Conflict,
            "The feed changed. Read the draft again.",
        ));
    }
    let (Some(folder), Some(file_name)) = (row.folder.as_deref(), public_file_name(&row)) else {
        return Err(PipelineError::new(
            PipelineErrorKind::NotFound,
            "The feed has no release folder or public address.",
        ));
    };
    let copy = library
        .read_feed_xml(folder, file_name)
        .map_err(|error| folder_io_error(&error))?;
    if collection.written_xml(id)?.as_deref() != Some(copy.as_slice()) {
        return Err(PipelineError::new(
            PipelineErrorKind::FolderNotRead,
            "The release folder copy changed. Read the feed again.",
        ));
    }
    let url = row.public_url.as_deref().ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::NotFound,
            "The feed has no public address.",
        )
    })?;
    let read = read_public_feed(web, url)?;
    let draft_xml = match choice {
        FolderCopyChoice::KeepMyCopy => copy,
        FolderCopyChoice::UseHostedFile => {
            collection.add_snapshot(id, &crate::digest::content_version(&copy), &copy)?;
            library
                .write_feed_xml(folder, file_name, &read.bytes)
                .map_err(|error| folder_io_error(&error))?;
            read.bytes.clone()
        }
    };
    collection.record_state(id, &read.feed, &read.version)?;
    crate::outside::record_read(collection, id, &read.bytes)?;
    collection.set_address(id, AddressSource::Read, Some(&read.url))?;
    let draft = DraftRow {
        base_version: Some(read.version),
        base_xml: read.bytes,
        draft_xml,
    };
    collection.save_draft(id, &draft)?;
    Ok(draft)
}

/// Prepare the draft of a feed that a folder match has linked to a host
/// (ADR 0067 item 13). Call it after
/// [`Collection::set_feed_connector`] gives the feed its connector.
///
/// The function removes the host choice and puts the `self` link back, as
/// [`clear_feed_host`] does. When the host file has the same SHA-256 as
/// the base of the draft, the base version becomes the version of the host
/// file. Otherwise the base version stays, and a write gives a conflict.
/// A feed with no draft does not change.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::ReadOnly`] when the feed has no connector or
/// no path. Gives a [`PipelineError`] when the host or the collection
/// fails.
pub fn rebase_linked_draft(
    collection: &Collection,
    connector: &dyn Connector,
    id: FeedId,
) -> Result<(), PipelineError> {
    let Some(draft) = collection.draft(id)? else {
        return Ok(());
    };
    let row = collection.feed(id)?;
    let (_, path) = writable(&row)?;
    remove_draft_move(collection, id, &draft)?;
    let Some(file) = connector.read(path)? else {
        return Ok(());
    };
    if sha256_hex(&[&file.bytes]) == sha256_hex(&[&draft.base_xml]) {
        let mut kept = current_draft(collection, id)?;
        kept.base_version = Some(file.version);
        collection.save_draft(id, &kept)?;
    }
    Ok(())
}

/// The host and the path that the draft of a feed with no connector moves
/// the feed to. Gives `None` for a feed with a connector, or a draft with
/// no host choice (ADR 0067 item 7).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails.
fn public_target(
    collection: &Collection,
    row: &FeedRow,
) -> Result<Option<(ConnectorId, String)>, PipelineError> {
    if row.connector_id.is_some() {
        return Ok(None);
    }
    Ok(collection.draft_feed_move(row.id)?.map(
        |DraftFeedMove {
             connector_id, path, ..
         }| (connector_id, path),
    ))
}

/// The template of a new feed: `rss` version 2.0 with an empty `channel`
/// (ADR 0032 item 7). [`Feed::write`] fills it, and adds the `podcast` and
/// the `itunes` namespace when the feed needs them.
/// The file of a new feed. It has the XML declaration, the namespaces and
/// the channel elements that Studio sets, with the indentation of a usual
/// feed. The writer then sets the text of each element. Each element that
/// the user adds later copies this indentation, so that a later diff
/// changes only its own lines.
const NEW_FEED_TEMPLATE: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
    "<rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" ",
    "xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\">\n",
    "    <channel>\n",
    "        <title></title>\n",
    "        <itunes:author></itunes:author>\n",
    "        <language></language>\n",
    "        <podcast:guid></podcast:guid>\n",
    "        <podcast:medium></podcast:medium>\n",
    "    </channel>\n",
    "</rss>\n",
);

/// The placeholder GUID of a feed on a file host with no public address
/// (ADR 0122 item 5). Each feed gets its own placeholder, so that the links
/// between the feeds still work.
fn placeholder_guid() -> String {
    format!("pending-{}", uuid::Uuid::new_v4())
}

pub(crate) fn new_feed_guid(connector: &dyn Connector, address: Option<&str>) -> String {
    if connector.is_manual() && !connector.keeps_file_names() {
        uuid::Uuid::new_v4().to_string()
    } else {
        address.map_or_else(placeholder_guid, podcast_guid_for_url)
    }
}

/// True when a GUID is a placeholder. A placeholder starts with `pending-`
/// (ADR 0122 item 5). The core replaces it when the feed gets a public
/// address (ADR 0122 item 8).
#[must_use]
pub fn has_placeholder_guid(guid: &str) -> bool {
    guid.starts_with("pending-")
}

/// The trimmed text of an optional value, or `None` when it is empty.
fn kept(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// Make a new feed in a connected folder, as a draft with no hosted
/// file (ADR 0032 items 6 to 9).
///
/// The feed GUID is the `UUIDv5` of the public address of `path`
/// ([`podcast_guid_for_url`]). With no public address, the feed gets a
/// placeholder GUID unless it uses a manual file host. A manual file host
/// gives the feed a random `UUIDv4` GUID (ADR 0293 item 6). A feed with no
/// public address has no `self` link (ADR 0122 items 5 and 6, ADR 0293 item 9).
/// With a public address, the draft has a `self` link with the exact text of
/// that address (ADR 0174 item 11). The core gives the real GUID when a
/// non-manual file host gets a public address (ADR 0122 item 8). The draft sets
/// `podcast:medium` to `medium` and `language` to `en`. The caller gives `music` for an album feed
/// and `publisher` for a publisher feed (ADR 0303 item 2). The user sets each other field in the editor,
/// examines the diff, and writes it. The write puts the file only when no
/// file exists at the path (ADR 0007).
///
/// # Errors
///
/// Gives [`PipelineErrorKind::FileExists`] when a file exists there already.
pub fn new_feed(
    collection: &mut Collection,
    connector: &dyn Connector,
    connector_id: ConnectorId,
    path: &str,
    title: &str,
    author: &str,
    medium: &str,
) -> Result<FeedId, PipelineError> {
    new_feed_with(
        collection,
        connector,
        connector_id,
        path,
        title,
        author,
        medium,
        &FirstValues::default(),
    )
}

/// The channel `pubDate` of a new feed. A new playlist has one from its
/// first save, and its release date is this value (ADR 0263 item 6).
fn first_pub_date(medium: &str) -> Option<String> {
    (medium == "musicL").then(|| {
        crate::datetime::format_rfc2822(crate::datetime::Moment {
            seconds: i64::try_from(unix_now()).unwrap_or(0),
            offset_minutes: 0,
        })
    })
}

/// The optional values that a new feed gets in its first draft, for example
/// from a release that the user found on Music Index (ADR 0261 item 15). An
/// empty value is left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FirstValues {
    /// The `description` of the channel.
    pub description: Option<String>,
    /// The address of the artwork, as `itunes:image`.
    pub image: Option<String>,
    /// The website, as the `link` of the channel.
    pub website: Option<String>,
    /// The selected feed values and items to copy into the first draft.
    pub copy: Option<Feed>,
    /// The source-host values to leave out of a copied feed (ADR 0291 item 10).
    pub leave_out: Vec<String>,
    /// The `podcast:value` blocks of the channel. A page that a found feed
    /// starts gets the payment recipients of that feed here (ADR 0297
    /// items 19 and 23).
    pub channel_values: Vec<ValueBlock>,
    /// The link to the found feed. A page that a found feed starts gets it
    /// when the feed is not in the collection (ADR 0297 item 21).
    pub remote_item: Option<RemoteItem>,
}

/// A value that points to the host of a copied feed (ADR 0291 item 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceHostValue {
    /// The stable identifier sent by the copy form.
    pub id: String,
    /// The text shown by the copy form.
    pub text: String,
    /// The number of tracks that use this recipient.
    pub track_count: usize,
    /// True when the recipient address belongs to the source host (ADR 0346).
    pub fee: bool,
}

/// Find the website and recipients that point to the source host. A percent
/// is in `language`.
#[must_use]
pub fn source_host_values(
    feed: &Feed,
    source_address: &str,
    language: Language,
) -> Vec<SourceHostValue> {
    let Some(host) = crate::web::host_of(source_address)
        .map(|host| host.strip_prefix("www.").unwrap_or(&host).to_owned())
    else {
        return Vec::new();
    };
    let mut values = Vec::new();
    if feed
        .link
        .as_deref()
        .and_then(crate::web::host_of)
        .is_some_and(|website_host| {
            website_host.strip_prefix("www.").unwrap_or(&website_host) == host
        })
    {
        values.push(SourceHostValue {
            id: "website".to_owned(),
            text: feed.link.clone().unwrap_or_default(),
            track_count: 0,
            fee: false,
        });
    }
    let mut recipients = BTreeMap::<String, (String, usize, HashSet<String>)>::new();
    for item in &feed.items {
        let mut seen = HashSet::new();
        for recipient in item
            .value
            .values
            .iter()
            .flat_map(|block| &block.value.recipients)
        {
            let value = &recipient.value;
            let (Some(address), Some(key), Some(custom_key), Some(custom_value)) = (
                value.address.as_deref(),
                value.recipient_type.as_deref(),
                value.custom_key.as_deref(),
                value.custom_value.as_deref(),
            ) else {
                continue;
            };
            let identity = format!("{key}\0{address}\0{custom_key}");
            if seen.insert(identity.clone()) {
                // The form names the recipient by its name. A recipient with no
                // name gives the start of its address.
                let text = value
                    .name
                    .clone()
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| {
                        let start: String = address.chars().take(8).collect();
                        format!("{key} {start}…")
                    });
                let entry = recipients
                    .entry(identity)
                    .or_insert_with(|| (text, 0, HashSet::new()));
                entry.1 += 1;
                entry.2.insert(custom_value.to_owned());
            }
        }
    }
    for (identity, (text, count, custom_values)) in recipients {
        // One track cannot show a different customValue in each track, so the
        // pattern needs two or more tracks.
        if count == feed.items.len() && custom_values.len() == count && count > 1 {
            values.push(SourceHostValue {
                id: format!("recipient:{identity}"),
                text,
                track_count: count,
                fee: false,
            });
        }
    }
    add_source_host_fees(feed, &host, &mut values, language);
    values
}

fn percent_text(percent: f64, language: Language) -> String {
    // A split of "-0" gives a negative zero, and its text has a sign.
    musicindex_language::number::percent(percent.abs(), language)
}

#[cfg(test)]
mod percent_text_tests {
    use musicindex_language::Language;

    #[test]
    fn the_language_gives_the_decimal_sign() {
        assert_eq!(super::percent_text(2.5, Language::Fr), "2,5\u{a0}%");
    }

    #[test]
    fn a_negative_zero_has_no_sign() {
        assert_eq!(super::percent_text(-0.0, Language::En), "0.0\u{a0}%");
    }

    #[test]
    fn percent_text_matches_shared_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "../../api/ui-tests/vectors/percentages-cases.json"
        ))
        .unwrap();
        for case in cases["percent_text_cases"].as_array().unwrap() {
            let percent = case["percent"].as_f64().unwrap();
            assert_eq!(
                super::percent_text(percent, Language::En),
                case["text"].as_str().unwrap(),
                "musicindex ADR 0082 R-ROUTES-4 item 4: fix percent_text for {percent}"
            );
        }
    }
}

fn add_source_host_fees(
    feed: &Feed,
    host: &str,
    values: &mut Vec<SourceHostValue>,
    language: Language,
) {
    // The percent of a split is its share in the total of its block
    // (musicindex ADR 0075 R-VALUE-4).
    let placed = feed
        .values
        .iter()
        .chain(feed.items.iter().flat_map(|item| &item.value.values))
        .flat_map(|block| {
            let shares: Vec<Option<f64>> = block
                .value
                .recipients
                .iter()
                .map(|r| {
                    r.value
                        .split
                        .as_deref()
                        .and_then(musicindex_value::parse_share)
                })
                .collect();
            block
                .value
                .recipients
                .iter()
                .zip(musicindex_value::percentages(&shares))
        });
    for (recipient, percent) in placed {
        let value = &recipient.value;
        let Some(address) = value.address.as_deref() else {
            continue;
        };
        let Some((name, domain)) = address.split_once('@') else {
            continue;
        };
        let domain = domain.to_ascii_lowercase();
        if name.is_empty()
            || domain.contains('@')
            || !domain.contains('.')
            || domain.split('.').any(str::is_empty)
            || address.chars().any(char::is_whitespace)
            || !(host == domain || host.ends_with(&format!(".{domain}")))
        {
            continue;
        }
        let Some(id) = source_recipient_id(value) else {
            continue;
        };
        let split = percent.map_or_else(String::new, |percent| {
            format!(" · {}", percent_text(percent, language))
        });
        let text = format!(
            "{}{split} · {address}",
            value
                .name
                .as_deref()
                .filter(|name| !name.trim().is_empty())
                .unwrap_or(name)
        );
        if let Some(existing) = values.iter_mut().find(|existing| existing.id == id) {
            if !existing.fee {
                existing.text = text;
                existing.fee = true;
            }
        } else {
            values.push(SourceHostValue {
                id: id.clone(),
                text,
                track_count: feed
                    .items
                    .iter()
                    .filter(|item| {
                        item.value
                            .values
                            .iter()
                            .flat_map(|block| &block.value.recipients)
                            .any(|recipient| {
                                source_recipient_id(&recipient.value).as_ref() == Some(&id)
                            })
                    })
                    .count(),
                fee: true,
            });
        }
    }
}

/// The ID of a recipient in the group of the source host (ADR 0291 item 7).
fn source_recipient_id(value: &Recipient) -> Option<String> {
    let address = value.address.as_deref()?;
    let kind = value.recipient_type.as_deref().unwrap_or_default();
    let key = value.custom_key.as_deref().unwrap_or_default();
    Some(format!("recipient:{kind}\0{address}\0{key}"))
}

/// Count the recipients of the channel and of each track that are not in the
/// group of the source host (ADR 0292 items 1 and 2).
#[must_use]
pub fn other_recipient_count(feed: &Feed, values: &[SourceHostValue]) -> usize {
    feed.values
        .iter()
        .chain(feed.items.iter().flat_map(|item| &item.value.values))
        .flat_map(|block| &block.value.recipients)
        .filter(|recipient| {
            source_recipient_id(&recipient.value)
                .is_none_or(|id| !values.iter().any(|value| value.id == id))
        })
        .count()
}

fn copied_value_block(block: &ValueBlock, leave_out: &[String]) -> Option<Entry<ValueBlock>> {
    let mut block = block.clone();
    block.recipients.retain(|recipient| {
        source_recipient_id(&recipient.value).is_none_or(|id| !leave_out.contains(&id))
    });
    (!block.recipients.is_empty() || !block.time_splits.is_empty()).then(|| Entry::new(block))
}

fn copied_items(copy: &Feed, leave_out: &[String]) -> Vec<Entry<Item>> {
    copy.items
        .iter()
        .map(|entry| {
            let mut item = Item {
                title: entry.value.title.clone(),
                enclosure: entry.value.enclosure.clone(),
                duration: entry.value.duration.clone(),
                image: entry.value.image.clone(),
                images: entry
                    .value
                    .images
                    .iter()
                    .map(|image| Entry::new(image.value.clone()))
                    .collect(),
                description: entry.value.description.clone(),
                values: entry
                    .value
                    .values
                    .iter()
                    .filter_map(|value| copied_value_block(&value.value, leave_out))
                    .collect(),
                guid: Some(uuid::Uuid::new_v4().to_string()),
                ..Item::default()
            };
            item.duration_seconds = entry.value.duration_seconds;
            Entry::new(item)
        })
        .collect()
}

/// Make a new feed as [`new_feed`] does, with the values of `values` in the
/// first draft.
///
/// # Errors
///
/// Gives the errors of [`new_feed`].
#[allow(clippy::too_many_arguments)]
pub fn new_feed_with(
    collection: &Collection,
    connector: &dyn Connector,
    connector_id: ConnectorId,
    path: &str,
    title: &str,
    author: &str,
    medium: &str,
    values: &FirstValues,
) -> Result<FeedId, PipelineError> {
    let is_person = crate::person_feed::is_person_medium(Some(medium));
    let person_path = is_person
        .then(|| person_feed_path(collection, connector_id, path))
        .transpose()?;
    let path = person_path.as_deref().unwrap_or(path);
    if !is_person {
        crate::connector::relative_path(path)?;
    }
    if person_path.is_some()
        && collection.host_path_reserved(connector_id, path, LibraryFileId(-1), "")?
    {
        return Err(PipelineError::new(
            PipelineErrorKind::FileExists,
            "A file is at the new feed path.",
        ));
    }
    check_new_feed_file(collection, connector, connector_id, path)?;
    let address = connector.public_url(path);
    let mut doc = Document::parse(NEW_FEED_TEMPLATE)?;
    let guid = new_feed_guid(connector, address.as_deref());
    let mut feed = Feed {
        title: Some(title.to_owned()),
        author: (!is_person).then(|| author.to_owned()),
        podcast_guid: Some(guid.clone()),
        medium: Some(medium.to_owned()),
        language: Some("en".to_owned()),
        description: kept(values.description.as_deref()),
        link: kept(values.website.as_deref()),
        image: kept(values.image.as_deref()),
        pub_date: first_pub_date(medium),
        ..Feed::default()
    };
    if let Some(copy) = &values.copy {
        feed.author = Some(author.to_owned());
        feed.description.clone_from(&copy.description);
        feed.rss_image.clone_from(&copy.rss_image);
        feed.image.clone_from(&copy.image);
        feed.link.clone_from(&copy.link);
        feed.values = copy
            .values
            .iter()
            .filter_map(|entry| copied_value_block(&entry.value, &values.leave_out))
            .collect();
        feed.link = if values.leave_out.iter().any(|id| id == "website") {
            None
        } else {
            copy.link.clone()
        };
        if medium == "publisher" {
            feed.remote_items = copy
                .remote_items
                .iter()
                .map(|entry| Entry::new(entry.value.clone()))
                .collect();
        }
        feed.items = copied_items(copy, &values.leave_out);
        swap_op3_prefixes(&mut feed, copy.podcast_guid.as_deref(), &guid);
    }
    // ADR 0297 items 19 and 21: the values and the link of a found feed.
    feed.values.extend(
        values
            .channel_values
            .iter()
            .map(|value| Entry::new(value.clone())),
    );
    if let Some(link) = &values.remote_item {
        feed.remote_items.push(Entry::new(link.clone()));
    }
    if let Some(address) = address.as_deref() {
        set_self_link(&mut feed, address);
    }
    feed.write(&mut doc)?;
    collection.feed_creation_transaction(|| {
        let id = collection.add_feed_in_creation(None, Some((connector_id, path)))?;
        collection.set_address(id, AddressSource::Folder, address.as_deref())?;
        collection.set_new_feed(id, title, medium)?;
        if !has_placeholder_guid(&guid) {
            collection.set_known_guid(id, &guid)?;
        }
        collection.save_draft(
            id,
            &DraftRow {
                base_version: None,
                base_xml: Vec::new(),
                draft_xml: doc.write().into_bytes(),
            },
        )?;
        if person_path.is_none() {
            place_new_feed(collection, connector, id)?;
        }
        Ok(id)
    })
}

fn check_new_feed_file(
    collection: &Collection,
    connector: &dyn Connector,
    connector_id: ConnectorId,
    path: &str,
) -> Result<(), PipelineError> {
    if !connector.is_manual() && connector.read(path)?.is_some() {
        return Err(PipelineError::new(
            PipelineErrorKind::FileExists,
            format!("a file exists at {path} already"),
        ));
    }
    // A feed that was never written has no file on the host yet. Its path is
    // taken all the same, because its first write puts its file there
    // (finding 62 of docs/reviews/2026-11-23-ui-findings.md).
    if collection
        .feeds()?
        .iter()
        .any(|row| row.connector_id == Some(connector_id) && row.path.as_deref() == Some(path))
    {
        return Err(PipelineError::new(
            PipelineErrorKind::FileExists,
            format!("a feed of this file host has the path {path} already"),
        ));
    }
    Ok(())
}

pub(crate) fn person_feed_path(
    collection: &Collection,
    host: ConnectorId,
    path: &str,
) -> Result<String, PipelineError> {
    crate::connector::relative_path(path)?;
    let path = crate::host_layout::person_feed_path(collection, host, path)?;
    crate::connector::relative_path(&path)?;
    Ok(path)
}

/// Set the layout path before the first feed write
///
/// # Errors
/// Gives a pipeline error when the path is in use or the collection fails.
pub fn place_new_feed(
    collection: &Collection,
    connector: &dyn Connector,
    id: FeedId,
) -> Result<(), PipelineError> {
    let row = collection.feed(id)?;
    let Some(host) = row.connector_id else {
        return Ok(());
    };
    if collection.feed_write(id)?.is_some() || row.last_version.is_some() {
        return Ok(());
    }
    let layout = crate::host_layout::current(collection, host)?;
    let path = crate::host_layout::paths(collection, &row, &layout, "")?.0;
    if row.path.as_deref() == Some(&path) {
        return Ok(());
    }
    if collection.feeds()?.iter().any(|other| {
        other.id != id && other.connector_id == Some(host) && other.path.as_deref() == Some(&path)
    }) || collection.host_path_reserved(host, &path, LibraryFileId(-1), "")?
        || (!connector.is_manual() && connector.read(&path)?.is_some())
    {
        return Err(PipelineError::new(
            PipelineErrorKind::FileExists,
            "A file is at the new feed path.",
        ));
    }
    let (feed, _) = draft_model(collection, id)?;
    let address = connector.public_url(&path);
    let change = FeedChange {
        id,
        guid: feed.podcast_guid.map(|old| {
            let new = address
                .as_deref()
                .map_or_else(|| old.clone(), podcast_guid_for_url);
            (old, new)
        }),
        address: address.clone(),
        addresses: Vec::new(),
    };
    collection.feed_creation_transaction(|| -> Result<(), PipelineError> {
        for candidate in collection.feeds()? {
            if let Some(draft) = collection.draft(candidate.id)? {
                let next = changed_draft(draft, |model| {
                    if candidate.id == id {
                        apply_feed_change(model, &change);
                    }
                    relink(model, &change);
                })?;
                collection.save_draft(candidate.id, &next)?;
            }
        }
        collection.set_feed_connector(id, host, &path)?;
        collection.set_address(id, AddressSource::Folder, address.as_deref())?;
        if let Some((_, guid)) = &change.guid
            && !has_placeholder_guid(guid)
        {
            collection.set_known_guid(id, guid)?;
        }
        Ok(())
    })
}

/// The change of one feed under [`assign_real_guids`] (ADR 0122 items 8
/// and 15).
struct FeedChange {
    /// The feed.
    id: FeedId,
    /// The placeholder GUID and the real GUID. `None` when the feed keeps
    /// its GUID.
    guid: Option<(String, String)>,
    /// The public address, when the file host has one.
    address: Option<String>,
    /// Each placeholder address of the draft, with its public address.
    addresses: Vec<(String, String)>,
}

/// Replace the placeholder GUIDs and addresses of the feeds in `ids`
/// when their file hosts give public addresses (ADR 0122 items 8 and 15).
/// The feed uses the target of its draft feed move, or its current connector.
/// A host that keeps names gives the `UUIDv5` of the public address.
/// A manual host that renames files gives a random `UUIDv4` (ADR 0293 item 8).
/// The feed gets its `self` link only when it has a public address.
/// The feed also gets its OP3
/// prefixes (ADR 0076).
///
/// Each `feedGuid` that names an old placeholder changes in each draft of
/// the collection, with its `feedUrl`. A written feed with a placeholder GUID
/// has no draft, because a write removes the draft. For such a feed, the
/// function reads the live file from its open file host, and starts a draft
/// from it only when the feed changes. All changed drafts are saved in one
/// transaction. Studio writes no file. The user writes the changed drafts
/// through Review (ADR 0007).
///
/// A feed with no file host, or with a host that is locked, unknown or
/// that does not give its file, keeps its placeholders.
///
/// # Errors
///
/// Gives a [`PipelineError`] when a draft is not a feed, or when SQLite
/// fails. No draft changes then. Gives the IDs of the changed drafts.
pub fn assign_real_guids(
    collection: &Collection,
    hosts: &Hosts,
    library: Option<&Library>,
    ids: &[FeedId],
) -> Result<Vec<FeedId>, PipelineError> {
    let drafts = placeholder_candidates(collection, hosts, library)?;
    let mut changes = Vec::new();
    for &id in ids {
        let Some((_, draft)) = drafts.iter().find(|(candidate, _)| *candidate == id) else {
            continue;
        };
        if let Some(change) = feed_change(collection, hosts, id, draft)? {
            changes.push(change);
        }
    }
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let mut saved = Vec::new();
    for (id, draft) in drafts {
        let mut next = draft.clone();
        if let Some(own) = changes.iter().find(|change| change.id == id) {
            next = changed_draft(next, |feed| apply_feed_change(feed, own))?;
        }
        for change in &changes {
            next = changed_draft(next, |feed| relink(feed, change))?;
        }
        if next.draft_xml != draft.draft_xml {
            // ADR 0127 item 16: a changed draft gets the date of its base.
            saved.push((id, dated_like_base(next, &draft.draft_xml)?));
        }
    }
    collection.save_drafts(&saved)?;
    Ok(saved.iter().map(|(id, _)| *id).collect())
}

/// The drafts that [`assign_real_guids`] can change: each draft of the
/// collection, and a draft from the live file of each written feed with no
/// draft that has a placeholder GUID or whose written copy names a placeholder
/// GUID in a link to a different feed (ADR 0122 item 8). The collection keeps the GUID of
/// the last write, so the function reads only the files of such feeds.
///
/// # Errors
///
/// Gives a [`PipelineError`] when SQLite fails.
fn placeholder_candidates(
    collection: &Collection,
    hosts: &Hosts,
    library: Option<&Library>,
) -> Result<Vec<(FeedId, DraftRow)>, PipelineError> {
    let mut drafts = Vec::new();
    for row in collection.feeds()? {
        if let Some(draft) = collection.draft(row.id)? {
            drafts.push((row.id, draft));
            continue;
        }
        let placeholder_guid = row
            .podcast_guid
            .as_deref()
            .is_some_and(has_placeholder_guid);
        let links_placeholder = written_copy_names_placeholder(collection, library, &row);
        if !placeholder_guid && !links_placeholder {
            continue;
        }
        let (Some(connector_id), Some(path)) = (row.connector_id, row.path.as_deref()) else {
            continue;
        };
        // A host that is locked, unknown or that does not give the file
        // leaves the feed as it is.
        let Ok(host) = hosts.get(connector_id) else {
            continue;
        };
        let Ok(Some(file)) = host.read(path) else {
            continue;
        };
        drafts.push((
            row.id,
            DraftRow {
                base_version: Some(file.version),
                base_xml: file.bytes.clone(),
                draft_xml: file.bytes,
            },
        ));
    }
    Ok(drafts)
}

/// The change of one feed, when its file host gives a public address and
/// the draft has a placeholder GUID or a placeholder address. Gives none
/// otherwise.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the draft is not a feed, or when SQLite
/// fails.
fn feed_change(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    draft: &DraftRow,
) -> Result<Option<FeedChange>, PipelineError> {
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    let old_guid = feed
        .podcast_guid
        .clone()
        .filter(|guid| has_placeholder_guid(guid));
    let row = collection.feed(id)?;
    let target = match collection.draft_feed_move(id)? {
        Some(moved) => Some((moved.connector_id, moved.path)),
        None => row.connector_id.zip(row.path.clone()),
    };
    let Some((connector_id, path)) = target else {
        return Ok(None);
    };
    // A host that is locked or unknown gives no address yet.
    let Ok(host) = hosts.get(connector_id) else {
        return Ok(None);
    };
    let address = host.public_url(&path);
    if host.is_manual() && !host.keeps_file_names() {
        if old_guid.is_none() {
            return Ok(None);
        }
        return Ok(Some(FeedChange {
            id,
            guid: old_guid.map(|old| (old, uuid::Uuid::new_v4().to_string())),
            address: None,
            addresses: Vec::new(),
        }));
    }
    let Some(address) = address else {
        return Ok(None);
    };
    // The library files are planned for the target file host, as
    // `host_operations` plans them (ADR 0122 item 15).
    let planning = FeedRow {
        files_connector_id: Some(connector_id),
        path: Some(path),
        ..row
    };
    let addresses = placeholder_addresses(collection, hosts, &planning, &feed)?;
    if old_guid.is_none() && addresses.is_empty() {
        return Ok(None);
    }
    Ok(Some(FeedChange {
        id,
        guid: old_guid.map(|old| (old, podcast_guid_for_url(&address))),
        address: Some(address),
        addresses,
    }))
}

/// Each placeholder address of `feed` with the public address of its library
/// file (ADR 0122 item 15). The public address is the planned address of
/// the file with the planning row. A placeholder with no library file
/// stays, and so does one whose file has no public address.
///
/// # Errors
///
/// Gives a [`PipelineError`] when SQLite fails.
fn placeholder_addresses(
    collection: &Collection,
    hosts: &Hosts,
    planning: &FeedRow,
    feed: &Feed,
) -> Result<Vec<(String, String)>, PipelineError> {
    let placeholders: Vec<String> = feed_addresses(feed)
        .into_iter()
        .filter(|url| inventory::is_placeholder_address(url))
        .map(Cow::into_owned)
        .collect();
    if placeholders.is_empty() {
        return Ok(Vec::new());
    }
    let mut public: BTreeMap<String, String> = BTreeMap::new();
    let mut placement = inventory::ReleasePlanner::new(collection, hosts, planning)?;
    for file in collection.library_files(planning.id)? {
        // A file that the hosts cannot plan keeps its placeholder.
        let Ok(planned) = placement.plan(&file) else {
            continue;
        };
        if let Some(url) = planned
            .url
            .filter(|url| !inventory::is_placeholder_address(url))
        {
            public.insert(planned.path, url);
        }
    }
    Ok(placeholders
        .into_iter()
        .filter_map(|placeholder| {
            let path = placeholder.strip_prefix(inventory::PLACEHOLDER_ADDRESS_PREFIX)?;
            let url = public.get(path)?.clone();
            Some((placeholder, url))
        })
        .collect())
}

/// Give the feed its real GUID, its `self` link, its OP3 prefixes and its
/// public addresses (ADR 0122 items 8 and 15).
fn apply_feed_change(feed: &mut Feed, change: &FeedChange) {
    if let Some((old, new)) = &change.guid {
        feed.podcast_guid = Some(new.clone());
        swap_op3_prefixes(feed, Some(old), new);
        if let Some(address) = &change.address {
            set_self_link(feed, address);
        } else {
            clear_self_link(feed);
        }
    }
    replace_placeholder_addresses(feed, &change.addresses);
}

/// Give the feed a `self` link to `address`. The feed gets a new link when
/// it has none.
fn set_self_link(feed: &mut Feed, address: &str) {
    if !feed.set_self_url(address) {
        feed.atom_links.push(Entry::new(AtomLink {
            href: Some(address.to_owned()),
            rel: Some("self".to_owned()),
            ..AtomLink::default()
        }));
    }
}

/// Remove the `self` link of a feed that has no known public address.
fn clear_self_link(feed: &mut Feed) {
    feed.atom_links
        .retain(|entry| entry.value.rel.as_deref() != Some("self"));
}

/// Replace each placeholder address of `feed` with its public address (ADR
/// 0122 item 15). The OP3 switch is off for a feed with placeholder tracks,
/// because `Feed::read` reads it from the enclosures, so no prefix is added here.
pub(crate) fn replace_placeholder_addresses(feed: &mut Feed, changes: &[(String, String)]) {
    if changes.is_empty() {
        return;
    }
    if let Some(url) = feed.image.as_mut()
        && let Some(new) = public_of(url, changes)
    {
        *url = new;
    }
    if let Some(url) = feed.rss_image.as_mut().and_then(|image| image.url.as_mut())
        && let Some(new) = public_of(url, changes)
    {
        *url = new;
    }
    for image in &mut feed.images {
        if let Some(url) = image.value.href.as_mut()
            && let Some(new) = public_of(url, changes)
        {
            *url = new;
        }
    }
    for entry in &mut feed.items {
        let item = &mut entry.value;
        if let Some(url) = item.enclosure.as_mut().and_then(|e| e.url.as_mut())
            && let Some(new) = public_of(url, changes)
        {
            *url = new;
        }
        replace_item_addresses(item, changes);
    }
    for entry in &mut feed.live_items {
        let item = &mut entry.value.item;
        if let Some(url) = item.enclosure.as_mut().and_then(|e| e.url.as_mut())
            && let Some(new) = public_of(url, changes)
        {
            *url = new;
        }
        replace_item_addresses(item, changes);
    }
}

/// Replace each placeholder address of one item that is not an enclosure:
/// the image, each transcript, and each source of an alternative enclosure.
fn replace_item_addresses(item: &mut Item, changes: &[(String, String)]) {
    for image in &mut item.images {
        if let Some(url) = image.value.href.as_mut()
            && let Some(new) = public_of(url, changes)
        {
            *url = new;
        }
    }
    if let Some(url) = item.image.as_mut()
        && let Some(new) = public_of(url, changes)
    {
        *url = new;
    }
    for transcript in &mut item.transcripts {
        if let Some(url) = transcript.value.url.as_mut()
            && let Some(new) = public_of(url, changes)
        {
            *url = new;
        }
    }
    for alternate in &mut item.alternate_enclosures {
        for source in &mut alternate.value.sources {
            if let Some(url) = source.value.uri.as_mut()
                && let Some(new) = public_of(url, changes)
            {
                *url = new;
            }
        }
    }
}

/// The public address of the placeholder `url`, when `changes` has one.
/// The new address of `url`, when `changes` names it. An address behind an
/// OP3 prefix keeps the prefix in front of its new address (ADR 0293 item
/// 36).
fn public_of(url: &str, changes: &[(String, String)]) -> Option<String> {
    changes.iter().find_map(|(placeholder, public)| {
        if placeholder == url {
            return Some(public.clone());
        }
        (plain_address(url) == placeholder.as_str())
            .then(|| url.strip_suffix(placeholder.as_str()))
            .flatten()
            .map(|prefix| format!("{prefix}{public}"))
    })
}

/// Change each link that names the placeholder GUID of `change`.
fn relink(feed: &mut Feed, change: &FeedChange) {
    let Some((old, new)) = &change.guid else {
        return;
    };
    for (guid, url) in feed.feed_links_mut(true) {
        if guid
            .as_deref()
            .is_some_and(|guid| guid.eq_ignore_ascii_case(old))
        {
            *guid = Some(new.clone());
            url.clone_from(&change.address);
        }
    }
}

/// Add a feed address to drafts that link to its GUID (ADR 0293 item 32).
///
/// Each changed draft keeps its own Review. Studio does not write those
/// drafts.
///
/// # Errors
///
/// Gives a [`PipelineError`] when a draft is not a feed or SQLite fails.
pub fn fill_feed_url(
    collection: &Collection,
    guid: &str,
    address: &str,
) -> Result<Vec<FeedId>, PipelineError> {
    let mut saved = Vec::new();
    for row in collection.feeds()? {
        let Some(draft) = collection.draft(row.id)? else {
            continue;
        };
        let changed = changed_draft(draft.clone(), |feed| {
            for (link_guid, url) in feed.feed_links_mut(true) {
                if link_guid
                    .as_deref()
                    .is_some_and(|link| link.eq_ignore_ascii_case(guid))
                    && url.as_deref() != Some(address)
                {
                    *url = Some(address.to_owned());
                }
            }
        })?;
        if changed.draft_xml != draft.draft_xml {
            saved.push((row.id, dated_like_base(changed, &draft.draft_xml)?));
        }
    }
    let ids = saved.iter().map(|(id, _)| *id).collect();
    collection.save_drafts(&saved)?;
    Ok(ids)
}

/// Change the OP3 prefix of each enclosure from the old GUID to the new
/// GUID (ADR 0076). A URL with another prefix keeps its text.
fn swap_op3_prefixes(feed: &mut Feed, old_guid: Option<&str>, new_guid: &str) {
    let old_prefix = old_guid.map(|guid| format!("https://op3.dev/e,pg={guid}/"));
    let new_prefix = format!("https://op3.dev/e,pg={new_guid}/");
    let swap = |url: &mut Option<String>| {
        if let (Some(old), Some(text)) = (old_prefix.as_deref(), url.as_deref())
            && let Some(rest) = text.strip_prefix(old)
        {
            *url = Some(format!("{new_prefix}{rest}"));
        }
    };
    for entry in &mut feed.items {
        let item = &mut entry.value;
        if let Some(enclosure) = item.enclosure.as_mut() {
            swap(&mut enclosure.url);
        }
        for alternate in &mut item.alternate_enclosures {
            for source in &mut alternate.value.sources {
                swap(&mut source.value.uri);
            }
        }
    }
}

/// Parse the hosted file that the draft started from, for `write_hosted`
/// (ADR 0031).
///
/// Gives none when `base_xml` is empty or is not a feed that the core can
/// parse. The writer then uses the current rules, with no hosted position.
pub(crate) fn hosted_document(draft: &DraftRow) -> Option<Document> {
    if draft.base_xml.is_empty() {
        return None;
    }
    Document::parse_bytes(&draft.base_xml).ok()
}

/// Change the draft through the typed model.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft or the draft is not
/// a feed.
pub fn edit_draft(
    collection: &Collection,
    id: FeedId,
    change: impl FnOnce(&mut Feed),
) -> Result<DraftRow, PipelineError> {
    let before = current_draft(collection, id)?;
    edit_current_draft(collection, id, before, |feed| {
        change(feed);
        Ok(())
    })
}

fn edit_current_draft(
    collection: &Collection,
    id: FeedId,
    before: DraftRow,
    change: impl FnOnce(&mut Feed) -> Result<(), PipelineError>,
) -> Result<DraftRow, PipelineError> {
    let before_xml = before.draft_xml.clone();
    let draft = try_changed_draft(before, change)?;
    let mut draft = dated_like_base(draft, &before_xml)?;
    if let Some(base) = draft_base_model_from_xml(&draft.base_xml)? {
        let current = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
        if same_model_without_entry_identity_or_date(&current, &base) {
            draft.draft_xml.clone_from(&draft.base_xml);
        }
    }
    collection.save_draft(id, &draft)?;
    Ok(draft)
}

/// Take one change out of a draft that the user changed after it (ADR 0383
/// item 99). `before` is the draft from before the change, or none when the
/// change started the draft. `after_xml` and `after_base` are the bytes of the
/// draft and of its base after the change.
///
/// Gives `false`, and changes nothing, when the draft has no later change. The
/// caller then puts back the earlier draft. A draft that went away after the
/// change stays away.
pub(crate) fn undo_draft_change(
    collection: &Collection,
    id: FeedId,
    before: Option<&DraftRow>,
    after_xml: &[u8],
    after_base: &[u8],
) -> Result<bool, PipelineError> {
    let Some(now) = collection.draft(id)? else {
        return Ok(true);
    };
    let read = |bytes: &[u8]| -> Result<Feed, PipelineError> {
        Ok(Feed::read(&Document::parse_bytes(bytes)?)?)
    };
    let (after, current) = (read(after_xml)?, read(&now.draft_xml)?);
    let has_host_work = !collection.draft_operations(id)?.is_empty()
        || collection.draft_feed_move(id)?.is_some()
        || collection.has_draft_feed_delete(id)?
        || crate::audio_replace::has_active(collection, id)?;
    if now.base_xml == after_base
        && same_model_without_entry_identity_or_date(&after, &current)
        && !(before.is_none() && has_host_work)
    {
        // The host can give the same file a new version after the change.
        if let Some(draft) = before
            && draft.base_xml == now.base_xml
            && draft.base_version != now.base_version
        {
            let draft = DraftRow {
                base_version: now.base_version,
                ..draft.clone()
            };
            collection.save_draft(id, &draft)?;
            return Ok(true);
        }
        return Ok(false);
    }
    let earlier = read(before.map_or(after_base, |draft| &draft.draft_xml))?;
    let invalid = |message: String| PipelineError::new(PipelineErrorKind::InvalidModel, message);
    let model = crate::merge::without_change(&earlier, &after, &current).map_err(invalid)?;
    let mut sent: Feed = serde_json::from_value(model).map_err(|e| invalid(e.to_string()))?;
    sent.adopt(&current).map_err(|e| invalid(e.to_string()))?;
    crate::publisher::undo_link_change(&earlier, &after, &mut sent);
    edit_draft(collection, id, |feed| *feed = sent)?;
    Ok(true)
}

/// What a write does to the visibility of a feed.
pub(crate) struct HideChange {
    /// The write hides the feed. The first write of a feed counts, so that
    /// a hidden feed has no active feed grant (ADR 0328 items 2 and 3,
    /// ADR 0299 item 108).
    pub(crate) hides_feed: bool,
    /// The write can announce the feed (ADR 0346 items 4, 6 and 8). A feed
    /// that was never written was not public, so its first hidden write
    /// changes nothing for an app.
    pub(crate) announces: bool,
    /// The write changes the feed file, or the announcement of an earlier
    /// write that hid the feed still waits.
    feed_changed: bool,
}

/// The setting of a feed whose hidden file is on the host with no
/// announcement, because a later step of that write failed.
fn hide_announce_key(id: FeedId) -> String {
    format!("hide_announce_{}", id.0)
}

/// The [`HideChange`] of a write of `draft`, whose draft model is `feed`.
pub(crate) fn hide_change(
    collection: &Collection,
    id: FeedId,
    draft: &DraftRow,
    feed: &Feed,
) -> Result<HideChange, PipelineError> {
    let base_hidden = draft_base_model_from_xml(&draft.base_xml)?.map(|base| base.hidden());
    let hidden = feed.hidden();
    let waits = collection.setting(&hide_announce_key(id))? == Some(serde_json::Value::Bool(true));
    Ok(HideChange {
        hides_feed: hidden && base_hidden != Some(true),
        announces: !hidden || base_hidden == Some(false) || waits,
        feed_changed: waits || draft.base_xml != draft.draft_xml,
    })
}

/// End each active feed grant of a feed that the user retired
/// (ADR 0328 item 3).
fn end_feed_grants(collection: &Collection, id: FeedId, now: u64) -> Result<(), PipelineError> {
    for grant in grant::grants(collection, id)?
        .into_iter()
        .filter(|grant| grant.ended_at.is_none())
    {
        grant::end(
            collection,
            grant.id,
            i64::try_from(now).unwrap_or(i64::MAX),
            "feed_retired",
        )?;
    }
    Ok(())
}

fn draft_base_model_from_xml(bytes: &[u8]) -> Result<Option<Feed>, PipelineError> {
    if bytes.is_empty() {
        return Ok(None);
    }
    Ok(Some(Feed::read(&Document::parse_bytes(bytes)?)?))
}

fn same_model_without_entry_identity_or_date(a: &Feed, b: &Feed) -> bool {
    fn normalized(feed: &Feed) -> Option<serde_json::Value> {
        fn remove_entry_keys(value: &mut serde_json::Value) {
            match value {
                serde_json::Value::Object(object) => {
                    object.remove("key");
                    for child in object.values_mut() {
                        remove_entry_keys(child);
                    }
                }
                serde_json::Value::Array(items) => {
                    for child in items {
                        remove_entry_keys(child);
                    }
                }
                _ => {}
            }
        }

        let mut value = serde_json::to_value(feed).ok()?;
        if let serde_json::Value::Object(object) = &mut value {
            object.remove("last_build_date");
            object.remove("generator");
        }
        remove_entry_keys(&mut value);
        Some(value)
    }

    matches!((normalized(a), normalized(b)), (Some(a), Some(b)) if a == b)
}

/// The draft of a save that changed the feed, with the date and the
/// generator of its base (ADR 0127 item 3, ADR 0265 item 5). `before` is the
/// XML of the draft before the save. The compare ignores `lastBuildDate` and
/// `generator`. When the save changes nothing else, the draft keeps them.
/// The function makes no request and reads no clock.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the draft is not a feed.
pub(crate) fn dated_like_base(draft: DraftRow, before: &[u8]) -> Result<DraftRow, PipelineError> {
    if draft.draft_xml == before {
        return Ok(draft);
    }
    // Each document is parsed one time here, because a podcast can have
    // hundreds of episodes.
    let (draft_stamp, draft_rest) = stamp_and_rest(&draft.draft_xml);
    let (before_stamp, before_rest) = stamp_and_rest(before);
    if draft_rest.is_some() && draft_rest == before_rest {
        return Ok(draft);
    }
    let base_stamp = if draft.base_xml == before {
        before_stamp
    } else {
        Stamp::of(&draft.base_xml)
    };
    with_stamp(draft, &draft_stamp, base_stamp)
}

/// The draft with the `lastBuildDate` and the `generator` of its base, or
/// with no such element when the base has none.
fn with_base_stamp(draft: DraftRow) -> Result<DraftRow, PipelineError> {
    let current = Stamp::of(&draft.draft_xml);
    let base = Stamp::of(&draft.base_xml);
    with_stamp(draft, &current, base)
}

/// The draft with the stamp `wanted`. `current` is the stamp of the draft.
fn with_stamp(draft: DraftRow, current: &Stamp, wanted: Stamp) -> Result<DraftRow, PipelineError> {
    if *current == wanted {
        return Ok(draft);
    }
    changed_draft(draft, |feed| {
        feed.last_build_date = wanted.build_date;
        feed.generator = wanted.generator;
    })
}

/// The channel elements that a write sets for each change: `lastBuildDate`
/// and `generator`.
#[derive(Debug, Default, PartialEq, Eq)]
struct Stamp {
    build_date: Option<String>,
    generator: Option<String>,
}

impl Stamp {
    /// The stamp of feed bytes. Empty for bytes that are not a feed.
    fn of(bytes: &[u8]) -> Self {
        Document::parse_bytes(bytes)
            .ok()
            .and_then(|doc| Feed::read(&doc).ok())
            .map(|mut feed| Self::take(&mut feed))
            .unwrap_or_default()
    }

    /// Remove the stamp from a feed model.
    fn take(feed: &mut Feed) -> Self {
        Self {
            build_date: feed.last_build_date.take(),
            generator: feed.generator.take(),
        }
    }
}

/// The channel `generator` of feed bytes. Gives none for bytes that are not
/// a feed.
fn generator_of(bytes: &[u8]) -> Option<String> {
    let doc = Document::parse_bytes(bytes).ok()?;
    Feed::read(&doc).ok()?.generator
}

/// The `lastBuildDate` of feed bytes. Gives none for bytes that are not a
/// feed.
fn build_date_of(bytes: &[u8]) -> Option<String> {
    let doc = Document::parse_bytes(bytes).ok()?;
    Feed::read(&doc).ok()?.last_build_date
}

/// The feed bytes without the `lastBuildDate` and `generator` elements.
/// Gives none for bytes that are not a feed.
fn without_stamp(bytes: &[u8]) -> Option<Vec<u8>> {
    stamp_and_rest(bytes).1
}

/// The stamp of feed bytes, and the bytes of [`without_stamp`].
fn stamp_and_rest(bytes: &[u8]) -> (Stamp, Option<Vec<u8>>) {
    let Ok(mut doc) = Document::parse_bytes(bytes) else {
        return (Stamp::default(), None);
    };
    let Ok(mut feed) = Feed::read(&doc) else {
        return (Stamp::default(), None);
    };
    let stamp = Stamp::take(&mut feed);
    let rest = feed.write(&mut doc).ok().map(|()| doc.write().into_bytes());
    (stamp, rest)
}

/// True when two feed documents differ at most in `lastBuildDate` and
/// `generator`. Bytes that are not a feed are equal only when they are the
/// same bytes.
fn same_apart_from_stamp(a: &[u8], b: &[u8]) -> bool {
    a == b
        || matches!(
            (without_stamp(a), without_stamp(b)),
            (Some(a), Some(b)) if a == b
        )
}

/// The draft with the change applied, in memory. The draft is not saved.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the draft is not a feed.
fn changed_draft(
    draft: DraftRow,
    change: impl FnOnce(&mut Feed),
) -> Result<DraftRow, PipelineError> {
    try_changed_draft(draft, |feed| {
        change(feed);
        Ok(())
    })
}

fn try_changed_draft(
    mut draft: DraftRow,
    change: impl FnOnce(&mut Feed) -> Result<(), PipelineError>,
) -> Result<DraftRow, PipelineError> {
    let mut doc = Document::parse_bytes(&draft.draft_xml)?;
    let mut feed = Feed::read(&doc)?;
    let current = feed.clone();
    change(&mut feed)?;
    for entry in &mut feed.live_items {
        let before = current.live_items.iter().find(|item| {
            match entry.item.guid.as_deref().filter(|guid| !guid.is_empty()) {
                Some(guid) => item.item.guid.as_deref() == Some(guid),
                None => entry.key().is_some_and(|key| item.key() == Some(key)),
            }
        });
        live::keep_stream_alternate(before.map(|item| &item.value), &mut entry.value);
    }
    sort_changed_recipients(&current, None, &mut feed);
    let hosted = hosted_document(&draft);
    feed.write_hosted(&mut doc, hosted.as_ref())?;
    draft.draft_xml = doc.write().into_bytes();
    Ok(draft)
}

/// Find a draft GUID that differs from the accepted GUID (ADR 0249 item 3).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no readable draft.
pub fn guid_change(
    collection: &Collection,
    id: FeedId,
) -> Result<Option<GuidChange>, PipelineError> {
    guid_change_at(collection, id, &IndexAtAddress::NotAsked)
}

/// Find the first GUID change in the draft, move and address read (ADR 0249 items 3, 8 and 9).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no readable draft.
pub fn guid_change_at(
    collection: &Collection,
    id: FeedId,
    index_at_address: &IndexAtAddress,
) -> Result<Option<GuidChange>, PipelineError> {
    let row = collection.feed(id)?;
    let draft = one_cover(current_draft(collection, id)?)?;
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    Ok(guid_change_of(
        row.known_guid.as_deref(),
        &feed,
        collection
            .draft_feed_move(id)?
            .and_then(|movement| movement.replace),
        index_at_address,
    ))
}

/// Find the GUID that the index holds at a pasted address (ADR 0368 item 18).
/// The GUID of a change that the user confirmed in Review does not count again.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no readable draft.
pub(crate) fn pasted_guid_change(
    collection: &Collection,
    id: FeedId,
    index_at_address: &IndexAtAddress,
) -> Result<Option<GuidChange>, PipelineError> {
    let IndexAtAddress::Read(records) = index_at_address else {
        return Ok(None);
    };
    let confirmed = guid_change(collection, id)?.map(|change| change.known);
    let records = records
        .iter()
        .filter(|(guid, _)| confirmed.as_ref() != Some(guid))
        .cloned()
        .collect();
    let draft = one_cover(current_draft(collection, id)?)?;
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    Ok(guid_change_of(
        None,
        &feed,
        None,
        &IndexAtAddress::Read(records),
    ))
}

pub(crate) fn check_guid_confirmation(
    change: Option<&GuidChange>,
    confirm: Option<&str>,
) -> Result<(), PipelineError> {
    if let Some(change) = change {
        let expected = change
            .title
            .as_deref()
            .filter(|title| !title.trim().is_empty())
            .unwrap_or("CHANGE");
        if confirm.map(str::trim) != Some(expected) {
            return Err(PipelineError::new(
                PipelineErrorKind::GuidChangeUnconfirmed,
                "ADR 0249 item 4: this write changes the feed GUID. Type the feed title to confirm.",
            ));
        }
    }
    Ok(())
}

/// Find the first GUID change in the draft, move and address read (ADR 0249 items 3, 8 and 9).
fn guid_change_of(
    known: Option<&str>,
    feed: &Feed,
    replaces_file: Option<FileMark>,
    index_at_address: &IndexAtAddress,
) -> Option<GuidChange> {
    let new = feed.podcast_guid.as_deref()?;
    if has_placeholder_guid(new) {
        return None;
    }
    if let Some(known) = known
        && new != known
    {
        return Some(GuidChange {
            kind: GuidChangeKind::Feed,
            known: known.to_owned(),
            new: new.to_owned(),
            title: feed.title.clone(),
        });
    }
    if let Some(old) = replaces_file
        .and_then(|mark| mark.guid)
        .filter(|old| !has_placeholder_guid(old) && old != new)
    {
        return Some(GuidChange {
            kind: GuidChangeKind::ReplacedFile,
            known: old,
            new: new.to_owned(),
            title: feed.title.clone(),
        });
    }
    if let IndexAtAddress::Read(records) = index_at_address
        && let Some((old, _)) = records.iter().find(|(old, _)| old != new)
    {
        return Some(GuidChange {
            kind: GuidChangeKind::IndexAddress,
            known: old.clone(),
            new: new.to_owned(),
            title: feed.title.clone(),
        });
    }
    None
}

/// Restore the accepted GUID in the draft (ADR 0249 item 4).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft or its XML is invalid.
pub fn keep_known_guid(collection: &mut Collection, id: FeedId) -> Result<(), PipelineError> {
    let row = collection.feed(id)?;
    let Some(guid) = row.known_guid else {
        return Ok(());
    };
    let draft = current_draft(collection, id)?;
    let changed = changed_draft(draft, |feed| feed.podcast_guid = Some(guid))?;
    collection.save_draft(id, &changed)?;
    Ok(())
}

/// The revision of a draft: a hash of its bytes without `lastBuildDate` and
/// `generator` (ADR 0022 item 5, ADR 0127 item 5, ADR 0265 item 8).
#[must_use]
pub fn revision(draft: &DraftRow) -> String {
    // The date and the generator that a diff sets must not make the
    // revision of the editor stale (ADR 0127 item 5, ADR 0265 item 8).
    match without_stamp(&draft.draft_xml) {
        Some(bytes) => sha256_hex(&[&bytes]),
        None => sha256_hex(&[&draft.draft_xml]),
    }
}

/// True when the draft of a feed is different from the live file that it
/// started from, or when it has a copy or a deletion on a host.
///
/// This check needs no host, and no library: a caller that only shows the
/// draft, such as the editor, does not need either one.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft.
pub fn draft_changed(collection: &Collection, id: FeedId) -> Result<bool, PipelineError> {
    let draft = current_draft(collection, id)?;
    // A copy or a deletion on a host is a change also when the feed XML
    // does not change (ADR 0036 item 12).
    Ok(draft.base_xml != draft.draft_xml
        || !collection.draft_operations(id)?.is_empty()
        || crate::audio_replace::has_active(collection, id)?
        || collection.draft_feed_move(id)?.is_some()
        || collection.has_draft_feed_delete(id)?)
}

/// Tell if a draft differs from its base after the build date is ignored.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft or the draft is not a feed.
pub fn draft_changed_except_build_date(
    collection: &Collection,
    id: FeedId,
) -> Result<bool, PipelineError> {
    changes_feed(&current_draft(collection, id)?)
}

/// The typed model of a draft, and its revision.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft or the draft is not
/// a feed.
pub fn draft_model(collection: &Collection, id: FeedId) -> Result<(Feed, String), PipelineError> {
    let draft = current_draft(collection, id)?;
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    Ok((feed, revision(&draft)))
}

/// Replace the model of a draft with a model that the UI sent (ADR 0022).
///
/// The function finds the source element of each sent entry by its key. It
/// gives a new item a random UUID as its GUID. Gives the new model and its
/// revision.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::StaleRevision`] when `revision` is not the
/// current revision. Gives [`PipelineErrorKind::InvalidModel`] when the
/// sent model breaks a draft rule. The draft then does not change.
pub fn replace_model(
    collection: &Collection,
    id: FeedId,
    sent_revision: &str,
    sent: Feed,
) -> Result<(Feed, String), PipelineError> {
    let draft = current_draft(collection, id)?;
    if revision(&draft) != sent_revision {
        return Err(PipelineError::new(
            PipelineErrorKind::StaleRevision,
            text::message("error-draft-changed", &[]),
        ));
    }
    let (draft, feed) = prepare_model_replacement(draft, sent)?;
    collection.save_draft(id, &draft)?;
    Ok((feed, revision(&draft)))
}

pub(crate) fn prepare_model_replacement(
    mut draft: DraftRow,
    mut sent: Feed,
) -> Result<(DraftRow, Feed), PipelineError> {
    let before_xml = draft.draft_xml.clone();
    let mut doc = Document::parse_bytes(&draft.draft_xml)?;
    let current = Feed::read(&doc)?;
    let invalid = |message: String| PipelineError::new(PipelineErrorKind::InvalidModel, message);
    // The user cannot edit the build date (ADR 0127 item 1) or the
    // generator (ADR 0265 item 1).
    sent.last_build_date.clone_from(&current.last_build_date);
    sent.generator.clone_from(&current.generator);
    sent.adopt(&current).map_err(|e| invalid(e.to_string()))?;
    let hosted = hosted_document(&draft);
    let hosted_feed = hosted.as_ref().and_then(|doc| Feed::read(doc).ok());
    check_draft_feed_type(&current, hosted_feed.as_ref(), &sent)
        .map_err(|message| PipelineError::new(PipelineErrorKind::InvalidModel, message))?;
    if is_podcast(current.medium.as_deref()) {
        prepare_episodes(&current, hosted_feed.as_ref(), &mut sent)?;
    }
    for category in &mut sent.categories {
        if let Some(before) = category.key().and_then(|key| current.categories.get(key))
            && category.text != before.text
            && category.subcategory == before.subcategory
        {
            category.subcategory = None;
        }
    }
    apply_op3(&current, &mut sent);
    keep_identity(&current, &mut sent).map_err(invalid)?;
    for entry in &mut sent.live_items {
        let before = entry.key().and_then(|key| {
            current
                .live_items
                .iter()
                .find(|item| item.key() == Some(key))
        });
        live::keep_stream_alternate(before.map(|item| &item.value), &mut entry.value);
    }
    live::check_live_values(&sent)
        .map_err(|e| PipelineError::new(PipelineErrorKind::InvalidLiveValue, e.to_string()))?;
    keep_track_numbers(&current, &mut sent);
    number_tracks(&current, &mut sent);
    keep_cover_form(&current, &mut sent);
    sort_changed_recipients(&current, hosted_feed.as_ref(), &mut sent);
    keep_explicit_form(&current, hosted_feed.as_ref(), &mut sent);
    apply_pub_date_time(&current, hosted_feed.as_ref(), &mut sent).map_err(invalid)?;
    apply_new_item_dates(&current, &mut sent);
    apply_duration_seconds(&current, hosted_feed.as_ref(), &mut sent);
    keep_key_form(&current, hosted_feed.as_ref(), &mut sent);
    apply_role_group(&current, hosted_feed.as_ref(), &mut sent);
    sent.write_hosted(&mut doc, hosted.as_ref())?;
    draft.draft_xml = doc.write().into_bytes();
    let draft = dated_like_base(draft, &before_xml)?;
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    Ok((draft, feed))
}

/// Apply the OP3 switch to the enclosure of each track (ADR 0076 items 8
/// to 10). A sent `true` adds the prefix of the feed to each enclosure with
/// no prefix. This includes a new track. A sent `false` over a draft
/// `true` removes the prefix from each enclosure. A sent `false` over a
/// draft `false` changes no address. An Undo of the switch sends the earlier
/// addresses. Then a track has the plain form of its draft address, and each
/// sent address stays. The step does not change an alternate
/// enclosure, an image or a live item. A placeholder address gets no
/// prefix (ADR 0122 item 13).
fn apply_op3(current: &Feed, sent: &mut Feed) {
    let guid = current.podcast_guid.as_deref().unwrap_or_default();
    let address = |entry: &Entry<Item>| entry.value.enclosure.as_ref()?.url.clone();
    let prefixed: HashSet<String> = current.items.iter().filter_map(address).collect();
    let earlier_addresses = sent
        .items
        .iter()
        .filter(|entry| entry.key().is_some())
        .filter_map(address)
        .any(|url| !prefixed.contains(&url) && prefixed.contains(op3_prefix(&url, guid).as_str()));
    // An item from Undo can make the switch show off. A new item has no generated GUID at this step.
    let restored_addresses = !sent.op3
        && sent.items.iter().any(|entry| {
            entry.key().is_none()
                && (entry.has_origin() || entry.guid.is_some())
                && entry
                    .enclosure
                    .as_ref()
                    .and_then(|e| e.url.as_deref())
                    .is_none_or(|url| !crate::media::has_op3_prefix(url))
        });
    for entry in &mut sent.items {
        let Some(url) = entry.value.enclosure.as_mut().and_then(|e| e.url.as_mut()) else {
            continue;
        };
        if sent.op3 {
            if !url.is_empty() && !inventory::is_placeholder_address(url) {
                *url = op3_prefix(url, guid);
            }
        } else if current.op3 && !earlier_addresses && !restored_addresses {
            *url = plain_address(url).into_owned();
        }
    }
}

/// Find the source item for an edit or a restoration.
fn source_item<'a>(
    entry: &Entry<Item>,
    current: &'a Feed,
    hosted: Option<&'a Feed>,
) -> Option<&'a Item> {
    entry
        .key()
        .and_then(|key| current.items.get(key))
        .or_else(|| hosted?.items.get(entry.restored_key()?))
        .map(|entry| &entry.value)
}

/// Write `pubDate` for each item and live item (ADR 0371 items 60 and 61).
/// An equal time keeps the draft text. Use RFC 2822 if the sent text gives a different time.
/// A null time permits unreadable text.
fn apply_pub_date_time(
    current: &Feed,
    hosted: Option<&Feed>,
    sent: &mut Feed,
) -> Result<(), String> {
    let items = sent
        .items
        .iter_mut()
        .map(|entry| (source_item(entry, current, hosted), &mut entry.value))
        .chain(sent.live_items.iter_mut().map(|e| {
            (
                e.key()
                    .and_then(|k| current.live_items.get(k))
                    .map(|c| &c.item),
                &mut e.value.item,
            )
        }));
    for (before, item) in items {
        let expected = before.and_then(|c| c.pub_date_time.as_ref());
        let source_time = || {
            item.pub_date
                .as_deref()
                .and_then(crate::datetime::parse_rfc2822)
        };
        if let Some(text) = &item.pub_date_time {
            if Some(text) == expected {
                item.pub_date = before.and_then(|c| c.pub_date.clone());
                continue;
            }
            let moment = crate::datetime::parse_rfc3339(text)
                .ok_or("pub_date_time is not an RFC 3339 time with a zone")?;
            if before.is_none() || source_time() != Some(moment) {
                item.pub_date = Some(crate::datetime::format_rfc2822(moment));
            }
        } else if before.is_none() || source_time().is_some() {
            item.pub_date = None;
        }
    }
    Ok(())
}

/// Give new items a date when the user supplied none.
fn apply_new_item_dates(current: &Feed, sent: &mut Feed) {
    let is_new = |entry: &Entry<Item>| entry.key().is_none() && !entry.has_origin();
    let oldest_first = is_podcast(current.medium.as_deref())
        && sent.items.first().is_some_and(|entry| !is_new(entry));
    let mut new_items: Vec<_> = sent
        .items
        .iter_mut()
        .filter(|entry| is_new(entry) && entry.pub_date.is_none())
        .collect();
    if oldest_first {
        new_items.reverse();
    }
    let Some(now) = i64::try_from(unix_now()).ok() else {
        return;
    };
    let count = i64::try_from(new_items.len()).unwrap_or(0);
    for (index, entry) in new_items.into_iter().enumerate() {
        let age = i64::try_from(index).unwrap_or(count);
        let text = crate::datetime::format_rfc2822(crate::datetime::Moment {
            seconds: now - age,
            offset_minutes: 0,
        });
        entry.value.pub_date = Some(text.clone());
        entry.value.pub_date_time =
            Some(crate::datetime::format_rfc3339(crate::datetime::Moment {
                seconds: now - age,
                offset_minutes: 0,
            }));
    }
}

/// Apply a date repair to the draft (ADR 0304 items 8 and 10).
///
/// # Errors
///
/// Gives a pipeline error when the revision is stale or the repair does not apply.
pub fn repair_date_finding(
    collection: &Collection,
    id: FeedId,
    finding: &crate::feed_check::Finding,
    sent_revision: &str,
) -> Result<DraftRow, PipelineError> {
    let before = current_draft(collection, id)?;
    if revision(&before) != sent_revision {
        return Err(PipelineError::new(
            PipelineErrorKind::StaleRevision,
            text::message("error-draft-changed", &[]),
        ));
    }
    edit_current_draft(collection, id, before, |feed| {
        apply_date_finding(feed, finding).ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::InvalidOperation,
                text::message("error-date-repair", &[]),
            )
        })
    })
}

fn apply_date_finding(feed: &mut Feed, finding: &crate::feed_check::Finding) -> Option<()> {
    use crate::feed_check::RepairKind;

    let field = finding.field.as_deref()?;
    if finding.repair == Some(RepairKind::UseTheReleaseDate) {
        if !field.starts_with("items/") {
            return None;
        }
        let item = date_item(feed, field)?;
        if item.pub_date.is_some() || item.guid != finding.entry {
            return None;
        }
        let release_date = crate::datetime::parse_rfc3339(&feed.release_date()?)?;
        // The first track gets the release date. Each next track is one second older.
        for (index, entry) in feed
            .items
            .iter_mut()
            .filter(|entry| entry.pub_date.is_none())
            .enumerate()
        {
            let age = i64::try_from(index).ok()?;
            let at = crate::datetime::Moment {
                seconds: release_date.seconds - age,
                offset_minutes: release_date.offset_minutes,
            };
            entry.value.pub_date = Some(crate::datetime::format_rfc2822(at));
            entry.value.pub_date_time = Some(crate::datetime::format_rfc3339(at));
        }
        return Some(());
    }
    if finding.repair != Some(RepairKind::CorrectTheDate) {
        return None;
    }
    let correction = finding.url.as_deref()?;
    let (date, time) = if field == "pub_date" && finding.entry.is_none() {
        (&mut feed.pub_date, None)
    } else {
        let item = date_item(feed, field)?;
        if item.guid != finding.entry {
            return None;
        }
        (&mut item.pub_date, Some(&mut item.pub_date_time))
    };
    if crate::datetime::correct_rfc2822(date.as_deref()?).as_deref() != Some(correction) {
        return None;
    }
    *date = Some(correction.to_owned());
    if let Some(time) = time {
        *time = crate::datetime::parse_rfc2822(correction).map(crate::datetime::format_rfc3339);
    }
    Some(())
}

fn date_item<'a>(feed: &'a mut Feed, field: &str) -> Option<&'a mut Item> {
    let (list, path) = field.split_once('/')?;
    let (index, key) = path.split_once('/')?;
    let index = index.parse::<usize>().ok()?;
    match (list, key) {
        ("items", "pub_date") => Some(&mut feed.items.get_mut(index)?.value),
        ("live_items", "item/pub_date") => Some(&mut feed.live_items.get_mut(index)?.value.item),
        _ => None,
    }
}

/// Write `itunes:duration` for each item and live item (ADR 0371 items 12 and 13).
/// An equal value keeps the draft text. Use `HH:MM:SS` if the sent text gives a different value.
/// A null value permits unreadable text.
fn apply_duration_seconds(current: &Feed, hosted: Option<&Feed>, sent: &mut Feed) {
    let items = sent
        .items
        .iter_mut()
        .map(|entry| (source_item(entry, current, hosted), &mut entry.value))
        .chain(sent.live_items.iter_mut().map(|e| {
            (
                e.key()
                    .and_then(|k| current.live_items.get(k))
                    .map(|c| &c.item),
                &mut e.value.item,
            )
        }));
    for (before, item) in items {
        let expected = before.and_then(|c| c.duration_seconds);
        if item.duration_seconds == expected {
            item.duration = before.and_then(|c| c.duration.clone());
        } else if before.is_none()
            || item
                .duration
                .as_deref()
                .and_then(crate::duration::parse_duration)
                != item.duration_seconds
        {
            item.duration = item.duration_seconds.map(crate::duration::format_duration);
        }
    }
}

/// Sort each value block that this save changed, the biggest split first and
/// each fee after the others (ADR 0144 item 5). A block that the save does not
/// change keeps its sequence, because the writer changes only what the user
/// changed (ADR 0012).
fn sort_changed_recipients(current: &Feed, hosted: Option<&Feed>, sent: &mut Feed) {
    sort_changed_blocks(&current.values, &mut sent.values);
    for item in &mut sent.items {
        let old = source_item(item, current, hosted).or_else(|| {
            let guid = item.guid.as_deref().filter(|guid| !guid.is_empty())?;
            current
                .items
                .iter()
                .find(|old| old.guid.as_deref() == Some(guid))
                .map(|entry| &entry.value)
        });
        sort_changed_blocks(
            old.map_or(&[], |old| old.values.as_slice()),
            &mut item.value.values,
        );
    }
    for live in &mut sent.live_items {
        let old = match live.key() {
            Some(key) => current.live_items.get(key),
            None => live
                .item
                .guid
                .as_deref()
                .filter(|guid| !guid.is_empty())
                .and_then(|guid| {
                    current
                        .live_items
                        .iter()
                        .find(|old| old.item.guid.as_deref() == Some(guid))
                }),
        };
        sort_changed_blocks(
            old.map_or(&[], |old| old.item.values.as_slice()),
            &mut live.value.item.values,
        );
    }
}

fn sort_changed_blocks(old: &[Entry<ValueBlock>], sent: &mut [Entry<ValueBlock>]) {
    for (index, block) in sent.iter_mut().enumerate() {
        let same = old.get(index).is_some_and(|old| {
            old.recipients.len() == block.recipients.len()
                && old
                    .recipients
                    .iter()
                    .zip(&block.recipients)
                    .all(|(a, b)| a.value == b.value)
        });
        if !same {
            let split = |r: &Recipient| {
                r.split
                    .as_deref()
                    .and_then(|s| s.trim().parse::<f64>().ok())
                    .unwrap_or(0.0)
            };
            // A stable sort keeps the sequence of equal splits.
            block.value.recipients.sort_by(|a, b| {
                is_fee(a)
                    .cmp(&is_fee(b))
                    .then(split(b).total_cmp(&split(a)))
            });
        }
    }
}

/// Keep the form of the cover when the sent `image` is a new address
/// (ADR 0060 items 3 to 5, ADR 0065 item 6). The step does nothing when
/// `image` does not change. An empty `image` removes `image` and
/// `rss_image`. A feed with only the RSS image keeps only that tag. A feed
/// with both tags gets the address in both tags. Else the address stays in
/// `image`. The step compares the texts as they are.
fn keep_cover_form(current: &Feed, sent: &mut Feed) {
    if sent.image == current.image {
        return;
    }
    let Some(address) = sent.image.clone().filter(|a| !a.is_empty()) else {
        sent.image = None;
        sent.rss_image = None;
        return;
    };
    if current.rss_image.is_none() {
        return;
    }
    let mut rss = sent
        .rss_image
        .take()
        .or_else(|| current.rss_image.clone())
        .unwrap_or_default();
    rss.url = Some(address);
    sent.rss_image = Some(rss);
    if current.image.is_none() {
        sent.image = None;
    }
}

/// Keep the form of each `itunes:explicit` text (ADR 0318 item 19). The UI
/// sends `true` or `false`. A sent value that differs from the draft value
/// becomes `yes` or `no` when the draft value is `yes` or `no` in any letter
/// case, after a trim. A capital first letter of the draft value stays a
/// capital letter. In each other case the sent value stays. A new item has
/// no draft item, so it keeps its sent value.
fn keep_explicit_form(current: &Feed, hosted: Option<&Feed>, sent: &mut Feed) {
    keep_form(current.explicit.as_deref(), &mut sent.explicit);
    for entry in &mut sent.items {
        let before = source_item(entry, current, hosted);
        keep_form(
            before.and_then(|c| c.explicit.as_deref()),
            &mut entry.value.explicit,
        );
    }
}

fn keep_form(draft: Option<&str>, sent: &mut Option<String>) {
    let Some(draft) = draft else { return };
    let Some(value) = sent.as_deref() else { return };
    if value == draft {
        return;
    }
    let word = match value {
        "true" => "yes",
        "false" => "no",
        _ => return,
    };
    let trimmed = draft.trim();
    if !trimmed.eq_ignore_ascii_case("yes") && !trimmed.eq_ignore_ascii_case("no") {
        return;
    }
    let mut word = word.to_owned();
    if trimmed.starts_with(|c: char| c.is_ascii_uppercase()) {
        word[..1].make_ascii_uppercase();
    }
    *sent = Some(word);
}

/// Give each changed Nostr key the `npub` form (ADR 0074 items 4 and 5). A
/// key field is the `npub` of a person of the channel, of an item or of a
/// live item, or the text of a channel `podcast:txt` with `purpose` `npub`.
/// A value that equals the value of the same entry in the draft does not
/// change. A new entry has no draft value. For each other value,
/// [`npub_text`] gives the new value. When it gives `None`, the value stays
/// as the user typed it, and `Feed::bad_keys` lists it.
fn keep_key_form(current: &Feed, hosted: Option<&Feed>, sent: &mut Feed) {
    fn form(before: Option<&str>, value: &mut String) {
        if before == Some(value.as_str()) {
            return;
        }
        if let Some(npub) = npub_text(value) {
            *value = npub;
        }
    }
    fn persons(before: Option<&[Entry<Person>]>, sent: &mut [Entry<Person>]) {
        for entry in sent {
            let old = entry
                .key()
                .and_then(|k| before.and_then(|list| list.get(k)))
                .and_then(|p| p.npub.as_deref());
            if let Some(value) = entry.value.npub.as_mut() {
                form(old, value);
            }
        }
    }
    persons(Some(&current.persons), &mut sent.persons);
    for entry in &mut sent.txts {
        if entry.value.purpose.as_deref() != Some("npub") {
            continue;
        }
        let old = entry
            .key()
            .and_then(|k| current.txts.get(k))
            .map(|t| t.value.value.as_str());
        form(old, &mut entry.value.value);
    }
    for entry in &mut sent.items {
        let before = source_item(entry, current, hosted);
        persons(
            before.map(|i| i.persons.as_slice()),
            &mut entry.value.persons,
        );
    }
    for entry in &mut sent.live_items {
        let before = entry.key().and_then(|k| current.live_items.get(k));
        persons(
            before.map(|l| l.item.persons.as_slice()),
            &mut entry.value.item.persons,
        );
    }
}

/// Write the role and the group of a credit with a role of the list
/// (ADR 0112 item 4). The step acts on a new credit, and on a credit whose
/// `role` or `group` differs from the credit with the same key in the draft.
/// For such a credit with a role of the list, a sent group that is a group
/// of the role stays. Else the group is the first group of the role. The
/// role and the group become lowercase text. A credit with a role that is
/// not of the list keeps its role and its group, in lowercase text
/// (ADR 0112 item 5). A credit that does not change keeps
/// its bytes. The step applies to the channel, to each item and to each
/// live item.
fn apply_role_group(current: &Feed, hosted: Option<&Feed>, sent: &mut Feed) {
    fn persons(before: Option<&[Entry<Person>]>, sent: &mut [Entry<Person>]) {
        for entry in sent {
            let old = entry
                .key()
                .and_then(|k| before.and_then(|list| list.get(k)));
            if old.is_some_and(|o| o.role == entry.value.role && o.group == entry.value.group) {
                continue;
            }
            let Some(role) = entry.value.role.as_deref() else {
                continue;
            };
            let group = entry.value.group.as_deref().unwrap_or_default();
            // A role that is not of the list keeps its text and its group,
            // in the form of the wire (ADR 0112 item 5).
            let Some(group) = roles::group_of_role(role, group) else {
                let role = roles::wire(role);
                let group = entry.value.group.as_deref().map(roles::wire);
                entry.value.role = Some(role);
                entry.value.group = group;
                continue;
            };
            let (role, group) = (roles::wire(role), roles::wire(group.name));
            entry.value.role = Some(role);
            entry.value.group = Some(group);
        }
    }
    persons(Some(&current.persons), &mut sent.persons);
    for entry in &mut sent.items {
        let before = source_item(entry, current, hosted);
        persons(
            before.map(|i| i.persons.as_slice()),
            &mut entry.value.persons,
        );
    }
    for entry in &mut sent.live_items {
        let before = entry.key().and_then(|k| current.live_items.get(k));
        persons(
            before.map(|l| l.item.persons.as_slice()),
            &mut entry.value.item.persons,
        );
    }
}

fn same_item_sequence(current: &Feed, sent: &Feed) -> bool {
    sent.items.len() == current.items.len()
        && sent
            .items
            .iter()
            .enumerate()
            .all(|(i, e)| e.key() == Some(i))
}

/// Apply the podcast and playlist rules to the sent model (ADR 0380).
///
/// A playlist can get back a duplicate track of the hosted feed, because
/// Undo restores a removed entry (ADR 0375 item 5).
fn check_draft_feed_type(
    current: &Feed,
    hosted: Option<&Feed>,
    sent: &Feed,
) -> Result<(), Message> {
    if is_podcast(current.medium.as_deref()) {
        if !sent.items.iter().filter_map(Entry::key).is_sorted() {
            return Err(text::message("error-episode-sequence", &[]));
        }
        if sent.publisher != current.publisher {
            return Err("You cannot change the publisher link of a podcast.".into());
        }
    }
    if current
        .medium
        .as_deref()
        .is_some_and(|medium| medium.eq_ignore_ascii_case("musicL"))
    {
        if sent.items.iter().any(|entry| entry.key().is_none()) {
            return Err("You cannot add an item to a playlist.".into());
        }
        if sent.live_items.iter().any(|entry| entry.key().is_none()) {
            return Err("You cannot add a liveItem to a playlist.".into());
        }
        let current_counts = playlist_track_counts(&current.remote_items);
        let hosted_counts = hosted
            .map(|feed| playlist_track_counts(&feed.remote_items))
            .unwrap_or_default();
        for (pair, count) in playlist_track_counts(&sent.remote_items) {
            let present = [&current_counts, &hosted_counts]
                .into_iter()
                .filter_map(|counts| counts.get(&pair).copied())
                .fold(1, usize::max);
            if count > present {
                return Err(
                    "A playlist cannot add a track with the same feedGuid and itemGuid.".into(),
                );
            }
        }
    }
    Ok(())
}

/// Restore source elements and apply edits to episode fields.
fn prepare_episodes(
    current: &Feed,
    hosted: Option<&Feed>,
    sent: &mut Feed,
) -> Result<(), PipelineError> {
    use crate::feed::episode::match_episodes;

    fn maps(items: &[serde_json::Value]) -> Vec<&serde_json::Map<String, serde_json::Value>> {
        items
            .iter()
            .filter_map(serde_json::Value::as_object)
            .collect()
    }

    let source = hosted.map_or(&[][..], |feed| feed.items.as_slice());
    let values = |items: &[Entry<Item>]| {
        items
            .iter()
            .map(|item| serde_json::to_value(item).expect("an episode serializes"))
            .collect::<Vec<_>>()
    };
    let source_values = values(source);
    let source_maps = maps(&source_values);
    let current_matches = match_episodes(&source_maps, &maps(&values(&current.items)));
    let sent_matches = if sent.items.iter().any(|item| item.key().is_none()) {
        match_episodes(&source_maps, &maps(&values(&sent.items)))
    } else {
        vec![None; sent.items.len()]
    };
    let used: HashSet<_> = current_matches.iter().flatten().copied().collect();
    let current_guids: HashSet<_> = current
        .items
        .iter()
        .filter_map(|item| item.guid.as_deref())
        .collect();
    let mut source_order = Vec::new();
    let mut restored = false;
    for (entry, found) in sent.items.iter_mut().zip(sent_matches) {
        if let Some(key) = entry.key() {
            let base = current_matches[key].map(|index| &source[index]);
            source_order.extend(current_matches[key]);
            apply_episode_fields(entry, Some(&current.items[key]), base)?;
        } else if let Some(index) = found.filter(|index| !used.contains(index)) {
            let base = &source[index];
            source_order.push(index);
            restored = true;
            entry.restore_episode(base);
            entry.value.restore_lists(&base.value);
            apply_episode_fields(entry, Some(base), Some(base))?;
        } else {
            if entry
                .guid
                .as_deref()
                .is_some_and(|guid| current_guids.contains(guid))
            {
                return Err(PipelineError::new(
                    PipelineErrorKind::InvalidModel,
                    text::message("error-episode-identity", &[]),
                ));
            }
            apply_episode_fields(entry, None, None)?;
        }
    }
    if restored && !source_order.into_iter().is_sorted() {
        return Err(PipelineError::new(
            PipelineErrorKind::InvalidModel,
            text::message("error-episode-sequence", &[]),
        ));
    }
    Ok(())
}

/// Apply the same two-element rule to an episode number and a season number.
fn episode_number(
    edit: Option<&str>,
    sent: [Option<&str>; 2],
    before: [Option<&str>; 2],
    base: Option<[Option<&str>; 2]>,
    error: fn() -> Message,
) -> Result<Option<[Option<String>; 2]>, PipelineError> {
    if edit.is_none() && (sent == before || base == Some(sent)) {
        return Ok(None);
    }
    let changed = edit.or_else(|| {
        if sent[0] == before[0] {
            sent[1]
        } else {
            sent[0]
        }
    });
    let number = changed.map(str::trim).filter(|value| !value.is_empty());
    if number.is_some_and(|value| {
        !value.bytes().all(|byte| byte.is_ascii_digit()) || !value.bytes().any(|byte| byte != b'0')
    }) {
        return Err(PipelineError::new(PipelineErrorKind::InvalidModel, error()));
    }
    Ok(Some(before.map(|value| {
        number
            .filter(|_| value.is_some() || before == [None, None])
            .map(str::to_owned)
    })))
}

fn episode_numbers(item: &Item) -> [Option<&str>; 2] {
    [item.episode.as_deref(), item.itunes_episode.as_deref()]
}

fn season_numbers(item: &Item) -> [Option<&str>; 2] {
    [
        item.season.as_ref().map(|season| season.value.as_str()),
        item.itunes_season.as_deref(),
    ]
}

fn apply_episode_fields(
    item: &mut Item,
    before: Option<&Entry<Item>>,
    base: Option<&Entry<Item>>,
) -> Result<(), PipelineError> {
    let episode_edit = item.episode_number_edit.take();
    if let Some([episode, itunes_episode]) = episode_number(
        episode_edit.as_deref(),
        episode_numbers(item),
        before.map_or([None, None], |entry| episode_numbers(entry)),
        base.map(|entry| episode_numbers(entry)),
        || text::message("error-episode-number", &[]),
    )? {
        item.episode = episode;
        item.itunes_episode = itunes_episode;
    }
    let season_edit = item.season_number_edit.take();
    let mut old_season = before.map_or([None, None], |entry| season_numbers(entry));
    let mut base_season = base.map(|entry| season_numbers(entry));
    let mut sent_season = season_numbers(item);
    let name = item.season.as_ref().and_then(|season| season.name.clone());
    if old_season[0].is_none() && sent_season[0] == Some("") {
        sent_season[0] = None;
    }
    // Undo of a name can remove the element that copied the iTunes number.
    if season_edit.is_none()
        && item.season.is_none()
        && old_season[1].is_some()
        && old_season[0] == old_season[1]
        && before.is_some_and(|entry| entry.season.as_ref().is_some_and(|s| s.name.is_some()))
    {
        old_season[0] = None;
    }
    if name.is_some()
        && let Some([None, Some(number)]) = base_season
        && sent_season == [Some(number), Some(number)]
    {
        base_season = Some(sent_season);
    }
    if let Some([podcast, itunes]) = episode_number(
        season_edit.as_deref(),
        sent_season,
        old_season,
        base_season,
        || text::message("error-season-number", &[]),
    )? {
        item.season = if podcast.is_some() || name.is_some() {
            Some(crate::feed::Season {
                value: podcast.unwrap_or_default(),
                name,
            })
        } else {
            None
        };
        item.itunes_season = itunes;
    }
    if old_season[0].is_none()
        && let (Some(season), Some(number)) = (&mut item.season, &item.itunes_season)
        && season.name.is_some()
        && season.value.is_empty()
    {
        season.value.clone_from(number);
    }
    let old_type = before.and_then(|entry| entry.itunes_episode_type.as_deref());
    let new_type = item.itunes_episode_type.as_deref();
    if new_type != old_type
        && base.is_none_or(|entry| new_type != entry.itunes_episode_type.as_deref())
    {
        match new_type {
            Some("full") if old_type.is_none() => item.itunes_episode_type = None,
            None | Some("full" | "trailer" | "bonus") => {}
            Some(_) => {
                return Err(PipelineError::new(
                    PipelineErrorKind::InvalidModel,
                    text::message("error-episode-type", &[]),
                ));
            }
        }
    }
    Ok(())
}

fn playlist_track_counts(items: &[Entry<RemoteItem>]) -> HashMap<(String, &str), usize> {
    let mut counts = HashMap::new();
    for item in items {
        if let (Some(feed), Some(track)) = (item.feed_guid.as_deref(), item.item_guid.as_deref()) {
            *counts
                .entry((feed.trim().to_ascii_lowercase(), track))
                .or_default() += 1;
        }
    }
    counts
}

/// Give each track and each live item its number from the draft. The editor
/// has no field for a track number, thus a different sent number is not an
/// edit of the user. A merge does not use this function, because the user can
/// select a number there (ADR 0370 item 43).
fn keep_track_numbers(current: &Feed, sent: &mut Feed) {
    fn keep(source: &Item, item: &mut Item) {
        item.episode.clone_from(&source.episode);
        item.itunes_episode.clone_from(&source.itunes_episode);
        item.itunes_season.clone_from(&source.itunes_season);
        item.itunes_episode_type
            .clone_from(&source.itunes_episode_type);
    }
    let clear_new_fields = |item: &mut Item| {
        item.itunes_season = None;
        item.itunes_episode_type = None;
    };
    if !is_podcast(current.medium.as_deref()) {
        for entry in &mut sent.items {
            if let Some(source) = entry.key().and_then(|key| current.items.get(key)) {
                keep(source, &mut entry.value);
            } else {
                clear_new_fields(&mut entry.value);
            }
        }
    }
    for entry in &mut sent.live_items {
        if let Some(source) = entry.key().and_then(|key| current.live_items.get(key)) {
            keep(&source.item, &mut entry.value.item);
        } else {
            clear_new_fields(&mut entry.value.item);
        }
    }
}

/// Give each track its position as its `podcast:episode` and its
/// `itunes:episode` when the sent model changes the sequence of the tracks
/// (ADR 0371 item 17). A `pubDate` does not change.
fn number_tracks(current: &Feed, sent: &mut Feed) {
    if is_podcast(current.medium.as_deref()) || same_item_sequence(current, sent) {
        return;
    }
    for (number, item) in (1_usize..).zip(sent.items.iter_mut()) {
        item.episode = Some(number.to_string());
        item.itunes_episode = Some(number.to_string());
    }
}

/// Refuse a change of an existing GUID, and give each new item a GUID
/// (ADR 0008, ADR 0022 items 7 and 8).
fn keep_identity(current: &Feed, sent: &mut Feed) -> Result<(), String> {
    if current.podcast_guid.is_some() && sent.podcast_guid != current.podcast_guid {
        return Err("the feed GUID does not change through the editor".to_owned());
    }
    let items = sent
        .items
        .iter_mut()
        .filter(|entry| entry.key().is_some() || !entry.has_origin())
        .map(|e| {
            (
                e.key().and_then(|k| current.items.get(k)).map(|c| &c.guid),
                &mut e.value,
            )
        })
        .chain(sent.live_items.iter_mut().map(|e| {
            (
                e.key()
                    .and_then(|k| current.live_items.get(k))
                    .map(|c| &c.item.guid),
                &mut e.value.item,
            )
        }));
    for (before, item) in items {
        match before {
            Some(Some(guid)) if item.guid.as_ref() != Some(guid) => {
                return Err(format!(
                    "the item GUID {guid} does not change through the editor"
                ));
            }
            None if item.guid.as_deref().is_none_or(|g| g.trim().is_empty()) => {
                item.guid = Some(uuid::Uuid::new_v4().to_string());
            }
            Some(_) | None => {}
        }
    }
    Ok(())
}

/// The path of an imported file in the release folder of a feed file
/// (ADR 0032 item 4). The folder has the name of the feed file with no
/// extension: `album/my-album.xml` and `01 A.mp3` give
/// `album/my-album/01 A.mp3`.
#[must_use]
pub fn release_path(feed_path: &str, file_name: &str) -> String {
    let (parent, file) = feed_path
        .rsplit_once('/')
        .map_or(("", feed_path), |(parent, file)| (parent, file));
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    if parent.is_empty() {
        format!("{stem}/{file_name}")
    } else {
        format!("{parent}/{stem}/{file_name}")
    }
}

/// The result of a compare of a file on the host with a local file, for an
/// import that may reuse the file on the host (ADR 0034).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostFile {
    /// No file is at the path on the host.
    Absent,
    /// The file on the host has the same SHA-256 as the local file.
    Same,
    /// The file on the host has a different SHA-256 than the local file.
    Different,
}

/// Compare the file at `path` on the host with the local file at `local`, by
/// the SHA-256 of each (ADR 0034).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the read of the host file fails, or
/// `local` cannot be read.
pub fn host_file_matches(
    connector: &dyn Connector,
    path: &str,
    local: &Path,
) -> Result<HostFile, PipelineError> {
    let Some(hosted) = connector.read(path)? else {
        return Ok(HostFile::Absent);
    };
    let local_bytes = std::fs::read(local).map_err(|error| {
        PipelineError::new(
            PipelineErrorKind::Connector,
            format!("{}: cannot read the local file: {error}", local.display()),
        )
    })?;
    if sha256_hex(&[&hosted.bytes]) == sha256_hex(&[&local_bytes]) {
        Ok(HostFile::Same)
    } else {
        Ok(HostFile::Different)
    }
}

/// Each address that the draft gives for the channel, for a track or for a
/// live item: the `url` of an enclosure, the `uri` of a `podcast:source`,
/// the `url` of the channel `image`, or the `href` of `itunes:image` of the
/// channel or of an item (ADR 0032 item 10, ADR 0033 item 7, ADR 0036
/// item 7 and item 10, ADR 0060). The enclosure of a live item is its
/// stream. A live show has no recording (ADR 0308 item 1).
#[must_use]
pub fn feed_addresses(feed: &Feed) -> Vec<Cow<'_, str>> {
    let mut urls: Vec<Cow<'_, str>> = Vec::new();
    urls.extend(feed.image.as_deref().map(plain_address));
    urls.extend(
        feed.images
            .iter()
            .filter_map(|image| image.value.href.as_deref())
            .map(plain_address),
    );
    urls.extend(
        feed.rss_image
            .as_ref()
            .and_then(|i| i.url.as_deref())
            .map(plain_address),
    );
    let items = feed.items.iter().map(|entry| &entry.value);
    let live_items = feed.live_items.iter().map(|entry| &entry.value.item);
    for item in items.chain(live_items) {
        urls.extend(
            item.enclosure
                .as_ref()
                .and_then(|enclosure| enclosure.url.as_deref())
                .map(plain_address),
        );
        urls.extend(item.image.as_deref().map(plain_address));
        urls.extend(
            item.images
                .iter()
                .filter_map(|image| image.value.href.as_deref())
                .map(plain_address),
        );
        urls.extend(
            item.transcripts
                .iter()
                .filter_map(|transcript| transcript.value.url.as_deref())
                .map(plain_address),
        );
        for enclosure in &item.alternate_enclosures {
            for source in &enclosure.sources {
                urls.extend(source.uri.as_deref().map(plain_address));
            }
        }
    }
    urls
}

/// What [`set_build_date`] did for the build date of a draft (ADR 0127).
/// It is data only. The UI shows the texts.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct BuildDateState {
    /// True when the draft has a new date: the function set it, or a diff
    /// set it earlier.
    pub set: bool,
    /// True when no server answered and the draft has a change with no new
    /// date (item 8).
    pub no_server: bool,
    /// The date of the base, when it is later than the checked time and
    /// stays (item 11).
    pub later_base: Option<String>,
    /// The seconds that the computer clock is ahead of the checked time,
    /// when that is more than 5 minutes (item 12).
    pub clock_ahead_seconds: Option<i64>,
}

/// True when the draft differs from its base in more than the date and the
/// generator. The diff applies `one_cover`, so the compare does too.
fn changes_feed(draft: &DraftRow) -> Result<bool, PipelineError> {
    let covered = one_cover(draft.clone())?;
    Ok(!same_apart_from_stamp(
        &covered.draft_xml,
        &covered.base_xml,
    ))
}

/// True when [`set_build_date`] needs a checked time for the draft of a
/// feed: the draft has a change and no new date yet. A route asks the
/// servers only then (ADR 0127 items 4, 5 and 13).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft or the draft is not
/// a feed.
pub fn needs_build_date(collection: &Collection, id: FeedId) -> Result<bool, PipelineError> {
    let stored = current_draft(collection, id)?;
    Ok(changes_feed(&stored)?
        && build_date_of(&stored.draft_xml) == build_date_of(&stored.base_xml))
}

/// Set the build date and the generator of the draft of a feed before its
/// diff (ADR 0127 items 4 to 11, ADR 0265 items 6 and 7). The function sets
/// the generator to [`GENERATOR`] for each change, also with `checked` of
/// `None`. It sets the date one time for a change:
///
/// - A draft that differs from its base only in the date gets none (items 2
///   and 6).
/// - A draft with a date that differs from the date of its base keeps it
///   (item 5).
/// - With `checked` of `None`, the draft keeps the date of its base
///   (item 8).
/// - Otherwise the date follows [`new_build_date`].
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft, the draft is not a
/// feed, or the collection fails.
pub fn set_build_date(
    collection: &Collection,
    id: FeedId,
    checked: Option<CheckedTime>,
) -> Result<BuildDateState, PipelineError> {
    let mut stored = current_draft(collection, id)?;
    if !changes_feed(&stored)? {
        return Ok(BuildDateState::default());
    }
    // The generator needs no clock and no server (ADR 0265 items 6 and 7).
    // The draft is saved only when the tag changes.
    if generator_of(&stored.draft_xml).as_deref() != Some(GENERATOR) {
        stored = changed_draft(stored, |feed| feed.generator = Some(GENERATOR.to_owned()))?;
        collection.save_draft(id, &stored)?;
    }
    let base_date = build_date_of(&stored.base_xml);
    let notice = checked
        .filter(CheckedTime::clock_notice)
        .map(|checked| checked.computer_ahead_seconds);
    let state = BuildDateState {
        clock_ahead_seconds: notice,
        ..BuildDateState::default()
    };
    if build_date_of(&stored.draft_xml) != base_date {
        return Ok(BuildDateState { set: true, ..state });
    }
    let Some(checked) = checked else {
        return Ok(BuildDateState {
            no_server: true,
            ..BuildDateState::default()
        });
    };
    match new_build_date(base_date.as_deref(), checked) {
        BuildDateOutcome::Write(text) => {
            let dated = changed_draft(stored, |feed| feed.last_build_date = Some(text))?;
            collection.save_draft(id, &dated)?;
            Ok(BuildDateState { set: true, ..state })
        }
        BuildDateOutcome::KeepEqual => Ok(state),
        BuildDateOutcome::KeepLater { base } => Ok(BuildDateState {
            later_base: Some(base),
            ..state
        }),
    }
}

/// The diff between the live file at the start of the draft and the draft,
/// with each host operation that the write would do (ADR 0036 item 14).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft.
pub fn diff(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: FeedId,
) -> Result<Diff, PipelineError> {
    diff_at(collection, hosts, library, id, unix_now())
}

/// Give the diff and check each changed live stream (ADR 0187 item 1).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed, host or library cannot be read.
pub fn diff_checked(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    streams: &dyn crate::stream::StreamCheck,
    id: FeedId,
    language: Language,
) -> Result<Diff, PipelineError> {
    diff_checked_at(
        collection,
        hosts,
        library,
        streams,
        id,
        unix_now(),
        language,
    )
}

/// The time of the computer, in seconds after the Unix epoch.
fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn feed_build_seconds(bytes: &[u8]) -> Option<i64> {
    let document = Document::parse_bytes(bytes).ok()?;
    let feed = Feed::read(&document).ok()?;
    crate::datetime::parse_rfc2822(feed.last_build_date.as_deref()?).map(|moment| moment.seconds)
}

fn hosted_change_seconds(bytes: &[u8], last_modified: Option<i64>) -> Option<i64> {
    feed_build_seconds(bytes).or(last_modified)
}

/// The conflict of a hosted file that changed after the draft started, with
/// its two times (ADR 0370 item 40). `file` has the bytes and the
/// `Last-Modified` time.
pub(crate) fn hosted_conflict(
    collection: &Collection,
    id: FeedId,
    message: impl Into<Message>,
    file: Option<(&[u8], Option<i64>)>,
) -> Result<PipelineError, CollectionError> {
    let mut error = PipelineError::new(PipelineErrorKind::Conflict, message);
    if let Some((bytes, last_modified)) = file {
        error.conflict_times = Some((
            collection.draft_started_at(id)?,
            hosted_change_seconds(bytes, last_modified),
        ));
    }
    Ok(error)
}

/// Read the current feed identity and title (ADR 0246 item 5).
pub(crate) fn feed_identity(
    collection: &Collection,
    row: &FeedRow,
) -> Result<(Option<String>, Option<String>), PipelineError> {
    if collection.draft(row.id)?.is_some() {
        let (feed, _) = draft_model(collection, row.id)?;
        Ok((feed.podcast_guid, feed.title.or_else(|| row.title.clone())))
    } else {
        Ok((row.podcast_guid.clone(), row.title.clone()))
    }
}

/// Correct old links in one draft and save the diff (ADR 0247 item 9).
///
/// # Errors
///
/// Gives an error when the draft, target identity, or feed XML cannot be read.
pub fn correct_draft_old_links(
    collection: &Collection,
    id: FeedId,
    targets: &[crate::feed_check::LinkTarget],
) -> Result<usize, PipelineError> {
    let draft = current_draft(collection, id)?;
    let base_xml = draft.base_xml.clone();
    let mut model = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    let count = crate::feed_check::correct_old_links(&mut model, targets, None);
    if count == 0 {
        return Ok(0);
    }
    let changed = dated_like_base(
        changed_draft(draft, |feed| {
            let _ = crate::feed_check::correct_old_links(feed, targets, None);
        })?,
        &base_xml,
    )?;
    collection.save_draft(id, &changed)?;
    Ok(count)
}

/// Name linked feeds in the review (ADR 0246 item 5).
fn name_review_links(
    collection: &Collection,
    fields: &mut [crate::review::FieldGroup],
) -> Result<(), PipelineError> {
    if !fields
        .iter()
        .flat_map(|group| &group.changes)
        .any(|change| {
            !change.remote_item_has_title
                && (change.remote_item_guid.is_some() || change.remote_item_url.is_some())
        })
    {
        return Ok(());
    }
    let feed_rows = collection.feeds()?;
    let mut titles_by_guid = HashMap::new();
    let mut titles_by_url = HashMap::new();
    for row in &feed_rows {
        let (guid, title) = feed_identity(collection, row)?;
        if let (Some(guid), Some(title)) = (guid, title.as_ref()) {
            titles_by_guid.insert(guid, title.clone());
        }
        if let (Some(url), Some(title)) = (row.public_url.as_ref(), title.as_ref()) {
            titles_by_url.insert(url.clone(), title.clone());
        }
    }
    for change in fields.iter_mut().flat_map(|group| &mut group.changes) {
        if change.remote_item_has_title {
            continue;
        }
        let title = change
            .remote_item_guid
            .as_ref()
            .and_then(|guid| titles_by_guid.get(guid))
            .or_else(|| {
                change
                    .remote_item_guid
                    .is_none()
                    .then(|| {
                        change
                            .remote_item_url
                            .as_ref()
                            .and_then(|url| titles_by_url.get(url))
                    })
                    .flatten()
            });
        if let Some(title) = title {
            change.entry = Some(title.clone());
        }
    }
    Ok(())
}

/// The same as [`diff`], with the time `now` in seconds after the Unix
/// epoch. The diff gives the planned Nostr events of each host. The
/// collection keeps the plan time, so that a later diff of the same ID
/// gives the same events (ADR 0050 item 10).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft, or a host cannot
/// plan its events.
pub fn diff_at(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: FeedId,
    now: u64,
) -> Result<Diff, PipelineError> {
    diff_planned(
        collection,
        hosts,
        library,
        id,
        now,
        false,
        None,
        Language::En,
    )
}

/// The same as [`diff`], with the names in `language`.
pub(crate) fn diff_in(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: FeedId,
    language: Language,
) -> Result<Diff, PipelineError> {
    diff_planned(
        collection,
        hosts,
        library,
        id,
        unix_now(),
        false,
        None,
        language,
    )
}

/// The same as [`diff_checked`], with the time `now` in seconds after the
/// Unix epoch.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed, host or library cannot be read.
pub fn diff_checked_at(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    streams: &dyn crate::stream::StreamCheck,
    id: FeedId,
    now: u64,
    language: Language,
) -> Result<Diff, PipelineError> {
    diff_planned(
        collection,
        hosts,
        library,
        id,
        now,
        false,
        Some(streams),
        language,
    )
}

/// Give the addresses of live streams that the draft adds or changes.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft or cannot be read.
pub fn changed_live_stream_urls(
    collection: &Collection,
    id: FeedId,
) -> Result<Vec<String>, PipelineError> {
    let draft = one_cover(current_draft(collection, id)?)?;
    let base = Document::parse_bytes(&draft.base_xml)
        .ok()
        .and_then(|document| Feed::read(&document).ok())
        .unwrap_or_default();
    let next = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    Ok(changed_live_items(&base, &next)
        .filter_map(|entry| {
            entry
                .value
                .item
                .enclosure
                .as_ref()
                .and_then(|enclosure| enclosure.url.as_deref())
                .map(str::trim)
                .filter(|url| !url.is_empty())
                .map(str::to_owned)
        })
        .collect())
}

/// The diff of a granted write. No person reads it, thus its texts are in
/// English.
fn granted_diff(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: FeedId,
    now: u64,
) -> Result<Diff, PipelineError> {
    diff_planned(
        collection,
        hosts,
        library,
        id,
        now,
        true,
        None,
        Language::En,
    )
}

/// The diff of a draft. `granted` is true for the diff of a granted write,
/// which has its own plan of announcements (ADR 0136 item 6).
#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "the function puts the parts of one diff together"
)]
fn diff_planned(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: FeedId,
    now: u64,
    granted: bool,
    streams: Option<&dyn crate::stream::StreamCheck>,
    language: Language,
) -> Result<Diff, PipelineError> {
    ensure_manual_self_link(collection, hosts, id)?;
    let feed_row = collection.feed(id)?;
    let draft = current_draft(collection, id)?;
    let draft = if granted { draft } else { one_cover(draft)? };
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    let (operations, blocked) = if granted {
        (Vec::new(), Vec::new())
    } else {
        host_operations(
            collection, library, hosts, &feed_row, &feed, false, language,
        )?
    };
    let feed_move = feed_move(collection, hosts, &feed_row)?;
    let mut extra = operation_bytes(collection, hosts, &operations)?;
    extra.extend(feed_move_bytes(feed_move.as_ref()));
    let (announcements, announce_skip) = plan_announcements(
        collection,
        hosts,
        &feed_row,
        feed_move.as_ref(),
        &operations,
        &hide_change(collection, id, &draft, &feed)?,
        granted,
    )?;
    extra.extend(announce_bytes(&announcements, announce_skip));
    let grants = Vec::new();
    let files = upload_files(collection, &operations)?;
    let diff_id = diff_id(&draft, &extra);
    let changes = host_changes(
        collection,
        library,
        &feed_row,
        &draft,
        &operations,
        feed_move.as_ref(),
    )?;
    let plan_time = match collection.signing_plan(id)? {
        Some((kept_id, plan_time))
            if kept_id == diff_id.as_str()
                && plan_time + PLAN_LIFETIME - PLAN_REUSE_MARGIN > now =>
        {
            plan_time
        }
        _ => {
            collection.put_signing_plan(id, diff_id.as_str(), now)?;
            now
        }
    };
    let mut events = Vec::new();
    for (connector_id, host_changes) in &changes {
        for planned in hosts
            .get(*connector_id)?
            .plan_events(host_changes, plan_time)?
        {
            events.push(DiffEvent {
                connector_id: *connector_id,
                user_signs: planned.user_signs,
                event: planned.event,
            });
        }
    }
    let base = String::from_utf8_lossy(&draft.base_xml);
    let new = String::from_utf8_lossy(&draft.draft_xml);
    let unified = TextDiff::from_lines(base.as_ref(), new.as_ref())
        .unified_diff()
        .context_radius(3)
        .header("live", "draft")
        .to_string();
    let mut review = crate::review::review(&draft.base_xml, &draft.draft_xml);
    name_review_links(collection, &mut review.fields)?;
    let stream_problems = streams.map_or_else(Vec::new, |streams| {
        changed_stream_problems(&draft.base_xml, &draft.draft_xml, streams, language)
    });
    let folder_upload = crate::manual_upload::folder_destination(collection, hosts, id)?;
    Ok(Diff {
        audio_replacements: crate::audio_replace::active(collection, id, &feed)?
            .into_iter()
            .map(|mark| mark.path)
            .collect(),
        host_address_move: if collection.draft_feed_move(id)?.is_some() {
            crate::address::pending_host_address_move(collection, id)?
        } else {
            None
        },
        id: diff_id,
        unified,
        changed: draft.base_xml != draft.draft_xml,
        files,
        operations,
        blocked,
        feed_move,
        announcements,
        folder_upload,
        announce_skip,
        events,
        grants,
        fields: review.fields,
        lines: review.lines,
        uncovered: review.uncovered,
        replaced_generator: review.replaced_generator,
        stream_problems,
    })
}

/// Set the self link before Review when a manual host keeps its verified address.
///
/// # Errors
///
/// Gives a pipeline error when Studio cannot read the host or change the draft.
pub fn ensure_manual_self_link(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
) -> Result<(), PipelineError> {
    let row = collection.feed(id)?;
    let Some(connector_id) = row.connector_id else {
        return Ok(());
    };
    let connector = collection.connector(connector_id)?;
    if connector.kind != crate::connector::MANUAL_KIND {
        return Ok(());
    }
    let config: crate::connector::ManualHostConfig = serde_json::from_str(&connector.config)
        .map_err(|_| {
            PipelineError::new(
                PipelineErrorKind::Connector,
                "the manual file host configuration is not valid",
            )
        })?;
    if !config.keeps_names && !config.keeps_address_on_replace {
        return Ok(());
    }
    let address = feed_move(collection, hosts, &row)?
        .and_then(|movement| movement.url)
        .or(row.public_url);
    let Some(address) = address else {
        return Ok(());
    };
    let mut draft = current_draft(collection, id)?;
    let mut feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    if feed.self_url() == Some(address.as_str()) {
        return Ok(());
    }
    set_self_link(&mut feed, &address);
    let mut document = Document::parse_bytes(&draft.draft_xml)?;
    let hosted = hosted_document(&draft);
    feed.write_hosted(&mut document, hosted.as_ref())?;
    let base = draft.base_xml.clone();
    draft.draft_xml = document.write().into_bytes();
    collection.save_draft(id, &dated_like_base(draft, &base)?)?;
    Ok(())
}

/// Each live item of `draft` that `base` does not have, or that differs
/// from its item in `base` with the same GUID (ADR 0187 item 1).
fn changed_live_items<'a>(
    base: &'a Feed,
    draft: &'a Feed,
) -> impl Iterator<Item = &'a Entry<crate::feed::LiveItem>> + 'a {
    draft.live_items.iter().filter(move |entry| {
        let guid = entry.value.item.guid.as_deref();
        base.live_items
            .iter()
            .find(|old| old.value.item.guid.as_deref() == guid)
            .is_none_or(|old| old.value != entry.value)
    })
}

pub(crate) fn check_changed_streams(
    draft: &DraftRow,
    streams: &dyn crate::stream::StreamCheck,
    granted: bool,
) -> Result<(), PipelineError> {
    // The text goes into an error, so it is in English.
    let refusal = changed_stream_problems(&draft.base_xml, &draft.draft_xml, streams, Language::En)
        .into_iter()
        .find(|problem| problem.level == crate::live::LiveProblemLevel::Refusal);
    match refusal {
        Some(problem) if granted => Err(PipelineError::invalid_live(problem.field, problem.text)),
        Some(problem) => Err(PipelineError::new(
            PipelineErrorKind::BadLiveItem,
            problem.text,
        )),
        None => Ok(()),
    }
}

fn changed_stream_problems(
    base_xml: &[u8],
    draft_xml: &[u8],
    streams: &dyn crate::stream::StreamCheck,
    language: Language,
) -> Vec<crate::live::LiveProblem> {
    let base = Document::parse_bytes(base_xml)
        .ok()
        .and_then(|document| Feed::read(&document).ok())
        .unwrap_or_default();
    let draft = Document::parse_bytes(draft_xml)
        .ok()
        .and_then(|document| Feed::read(&document).ok())
        .unwrap_or_default();
    changed_live_items(&base, &draft)
        .filter_map(|entry| {
            let item = &entry.value;
            let guid = item.item.guid.clone().unwrap_or_default();
            let enclosure = item.item.enclosure.as_ref()?;
            let url = enclosure.url.as_deref()?.trim();
            if url.is_empty() {
                return None;
            }
            let media_type = enclosure.media_type.as_deref().unwrap_or_default();
            let status = streams.check_stream(url);
            let (level, text, server_type, server_type_label) =
                stream_check_problem(&status, media_type, language)?;
            Some(crate::live::LiveProblem {
                guid,
                field: "stream".to_owned(),
                level,
                text,
                server_type,
                server_type_label,
            })
        })
        .collect()
}

fn stream_check_problem(
    status: &crate::stream::StreamStatus,
    media_type: &str,
    language: Language,
) -> Option<(
    crate::live::LiveProblemLevel,
    String,
    Option<String>,
    Option<String>,
)> {
    use crate::live::LiveProblemLevel::{Refusal, Warning};

    if !status.live {
        let cause = status.cause.as_ref().map_or_else(
            || text::text(language, "stream-sent-no-answer", &[]),
            |cause| cause.text(language),
        );
        return Some((
            Warning,
            text::text(
                language,
                "stream-check-failed",
                &[("cause", Value::Text(&cause))],
            ),
            None,
            None,
        ));
    }
    let Some(server_type) = status.server_type.as_deref() else {
        return Some((
            Warning,
            text::text(language, "stream-check-no-type", &[]),
            None,
            None,
        ));
    };
    if media_type.trim().is_empty() || crate::live::stream_types_agree(media_type, server_type) {
        return None;
    }
    let server_type_label = crate::live::stream_type_label(server_type);
    Some((
        Refusal,
        text::text(
            language,
            "stream-type-mismatch",
            &[
                (
                    "feed",
                    Value::Text(&crate::live::stream_type_label(media_type)),
                ),
                ("server", Value::Text(&server_type_label)),
            ],
        ),
        Some(server_type.to_owned()),
        Some(server_type_label),
    ))
}

struct CachedStreamCheck<'a> {
    source: &'a dyn crate::stream::StreamCheck,
    answers: std::cell::RefCell<HashMap<String, crate::stream::StreamStatus>>,
}

impl<'a> CachedStreamCheck<'a> {
    fn new(source: &'a dyn crate::stream::StreamCheck) -> Self {
        Self {
            source,
            answers: std::cell::RefCell::new(HashMap::new()),
        }
    }
}

impl crate::stream::StreamCheck for CachedStreamCheck<'_> {
    fn check_stream(&self, url: &str) -> crate::stream::StreamStatus {
        if let Some(status) = self.answers.borrow().get(url) {
            return status.clone();
        }
        let status = self.source.check_stream(url);
        self.answers
            .borrow_mut()
            .insert(url.to_owned(), status.clone());
        status
    }
}

/// The changes of a write on each host, in the sequence of the host IDs
/// (ADR 0050 item 11). A confirmation gives no change.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails, or a library file
/// has no SHA-256 and Studio cannot read it.
fn host_changes(
    collection: &Collection,
    library: &Library,
    row: &FeedRow,
    draft: &DraftRow,
    operations: &[HostOperation],
    feed_move: Option<&FeedMove>,
) -> Result<BTreeMap<ConnectorId, HostChanges>, PipelineError> {
    let mut changes: BTreeMap<ConnectorId, HostChanges> = BTreeMap::new();
    for operation in operations {
        match operation.kind {
            OperationKind::Upload | OperationKind::Copy => {
                let library_file_id = operation
                    .library_file_id
                    .expect("an upload or a copy names its library file");
                let file = collection.library_file(LibraryFileId(library_file_id))?;
                let sha256 = match file.sha256 {
                    Some(sha256) => sha256,
                    // A remote file has no bytes yet. The write refuses it.
                    None if !file.local => continue,
                    None => {
                        let folder = row.folder.as_deref().ok_or_else(|| {
                            PipelineError::new(
                                PipelineErrorKind::NoFolder,
                                text::message("error-release-no-folder", &[]),
                            )
                        })?;
                        crate::digest::sha256_file(&library.path(folder, &file.path)).map_err(
                            |error| {
                                PipelineError::new(
                                    PipelineErrorKind::Connector,
                                    format!("{}: cannot read the library file: {error}", file.path),
                                )
                            },
                        )?
                    }
                };
                changes
                    .entry(operation.connector_id)
                    .or_default()
                    .writes
                    .push(PlannedWrite {
                        path: operation.path.clone(),
                        sha256,
                        size: file.size,
                    });
            }
            OperationKind::Delete => {
                let sha256 = collection
                    .host_file(operation.connector_id, &operation.path)?
                    .and_then(|file| file.sha256);
                changes
                    .entry(operation.connector_id)
                    .or_default()
                    .deletes
                    .push(PlannedDelete {
                        path: operation.path.clone(),
                        sha256,
                    });
            }
            OperationKind::Confirm | OperationKind::Hold => {}
        }
    }
    // A delete of the feed file writes no feed XML (ADR 0131 item 12).
    if collection.has_draft_feed_delete(row.id)? {
        return Ok(changes);
    }
    // The feed XML goes to the host of the feed, or to the new host of a
    // feed move. A feed with no host and no move has no feed XML write.
    let from = writable(row).ok();
    let Some((feed_host, feed_path)) = feed_move
        .map(|m| (m.connector_id, m.path.as_str()))
        .or(from)
    else {
        return Ok(changes);
    };
    changes
        .entry(feed_host)
        .or_default()
        .writes
        .push(planned_write(feed_path, &draft.draft_xml));
    // The pointer file stays on the host from before.
    if let Some(moved) = feed_move
        && moved.method == FeedMoveMethod::Pointer
        && let Some((from_id, from_path)) = from
        && let Some(new_url) = moved.url.as_deref()
    {
        let pointer = pointer_bytes(draft, new_url)?;
        changes
            .entry(from_id)
            .or_default()
            .writes
            .push(planned_write(from_path, &pointer));
    }
    Ok(changes)
}

/// A planned write of `bytes` to `path`.
fn planned_write(path: &str, bytes: &[u8]) -> PlannedWrite {
    PlannedWrite {
        path: path.to_owned(),
        sha256: sha256_hex(&[bytes]),
        size: bytes.len() as u64,
    }
}

/// The move of the feed XML in the draft of a feed, with its new address
/// and its method. Gives `None` when the draft has no move, or the move
/// names the host of the feed (ADR 0204 items 16 and 18).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or a host fails.
fn feed_move(
    collection: &Collection,
    hosts: &Hosts,
    row: &FeedRow,
) -> Result<Option<FeedMove>, PipelineError> {
    let Some(DraftFeedMove {
        connector_id,
        path,
        replace,
    }) = collection.draft_feed_move(row.id)?
    else {
        return Ok(None);
    };
    if let Some(movement) = crate::address::pending_host_address_move(collection, row.id)? {
        return Ok(Some(FeedMove {
            connector_id,
            path,
            url: Some(movement.url),
            from_url: Some(movement.from_url),
            method: FeedMoveMethod::None,
            replaces_pointer: false,
            replaces_copy: false,
            replaces_file: replace,
        }));
    }
    let replaces_copy = collection.is_placed_feed_file(connector_id, &path, row.id)?;
    if row.connector_id.is_none() {
        // A feed with no host: Studio writes nothing at the old address.
        return Ok(Some(FeedMove {
            connector_id,
            url: hosts.get(connector_id)?.public_url(&path),
            path,
            from_url: row.public_url.clone(),
            method: FeedMoveMethod::None,
            replaces_pointer: false,
            replaces_copy,
            replaces_file: replace,
        }));
    }
    let (from_id, from_path) = writable(row)?;
    if connector_id == from_id
        && (path == from_path
            || (hosts.get(from_id)?.public_url(from_path).is_some()
                && (row.last_version.is_some() || collection.feed_write(row.id)?.is_some())))
    {
        return Ok(None);
    }
    let from = hosts.get(from_id)?;
    let method = if from.is_manual() || connector_id == from_id {
        FeedMoveMethod::None
    } else if from.can_redirect() {
        FeedMoveMethod::Redirect
    } else {
        FeedMoveMethod::Pointer
    };
    let replaces_pointer = collection.is_pointer_of_feed(connector_id, &path, row.id)?;
    Ok(Some(FeedMove {
        connector_id,
        url: hosts.get(connector_id)?.public_url(&path),
        path,
        from_url: from
            .public_url(from_path)
            .or_else(|| row.public_url.clone()),
        method,
        replaces_pointer,
        replaces_copy,
        replaces_file: replace,
    }))
}

/// The bytes that [`diff_id`] adds for a feed move: its host, its path and
/// its method. The bytes are empty when there is no move.
fn feed_move_bytes(feed_move: Option<&FeedMove>) -> Vec<u8> {
    let Some(feed_move) = feed_move else {
        return Vec::new();
    };
    let mut bytes = Vec::new();
    bytes.push(0);
    bytes.extend_from_slice(b"feed-move");
    bytes.push(0);
    bytes.extend_from_slice(feed_move.connector_id.0.to_string().as_bytes());
    bytes.push(0);
    bytes.extend_from_slice(feed_move.path.as_bytes());
    bytes.push(0);
    bytes.extend_from_slice(feed_move.method.as_str().as_bytes());
    // Only a move that replaces a pointer file adds this value, so the
    // diff ID of any other move does not change (ADR 0126 item 21).
    if feed_move.replaces_pointer {
        bytes.push(0);
        bytes.extend_from_slice(b"replaces-pointer");
    }
    // The same for the two replaces of ADR 0178 items 3 and 6.
    if feed_move.replaces_copy {
        bytes.push(0);
        bytes.extend_from_slice(b"replaces-copy");
    }
    if let Some(mark) = &feed_move.replaces_file {
        bytes.push(0);
        bytes.extend_from_slice(b"replaces-file");
        bytes.push(0);
        bytes.extend_from_slice(mark.guid.as_deref().unwrap_or_default().as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(mark.size.to_string().as_bytes());
    }
    bytes
}

/// The addresses that a write announces, before the first change on a host
/// (ADR 0303 items 21 and 22). Without a feed move, it is the public address
/// of the feed file. With a feed move, it is the address from before, or the
/// new address when the old address is not known.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or the host set fails.
fn announce_addresses(
    collection: &Collection,
    hosts: &Hosts,
    row: &FeedRow,
    feed_move: Option<&FeedMove>,
) -> Result<Vec<String>, PipelineError> {
    if let Some(moved) = feed_move {
        if crate::address::pending_host_address_move(collection, row.id)?.is_some() {
            return Ok(moved.url.clone().into_iter().collect());
        }
        return Ok(moved
            .from_url
            .clone()
            .or_else(|| moved.url.clone())
            .into_iter()
            .collect());
    }
    // A feed with no host has only the address of its row.
    let url = match writable(row) {
        Ok(host) => written_feed_url(collection, hosts, row.id, host, None)?,
        Err(_) => row.public_url.clone(),
    };
    Ok(url.into_iter().collect())
}

/// The announcements of a write. [`diff_at`] and [`write_draft_signed`]
/// both call this function, so that they give the same plan (ADR 0303
/// item 10).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or the host set fails, or
/// a setting of the announcements is not a boolean.
fn plan_announcements(
    collection: &Collection,
    hosts: &Hosts,
    row: &FeedRow,
    feed_move: Option<&FeedMove>,
    operations: &[HostOperation],
    change: &HideChange,
    granted: bool,
) -> Result<(Vec<PlannedAnnouncement>, Option<AnnounceSkip>), PipelineError> {
    // A delete of the feed file has its own skip cause (ADR 0131).
    if collection.has_draft_feed_delete(row.id)? {
        return Ok((Vec::new(), Some(AnnounceSkip::FeedDeleted)));
    }
    // A write of only deletions does not change the feed, so it announces
    // nothing (ADR 0198 item 16). A granted write obeys the same rule.
    if !change.feed_changed
        && feed_move.is_none()
        && !operations.is_empty()
        && operations
            .iter()
            .all(|operation| operation.kind == OperationKind::Delete)
    {
        return Ok((Vec::new(), Some(AnnounceSkip::FeedUnchanged)));
    }
    if !change.announces {
        return Ok((Vec::new(), Some(AnnounceSkip::FeedHidden)));
    }
    // A granted write always announces, because a live show needs it (ADR 0136
    // item 6).
    let settings = if granted {
        AnnounceSettings { enabled: true }
    } else {
        AnnounceSettings::load(collection)?
    };
    let addresses = announce_addresses(collection, hosts, row, feed_move)?;
    Ok(announce::plan(&settings, &addresses))
}

/// The bytes that [`diff_id`] adds for the announcements: each address with
/// its podping flag, and the reason for none. A change of a setting after
/// the diff changes the ID.
fn announce_bytes(planned: &[PlannedAnnouncement], skip: Option<AnnounceSkip>) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.push(0);
    bytes.extend_from_slice(b"announce");
    for item in planned {
        bytes.push(0);
        bytes.extend_from_slice(item.url.as_bytes());
        bytes.push(0);
        bytes.push(if item.podping { b'1' } else { b'0' });
    }
    if let Some(skip) = skip {
        bytes.push(0);
        bytes.extend_from_slice(skip.as_str().as_bytes());
    }
    bytes
}

/// Put the move of the feed XML to `target` into the draft, and set the
/// `self` link of the draft to the new address, when the draft has a
/// `self` link (ADR 0204 item 16). The path stays the path from before.
///
/// The host of the feed gives no move. The function then removes the move,
/// and puts the `self` link and the tag back to those of the live file.
///
/// A feed with no connector has no host to name. Its path is the release
/// folder, `/`, and the file name of its public address (ADR 0067
/// item 7).
///
/// The feed gets its required GUID through [`assign_real_guids`].
/// A manual file host has no public address and gets a random GUID instead
/// (ADR 0293 items 8 and 9).
/// `library` gives the hosted copies that name the feeds with a link to a
/// placeholder. With `None`, a written feed with a real GUID keeps its link.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::FileExists`] when the inventory of the new
/// host has a file at the path, and [`PipelineErrorKind::NoPublicAddress`]
/// when a non-manual new host gives no public address for the path. Gives
/// [`PipelineErrorKind::NotFound`] when the feed has no hosted file yet,
/// or a feed with no connector has no release folder or no public
/// address. The draft then does not change.
pub fn set_feed_host(
    collection: &Collection,
    hosts: &Hosts,
    library: Option<&Library>,
    id: FeedId,
    target: ConnectorId,
) -> Result<(), PipelineError> {
    set_feed_host_replacing(collection, hosts, library, id, target, false)
}

/// What [`set_feed_host`] found at the feed path on the new host, when the
/// collection has no record of the file there (ADR 0178).
enum FileAtPath {
    /// No file, or a file that the move can replace with no question.
    Free,
    /// A copy of this feed. The collection records it as a placed file
    /// (ADR 0178 item 2).
    CopyOfFeed,
    /// A different file that the user chose to replace (ADR 0178 item 6).
    Chosen(FileMark),
}

/// The same as [`set_feed_host`]. With `replace`, a different file at the
/// path on the new host does not refuse the move. The draft move then holds
/// the mark of that file, and the write replaces the file only when it still
/// matches the mark (ADR 0178 items 6 and 7).
///
/// A file at the path that the collection has no record of is read from the
/// new host. A feed with the `podcast:guid` of the draft is recorded as a
/// placed file of the feed, and the move continues (ADR 0178 items 1 and 2).
///
/// # Errors
///
/// Gives the errors of [`set_feed_host`]. [`PipelineError::existing_file`]
/// gives the file of a [`PipelineErrorKind::FileExists`] error (ADR 0178
/// item 4).
pub fn set_feed_host_replacing(
    collection: &Collection,
    hosts: &Hosts,
    library: Option<&Library>,
    id: FeedId,
    target: ConnectorId,
    replace: bool,
) -> Result<(), PipelineError> {
    let row = collection.feed(id)?;
    let (from_id, path) = if row.connector_id.is_some() {
        let (from_id, path) = writable(&row)?;
        (Some(from_id), path.to_owned())
    } else {
        let (Some(folder), Some(file_name)) = (row.folder.as_deref(), public_file_name(&row))
        else {
            return Err(PipelineError::new(
                PipelineErrorKind::NotFound,
                format!("feed {} has no release folder or no public address", id.0),
            ));
        };
        (None, format!("{folder}/{file_name}"))
    };
    let path = path.as_str();
    let draft = current_draft(collection, id)?;
    if Some(target) == from_id {
        remove_draft_move(collection, id, &draft)?;
        return Ok(());
    }
    if draft.base_version.is_none() {
        return Err(PipelineError::new(
            PipelineErrorKind::NotFound,
            format!("{path} is not on its file host yet, so there is no feed XML to move"),
        ));
    }
    // ADR 0126 items 19 and 21: a placed file or a pointer file of this
    // feed is not a different file.
    let found = if collection.host_file(target, path)?.is_some()
        && !collection.is_placed_feed_file(target, path, id)?
        && !collection.is_pointer_of_feed(target, path, id)?
    {
        file_at_feed_path(collection, hosts, target, path, &draft, replace)?
    } else {
        FileAtPath::Free
    };
    let target_host = hosts.get(target)?;
    let url = target_host.public_url(path);
    if url.is_none() && !target_host.is_manual() {
        return Err(PipelineError::new(
            PipelineErrorKind::NoPublicAddress,
            format!(
                "{path} has no public address on the new file host; give the file host a public address first"
            ),
        ));
    }
    let mark = match found {
        FileAtPath::Free => None,
        FileAtPath::CopyOfFeed => {
            collection.add_placed_feed_file(target, path, id)?;
            None
        }
        FileAtPath::Chosen(mark) => Some(mark),
    };
    collection.set_draft_feed_move(id, target, path, mark.as_ref())?;
    // A host with no known address gets no self link or address tag
    // (ADR 0293 items 9 and 10).
    if let Some(url) = url {
        edit_draft(collection, id, |feed| {
            feed.set_self_url(&url);
            feed.new_feed_url = Some(url.clone());
        })?;
    } else {
        edit_draft(collection, id, |feed| {
            clear_self_link(feed);
            feed.new_feed_url = None;
        })?;
    }
    // The target host assigns the GUID that its kind requires.
    assign_real_guids(collection, hosts, library, &[id])?;
    Ok(())
}

/// Read the file at `path` on `target`, which the collection has no record
/// of (ADR 0178). A feed with the `podcast:guid` of `draft` is a copy of
/// the feed. Any other file refuses the move, unless `replace` is true.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::FileExists`] for a different file, with the
/// file in the error. A host that gives no file or no answer gives the same
/// kind with no file, and the move stays refused (ADR 0178 consequences).
fn file_at_feed_path(
    collection: &Collection,
    hosts: &Hosts,
    target: ConnectorId,
    path: &str,
    draft: &DraftRow,
    replace: bool,
) -> Result<FileAtPath, PipelineError> {
    // The inventory has the file, so a host that gives no file or no answer
    // keeps the refusal of ADR 0126 item 19. A new scan then decides.
    let Ok(Some(found)) = hosts.get(target)?.read(path) else {
        return Err(PipelineError::new(
            PipelineErrorKind::FileExists,
            format!("a file exists at {path} on the new file host already"),
        ));
    };
    // A record of another feed at this path makes the file a different file,
    // also when it has the same GUID.
    let recorded =
        collection.is_any_placed_file(target, path)? || collection.is_feed_pointer(target, path)?;
    if !recorded && has_guid_of(&found.bytes, draft) {
        return Ok(FileAtPath::CopyOfFeed);
    }
    if replace {
        return Ok(FileAtPath::Chosen(mark_of(&found.bytes)));
    }
    Err(PipelineError::file_exists(
        collection,
        target,
        path,
        &found.bytes,
    ))
}

/// The title and the `podcast:guid` of `bytes`, when it is a feed.
fn feed_facts(bytes: &[u8]) -> (Option<String>, Option<String>) {
    Document::parse_bytes(bytes)
        .ok()
        .and_then(|doc| Feed::read(&doc).ok())
        .map_or((None, None), |feed| (feed.title, feed.podcast_guid))
}

/// The mark of the file `bytes` (ADR 0178 item 6).
fn mark_of(bytes: &[u8]) -> FileMark {
    let (title, guid) = feed_facts(bytes);
    FileMark {
        title,
        guid,
        size: bytes.len() as u64,
    }
}

/// True when `bytes` has the GUID and the size of `mark` (ADR 0178 item 7).
fn matches_mark(bytes: &[u8], mark: Option<&FileMark>) -> bool {
    mark.is_some_and(|mark| mark.size == bytes.len() as u64 && feed_facts(bytes).1 == mark.guid)
}

/// Remove the feed move of a draft, and put back the links that the move
/// set: the `self` link of the base, when the base has one, and, when the
/// draft had a move, the `itunes:new-feed-url` tag of the base, or no tag
/// when the base has none (ADR 0128 item 4).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the draft is not a feed.
fn remove_draft_move(
    collection: &Collection,
    id: FeedId,
    draft: &DraftRow,
) -> Result<(), PipelineError> {
    let had_move = collection.draft_feed_move(id)?.is_some();
    crate::address::discard_host_address_move(collection, id)?;
    collection.remove_draft_feed_move(id)?;
    // ADR 0261 item 21: the media host goes back only when no move of the
    // media files stays in the draft.
    if had_move && collection.draft_operations(id)?.is_empty() {
        collection.restore_files_connector(id)?;
    }
    let base = Feed::read(&Document::parse_bytes(&draft.base_xml)?).ok();
    let back = base
        .as_ref()
        .and_then(|base| base.self_url().map(str::to_owned));
    let tag = base.and_then(|base| base.new_feed_url);
    if back.is_some() || had_move {
        let no_tag = tag.is_none();
        let mut restored = edit_draft(collection, id, |feed| {
            if let Some(back) = &back {
                feed.set_self_url(back);
            }
            if had_move {
                feed.new_feed_url = tag;
            }
        })?;
        // The move can add the `xmlns:itunes` declaration for the tag. A
        // base with no tag then gets its root element back (ADR 0128 item 4).
        if had_move && no_tag {
            let base_doc = Document::parse_bytes(&draft.base_xml)?;
            let mut doc = Document::parse_bytes(&restored.draft_xml)?;
            if drop_added_declarations(&mut doc, base_doc.root()) {
                restored.draft_xml = doc.write().into_bytes();
                collection.save_draft(id, &restored)?;
            }
        }
    }
    Ok(())
}

/// Remove each `xmlns:` declaration of the root element of `doc` that
/// `base` does not have, when no element or attribute of `doc` uses its
/// prefix. Gives true when a declaration went out.
fn drop_added_declarations(doc: &mut Document, base: &Element) -> bool {
    fn uses(element: &Element, prefix: &str) -> bool {
        let start = format!("{prefix}:");
        element.name().starts_with(&start)
            || element
                .attributes()
                .iter()
                .any(|a| a.name().starts_with(&start))
            || element.elements().any(|child| uses(child, prefix))
    }
    let added: Vec<String> = doc
        .root()
        .attributes()
        .iter()
        .filter_map(|a| {
            let prefix = a.name().strip_prefix("xmlns:")?;
            (base.attribute(a.name()).is_none() && !uses(doc.root(), prefix))
                .then(|| a.name().to_owned())
        })
        .collect();
    for name in &added {
        doc.root_mut().set_attribute(name, None);
    }
    !added.is_empty()
}

/// Remove the host choice from the draft of a feed with no connector, and
/// put the `self` link of the draft back to the link of the base (ADR 0067
/// item 7).
///
/// # Errors
///
/// Gives [`PipelineErrorKind::Conflict`] when the feed has a connector, and
/// [`PipelineErrorKind::NoDraft`] when it has no draft.
pub fn clear_feed_host(collection: &Collection, id: FeedId) -> Result<(), PipelineError> {
    let row = collection.feed(id)?;
    if row.connector_id.is_some() {
        return Err(PipelineError::new(
            PipelineErrorKind::Conflict,
            format!(
                "feed {} has a file host; choose its file host with set_feed_host",
                id.0
            ),
        ));
    }
    let draft = current_draft(collection, id)?;
    remove_draft_move(collection, id, &draft)
}

/// Each library file that an upload of `operations` will put on a host,
/// for [`Diff::files`] (ADR 0036 item 10).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails.
fn upload_files(
    collection: &Collection,
    operations: &[HostOperation],
) -> Result<Vec<DiffFile>, PipelineError> {
    let mut files = Vec::new();
    for operation in operations {
        if operation.kind != OperationKind::Upload {
            continue;
        }
        let library_file_id = operation
            .library_file_id
            .expect("an upload names its library file");
        let file = collection.library_file(LibraryFileId(library_file_id))?;
        files.push(DiffFile {
            path: file.path,
            size: file.size,
            media_type: file.media_type,
        });
    }
    Ok(files)
}

/// The title of a feed, for a message that names it. A feed with no title
/// yet shows its ID instead.
fn feed_title(row: &FeedRow, language: Language) -> String {
    row.title.clone().unwrap_or_else(|| {
        text::text(
            language,
            "name-feed-id",
            &[("id", Value::Text(&row.id.0.to_string()))],
        )
    })
}

/// True when the hosted XML that Studio last put into the release folder
/// of `row` gives `url` as an address (ADR 0036 item 3 and item 13).
///
/// The function gives `false` when `row` has no release folder yet, or
/// Studio has not yet put a hosted file there: it is not a feed that this
/// Studio has confirmed, so it does not block a deletion.
fn feed_refers_in_library(library: &Library, row: &FeedRow, url: &str) -> bool {
    hosted_copy(library, row)
        .is_some_and(|feed| feed_addresses(&feed).iter().any(|address| address == url))
}

/// The hosted copy of `row` in its release folder, as the feed that Studio
/// last put there. Gives `None` when the row has no release folder, or the
/// copy is absent or is not a feed.
pub(crate) fn hosted_copy(library: &Library, row: &FeedRow) -> Option<Feed> {
    let (folder, path) = (row.folder.as_deref()?, row.path.as_deref()?);
    let file_name = path.rsplit_once('/').map_or(path, |(_, file)| file);
    let bytes = std::fs::read(library.path(folder, file_name)).ok()?;
    let doc = Document::parse_bytes(&bytes).ok()?;
    Feed::read(&doc).ok()
}

/// The written copy of `row`: the hosted copy in its release folder, or
/// else the bytes of its last write in the collection (ADR 0234 item 7). A
/// feed made in Studio has no release folder. Gives `None` when the feed has
/// neither, or the copy is not a feed.
#[must_use]
pub fn written_copy(
    collection: &Collection,
    library: Option<&Library>,
    row: &FeedRow,
) -> Option<Feed> {
    library
        .and_then(|library| hosted_copy(library, row))
        .or_else(|| {
            let bytes = collection.written_xml(row.id).ok().flatten()?;
            Feed::read(&Document::parse_bytes(&bytes).ok()?).ok()
        })
}

/// True when the written copy of `row` names a placeholder GUID in a link
/// to a different feed (ADR 0122 item 8, ADR 0335 item 24). A feed with no
/// written copy gives `false`.
fn written_copy_names_placeholder(
    collection: &Collection,
    library: Option<&Library>,
    row: &FeedRow,
) -> bool {
    let Some(feed) = written_copy(collection, library, row) else {
        return false;
    };
    feed.feed_links(true)
        .any(|(guid, _)| guid.is_some_and(has_placeholder_guid))
}

/// True when the draft of `row` gives `url` as an address. A new feed has a
/// draft but no hosted file, and its draft can refer to the file of another
/// feed. A feed with no draft gives `false`.
fn feed_draft_refers(collection: &Collection, row: &FeedRow, url: &str) -> bool {
    draft_model(collection, row.id)
        .is_ok_and(|(feed, _)| feed_addresses(&feed).iter().any(|address| address == url))
}

/// True when a host already has a file at `path` with this size and this
/// SHA-256 (ADR 0036 item 9). The function reads the SHA-256 of the host
/// file only when the size agrees, through [`inventory::host_sha`]
/// (ADR 0036 item 6).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or the host fails.
fn host_has_file(
    collection: &Collection,
    hosts: &Hosts,
    connector_id: ConnectorId,
    path: &str,
    size: u64,
    sha256: &str,
    stored_only: bool,
) -> Result<bool, PipelineError> {
    let Some(existing) = collection.host_file(connector_id, path)? else {
        return Ok(false);
    };
    if existing.size != size {
        return Ok(false);
    }
    let found = match existing.sha256 {
        Some(found) => Some(found),
        None if stored_only => None,
        None => inventory::host_sha(collection, hosts, connector_id, path)?,
    };
    Ok(found.as_deref() == Some(sha256))
}

/// The host operation of a draft copy. Gives `None` when the copy has no
/// library file, or the host has the file at the path already.
///
/// A copy of a remote file waits for its download (ADR 0204 item 12).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or a host fails.
fn copy_operation(
    collection: &Collection,
    hosts: &Hosts,
    operation: &crate::collection::DraftOperation,
    stored_only: bool,
) -> Result<Option<HostOperation>, PipelineError> {
    let Some(library_file_id) = operation.library_file_id else {
        return Ok(None);
    };
    let file = collection.library_file(library_file_id)?;
    // ADR 0105 item 6: with `off`, the copy of a file that a host has reads
    // the file from that host, so it does not wait for a download.
    let from_host = !file.local
        && file.removed_at.is_none()
        && collection.asset_rules().is_some()
        && crate::assets::recorded_copy(collection, &file)
            .ok()
            .flatten()
            .is_some();
    let waiting = (!file.local && !from_host) || file.sha256.is_none();
    if !waiting {
        let sha256 = file.sha256.as_deref().unwrap_or_default();
        let on_host = host_has_file(
            collection,
            hosts,
            operation.connector_id,
            &operation.path,
            file.size,
            sha256,
            stored_only,
        )?;
        if on_host {
            return Ok(None);
        }
    }
    let connector = hosts.get(operation.connector_id)?;
    Ok(Some(HostOperation {
        kind: OperationKind::Copy,
        connector_id: operation.connector_id,
        path: operation.path.clone(),
        size: file.size,
        library_file_id: Some(file.id.0),
        url: connector.public_url(&operation.path),
        operation_id: Some(operation.id.0),
        waiting,
        deletes_feed_file: false,
    }))
}

/// The host operation of a draft confirmation. It does no write and no
/// deletion. It only makes the write request the file again
/// (ADR 0043 item 9).
///
/// The size is the size of the library file, so that the check of the
/// write compares the host file with the library. A confirmation with no
/// library file uses the size in the inventory.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or a host fails.
fn confirm_operation(
    collection: &Collection,
    hosts: &Hosts,
    operation: &crate::collection::DraftOperation,
) -> Result<HostOperation, PipelineError> {
    let size = match operation.library_file_id {
        Some(file) => collection.library_file(file)?.size,
        None => collection
            .host_file(operation.connector_id, &operation.path)?
            .map_or(0, |file| file.size),
    };
    Ok(HostOperation {
        kind: OperationKind::Confirm,
        connector_id: operation.connector_id,
        path: operation.path.clone(),
        size,
        library_file_id: operation.library_file_id.map(|file| file.0),
        url: hosts
            .get(operation.connector_id)?
            .public_url(&operation.path),
        operation_id: Some(operation.id.0),
        waiting: false,
        deletes_feed_file: false,
    })
}

/// The addresses that the next write of a draft uploads or copies to a file
/// host (ADR 0352 item 6). The feed check uses them to give no repair for a
/// missing file that the write already puts on the file host.
/// This function uses stored host facts and does not read a connector.
///
/// # Errors
///
/// Gives an error when the draft or the collection cannot be read.
pub(crate) fn planned_upload_addresses(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    id: FeedId,
) -> Result<HashSet<String>, PipelineError> {
    // A feed with no draft has no write and thus no planned upload.
    if collection.draft(id)?.is_none() {
        return Ok(HashSet::new());
    }
    let feed_row = collection.feed(id)?;
    let draft = one_cover(current_draft(collection, id)?)?;
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    let (operations, _) = host_operations(
        collection,
        library,
        hosts,
        &feed_row,
        &feed,
        true,
        Language::En,
    )?;
    Ok(operations
        .into_iter()
        .filter(|operation| {
            matches!(operation.kind, OperationKind::Upload | OperationKind::Copy)
                && !operation.waiting
        })
        .filter_map(|operation| operation.url)
        .collect())
}

/// Each host operation of the draft of a feed, and each deletion that
/// Studio refuses because a feed refers to the file (ADR 0036 items 10,
/// 12, 13 and 14).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or a host fails.
#[expect(
    clippy::too_many_lines,
    reason = "the uploads and the draft operations are two loops of one plan"
)]
fn host_operations(
    collection: &Collection,
    library: &Library,
    hosts: &Hosts,
    feed_row: &FeedRow,
    feed: &Feed,
    stored_only: bool,
    language: Language,
) -> Result<(Vec<HostOperation>, Vec<BlockedDelete>), PipelineError> {
    let draft_operations = collection.draft_operations(feed_row.id)?;
    let confirming: HashSet<_> = draft_operations
        .iter()
        .filter(|operation| operation.kind == DraftOperationKind::Confirm)
        .map(|operation| (operation.connector_id, operation.path.as_str()))
        .collect();
    let urls = feed_addresses(feed);
    let draft = collection.draft(feed_row.id)?;
    let base = draft
        .as_ref()
        .map(|draft| draft_base_model_from_xml(&draft.base_xml))
        .transpose()?
        .flatten();
    let base_urls = base.as_ref().map(feed_addresses).unwrap_or_default();
    let mut operations = crate::audio_replace::operations(collection, feed_row.id, feed)?;
    let inactive_replacements: HashSet<_> = collection
        .audio_replacements(feed_row.id)?
        .into_iter()
        .filter(|mark| {
            !operations
                .iter()
                .any(|operation| operation.library_file_id == Some(mark.file.0))
        })
        .map(|mark| mark.file)
        .collect();
    let mut blocked = Vec::new();

    // A feed plans its files for the host of its draft feed move (ADR 0067
    // item 6, ADR 0122 item 15). A feed with a connector also keeps the
    // planned addresses of its own host, because a track imported before the
    // move has them. A file that the draft refers to at a planned address is
    // uploaded to the host of that address.
    let moved_row;
    let mut planning_rows: Vec<&FeedRow> = Vec::new();
    match collection.draft_feed_move(feed_row.id)? {
        Some(DraftFeedMove {
            connector_id, path, ..
        }) => {
            moved_row = FeedRow {
                files_connector_id: Some(connector_id),
                path: Some(path),
                ..feed_row.clone()
            };
            planning_rows.push(&moved_row);
            if feed_row.connector_id.is_some() {
                planning_rows.push(feed_row);
            }
        }
        None => planning_rows.push(feed_row),
    }

    let mut placements = planning_rows
        .iter()
        .map(|row| {
            let mut planner = inventory::ReleasePlanner::new(collection, hosts, row)?;
            planner.stored_only(stored_only);
            Ok::<_, InventoryError>(planner)
        })
        .collect::<Result<Vec<_>, _>>()?;

    // Each library file whose planned address is in the draft, with no
    // copy of the same bytes at its planned path yet, is an upload
    // (ADR 0036 item 10). A draft that refers to a copy on a different
    // host uses that copy, so it needs no upload.
    for file in collection.library_files(feed_row.id)? {
        if inactive_replacements.contains(&file.id) {
            continue;
        }
        for (planning_row, placement) in planning_rows.iter().zip(&mut placements) {
            if let Some(connector_id) = crate::inventory::host_of(planning_row)
                && hosts.get(connector_id)?.is_manual()
            {
                continue;
            }
            let planned = match placement.plan(&file) {
                Ok(planned) => planned,
                Err(error)
                    if error.kind() == InventoryErrorKind::NoHost
                        && feed_row.connector_id.is_none() =>
                {
                    continue;
                }
                Err(error) => return Err(error.into()),
            };
            let planned_in_use = planned
                .url
                .as_deref()
                .is_some_and(|url| urls.iter().any(|address| address == url));
            // A confirmation examines the existing file.
            let already = confirming.contains(&(planned.connector_id, planned.path.as_str()))
                || operations.iter().any(|op: &HostOperation| {
                    op.kind == OperationKind::Upload
                        && op.connector_id == planned.connector_id
                        && op.path == planned.path
                });
            // A remote file has no bytes in the library, so it is never an
            // upload (ADR 0204 item 1).
            if planned_in_use && !planned.on_host && file.sha256.is_some() && !already {
                operations.push(HostOperation {
                    kind: OperationKind::Upload,
                    connector_id: planned.connector_id,
                    path: planned.path,
                    size: file.size,
                    library_file_id: Some(file.id.0),
                    url: planned.url,
                    operation_id: None,
                    waiting: false,
                    deletes_feed_file: false,
                });
            }
        }
    }

    // Each draft operation gives a copy, or a deletion, or a blocked
    // deletion (ADR 0036 items 12 and 13).
    let all_feeds = collection.feeds()?;
    // A delete of the feed from its host (ADR 0131): the references of the
    // feed itself do not keep its own files.
    let deleting_feed = collection.has_draft_feed_delete(feed_row.id)?;
    let has_deletion = deleting_feed
        || draft_operations
            .iter()
            .any(|operation| operation.kind == DraftOperationKind::Delete);
    for operation in draft_operations {
        match operation.kind {
            DraftOperationKind::Copy => {
                if hosts.get(operation.connector_id)?.is_manual() {
                    continue;
                }
                // A file at its planned address on the host of a feed move is
                // an upload already (ADR 0148 item 4).
                let uploaded = operations.iter().any(|op: &HostOperation| {
                    op.kind == OperationKind::Upload
                        && op.connector_id == operation.connector_id
                        && op.path == operation.path
                });
                if !uploaded {
                    if let Some(file_id) = operation.library_file_id {
                        let file = collection.library_file(file_id)?;
                        let url = hosts
                            .get(operation.connector_id)?
                            .public_url(&operation.path);
                        if file.local
                            && file.sha256.is_some()
                            && url.as_deref().is_some_and(|url| {
                                base_urls.iter().any(|address| address == url)
                                    && urls.iter().any(|address| address == url)
                            })
                        {
                            operations.push(HostOperation {
                                kind: OperationKind::Upload,
                                connector_id: operation.connector_id,
                                path: operation.path.clone(),
                                size: file.size,
                                library_file_id: Some(file_id.0),
                                url,
                                operation_id: Some(operation.id.0),
                                waiting: false,
                                deletes_feed_file: false,
                            });
                            continue;
                        }
                    }
                    if let Some(copy) = copy_operation(collection, hosts, &operation, stored_only)?
                    {
                        operations.push(copy);
                    } else if has_deletion && operation.library_file_id.is_some() {
                        operations.push(confirm_operation(collection, hosts, &operation)?);
                    }
                }
            }
            DraftOperationKind::Confirm => {
                operations.push(confirm_operation(collection, hosts, &operation)?);
            }
            DraftOperationKind::Hold => {
                let size = collection
                    .host_file(operation.connector_id, &operation.path)?
                    .map_or(0, |file| file.size);
                operations.push(HostOperation {
                    kind: OperationKind::Hold,
                    connector_id: operation.connector_id,
                    url: hosts
                        .get(operation.connector_id)?
                        .public_url(&operation.path),
                    path: operation.path,
                    size,
                    library_file_id: None,
                    operation_id: Some(operation.id.0),
                    waiting: false,
                    deletes_feed_file: false,
                });
            }
            DraftOperationKind::Delete => {
                let connector = hosts.get(operation.connector_id)?;
                let url = Some(
                    connector
                        .public_url(&operation.path)
                        .unwrap_or_else(|| inventory::placeholder_address(&operation.path)),
                );
                let mut referring: Vec<String> = Vec::new();
                // The feed XML of a feed of the library is the feed itself.
                // A feed does not give its own address in `urls`, so this
                // check is necessary (ADR 0035 item 17).
                for other in &all_feeds {
                    if other.connector_id == Some(operation.connector_id)
                        && other.path.as_deref() == Some(operation.path.as_str())
                    {
                        let local_move = other.id == feed_row.id
                            && connector.public_url(&operation.path).is_none()
                            && collection
                                .draft_feed_move(other.id)?
                                .is_some_and(|movement| {
                                    movement.connector_id == operation.connector_id
                                        && movement.path != operation.path
                                });
                        if !local_move {
                            referring.push(feed_title(other, language));
                        }
                    }
                }
                if let Some(url) = url.as_deref() {
                    if !deleting_feed
                        && (urls.iter().any(|address| address == url)
                            || crate::audio_replace::shared_source(collection, feed_row.id, url)?)
                    {
                        referring.push(feed_title(feed_row, language));
                    }
                    for other in &all_feeds {
                        if other.id != feed_row.id
                            && (feed_refers_in_library(library, other, url)
                                || feed_draft_refers(collection, other, url))
                        {
                            referring.push(feed_title(other, language));
                        }
                    }
                }
                if collection.is_feed_pointer(operation.connector_id, &operation.path)? {
                    blocked.push(BlockedDelete {
                        connector_id: operation.connector_id,
                        path: operation.path.clone(),
                        feed_titles: Vec::new(),
                        operation_id: operation.id.0,
                        pointer: true,
                    });
                } else if referring.is_empty() {
                    let size = collection
                        .host_file(operation.connector_id, &operation.path)?
                        .map_or(0, |file| file.size);
                    operations.push(HostOperation {
                        kind: OperationKind::Delete,
                        connector_id: operation.connector_id,
                        path: operation.path.clone(),
                        size,
                        library_file_id: None,
                        url,
                        operation_id: Some(operation.id.0),
                        waiting: false,
                        deletes_feed_file: false,
                    });
                } else {
                    blocked.push(BlockedDelete {
                        connector_id: operation.connector_id,
                        path: operation.path.clone(),
                        feed_titles: referring,
                        operation_id: operation.id.0,
                        pointer: false,
                    });
                }
            }
        }
    }

    // The feed file goes last, so that a failed deletion of a different file
    // leaves the feed as it was (ADR 0131 item 12).
    if deleting_feed {
        let (connector_id, path) = writable(feed_row)?;
        let held_by_other = all_feeds.iter().any(|other| {
            other.id != feed_row.id
                && other.connector_id == Some(connector_id)
                && other.path.as_deref() == Some(path)
        });
        if collection.is_feed_pointer(connector_id, path)? || held_by_other {
            return Err(PipelineError::new(
                PipelineErrorKind::InvalidOperation,
                format!(
                    "ADR 0131 item 13: {path} is a pointer file or the file of a different feed, so Studio does not delete it"
                ),
            ));
        }
        let size = collection
            .host_file(connector_id, path)?
            .map_or(0, |file| file.size);
        operations.push(HostOperation {
            kind: OperationKind::Delete,
            connector_id,
            path: path.to_owned(),
            size,
            library_file_id: None,
            url: hosts.get(connector_id)?.public_url(path),
            operation_id: None,
            waiting: false,
            deletes_feed_file: true,
        });
    }

    Ok((operations, blocked))
}

/// The bytes that [`diff_id`] adds for each host operation: its kind, its
/// host, its path and its SHA-256, in sequence (ADR 0036 item 14). The
/// bytes change when an operation changes.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or a host fails.
fn operation_bytes(
    collection: &Collection,
    hosts: &Hosts,
    operations: &[HostOperation],
) -> Result<Vec<u8>, PipelineError> {
    let mut bytes = Vec::new();
    for operation in operations {
        bytes.push(0);
        bytes.extend_from_slice(operation.kind.as_str().as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(operation.connector_id.0.to_string().as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(operation.path.as_bytes());
        bytes.push(0);
        let sha256 = match operation.library_file_id {
            Some(id) => collection
                .library_file(LibraryFileId(id))?
                .sha256
                .unwrap_or_default(),
            None => {
                inventory::host_sha(collection, hosts, operation.connector_id, &operation.path)?
                    .unwrap_or_default()
            }
        };
        bytes.extend_from_slice(sha256.as_bytes());
        if let Some(id) = operation.library_file_id {
            let file = collection.library_file(LibraryFileId(id))?;
            if let Some(mark) = crate::audio_replace::mark_for(collection, file.feed_id, operation)?
            {
                bytes.push(0);
                bytes.extend_from_slice(mark.stamp.as_bytes());
            }
        }
    }
    Ok(bytes)
}

/// Put a file into the release folder of a feed, and keep its row in the
/// library (ADR 0036 item 5).
///
/// A file with the same name as a file that Studio put there already,
/// and with the same SHA-256, is the same file: the function gives its
/// row again, and does not move `source`. A file with the same name and
/// different bytes gives [`PipelineErrorKind::FileExists`], and `source`
/// stays where it was.
///
/// `replaces` gives the current address of the field. The first import records the path and its file host.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::NoFolder`] when the feed has no release
/// folder yet. Gives [`PipelineErrorKind::FileExists`] when a different
/// file is at `file_name` already. Gives a [`PipelineError`] when Studio
/// cannot read `source`, or cannot write the release folder, or the
/// collection fails.
#[expect(clippy::too_many_arguments)]
pub fn import_into_library(
    collection: &Collection,
    library: &Library,
    hosts: &Hosts,
    id: FeedId,
    source: &Path,
    file_name: &str,
    media_type: &str,
    replaces: Option<&str>,
) -> Result<ImportedFile, PipelineError> {
    import_file(
        collection,
        library,
        hosts,
        id,
        source,
        file_name,
        media_type,
        NameConflict::Refuse,
        replaces,
    )
}

/// Put the new audio file of a track into the release folder, as
/// [`import_into_library`] does, for a replacement of the audio of the
/// track (ADR 0040 items 2 and 3).
///
/// When a different file is at `file_name`, the new file gets the hash
/// name of ADR 0035 item 16 in the release folder, for example
/// `01 Song.3f9a2c1d.mp3`. Studio does not write over the file from
/// before.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::NoFolder`] when the feed has no release
/// folder yet. Gives [`PipelineErrorKind::FileExists`] when a different
/// file is at the hash name too. Gives a [`PipelineError`] when Studio
/// cannot read `source`, or cannot write the release folder, or the
/// collection fails.
#[expect(clippy::too_many_arguments)]
pub fn import_replacement_into_library(
    collection: &Collection,
    library: &Library,
    hosts: &Hosts,
    id: FeedId,
    source: &Path,
    file_name: &str,
    media_type: &str,
    replaces: Option<&str>,
) -> Result<ImportedFile, PipelineError> {
    if replaces.is_some()
        && collection.draft(id)?.is_none()
        && let Some(connector) = collection.feed(id)?.connector_id
        && !hosts.get(connector)?.is_manual()
    {
        start_draft(collection, hosts.get(connector)?, id)?;
    }
    import_file(
        collection,
        library,
        hosts,
        id,
        source,
        file_name,
        media_type,
        NameConflict::HashName,
        replaces,
    )
}

/// Set import names for audio, images and lyrics
///
/// A lossless file uses the stem of its MP3 file. Existing files keep their bytes.
///
/// # Errors
/// Gives a pipeline error when a file or the collection cannot be read.
pub fn name_import(
    collection: &Collection,
    library: &Library,
    id: FeedId,
    imported: &mut crate::media::Imported,
    place: &crate::media::ImportPlace,
) -> Result<(), PipelineError> {
    name_import_with_reserved(collection, library, id, imported, place, &[])
}

/// Set the names of a staged file before its import.
///
/// `inspected` has the facts of [`crate::media::inspect`]. A WAV file or a
/// FLAC file gets the name of its MP3 file, and `lossless` gets the FLAC
/// name. The names in `reserved` belong to earlier files of the same import.
///
/// Gives `false` when a file with that name exists and only the bytes of a
/// converted file can show if it is the same file. The caller then converts
/// the file and uses [`name_import_with_reserved`]. Thus a preview converts
/// no file without need.
///
/// # Errors
/// Gives a pipeline error when a file or the collection cannot be read.
pub fn name_staged_import(
    collection: &Collection,
    library: &Library,
    id: FeedId,
    inspected: &mut crate::media::Imported,
    place: &crate::media::ImportPlace,
    reserved: &[String],
) -> Result<bool, PipelineError> {
    if !matches!(inspected.media_type.as_str(), "audio/wav" | "audio/flac") {
        name_import_with_reserved(collection, library, id, inspected, place, reserved)?;
        return Ok(true);
    }
    let lossless = crate::media::ImportedFile {
        file_name: Path::new(&inspected.file_name)
            .with_extension("flac")
            .to_string_lossy()
            .into_owned(),
        path: inspected.path.clone(),
        media_type: "audio/flac".to_owned(),
        size: inspected.size,
    };
    let mut planned = inspected.clone();
    planned.lossless = Some(lossless);
    let named = plan_import_names(
        collection,
        library,
        id,
        &mut planned,
        place,
        reserved,
        &|_| Ok(None),
    )?;
    if named {
        *inspected = planned;
    }
    Ok(named)
}

/// Set import names with the names of earlier files reserved.
///
/// # Errors
/// Gives a pipeline error when a file or the collection cannot be read.
pub fn name_import_with_reserved(
    collection: &Collection,
    library: &Library,
    id: FeedId,
    imported: &mut crate::media::Imported,
    place: &crate::media::ImportPlace,
    reserved: &[String],
) -> Result<(), PipelineError> {
    let hash = |path: &Path| file_sha256(path).map(Some);
    plan_import_names(collection, library, id, imported, place, reserved, &hash)?;
    Ok(())
}

fn file_sha256(path: &Path) -> Result<String, PipelineError> {
    crate::digest::sha256_file(path)
        .map_err(|error| PipelineError::new(PipelineErrorKind::Connector, error.to_string()))
}

/// Set the names of an import. `hash` gives the SHA-256 of a new file, or
/// none when the file does not exist yet. Gives `false` and sets no name
/// when the plan needs a hash that `hash` does not give.
fn plan_import_names(
    collection: &Collection,
    library: &Library,
    id: FeedId,
    imported: &mut crate::media::Imported,
    place: &crate::media::ImportPlace,
    reserved: &[String],
    hash: &dyn Fn(&Path) -> Result<Option<String>, PipelineError>,
) -> Result<bool, PipelineError> {
    use crate::media::{copy_asset_name, unique_copy_asset_name};
    let row = collection.feed(id)?;
    let folder = row.folder.as_deref();
    let files = collection.library_files(id)?;
    let mut names: HashSet<String> = files.iter().map(|file| file.path.clone()).collect();
    if let Some(root) = folder.map(|folder| library.path(folder, ""))
        && root.exists()
    {
        for entry in std::fs::read_dir(root)
            .map_err(|error| PipelineError::new(PipelineErrorKind::Connector, error.to_string()))?
        {
            let entry = entry.map_err(|error| {
                PipelineError::new(PipelineErrorKind::Connector, error.to_string())
            })?;
            names.insert(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.extend(reserved.iter().cloned());
    let main_name = place.file_name(
        &imported.file_name,
        &imported.media_type,
        &names,
        is_podcast(row.medium.as_deref()),
    );
    // Gives none when the answer needs the bytes of a file that does not exist yet.
    let available = |name: &str, source: &Path| -> Result<Option<bool>, PipelineError> {
        if reserved.iter().any(|reserved| reserved == name) {
            return Ok(Some(false));
        }
        if !names.contains(name) {
            return Ok(Some(true));
        }
        let Some(hash) = hash(source)? else {
            return Ok(None);
        };
        if let Some(file) = files.iter().find(|file| file.path == name)
            && file.sha256.as_deref() != Some(hash.as_str())
        {
            return Ok(Some(false));
        }
        let Some(folder) = folder else {
            return Ok(Some(true));
        };
        let path = library.path(folder, name);
        if !path.exists() {
            return Ok(Some(true));
        }
        Ok(Some(file_sha256(&path)? == hash))
    };
    let mut rejected = HashSet::new();
    loop {
        let candidate = unique_copy_asset_name(main_name.clone(), &mut rejected);
        let stem = Path::new(&candidate)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("track");
        let lossless = imported
            .lossless
            .as_ref()
            .map(|file| copy_asset_name(&file.file_name, &file.media_type, stem));
        match available(&candidate, &imported.path)? {
            None => return Ok(false),
            Some(false) => continue,
            Some(true) => {}
        }
        if let (Some(name), Some(file)) = (&lossless, &imported.lossless) {
            match available(name, &file.path)? {
                None => return Ok(false),
                Some(false) => continue,
                Some(true) => {}
            }
        }
        imported.file_name = candidate;
        if let (Some(file), Some(name)) = (&mut imported.lossless, lossless) {
            file.file_name = name;
        }
        return Ok(true);
    }
}

/// Check that one of the new files is the removed pending file at `path`:
/// it has the same name and the same SHA-256 (ADR 0105 item 10). The user
/// adds the file again with an upload. `files` gives the name and the
/// path of each file that the import will put in the library.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::NotFound`] when the feed has no removed
/// pending file at `path`. Gives [`PipelineErrorKind::FileExists`] when no
/// new file has the name and the SHA-256 of that file.
pub fn check_restore(
    collection: &Collection,
    id: FeedId,
    path: &str,
    files: &[(&str, &Path)],
) -> Result<(), PipelineError> {
    let row = collection
        .library_files(id)?
        .into_iter()
        .find(|file| file.path == path && !file.local && file.removed_at.is_some())
        .ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::NotFound,
                format!("{path} is not a file that Studio removed"),
            )
        })?;
    let wrong = || {
        PipelineError::new(
            PipelineErrorKind::FileExists,
            format!(
                "this is not the file {path} that Studio removed: the name or the bytes differ"
            ),
        )
    };
    let (_, source) = files
        .iter()
        .find(|(name, _)| *name == path)
        .ok_or_else(wrong)?;
    let sha256 = crate::digest::sha256_file(source).map_err(|error| {
        PipelineError::new(
            PipelineErrorKind::Connector,
            format!("{}: cannot read the file: {error}", source.display()),
        )
    })?;
    if row.sha256.as_deref() == Some(sha256.as_str()) {
        Ok(())
    } else {
        Err(wrong())
    }
}

/// What an import does when a different file is at its name in the
/// release folder.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NameConflict {
    /// Give [`PipelineErrorKind::FileExists`] (ADR 0036 item 5).
    Refuse,
    /// Use the hash name of ADR 0035 item 16 (ADR 0040 item 3).
    HashName,
}

#[allow(clippy::too_many_arguments)]
fn import_file(
    collection: &Collection,
    library: &Library,
    hosts: &Hosts,
    id: FeedId,
    source: &Path,
    file_name: &str,
    media_type: &str,
    conflict: NameConflict,
    replaces: Option<&str>,
) -> Result<ImportedFile, PipelineError> {
    let feed_row = collection.feed(id)?;
    let folder = feed_row.folder.clone().ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::NoFolder,
            text::message("error-release-no-folder", &[]),
        )
    })?;

    // Read the SHA-256 of the source file first, to compare it with a
    // file that is already at this name, before Studio moves it into the
    // library (ADR 0036 item 5).
    let bytes = std::fs::read(source).map_err(|error| {
        PipelineError::new(
            PipelineErrorKind::Connector,
            format!(
                "{}: cannot read the file to import: {error}",
                source.display()
            ),
        )
    })?;
    let sha256 = sha256_hex(&[&bytes]);

    let mut replacement = replaces
        .filter(|_| conflict == NameConflict::HashName && media_type.starts_with("audio/"))
        .map(|address| {
            crate::audio_replace::select(collection, library, hosts, &feed_row, file_name, address)
        })
        .transpose()?
        .flatten();
    let files = collection.library_files(id)?;
    let mut file_name = file_name.to_owned();
    if conflict == NameConflict::HashName
        && (replacement.is_some()
            || files.iter().any(|file| {
                file.path == file_name && file.sha256.as_deref() != Some(sha256.as_str())
            }))
    {
        file_name = inventory::hash_name(&file_name, &sha256);
    }
    if conflict == NameConflict::HashName {
        crate::audio_replace::separate_selection(
            collection,
            id,
            &files,
            &mut replacement,
            &mut file_name,
            &sha256,
        )?;
        file_name =
            crate::audio_replace::unrecorded_name(library, &folder, &files, &file_name, &sha256);
    }
    let file_name = file_name.as_str();
    let existing = files.into_iter().find(|file| file.path == file_name);
    let library_file_id = match existing {
        Some(file) if file.sha256.as_deref() == Some(sha256.as_str()) => {
            if file.removed_at.is_some() && !file.local {
                // ADR 0105 item 10: the user adds a removed pending file
                // again. The row gets its bytes, a new import time and no
                // removal time.
                library
                    .put_file(&folder, file_name, source)
                    .map_err(|error| {
                        PipelineError::new(PipelineErrorKind::Connector, error.to_string())
                    })?;
                let stamp = file_stamp(&library.path(&folder, file_name));
                collection.restore_library_file(file.id, stamp.as_deref())?;
            } else {
                // The same file, imported again. Studio keeps the one copy,
                // and removes the file that the caller sent (ADR 0036
                // item 5).
                let _ = std::fs::remove_file(source);
            }
            file.id
        }
        Some(_) => {
            return Err(PipelineError::new(
                PipelineErrorKind::FileExists,
                format!("{file_name} is in the release folder already, with different bytes"),
            ));
        }
        None => {
            library
                .put_file(&folder, file_name, source)
                .map_err(|error| {
                    PipelineError::new(PipelineErrorKind::Connector, error.to_string())
                })?;
            let stamp = file_stamp(&library.path(&folder, file_name));
            collection.add_library_file(
                id,
                file_name,
                u64::try_from(bytes.len()).unwrap_or(u64::MAX),
                Some(&sha256),
                media_type,
                true,
                None,
                stamp.as_deref(),
            )?
        }
    };

    let file = collection.library_file(library_file_id)?;
    if let Some(mark) = replacement.as_mut() {
        mark.file = file.id;
        collection.put_audio_replacement(id, mark)?;
    }
    let planned = inventory::ReleasePlanner::new(collection, hosts, &feed_row)?
        .plan_import(&file, replaces)?;
    collection.keep_library_file_path(file.id, planned.connector_id, &planned.path)?;
    Ok(ImportedFile {
        library_file_id,
        planned,
    })
}

/// True when a library file is in use by the draft of its feed: its
/// planned URL, or the URL of one of its copies, is an address of the
/// draft (ADR 0036 item 11).
///
/// A feed with no draft refers to no address, so the function gives
/// `false`.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or a host fails.
pub fn library_file_in_use(
    collection: &Collection,
    hosts: &Hosts,
    file: &LibraryFile,
) -> Result<bool, PipelineError> {
    let feed_row = collection.feed(file.feed_id)?;
    let urls: Vec<String> = match draft_model(collection, file.feed_id) {
        Ok((feed, _)) => feed_addresses(&feed)
            .into_iter()
            .map(Cow::into_owned)
            .collect(),
        Err(error) if error.kind() == PipelineErrorKind::NoDraft => Vec::new(),
        Err(error) => return Err(error),
    };
    let planned = inventory::planned_path(collection, hosts, &feed_row, file)?;
    if planned.url.is_some_and(|url| urls.contains(&url)) {
        return Ok(true);
    }
    for copy in inventory::copies(collection, hosts, file)? {
        if copy.url.is_some_and(|url| urls.contains(&url)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Write the draft to the host. The write also does each host operation of
/// the draft (ADR 0007, ADR 0036 items 14 and 15).
///
/// The function writes only when `approved` is the ID of the current diff.
/// It also checks that the live file still has the version that the draft
/// started from. The function keeps a snapshot of the live file first.
///
/// The sequence of the write is: each upload and copy, the feed file, a
/// check of each new address, then each deletion. With a feed move, the
/// feed file goes to the new host, then the redirect or the pointer file
/// goes to the host from before, and then the feed gets its new location
/// (ADR 0204 item 19). After the write, the
/// draft and its host operations go out. Studio then scans each host that
/// the write touched (ADR 0384 item 16).
///
/// # Errors
///
/// Gives [`PipelineErrorKind::DiffNotApproved`],
/// [`PipelineErrorKind::BadMoveLink`],
/// [`PipelineErrorKind::WaitingForDownload`],
/// [`PipelineErrorKind::BadAddress`], [`PipelineErrorKind::BadKey`] or
/// [`PipelineErrorKind::Conflict`] before any file changes on a host.
///
/// Gives [`PipelineErrorKind::FileExists`] when a file exists already at
/// the planned path of an upload or a copy. Gives
/// [`PipelineErrorKind::NotVerified`] when a written file is missing or has a different size.
/// Gives [`PipelineErrorKind::NotReachable`] when Studio cannot read a public address.
/// After either check fails, Studio deletes no file. The draft then starts from
/// the written feed file. It keeps each deletion, and it gets a
/// confirmation for each new file (ADR 0043 item 9).
///
/// Gives [`PipelineErrorKind::Conflict`] when a host file changed after
/// the scan, before its deletion. The feed file stays written.
pub fn write_draft(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    reader: &dyn FeedReader,
    id: FeedId,
    approved: &DiffId,
) -> Result<Version, PipelineError> {
    write_draft_confirmed(
        collection, hosts, library, addresses, reader, id, approved, None,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "the write also takes the confirmed title"
)]
pub(crate) fn write_draft_confirmed(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    reader: &dyn FeedReader,
    id: FeedId,
    approved: &DiffId,
    confirm: Option<&str>,
) -> Result<Version, PipelineError> {
    write_draft_signed_inner(
        collection,
        hosts,
        library,
        addresses,
        LinkCheck::Check(reader),
        id,
        approved,
        &[],
        unix_now(),
        None,
        None,
        confirm,
        &IndexAtAddress::NotAsked,
    )
}

/// The same as [`write_draft`], for a feed with no connector. The draft
/// needs a host choice. `web` reads the public address of the feed, so that
/// the network policy of the caller applies (ADR 0067 items 8 to 11).
///
/// # Errors
///
/// Gives the errors of [`write_draft_signed`].
#[expect(
    clippy::too_many_arguments,
    reason = "write_draft gives its arguments and the client of the public address"
)]
pub fn write_public_draft(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    reader: &dyn FeedReader,
    web: &crate::web::Web,
    id: FeedId,
    approved: &DiffId,
) -> Result<Version, PipelineError> {
    write_draft_signed(
        collection,
        hosts,
        library,
        addresses,
        LinkCheck::Check(reader),
        id,
        approved,
        &[],
        unix_now(),
        Some(web),
    )
}

/// How a write treats the links of its draft (ADR 0126 stage 1).
#[derive(Clone, Copy)]
pub enum LinkCheck<'a> {
    /// Run stage 1. The reader reads each followed URL.
    Check(&'a dyn FeedReader),
    /// Use the stage 1 report that the caller made without the workspace lock.
    Checked(&'a dyn FeedReader, &'a CheckedLinks),
    /// A granted write: it changes no link, makes no read and gets no
    /// refusal from stage 1 (ADR 0126 item 26). Only `write_granted` passes
    /// this value.
    GrantedWrite,
}

/// The URL of a draft (ADR 0126 item 4): the destination of the move, else
/// the public address of the feed (ADR 0021). Gives `None` for a feed on a
/// file host with no public address.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the host set fails.
fn draft_url(
    hosts: &Hosts,
    row: &FeedRow,
    feed_move: Option<&FeedMove>,
) -> Result<Option<String>, PipelineError> {
    if let Some(moved) = feed_move {
        return Ok(moved.url.clone());
    }
    if let Some(url) = &row.public_url {
        return Ok(Some(url.clone()));
    }
    Ok(match writable(row) {
        Ok((connector_id, path)) => hosts.get(connector_id)?.public_url(path),
        Err(_) => None,
    })
}

/// The URL of the draft of a feed for the check of the time of a server
/// (ADR 0127 item 7): the destination of its move, else its public address.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or the host set fails.
pub fn time_url(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
) -> Result<Option<String>, PipelineError> {
    let row = collection.feed(id)?;
    let moved = feed_move(collection, hosts, &row)?;
    draft_url(hosts, &row, moved.as_ref())
}

/// The owned facts of a draft that stage 1 of ADR 0126 examines. The self
/// link counts as changed when it differs from the self link of the base.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the host set fails.
fn link_inputs(
    hosts: &Hosts,
    row: &FeedRow,
    draft: &DraftRow,
    feed: &Feed,
    feed_move: Option<&FeedMove>,
) -> Result<OwnedDraftLinks, PipelineError> {
    let url = draft_url(hosts, row, feed_move)?;
    let base_self = Document::parse_bytes(&draft.base_xml)
        .ok()
        .and_then(|doc| Feed::read(&doc).ok())
        .and_then(|base| base.self_url().map(str::to_owned));
    let self_changed = feed.self_url() != base_self.as_deref();
    let destination = feed_move.and_then(|moved| moved.url.clone());
    Ok(OwnedDraftLinks {
        feed: feed.clone(),
        url,
        self_changed,
        destination,
    })
}

/// The facts of the draft of a feed for the check of stage 1. The function
/// makes no network read, so a caller can hold a lock while it runs, and
/// then release the lock before [`OwnedDraftLinks::report`] reads the
/// network.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft, or the collection
/// or the host set fails.
pub fn link_inputs_for(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
) -> Result<OwnedDraftLinks, PipelineError> {
    let row = collection.feed(id)?;
    let draft = current_draft(collection, id)?;
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    let moved = feed_move(collection, hosts, &row)?;
    link_inputs(hosts, &row, &draft, &feed, moved.as_ref())
}

/// Get the inputs for stage 1 without reading the destinations or Music Index.
///
/// # Errors
///
/// Gives a pipeline error when Studio cannot read the draft or its host.
pub fn stage_one_for(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
) -> Result<StageOne, PipelineError> {
    let row = collection.feed(id)?;
    let draft = current_draft(collection, id)?;
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    let moved = feed_move(collection, hosts, &row)?;
    let defer_destination = if let Some(moved) = &moved {
        crate::manual_upload::temporary_base(&collection.connector(moved.connector_id)?).is_some()
            && row
                .connector_id
                .is_none_or(|host| host == moved.connector_id)
    } else {
        false
    };
    stage_one(
        hosts,
        &row,
        &draft,
        &feed,
        moved.as_ref(),
        defer_destination,
    )
}

fn stage_one(
    hosts: &Hosts,
    row: &FeedRow,
    draft: &DraftRow,
    feed: &Feed,
    moved: Option<&FeedMove>,
    defer_destination: bool,
) -> Result<StageOne, PipelineError> {
    let links = link_inputs(hosts, row, draft, feed, moved)?;
    let replaced_guid = moved
        .and_then(|moved| moved.replaces_file.as_ref())
        .and_then(|mark| mark.guid.as_ref())
        .filter(|old| {
            !has_placeholder_guid(old)
                && feed
                    .podcast_guid
                    .as_deref()
                    .is_some_and(|new| new != *old && !has_placeholder_guid(new))
        })
        .cloned();
    Ok(StageOne {
        links,
        replaced_guid,
        defer_destination,
    })
}

/// The refusals and the notices of stage 1 for the draft of a feed, for
/// Review (ADR 0126 items 6 and 13). The function changes nothing. It
/// makes the same reads as the start of a write.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft, or the collection
/// or the host set fails.
pub fn check_links(
    collection: &Collection,
    hosts: &Hosts,
    reader: &dyn FeedReader,
    id: FeedId,
) -> Result<LinkReport, PipelineError> {
    Ok(link_inputs_for(collection, hosts, id)?.report(reader))
}

/// Encode each space in the address of each release of a feed as `%20` (ADR
/// 0023 item 9). The draft changes through the model, so the diff shows only
/// this change. The function writes no file.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::StaleRevision`] when `sent_revision` is not the
/// revision of the draft, and [`PipelineErrorKind::InvalidOperation`] when no
/// such address has a space. The draft then does not change.
pub fn encode_link_spaces(
    collection: &Collection,
    id: FeedId,
    sent_revision: &str,
) -> Result<DraftRow, PipelineError> {
    let draft = current_draft(collection, id)?;
    if revision(&draft) != sent_revision {
        return Err(PipelineError::new(
            PipelineErrorKind::StaleRevision,
            text::message("error-draft-changed", &[]),
        ));
    }
    let is_spaced = |item: &crate::feed::RemoteItem| {
        matches!(item.medium.as_deref(), Some("music" | "musicL"))
            && item
                .feed_url
                .as_deref()
                .is_some_and(|url| url.contains(' '))
    };
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    if !feed.remote_items.iter().any(|entry| is_spaced(entry)) {
        return Err(PipelineError::new(
            PipelineErrorKind::InvalidOperation,
            "no address of a release has a space",
        ));
    }
    let before_xml = draft.draft_xml.clone();
    let changed = changed_draft(draft, |feed| {
        for entry in &mut feed.remote_items {
            if is_spaced(entry) {
                entry.value.feed_url = entry
                    .value
                    .feed_url
                    .as_ref()
                    .map(|url| url.replace(' ', "%20"));
            }
        }
    })?;
    let changed = dated_like_base(changed, &before_xml)?;
    collection.save_draft(id, &changed)?;
    Ok(changed)
}

/// Apply a repair of ADR 0126 item 20 to the draft of a feed. "Use the
/// Public Address" sets the self link to the URL of the draft. "Remove the
/// Tag" removes `itunes:new-feed-url`. The draft changes through the model,
/// so the diff shows only this change. The function writes no file.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::StaleRevision`] when `sent_revision` is not
/// the revision of the draft, and [`PipelineErrorKind::InvalidOperation`]
/// when the repair does not apply to the draft. The draft then does not
/// change. It also gives an error when the feed has no draft.
pub fn apply_repair(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    repair: Repair,
    sent_revision: &str,
) -> Result<DraftRow, PipelineError> {
    let row = collection.feed(id)?;
    let draft = current_draft(collection, id)?;
    if revision(&draft) != sent_revision {
        return Err(PipelineError::new(
            PipelineErrorKind::StaleRevision,
            text::message("error-draft-changed", &[]),
        ));
    }
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    let moved = feed_move(collection, hosts, &row)?;
    let url = draft_url(hosts, &row, moved.as_ref())?;
    if !move_link::repair_applies(repair, &feed, url.as_deref()) {
        return Err(PipelineError::new(
            PipelineErrorKind::InvalidOperation,
            "this repair does not apply to the draft",
        ));
    }
    let before_xml = draft.draft_xml.clone();
    let changed = changed_draft(draft, |feed| match repair {
        Repair::UsePublicAddress => {
            if let Some(url) = &url {
                set_self_link(feed, url);
            }
        }
        Repair::RemoveTag => feed.new_feed_url = None,
    })?;
    let changed = dated_like_base(changed, &before_xml)?;
    collection.save_draft(id, &changed)?;
    Ok(changed)
}

/// The plan time for a write: the plan time of the feed when the plan has
/// the diff ID `approved` and has not expired at `now` (ADR 0050 item 12).
/// The write route makes the hosts with this time.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails.
pub fn plan_time_for_write(
    collection: &Collection,
    id: FeedId,
    approved: &DiffId,
    now: u64,
) -> Result<Option<u64>, PipelineError> {
    Ok(collection
        .signing_plan(id)?
        .filter(|(kept_id, plan_time)| {
            kept_id == approved.as_str() && signing_time_is_current(*plan_time, now)
        })
        .map(|(_, plan_time)| plan_time))
}

/// True if the signing plan still has time for a host write.
#[must_use]
pub fn signing_time_is_current(plan_time: u64, now: u64) -> bool {
    now < plan_time.saturating_add(PLAN_LIFETIME - PLAN_WRITE_MARGIN)
}

/// Make the planned events of each host again, and check them before the
/// first change on a host (ADR 0050 item 12).
///
/// Each connector keeps the plan that it gets here for the steps of the
/// write.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::PlanExpired`] when a host has events and the
/// feed has no plan for `approved`, or the plan expired. Gives
/// [`PipelineErrorKind::SignatureMissing`] when `signed` has no event for
/// a planned event of the user, and [`PipelineErrorKind::SignatureInvalid`]
/// when its signature or its public key is not correct.
fn check_signing_plan(
    collection: &Collection,
    hosts: &Hosts,
    changes: &BTreeMap<ConnectorId, HostChanges>,
    id: FeedId,
    approved: &DiffId,
    signed: &[nostr::prelude::Event],
    now: u64,
) -> Result<(), PipelineError> {
    let kept = plan_time_for_write(collection, id, approved, now)?;
    let mut events = Vec::new();
    for (connector_id, host_changes) in changes {
        let planned = hosts
            .get(*connector_id)?
            .plan_events(host_changes, kept.unwrap_or(now))?;
        events.extend(planned);
    }
    if events.is_empty() {
        return Ok(());
    }
    if kept.is_none() {
        return Err(PipelineError::new(
            PipelineErrorKind::PlanExpired,
            "the signing plan is missing or expired: review the diff again",
        ));
    }
    for planned in events.iter().filter(|planned| planned.user_signs) {
        let planned_id = planned.event.compute_id();
        let Some(event) = signed.iter().find(|event| event.id == planned_id) else {
            // The same event with a different public key has a different ID.
            let other_key = signed.iter().any(|event| {
                event.kind == planned.event.kind
                    && event.created_at == planned.event.created_at
                    && event.tags == planned.event.tags
                    && event.content == planned.event.content
            });
            return Err(if other_key {
                invalid_signature("a signed event has a different public key")
            } else {
                PipelineError::new(
                    PipelineErrorKind::SignatureMissing,
                    "the write needs an event that the user did not sign",
                )
            });
        };
        if event.pubkey != planned.event.pubkey {
            return Err(invalid_signature(
                "a signed event has a different public key",
            ));
        }
        if event.verify().is_err() {
            return Err(invalid_signature(
                "the signature of an event is not correct",
            ));
        }
    }
    Ok(())
}

fn invalid_signature(message: &str) -> PipelineError {
    PipelineError::new(PipelineErrorKind::SignatureInvalid, message)
}

/// The same as [`write_draft`], with the events that the user signed and
/// the time `now` in seconds after the Unix epoch (ADR 0050 item 12).
/// After the check of the diff ID, and before the first change on a host,
/// the function makes the planned events again and checks each event.
///
/// A feed with no connector needs a draft feed move and `public`, the
/// client that reads its public address. The feed XML goes to the host of
/// the move, and Studio writes nothing at the address before the move
/// (ADR 0067 items 8 to 11). A feed with a connector ignores `public`.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::ReadOnly`] when a feed with no connector has
/// no draft feed move, or `public` is `None`. Gives
/// [`PipelineErrorKind::Conflict`] when its public address gives other
/// bytes than the base of the draft, and [`PipelineErrorKind::FileExists`]
/// when the new host has a file at the path. Gives the errors of
/// [`write_draft`]. It also gives
/// [`PipelineErrorKind::PlanExpired`], [`PipelineErrorKind::SignatureMissing`]
/// and [`PipelineErrorKind::SignatureInvalid`] before any file changes on
/// a host.
#[expect(
    clippy::too_many_arguments,
    reason = "write_draft gives its arguments and the two new values"
)]
pub fn write_draft_signed(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    links: LinkCheck<'_>,
    id: FeedId,
    approved: &DiffId,
    signed: &[nostr::prelude::Event],
    now: u64,
    public: Option<&crate::web::Web>,
) -> Result<Version, PipelineError> {
    write_draft_signed_inner(
        collection,
        hosts,
        library,
        addresses,
        links,
        id,
        approved,
        signed,
        now,
        public,
        None,
        None,
        &IndexAtAddress::NotAsked,
    )
}

/// The same as [`write_draft_signed`], with checks of changed live streams.
///
/// # Errors
///
/// Gives the errors of [`write_draft_signed`], or the stream type error of
/// ADR 0187 item 2.
#[expect(
    clippy::too_many_arguments,
    reason = "the checked write needs the arguments of write_draft_signed"
)]
pub fn write_draft_signed_checked(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    links: LinkCheck<'_>,
    streams: &dyn crate::stream::StreamCheck,
    id: FeedId,
    approved: &DiffId,
    signed: &[nostr::prelude::Event],
    now: u64,
    public: Option<&crate::web::Web>,
) -> Result<Version, PipelineError> {
    write_draft_signed_inner(
        collection,
        hosts,
        library,
        addresses,
        links,
        id,
        approved,
        signed,
        now,
        public,
        Some(streams),
        None,
        &IndexAtAddress::NotAsked,
    )
}

/// Write with the title that confirms a feed GUID change (ADR 0249 item 4).
///
/// # Errors
///
/// Gives the errors of [`write_draft_signed_checked`] and GUID errors from
/// ADR 0249 item 4.
#[expect(
    clippy::too_many_arguments,
    reason = "the checked write takes the established write inputs"
)]
pub fn write_draft_signed_checked_confirmed(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    links: LinkCheck<'_>,
    streams: &dyn crate::stream::StreamCheck,
    id: FeedId,
    approved: &DiffId,
    signed: &[nostr::prelude::Event],
    now: u64,
    public: Option<&crate::web::Web>,
    confirm: Option<&str>,
) -> Result<Version, PipelineError> {
    write_draft_signed_checked_confirmed_at(
        collection,
        hosts,
        library,
        addresses,
        links,
        streams,
        id,
        approved,
        signed,
        now,
        public,
        confirm,
        &IndexAtAddress::NotAsked,
    )
}

/// Write after the API reads Music Index at the public address (ADR 0249 item 9).
///
/// # Errors
///
/// Gives the errors of [`write_draft_signed_checked_confirmed`].
#[expect(
    clippy::too_many_arguments,
    reason = "the checked write takes the established write inputs"
)]
pub fn write_draft_signed_checked_confirmed_at(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    links: LinkCheck<'_>,
    streams: &dyn crate::stream::StreamCheck,
    id: FeedId,
    approved: &DiffId,
    signed: &[nostr::prelude::Event],
    now: u64,
    public: Option<&crate::web::Web>,
    confirm: Option<&str>,
    index_at_address: &IndexAtAddress,
) -> Result<Version, PipelineError> {
    write_draft_signed_inner(
        collection,
        hosts,
        library,
        addresses,
        links,
        id,
        approved,
        signed,
        now,
        public,
        Some(streams),
        confirm,
        index_at_address,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "the write has the arguments of write_draft_signed and its optional checker"
)]
#[expect(
    clippy::too_many_lines,
    reason = "the write is one sequence of steps, and it reads best in one function"
)]
fn write_draft_signed_inner(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    links: LinkCheck<'_>,
    id: FeedId,
    approved: &DiffId,
    signed: &[nostr::prelude::Event],
    now: u64,
    public: Option<&crate::web::Web>,
    streams: Option<&dyn crate::stream::StreamCheck>,
    confirm: Option<&str>,
    index_at_address: &IndexAtAddress,
) -> Result<Version, PipelineError> {
    let row = collection.feed(id)?;
    // A feed with no connector writes to the host of its draft feed move.
    let from_host = if row.connector_id.is_some() {
        let (connector_id, path) = writable(&row)?;
        Some((connector_id, path.to_owned()))
    } else {
        None
    };
    let (connector_id, path) = if let Some(host) = &from_host {
        host.clone()
    } else {
        let target = public_target(collection, &row)?.ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::ReadOnly,
                "choose a file host for this feed first",
            )
        })?;
        if public.is_none() {
            return Err(PipelineError::new(
                PipelineErrorKind::ReadOnly,
                format!(
                    "feed {} has no connector, so Studio cannot write it here",
                    id.0
                ),
            ));
        }
        target
    };
    let connector = hosts.get(connector_id)?;
    let draft = current_draft(collection, id)?;
    let draft = if matches!(links, LinkCheck::GrantedWrite) {
        draft
    } else {
        one_cover(draft)?
    };
    let feed = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    // The write replaces this copy, so read it first (ADR 0386 item 22). A feed
    // that Studio did not write yet has its hosted copy as the draft base.
    let written_before = written_copy(collection, Some(library), &row)
        .or_else(|| Feed::read(&Document::parse_bytes(&draft.base_xml).ok()?).ok());
    let hidden = feed.hidden();
    let change = hide_change(collection, id, &draft, &feed)?;
    let guid_change = guid_change_of(
        row.known_guid.as_deref(),
        &feed,
        collection
            .draft_feed_move(id)?
            .and_then(|movement| movement.replace),
        index_at_address,
    );
    if guid_change.is_some() && matches!(links, LinkCheck::GrantedWrite) {
        return Err(PipelineError::new(
            PipelineErrorKind::GuidChangeRefused,
            "ADR 0249 item 5: a connected app cannot change the feed GUID",
        ));
    }
    check_guid_confirmation(guid_change.as_ref(), confirm)?;
    let (operations, _blocked) = if matches!(links, LinkCheck::GrantedWrite) {
        (Vec::new(), Vec::new())
    } else {
        host_operations(collection, library, hosts, &row, &feed, false, Language::En)?
    };
    let feed_move = feed_move(collection, hosts, &row)?;
    let destination_id = feed_move
        .as_ref()
        .map_or(connector_id, |moved| moved.connector_id);
    let temporary_base =
        crate::manual_upload::temporary_base(&collection.connector(destination_id)?);
    // ADR 0360 item 2: the write makes no request to the final address of a
    // temporary area. A move from a different file host keeps the read of
    // stage 2, because that file host gets a pointer to the new address
    // (ADR 0126 items 14 to 16).
    let defer_destination = temporary_base.is_some()
        && from_host
            .as_ref()
            .is_none_or(|(old, _)| *old == destination_id);
    let deleting_feed = collection.has_draft_feed_delete(id)?;
    if deleting_feed {
        // ADR 0131 item 12: a delete changes no feed XML and moves no feed.
        let raw = current_draft(collection, id)?;
        if feed_move.is_some() || raw.draft_xml != raw.base_xml || from_host.is_none() {
            return Err(PipelineError::new(
                PipelineErrorKind::InvalidOperation,
                "ADR 0131 item 12: a delete of the feed file has no edit and no feed move",
            ));
        }
    }
    if !deleting_feed {
        crate::person_feed::check_write_dependencies(collection, id, &feed)?;
    }
    let mut extra = operation_bytes(collection, hosts, &operations)?;
    extra.extend(feed_move_bytes(feed_move.as_ref()));
    let granted = matches!(links, LinkCheck::GrantedWrite);
    let (announcements, announce_skip) = plan_announcements(
        collection,
        hosts,
        &row,
        feed_move.as_ref(),
        &operations,
        &change,
        granted,
    )?;
    extra.extend(announce_bytes(&announcements, announce_skip));
    if &diff_id(&draft, &extra) != approved {
        return Err(PipelineError::new(
            PipelineErrorKind::DiffNotApproved,
            "the draft changed after the diff was approved; approve the new diff",
        ));
    }
    let temporary_package = if temporary_base.is_some() && !deleting_feed {
        Some(crate::manual_upload::folder_package_files(
            collection,
            library,
            &row,
            destination_id,
            &operations,
        )?)
    } else {
        None
    };
    // ADR 0126 stage 1: a bad link stops the write before any file
    // changes. A granted write changes no link and makes no read
    // (ADR 0126 item 26).
    if !granted {
        let stage = stage_one(
            hosts,
            &row,
            &draft,
            &feed,
            feed_move.as_ref(),
            defer_destination && feed_move.is_some(),
        )?;
        let refusal = match links {
            LinkCheck::Check(reader) => stage.report(reader, None).refusal,
            LinkCheck::Checked(_, checked) if checked.matches(&stage) => {
                checked.report().refusal.clone()
            }
            LinkCheck::Checked(..) => {
                return Err(PipelineError::new(
                    PipelineErrorKind::DiffNotApproved,
                    "The draft links changed. Examine the diff again.",
                ));
            }
            LinkCheck::GrantedWrite => unreachable!(),
        };
        if let Some(refusal) = refusal {
            return Err(PipelineError::refused(refusal));
        }
    }
    // ADR 0105 item 10: a pending file that Studio removed stops the write.
    let missing = removed_pending_files(collection, &operations)?;
    if !missing.is_empty() {
        return Err(PipelineError::new(
            PipelineErrorKind::FileMissing,
            text::message(
                "error-files-gone",
                &[("paths", Value::Text(&missing.join(", ")))],
            ),
        ));
    }
    // ADR 0204 item 12: no file changes while a download is not complete.
    if let Some(waiting) = operations.iter().find(|operation| operation.waiting) {
        return Err(PipelineError::new(
            PipelineErrorKind::WaitingForDownload,
            text::message(
                "error-waiting-download",
                &[("path", Value::Text(&waiting.path))],
            ),
        ));
    }
    check_written_values(&feed, &draft, granted)?;
    if let Some(streams) = streams {
        check_changed_streams(&draft, streams, granted)?;
    }
    // ADR 0122 item 10: the file of an expired temporary area is gone, so
    // the draft of its feed has no file to compare with.
    let source_gone = match &from_host {
        Some((source, _)) => {
            crate::connector::is_expired_temporary(&collection.connector(*source)?)
        }
        None => false,
    };
    let live = if from_host.is_some() {
        let live = if connector.is_manual() {
            match connector.read(&path)? {
                Some(file) => Some(file),
                None => collection
                    .written_xml(id)?
                    .map(|bytes| crate::connector::FileRead {
                        version: crate::digest::content_version(&bytes),
                        bytes,
                        last_modified: None,
                    }),
            }
        } else {
            connector.read(&path)?
        };
        let live_version = live.as_ref().map(|f| &f.version);
        let gone = source_gone && live.is_none();
        // A public read gives a content version. A connector can give its own version.
        if !gone
            && live_version != draft.base_version.as_ref()
            && !live.as_ref().is_some_and(|file| {
                file.bytes == draft.base_xml
                    && draft.base_version.as_ref()
                        == Some(&crate::digest::content_version(&file.bytes))
            })
        {
            return Err(hosted_conflict(
                collection,
                id,
                format!("{path} changed on the file host after the draft started"),
                live.as_ref()
                    .map(|file| (file.bytes.as_slice(), file.last_modified)),
            )?);
        }
        if deleting_feed {
            // The delete needs the stamp of the inventory (ADR 0036 item 16).
            if live.is_none() || collection.host_file(connector_id, &path)?.is_none() {
                return Err(PipelineError::new(
                    PipelineErrorKind::Conflict,
                    format!("{path} is not in the inventory of the file host; scan the host again"),
                ));
            }
        }
        live
    } else {
        // The feed XML at the public address is the base of the draft, and
        // the new host has no file at the path (ADR 0067 items 9 and 10).
        if let Some(web) = public
            && !temporary_base.as_deref().is_some_and(|base| {
                row.public_url.as_deref().is_some_and(|url| {
                    let base = base.trim_end_matches('/');
                    url == base
                        || url
                            .strip_prefix(base)
                            .is_some_and(|path| path.starts_with('/'))
                })
            })
        {
            check_public_base(collection, &row, web, &draft)?;
        }
        // A placed file of this feed is replaced (ADR 0126 item 19). A file
        // that still matches the mark of the user is replaced too (ADR 0178
        // item 7).
        if let Some(found) = connector.read(&path)?
            && !collection.is_placed_feed_file(connector_id, &path, id)?
            && !matches_mark(
                &found.bytes,
                feed_move.as_ref().and_then(|m| m.replaces_file.as_ref()),
            )
        {
            return Err(PipelineError::file_exists(
                collection,
                connector_id,
                &path,
                &found.bytes,
            ));
        }
        None
    };
    // ADR 0050 item 12: the planned events are correct before the first
    // change on a host.
    let changes = host_changes(
        collection,
        library,
        &row,
        &draft,
        &operations,
        feed_move.as_ref(),
    )?;
    check_signing_plan(collection, hosts, &changes, id, approved, signed, now)?;

    // Each host that the write puts a file on, deletes a file from, or
    // writes the feed file to. Studio scans each one after the write
    // (ADR 0036 item 6).
    let mut touched: HashSet<ConnectorId> = HashSet::new();
    if !connector.is_manual() {
        touched.insert(connector_id);
    }

    // Step 1: each upload and copy puts a library file on its host.
    crate::audio_replace::check(collection, library, hosts, id, &feed)?;
    put_uploads_and_copies(collection, hosts, library, &row, &operations, &mut touched)?;

    // Step 2: the feed file. With a feed move, it goes to the new host,
    // and then the host from before points to it (ADR 0204 item 19). The
    // release folder then keeps the same bytes as the hosted file
    // (ADR 0036 item 3).
    // Each move runs stage 2 of ADR 0126 on the new file, before the
    // pointer, the snapshot and the new location of the feed (items 14
    // and 16).
    let stage_two = StageTwo {
        links,
        feed: &feed,
        defer_destination,
    };
    let version = if from_host.is_none() {
        let target = PublicTarget {
            connector,
            connector_id,
            path: &path,
        };
        put_public_feed_file(
            collection,
            hosts,
            id,
            &target,
            &draft,
            feed_move.as_ref(),
            &stage_two,
        )
    } else if deleting_feed {
        // ADR 0131 item 12: a snapshot of the file comes first. The file
        // itself goes in step 4, with its stamp.
        match &live {
            Some(file) => collection
                .add_snapshot(id, &file.version, &file.bytes)
                .map(|_| file.version.clone())
                .map_err(PipelineError::from),
            None => Err(PipelineError::new(
                PipelineErrorKind::NotFound,
                format!("{path} does not exist on the file host"),
            )),
        }
    } else if let Some(moved) = &feed_move {
        if source_gone {
            put_feed_from_expired(collection, hosts, id, &draft, moved, &stage_two)
        } else {
            let old = FeedHost {
                connector,
                connector_id,
                path: &path,
            };
            put_moved_feed_file(
                collection,
                hosts,
                id,
                &old,
                &draft,
                live.as_ref(),
                moved,
                &stage_two,
            )
        }
    } else {
        let expected = match &live {
            Some(file) => {
                collection.add_snapshot(id, &file.version, &file.bytes)?;
                Expected::Version(file.version.clone())
            }
            None => Expected::Absent,
        };
        connector
            .write(&path, &draft.draft_xml, &expected)
            .map_err(PipelineError::from)
    };
    let version = match version {
        Ok(version) => version,
        Err(error) => {
            // ADR 0126 item 18: the destination failed stage 2. The feed
            // keeps its location and its draft move, and the host from
            // before keeps its file.
            if error.kind() == PipelineErrorKind::BadMoveLink
                && let Some(moved) = &feed_move
                && (from_host.is_none() || moved.connector_id != connector_id || moved.path != path)
            {
                keep_refused_destination(collection, hosts, id, moved, &operations, &mut touched)?;
            }
            return Err(error);
        }
    };
    if let Some(moved) = &feed_move {
        // The destination passed stage 2, so its file is the feed now.
        collection.remove_placed_feed_file(moved.connector_id, &moved.path)?;
        // The path is no longer a pointer file (ADR 0126 item 22). The
        // record stays until here, so a stopped write that continues has
        // the same diff.
        collection.remove_feed_pointer(moved.connector_id, &moved.path)?;
    }
    touched.insert(feed_move.as_ref().map_or(connector_id, |m| m.connector_id));

    // Publish the changes of steps 1 and 2 on each host. A failure here
    // leaves the feed state, the feed location and the draft as they were
    // (ADR 0050 item 7).
    finish_hosts(collection, hosts, &touched)?;

    // The hidden file is on the host. A later step can fail, for
    // example the confirmation or a deletion. Then the next write does not
    // see the change to hidden. Thus the grants end here, and the announcement waits.
    if change.hides_feed {
        end_feed_grants(collection, id, now)?;
    }
    if hidden && change.announces {
        collection.set_setting(&hide_announce_key(id), &serde_json::Value::Bool(true))?;
    }

    // Step 4: the feed gets its new host and address, and the library
    // keeps the bytes of the file on the new host.
    if let Some(moved) = &feed_move {
        collection.set_feed_location(id, moved.connector_id, &moved.path, moved.url.as_deref())?;
        if from_host.is_none() {
            collection.set_files_connector(id, Some(moved.connector_id))?;
        }
    }
    if !deleting_feed {
        collection.record_state(id, &feed, &version)?;
        crate::outside::record_write(collection, id, &draft.draft_xml)?;
    }
    if let Some(folder) = row.folder.as_deref().filter(|_| !deleting_feed) {
        let file_name = path
            .rsplit_once('/')
            .map_or(path.as_str(), |(_, name)| name);
        library
            .write_feed_xml(folder, file_name, &draft.draft_xml)
            .map_err(|error| PipelineError::new(PipelineErrorKind::Connector, error.to_string()))?;
    }
    // ADR 0386 item 22: the Inbox gets each new link to a feed outside the
    // collection. The file is on the host, so an error here does not fail the
    // write. The next refresh finds the link again when Music Index has it.
    if !deleting_feed {
        let _ = crate::inbox::record_written_links(
            collection,
            Some(library),
            id,
            written_before.as_ref(),
            &feed,
        );
    }
    // Step 3: confirm that each new file is on its host, and that the
    // public address of each file works, before Studio deletes any file
    // (ADR 0036 item 15, ADR 0043 items 7 and 8).
    let feed_url = if deleting_feed {
        None
    } else {
        written_feed_url(
            collection,
            hosts,
            id,
            (connector_id, &path),
            feed_move.as_ref(),
        )?
    };
    let confirmation = (|| {
        if feed_move.is_some()
            || operations
                .iter()
                .any(|operation| operation.kind == OperationKind::Delete)
        {
            let (host, path) = feed_move
                .as_ref()
                .map_or((connector_id, path.as_str()), |moved| {
                    (moved.connector_id, moved.path.as_str())
                });
            let target = hosts.get(host)?;
            if !target.is_manual()
                && target
                    .stat(path)?
                    .is_none_or(|file| file.size != draft.draft_xml.len() as u64)
            {
                return Err(PipelineError::new(
                    PipelineErrorKind::NotVerified,
                    "The new feed file is absent or has an incorrect number of bytes.",
                ));
            }
        }
        let folder = crate::manual_upload::folder_destination(collection, hosts, id)?;
        confirm_new_addresses(
            hosts,
            addresses,
            &operations,
            if folder.is_some() {
                None
            } else {
                feed_url.as_deref()
            },
            folder.map(|folder| folder.connector_id),
        )
    })();
    if let Err(error) = confirmation {
        keep_draft_after_failed_confirmation(
            collection,
            hosts,
            id,
            &draft,
            &version,
            &operations,
            &touched,
        )?;
        return Err(error);
    }

    crate::audio_replace::finish(collection, library, &row, &feed)?;

    // Step 4: each deletion, with the stamp from the inventory
    // (ADR 0036 item 16). `host_operations` ran again above, with the
    // current state of each feed. A blocked deletion is already out of
    // `operations` (ADR 0036 item 13).
    let mut deleted_on: HashSet<ConnectorId> = HashSet::new();
    delete_each_operation(
        collection,
        hosts,
        &operations,
        &mut touched,
        &mut deleted_on,
    )?;
    finish_hosts(collection, hosts, &deleted_on)?;
    record_old_copies(collection, id, &operations)?;

    // ADR 0131 item 14: the feed stays in the collection as read-only, with
    // its last copy. A write at the same address brings the file back.
    if deleting_feed {
        collection.record_feed_host_delete(id, connector_id, &path)?;
    } else if from_host.is_some() {
        collection.remove_feed_host_delete(id)?;
    }

    if deleting_feed {
        end_feed_grants(collection, id, now)?;
    }
    // Keep each completed copy path before its operation goes.
    for operation in collection.draft_operations(id)? {
        if matches!(
            operation.kind,
            DraftOperationKind::Copy | DraftOperationKind::Confirm
        ) && let Some(file_id) = operation.library_file_id
        {
            collection.record_library_file_path(
                file_id,
                operation.connector_id,
                &operation.path,
            )?;
        }
    }
    crate::address::complete_host_address_move(collection, id)?;
    // Remove the completed draft and its plans.
    collection.remove_draft_operations(id)?;
    collection.remove_draft_feed_move(id)?;
    collection.remove_draft_feed_delete(id)?;
    collection.remove_signing_plan(id)?;
    collection.delete_draft(id)?;

    // The write records the grants of the diff (ADR 0303 item 47). It ends
    // each grant whose live item is not in the written feed, or has the
    // status `ended` (ADR 0303 item 49). This occurs before the scans, so
    // that a failed scan does not lose the record.

    // Step 6: the feed is written, and each step on a host passed. The
    // announcements go into the queue before the scans, so that a failed
    // scan does not lose them (ADR 0303 item 27).
    if let Some(moved) = &feed_move {
        collection.record_written_feed_move(
            id,
            moved.from_url.as_deref(),
            i64::try_from(now).unwrap_or(i64::MAX),
        )?;
    }
    // The record of the write links a podping to its write (ADR 0175
    // item 10).
    collection.record_feed_write(
        id,
        i64::try_from(now).unwrap_or(i64::MAX),
        feed.last_build_date
            .as_deref()
            .and_then(crate::datetime::parse_rfc2822)
            .map(|moment| moment.seconds),
    )?;
    let hide_written_at = if hidden {
        Some(
            collection
                .feed_write(id)?
                .and_then(|write| write.hide_written_at)
                .unwrap_or_else(|| i64::try_from(now).unwrap_or(i64::MAX)),
        )
    } else {
        None
    };
    collection.set_hide_written_at(id, hide_written_at)?;
    collection.record_written_xml(id, &draft.draft_xml)?;
    if crate::manual_upload::folder_destination(collection, hosts, id)?.is_some() {
        let defer = || {
            crate::manual_upload::defer_folder_announcement(
                collection,
                id,
                &draft.draft_xml,
                &announcements,
            )
        };
        if let Some(files) = temporary_package {
            collection.catalog_transaction(|| -> Result<(), PipelineError> {
                defer()?;
                crate::manual_upload::record_folder_package(collection, hosts, id, files)?;
                Ok(())
            })?;
        } else {
            defer()?;
        }
    } else {
        announce::queue(collection, id, &announcements, &Timing::DEFAULT, now)?;
    }
    // The announcement is saved, so it does not wait for a later write.
    if collection.setting(&hide_announce_key(id))?.is_some() {
        collection.set_setting(&hide_announce_key(id), &serde_json::Value::Null)?;
    }

    // The feed is written, so each open change set row of the feed is done.
    // A change set with no more work goes (ADR 0207 item 26).
    collection.mark_change_set_written(id, i64::try_from(now).unwrap_or(i64::MAX))?;
    collection.delete_closed_change_sets()?;

    for connector_id in touched {
        inventory::scan(collection, hosts, connector_id)?;
    }

    // ADR 0105 item 5: with `off`, the bytes of each sent asset go from the
    // server. The feed is written, so an error here does not fail the
    // write. The next start removes the bytes (ADR 0105 item 13).
    remove_sent_assets(collection, hosts, library, &operations);

    if !deleting_feed {
        if let Some(change) = &guid_change {
            collection.set_known_guid(id, &change.new)?;
        } else if row.known_guid.is_none()
            && let Some(guid) = feed
                .podcast_guid
                .as_deref()
                .filter(|guid| !has_placeholder_guid(guid))
        {
            collection.set_known_guid(id, guid)?;
        }
    }

    Ok(version)
}

/// Remove the local bytes of each asset that the write sent, when a host
/// has a copy with the same SHA-256 (ADR 0105 item 5). The function reads
/// the host copy again through its connector, so that the removal never
/// depends on a stale record.
fn remove_sent_assets(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    operations: &[HostOperation],
) {
    if collection.asset_rules().is_none() {
        return;
    }
    let sent: Vec<LibraryFileId> = operations
        .iter()
        .filter(|operation| matches!(operation.kind, OperationKind::Upload | OperationKind::Copy))
        .filter_map(|operation| operation.library_file_id.map(LibraryFileId))
        .collect();
    let find =
        |file: &crate::collection::LibraryFile| crate::assets::find_copy(collection, hosts, file);
    let _ = crate::assets::remove_hosted(collection, library, Some(&sent), &find);
}

/// Write one change that a feed grant covers, with no diff that the user
/// examines (ADR 0303 items 50 and 51). `now` is the time in seconds since
/// the Unix epoch.
///
/// The steps are:
///
/// 1. The feed grant must be active. Studio reads the hosted file.
/// 2. A draft of the user with no change goes out. A draft with a change
///    stops the write, and it does not change.
/// 3. Studio makes a draft from the hosted file, and applies `change` to
///    it. With a checked time, the draft also gets a new build date from
///    the date of the hosted file (ADR 0127 item 21).
/// 4. The draft must change only what the grant covers
///    ([`grant::covered`]). The write must also have no host operation and
///    no feed move.
/// 5. Studio makes the diff and writes it through [`write_draft_signed`],
///    with the ID of that diff. The snapshot, the conflict check and the
///    announcements are the same as for each write.
/// 6. Studio records the granted write and its live item GUID.
///
/// After step 3, each error removes the draft of step 3 and its signing
/// plan. Thus the feed keeps no draft that the user did not make.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::GrantNotActive`] when the grant is not
/// active. Gives [`PipelineErrorKind::DraftOpen`] when the feed has a draft
/// with a change. Gives [`PipelineErrorKind::BadStatus`] when the status
/// cannot change to the requested status. Gives
/// [`PipelineErrorKind::NotCovered`] when the draft changes more than the
/// grant covers. Also gives the errors of [`write_draft_signed`], such as
/// [`PipelineErrorKind::VaultLocked`] and [`PipelineErrorKind::Conflict`].
#[expect(
    clippy::too_many_arguments,
    reason = "the write needs the arguments of write_draft and the grant"
)]
pub fn write_granted(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    streams: &dyn crate::stream::StreamCheck,
    grant_id: i64,
    item_guid: &str,
    change: &GrantChange,
    app_name: &str,
    checked: Option<CheckedTime>,
    now: u64,
) -> Result<Version, PipelineError> {
    let streams = CachedStreamCheck::new(streams);
    let written_at = i64::try_from(now).unwrap_or(i64::MAX);
    // ADR 0110 item 26: the live value check is in the core. It runs
    // before the host read, with the origin that the grant keeps.
    let value_check = check_granted_change(collection, grant_id, change);
    let version = match value_check.and_then(|()| {
        let app_items = if let GrantChange::Create(_) = change
            && let Some(grant) = grant::grant(collection, grant_id)?
        {
            grant::created_item_guids(collection, grant.feed_id)?
        } else {
            std::collections::BTreeSet::new()
        };
        let apply = |feed: &mut Feed| match change {
            GrantChange::Create(fields) => create_granted_item(feed, item_guid, fields, &app_items),
            _ => apply_grant_change(feed, item_guid, change, &streams, now),
        };
        write_granted_with(
            collection,
            hosts,
            library,
            addresses,
            Some(&streams),
            grant_id,
            item_guid,
            apply,
            checked,
            now,
        )
    }) {
        Ok(version) => version,
        Err(error) => {
            // ADR 0110 item 43: a refused write adds its cause to the list.
            if let Some(grant) = grant::grant(collection, grant_id)? {
                grant::add_record(
                    collection,
                    grant.id,
                    item_guid,
                    app_name,
                    change,
                    Some(
                        refusal_of(error.kind()).map_or_else(
                            || granted_error_code(error.kind()),
                            grant::Refusal::as_str,
                        ),
                    ),
                    written_at,
                )?;
            }
            return Err(error);
        }
    };
    let grant = grant::grant(collection, grant_id)?.ok_or_else(|| {
        PipelineError::new(PipelineErrorKind::GrantNotActive, "the grant is not there")
    })?;
    // Step 6: the record of the granted write (ADR 0303 item 52).
    grant::add_record(
        collection, grant.id, item_guid, app_name, change, None, written_at,
    )?;
    Ok(version)
}

/// The same as the steps 1 to 5 of [`write_granted`], with a change of the
/// typed model in place of a [`GrantChange`]. A test uses it to make a
/// change that the grant does not cover. Step 4 still refuses that change.
///
/// # Errors
///
/// Gives the errors of [`write_granted`].
#[cfg(any(test, feature = "testing"))]
#[expect(
    clippy::too_many_arguments,
    reason = "the function has the arguments of write_granted"
)]
pub fn write_granted_edit(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    grant_id: i64,
    item_guid: &str,
    edit: impl FnOnce(&mut Feed) -> Result<(), PipelineError>,
    now: u64,
) -> Result<Version, PipelineError> {
    write_granted_with(
        collection, hosts, library, addresses, None, grant_id, item_guid, edit, None, now,
    )
}

/// Check a granted live value against the live value origin that the grant
/// keeps (ADR 0110 item 26). Another change needs no check. A grant that is
/// not there, or has ended, gives no error here: the write then gives
/// [`PipelineErrorKind::GrantNotActive`].
///
/// # Errors
///
/// Gives [`PipelineErrorKind::InvalidLiveValue`] for a live value that
/// [`live::check_granted_live_value`] refuses.
fn check_granted_change(
    collection: &Collection,
    grant_id: i64,
    change: &GrantChange,
) -> Result<(), PipelineError> {
    let GrantChange::SetLiveValue { uri, protocol } = change else {
        return Ok(());
    };
    let Some(grant) = grant::grant(collection, grant_id)? else {
        return Ok(());
    };
    if grant.ended_at.is_some() {
        return Ok(());
    }
    // A grant with no origin has no address that it permits.
    let origin = &grant.live_value_origin;
    live::check_granted_live_value(uri, protocol, origin)
        .map_err(|e| PipelineError::new(PipelineErrorKind::InvalidLiveValue, e.to_string()))
}

/// Apply a granted change to the live item with this `guid`.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::GrantNotActive`] when the feed has no such
/// live item, and [`PipelineErrorKind::BadStatus`] when the status cannot
/// change to the requested status.
fn apply_grant_change(
    feed: &mut Feed,
    item_guid: &str,
    change: &GrantChange,
    streams: &dyn crate::stream::StreamCheck,
    now: u64,
) -> Result<(), PipelineError> {
    if matches!(change, GrantChange::Delete) {
        return delete_granted_item(feed, item_guid);
    }
    let index = feed
        .live_items
        .iter()
        .position(|live| live.item.guid.as_deref() == Some(item_guid))
        .ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::NoItem,
                format!("the hosted feed has no live item {item_guid}"),
            )
        })?;
    let live_item = &mut feed.live_items[index].value;
    if live_item.status.as_deref() == Some("ended") {
        return Err(PipelineError::new(
            PipelineErrorKind::BadStatus,
            "an ended live item cannot change",
        ));
    }
    let bad_status = |error: live::LiveError| {
        PipelineError::new(PipelineErrorKind::BadStatus, error.to_string())
    };
    let before = live_item.clone();
    match change {
        GrantChange::Create(_) | GrantChange::Delete => {
            unreachable!("handled before the item borrow")
        }
        GrantChange::InvalidStatus => Err(PipelineError::new(
            PipelineErrorKind::BadStatus,
            "the status must be live or ended",
        )),
        GrantChange::Change(fields) => {
            fields.apply(live_item);
            Ok(())
        }
        GrantChange::GoLive => {
            live::set_status(
                live_item,
                LiveStatus::Live,
                i64::try_from(now).unwrap_or(i64::MAX),
            )
            .map_err(bad_status)?;
            if let Some(problem) = live::problems(feed, Language::En)
                .into_iter()
                .find(|p| p.level == live::LiveProblemLevel::Refusal)
            {
                return Err(PipelineError::invalid_live(problem.field, problem.text));
            }
            let live_item = grant::live_item(feed, item_guid)
                .expect("the live item was found before its status changed");
            // ADR 0162 item 7: a granted change to `live` gets the check of
            // the stream, and the same refusal as the change of the user.
            let url = live_item
                .item
                .enclosure
                .as_ref()
                .and_then(|e| e.url.as_deref())
                .unwrap_or_default();
            let status = streams.check_stream(url);
            if let Some(text) = status.refusal(Language::En) {
                return Err(PipelineError::new(PipelineErrorKind::StreamNotLive, text));
            }
            let media_type = live_item
                .item
                .enclosure
                .as_ref()
                .and_then(|enclosure| enclosure.media_type.as_deref())
                .unwrap_or_default();
            match stream_check_problem(&status, media_type, Language::En) {
                Some((crate::live::LiveProblemLevel::Refusal, text, _, _)) => {
                    Err(PipelineError::invalid_live("stream", text))
                }
                _ => Ok(()),
            }
        }
        GrantChange::End => live::set_status(
            live_item,
            LiveStatus::Ended,
            i64::try_from(now).unwrap_or(i64::MAX),
        )
        .map_err(bad_status),
        GrantChange::SetLiveValue { uri, protocol } => {
            live::check_live_value(uri, protocol).map_err(|e| {
                PipelineError::new(PipelineErrorKind::InvalidLiveValue, e.to_string())
            })?;
            live::set_live_value(live_item, protocol, uri);
            Ok(())
        }
        GrantChange::RemoveLiveValue { protocol } => {
            if let Some(protocol) = protocol {
                live::remove_live_value(live_item, Some(protocol));
            } else {
                live_item.live_values.clear();
            }
            Ok(())
        }
    }?;
    live::keep_stream_alternate(Some(&before), &mut feed.live_items[index].value);
    Ok(())
}

fn create_granted_item(
    feed: &mut Feed,
    item_guid: &str,
    fields: &live::LiveItemFields,
    app_items: &std::collections::BTreeSet<String>,
) -> Result<(), PipelineError> {
    if feed
        .live_items
        .iter()
        .filter(|e| {
            e.status.as_deref().and_then(LiveStatus::parse) == Some(LiveStatus::Pending)
                && e.item
                    .guid
                    .as_ref()
                    .is_some_and(|guid| app_items.contains(guid))
        })
        .count()
        >= 20
    {
        return Err(PipelineError::new(
            PipelineErrorKind::TooManyPending,
            "the feed has twenty pending live items",
        ));
    }
    let mut live = live::new_live_item("", "");
    live.item.guid = Some(item_guid.to_owned());
    fields.apply(&mut live);
    live::keep_stream_alternate(None, &mut live);
    feed.live_items.push(crate::feed::Entry::new(live));
    Ok(())
}

fn delete_granted_item(feed: &mut Feed, item_guid: &str) -> Result<(), PipelineError> {
    let index = feed
        .live_items
        .iter()
        .position(|e| e.item.guid.as_deref() == Some(item_guid))
        .ok_or_else(|| {
            PipelineError::new(PipelineErrorKind::NoItem, "the feed has no such live item")
        })?;
    match feed.live_items[index].status.as_deref() {
        Some("live") => {
            return Err(PipelineError::new(
                PipelineErrorKind::ItemLive,
                "end the live item before its deletion",
            ));
        }
        Some("pending" | "ended") => {}
        _ => {
            return Err(PipelineError::new(
                PipelineErrorKind::BadStatus,
                "the live item has an invalid status",
            ));
        }
    }
    feed.live_items.remove(index);
    Ok(())
}

/// The cause of a refused granted write, from the error of the write
/// (ADR 0110 item 43). An error with no cause in the list gives `None`.
fn refusal_of(kind: PipelineErrorKind) -> Option<grant::Refusal> {
    match kind {
        PipelineErrorKind::DraftOpen => Some(grant::Refusal::DraftWithChanges),
        PipelineErrorKind::GrantNotActive => Some(grant::Refusal::GrantEnded),
        PipelineErrorKind::InvalidLiveValue => Some(grant::Refusal::LiveValueRefused),
        PipelineErrorKind::StreamNotLive => Some(grant::Refusal::StreamNotLive),
        _ => None,
    }
}

/// The steps 1 to 5 of [`write_granted`].
#[expect(
    clippy::too_many_arguments,
    reason = "the function has the arguments of write_granted"
)]
fn write_granted_with(
    collection: &mut Collection,
    hosts: &Hosts,
    library: &Library,
    addresses: &dyn AddressCheck,
    streams: Option<&dyn crate::stream::StreamCheck>,
    grant_id: i64,
    item_guid: &str,
    edit: impl FnOnce(&mut Feed) -> Result<(), PipelineError>,
    checked: Option<CheckedTime>,
    now: u64,
) -> Result<Version, PipelineError> {
    let not_active = || {
        PipelineError::new(
            PipelineErrorKind::GrantNotActive,
            format!("the show {item_guid} has no active grant"),
        )
    };
    // Step 1: the grant must be active. A grant that ended needs no read
    // of the host.
    if grant::grant(collection, grant_id)?.is_none_or(|grant| grant.ended_at.is_some()) {
        return Err(not_active());
    }
    let feed_id = grant::grant(collection, grant_id)?
        .ok_or_else(not_active)?
        .feed_id;
    let row = collection.feed(feed_id)?;
    let (connector_id, path) = writable(&row)?;
    let hosted = hosts
        .get(connector_id)?
        .read(path)?
        .ok_or_else(not_active)?;
    let hosted_doc = Document::parse_bytes(&hosted.bytes)?;
    let hosted_feed = Feed::read(&hosted_doc)?;

    // Step 2: a draft of the user never goes to a host through a grant.
    if let Some(draft) = collection.draft(feed_id)? {
        if user_draft_has_change(collection, feed_id, &draft)? {
            return Err(PipelineError::new(
                PipelineErrorKind::DraftOpen,
                "the feed has a draft with changes; write or discard the draft first",
            ));
        }
        // The draft has no change of the user, so its feed also leaves each
        // open change set.
        discard_draft(collection, feed_id)?;
    }

    // Step 3: the draft of the grant, from the hosted file.
    let draft = DraftRow {
        base_version: Some(hosted.version.clone()),
        base_xml: hosted.bytes.clone(),
        draft_xml: hosted.bytes.clone(),
    };
    collection.save_draft(feed_id, &draft)?;
    let result = (|| {
        let mut doc = hosted_doc.clone();
        let mut changed = hosted_feed.clone();
        edit(&mut changed)?;
        validate_granted_item(&changed, item_guid)?;
        // The new date is the one change outside the live item that the
        // grant covers. With no checked time, or a base date that stays,
        // the date does not change (ADR 0127 item 21).
        if let Some(checked) = checked
            && let BuildDateOutcome::Write(text) =
                new_build_date(hosted_feed.last_build_date.as_deref(), checked)
        {
            changed.last_build_date = Some(text);
        }
        // The tag of a granted write is set in this step (ADR 0265 item 11).
        changed.generator = Some(GENERATOR.to_owned());
        changed.write_hosted(&mut doc, Some(&hosted_doc))?;
        let draft_xml = doc.write().into_bytes();
        collection.save_draft(
            feed_id,
            &DraftRow {
                draft_xml: draft_xml.clone(),
                ..draft.clone()
            },
        )?;

        // Step 4: the change must be one that the grant covers. The compare
        // uses the model that Studio reads from the new draft bytes.
        let after = Feed::read(&Document::parse_bytes(&draft_xml)?)?;
        let not_covered = || {
            PipelineError::new(
                PipelineErrorKind::NotCovered,
                "the change is not one that the feed grant covers",
            )
        };
        if !grant::covered(
            &hosted_feed,
            &after,
            item_guid,
            i64::try_from(now).unwrap_or(i64::MAX),
        ) {
            return Err(not_covered());
        }

        // Step 5: the diff and the write. A plan of an earlier diff does
        // not apply to this draft.
        collection.remove_signing_plan(feed_id)?;
        let diff = granted_diff(collection, hosts, library, feed_id, now)?;
        if !diff.operations.is_empty() || !diff.blocked.is_empty() || diff.feed_move.is_some() {
            return Err(not_covered());
        }
        write_draft_signed_inner(
            collection,
            hosts,
            library,
            addresses,
            LinkCheck::GrantedWrite,
            feed_id,
            &diff.id,
            &[],
            now,
            None,
            streams,
            None,
            &IndexAtAddress::NotAsked,
        )
    })();
    if result.is_err() {
        // The feed keeps no draft that the user did not make.
        collection.catalog_transaction(|| -> Result<(), PipelineError> {
            clear_draft_operations(collection, feed_id)?;
            collection.delete_draft(feed_id)?;
            Ok(())
        })?;
    }
    result
}

fn validate_granted_item(changed: &Feed, item_guid: &str) -> Result<(), PipelineError> {
    if let Some(problem) = live::problems(changed, Language::En)
        .into_iter()
        .find(|p| p.guid == item_guid && p.level == live::LiveProblemLevel::Refusal)
    {
        return Err(PipelineError::invalid_live(problem.field, problem.text));
    }
    if let Some(item) = grant::live_item(changed, item_guid) {
        for block in &item.item.values {
            if let Some(problem) = crate::feed_check::value_problem(&block.value, Language::En) {
                return Err(PipelineError::invalid_live("value", problem));
            }
        }
    }
    Ok(())
}

/// The draft needs user approval when its bytes change or it has a host
/// operation, feed move or feed delete.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails.
fn user_draft_has_change(
    collection: &Collection,
    id: FeedId,
    draft: &DraftRow,
) -> Result<bool, PipelineError> {
    if draft.draft_xml != draft.base_xml
        || collection.has_draft_feed_delete(id)?
        || !collection.draft_operations(id)?.is_empty()
        || collection.draft_feed_move(id)?.is_some()
    {
        return Ok(true);
    }
    Ok(false)
}

/// The state of a feed whose active feed grant a draft with changes blocks
/// (ADR 0110 item 42). The UI shows a notice with these values and keeps no
/// copy of the rule of ADR 0303 item 51.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct GrantBlock {
    /// The state name in the feed state: always `grant_blocked_by_draft`.
    pub state: &'static str,
    /// The ID of the blocked grant.
    pub grant_id: i64,
    /// The name of the app that the grant names.
    pub app_name: String,
    /// The title of the show.
    pub show_title: Option<String>,
    /// The start time of the show, as the feed gives it.
    pub start: Option<String>,
}

/// The state `grant_blocked_by_draft` of a feed (ADR 0110 item 42): an
/// active feed grant exists and the feed has a draft with changes. `hosted`
/// is the feed file that the host gives now, and `now` is the time in
/// seconds since the Unix epoch. Gives `None` when no active grant is
/// blocked.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the hosted file is not a feed or the
/// collection fails.
pub fn grant_blocked_by_draft(
    collection: &Collection,
    id: FeedId,
    _hosted: &[u8],
    _now: u64,
) -> Result<Option<GrantBlock>, PipelineError> {
    let open: Vec<_> = grant::grants(collection, id)?
        .into_iter()
        .filter(|show| show.ended_at.is_none())
        .collect();
    let Some(show) = open.into_iter().next() else {
        return Ok(None);
    };
    let Some(draft) = collection.draft(id)? else {
        return Ok(None);
    };
    if !user_draft_has_change(collection, id, &draft)? {
        return Ok(None);
    }
    let app_name = crate::apps::app(collection, show.app_id)?.map(|app| app.name);
    Ok(Some(GrantBlock {
        state: "grant_blocked_by_draft",
        grant_id: show.id,
        app_name: app_name.unwrap_or_default(),
        show_title: None,
        start: None,
    }))
}

/// Call `finish` on each host of `ids`, in the sequence of the host IDs.
/// After all calls succeed, record the kept blobs (ADR 0365 item 19).
///
/// # Errors
///
/// Gives a [`PipelineError`] when a `finish` call or the collection fails.
fn finish_hosts(
    collection: &mut Collection,
    hosts: &Hosts,
    ids: &HashSet<ConnectorId>,
) -> Result<(), PipelineError> {
    let mut ordered: Vec<ConnectorId> = ids.iter().copied().collect();
    ordered.sort_by_key(|id| id.0);
    for &id in &ordered {
        hosts.get(id)?.finish()?;
    }
    for id in ordered {
        record_host_blobs(collection, hosts.get(id)?, id, None)?;
    }
    Ok(())
}

/// Store the connector records after a file host action
///
/// # Errors
/// Gives an error when the collection cannot store the records.
pub fn record_host_blobs(
    collection: &mut Collection,
    host: &dyn Connector,
    id: ConnectorId,
    paths: Option<&[String]>,
) -> Result<(), PipelineError> {
    if let Some(mut blobs) = host.kept_blobs() {
        if let Some(paths) = paths {
            blobs.retain(|blob| paths.contains(&blob.path));
            blobs.extend(
                collection
                    .kept_blobs(id)?
                    .into_iter()
                    .filter(|blob| !paths.contains(&blob.path)),
            );
        }
        collection.replace_kept_blobs(id, &blobs)?;
    }
    Ok(())
}

/// The host of a feed XML, and its path on the host.
struct FeedHost<'a> {
    connector: &'a dyn Connector,
    connector_id: ConnectorId,
    path: &'a str,
}

/// The public address of a moved feed on its new host.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::NoPublicAddress`] when the new host gives none.
fn new_address(moved: &FeedMove) -> Result<&str, PipelineError> {
    moved.url.as_deref().ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::NoPublicAddress,
            format!("{} has no public address on the new file host", moved.path),
        )
    })
}

/// Stage 2 of ADR 0126 for one write: the facts that it needs.
struct StageTwo<'a> {
    links: LinkCheck<'a>,
    /// The draft as a typed feed.
    feed: &'a Feed,
    /// Delay the read of the final address until the upload check.
    defer_destination: bool,
}

impl StageTwo<'_> {
    /// Read the destination of `moved` after the feed XML is on the new
    /// host (ADR 0126 items 14 and 15). A granted write never moves a feed
    /// and makes no read. A destination with no address has no read.
    ///
    /// The function publishes the changes of the new host first, so that a
    /// connector that publishes at the end of a step serves the new file.
    ///
    /// # Errors
    ///
    /// Gives [`PipelineErrorKind::BadMoveLink`] when the destination does
    /// not pass.
    fn run(&self, hosts: &Hosts, moved: &FeedMove) -> Result<(), PipelineError> {
        if self.defer_destination {
            return Ok(());
        }
        let (LinkCheck::Check(reader) | LinkCheck::Checked(reader, _)) = self.links else {
            return Ok(());
        };
        let Some(url) = moved.url.as_deref() else {
            return Ok(());
        };
        hosts.get(moved.connector_id)?.finish()?;
        move_link::check_destination(reader, self.feed, url).map_err(PipelineError::refused)
    }
}

/// True when `found` is a feed with the `podcast:guid` of `draft`. A draft
/// with no `podcast:guid` has no such file (ADR 0126 item 19).
fn has_guid_of(found: &[u8], draft: &DraftRow) -> bool {
    let guid_of = |bytes: &[u8]| {
        Document::parse_bytes(bytes)
            .ok()
            .and_then(|doc| Feed::read(&doc).ok())
            .and_then(|feed| feed.podcast_guid)
    };
    guid_of(&draft.draft_xml).is_some_and(|guid| guid_of(found).as_deref() == Some(guid.as_str()))
}

/// Put `draft` on a new host at `path`. A file with the same bytes from an
/// earlier, stopped write is a finished step. A placed file of this feed
/// or pointer file of this feed with the `podcast:guid` of the draft is
/// replaced (ADR 0126 items 19 and 21). A file that still matches `mark` is
/// replaced too (ADR 0178 item 7).
///
/// # Errors
///
/// Gives [`PipelineErrorKind::FileExists`] when another file exists at the
/// path. The file does not change then.
fn place_feed_file(
    collection: &Collection,
    id: FeedId,
    (host, connector_id): (&dyn Connector, ConnectorId),
    path: &str,
    draft: &DraftRow,
    mark: Option<&FileMark>,
) -> Result<Version, PipelineError> {
    let exists = |found: Option<&[u8]>| match found {
        Some(bytes) => PipelineError::file_exists(collection, connector_id, path, bytes),
        None => PipelineError::new(
            PipelineErrorKind::FileExists,
            format!("a file exists at {path} on the new file host already"),
        ),
    };
    match host.write(path, &draft.draft_xml, &Expected::Absent) {
        Ok(version) => Ok(version),
        Err(error) if error.kind() == ConnectorErrorKind::Conflict => {
            // A write that stopped after this step left the draft XML on
            // the new host. The same bytes let the write continue, so the
            // user can finish the move. Other bytes are a different file,
            // unless they are a placed file of this feed.
            let Some(found) = host.read(path)? else {
                return Err(exists(None));
            };
            if found.bytes == draft.draft_xml {
                return Ok(found.version);
            }
            if ((collection.is_placed_feed_file(connector_id, path, id)?
                || collection.is_pointer_of_feed(connector_id, path, id)?)
                && has_guid_of(&found.bytes, draft))
                || matches_mark(&found.bytes, mark)
            {
                return host
                    .write(
                        path,
                        &draft.draft_xml,
                        &Expected::Version(found.version.clone()),
                    )
                    .map_err(|error| {
                        if error.kind() == ConnectorErrorKind::Conflict {
                            exists(Some(&found.bytes))
                        } else {
                            error.into()
                        }
                    });
            }
            Err(exists(Some(&found.bytes)))
        }
        Err(error) => Err(error.into()),
    }
}

/// Write the feed XML of a draft to the new host of a feed move.
///
/// # Errors
///
/// Gives the errors of [`place_feed_file`].
fn write_to_new_host(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    moved: &FeedMove,
    draft: &DraftRow,
) -> Result<Version, PipelineError> {
    let new_host = hosts.get(moved.connector_id)?;
    place_feed_file(
        collection,
        id,
        (new_host, moved.connector_id),
        &moved.path,
        draft,
        moved.replaces_file.as_ref(),
    )
}

/// Put the feed XML of a feed that moves off an expired temporary area on
/// its new host (ADR 0122 item 10). The old file is gone, so the write makes
/// no snapshot of it and no pointer or redirect on the old host. Stage 2
/// runs on the new file (ADR 0126 item 14).
///
/// # Errors
///
/// Gives the errors of [`write_to_new_host`], and
/// [`PipelineErrorKind::NoPublicAddress`] when the new host gives no address.
/// Gives [`PipelineErrorKind::BadMoveLink`] when stage 2 refuses.
fn put_feed_from_expired(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    draft: &DraftRow,
    moved: &FeedMove,
    stage_two: &StageTwo<'_>,
) -> Result<Version, PipelineError> {
    new_address(moved)?;
    let version = write_to_new_host(collection, hosts, id, moved, draft)?;
    stage_two.run(hosts, moved)?;
    Ok(version)
}

/// Put the feed XML on the new host of a feed move, then make the host from
/// before point to it: the second step of [`write_draft`] with a feed move
/// (ADR 0204 items 19 and 20). Gives the version of the file on the new
/// host.
///
/// The new host gets the file only when it has no file at the path. The
/// host from before gets a redirect, or a pointer file that Studio keeps.
/// Stage 2 runs before the snapshot and the pointer (ADR 0126 item 16).
///
/// # Errors
///
/// Gives [`PipelineErrorKind::FileExists`] when a file exists on the new
/// host at the path, before any file changes. Gives
/// [`PipelineErrorKind::BadMoveLink`] when stage 2 refuses.
#[expect(
    clippy::too_many_arguments,
    reason = "the move needs the old host, the new host and stage 2"
)]
fn put_moved_feed_file(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    old: &FeedHost<'_>,
    draft: &DraftRow,
    live: Option<&crate::connector::FileRead>,
    moved: &FeedMove,
    stage_two: &StageTwo<'_>,
) -> Result<Version, PipelineError> {
    if old.connector_id == moved.connector_id && old.path == moved.path {
        let expected = live.map_or(Expected::Absent, |file| {
            Expected::Version(file.version.clone())
        });
        if let Some(file) = live {
            collection.add_snapshot(id, &file.version, &file.bytes)?;
        }
        let version = old.connector.write(old.path, &draft.draft_xml, &expected)?;
        let folder_move = crate::address::pending_host_address_move(collection, id)?.is_some()
            && collection.connector(old.connector_id)?.kind == "local";
        if !folder_move && let Err(error) = stage_two.run(hosts, moved) {
            if let Some(file) = live {
                let restored =
                    old.connector
                        .write(old.path, &file.bytes, &Expected::Version(version))?;
                old.connector.finish()?;
                collection.save_draft(
                    id,
                    &DraftRow {
                        base_version: Some(restored),
                        base_xml: draft.base_xml.clone(),
                        draft_xml: draft.draft_xml.clone(),
                    },
                )?;
            }
            return Err(error);
        }
        return Ok(version);
    }
    if old.connector.is_manual() && moved.method == FeedMoveMethod::None {
        let version = hosts.get(moved.connector_id)?.write(
            &moved.path,
            &draft.draft_xml,
            &Expected::Absent,
        )?;
        stage_two.run(hosts, moved)?;
        return Ok(version);
    }
    if live.is_none()
        && collection.feed(id)?.last_version.is_none()
        && collection.feed_write(id)?.is_none()
    {
        let version = write_to_new_host(collection, hosts, id, moved, draft)?;
        stage_two.run(hosts, moved)?;
        return Ok(version);
    }
    let live_file = live.ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::NotFound,
            format!("{} does not exist on the file host", old.path),
        )
    })?;
    let new_url = if moved.method == FeedMoveMethod::None {
        None
    } else {
        Some(new_address(moved)?)
    };
    let version = write_to_new_host(collection, hosts, id, moved, draft)?;
    stage_two.run(hosts, moved)?;
    collection.add_snapshot(id, &live_file.version, &live_file.bytes)?;
    match moved.method {
        FeedMoveMethod::Redirect => old
            .connector
            .set_redirect(old.path, new_url.expect("a redirect has an address"))?,
        FeedMoveMethod::Pointer => {
            let pointer = pointer_bytes(draft, new_url.expect("a pointer has an address"))?;
            old.connector.write(
                old.path,
                &pointer,
                &Expected::Version(live_file.version.clone()),
            )?;
            collection.add_feed_pointer(old.connector_id, old.path, id)?;
        }
        FeedMoveMethod::None => {}
    }
    Ok(version)
}

/// Keep the state after stage 2 refused the destination (ADR 0126 item 18).
///
/// The feed XML on the new host becomes a placed file of the feed. The
/// feed keeps its location and its draft move, and the draft does not
/// change. The uploads and the copies get a confirmation, as in
/// [`keep_draft_after_failed_confirmation`]. Then the function publishes
/// and scans each host in `touched`.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or a host fails.
fn keep_refused_destination(
    collection: &mut Collection,
    hosts: &Hosts,
    id: FeedId,
    moved: &FeedMove,
    operations: &[HostOperation],
    touched: &mut HashSet<ConnectorId>,
) -> Result<(), PipelineError> {
    collection.add_placed_feed_file(moved.connector_id, &moved.path, id)?;
    // A pointer file that the feed XML replaced is a placed file now, and
    // no code treats it as a pointer (ADR 0126 items 19 and 22).
    collection.remove_feed_pointer(moved.connector_id, &moved.path)?;
    touched.insert(moved.connector_id);
    finish_hosts(collection, hosts, touched)?;
    confirm_files_on_next_write(collection, id, operations)?;
    for &connector_id in touched.iter() {
        inventory::scan(collection, hosts, connector_id)?;
    }
    Ok(())
}

/// Refuse a draft with a value that no write can have: an incorrect address,
/// a support link with no address, a new bad key or a live item with a
/// refusal (ADR 0369 item 41, ADR 0373 item 50). An upload by hand makes the
/// same check before it starts.
pub(crate) fn check_written_values(
    feed: &Feed,
    draft: &DraftRow,
    granted: bool,
) -> Result<(), PipelineError> {
    let bad = feed.bad_addresses(Language::En);
    if !bad.is_empty() {
        // ADR 0245 item 4: the message gives the places in words. The
        // model paths go in the details of the error.
        let places = Words::new(|language| {
            feed.bad_addresses(language)
                .iter()
                .map(|b| format!("{} ({:?})", b.place, b.value))
                .collect::<Vec<_>>()
                .join(", ")
        });
        let mut error = PipelineError::new(
            PipelineErrorKind::BadAddress,
            text::message("error-address-fields", &[("places", Value::Words(&places))]),
        );
        error.bad_fields = Some(Box::new(BadFields(
            bad.iter().map(|b| b.field.clone()).collect(),
        )));
        return Err(error);
    }
    // ADR 0309 item 3: a support link with no address stops the write.
    let empty = feed.empty_support_addresses(Language::En);
    if !empty.is_empty() {
        let places = Words::new(|language| {
            feed.empty_support_addresses(language)
                .into_iter()
                .map(|b| b.place)
                .collect::<Vec<_>>()
                .join(", ")
        });
        let mut error = PipelineError::new(
            PipelineErrorKind::BadAddress,
            text::message(
                "error-support-link-empty",
                &[("places", Value::Words(&places))],
            ),
        );
        error.bad_fields = Some(Box::new(BadFields(
            empty.iter().map(|b| b.field.clone()).collect(),
        )));
        return Err(error);
    }
    // ADR 0378 item 5: an unchanged hosted key can stay.
    let bad_keys = feed.new_bad_keys(Language::En, || {
        hosted_document(draft).and_then(|doc| Feed::read(&doc).ok())
    });
    if !bad_keys.is_empty() {
        let places: Vec<String> = bad_keys
            .iter()
            .map(|b| format!("{} ({:?})", b.field, b.value))
            .collect();
        return Err(PipelineError::new(
            PipelineErrorKind::BadKey,
            format!("these key fields are not Nostr keys: {}", places.join(", ")),
        ));
    }
    // ADR 0303 item 39, ADR 0161 item 5: a live item with a refusal stops
    // the write before any change on a host. A warning does not stop it.
    let live_refusals: Vec<_> = crate::live::problems(feed, Language::En)
        .into_iter()
        .filter(|p| p.level == crate::live::LiveProblemLevel::Refusal)
        .collect();
    if !live_refusals.is_empty() {
        if granted {
            let problem = &live_refusals[0];
            return Err(PipelineError::invalid_live(
                &problem.field,
                problem.text.as_str(),
            ));
        }
        let texts: Vec<String> = live_refusals
            .iter()
            .map(|p| format!("{} ({})", p.text, p.guid))
            .collect();
        return Err(PipelineError::new(
            PipelineErrorKind::BadLiveItem,
            format!("a live item is not correct: {}", texts.join(" ")),
        ));
    }
    Ok(())
}

/// Check that the public address of a feed with no connector still gives
/// the base of the draft (ADR 0067 item 9). `web` applies the network
/// policy of the caller.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::Conflict`] when the bytes differ from the
/// base, and [`PipelineErrorKind::Network`] when the read fails.
fn check_public_base(
    collection: &Collection,
    row: &FeedRow,
    web: &crate::web::Web,
    draft: &DraftRow,
) -> Result<(), PipelineError> {
    let read = read_public_base(row, web)?;
    if Some(&read.version) != draft.base_version.as_ref() {
        return Err(hosted_conflict(
            collection,
            row.id,
            "the feed changed at its public address after the draft started",
            Some((&read.bytes, read.last_modified)),
        )?);
    }
    Ok(())
}

/// The feed file at the public address of a feed.
fn read_public_base(
    row: &FeedRow,
    web: &crate::web::Web,
) -> Result<crate::discover::PublicFeed, PipelineError> {
    let url = row.public_url.as_deref().ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::ReadOnly,
            format!("feed {} has no public address", row.id.0),
        )
    })?;
    read_public_feed(web, url)
}

/// The new host of a feed with no connector, and the path on it.
struct PublicTarget<'a> {
    connector: &'a dyn Connector,
    connector_id: ConnectorId,
    path: &'a str,
}

/// Put the feed XML of a feed with no connector on its new host. Studio
/// keeps the base of the draft as a snapshot. It writes nothing at the
/// address before the move (ADR 0067 item 8). Stage 2 runs before the
/// snapshot (ADR 0126 item 14). Gives the version of the new file.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::FileExists`] when a file is at the path, and
/// [`PipelineErrorKind::BadMoveLink`] when stage 2 refuses.
fn put_public_feed_file(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    target: &PublicTarget<'_>,
    draft: &DraftRow,
    moved: Option<&FeedMove>,
    stage_two: &StageTwo<'_>,
) -> Result<Version, PipelineError> {
    let version = match target
        .connector
        .write(target.path, &draft.draft_xml, &Expected::Absent)
    {
        Ok(version) => version,
        Err(error) if error.kind() == ConnectorErrorKind::Conflict => {
            // Only a placed file of this feed, or a file that still matches
            // the mark of the user (ADR 0178 item 7), is replaced. The same
            // bytes are not a finished step here.
            let found = target.connector.read(target.path)?;
            let mark = moved.and_then(|m| m.replaces_file.as_ref());
            let replaced = match &found {
                Some(found)
                    if (collection.is_placed_feed_file(
                        target.connector_id,
                        target.path,
                        id,
                    )? && has_guid_of(&found.bytes, draft))
                        || matches_mark(&found.bytes, mark) =>
                {
                    Some(target.connector.write(
                        target.path,
                        &draft.draft_xml,
                        &Expected::Version(found.version.clone()),
                    ))
                }
                _ => None,
            };
            match replaced {
                Some(Ok(version)) => version,
                Some(Err(error)) if error.kind() != ConnectorErrorKind::Conflict => {
                    return Err(error.into());
                }
                _ => {
                    return Err(match &found {
                        Some(found) => PipelineError::file_exists(
                            collection,
                            target.connector_id,
                            target.path,
                            &found.bytes,
                        ),
                        None => PipelineError::new(
                            PipelineErrorKind::FileExists,
                            format!(
                                "a file exists at {} on the new file host already",
                                target.path
                            ),
                        ),
                    });
                }
            }
        }
        Err(error) => return Err(error.into()),
    };
    if let Some(moved) = moved {
        stage_two.run(hosts, moved)?;
    }
    if let Some(base) = &draft.base_version {
        collection.add_snapshot(id, base, &draft.base_xml)?;
    }
    Ok(version)
}

/// The bytes of a pointer file: the draft with `itunes:new-feed-url` set
/// to `new_url` (ADR 0204 item 19).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the draft is not a feed.
pub(crate) fn pointer_bytes(draft: &DraftRow, new_url: &str) -> Result<Vec<u8>, PipelineError> {
    let mut doc = Document::parse_bytes(&draft.draft_xml)?;
    let mut feed = Feed::read(&doc)?;
    feed.new_feed_url = Some(new_url.to_owned());
    let hosted = hosted_document(draft);
    feed.write_hosted(&mut doc, hosted.as_ref())?;
    Ok(doc.write().into_bytes())
}

/// The paths of the files of `operations` that Studio removed from the
/// server at the end of their 7 days (ADR 0105 item 10).
fn removed_pending_files(
    collection: &Collection,
    operations: &[HostOperation],
) -> Result<Vec<String>, PipelineError> {
    let mut paths = Vec::new();
    for operation in operations {
        if !matches!(operation.kind, OperationKind::Upload | OperationKind::Copy) {
            continue;
        }
        let Some(id) = operation.library_file_id else {
            continue;
        };
        let file = collection.library_file(LibraryFileId(id))?;
        if !file.local && file.removed_at.is_some() {
            paths.push(file.path);
        }
    }
    Ok(paths)
}

/// Removes its file when it goes out of scope. A copy or a move of a file
/// that the server does not hold uses one, in `incoming/`. The file goes
/// after the operation, also after an error (ADR 0105 item 6).
struct TemporaryFile(std::path::PathBuf);

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Read the copy of a file that is not in the library from its host into a
/// temporary file in the `incoming/` folder (ADR 0105 item 6).
fn temporary_copy(
    collection: &Collection,
    hosts: &Hosts,
    file: &crate::collection::LibraryFile,
    incoming: &Path,
) -> Result<TemporaryFile, PipelineError> {
    let missing = || {
        PipelineError::new(
            PipelineErrorKind::Connector,
            format!(
                "{} is not on the server and no file host has a copy",
                file.path
            ),
        )
    };
    let copy = inventory::copies(collection, hosts, file)?
        .into_iter()
        .next()
        .ok_or_else(missing)?;
    let read = hosts
        .get(copy.connector_id)?
        .read(&copy.path)?
        .ok_or_else(missing)?;
    let io_error = |error: std::io::Error| {
        PipelineError::new(
            PipelineErrorKind::Connector,
            format!("{}: cannot write the temporary file: {error}", file.path),
        )
    };
    std::fs::create_dir_all(incoming).map_err(io_error)?;
    let name = format!("copy-{}-{}.tmp", file.id.0, unix_now());
    let guard = TemporaryFile(incoming.join(name));
    std::fs::write(&guard.0, &read.bytes).map_err(io_error)?;
    Ok(guard)
}

/// Put each upload and each copy of `operations` on its host: the first
/// step of [`write_draft`] (ADR 0036 item 15).
///
/// The write does not replace a file that is on the host already. A file
/// at the planned path with the SHA-256 of the library file is the file of
/// the operation, also when the inventory has no record of it (ADR 0034
/// items 2 and 3). An example is the copy from before of a return to an
/// earlier host. After each file, the function records it in the
/// inventory, with the SHA-256 of the library file (ADR 0036 item 6).
///
/// # Errors
///
/// Gives [`PipelineErrorKind::NoFolder`] when the feed has no release
/// folder, and [`PipelineErrorKind::FileExists`] when a different file is
/// on the host at the planned path already.
fn put_uploads_and_copies(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    row: &FeedRow,
    operations: &[HostOperation],
    touched: &mut HashSet<ConnectorId>,
) -> Result<(), PipelineError> {
    for operation in operations {
        if !matches!(operation.kind, OperationKind::Upload | OperationKind::Copy) {
            continue;
        }
        let library_file_id = operation
            .library_file_id
            .expect("an upload or a copy names its library file");
        let file = collection.library_file(LibraryFileId(library_file_id))?;
        let folder = row.folder.as_deref().ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::NoFolder,
                text::message("error-release-no-folder", &[]),
            )
        })?;
        // ADR 0105 item 6: a file that the server does not hold comes from
        // its host. The temporary file goes at the end of this step.
        let temporary = match collection.asset_rules() {
            Some(rules) if !file.local && file.removed_at.is_none() => {
                Some(temporary_copy(collection, hosts, &file, &rules.incoming)?)
            }
            _ => None,
        };
        let library_path = temporary
            .as_ref()
            .map_or_else(|| library.path(folder, &file.path), |t| t.0.clone());
        let read_error = |error: std::io::Error| {
            PipelineError::new(
                PipelineErrorKind::Connector,
                format!("{}: cannot read the library file: {error}", file.path),
            )
        };
        let mut source = std::fs::File::open(&library_path).map_err(read_error)?;
        let length = source.metadata().map_err(read_error)?.len();
        let sha256 = match file.sha256.clone() {
            Some(sha256) => sha256,
            None => crate::digest::sha256_file(&library_path).map_err(read_error)?,
        };
        let target = hosts.get(operation.connector_id)?;
        let replacement = crate::audio_replace::mark_for(collection, row.id, operation)?;
        let expected = match &replacement {
            Some(mark) => crate::audio_replace::expected(hosts, mark, &file)?,
            None => Expected::Absent,
        };
        match target.write_from(&operation.path, &mut source, length, &expected) {
            Ok(_) => {}
            Err(error) if replacement.is_some() => return Err(error.into()),
            Err(error) if error.kind() == ConnectorErrorKind::Conflict => {
                let found = inventory::host_sha(
                    collection,
                    hosts,
                    operation.connector_id,
                    &operation.path,
                )?;
                if found.as_deref() != Some(sha256.as_str()) {
                    return Err(PipelineError::new(
                        PipelineErrorKind::FileExists,
                        format!("a file exists at {} already", operation.path),
                    ));
                }
            }
            Err(error) => return Err(error.into()),
        }
        if let Some(mark) = replacement.as_ref() {
            crate::audio_replace::confirm(hosts, mark, &file)?;
        }
        let listed = target.stat(&operation.path)?.ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::Connector,
                format!("{} is not on the file host after the write", operation.path),
            )
        })?;
        collection.put_host_file(
            operation.connector_id,
            &operation.path,
            listed.size,
            &listed.stamp,
        )?;
        collection.set_host_file_sha(operation.connector_id, &operation.path, &sha256)?;
        touched.insert(operation.connector_id);
    }
    Ok(())
}

/// The public address of the feed file after the write: the address of
/// the feed row, or else the address that its host gives for its path
/// (ADR 0021). With a feed move, the host and the path are the new ones.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection or the host set fails.
fn written_feed_url(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    (connector_id, path): (ConnectorId, &str),
    feed_move: Option<&FeedMove>,
) -> Result<Option<String>, PipelineError> {
    if let Some(url) = collection.feed(id)?.public_url {
        return Ok(Some(url));
    }
    let (connector_id, path) =
        feed_move.map_or((connector_id, path), |m| (m.connector_id, m.path.as_str()));
    Ok(hosts.get(connector_id)?.public_url(path))
}

/// Confirm each new file of `operations`, and the feed file: the third
/// step of [`write_draft`], before any deletion (ADR 0036 item 15,
/// ADR 0043 items 7 and 8).
///
/// A new file is an upload, a copy or a confirmation. `stat` of its host
/// must give a file with the size of the operation. Then the public
/// address of the file must pass `addresses`, when the file has one.
/// The function also requests `feed_url`, when it is not `None`. It
/// examines each file before it gives an error. It does not read the
/// content of a file.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::NotVerified`] for a missing file or a different size.
/// Gives [`PipelineErrorKind::PublicAddressStatus`] for an HTTP error.
/// Gives [`PipelineErrorKind::NotReachable`] when the host gives no answer.
fn confirm_new_addresses(
    hosts: &Hosts,
    addresses: &dyn AddressCheck,
    operations: &[HostOperation],
    feed_url: Option<&str>,
    deferred_folder: Option<ConnectorId>,
) -> Result<(), PipelineError> {
    let mut kind = PipelineErrorKind::NotReachable;
    let mut failed: Vec<Message> = Vec::new();
    let mut record_failure = |error: PipelineError| {
        match error.kind() {
            PipelineErrorKind::NotVerified => kind = PipelineErrorKind::NotVerified,
            PipelineErrorKind::PublicAddressStatus if kind != PipelineErrorKind::NotVerified => {
                kind = PipelineErrorKind::PublicAddressStatus;
            }
            PipelineErrorKind::PublicAddressStatus | PipelineErrorKind::NotReachable => {}
            _ => return Err(error),
        }
        failed.push(error.message());
        Ok(())
    };
    for operation in operations {
        if !matches!(
            operation.kind,
            OperationKind::Upload | OperationKind::Copy | OperationKind::Confirm
        ) {
            continue;
        }
        let target = hosts.get(operation.connector_id)?;
        if let Err(error) = confirm_new_file(
            target,
            addresses,
            &operation.path,
            operation.size,
            operation
                .url
                .as_deref()
                .filter(|_| Some(operation.connector_id) != deferred_folder),
        ) {
            record_failure(error)?;
        }
    }
    if let Some(url) = feed_url
        && let Err(error) = addresses.check_public_address(url)
    {
        record_failure(error)?;
    }
    if failed.is_empty() {
        Ok(())
    } else {
        let causes: Vec<&str> = failed.iter().map(Message::as_str).collect();
        let english = format!(
            "these files did not pass the check, and Studio deleted nothing: {}",
            causes.join("; ")
        );
        // The step of a status error refers to the address, so the text names
        // each address (ADR 0360 item 16). The other kinds have a full step.
        let message = if kind == PipelineErrorKind::PublicAddressStatus {
            Message::joined(english, failed)
        } else {
            english.into()
        };
        Err(PipelineError::new(kind, message))
    }
}

/// Check the size and public address of one new file
///
/// # Errors
/// Gives an error when the file size or public address does not pass.
pub fn confirm_new_file(
    target: &dyn Connector,
    addresses: &dyn AddressCheck,
    path: &str,
    size: u64,
    url: Option<&str>,
) -> Result<(), PipelineError> {
    match target.stat(path)? {
        None => {
            return Err(PipelineError::new(
                PipelineErrorKind::NotVerified,
                format!("{path} is not on its file host"),
            ));
        }
        Some(file) if file.size != size => {
            return Err(PipelineError::new(
                PipelineErrorKind::NotVerified,
                format!(
                    "{path} has {} bytes on its file host, not {size}",
                    file.size
                ),
            ));
        }
        Some(_) => {}
    }
    if let Some(url) = url.filter(|url| !inventory::is_placeholder_address(url)) {
        addresses.check_public_address(url)?;
    }
    Ok(())
}

/// Keep the draft after a confirmation that failed (ADR 0043 item 9).
/// Then scan each host in `touched`.
///
/// The draft XML does not change. The written version and the written
/// bytes become the base of the draft. The draft loses its copies and its
/// feed move, and keeps its deletions. It gets a confirmation for each
/// upload, copy and confirmation of `operations`, so that the next write
/// requests the files again.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails.
fn keep_draft_after_failed_confirmation(
    collection: &Collection,
    hosts: &Hosts,
    id: FeedId,
    draft: &DraftRow,
    version: &Version,
    operations: &[HostOperation],
    touched: &HashSet<ConnectorId>,
) -> Result<(), PipelineError> {
    collection.save_draft(
        id,
        &DraftRow {
            base_version: Some(version.clone()),
            base_xml: draft.draft_xml.clone(),
            draft_xml: draft.draft_xml.clone(),
        },
    )?;
    confirm_files_on_next_write(collection, id, operations)?;
    collection.remove_draft_feed_move(id)?;
    for &connector_id in touched {
        inventory::scan(collection, hosts, connector_id)?;
    }
    Ok(())
}

/// Give the draft a confirmation for each upload, copy and confirmation of
/// `operations`, so that the next write requests the files again. The
/// draft loses its copies, and keeps its deletions.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails.
fn confirm_files_on_next_write(
    collection: &Collection,
    id: FeedId,
    operations: &[HostOperation],
) -> Result<(), PipelineError> {
    for operation in collection.draft_operations(id)? {
        if matches!(
            operation.kind,
            DraftOperationKind::Copy | DraftOperationKind::Confirm
        ) {
            // A copy can use an existing file, so it can have no host operation.
            if let Some(file_id) = operation.library_file_id {
                collection.record_library_file_path(
                    file_id,
                    operation.connector_id,
                    &operation.path,
                )?;
            }
            collection.remove_draft_operation(id, operation.id)?;
        }
    }
    for operation in operations {
        if matches!(
            operation.kind,
            OperationKind::Upload | OperationKind::Copy | OperationKind::Confirm
        ) {
            collection.add_draft_operation(
                id,
                DraftOperationKind::Confirm,
                operation.library_file_id.map(LibraryFileId),
                operation.connector_id,
                &operation.path,
            )?;
        }
    }
    Ok(())
}

/// Record the old copy of each hold of the draft. Then remove each record of
/// a file that this write put again or deleted (ADR 0148 items 7, 12 and 13).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails.
fn record_old_copies(
    collection: &Collection,
    id: FeedId,
    operations: &[HostOperation],
) -> Result<(), PipelineError> {
    let written_at = crate::collection::now();
    let draft_operations = collection.draft_operations(id)?;
    for operation in &draft_operations {
        if operation.kind == DraftOperationKind::Hold {
            collection.add_old_copy(
                id,
                operation.connector_id,
                &operation.path,
                operation.to_connector_id,
                written_at,
                operation
                    .wait_days
                    .unwrap_or(crate::moves::DEFAULT_WAIT_DAYS),
            )?;
        }
    }
    // A copy of bytes that the host has already gives no host operation, so
    // the draft operations also count.
    for operation in &draft_operations {
        if matches!(
            operation.kind,
            DraftOperationKind::Copy | DraftOperationKind::Confirm
        ) {
            collection.remove_old_copies_at(operation.connector_id, &operation.path)?;
        }
    }
    for operation in operations {
        if operation.kind != OperationKind::Hold {
            collection.remove_old_copies_at(operation.connector_id, &operation.path)?;
        }
    }
    Ok(())
}

/// Delete each deletion of `operations`, with the stamp from the
/// inventory: the fourth step of [`write_draft`] (ADR 0036 items 13 and
/// 16).
///
/// A deletion with no row in the inventory is already gone, and the
/// function does nothing for it.
///
/// # Errors
///
/// Gives [`PipelineErrorKind::Conflict`] when a host file has a
/// different stamp than the inventory.
fn delete_each_operation(
    collection: &Collection,
    hosts: &Hosts,
    operations: &[HostOperation],
    touched: &mut HashSet<ConnectorId>,
    deleted_on: &mut HashSet<ConnectorId>,
) -> Result<(), PipelineError> {
    for operation in operations {
        if operation.kind != OperationKind::Delete {
            continue;
        }
        let target = hosts.get(operation.connector_id)?;
        let public_url = target.public_url(&operation.path);
        let Some(host_file) = collection.host_file(operation.connector_id, &operation.path)? else {
            collection.record_library_file_host_delete(
                operation.connector_id,
                &operation.path,
                public_url.as_deref(),
            )?;
            continue;
        };
        match target.delete(&operation.path, &host_file.stamp) {
            Ok(()) => {
                collection.record_library_file_host_delete(
                    operation.connector_id,
                    &operation.path,
                    public_url.as_deref(),
                )?;
                collection.remove_host_file(operation.connector_id, &operation.path)?;
                collection.remove_placed_feed_file(operation.connector_id, &operation.path)?;
                touched.insert(operation.connector_id);
                deleted_on.insert(operation.connector_id);
            }
            Err(error) if error.kind() == ConnectorErrorKind::Conflict => {
                return Err(PipelineError::new(
                    PipelineErrorKind::Conflict,
                    format!("{} changed on the file host after the scan", operation.path),
                ));
            }
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

/// Discard a draft and remove its changes from each open change set.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails.
pub fn discard_draft(collection: &Collection, id: FeedId) -> Result<(), PipelineError> {
    let discard = || {
        clear_draft_operations(collection, id)?;
        collection.delete_draft(id)?;
        collection.discard_change_set_feed(id)?;
        Ok(())
    };
    if collection.db().is_autocommit() {
        collection.catalog_transaction(discard)
    } else {
        discard()
    }
}

/// Remove the host operations and show grants of a draft.
pub(crate) fn clear_draft_operations(
    collection: &Collection,
    id: FeedId,
) -> Result<(), PipelineError> {
    crate::address::discard_host_address_move(collection, id)?;
    collection.remove_draft_operations(id)?;
    collection.remove_draft_feed_move(id)?;
    collection.remove_draft_feed_delete(id)?;
    collection.remove_signing_plan(id)?;
    collection.remove_draft_grants(id)?;
    collection.remove_manual_upload_session(id)?;
    // A move of the draft changed the file host of the release. The discard
    // puts back the earlier value (ADR 0261 item 21).
    collection.restore_files_connector(id)?;
    // A delete record that is still there means that a restore write did not
    // finish (a write removes the record). The feed goes back to the state
    // after the delete: read-only, with the record. A writable feed with no
    // file on the host must not occur (ADR 0131 item 14).
    if collection.feed_host_delete(id)?.is_some() {
        collection.clear_feed_location(id)?;
    }
    Ok(())
}

/// Start a draft from a snapshot, to roll the feed back. The user approves
/// its diff and writes it like each other draft.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no such snapshot or the file
/// does not exist.
pub fn draft_from_snapshot(
    collection: &Collection,
    connector: &dyn Connector,
    id: FeedId,
    snapshot: SnapshotId,
) -> Result<DraftRow, PipelineError> {
    let xml = collection.snapshot_xml(id, snapshot)?;
    let mut draft = start_draft(collection, connector, id)?;
    // A snapshot that differs from the live file only in the date is no
    // change. Otherwise the roll back is a change and gets the date of its
    // base (ADR 0127 item 17).
    if !same_apart_from_stamp(&xml, &draft.base_xml) {
        draft.draft_xml = xml;
        draft = with_base_stamp(draft)?;
    }
    collection.save_draft(id, &draft)?;
    Ok(draft)
}

/// The bytes that [`write_draft`] writes for the current draft of a feed.
/// The upload sheet of a `manual` file host saves these bytes (ADR 0293
/// items 19 and 20).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the feed has no draft or its XML is not
/// valid.
pub fn written_bytes(collection: &Collection, id: FeedId) -> Result<Vec<u8>, PipelineError> {
    Ok(one_cover(current_draft(collection, id)?)?.draft_xml)
}

/// The draft with one channel cover (ADR 0060 item 8). When the channel
/// `itunes:image` and the `url` of the RSS `<image>` are two different
/// addresses, the `url` gets the address of `itunes:image`. The diff and
/// the write both use these bytes, so the diff shows the change.
fn one_cover(mut draft: DraftRow) -> Result<DraftRow, PipelineError> {
    let mut doc = Document::parse_bytes(&draft.draft_xml)?;
    let mut feed = Feed::read(&doc)?;
    let present = |text: &Option<String>| text.as_deref().is_some_and(|t| !t.is_empty());
    let Some(rss) = feed.rss_image.as_mut() else {
        return Ok(draft);
    };
    if !present(&feed.image) || !present(&rss.url) || rss.url == feed.image {
        return Ok(draft);
    }
    rss.url.clone_from(&feed.image);
    feed.write(&mut doc)?;
    draft.draft_xml = doc.write().into_bytes();
    Ok(draft)
}

pub(crate) fn current_draft(
    collection: &Collection,
    id: FeedId,
) -> Result<DraftRow, PipelineError> {
    collection.draft(id)?.ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::NoDraft,
            text::message("error-no-draft", &[]),
        )
    })
}

/// Read the model of the file that started the draft.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the draft is missing or its base is not a feed.
pub(crate) fn draft_base_model(
    collection: &Collection,
    id: FeedId,
) -> Result<Option<Feed>, PipelineError> {
    let draft = current_draft(collection, id)?;
    draft_base_model_from_xml(&draft.base_xml)
}

/// The ID of the diff of a draft, from its bytes and `extra`. The ID
/// changes when `extra` changes.
///
/// `extra` is the bytes of [`operation_bytes`], or an empty slice for a
/// caller that does not yet know the host operations of the draft
/// (ADR 0036 item 14).
fn diff_id(draft: &DraftRow, extra: &[u8]) -> DiffId {
    let base = draft
        .base_version
        .as_ref()
        .map_or("absent", Version::as_str);
    let mut bytes = Vec::new();
    bytes.extend_from_slice(base.as_bytes());
    bytes.push(0);
    bytes.extend_from_slice(&draft.draft_xml);
    bytes.extend_from_slice(extra);
    DiffId(sha256_hex(&[&bytes]))
}

/// The refusal code of a granted operation.
#[must_use]
pub fn granted_error_code(kind: PipelineErrorKind) -> &'static str {
    match kind {
        PipelineErrorKind::NoItem => "no_item",
        PipelineErrorKind::ItemLive => "item_live",
        PipelineErrorKind::TooManyPending => "too_many_pending",
        PipelineErrorKind::LiveItemInvalid | PipelineErrorKind::BadLiveItem => "live_item_invalid",
        PipelineErrorKind::BadStatus => "bad_status",
        PipelineErrorKind::DraftOpen => "draft_open",
        PipelineErrorKind::GrantNotActive => "no_grant",
        _ => "write_refused",
    }
}

#[cfg(test)]
mod sort_tests {
    use super::*;
    use crate::xml::Document;

    #[test]
    fn a_placeholder_behind_an_op3_prefix_gets_its_new_address_with_the_prefix() {
        let prefix = "https://op3.dev/e,pg=b9ca4e25-5caf-44d8-bc7a-f4d821f44c1d/";
        let changes = vec![(
            "pending:album/01-a.mp3".to_owned(),
            "https://site.example/files/01-a.mp3".to_owned(),
        )];
        assert_eq!(
            public_of(&format!("{prefix}pending:album/01-a.mp3"), &changes),
            Some(format!("{prefix}https://site.example/files/01-a.mp3")),
            "ADR 0293 item 36: a copied track keeps its OP3 prefix, and the pasted address goes behind it. Fix public_of and media::plain_address."
        );
        assert_eq!(
            public_of("pending:album/01-a.mp3", &changes),
            Some("https://site.example/files/01-a.mp3".to_owned()),
            "ADR 0122 item 15: a placeholder with no prefix gets the new address. Fix public_of."
        );
        assert_eq!(
            public_of("https://other.example/01-a.mp3", &changes),
            None,
            "a different address does not change. Fix public_of."
        );
    }

    fn feed(channel: &str, item: &str) -> Feed {
        let xml = format!(
            r#"<rss version="2.0" xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>T</title>{channel}<item><guid>t1</guid><title>One</title>{item}</item></channel></rss>"#
        );
        Feed::read(&Document::parse_bytes(xml.as_bytes()).unwrap()).unwrap()
    }

    fn block(rows: &[(&str, &str, bool)]) -> String {
        let rows = rows
            .iter()
            .map(|(name, split, fee)| {
                let fee = if *fee { r#" fee="true""# } else { "" };
                format!(
                    r#"<podcast:valueRecipient name="{name}" type="node" address="{name}" split="{split}"{fee}/>"#
                )
            })
            .collect::<Vec<_>>()
            .concat();
        format!(r#"<podcast:value type="lightning" method="keysend">{rows}</podcast:value>"#)
    }

    fn names(blocks: &[Entry<ValueBlock>]) -> Vec<String> {
        blocks[0]
            .recipients
            .iter()
            .map(|r| r.value.name.clone().unwrap_or_default())
            .collect()
    }

    #[test]
    fn a_changed_block_sorts_with_the_biggest_split_first_and_each_fee_last() {
        let source = block(&[
            ("a", "1", false),
            ("fee", "50", true),
            ("b", "9", false),
            ("c", "9", false),
        ]);
        let current = feed(&source, "");
        let mut sent = current.clone();
        sent.values[0].value.recipients[0].value.split = Some("2".to_owned());
        sort_changed_recipients(&current, None, &mut sent);
        assert_eq!(
            names(&sent.values),
            ["b", "c", "a", "fee"],
            "ADR 0144 item 5"
        );
    }

    #[test]
    fn a_block_that_the_save_does_not_change_keeps_its_sequence() {
        let source = block(&[("small", "1", false), ("big", "99", false)]);
        let current = feed(&source, &source);
        let mut sent = current.clone();
        sent.items[0].value.values[0].value.recipients[0]
            .value
            .split = Some("2".to_owned());
        sort_changed_recipients(&current, None, &mut sent);
        assert_eq!(names(&sent.values), ["small", "big"], "ADR 0144 item 6");
        assert_eq!(
            names(&sent.items[0].values),
            ["big", "small"],
            "ADR 0144 item 5"
        );
    }

    #[test]
    fn recipient_sort_uses_entry_keys_before_guids_for_items_and_live_items() {
        let small_first = block(&[("small", "1", false), ("big", "99", false)]);
        let big_first = block(&[("big", "99", false), ("small", "1", false)]);
        for guid in ["", "<guid></guid>", "<guid>shared</guid>"] {
            let xml = format!(
                r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel>
                <item>{guid}{big_first}</item><item>{guid}{small_first}</item>
                <podcast:liveItem status="ended">{guid}{big_first}</podcast:liveItem>
                <podcast:liveItem status="ended">{guid}{small_first}</podcast:liveItem>
                </channel></rss>"#
            );
            let current = Feed::read(&Document::parse_bytes(xml.as_bytes()).unwrap()).unwrap();
            let mut sent = current.clone();
            let mut new_item = current.items[1].value.clone();
            new_item.guid = None;
            sent.items.push(Entry::new(new_item));
            let mut new_live = current.live_items[1].value.clone();
            new_live.item.guid = Some(String::new());
            sent.live_items.push(Entry::new(new_live));
            sort_changed_recipients(&current, None, &mut sent);
            assert_eq!(names(&sent.items[1].values), ["small", "big"]);
            assert_eq!(names(&sent.live_items[1].item.values), ["small", "big"]);
            assert_eq!(names(&sent.items[2].values), ["big", "small"]);
            assert_eq!(names(&sent.live_items[2].item.values), ["big", "small"]);
        }
    }

    #[test]
    fn conflict_time_prefers_last_build_date_then_uses_host_time() {
        let with_date = br"<rss><channel><title>Test</title><lastBuildDate>Sun, 06 Nov 1994 08:49:37 GMT</lastBuildDate></channel></rss>";
        let without_date = br"<rss><channel><title>Test</title></channel></rss>";
        let build_time = crate::datetime::parse_rfc2822("Sun, 06 Nov 1994 08:49:37 GMT")
            .expect("valid date")
            .seconds;
        assert_eq!(hosted_change_seconds(with_date, Some(12)), Some(build_time));
        assert_eq!(hosted_change_seconds(without_date, Some(12)), Some(12));
    }
}
