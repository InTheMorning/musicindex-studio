//! JSON API of musicindex-studio (ADR 0002).
//!
//! In local mode the API serves one user on a loopback address, and each
//! `/api/` request needs the access token of ADR 0017. The API also serves
//! the UI files (ADR 0016).

mod access;
mod account;
mod announcer;
mod collections;
mod downloads;
mod dropped;
mod error;
mod feed_check;
mod feed_retire;
mod file_address;
mod host_files;
mod import;
mod inbox;
mod language;
mod media;
mod people;
mod routes;
mod temporary;
mod ui;
mod uploads;
mod window_close;
mod work;
mod workspace;

use std::sync::{Arc, Mutex};
use std::{future::Future, path::PathBuf, pin::Pin};

use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{delete, get, post, put};

pub use access::Access;
pub use axum::Router;
pub use collections::{CollectionsPlace, OnOpen};
pub use dropped::DroppedFiles;
pub use error::{ApiError, errors_in_language};
pub use import::{
    Credential, ImportOpen, ImportStore, PART_SIZE as IMPORT_PART_SIZE, Staged, verify_credential,
};
pub use language::RequestLanguage;
pub use window_close::{OnClose, WindowClose};
pub use work::{Work, WriteGuard};
pub use workspace::{
    AccountIdentity, AppChange, AppHook, ClientAddress, Clock, DEFAULT_NIP46_RELAYS,
    DeviceKeyStore, DeviceSecret, ServerRules, VaultState, WallClock, Workspace, WorkspaceHandle,
    private_dir,
};

pub use musicindex_build_info::BuildInfo;

/// The build values of the binary that serves the API (musicindex ADR 0083
/// R-VERSION-3). The binary sets them once at its start, because the macro
/// `build_info!` reads the values of the crate that calls it.
static BUILD: std::sync::OnceLock<BuildInfo> = std::sync::OnceLock::new();

/// Give the build values of the binary to the status route. Call it once,
/// before the first request. A second call changes nothing.
pub fn set_build_info(info: BuildInfo) {
    // A second call keeps the first values. This is not an error.
    let _ = BUILD.set(info);
}

/// The build values for the status route. Before [`set_build_info`], the
/// version is the version of this crate and the other values are unknown.
pub(crate) fn build_info() -> BuildInfo {
    *BUILD
        .get_or_init(|| BuildInfo::new("Music Index Studio", env!("CARGO_PKG_VERSION"), None, None))
}

/// A system folder picker supplied by the desktop app.
pub type FolderPicker =
    Arc<dyn Fn(PathBuf) -> Pin<Box<dyn Future<Output = Option<PathBuf>> + Send>> + Send + Sync>;

/// A system save sheet supplied by the desktop app.
pub type FileSaver = FolderPicker;

pub use people::SavedExports;

/// A file manager function supplied by the desktop app.
pub type FolderReveal = Arc<dyn Fn(PathBuf) -> Result<(), String> + Send + Sync>;

/// The system dialogs and file manager of the desktop app.
#[derive(Clone, Default)]
pub struct DesktopFiles {
    /// The paths of completed desktop saves.
    pub saved_paths: SavedExports,
    /// The system folder picker.
    pub folder_picker: Option<FolderPicker>,
    /// The save sheet. Its argument is the suggested file name.
    pub file_saver: Option<FileSaver>,
    /// The function that selects a saved file in the file manager.
    pub folder_reveal: Option<FolderReveal>,
}

impl std::fmt::Debug for DesktopFiles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DesktopFiles")
            .field("folder_picker", &self.folder_picker.is_some())
            .field("file_saver", &self.file_saver.is_some())
            .field("folder_reveal", &self.folder_reveal.is_some())
            .finish_non_exhaustive()
    }
}

/// Serve a router until `shutdown` completes. After the signal, the server
/// accepts no connection and waits for each request that started.
///
/// # Errors
///
/// Gives the I/O error of the listener.
pub async fn serve<S>(
    listener: tokio::net::TcpListener,
    router: Router,
    shutdown: S,
) -> std::io::Result<()>
where
    S: std::future::Future<Output = ()> + Send + 'static,
{
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown)
        .await
}

/// A QR code of the text, as SVG text (ADR 0056 item 13). Both shells use
/// it, so the UI needs no QR code. The text is empty when the QR code
/// cannot hold the text.
#[must_use]
pub fn qr_svg(text: &str) -> String {
    use qrcode::render::svg;
    // The light color is white also in the dark theme, because a scanner
    // needs the contrast.
    qrcode::QrCode::new(text.as_bytes()).map_or_else(
        |_| String::new(),
        |code| {
            code.render::<svg::Color>()
                .min_dimensions(240, 240)
                .quiet_zone(true)
                .dark_color(svg::Color("#000000"))
                .light_color(svg::Color("#ffffff"))
                .build()
        },
    )
}

/// The UI routes: `/`, `/manifest.webmanifest` and `/ui/{*path}`, with the security headers
/// (ADR 0016).
pub fn ui_router() -> Router {
    Router::new()
        .route("/", get(ui::index))
        .route("/manifest.webmanifest", get(ui::manifest))
        .route("/ui/{*path}", get(ui::file))
}

/// The routes of local mode that need no token: the session route
/// (ADR 0204 item 42).
fn local_session(
    collections: bool,
    file_saver: bool,
    show_folder: bool,
) -> axum::Json<serde_json::Value> {
    axum::Json(
        serde_json::json!({ "mode": "local", "collections": collections, "file_saver": file_saver, "show_folder": show_folder }),
    )
}

/// The router of the local API and the UI. It has the UI routes, the
/// session route and the routes of one workspace, all under the access
/// layer (ADR 0017).
pub fn local_router(workspace: Workspace, access: Access) -> Router {
    local_router_with_drops(
        workspace,
        access,
        DroppedFiles::default(),
        WindowClose::default(),
        None,
    )
}

/// The local router with the routes of the window of the desktop app: the
/// file of a drop (ADR 0124 item 22) and the choice for a close (item 29).
pub fn local_router_with_drops(
    workspace: Workspace,
    access: Access,
    dropped: DroppedFiles,
    window_close: WindowClose,
    collections: Option<CollectionsPlace>,
) -> Router {
    local_router_with_drops_and_picker(workspace, access, dropped, window_close, collections, None)
}

/// The local router with an optional system folder picker for the desktop app.
pub fn local_router_with_drops_and_picker(
    workspace: Workspace,
    access: Access,
    dropped: DroppedFiles,
    window_close: WindowClose,
    collections: Option<CollectionsPlace>,
    folder_picker: Option<FolderPicker>,
) -> Router {
    local_router_with_desktop_files(
        workspace,
        access,
        dropped,
        window_close,
        collections,
        DesktopFiles {
            folder_picker,
            ..DesktopFiles::default()
        },
    )
}

/// The local router with optional system dialogs and a file manager function.
pub fn local_router_with_desktop_files(
    workspace: Workspace,
    access: Access,
    dropped: DroppedFiles,
    window_close: WindowClose,
    collections: Option<CollectionsPlace>,
    files: DesktopFiles,
) -> Router {
    // The desktop public origin is its loopback address (ADR 0110 item 12).
    let workspace = if workspace.public_origin.is_none() {
        workspace.with_public_origin(&format!("http://127.0.0.1:{}", access.port))
    } else {
        workspace
    };
    let has_collections = collections.is_some();
    let has_file_saver = files.file_saver.is_some();
    let show_folder = files.folder_reveal.is_some();
    let work = workspace.work();
    let (workspace_routes, handle, shared) =
        workspace_router_with_shared(workspace, has_file_saver);
    handle.spawn_lock_watch();
    let collection_routes = collections.map(|place| {
        collections::routes(collections::CollectionsState {
            place,
            work,
            handle: handle.clone(),
        })
    });
    let local = ui_router()
        .route(
            "/auth/v1/session",
            get(move || {
                std::future::ready(local_session(has_collections, has_file_saver, show_folder))
            }),
        )
        .route(
            "/api/v1/dropped-files/{id}",
            get(dropped::serve).with_state(dropped),
        )
        .route(
            "/api/v1/window-close",
            get(window_close::get)
                .put(window_close::put)
                .with_state(window_close),
        )
        .merge(workspace_routes);
    let routes = match collection_routes {
        Some(routes) => local.merge(routes),
        None => local,
    };
    let picker = files.folder_picker;
    let routes = if let Some(picker) = picker.clone() {
        routes.route(
            "/api/v1/choose-folder",
            post(routes::choose_folder)
                .layer::<_, std::convert::Infallible>(axum::Extension(picker))
                .layer::<_, std::convert::Infallible>(axum::Extension(shared.clone())),
        )
    } else {
        routes
    };
    // Technical choice: A shell with no picker still takes a typed backup folder.
    let routes = routes.route(
        "/api/v1/connectors/{id}/backup/folder",
        post(routes::host_backup_folder)
            .layer::<_, std::convert::Infallible>(axum::Extension(picker))
            .layer::<_, std::convert::Infallible>(axum::Extension(shared.clone())),
    );
    let saved = files.saved_paths;
    let routes = if let Some(saver) = files.file_saver {
        routes.route(
            "/api/v1/people/export/save",
            post(people::save_export)
                .layer::<_, std::convert::Infallible>(axum::Extension(saver))
                .layer::<_, std::convert::Infallible>(axum::Extension(saved.clone()))
                .layer::<_, std::convert::Infallible>(axum::Extension(shared)),
        )
    } else {
        routes
    };
    let routes = if let Some(reveal) = files.folder_reveal {
        routes
            .route(
                "/api/v1/show-in-folder",
                post(people::show_in_folder)
                    .layer::<_, std::convert::Infallible>(axum::Extension(reveal.clone()))
                    .layer::<_, std::convert::Infallible>(axum::Extension(saved.clone())),
            )
            .layer(axum::Extension(reveal))
    } else {
        routes
    };
    routes
        .layer(axum::Extension(saved.clone()))
        .layer(middleware::from_fn_with_state(access, access::check))
        .layer(middleware::map_response(no_referrer))
}

/// Set the referrer policy for a shell response (ADR 0372 item 54).
pub fn no_referrer(
    mut response: axum::response::Response,
) -> std::future::Ready<axum::response::Response> {
    use axum::http::{HeaderValue, header};

    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    std::future::ready(response)
}

/// The routes of one workspace: `/api/v1` and `/app/v1`, with the workers
/// attached. The router has no access layer and no UI routes. The caller
/// adds its own access rules (ADR 0204 item 26).
pub fn workspace_router(workspace: Workspace) -> (Router, WorkspaceHandle) {
    let (router, handle, _) = workspace_router_with_shared(workspace, false);
    (router, handle)
}

#[expect(clippy::too_many_lines, reason = "the function is one list of routes")]
fn workspace_router_with_shared(
    workspace: Workspace,
    has_file_saver: bool,
) -> (Router, WorkspaceHandle, routes::Shared) {
    let desktop = workspace.rules.is_none();
    let queue = Arc::clone(&workspace.downloads);
    let announcer = Arc::clone(&workspace.announcer);
    let shared: routes::Shared = Arc::new(Mutex::new(workspace));
    // The workers lock the workspace for short steps (ADR 0204 item 7).
    queue.attach(&shared);
    // The announcement worker also locks it for short steps (ADR 0303).
    announcer.attach(&shared);
    // The clean step removes the uploads that expired (ADR 0059 item 4).
    uploads::spawn_cleaner(&shared);
    // The sync removes the grant vaults of grants that ended (ADR 0058).
    workspace::spawn_grant_sync(&shared);
    let api = Router::new()
        .route("/status", get(routes::status))
        .route("/address/repair", post(routes::repair_address))
        .route(
            "/undo",
            post(routes::undo_delete).delete(routes::clear_delete_undo),
        )
        .route("/vault", post(routes::create_vault))
        .route("/vault/strength", post(routes::passphrase_strength))
        .route("/vault/unlock", post(routes::unlock_vault))
        .route(
            "/vault/unlock-recovery",
            post(routes::unlock_vault_with_recovery),
        )
        .route("/vault/replace", post(routes::replace_vault))
        .route("/vault/lock", post(routes::lock_vault))
        .route("/vault/passphrase", post(routes::set_passphrase))
        .route("/vault/unlock-key", post(routes::unlock_vault_with_key))
        .route(
            "/vault/nostr-wrapper",
            get(routes::get_nostr_wrapper).post(routes::add_nostr_wrapper),
        )
        .route("/vault/signer-key", post(routes::signer_key))
        .route("/vault/recovery-key", post(account::recovery_key))
        .route("/account/export-facts", get(account::export_facts))
        .route("/account/export", post(account::export))
        .route("/import", post(import::start))
        .route(
            "/import/{upload}",
            get(import::get_import).delete(import::delete_import),
        )
        .route(
            "/import/{upload}/parts/{n}",
            put(import::put_part).layer(DefaultBodyLimit::max(
                usize::try_from(uploads::PART_SIZE).unwrap_or(usize::MAX),
            )),
        )
        .route("/import/{upload}/check", post(import::check_import))
        .route("/import/{upload}/open", post(import::open_import))
        .route(
            "/signer",
            get(routes::get_signer).delete(routes::delete_signer),
        )
        .route("/signer/connect", post(routes::connect_signer))
        .route("/signer/sign", post(routes::sign_with_signer))
        .route(
            "/connectors",
            get(routes::list_connectors).post(routes::add_connector),
        )
        .route(
            "/connectors/suggested-address",
            get(routes::suggested_connector_address),
        )
        .route(
            "/connectors/fingerprint",
            post(routes::connector_fingerprint),
        )
        .route("/connectors/nostr-lists", post(routes::nostr_lists))
        .route(
            "/connectors/{id}",
            put(routes::update_connector).delete(routes::delete_connector),
        )
        .route("/connectors/{id}/secret", put(routes::set_connector_secret))
        .route("/connectors/{id}/keep", post(routes::keep_connector))
        .route("/connectors/{id}/test", post(routes::connector_test))
        .route("/connectors/{id}/feeds", get(routes::connector_feeds))
        .route(
            "/connectors/{id}/files",
            get(host_files::list).put(host_files::add),
        )
        .route(
            "/connectors/{id}/files/download",
            post(host_files::download),
        )
        .route("/connectors/{id}/files/move", post(host_files::move_file))
        .route(
            "/connectors/{id}/folders/move",
            post(host_files::move_folder),
        )
        .route("/connectors/{id}/files/delete", post(host_files::delete))
        .route("/connectors/{id}/uploads", post(uploads::start_host_upload))
        .route(
            "/connectors/{id}/folder-move-plan",
            post(routes::connector_folder_move_plan),
        )
        .route(
            "/connectors/{id}/show-folder",
            post(routes::show_host_folder),
        )
        .route("/connectors/{id}/zip", post(routes::host_zip))
        .route(
            "/connectors/{id}/backup",
            get(routes::host_backup_plan).post(routes::host_backup_save),
        )
        .route("/connectors/{id}/picker", get(routes::connector_picker))
        .route("/connectors/{id}/site", get(routes::connector_site))
        .route("/connectors/{id}/match", post(routes::match_connector))
        .route("/discover", post(routes::discover))
        .route("/images", get(routes::get_image))
        .route("/media/held", get(routes::held_files))
        .route("/media/facts", post(routes::media_facts))
        .route("/stream/check", post(routes::check_stream))
        .route("/stream/type", post(routes::suggest_stream_type))
        .route("/media/tickets", post(media::make_ticket))
        .route("/search", get(routes::search))
        .route("/people", get(people::list_people).post(people::add_person))
        .route(
            "/people/linked-page-changes",
            get(people::linked_page_changes).post(people::save_linked_page_changes),
        )
        .route("/podcast-choices", get(routes::podcast_choices))
        .route("/roles", get(people::list_roles))
        .route("/roles/find", post(people::find_roles))
        .route("/people/export", get(people::export_people))
        .route("/people/suggestions", get(people::list_suggestions))
        .route("/people/match", get(people::person_for_name))
        .route("/people/suggestions/make", post(people::make_person))
        .route(
            "/people/suggestions/dismiss",
            post(people::dismiss_suggestion),
        )
        .route(
            "/people/suggestions/hidden",
            get(people::hidden_suggestions),
        )
        .route("/people/suggestions/show", post(people::show_suggestion))
        .route(
            "/people/{id}",
            get(people::get_person)
                .patch(people::change_person)
                .delete(people::remove_person),
        )
        .route("/people/{id}/save", post(people::save_person))
        .route("/people/{id}/musicindex", get(people::search_musicindex))
        .route(
            "/people/{id}/musicindex/{guid}",
            get(people::musicindex_values),
        )
        .route("/people/{id}/check", get(people::check_person))
        .route(
            "/people/{id}/page-suggestions",
            get(people::page_suggestions),
        )
        .route(
            "/people/{id}/default-address",
            put(people::set_default_address),
        )
        .route(
            "/people/{id}/detail-suggestions",
            get(people::detail_suggestions),
        )
        .route(
            "/people/{id}/profile-addresses",
            get(people::list_profile_addresses).post(people::add_profile_address),
        )
        .route(
            "/people/{id}/profile-addresses/dismiss",
            post(people::dismiss_profile_address),
        )
        .route("/people/{id}/items", post(people::add_items))
        .route("/people/{id}/more", get(people::more_items))
        .route("/people/{id}/merge", post(people::merge_person))
        .route("/people/{id}/merge/undo", post(people::undo_merge_person))
        .route("/people/review-findings", post(people::review_findings))
        .route("/people/proposals", post(people::proposals))
        .route("/people/{id}/proposals/use", post(people::use_proposals))
        .route("/people/{id}/changes", post(people::make_changes))
        .route(
            "/people/{id}/changes/possible",
            post(people::possible_corrections),
        )
        .route("/people/{id}/correct-drafts", post(people::correct_drafts))
        .route(
            "/people/{id}/changes/preview",
            post(people::preview_changes),
        )
        .route(
            "/people/{id}/person-feed",
            get(people::person_feed_credits).post(people::make_person_feed),
        )
        .route(
            "/people/{id}/person-feed/sheet",
            get(people::person_feed_sheet),
        )
        .route(
            "/people/{id}/person-feed/known",
            get(people::known_person_feeds),
        )
        .route(
            "/people/{id}/person-feed/link",
            post(people::link_known_person_feed),
        )
        .route(
            "/people/{id}/person-feed/write-list",
            post(people::person_feed_write_list),
        )
        .route(
            "/people/{id}/person-feed/credits/{feed_id}",
            post(people::add_person_feed_credit),
        )
        .route(
            "/people/{id}/person-feed/credits/{feed_id}/decline",
            post(people::decline_person_feed_credit),
        )
        .route("/people/{id}/{kind}", post(people::add_link))
        .route(
            "/people/{id}/{kind}/{link_id}",
            delete(people::remove_link).put(people::change_link),
        )
        .route("/recipients", get(routes::list_recipients))
        .route("/recipients/lookups", post(routes::lookup_recipients))
        .route("/recipients/uses", post(routes::recipient_uses))
        .route(
            "/recipients/lnaddress-suggestions",
            post(routes::lnaddress_suggestions),
        )
        .route(
            "/change-sets",
            get(routes::list_change_sets).post(routes::make_change_set),
        )
        .route(
            "/change-sets/{id}",
            get(routes::get_change_set).delete(routes::discard_change_set),
        )
        .route("/feeds/{id}/level", get(routes::feed_level))
        .route("/feeds/{id}/members", get(people::feed_members))
        .route("/recipients/saved", post(routes::save_recipient))
        .route(
            "/recipients/saved/{id}",
            delete(routes::remove_saved_recipient),
        )
        .route("/musicindex/search", get(people::search_index))
        .route(
            "/musicindex/releases/{guid}",
            get(people::musicindex_releases),
        )
        .route("/musicindex/fields", get(people::field_rows))
        .route("/musicindex/artist-names", get(people::artist_names))
        .route("/musicindex/release-titles", get(people::release_titles))
        .route("/musicindex/hosts", get(people::hosts))
        .route("/musicindex/values/{guid}", get(people::index_values))
        .route(
            "/musicindex/feeds/{guid}/recipients",
            get(routes::index_feed_recipients),
        )
        .route("/playlist/tracks", get(routes::playlist_tracks))
        .route(
            "/musicindex/feeds/{guid}/tracks",
            get(routes::index_feed_tracks),
        )
        .route(
            "/musicindex/feeds/{guid}/tracks/{track}/recipients",
            get(routes::index_track_recipients),
        )
        .route("/inbox", get(inbox::get))
        .route("/inbox/refresh", post(inbox::refresh))
        .route("/inbox/decline", post(inbox::decline))
        .route("/inbox/show-again", post(inbox::show_again))
        .route("/inbox/keep-guid", post(inbox::keep_guid))
        .route("/inbox/accept", post(inbox::accept))
        .route("/inbox/contact", post(inbox::contact))
        .route("/inbox/send", post(inbox::send))
        .route("/inbox/requested", post(inbox::requested))
        .route("/feeds/import", post(routes::import_feeds))
        .route("/import/msp", post(routes::import_msp))
        // The feed list gives known roles in `publisher_roles`. A publisher feed
        // also gives `other_roles` with labels and `role_kind` with its label and dot.
        .route("/feeds", get(routes::list_feeds).post(routes::add_feed))
        .route("/feeds/new", post(routes::new_album_feed))
        .route("/feeds/copy-preview", get(routes::feed_copy_preview))
        .route("/feeds/{id}/kind", put(routes::set_release_kind))
        .route("/feeds/{id}/remove-info", get(routes::feed_remove_info))
        .route("/feeds/{id}", delete(routes::delete_feed))
        .route("/feeds/{id}/links", post(routes::add_link))
        .route(
            "/feeds/{id}/links/{release}/list",
            post(routes::list_release_on_page),
        )
        // PUT takes known roles in `roles` and other roles in `other_roles`.
        .route(
            "/feeds/{id}/links/{release}",
            delete(routes::remove_link).put(routes::set_link_roles),
        )
        .route(
            "/feeds/{id}/credits",
            get(routes::release_credits).put(routes::set_release_credit),
        )
        .route(
            "/feeds/{id}/credits/alias/clear",
            post(routes::clear_release_alias),
        )
        .route(
            "/feeds/{id}/credits/remove-others",
            post(routes::remove_other_credit_pages),
        )
        .route("/feeds/{id}/releases", post(routes::add_artist_releases))
        .route("/feeds/{id}/gather", post(routes::gather_pages))
        .route(
            "/feeds/{id}/page-change",
            get(routes::preview_page_change).post(routes::change_page),
        )
        .route("/catalog/undo", post(routes::undo_catalog))
        // The role change and its preview take `roles` and `other_roles`.
        // An omitted `other_roles` keeps the other roles.
        .route("/feeds/{id}/role", put(routes::set_publisher_role))
        .route(
            "/feeds/{id}/role/moves",
            post(routes::preview_publisher_role_moves),
        )
        .route("/feeds/{id}/refresh", post(routes::refresh_feed))
        .route("/feeds/{id}/outside", get(routes::outside_check))
        .route("/feeds/{id}/outside/keep", post(routes::outside_keep))
        .route(
            "/feeds/{id}/outside/take",
            post(routes::take_outside_change),
        )
        .route("/feeds/{id}/outside/follow", post(routes::outside_follow))
        .route(
            "/feeds/{id}/outside/comparison",
            get(routes::outside_comparison),
        )
        .route(
            "/feeds/{id}/outside/use-host",
            post(routes::outside_use_host),
        )
        .route(
            "/settings/outside-check",
            get(routes::get_outside_setting).put(routes::put_outside_setting),
        )
        .route(
            "/feeds/{id}/files",
            get(routes::list_release_files).delete(routes::delete_pending_file),
        )
        .route(
            "/feeds/{id}/library-folder",
            put(routes::set_library_folder),
        )
        .route(
            "/feeds/{id}/uploads",
            get(uploads::list_uploads).post(uploads::start_upload),
        )
        .route(
            "/uploads/{upload}",
            get(uploads::get_upload).delete(uploads::delete_upload),
        )
        .route(
            "/uploads/{upload}/parts/{n}",
            put(uploads::put_part).layer(DefaultBodyLimit::max(
                usize::try_from(uploads::PART_SIZE).unwrap_or(usize::MAX),
            )),
        )
        .route("/uploads/{upload}/finish", post(uploads::finish_upload))
        .route(
            "/uploads/{upload}/replacement",
            get(uploads::get_replacement),
        )
        .route(
            "/feeds/{id}/downloads",
            get(routes::list_downloads).post(routes::start_downloads),
        )
        .route(
            "/feeds/{id}/downloads/{file}",
            delete(routes::stop_download),
        )
        .route("/feeds/{id}/picker/release", get(routes::picker_release))
        .route("/feeds/{id}/feed-host", put(routes::set_feed_host))
        .route("/feeds/{id}/operations", post(routes::add_operation))
        .route("/change-sets/move", post(routes::move_all_releases))
        .route("/feeds/{id}/move", post(routes::move_release))
        .route(
            "/feeds/{id}/move/plan",
            get(routes::release_move_plan_route),
        )
        .route("/feeds/{id}/moves", get(routes::waiting_moves_route))
        .route("/feeds/{id}/moves/delete", post(routes::delete_old_copies))
        .route("/feeds/{id}/moves/keep", post(routes::keep_old_copies))
        .route(
            "/feeds/{id}/operations/{op}",
            delete(routes::remove_operation),
        )
        .route(
            "/feeds/{id}/draft",
            put(routes::put_draft)
                .layer(DefaultBodyLimit::max(
                    2 * studio_core::discover::MAX_FEED_BYTES,
                ))
                .get(routes::get_draft)
                .delete(routes::delete_draft),
        )
        .route(
            "/feeds/{id}/draft/folder-copy",
            post(routes::resolve_folder_copy),
        )
        .route(
            "/feeds/{id}/draft/put-back",
            post(routes::put_back_draft_place),
        )
        .route(
            "/feeds/{id}/draft/merge",
            get(routes::get_draft_merge).post(routes::post_draft_merge),
        )
        .route("/feeds/{id}/link-check", get(routes::link_check))
        .route("/feeds/{id}/file-address", post(file_address::facts))
        .route(
            "/feeds/{id}/file-moves",
            post(file_address::add).delete(file_address::remove),
        )
        .route("/feeds/{id}/check", get(feed_check::get_check))
        .route("/feeds/{id}/check/reads", post(feed_check::run_reads))
        .route("/feeds/{id}/check/repair", post(feed_check::repair))
        .route(
            "/feeds/{id}/medium-problem",
            get(routes::feed_medium_problem),
        )
        .route("/feeds/{id}/medium", post(routes::correct_medium))
        .route("/feeds/{id}/retire/state", post(feed_retire::retire_state))
        .route("/feeds/{id}/return-wait", get(routes::return_wait_state))
        .route(
            "/feeds/{id}/retire",
            post(feed_retire::retire_on).delete(feed_retire::retire_off),
        )
        .route("/feeds/{id}/delete/draft", post(feed_retire::delete_draft))
        .route(
            "/feeds/{id}/delete/manual-confirm",
            post(feed_retire::confirm_manual_delete),
        )
        .route(
            "/feeds/{id}/pointer-file-ticket",
            post(media::pointer_ticket),
        )
        .route(
            "/feeds/{id}/host-address-move/check",
            post(routes::check_host_address_pointer),
        )
        .route(
            "/feeds/{id}/delete/restore",
            post(feed_retire::restore_draft),
        )
        .route(
            "/feeds/{id}/draft/use-public-address",
            post(routes::use_public_address),
        )
        .route("/feeds/{id}/draft/remove-tag", post(routes::remove_tag))
        .route(
            "/feeds/{id}/draft/encode-link-spaces",
            post(routes::encode_link_spaces),
        )
        .route("/feeds/{id}/live-items", post(routes::add_live_item))
        .route(
            "/feeds/{id}/live-items/{guid}/status",
            post(routes::set_live_status),
        )
        .route(
            "/feeds/{id}/live-items/{guid}/live-value",
            put(routes::set_live_value),
        )
        .route("/feeds/{id}/listing", post(routes::set_listing))
        .route(
            "/feeds/{id}/listing/{platform}",
            post(routes::set_platform_listing),
        )
        .route(
            "/feeds/{id}/grants",
            get(routes::list_feed_grants).post(routes::approve_feed_grant),
        )
        .route(
            "/feeds/{id}/grants/{grant_id}",
            axum::routing::delete(routes::end_feed_grant),
        )
        .route("/apps/{id}/grants", get(routes::list_app_grants))
        .route("/feeds/{id}/diff", get(routes::get_diff))
        .route("/feeds/{id}/keep-known-guid", post(routes::keep_known_guid))
        .route("/feeds/{id}/write", post(routes::write_feed))
        .route(
            "/feeds/{id}/upload-session",
            get(routes::get_manual_upload_session).post(routes::start_manual_upload_session),
        )
        .route(
            "/feeds/{id}/upload-session/addresses",
            post(routes::match_manual_upload_addresses),
        )
        .route(
            "/feeds/{id}/upload-session/check",
            post(routes::check_upload),
        )
        .route(
            "/feeds/{id}/upload-session/download-check",
            post(routes::check_manual_upload_download),
        )
        .route(
            "/feeds/{id}/upload-session/save-all",
            post(routes::save_manual_upload_files),
        )
        .route(
            "/feeds/{id}/upload-session/save",
            post(routes::save_manual_upload_file),
        )
        .route(
            "/feeds/{id}/upload-session/rows/{row}/address",
            post(routes::check_manual_upload_address),
        )
        .route(
            "/feeds/{id}/upload-session/rows/{row}/accept",
            post(routes::accept_manual_upload_file),
        )
        .route(
            "/feeds/{id}/upload-session/feed/address",
            post(routes::write_manual_upload_feed),
        )
        .route(
            "/feeds/{id}/upload-session/feed/new-address",
            post(routes::use_new_manual_upload_address),
        )
        .route("/feeds/{id}/snapshots", get(routes::list_snapshots))
        .route(
            "/feeds/{id}/snapshots/{snapshot}/draft",
            post(routes::draft_from_snapshot),
        )
        .route(
            "/library",
            get(routes::get_library).put(routes::put_library),
        )
        .route(
            "/library/folders",
            get(routes::library_folders).post(routes::make_library_folder),
        )
        .route(
            "/library/unused-folders",
            get(routes::unused_library_folders).delete(routes::delete_unused_library_folders),
        )
        .route(
            "/library/unused-folders/dismiss",
            post(routes::dismiss_unused_library_folders),
        )
        .route("/library/limits", put(routes::put_library_limits))
        .route("/library/scan", post(routes::scan_library))
        .route("/feeds/{id}/library-changes", post(routes::library_changes))
        .route(
            "/settings/lock",
            get(routes::get_lock_settings).put(routes::put_lock_settings),
        )
        .route(
            "/settings/announcements",
            get(routes::get_announce_settings).put(routes::put_announce_settings),
        )
        .route("/nostr/profiles", get(routes::nostr_profiles))
        .route("/nostr/resolve", post(routes::nostr_resolve))
        .route(
            "/settings/nostr",
            get(routes::get_nostr_settings).put(routes::put_nostr_settings),
        )
        .route(
            "/feeds/{id}/announcements",
            get(routes::list_announcements).post(routes::send_announcement),
        )
        .route("/hosts/{id}/scan", post(routes::scan_host))
        .route("/apps", get(routes::list_apps).post(routes::add_app))
        .route(
            "/apps/{id}",
            get(routes::get_app).delete(routes::remove_app),
        );
    let api = if desktop {
        api.route(
            "/vault/unlock-device",
            post(routes::unlock_vault_with_device),
        )
    } else {
        api
    };
    // With no save sheet, the export save path gives 404. Without this route,
    // the path matches the save route of a person with the ID `export`.
    let api = if has_file_saver {
        api
    } else {
        api.route(
            "/people/export/save",
            post(|| async { axum::http::StatusCode::NOT_FOUND }),
        )
    };
    let api = api.with_state(Arc::clone(&shared));
    // The routes for connected apps (ADR 0303 items 43 and 50). The outer layer
    // checks the loopback `Host` only. The app layer checks the app token.
    let app_api = Router::new()
        .route("/pair", post(routes::pair_app))
        .route("/whoami", get(routes::whoami))
        .route("/feeds", get(routes::list_granted_feeds))
        .route("/feeds/{grant_id}/wrapper", get(routes::feed_wrapper))
        .route(
            "/feeds/{grant_id}/live-items",
            get(routes::list_granted_live_items).post(routes::create_granted_live_item),
        )
        .route(
            "/feeds/{grant_id}/live-items/{guid}",
            axum::routing::patch(routes::change_granted_live_item)
                .delete(routes::delete_granted_live_item),
        )
        .route(
            "/feeds/{grant_id}/live-items/{guid}/status",
            post(routes::set_live_item_status),
        )
        .route(
            "/feeds/{grant_id}/live-items/{guid}/live-value",
            put(routes::put_live_item_value).delete(routes::delete_live_item_value),
        )
        .with_state(Arc::clone(&shared))
        .layer(middleware::from_fn_with_state(
            Arc::clone(&shared),
            routes::app_check,
        ));
    // The audio route is outside `/api/v1`. The player cannot send the
    // access token, so a media ticket in the query is the access
    // (ADR 0062 item 29).
    let audio = Router::new()
        .route("/media/audio", get(media::audio))
        .route("/media/download", get(media::download))
        .with_state(Arc::clone(&shared));
    let router = Router::new()
        .nest("/api/v1", api)
        .nest("/app/v1", app_api)
        .merge(audio)
        .layer(middleware::from_fn(errors_in_language));
    (router, WorkspaceHandle::new(Arc::clone(&shared)), shared)
}

#[cfg(test)]
mod tests;
