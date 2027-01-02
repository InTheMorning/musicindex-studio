//! The routes of the feed check (ADR 0174). The check changes no feed. A
//! repair changes the draft only, and it never writes to a host.
//!
//! Each read runs with no lock of the workspace (ADR 0015): a route takes
//! the facts of the draft under the lock, releases it, reads, and then
//! stores the result.

use crate::language::RequestLanguage;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use musicindex_language::Language;
use serde::Deserialize;
use serde_json::json;
use studio_core::collection::FeedId;
use studio_core::feed_check::{self, FindingKind, FindingLevel, RepairKind};
use studio_core::feed_reads::{self, NetworkFacts};
use studio_core::pipeline::{self, PipelineError};
use studio_core::text::{self, Value};

use crate::error::ApiError;
use crate::routes::{ApiResult, Shared, blocking, blocking_unlocked, draft_json, ensure_draft};
use crate::workspace::Workspace;

/// True when Studio has no host to write the feed to (ADR 0067). A feed
/// with a pending move has a host.
fn is_read_only(w: &Workspace, id: FeedId) -> Result<bool, ApiError> {
    let row = w.collection.feed(id)?;
    Ok(row.connector_id.is_none() && w.collection.draft_feed_move(id)?.is_none())
}

/// The last network facts of a feed. They belong to the base file of the
/// draft, so a change of the feed file drops them (ADR 0174 item 18).
pub(crate) fn stored<'a>(w: &'a Workspace, id: FeedId, base_key: &str) -> Option<&'a NetworkFacts> {
    w.check_facts
        .get(&id.0)
        .filter(|(key, _)| key == base_key)
        .map(|(_, net)| net)
}

/// One finding for each page of the collection that the release names and
/// whose written copy does not list the release (ADR 0234 item 5).
fn unlisted_findings(
    w: &Workspace,
    id: FeedId,
    language: Language,
) -> Result<Vec<serde_json::Value>, ApiError> {
    let row = w.collection.feed(id)?;
    if row.last_version.is_none() {
        return Ok(Vec::new());
    }
    let library = w.library().ok();
    let release = pipeline::written_copy(&w.collection, library.as_ref(), &row);
    let feeds: Vec<_> = w
        .collection
        .feeds()?
        .into_iter()
        .map(|page| (page, None))
        .collect();
    let pages = crate::routes::unlisted_pages(
        &w.collection,
        library.as_ref(),
        &row,
        release.as_ref(),
        &feeds,
    );
    Ok(feeds
        .iter()
        .map(|(page, _)| page)
        .filter(|page| pages.contains(&page.id.0))
        .map(|page| {
            let page_title = pipeline::written_copy(&w.collection, library.as_ref(), page)
                .and_then(|feed| feed.title)
                .or_else(|| page.title.clone())
                .unwrap_or_else(|| {
                    let number = page.id.0.to_string();
                    text::text(language, "name-page", &[("id", Value::Text(&number))])
                });
            let named = [("page", Value::Text(&page_title))];
            json!({
                "kind": "unlisted_by_page",
                "level": "notice",
                "title": text::text(language, "reason-page-does-not-list", &named),
                "reason": text::text(language, "reason-page-shows-after-write", &named),
                "entry": null,
                "repair": null,
                "url": null,
                "page_id": page.id.0,
                "page_title": page_title,
            })
        })
        .collect())
}

/// The findings of the draft: the local findings, and the last read facts
/// from memory. A read-only feed gives each finding with no repair.
fn check_json(w: &Workspace, id: FeedId, language: Language) -> ApiResult {
    let hosts = w.hosts()?;
    let inputs = pipeline::check_inputs(&w.collection, &hosts, id)?;
    let net = stored(w, id, &inputs.base_key);
    let mut result = feed_reads::check_with(
        &inputs.links,
        net,
        &inputs.link_targets,
        inputs.known_guid.clone(),
        inputs.read_guid.clone(),
        language,
    );
    if let Ok(library) = w.library() {
        studio_core::missing_file::set_repairs(
            &w.collection,
            &hosts,
            &library,
            id,
            &mut result.findings,
            language,
        )?;
    }
    let read_only = is_read_only(w, id)?;
    if read_only {
        for finding in &mut result.findings {
            // The reason depends on the repair, so read it before the removal.
            if let Some(reason) = feed_check::read_only_reason(finding, language) {
                finding.reason = reason;
            }
            finding.repair = None;
            finding.second_repair = None;
            if matches!(
                finding.kind,
                FindingKind::NoArtistPage | FindingKind::NoPublisherPage
            ) {
                finding.level = FindingLevel::Notice;
            }
        }
    }
    let guid = inputs.links.feed.podcast_guid.as_deref();
    let line = feed_reads::index_line_of(
        net,
        guid,
        inputs.base_build_date.as_deref(),
        inputs.links.feed.hidden(),
    );
    // The report of ADR 0175 item 8 is for the user to copy. The core
    // gives its text.
    let findings: Vec<serde_json::Value> = result
        .findings
        .iter()
        .map(|finding| {
            let mut value = serde_json::to_value(finding).unwrap_or_default();
            if finding.kind == FindingKind::CopyOtherRecipients
                && let Some(copy) = finding.url.as_deref()
            {
                value["report"] = json!(feed_check::copy_report(
                    guid,
                    inputs.links.url.as_deref(),
                    copy,
                    language
                ));
            }
            if finding.kind == FindingKind::MissingFile {
                value["http_status"] = json!(
                    finding
                        .url
                        .as_deref()
                        .and_then(|url| net?.missing_files.get(url))
                );
            }
            if finding.kind == FindingKind::DateNotRead {
                value["correction"] = json!(finding.url);
            }
            value
        })
        .collect();
    let mut findings = findings;
    findings.extend(unlisted_findings(w, id, language)?);
    Ok(Json(json!({
        "revision": inputs.revision,
        "read_only": read_only,
        "read": net.is_some(),
        "findings": findings,
        "release_date": inputs.links.feed.release_date(),
        "unreadable": result.unreadable,
        "index_line": line.map(|line| line.text(language)),
    })))
}

/// The findings of a feed, with no read. The facts of the last read come
/// from memory (ADR 0174 items 16 and 18).
pub(crate) async fn get_check(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        check_json(w, id, language)
    })
    .await
}

/// Run the reads of the check, keep their facts in memory, and give the
/// findings. The page calls this route when it opens and at **Check
/// Again** (ADR 0174 item 16).
pub(crate) async fn run_reads(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let (inputs, temporary, feeds, files, index) = blocking(shared.clone(), move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        let hosts = w.hosts()?;
        let inputs = pipeline::check_inputs(&w.collection, &hosts, id)?;
        let temporary =
            feed_reads::TemporaryFiles::for_feed(&w.collection, &hosts, id, &inputs.links.feed)?;
        Ok((
            inputs,
            temporary,
            w.link_reader.clone(),
            w.file_reader.clone(),
            w.index.clone(),
        ))
    })
    .await?;
    let key = inputs.base_key.clone();
    let net = blocking_unlocked(move || {
        let mut net = feed_reads::gather_with_temporary(
            &inputs.links,
            feeds.0.as_ref(),
            files.0.as_ref(),
            &temporary,
        );
        // The reads of the index go out with the other reads (ADR 0175
        // item 1).
        feed_reads::gather_index(&inputs.links, &index, &mut net);
        Ok(net)
    })
    .await?;
    blocking(shared, move |w| {
        let id = FeedId(id);
        w.check_facts.insert(id.0, (key, net));
        check_json(w, id, language)
    })
    .await
}

/// The repair that the user selected: the finding by its kind, its entry
/// and its address, and the revision of the draft that the user saw.
#[derive(Deserialize)]
pub(crate) struct SentRepair {
    kind: FindingKind,
    /// The repair of the button, when the finding has two (ADR 0249 item 6).
    #[serde(default)]
    repair: Option<RepairKind>,
    #[serde(default)]
    entry: Option<String>,
    #[serde(default)]
    url: Option<String>,
    /// The model path of the address field (ADR 0245 item 2). Two fields
    /// can have the same text, so the path names the finding.
    #[serde(default)]
    field: Option<String>,
    revision: String,
}

fn refused(error: &PipelineError) -> ApiError {
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "repair_refused",
        error.message(),
    )
}

/// Apply the repair of one finding to the draft and give the draft and the
/// new findings. A read-only feed gives 409 `read_only`. A repair that
/// needs a read sends it with no lock, and it changes the draft only when
/// the read confirms the fact (ADR 0174 items 10 and 15).
#[expect(
    clippy::too_many_lines,
    reason = "The route keeps repair reads and writes in sequence"
)]
pub(crate) async fn repair(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SentRepair>,
) -> ApiResult {
    let sent = body.revision.clone();
    let (finding, step, feeds, files, index_match) = blocking(shared.clone(), move |w| {
        let id = FeedId(id);
        if is_read_only(w, id)? {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "read_only",
                format!("feed {} has no host, so Studio cannot repair it", id.0),
            ));
        }
        ensure_draft(w, id)?;
        let hosts = w.hosts()?;
        let inputs = pipeline::check_inputs(&w.collection, &hosts, id)?;
        if inputs.revision != body.revision {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "stale_revision",
                text::message("error-draft-changed", &[]),
            ));
        }
        let mut result = feed_reads::check_with(
            &inputs.links,
            stored(w, id, &inputs.base_key),
            &inputs.link_targets,
            inputs.known_guid.clone(),
            inputs.read_guid.clone(),
            language,
        );
        if let Ok(library) = w.library() {
            studio_core::missing_file::set_repairs(
                &w.collection,
                &hosts,
                &library,
                id,
                &mut result.findings,
                language,
            )?;
        }
        let mut matches = result.findings.into_iter().filter(|f| {
            f.kind == body.kind
                && f.entry == body.entry
                && (f.url == body.url
                    || body.repair == Some(RepairKind::CorrectTheDate)
                    || body.repair == Some(RepairKind::MakeItTheArtistLink))
                && (f.field == body.field
                    || (body.field.is_none()
                        && matches!(f.kind, FindingKind::NoPubDate | FindingKind::DateNotRead)))
                && body.repair.is_none_or(|r| {
                    f.repair == Some(r)
                        || f.second_repair == Some(r)
                        || (f.kind == FindingKind::NoPubDate && r == RepairKind::UseTheReleaseDate)
                })
        });
        let no_match = || {
            ApiError::new(
                StatusCode::CONFLICT,
                "no_such_finding",
                text::message("error-check-no-such-finding", &[]),
            )
        };
        let mut finding = matches.next().ok_or_else(no_match)?;
        let unidentified_item = body.field.is_none()
            && body.entry.is_none()
            && finding
                .field
                .as_deref()
                .is_some_and(|field| field != "pub_date");
        let ambiguous_date = matches!(
            finding.kind,
            FindingKind::NoPubDate | FindingKind::DateNotRead
        ) && matches.next().is_some();
        if unidentified_item || ambiguous_date {
            return Err(no_match());
        }
        // The second button of a finding gives its own repair (ADR 0249 item 6).
        if let Some(repair) = body.repair {
            finding.repair = Some(repair);
            finding.second_repair = None;
        }
        let upload_repair = finding.repair == Some(RepairKind::UploadTheFile);
        let date_repair = matches!(
            finding.repair,
            Some(RepairKind::CorrectTheDate | RepairKind::UseTheReleaseDate)
        );
        let step = if date_repair || upload_repair {
            pipeline::Step::Nothing
        } else {
            pipeline::repair_step(&inputs, &finding).map_err(|e| refused(&e))?
        };
        let index_match = if let pipeline::Step::FindGuid { address } = &step {
            if let Some(target) = inputs
                .link_targets
                .iter()
                .find(|target| target.url.as_ref() == Some(address))
            {
                Some(Ok(target.guid.clone()))
            } else {
                let index = w.index.clone();
                let address = address.clone();
                Some(Err((index, address)))
            }
        } else {
            None
        };
        Ok((
            finding,
            step,
            w.link_reader.clone(),
            w.file_reader.clone(),
            index_match,
        ))
    })
    .await?;
    let read_step = step.clone();
    let proof = blocking_unlocked(move || {
        if let Some(index_match) = index_match {
            let guid = match index_match {
                Ok(guid) => guid,
                Err((index, address)) => index
                    .feeds_by_url(&address)
                    .map_err(|_| {
                        ApiError::new(
                            StatusCode::BAD_GATEWAY,
                            "index_unreachable",
                            "Studio cannot read Music Index now. Try again.",
                        )
                    })?
                    .into_iter()
                    .find(|(_, matched)| matched == &address)
                    .map(|(guid, _)| guid)
                    .ok_or_else(|| {
                        ApiError::new(
                            StatusCode::CONFLICT,
                            "no_index_match",
                            text::message(
                                "error-no-index-match",
                                &[("address", Value::Text(&address))],
                            ),
                        )
                    })?,
            };
            return Ok(pipeline::Proof::Guid { guid });
        }
        pipeline::run_step(&read_step, feeds.0.as_ref(), files.0.as_ref()).map_err(|e| refused(&e))
    })
    .await?;
    blocking(shared, move |w| {
        let id = FeedId(id);
        let hosts = w.hosts()?;
        if finding.repair == Some(RepairKind::UploadTheFile) {
            let inputs = pipeline::check_inputs(&w.collection, &hosts, id)?;
            if inputs.revision != sent {
                return Err(ApiError::new(
                    StatusCode::CONFLICT,
                    "stale_revision",
                    text::message("error-draft-changed", &[]),
                ));
            }
            let library = w.library()?;
            if !studio_core::missing_file::repair(
                &w.collection,
                &hosts,
                &library,
                id,
                finding.url.as_deref().unwrap_or_default(),
            )? {
                return Err(ApiError::new(
                    StatusCode::CONFLICT,
                    "repair_refused",
                    text::message("error-library-no-bytes", &[]),
                ));
            }
        } else if matches!(
            finding.repair,
            Some(RepairKind::CorrectTheDate | RepairKind::UseTheReleaseDate)
        ) {
            pipeline::repair_date_finding(&w.collection, id, &finding, &sent)
                .map_err(|e| refused(&e))?;
        } else {
            pipeline::apply_check_repair(&w.collection, &hosts, id, &finding, &sent, &proof)?;
        }
        let draft = draft_json(w, id, language)?.0;
        let check = check_json(w, id, language)?.0;
        Ok(Json(json!({ "draft": draft, "check": check })))
    })
    .await
}
