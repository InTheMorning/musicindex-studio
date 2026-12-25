//! The Nostr contact way and its NIP-17 request.

use ::nostr::prelude::{Event, Keys, Kind, PublicKey, Tag, Timestamp, UnsignedEvent};
use musicindex_language::Language;
use serde::Serialize;

use super::{
    Contact, ContactWay, InboxError, LinkKey, contact_read, now, outgoing_link, requested,
    shown_title,
};
use crate::collection::{Collection, FeedId};
use crate::connector::{self, relay};
use crate::library::Library;
use crate::musicindex::MusicIndex;
use crate::net::NetPolicy;
use crate::nip46::{self, RemoteSigner};
use crate::nostr_events::{LOOKUP_RELAYS, npub_text, parse_public_key, sign_with_keys};
use crate::pipeline;
use crate::text::{self, Value};
use crate::vault::OpenVault;
use crate::web::Web;

/// The minimum time between Nostr requests, in seconds.
const SEND_INTERVAL: i64 = 7 * 86400;
/// The maximum age of a seal or gift wrap, in seconds.
const RANDOM_AGE: u64 = 2 * 86400;

/// The sources for a contact read or send.
pub struct ContactContext<'a> {
    collection: &'a Collection,
    web: &'a Web,
    index: &'a MusicIndex,
    library: Option<&'a Library>,
    vault: Option<&'a OpenVault>,
    signer: Option<&'a RemoteSigner>,
    policy: NetPolicy,
    lookup_relays: Vec<String>,
}

impl std::fmt::Debug for ContactContext<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContactContext").finish_non_exhaustive()
    }
}

impl<'a> ContactContext<'a> {
    /// Start a contact context with no vault or signer.
    #[must_use]
    pub fn new(collection: &'a Collection, web: &'a Web, index: &'a MusicIndex) -> Self {
        Self {
            collection,
            web,
            index,
            library: None,
            vault: None,
            signer: None,
            policy: NetPolicy::Open,
            lookup_relays: LOOKUP_RELAYS.iter().map(|value| (*value).into()).collect(),
        }
    }

    /// Set the library of the collection.
    #[must_use]
    pub fn library(mut self, library: Option<&'a Library>) -> Self {
        self.library = library;
        self
    }

    /// Set the open vault.
    #[must_use]
    pub fn vault(mut self, vault: Option<&'a OpenVault>) -> Self {
        self.vault = vault;
        self
    }

    /// Set the connected NIP-46 signer.
    #[must_use]
    pub fn signer(mut self, signer: Option<&'a RemoteSigner>) -> Self {
        self.signer = signer;
        self
    }

    /// Set the network policy.
    #[must_use]
    pub fn policy(mut self, policy: &NetPolicy) -> Self {
        self.policy = policy.clone();
        self
    }

    /// Set the lookup relays for a test.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn lookup_relays(mut self, relays: &[String]) -> Self {
        self.lookup_relays = relays.to_vec();
        self
    }
}

/// The public sender, receiver and time of the Nostr way.
#[derive(Debug, Serialize)]
pub struct NostrWay {
    /// The master publisher page title.
    pub sender_page: String,
    /// The short sender key.
    pub sender: String,
    /// The short receiver key.
    pub receiver: String,
    /// The time of the last Nostr request, in Unix seconds.
    pub requested_at: Option<i64>,
    /// The next permitted send time, in Unix seconds.
    pub can_send_at: Option<i64>,
}

enum Sender<'a> {
    Vault(Keys),
    Remote(&'a RemoteSigner, PublicKey),
}

impl Sender<'_> {
    fn public_key(&self) -> PublicKey {
        match self {
            Self::Vault(keys) => keys.public_key(),
            Self::Remote(_, key) => *key,
        }
    }
}

struct Prepared<'a> {
    sender: Sender<'a>,
    receiver: PublicKey,
    relays: Vec<String>,
}

fn invalid(error: impl std::fmt::Display) -> InboxError {
    InboxError::Invalid(error.to_string())
}

/// The master publisher feed of a link (ADR 0331 item 7).
enum Master {
    /// The page title and its written copy.
    Page(String, Box<crate::feed::Feed>),
    /// The release has no page in its field Publisher.
    NoPublisher,
    /// The page in the field Publisher is not in the collection.
    Outside(String),
    /// Studio cannot read the written copy of the feed.
    Unreadable(String),
}

fn master_publisher(
    cx: &ContactContext<'_>,
    own: &super::LinkFeed,
    language: Language,
) -> Result<Master, InboxError> {
    let own_id = own
        .id
        .map(FeedId)
        .ok_or_else(|| invalid("The written feed is not in the collection."))?;
    let own_row = cx.collection.feed(own_id)?;
    let own_model = pipeline::written_copy(cx.collection, cx.library, &own_row);
    let Some(model) = own_model else {
        return Ok(Master::Unreadable(own.title.clone()));
    };
    if model.medium.as_deref() == Some("publisher") {
        return Ok(Master::Page(own.title.clone(), Box::new(model)));
    }
    Ok(
        match crate::publisher::written_release_publisher(
            cx.collection,
            cx.library,
            own_id,
            language,
        )? {
            Some(page) => match page.id {
                Some(id) => {
                    let model =
                        cx.collection.feed(id).ok().and_then(|row| {
                            pipeline::written_copy(cx.collection, cx.library, &row)
                        });
                    match model {
                        Some(model) => Master::Page(page.title, Box::new(model)),
                        None => Master::Unreadable(page.title),
                    }
                }
                None => Master::Outside(page.title),
            },
            None => Master::NoPublisher,
        },
    )
}

/// The title and the written copy of the page that sends the request, or the
/// cause, in `language`, why there is none.
fn sending_page(
    master: Master,
    own_title: &str,
    language: Language,
) -> Result<(String, Box<crate::feed::Feed>), String> {
    match master {
        Master::Page(title, model) => Ok((shown_title(&title, language), model)),
        Master::NoPublisher => Err(text::text(
            language,
            "inbox-nostr-add-page",
            &[("title", Value::Text(&shown_title(own_title, language)))],
        )),
        Master::Outside(page) => Err(format!(
            "{} {}",
            text::text(
                language,
                "inbox-nostr-page-outside",
                &[("page", Value::Text(&shown_title(&page, language)))]
            ),
            text::text(language, "inbox-nostr-page-only", &[])
        )),
        Master::Unreadable(title) => Err(text::text(
            language,
            "inbox-nostr-unreadable",
            &[("title", Value::Text(&shown_title(&title, language)))],
        )),
    }
}

fn prepare<'a>(
    cx: &ContactContext<'a>,
    key: &LinkKey,
    language: Language,
) -> Result<(Contact, Option<Prepared<'a>>), InboxError> {
    let mut contact = contact_read(cx.collection, cx.web, key, language)?;
    let link = outgoing_link(cx.collection, key)?;
    let (own, other) = link.sides();
    let receiver = contact.receiver_key.clone().or_else(|| {
        cx.index
            .feed_keys(&other.guid)
            .ok()
            .flatten()?
            .feed_keys
            .first()
            .and_then(|key| npub_text(key))
    });
    let Some(receiver_text) = receiver else {
        return Ok((contact, None));
    };
    let receiver = parse_public_key(&receiver_text).map_err(invalid)?;
    let (title, model) =
        match sending_page(master_publisher(cx, own, language)?, &own.title, language) {
            Ok(page) => page,
            Err(reason) => {
                contact.nostr_reason = Some(reason);
                return Ok((contact, None));
            }
        };
    let sender_text = crate::profiles::channel_keys(&model)
        .into_iter()
        .next()
        .map(|(_, key)| key);
    let Some(sender_text) = sender_text else {
        contact.nostr_reason = Some(text::text(
            language,
            "inbox-nostr-add-key",
            &[("title", Value::Text(&title))],
        ));
        return Ok((contact, None));
    };
    let sender_key = parse_public_key(&sender_text).map_err(invalid)?;
    let keys = connector::vault_keys(&cx.collection.connectors()?, cx.vault)
        .into_iter()
        .find(|keys| keys.public_key() == sender_key);
    let sender = if let Some(keys) = keys {
        Sender::Vault(keys)
    } else if let Some(signer) = cx
        .signer
        .filter(|signer| signer.get_public_key().ok() == Some(sender_key))
    {
        Sender::Remote(signer, sender_key)
    } else {
        let short = musicindex_value::short_address(&sender_text);
        contact.nostr_reason = Some(format!(
            "{} {}",
            text::text(
                language,
                "inbox-nostr-needs-secret",
                &[("key", Value::Text(&short))]
            ),
            text::text(language, "inbox-nostr-add-secret", &[])
        ));
        return Ok((contact, None));
    };
    let relays = relay::key_lists_with_policy(&receiver, &cx.lookup_relays, &cx.policy)
        .map(|lists| lists.message_relays.into_iter().take(3).collect::<Vec<_>>())
        .unwrap_or_default();
    if relays.is_empty() {
        contact.nostr_reason = Some(text::text(
            language,
            "inbox-nostr-no-relays",
            &[("title", Value::Text(&shown_title(&other.title, language)))],
        ));
        return Ok((contact, None));
    }
    let requested_at = link.nostr_sent_at;
    let way = ContactWay {
        way: "nostr",
        // The name of a protocol.
        label: "Nostr".to_owned(),
        address: None,
        url: None,
        nostr: Some(NostrWay {
            sender_page: title,
            sender: musicindex_value::short_address(&sender_text),
            receiver: musicindex_value::short_address(&receiver_text),
            requested_at,
            can_send_at: requested_at.map(|time| time.saturating_add(SEND_INTERVAL)),
        }),
    };
    contact.ways.insert(contact.ways.len() - 1, way);
    Ok((
        contact,
        Some(Prepared {
            sender,
            receiver,
            relays,
        }),
    ))
}

/// Read all contact ways for a written link.
///
/// # Errors
/// Gives an Inbox error when the collection or written link cannot be read.
pub fn contact(
    cx: &ContactContext<'_>,
    key: &LinkKey,
    language: Language,
) -> Result<Contact, InboxError> {
    prepare(cx, key, language).map(|(contact, _)| contact)
}

fn random_time() -> Result<Timestamp, InboxError> {
    let mut bytes = [0; 8];
    getrandom::fill(&mut bytes).map_err(invalid)?;
    let age = u64::from_le_bytes(bytes) % (RANDOM_AGE + 1);
    Ok(Timestamp::from(
        (u64::try_from(now()).unwrap_or_default()).saturating_sub(age),
    ))
}

fn gift_wrap(contact: &Contact, prepared: &Prepared<'_>) -> Result<Event, InboxError> {
    let tag = Tag::parse(vec![
        "link_request".into(),
        serde_json::to_string(&contact.request).map_err(invalid)?,
    ])
    .map_err(invalid)?;
    let mut rumor = UnsignedEvent::new(
        prepared.sender.public_key(),
        Timestamp::from(u64::try_from(now()).unwrap_or_default()),
        Kind::Custom(14),
        vec![Tag::public_key(prepared.receiver), tag],
        &contact.text,
    );
    rumor.ensure_id();
    let rumor_json = rumor.as_json();
    let content = match &prepared.sender {
        Sender::Vault(keys) => {
            nip46::encrypt_text(keys.secret_key(), &prepared.receiver, &rumor_json)
        }
        Sender::Remote(signer, _) => signer.nip44_encrypt(&prepared.receiver, &rumor_json),
    }
    .map_err(invalid)?;
    let unsigned = UnsignedEvent::new(
        prepared.sender.public_key(),
        random_time()?,
        Kind::Custom(13),
        vec![],
        content,
    );
    let seal = match &prepared.sender {
        Sender::Vault(keys) => sign_with_keys(unsigned, keys).map_err(invalid)?,
        Sender::Remote(signer, _) => signer.sign_event(unsigned).map_err(invalid)?,
    };
    let random = nip46::new_keys().map_err(invalid)?;
    let content = nip46::encrypt_text(random.secret_key(), &prepared.receiver, &seal.as_json())
        .map_err(invalid)?;
    let wrap = UnsignedEvent::new(
        random.public_key(),
        random_time()?,
        Kind::Custom(1059),
        vec![Tag::public_key(prepared.receiver)],
        content,
    );
    sign_with_keys(wrap, &random).map_err(invalid)
}

/// Send a Nostr request and record it after a relay accepts it.
///
/// # Errors
/// Gives an Inbox error when the way is not available or Studio cannot send.
/// A send before the permitted time also gives an error.
pub fn send(cx: &ContactContext<'_>, key: &LinkKey) -> Result<(), InboxError> {
    // The user does not see these words.
    let (contact, prepared) = prepare(cx, key, Language::En)?;
    let prepared = prepared.ok_or_else(|| invalid("The Nostr way is not available."))?;
    if contact
        .ways
        .iter()
        .filter_map(|way| way.nostr.as_ref())
        .any(|way| way.can_send_at.is_some_and(|time| now() < time))
    {
        return Err(invalid("Wait 7 days before you send the request again."));
    }
    let wrap = gift_wrap(&contact, &prepared)?;
    let mut accepted = false;
    let mut errors = Vec::new();
    let mut refused_by_policy = false;
    for url in prepared.relays {
        match relay::publish(&url, &wrap, relay::RELAY_TIMEOUT, &cx.policy) {
            Ok(answer) if answer.accepted => accepted = true,
            Ok(answer) => errors.push(format!("{url}: {}", answer.message)),
            Err(error) => {
                refused_by_policy |= error.kind() == connector::ConnectorErrorKind::NotPublic;
                errors.push(format!("{url}: {error}"));
            }
        }
    }
    if !accepted {
        let message = format!("Studio could not send the request. {}", errors.join(". "));
        if refused_by_policy {
            return Err(InboxError::Connector(connector::ConnectorError::new(
                connector::ConnectorErrorKind::NotPublic,
                message,
            )));
        }
        return Err(invalid(message));
    }
    requested(cx.collection, key, "nostr")
}
