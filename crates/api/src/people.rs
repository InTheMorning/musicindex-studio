//! The routes of the people (ADR 0203, ADR 0203).
//!
//! Only the routes of the profile addresses make a request to a host or a
//! relay. The other routes read the lookups that the collection keeps.

use crate::language::RequestLanguage;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use musicindex_language::Language;
use serde::Deserialize;
use serde_json::{Value, json};
use studio_core::change_set::{
    self, Cause, Outcome, PersonOperation, RecipientKey, RecipientOperation, Wallet,
};
use studio_core::collection::{Collection, CollectionError, CollectionErrorKind, FeedId};
use studio_core::feed::{CreditPlace, Feed};
use studio_core::keysend::{self, Lookup};
use studio_core::lookup;
use studio_core::people::{
    self, LinkEvidence, MakePerson, MemberFeed, Person, PersonFields, PersonId, PersonItems,
    PersonSave,
};
use studio_core::person_feed::{self, KnownFeedSearch, MakePersonFeed};
use studio_core::pipeline::{PipelineError, PipelineErrorKind};
use studio_core::profiles;
use studio_core::xml::Document;

use crate::error::ApiError;
use crate::routes::search_request;
use crate::routes::{
    ApiResult, Shared, blocking, blocking_unlocked, change_set_json, ensure_draft, files_feed,
    new_feed_connector, now_seconds,
};
use crate::workspace::Workspace;
use studio_core::musicindex::{
    IndexEntity, MusicIndex, field_list, name_insert, plan_publisher_search, plan_search,
};
use studio_core::text::{self, Value as TextValue};
use studio_core::web::WebError;

/// The core refuses a value of a person with `Invalid`. This route family
/// names that refusal `invalid_person`. The other errors keep the mapping
/// of the collection.
fn person_error(error: CollectionError) -> ApiError {
    // ADR 0245 item 9: an address that is not correct names the field and
    // gives the repair text, so the field can offer Add https://.
    if let Some(refusal) = error.address_refusal() {
        return ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "bad_address",
            error.message(),
        )
        .with_details(json!({ "fields": [refusal.field], "repair": refusal.repair }));
    }
    if error.kind() == CollectionErrorKind::Invalid {
        return ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_person",
            error.message(),
        );
    }
    error.into()
}

/// The stored keysend lookups, by lowercase address.
pub(crate) fn lookups(collection: &Collection) -> Result<HashMap<String, Lookup>, ApiError> {
    Ok(collection
        .keysend_lookups()?
        .into_iter()
        .map(|lookup| (lookup.address.clone(), lookup))
        .collect())
}

/// A person as JSON, with the default address that applies now and the
/// feeds that use the person. The list gives only the counts.
fn person_json(
    w: &Workspace,
    person: &Person,
    lookups: &HashMap<String, Lookup>,
    counts_only: bool,
    language: Language,
) -> Result<Value, ApiError> {
    let collection = &w.collection;
    let uses = people::uses(collection, person, lookups)?;
    let mut value = serde_json::to_value(person).map_err(|e| ApiError::internal(e.to_string()))?;
    value["default_address"] = json!(people::default_address(person, lookups));
    value["markers"] = json!(people::page_markers(collection, person, language)?);
    // Each wallet gives its members, for the menu of the default address.
    for (wallet, json_wallet) in person.wallets.iter().zip(
        value["wallets"]
            .as_array_mut()
            .map(|a| a.iter_mut())
            .into_iter()
            .flatten(),
    ) {
        json_wallet["members"] = json!(people::wallet_members(wallet, lookups));
    }
    let feeds: HashSet<_> = uses
        .pays
        .iter()
        .chain(&uses.credited)
        .map(|f| f.0)
        .collect();
    value["feeds"] = json!(feeds.len());
    if counts_only {
        value["pays"] = json!(uses.pays.len());
        value["credited"] = json!(uses.credited.len());
    } else {
        value["pays"] = json!(uses.pays);
        value["credited"] = json!(uses.credited);
        value["places"] = json!(uses.places);
        value["person_feed"] = json!(person_feed::section(collection, person.id, language)?);
        // ADR 0294 items 10 to 12: give the role-list pairs of the person's credits.
        value["credit_roles"] = json!(people::credit_roles(collection, person)?);
        // ADR 0140 item 3: where each credit name is in the feeds.
        value["credit_name_uses"] = json!(people::credit_name_uses(collection, person)?);
        value["key_uses"] = json!(people::key_uses(collection, person)?);
        value["credits_with_no_key"] = json!(
            uses.places
                .iter()
                .flat_map(|feed| &feed.places)
                .map(|place| place.no_key)
                .sum::<usize>()
        );
        // ADR 0132 item 4: the links with a credit of the person.
        value["linked_credits"] = json!(people::linked_credits(collection, person)?);
        // ADR 0203 item 63: the number of feeds that need a correction.
        value["needs_correction"] =
            json!(people::check(collection, person, lookups)?.needs_correction());
    }
    Ok(value)
}

fn created(id: i64) -> (StatusCode, Json<Value>) {
    (StatusCode::CREATED, Json(json!({ "id": id })))
}

/// Each person, with the counts of the feeds that use the person.
pub(crate) async fn list_people(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
) -> ApiResult {
    blocking(shared, move |w| {
        let lookups = lookups(&w.collection)?;
        let mut list = Vec::new();
        for person in people::people(&w.collection)? {
            list.push(person_json(w, &person, &lookups, true, language)?);
        }
        Ok(Json(Value::Array(list)))
    })
    .await
}

/// The body of `POST /people`: the fields of the person and its first links.
#[derive(Deserialize)]
pub(crate) struct NewPerson {
    #[serde(flatten)]
    fields: PersonFields,
    #[serde(default)]
    links: PersonSave,
}

/// Add a person with its first links. A refused link adds no person.
pub(crate) async fn add_person(
    State(shared): State<Shared>,
    Json(body): Json<NewPerson>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        look_up_addresses(w, &body.links)?;
        let id = people::add_person_with(&w.collection, &body.fields, &body.links)
            .map_err(person_error)?;
        Ok(created(id.0))
    })
    .await
}

/// One person with each link and the feeds that use the person.
pub(crate) async fn get_person(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let person = people::person(&w.collection, PersonId(id))?;
        let lookups = lookups(&w.collection)?;
        Ok(Json(person_json(w, &person, &lookups, false, language)?))
    })
    .await
}

pub(crate) async fn person_feed_credits(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let collection = &w.collection;
        let person = people::person(collection, PersonId(id))?;
        let (offers, states) = person_feed::credits(collection, &person, language)?;
        let uses = people::uses(collection, &person, &lookups(collection)?)?;
        let mut credit_links = json!(uses.places);
        let mut by_feed = HashMap::<_, Vec<_>>::new();
        for state in states {
            by_feed.entry(state.feed_id).or_default().push(state);
        }
        for (index, feed) in uses.places.iter().enumerate() {
            let Some(states) = by_feed.get(&feed.feed_id) else {
                continue;
            };
            for (place_index, place) in feed.places.iter().enumerate() {
                let mut seen = Vec::new();
                let links: Vec<_> = states
                    .iter()
                    .filter(|link| same_credit_place(&link.place, &place.place))
                    .filter(|link| {
                        let key = (link.state.state, link.source.as_deref());
                        let new = !seen.contains(&key);
                        if new {
                            seen.push(key);
                        }
                        new
                    })
                    .map(|link| json!({ "state": link.state, "source": link.source }))
                    .collect();
                credit_links[index]["places"][place_index]["credit_links"] = json!(links);
            }
        }
        Ok(Json(
            json!({ "new_credits": offers.rows, "new_credit_count": offers.count, "credit_links": credit_links }),
        ))
    })
    .await
}

fn same_credit_place(a: &CreditPlace, b: &CreditPlace) -> bool {
    match (a, b) {
        (
            CreditPlace::Item {
                guid: first,
                title: first_title,
                number: first_number,
            },
            CreditPlace::Item {
                guid: second,
                title: second_title,
                number: second_number,
            },
        ) => {
            if first.trim().is_empty() && second.trim().is_empty() {
                first_title == second_title && first_number == second_number
            } else {
                first == second
            }
        }
        _ => a == b,
    }
}

pub(crate) async fn person_feed_sheet(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let person = people::person(&w.collection, PersonId(id))?;
        let sheet = person_feed::sheet_values(&w.collection, &person, language)?;
        let mut value = json!(sheet);
        value["confirmation"] = json!(person_feed::confirmation_text(&person.name, language));
        Ok(Json(value))
    })
    .await
}

pub(crate) async fn person_feed_write_list(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<MakePersonFeed>,
) -> ApiResult {
    blocking(shared, move |w| {
        let person = people::person(&w.collection, PersonId(id))?;
        let row = w.collection.connector(body.host)?;
        let connector = new_feed_connector(w, &row)?;
        let list =
            person_feed::write_list(&w.collection, &person, &body, connector.as_ref(), language)
                .map_err(person_operation_error)?;
        Ok(Json(json!(list)))
    })
    .await
}

pub(crate) async fn make_person_feed(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<MakePersonFeed>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        people::person(&w.collection, PersonId(id))?;
        let row = w.collection.connector(body.host)?;
        let connector = new_feed_connector(w, &row)?;
        let set = person_feed::make_person_feed(
            &w.collection,
            &mut |id| ensure_draft(w, id).map_err(|error| error.coded()),
            PersonId(id),
            &body,
            connector.as_ref(),
            language,
        )
        .map_err(person_operation_error)?;
        Ok((
            StatusCode::CREATED,
            Json(change_set_json(w, &set, language)),
        ))
    })
    .await
}

/// The time limit of the complete search of Music Index for person feeds.
const KNOWN_FEED_LIMIT: Duration = Duration::from_secs(8);

/// The person feeds that Music Index has for the keys and the websites of a
/// person (ADR 0335 item 20). The answer is `{ "feeds": [...] }`. The requests
/// to Music Index run with no lock of the workspace. After
/// `KNOWN_FEED_LIMIT`, the route gives an error, and the search starts no
/// further request.
pub(crate) async fn known_person_feeds(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let (search, index) = blocking(shared, move |w| {
        let person = people::person(&w.collection, PersonId(id))?;
        let search =
            KnownFeedSearch::new(&w.collection, &person).map_err(person_operation_error)?;
        Ok((search, w.index.clone()))
    })
    .await?;
    let deadline = Instant::now() + KNOWN_FEED_LIMIT;
    let search = blocking_unlocked(move || Ok(search.read(&index, deadline, language)?));
    let feeds = tokio::time::timeout(KNOWN_FEED_LIMIT, search)
        .await
        .unwrap_or(Ok(None))?
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::GATEWAY_TIMEOUT,
                "index_timeout",
                text::message("error-index-timeout", &[]),
            )
        })?;
    Ok(Json(json!({ "feeds": feeds })))
}

/// The person feed that the user selected from Music Index.
#[derive(Deserialize)]
pub(crate) struct LinkKnownPersonFeed {
    guid: String,
}

/// Link the credits of a person to a person feed outside the collection (ADR
/// 0335 item 20). The core finds the address of the feed and reads its hosted
/// file.
pub(crate) async fn link_known_person_feed(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Path(id): Path<i64>,
    Json(body): Json<LinkKnownPersonFeed>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let (index, web) = blocking(Arc::clone(&shared), move |w| {
        people::person(&w.collection, PersonId(id))?;
        Ok((w.index.clone(), w.web.clone()))
    })
    .await?;
    let link = blocking_unlocked(move || {
        person_feed::known_person_feed(&index, &web, &body.guid).map_err(person_operation_error)
    })
    .await?;
    blocking(shared, move |w| {
        let set = person_feed::link_person_feed(
            &w.collection,
            &mut |id| ensure_draft(w, id).map_err(|error| error.coded()),
            PersonId(id),
            link,
        )
        .map_err(person_operation_error)?;
        Ok((
            StatusCode::CREATED,
            Json(change_set_json(w, &set, language)),
        ))
    })
    .await
}

pub(crate) async fn add_person_feed_credit(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Path((id, release)): Path<(i64, i64)>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        people::person(&w.collection, PersonId(id))?;
        let set = person_feed::add_to_person_feed(
            &w.collection,
            &mut |id| ensure_draft(w, id).map_err(|error| error.coded()),
            PersonId(id),
            FeedId(release),
        )
        .map_err(person_operation_error)?;
        Ok((
            StatusCode::CREATED,
            Json(change_set_json(w, &set, language)),
        ))
    })
    .await
}

pub(crate) async fn decline_person_feed_credit(
    State(shared): State<Shared>,
    Path((id, release)): Path<(i64, i64)>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        people::person(&w.collection, PersonId(id))?;
        person_feed::decline_credit(&w.collection, PersonId(id), FeedId(release))
            .map_err(person_operation_error)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// The suggestions of the read-only pages of a person (ADR 0159 items 7 to
/// 10). The answer is `{ "pages": [...] }`. The reads of the person run under
/// the workspace. The requests to Music Index run with no lock of the
/// workspace. A page whose request fails has no entry, and the answer is
/// still 200.
pub(crate) async fn page_suggestions(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let (person, known, index) = blocking(shared, move |w| {
        let person = people::person(&w.collection, PersonId(id))?;
        Ok((person, lookups(&w.collection)?, w.index.clone()))
    })
    .await?;
    blocking_unlocked(move || {
        let mut pages = Vec::new();
        for page in &person.pages {
            // ADR 0159 item 10: no answer gives no entry and no error.
            if let Ok(values) = index.publisher_values(&page.feed_guid) {
                pages.push(people::page_suggestions(
                    &person,
                    page,
                    values.as_ref(),
                    &known,
                ));
            }
        }
        Ok(Json(json!({ "pages": pages })))
    })
    .await
}

/// The changes of each person from its linked pages (ADR 0170 item 5). The
/// route reads the linked pages only when the user selects **Update from
/// Linked Pages**. It saves nothing.
pub(crate) async fn linked_page_changes(State(shared): State<Shared>) -> ApiResult {
    let (people_rows, known, index) = blocking(shared, move |w| {
        let people_rows = people::people(&w.collection)?;
        let known = lookups(&w.collection)?;
        Ok((people_rows, known, w.index.clone()))
    })
    .await?;
    blocking_unlocked(move || {
        let mut suggestions_by_person = HashMap::new();
        for person in &people_rows {
            let pages: Vec<_> = person
                .pages
                .iter()
                .filter_map(|page| {
                    index.publisher_values(&page.feed_guid).ok().map(|values| {
                        people::page_suggestions(person, page, values.as_ref(), &known)
                    })
                })
                .collect();
            suggestions_by_person.insert(person.id, pages);
        }
        let changes = people::page_suggestion_changes_batch(&people_rows, &suggestions_by_person);
        Ok(Json(json!({ "people": changes })))
    })
    .await
}

/// The body of `POST /people/linked-page-changes`: the changes of the
/// people that the user selected in the review sheet.
#[derive(Deserialize)]
pub(crate) struct LinkedPageSave {
    people: Vec<people::PageSuggestionChanges>,
}

/// Save the changes of the selected people (ADR 0170 item 6). The save
/// changes no feed.
pub(crate) async fn save_linked_page_changes(
    State(shared): State<Shared>,
    Json(body): Json<LinkedPageSave>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        let addresses: Vec<String> = body
            .people
            .iter()
            .flat_map(|change| &change.wallets)
            .filter(|wallet| wallet.recipient_type == "lnaddress")
            .map(|wallet| wallet.key.address.clone())
            .collect();
        if let Some(scheme) = w.keysend_scheme
            && !addresses.is_empty()
        {
            keysend::refresh(&w.collection, &w.web, scheme, &addresses, now_seconds())?;
        }
        people::save_page_suggestion_changes(&w.collection, &body.people).map_err(person_error)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// The check of the feeds of one person (ADR 0203 items 64, 65, 66, 63 and 70). The route
/// reads the collection and makes no request.
pub(crate) async fn check_person(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let person = people::person(&w.collection, PersonId(id))?;
        let lookups = lookups(&w.collection)?;
        let check = people::check(&w.collection, &person, &lookups)?;
        Ok(Json(json!(check)))
    })
    .await
}

/// The body of `POST /people/review-findings`.
#[derive(Deserialize)]
pub(crate) struct ReviewFeeds {
    feed_ids: Vec<i64>,
}

/// The People findings for the feeds of a review (ADR 0245 items 10 and 11).
/// The answer is `{"people": [{person_id, name, feeds: [{feed_id, state,
/// findings}]}]}`. The route reads the collection and makes no request.
pub(crate) async fn review_findings(
    State(shared): State<Shared>,
    Json(body): Json<ReviewFeeds>,
) -> ApiResult {
    blocking(shared, move |w| {
        let feeds: Vec<FeedId> = body.feed_ids.iter().map(|&id| FeedId(id)).collect();
        let found = people::review_findings(&w.collection, &feeds, &lookups(&w.collection)?)?;
        Ok(Json(json!({ "people": found })))
    })
    .await
}

/// The feeds of a proposal request (ADR 0280 item 4).
#[derive(Deserialize)]
pub(crate) struct ProposalFeeds {
    feed_ids: Vec<i64>,
}

/// `POST /api/v1/people/proposals`: the People values for the drafts of the
/// feeds. It changes no draft and needs no vault (ADR 0280 items 1 and 11).
pub(crate) async fn proposals(
    State(shared): State<Shared>,
    Json(body): Json<ProposalFeeds>,
) -> ApiResult {
    blocking(shared, move |w| {
        let feeds = body.feed_ids.into_iter().map(FeedId).collect::<Vec<_>>();
        let people = change_set::proposals(&w.collection, &feeds)?;
        Ok(Json(json!({ "people": people })))
    })
    .await
}

/// `POST /api/v1/people/{id}/proposals/use`: put each proposal of one person
/// into the drafts of the feeds. It needs no vault (ADR 0280 items 4 and 6).
pub(crate) async fn use_proposals(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ProposalFeeds>,
) -> ApiResult {
    blocking(shared, move |w| {
        let feeds = body.feed_ids.into_iter().map(FeedId).collect::<Vec<_>>();
        let changed = change_set::use_proposals(&w.collection, PersonId(id), &feeds)?;
        Ok(Json(json!({ "feeds": changed })))
    })
    .await
}

/// The role list of a credit (ADR 0112 item 3). It needs no open vault.
/// `name` is the value for the feed, and `shown` is the name for the reader
/// (musicindex ADR 0162 R-LANG-10 item 7).
pub(crate) async fn list_roles(RequestLanguage(language): RequestLanguage) -> Json<Value> {
    let groups: Vec<Value> = studio_core::roles::groups()
        .iter()
        .map(|group| {
            let roles: Vec<Value> = group
                .roles
                .iter()
                .map(|role| json!({ "name": role.name, "shown": role.shown_name(language) }))
                .collect();
            json!({ "name": group.name, "shown": group.shown_name(language), "roles": roles })
        })
        .collect();
    Json(json!({ "groups": groups }))
}

/// The role and the group of a credit, as the feed gives them.
#[derive(Deserialize)]
pub(crate) struct CreditText {
    #[serde(default)]
    role: String,
    #[serde(default)]
    group: String,
}

#[derive(Deserialize)]
pub(crate) struct CreditTexts {
    credits: Vec<CreditText>,
}

/// What the role list has for each credit, in the sequence of the request.
/// The UI makes no comparison of its own (musicindex ADR 0162 R-LANG-10
/// item 4, ADR 0378 item 17).
pub(crate) async fn find_roles(Json(body): Json<CreditTexts>) -> Json<Value> {
    let found: Vec<studio_core::roles::Found> = body
        .credits
        .iter()
        .map(|credit| studio_core::roles::find(&credit.role, &credit.group))
        .collect();
    Json(json!({ "found": found }))
}

pub(crate) async fn change_person(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(fields): Json<PersonFields>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        people::change_person(&w.collection, PersonId(id), &fields).map_err(person_error)?;
        people::clear_delete_undo(&w.collection)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// Store the keysend lookup of each Lightning address of `save`, as
/// `add_profile_address` does. The core then finds the person of its node,
/// and the wallet joins the address and the node (ADR 0207, ADR 0117 item 7).
fn look_up_addresses(w: &Workspace, save: &PersonSave) -> Result<(), ApiError> {
    let addresses: Vec<String> = save
        .wallets
        .iter()
        .filter(|wallet| wallet.recipient_type == "lnaddress" || wallet.key.address.contains('@'))
        .map(|wallet| wallet.key.address.clone())
        .collect();
    if let Some(scheme) = w.keysend_scheme
        && !addresses.is_empty()
    {
        keysend::refresh(&w.collection, &w.web, scheme, &addresses, now_seconds())?;
    }
    Ok(())
}

/// The body of `POST /people/{id}/save`: the pending changes of the page
/// (ADR 0116). The core applies them in one transaction.
pub(crate) async fn save_person(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(save): Json<PersonSave>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        look_up_addresses(w, &save)?;
        people::save_person(&w.collection, PersonId(id), &save).map_err(person_error)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

pub(crate) async fn remove_person(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        people::remove_person(&w.collection, PersonId(id))?;
        Ok(Json(json!({ "undoable": true })))
    })
    .await
}

/// The body of `PUT /people/{id}/default-address`: a recipient key or
/// `null`.
pub(crate) async fn set_default_address(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(key): Json<Option<RecipientKey>>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        people::set_default_address(&w.collection, PersonId(id), key.as_ref())
            .map_err(person_error)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

#[derive(Deserialize)]
struct WalletBody {
    #[serde(flatten)]
    key: RecipientKey,
    #[serde(default)]
    recipient_type: String,
}

#[derive(Deserialize)]
struct KeyBody {
    npub: String,
}

#[derive(Deserialize)]
struct CreditNameBody {
    #[serde(default)]
    name: String,
    /// The form sends `null` for a credit name with no key.
    #[serde(default)]
    npub: Option<String>,
}

#[derive(Deserialize)]
struct SupportLinkBody {
    #[serde(default)]
    label: String,
    url: String,
}

#[derive(Deserialize)]
struct MemberBody {
    feed_id: FeedId,
}

fn unknown_kind(kind: &str) -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        "not_found",
        format!("a person has no links of the kind {kind}"),
    )
}

fn bad_body(error: &serde_json::Error) -> ApiError {
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid_person",
        error.to_string(),
    )
}

/// Add a link to a person. `kind` is `wallets`, `keys`, `credit-names`,
/// `support-links` or `members`. The result is the ID of the link, and for
/// a member it is the feed ID.
pub(crate) async fn add_link(
    State(shared): State<Shared>,
    Path((id, kind)): Path<(i64, String)>,
    Json(body): Json<Value>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let id = PersonId(id);
        let c = &w.collection;
        let link = match kind.as_str() {
            "wallets" => {
                let body: WalletBody = serde_json::from_value(body).map_err(|e| bad_body(&e))?;
                people::add_wallet(c, id, &body.key, &body.recipient_type, LinkEvidence::User)
            }
            "keys" => {
                let body: KeyBody = serde_json::from_value(body).map_err(|e| bad_body(&e))?;
                people::add_key(c, id, &body.npub)
            }
            "credit-names" => {
                let body: CreditNameBody =
                    serde_json::from_value(body).map_err(|e| bad_body(&e))?;
                people::add_credit_name(c, id, &body.name, body.npub.as_deref().unwrap_or_default())
            }
            "support-links" => {
                let body: SupportLinkBody =
                    serde_json::from_value(body).map_err(|e| bad_body(&e))?;
                people::add_support_link(c, id, &body.label, &body.url)
            }
            "members" => {
                let body: MemberBody = serde_json::from_value(body).map_err(|e| bad_body(&e))?;
                people::add_member(c, id, body.feed_id).map(|()| body.feed_id.0)
            }
            other => return Err(unknown_kind(other)),
        };
        Ok(created(link.map_err(person_error)?))
    })
    .await
}

/// Change a link of a person. Only a wallet can change (ADR 0141 item 6).
pub(crate) async fn change_link(
    State(shared): State<Shared>,
    Path((id, kind, link_id)): Path<(i64, String, i64)>,
    Json(body): Json<Value>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = PersonId(id);
        let c = &w.collection;
        let new_id = match kind.as_str() {
            "wallets" => {
                let body: WalletBody = serde_json::from_value(body).map_err(|e| bad_body(&e))?;
                people::change_wallet(c, id, link_id, &body.key, &body.recipient_type)
            }
            "credit-names" => {
                let body: CreditNameBody =
                    serde_json::from_value(body).map_err(|e| bad_body(&e))?;
                people::change_credit_name(
                    c,
                    id,
                    link_id,
                    &body.name,
                    body.npub.as_deref().unwrap_or_default(),
                )
                .map(|()| link_id)
            }
            "support-links" => {
                let body: SupportLinkBody =
                    serde_json::from_value(body).map_err(|e| bad_body(&e))?;
                people::change_support_link(c, id, link_id, &body.label, &body.url)
                    .map(|()| link_id)
            }
            _ => return Err(unknown_kind(&kind)),
        }
        .map_err(person_error)?;
        Ok(Json(json!({ "id": new_id })))
    })
    .await
}

/// Remove a link of a person. For `members`, `link_id` is the feed ID.
pub(crate) async fn remove_link(
    State(shared): State<Shared>,
    Path((id, kind, link_id)): Path<(i64, String, i64)>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        let id = PersonId(id);
        let c = &w.collection;
        match kind.as_str() {
            "wallets" => people::remove_wallet(c, id, link_id),
            "keys" => people::remove_key(c, id, link_id),
            "credit-names" => people::remove_credit_name(c, id, link_id),
            "support-links" => people::remove_support_link(c, id, link_id),
            "members" => people::remove_member(c, id, FeedId(link_id)),
            other => return Err(unknown_kind(other)),
        }?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// Each suggestion of a person from the feeds (ADR 0203 items 13 to 21).
pub(crate) async fn list_suggestions(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        let lookups = lookups(&w.collection)?;
        let list = people::suggestions(&w.collection, &lookups)?;
        Ok(Json(json!(list)))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct PersonNameQuery {
    name: String,
}

/// Find the person that matches a payee name (ADR 0272 item 9).
pub(crate) async fn person_for_name(
    State(shared): State<Shared>,
    Query(query): Query<PersonNameQuery>,
) -> ApiResult {
    blocking(shared, move |w| {
        let person_id = people::person_for_name(&w.collection, &query.name)?;
        Ok(Json(json!({ "person_id": person_id.map(|id| id.0) })))
    })
    .await
}

/// The suggestions that the user hid (ADR 0203 item 37).
pub(crate) async fn hidden_suggestions(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        let lookups = lookups(&w.collection)?;
        let list = people::hidden_suggestions(&w.collection, &lookups)?;
        Ok(Json(json!(list)))
    })
    .await
}

/// Make a person from the items that the user selected.
pub(crate) async fn make_person(
    State(shared): State<Shared>,
    Json(request): Json<MakePerson>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let lookups = lookups(&w.collection)?;
        let id = people::make_person(&w.collection, &request, &lookups).map_err(person_error)?;
        Ok(created(id.0))
    })
    .await
}

/// Add the items that the user selected to a person (ADR 0203 item 30).
/// The answer is `{ "added": N }`.
pub(crate) async fn add_items(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(items): Json<PersonItems>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let lookups = lookups(&w.collection)?;
        let added = people::add_to_person(&w.collection, PersonId(id), &items, &lookups)
            .map_err(person_error)?;
        Ok((StatusCode::CREATED, Json(json!(added))))
    })
    .await
}

/// The items of the feeds that match a person (ADR 0203 items 53 to 55).
/// The answer is `{ "items": [...] }`.
pub(crate) async fn more_items(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let person = people::person(&w.collection, PersonId(id))?;
        let lookups = lookups(&w.collection)?;
        let items = people::more_items(&w.collection, &person, &lookups)?;
        Ok(Json(json!({ "items": items })))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct MergeBody {
    other: i64,
}

/// Merge the person `other` into the person of the path (ADR 0203 item 50
/// to 16).
pub(crate) async fn merge_person(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<MergeBody>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        people::merge_people(&w.collection, PersonId(id), PersonId(body.other))
            .map_err(person_error)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// Undo the last merge of the person in the path.
pub(crate) async fn undo_merge_person(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        people::undo_merge(&w.collection, PersonId(id)).map_err(person_error)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct DismissBody {
    identity: String,
    #[serde(default)]
    items: Vec<String>,
}

/// Keep the dismissal of a suggestion.
pub(crate) async fn dismiss_suggestion(
    State(shared): State<Shared>,
    Json(body): Json<DismissBody>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        people::dismiss(&w.collection, &body.identity, &body.items).map_err(person_error)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// The body of "Show Again".
#[derive(Deserialize)]
pub(crate) struct ShowAgainBody {
    identity: String,
}

/// Remove the dismissal of a suggestion (ADR 0203 item 21).
pub(crate) async fn show_suggestion(
    State(shared): State<Shared>,
    Json(body): Json<ShowAgainBody>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        people::show_again(&w.collection, &body.identity).map_err(person_error)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// The Lightning addresses in the profiles of the Nostr keys of a person
/// (ADR 0203 items 23 to 25). The answer is `{ "suggestions": [...] }`. A
/// shell with no keysend scheme gives no suggestion. The requests run
/// with no lock of the workspace.
pub(crate) async fn list_profile_addresses(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let facts = blocking(shared, move |w| {
        let person = people::person(&w.collection, PersonId(id))?;
        let Some(scheme) = w.keysend_scheme else {
            return Ok(None);
        };
        Ok(Some((
            w.web.clone(),
            w.net_policy.clone(),
            w.lookup_relays.clone(),
            scheme,
            person,
            lookups(&w.collection)?,
            people::dismissed_profile_addresses(&w.collection, PersonId(id))?,
        )))
    })
    .await?;
    let Some((web, policy, relays, scheme, person, lookups, dismissed)) = facts else {
        return Ok(Json(json!({ "suggestions": [] })));
    };
    blocking_unlocked(move || {
        let list = people::profile_addresses(
            &web,
            &policy,
            &relays,
            scheme,
            profiles::SOURCE_LIMIT,
            &person,
            &lookups,
            &dismissed,
        );
        Ok(Json(json!({ "suggestions": list })))
    })
    .await
}

/// The suggestions for the picture and the information address of a person
/// (ADR 0113). The answer is `{ "img": [...], "href": [...] }`. The reads of
/// the person and of the feeds, and the join, run under the workspace. The
/// requests to the relays run with no lock of the workspace. A shell with no
/// lookup relay gives no `profile` source.
pub(crate) async fn detail_suggestions(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let (person, feeds, relays, policy) = blocking(shared.clone(), move |w| {
        let person = people::person(&w.collection, PersonId(id))?;
        let mut feeds = Vec::new();
        for feed_id in &person.members {
            let feed = files_feed(w, *feed_id).ok().flatten();
            feeds.push(MemberFeed {
                id: *feed_id,
                image: feed.as_ref().and_then(|f| f.image.clone()),
                link: feed.as_ref().and_then(|f| f.link.clone()),
            });
        }
        Ok((person, feeds, w.lookup_relays.clone(), w.net_policy.clone()))
    })
    .await?;
    let npubs: Vec<String> = person.keys.iter().map(|k| k.npub.clone()).collect();
    let found = blocking_unlocked(move || {
        Ok(profiles::profile_details_by_key(
            &relays,
            &policy,
            profiles::SOURCE_LIMIT,
            &npubs,
        ))
    })
    .await?;
    blocking(shared, move |w| {
        let list = people::detail_suggestions(&w.collection, &person, &feeds, &found)?;
        Ok(Json(json!(list)))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct ProfileAddressBody {
    address: String,
}

/// Add the Lightning address of a profile to a wallet of a person. The
/// core stores the lookup of the address.
pub(crate) async fn add_profile_address(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ProfileAddressBody>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let Some(scheme) = w.keysend_scheme else {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_person",
                text::message("error-no-keysend-lookup", &[]),
            ));
        };
        let link =
            people::add_profile_address(&w.collection, &w.web, scheme, PersonId(id), &body.address)
                .map_err(person_error)?;
        Ok(created(link))
    })
    .await
}

/// The query of the musicindex search of a person.
#[derive(Deserialize)]
pub(crate) struct MusicIndexQuery {
    #[serde(default)]
    q: String,
    /// True for a start text that the person did not edit (ADR 0151 item 3).
    #[serde(default)]
    plain: bool,
}

/// Search the artist and label feeds of musicindex for a name, in three
/// levels (ADR 0117 items 3 and 4). The answer has the `rows`, a `note`, and
/// `searched`, which is true when a request ran (ADR 0151 item 9). The request
/// runs with no lock of the workspace.
pub(crate) async fn search_musicindex(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Query(query): Query<MusicIndexQuery>,
) -> ApiResult {
    let index = blocking(shared, move |w| {
        people::person(&w.collection, PersonId(id)).map_err(person_error)?;
        Ok(w.index.clone())
    })
    .await?;
    let request = match search_request(plan_publisher_search(&query.q, query.plain, language))? {
        Ok(request) => request,
        Err(note) => {
            return Ok(Json(json!({ "rows": [], "note": note, "searched": false })));
        }
    };
    blocking_unlocked(move || {
        let rows = lookup::search(&index, &request, language)?;
        Ok(Json(
            json!({ "rows": rows, "note": null, "searched": true }),
        ))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct IndexValuesQuery {
    /// True when the sheet also lists the credits of the feed and its tracks.
    #[serde(default)]
    credits: bool,
}

/// The one search of the sheets that add a value (ADR 0145 item 3): the artist
/// and label feeds in `rows`, and the other feeds in `feeds`. `searched` is
/// true when a request ran (ADR 0168 item 3). The requests run with no lock of
/// the workspace.
pub(crate) async fn search_index(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Query(query): Query<MusicIndexQuery>,
) -> ApiResult {
    let request = match search_request(plan_search(&query.q, query.plain, language))? {
        Ok(request) => request,
        Err(note) => {
            return Ok(Json(
                json!({ "rows": [], "feeds": [], "note": note, "searched": false }),
            ));
        }
    };
    let (index, marks) = blocking(shared.clone(), move |w| {
        Ok((w.index.clone(), feed_marks(&w.collection)?))
    })
    .await?;
    let feeds = blocking_unlocked(move || {
        let rows = lookup::search(&index, &request, language)?;
        let feeds = index.search(&request)?;
        Ok((rows, feeds))
    })
    .await?;
    let (rows, feeds) = feeds;
    let rows = mark_lookup_rows(&marks, rows)?;
    let marked = mark_feed_hits(&marks, feeds)?;
    Ok(Json(
        json!({ "rows": rows, "feeds": marked, "note": null, "searched": true }),
    ))
}

/// Add collection and connected-host marks to publisher search rows.
fn mark_lookup_rows(
    marks: &FeedMarks,
    rows: Vec<studio_core::lookup::LookupRow>,
) -> Result<Vec<Value>, ApiError> {
    rows.into_iter()
        .map(|row| {
            let matched = marks.feeds.iter().find(|feed| {
                feed.guid
                    .as_deref()
                    .is_some_and(|guid| guid.eq_ignore_ascii_case(&row.feed_guid))
            });
            let feed_url = row.feed_url.clone();
            let mut value =
                serde_json::to_value(row).map_err(|error| ApiError::internal(error.to_string()))?;
            // Music Index gives no address for some rows. Then use the
            // addresses of the matched feed.
            let at_host = |address: &str| {
                studio_core::outside::host_for_address(&marks.connectors, address).is_some()
            };
            value["yours"] = json!(feed_url.as_deref().map_or_else(
                || matched.is_some_and(|feed| feed.addresses.iter().any(|a| at_host(a))),
                at_host,
            ));
            value["in_studio_id"] = matched.map_or(Value::Null, |feed| json!(feed.id));
            if let Some(feed) = matched {
                value["writable"] = json!(feed.writable);
            }
            Ok(value)
        })
        .collect()
}

#[derive(Debug, Clone)]
struct FeedMark {
    id: i64,
    writable: bool,
    addresses: Vec<String>,
    guid: Option<String>,
    /// The kind that the user keeps for a release. It wins over the kind of
    /// Music Index (musicindex ADR 0080 R-WORD-1).
    kept_kind: Option<&'static str>,
}

#[derive(Debug, Clone)]
struct FeedMarks {
    connectors: Vec<studio_core::collection::ConnectorRow>,
    feeds: Vec<FeedMark>,
}

fn feed_marks(collection: &Collection) -> Result<FeedMarks, ApiError> {
    let connectors = collection.connectors()?;
    let feeds = collection
        .feeds()?
        .into_iter()
        .map(|row| {
            let bytes = if let Some(draft) = collection.draft(row.id)? {
                Some(draft.draft_xml)
            } else {
                collection.recorded_snapshot_xml(&row)?
            };
            // A collection feed can have no draft or snapshot (ADR 0350 item 11).
            let has_copy = bytes.is_some();
            let feed = bytes
                .and_then(|bytes| Document::parse_bytes(&bytes).ok())
                .and_then(|doc| Feed::read(&doc).ok());
            let medium = crate::routes::medium_shown(&row, feed.as_ref());
            let kept_kind = crate::routes::row_kind_shown(&row, medium, None);
            let mut addresses = Vec::new();
            if let Some(address) = studio_core::outside::address_of(&row) {
                addresses.push(address);
            }
            addresses.extend(
                row.address_differences
                    .into_iter()
                    .map(|address| address.url),
            );
            let guid = if has_copy {
                feed.and_then(|feed| feed.podcast_guid)
            } else {
                row.podcast_guid
            };
            Ok(FeedMark {
                id: row.id.0,
                writable: row.connector_id.is_some(),
                addresses,
                guid,
                kept_kind,
            })
        })
        .collect::<Result<Vec<_>, ApiError>>()?;
    Ok(FeedMarks { connectors, feeds })
}

#[cfg(test)]
#[test]
fn f230_5b_feed_marks_use_the_snapshot_of_the_recorded_version() {
    use studio_core::connector::Version;

    let mut collection = Collection::open_in_memory().unwrap();
    let current = Version::new("current");
    let recovery = Version::new("recovery");
    let xml = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><podcast:guid>row-guid</podcast:guid></channel></rss>"#;
    let model = Feed::read(&Document::parse(xml).unwrap()).unwrap();
    for with_current in [true, false] {
        let id = collection.add_feed(None, None).unwrap();
        collection.record_state(id, &model, &current).unwrap();
        if with_current {
            let snapshot = xml.replace("row-guid", "snapshot-guid");
            collection
                .add_snapshot(id, &current, snapshot.as_bytes())
                .unwrap();
        }
        let local = xml.replace("row-guid", "local-guid");
        collection
            .add_snapshot(id, &recovery, local.as_bytes())
            .unwrap();
        let marks = feed_marks(&collection).unwrap();
        let mark = marks.feeds.iter().find(|mark| mark.id == id.0).unwrap();
        let expected = if with_current {
            "snapshot-guid"
        } else {
            "row-guid"
        };
        assert_eq!(
            mark.guid.as_deref(),
            Some(expected),
            "ADR 0370 item 22. Use the GUID of the matching snapshot or feed row."
        );
    }
}

fn mark_feed_hits(
    marks: &FeedMarks,
    hits: Vec<studio_core::musicindex::SearchHit>,
) -> Result<Vec<Value>, ApiError> {
    hits.into_iter()
        .map(|hit| {
            // Two feeds of the collection can have one GUID. The feed at the
            // address of the result comes first.
            let at_address = marks.feeds.iter().find(|feed| {
                hit.feed_url.as_deref().is_some_and(|url| {
                    feed.addresses
                        .iter()
                        .any(|known| url.trim_end_matches('/') == known.trim_end_matches('/'))
                })
            });
            let matched = at_address.or_else(|| {
                marks.feeds.iter().find(|feed| {
                    feed.guid
                        .as_deref()
                        .is_some_and(|guid| guid.eq_ignore_ascii_case(&hit.feed_guid))
                })
            });
            let id = matched.map(|feed| feed.id);
            // One writable feed with this GUID is sufficient.
            let writable = matched.is_some_and(|feed| feed.writable)
                || marks.feeds.iter().any(|feed| {
                    feed.writable
                        && feed
                            .guid
                            .as_deref()
                            .is_some_and(|guid| guid.eq_ignore_ascii_case(&hit.feed_guid))
                });
            let yours = hit.feed_url.as_deref().is_some_and(|url| {
                studio_core::outside::host_for_address(&marks.connectors, url).is_some()
            });
            let mut value =
                serde_json::to_value(hit).map_err(|error| ApiError::internal(error.to_string()))?;
            value["yours"] = json!(yours);
            value["in_studio_id"] = id.map_or(Value::Null, |id| json!(id));
            if let Some(feed) = matched {
                value["writable"] = json!(writable);
                if let Some(kind) = feed.kept_kind {
                    value["kind_shown"] = json!(kind);
                }
            }
            Ok(value)
        })
        .collect()
}

pub(crate) async fn musicindex_releases(
    State(shared): State<Shared>,
    Path(guid): Path<String>,
) -> ApiResult {
    let (index, marks) = blocking(shared.clone(), move |w| {
        Ok((w.index.clone(), feed_marks(&w.collection)?))
    })
    .await?;
    let hits = blocking_unlocked(move || {
        index.feed_remote_items(&guid)?.ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "not_in_index",
                text::message("error-index-no-feed", &[("guid", TextValue::Text(&guid))]),
            )
        })
    })
    .await?;
    Ok(Json(json!({ "feeds": mark_feed_hits(&marks, hits)? })))
}

/// The query of the field list.
#[derive(Deserialize)]
pub(crate) struct FieldsQuery {
    #[serde(default)]
    q: String,
    /// The cursor in UTF-16 code units. A missing cursor is the text end.
    cursor: Option<usize>,
    /// `publisher` leaves out the fields that give no request for artist and
    /// label feeds.
    scope: Option<String>,
}

/// The rows of the field list for a text and a cursor (musicindex ADR 0118
/// R-QUERY-7). The core gives each edit range. The route sends no request.
pub(crate) async fn field_rows(
    RequestLanguage(language): RequestLanguage,
    Query(query): Query<FieldsQuery>,
) -> ApiResult {
    let cursor = query
        .cursor
        .unwrap_or_else(|| query.q.encode_utf16().count());
    let scope = match query.scope.as_deref() {
        None | Some("") => None,
        Some("publisher") => Some(IndexEntity::Publisher),
        Some(other) => {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "bad_scope",
                format!("The scope {other} is not known. Use publisher or leave it out."),
            ));
        }
    };
    Ok(Json(json!(field_list(&query.q, cursor, scope, language))))
}

/// The prefix for artist names, release titles or hosts.
#[derive(Deserialize)]
pub(crate) struct NamePrefixQuery {
    #[serde(default)]
    from: String,
}

/// The artist names that start with a typed text, for the name rows of the
/// field list, as `{ "names": [{ "name", "insert" }] }`. The request runs with
/// no lock of the workspace.
pub(crate) async fn artist_names(
    State(shared): State<Shared>,
    Query(query): Query<NamePrefixQuery>,
) -> ApiResult {
    index_names(shared, query, MusicIndex::artist_names).await
}

/// The release titles that start with the typed prefix.
pub(crate) async fn release_titles(
    State(shared): State<Shared>,
    Query(query): Query<NamePrefixQuery>,
) -> ApiResult {
    index_names(shared, query, MusicIndex::release_titles).await
}

/// The feed hosts that start with the typed prefix.
pub(crate) async fn hosts(
    State(shared): State<Shared>,
    Query(query): Query<NamePrefixQuery>,
) -> ApiResult {
    index_names(shared, query, MusicIndex::hosts).await
}

async fn index_names(
    shared: Shared,
    query: NamePrefixQuery,
    lookup: fn(&MusicIndex, &str) -> Result<Vec<String>, WebError>,
) -> ApiResult {
    let index = blocking(shared, move |w| Ok(w.index.clone())).await?;
    blocking_unlocked(move || {
        // Each name gives the text that puts it into the field.
        let names: Vec<Value> = lookup(&index, &query.from)?
            .into_iter()
            .map(|name| json!({ "insert": name_insert(&name), "name": name }))
            .collect();
        Ok(Json(json!({ "names": names })))
    })
    .await
}

/// The values of one feed of a search (ADR 0145 item 3). Gives 404 when
/// musicindex does not know the feed.
pub(crate) async fn index_values(
    State(shared): State<Shared>,
    Path(guid): Path<String>,
    Query(query): Query<IndexValuesQuery>,
) -> ApiResult {
    let (index, known) = blocking(shared, move |w| {
        Ok((w.index.clone(), lookups(&w.collection)?))
    })
    .await?;
    blocking_unlocked(move || {
        let values = index.publisher_values(&guid)?.ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "not_in_index",
                text::message("error-index-no-feed", &[("guid", TextValue::Text(&guid))]),
            )
        })?;
        let mut body = json!(values);
        crate::routes::name_providers(&mut body["routes"], &known);
        if query.credits {
            body["credits"] = json!(index.feed_credits(&guid)?);
        }
        Ok(Json(body))
    })
    .await
}

/// The values of one musicindex feed for a person, with the state of each
/// value (ADR 0117 items 5 and 6). The musicindex and keysend requests run
/// with no lock of the workspace. The collection is read again under the
/// lock, after the requests. Gives 404 when musicindex does not know the
/// feed.
pub(crate) async fn musicindex_values(
    State(shared): State<Shared>,
    Path((id, guid)): Path<(i64, String)>,
) -> ApiResult {
    let (index, web, scheme) = blocking(shared.clone(), move |w| {
        people::person(&w.collection, PersonId(id)).map_err(person_error)?;
        Ok((w.index.clone(), w.web.clone(), w.keysend_scheme))
    })
    .await?;
    let feed = blocking_unlocked(move || {
        let feed = lookup::fetch_values(&index, &web, scheme, &guid)?;
        feed.ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "not_in_index",
                text::message("error-index-no-feed", &[("guid", TextValue::Text(&guid))]),
            )
        })
    })
    .await?;
    blocking(shared, move |w| {
        let values =
            lookup::compose_values(&w.collection, PersonId(id), feed).map_err(person_error)?;
        Ok(Json(json!(values)))
    })
    .await
}

/// Dismiss the Lightning address of a profile for a person (ADR 0203 item
/// 18). The address does not come back as a suggestion for that person.
pub(crate) async fn dismiss_profile_address(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ProfileAddressBody>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        people::dismiss_profile_address(&w.collection, PersonId(id), &body.address)
            .map_err(person_error)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// The people as a JSON file (ADR 0203 items 34 and 35).
pub(crate) async fn export_people(State(shared): State<Shared>) -> Result<Response, ApiError> {
    let export = export_value(shared).await?;
    Ok((
        [(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"studio-people.json\"",
        )],
        Json(export),
    )
        .into_response())
}

/// The People export of the open collection (ADR 0203 items 34 and 35).
async fn export_value(shared: Shared) -> Result<people::PeopleExport, ApiError> {
    blocking(shared, |w| {
        let lookups = lookups(&w.collection)?;
        Ok(people::export(&w.collection, &lookups)?)
    })
    .await
}

/// The paths that save routes and the download handler wrote in this run.
/// **Show in Folder** accepts only these paths (ADR 0339 item 12).
#[derive(Debug, Clone, Default)]
pub struct SavedExports(std::sync::Arc<std::sync::Mutex<HashSet<std::path::PathBuf>>>);

impl SavedExports {
    /// Record a path after a completed desktop save.
    ///
    /// # Errors
    ///
    /// Gives an error when the path registry lock fails.
    pub fn record(&self, path: std::path::PathBuf) -> Result<(), String> {
        self.0
            .lock()
            .map_err(|error| error.to_string())?
            .insert(path);
        Ok(())
    }
}

/// `POST /people/export/save`: open the save sheet of the desktop app, then
/// write the People export to the selected path (ADR 0305 item 105). With no
/// path, the route writes nothing and gives `{ "path": null }`.
pub(crate) async fn save_export(
    Extension(shared): Extension<Shared>,
    Extension(choose_file): Extension<crate::FileSaver>,
    Extension(saved): Extension<SavedExports>,
) -> ApiResult {
    let bytes = serde_json::to_vec(&export_value(shared).await?)
        .map_err(|e| ApiError::internal(e.to_string()))?;
    let Some(path) = choose_file("studio-people.json".into()).await else {
        return Ok(Json(json!({ "path": null })));
    };
    // Write a temporary file, then rename it. A failed write thus leaves an
    // existing file at the selected path as it was.
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".studio-tmp");
    let temporary = std::path::PathBuf::from(temporary);
    let target = path.clone();
    tokio::task::spawn_blocking(move || {
        use std::io::Write as _;
        let written = std::fs::File::create(&temporary)
            .and_then(|mut file| file.write_all(&bytes).and_then(|()| file.sync_all()))
            .and_then(|()| std::fs::rename(&temporary, &target));
        if written.is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
        written
    })
    .await
    .map_err(|e| ApiError::internal(e.to_string()))?
    .map_err(|e| ApiError::internal(e.to_string()))?;
    saved
        .0
        .lock()
        .map_err(|e| ApiError::internal(e.to_string()))?
        .insert(path.clone());
    Ok(Json(
        json!({ "path": path, "name": path.file_name().map(|n| n.to_string_lossy()) }),
    ))
}

/// The body of `POST /show-in-folder`.
#[derive(Deserialize)]
pub(crate) struct ShowInFolder {
    path: std::path::PathBuf,
}

/// `POST /show-in-folder`: select a saved file in the file manager.
/// A path that Studio did not record gives 404 (ADR 0339 item 12).
pub(crate) async fn show_in_folder(
    Extension(reveal): Extension<crate::FolderReveal>,
    Extension(saved): Extension<SavedExports>,
    Json(body): Json<ShowInFolder>,
) -> ApiResult {
    if !saved
        .0
        .lock()
        .map_err(|e| ApiError::internal(e.to_string()))?
        .contains(&body.path)
    {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "The saved file was not found.",
        ));
    }
    tokio::task::spawn_blocking(move || reveal(body.path))
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .map_err(ApiError::internal)?;
    Ok(Json(json!({})))
}

/// The body of the two routes of a person change set.
#[derive(Deserialize)]
pub(crate) struct PersonChanges {
    operation: PersonOperation,
    feed_ids: Vec<i64>,
}

#[derive(Deserialize)]
pub(crate) struct PossibleCorrections {
    key: Option<String>,
    feed_ids: Vec<i64>,
}

/// Give the corrections and places that can change in the selected feeds.
pub(crate) async fn possible_corrections(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<PossibleCorrections>,
) -> ApiResult {
    blocking(shared, move |w| {
        let person = people::person(&w.collection, PersonId(id))?;
        let operation = PersonOperation::Correct {
            key: body.key.clone(),
            payment: false,
            picture: false,
            website: false,
            role: false,
            other_payees: false,
        };
        let selected_key = body.key.clone();
        let (wallet, _) = change_set::person_operation(
            &w.collection,
            PersonId(id),
            &operation,
            &lookups(&w.collection)?,
        )
        .map_err(|error| {
            if error.kind() == PipelineErrorKind::InvalidOperation {
                ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "invalid_person_operation",
                    error.message(),
                )
            } else {
                error.into()
            }
        })?;
        let mut seen = HashSet::new();
        let mut rows = Vec::new();
        for feed_id in body
            .feed_ids
            .into_iter()
            .map(FeedId)
            .filter(|feed| seen.insert(*feed))
        {
            let feed = w.collection.feed(feed_id)?;
            let changes = files_feed(w, feed_id)?
                .as_ref()
                .map(|feed_model| {
                    change_set::possible_corrections(
                        &person,
                        feed_model,
                        &wallet,
                        selected_key.as_deref(),
                    )
                })
                .unwrap_or_default();
            rows.push(json!({ "feed_id": feed.id.0, "changes": changes, "title": feed.title }));
        }
        Ok(Json(json!({ "feeds": rows })))
    })
    .await
}

fn person_operation_error(error: PipelineError) -> ApiError {
    if error.kind() == PipelineErrorKind::InvalidOperation {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_person_operation",
            error.message(),
        )
    } else {
        error.into()
    }
}

/// Check the body of a person change set, and make the snapshot of the
/// operation. An operation that is not valid gives 422
/// `invalid_person_operation` (ADR 0203 item 26).
fn person_snapshot(
    w: &Workspace,
    id: i64,
    body: &PersonChanges,
) -> Result<(Wallet, RecipientOperation, Vec<FeedId>), ApiError> {
    if body.feed_ids.is_empty() {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_change_set",
            "a change set needs at least one feed",
        ));
    }
    // A person that does not exist gives 404, not a refusal of the operation.
    people::person(&w.collection, PersonId(id))?;
    let (wallet, snapshot) = change_set::person_operation(
        &w.collection,
        PersonId(id),
        &body.operation,
        &lookups(&w.collection)?,
    )
    .map_err(person_operation_error)?;
    change_set::check_operation(&snapshot).map_err(person_operation_error)?;
    let feeds: Vec<FeedId> = body.feed_ids.iter().map(|&id| FeedId(id)).collect();
    for &feed in &feeds {
        w.collection.feed(feed)?;
    }
    Ok((wallet, snapshot, feeds))
}

/// Make the change set of a person operation. The route writes nothing to a
/// file host (ADR 0203 item 26).
pub(crate) async fn make_changes(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Path(id): Path<i64>,
    Json(body): Json<PersonChanges>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let (_, _, feeds) = person_snapshot(w, id, &body)?;
        let set = {
            let workspace: &Workspace = w;
            change_set::make_person_change_set(
                &workspace.collection,
                &mut |feed| ensure_draft(workspace, feed).map_err(|e| e.coded()),
                PersonId(id),
                &body.operation,
                &feeds,
            )?
        };
        Ok((
            StatusCode::CREATED,
            Json(change_set_json(w, &set, language)),
        ))
    })
    .await
}

/// Apply the operation `Correct` of a person to the drafts of the feeds
/// directly (ADR 0245 item 12). The body is the body of the change set
/// route. The route makes no change set. The answer is `{"feeds": [{feed_id,
/// outcome}]}`, as the preview gives it.
pub(crate) async fn correct_drafts(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<PersonChanges>,
) -> ApiResult {
    blocking(shared, move |w| {
        let (_, _, feeds) = person_snapshot(w, id, &body)?;
        let outcomes = {
            let workspace: &Workspace = w;
            change_set::correct_drafts(
                &workspace.collection,
                &mut |feed| ensure_draft(workspace, feed).map_err(|e| e.coded()),
                PersonId(id),
                &body.operation,
                &feeds,
            )?
        };
        let rows: Vec<Value> = outcomes
            .into_iter()
            .map(|(feed, outcome)| json!({ "feed_id": feed.0, "outcome": outcome }))
            .collect();
        Ok(Json(json!({ "feeds": rows })))
    })
    .await
}

/// The members of a publisher feed (ADR 0118 item 9). A feed that is not a
/// publisher feed gives no member.
pub(crate) async fn feed_members(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let members = people::feed_members(&w.collection, FeedId(id))?;
        Ok(Json(json!({ "members": members })))
    })
    .await
}

/// The outcome of a person operation for each feed. The route applies the
/// operation to a copy of the model of each feed. It saves nothing and makes
/// no draft.
pub(crate) async fn preview_changes(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<PersonChanges>,
) -> ApiResult {
    blocking(shared, move |w| {
        let (wallet, snapshot, feeds) = person_snapshot(w, id, &body)?;
        let mut seen = HashSet::new();
        let mut rows = Vec::new();
        for feed_id in feeds.into_iter().filter(|&feed| seen.insert(feed)) {
            let outcome = match files_feed(w, feed_id)? {
                Some(mut feed) => change_set::apply(&mut feed, &wallet, &snapshot),
                None => Outcome::NotChanged {
                    cause: Cause::CannotStart("the feed has no model".to_owned()),
                    parts: Vec::new(),
                },
            };
            rows.push(json!({ "feed_id": feed_id.0, "outcome": outcome }));
        }
        Ok(Json(json!({ "feeds": rows })))
    })
    .await
}
