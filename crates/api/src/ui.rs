//! The UI files, included in the binary (ADR 0016).

use axum::extract::Path;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

/// Each UI file: its path under `/ui/`, its media type and its bytes.
const FILES: &[(&str, &str, &[u8])] = &[
    (
        "hostcard.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/hostcard.js"),
    ),
    (
        "savenotice.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/savenotice.js"),
    ),
    (
        "savenoticeview.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/savenoticeview.js"),
    ),
    (
        "hostpicker.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/hostpicker.js"),
    ),
    (
        "changemark.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/changemark.js"),
    ),
    (
        "app.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/app.js"),
    ),
    (
        "required.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/required.js"),
    ),
    (
        "errors.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/errors.js"),
    ),
    (
        "addressrow.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/addressrow.js"),
    ),
    (
        "address.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/address.js"),
    ),
    (
        "menu.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/menu.js"),
    ),
    (
        "draft.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/draft.js"),
    ),
    (
        "undohistory.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/undohistory.js"),
    ),
    (
        "undonotice.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/undonotice.js"),
    ),
    (
        "settingsdraft.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/settingsdraft.js"),
    ),
    (
        "editor.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/editor.js"),
    ),
    (
        "movepages.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/movepages.js"),
    ),
    (
        "writeresult.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/writeresult.js"),
    ),
    (
        "rolemoves.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/rolemoves.js"),
    ),
    (
        "conflict.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/conflict.js"),
    ),
    (
        "announce.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/announce.js"),
    ),
    (
        "playlist.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/playlist.js"),
    ),
    (
        "failures.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/failures.js"),
    ),
    (
        "order.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/order.js"),
    ),
    (
        "upload.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/upload.js"),
    ),
    (
        "manualupload.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/manualupload.js"),
    ),
    (
        "live.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/live.js"),
    ),
    (
        "feedcheck.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/feedcheck.js"),
    ),
    (
        "fileaddress.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/fileaddress.js"),
    ),
    (
        "breaks.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/breaks.js"),
    ),
    (
        "feeddelete.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/feeddelete.js"),
    ),
    (
        "apps.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/apps.js"),
    ),
    (
        "account.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/account.js"),
    ),
    (
        "signing.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/signing.js"),
    ),
    (
        "signer.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/signer.js"),
    ),
    (
        "name-keys.mjs",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/name-keys.mjs"),
    ),
    (
        "shell.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/shell.js"),
    ),
    (
        "cover.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/cover.js"),
    ),
    (
        "listing.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/listing.js"),
    ),
    (
        "explicit.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/explicit.js"),
    ),
    (
        "datetime.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/datetime.js"),
    ),
    (
        "assets.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/assets.js"),
    ),
    (
        "move.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/move.js"),
    ),
    (
        "duration.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/duration.js"),
    ),
    (
        "inbox.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/inbox.js"),
    ),
    (
        "inboxpage.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/inboxpage.js"),
    ),
    (
        "people.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/people.js"),
    ),
    (
        "peoplepages.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/peoplepages.js"),
    ),
    (
        "listkeys.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/listkeys.js"),
    ),
    (
        "feedfacts.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/feedfacts.js"),
    ),
    (
        "review.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/review.js"),
    ),
    (
        "roles.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/roles.js"),
    ),
    (
        "recipients.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/recipients.js"),
    ),
    (
        "builddate.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/builddate.js"),
    ),
    (
        "movelink.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/movelink.js"),
    ),
    (
        "releasemove.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/releasemove.js"),
    ),
    (
        "outsidecheck.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/outsidecheck.js"),
    ),
    (
        "collectionlist.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/collectionlist.js"),
    ),
    (
        "confirms.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/confirms.js"),
    ),
    (
        "casing.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/casing.js"),
    ),
    (
        "op3.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/op3.js"),
    ),
    (
        "credits.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/credits.js"),
    ),
    (
        "nostrkey.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/nostrkey.js"),
    ),
    (
        "artwork.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/artwork.js"),
    ),
    (
        "pickers.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/pickers.js"),
    ),
    (
        "fieldlist.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/fieldlist.js"),
    ),
    (
        "vaultlock.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vaultlock.js"),
    ),
    (
        "quietbar.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/quietbar.js"),
    ),
    (
        "uiscale.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/uiscale.js"),
    ),
    (
        "pages.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/pages.js"),
    ),
    (
        "filedrop.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/filedrop.js"),
    ),
    (
        "picker.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/picker.js"),
    ),
    (
        "media.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/media.js"),
    ),
    (
        "audio.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/audio.js"),
    ),
    (
        "addfeeds.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/addfeeds.js"),
    ),
    (
        "welcome.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/welcome.js"),
    ),
    (
        "hoststeps.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/hoststeps.js"),
    ),
    (
        "values.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/values.js"),
    ),
    (
        "theme.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/theme.js"),
    ),
    (
        "styles.css",
        "text/css; charset=utf-8",
        include_bytes!("../ui/styles.css"),
    ),
    (
        "vendor/htm-preact-standalone.module.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vendor/htm-preact-standalone.module.js"),
    ),
    (
        "vendor/fluent-bundle/ast.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vendor/fluent-bundle/ast.js"),
    ),
    (
        "vendor/fluent-bundle/builtins.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vendor/fluent-bundle/builtins.js"),
    ),
    (
        "vendor/fluent-bundle/bundle.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vendor/fluent-bundle/bundle.js"),
    ),
    (
        "vendor/fluent-bundle/index.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vendor/fluent-bundle/index.js"),
    ),
    (
        "vendor/fluent-bundle/memoizer.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vendor/fluent-bundle/memoizer.js"),
    ),
    (
        "vendor/fluent-bundle/resolver.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vendor/fluent-bundle/resolver.js"),
    ),
    (
        "vendor/fluent-bundle/resource.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vendor/fluent-bundle/resource.js"),
    ),
    (
        "vendor/fluent-bundle/scope.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vendor/fluent-bundle/scope.js"),
    ),
    (
        "vendor/fluent-bundle/types.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/vendor/fluent-bundle/types.js"),
    ),
    (
        "text.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../ui/text.js"),
    ),
    // The texts of the page (musicindex ADR 0162).
    (
        "texts/en.ftl",
        "text/plain; charset=utf-8",
        include_bytes!("../ui/texts/en.ftl"),
    ),
    (
        "assets/figtree-latin.woff2",
        "font/woff2",
        include_bytes!("../ui/assets/figtree-latin.woff2"),
    ),
    (
        "assets/figtree-latin-ext.woff2",
        "font/woff2",
        include_bytes!("../ui/assets/figtree-latin-ext.woff2"),
    ),
    (
        "assets/studio-icon-dark.svg",
        "image/svg+xml",
        include_bytes!("../ui/assets/studio-icon-dark.svg"),
    ),
    (
        "assets/studio-favicon.svg",
        "image/svg+xml",
        include_bytes!("../ui/assets/studio-favicon.svg"),
    ),
    (
        "assets/musicindex-lockup-horizontal.svg",
        "image/svg+xml",
        include_bytes!("../ui/assets/musicindex-lockup-horizontal.svg"),
    ),
    (
        "assets/studio-icon-192.png",
        "image/png",
        include_bytes!("../ui/assets/studio-icon-192.png"),
    ),
    (
        "assets/studio-icon-512.png",
        "image/png",
        include_bytes!("../ui/assets/studio-icon-512.png"),
    ),
    (
        "assets/studio-icon-maskable-512.png",
        "image/png",
        include_bytes!("../ui/assets/studio-icon-maskable-512.png"),
    ),
    (
        "assets/studio-apple-touch-icon.png",
        "image/png",
        include_bytes!("../ui/assets/studio-apple-touch-icon.png"),
    ),
    // The licenses of the vendored files.
    (
        "assets/Figtree-OFL.txt",
        "text/plain; charset=utf-8",
        include_bytes!("../ui/assets/Figtree-OFL.txt"),
    ),
    (
        "vendor/preact-LICENSE.txt",
        "text/plain; charset=utf-8",
        include_bytes!("../ui/vendor/preact-LICENSE.txt"),
    ),
    (
        "vendor/htm-LICENSE.txt",
        "text/plain; charset=utf-8",
        include_bytes!("../ui/vendor/htm-LICENSE.txt"),
    ),
    (
        "vendor/fluent-bundle-LICENSE.txt",
        "text/plain; charset=utf-8",
        include_bytes!("../ui/vendor/fluent-bundle-LICENSE.txt"),
    ),
];

/// The UI loads scripts, styles, fonts and frames only from Studio (ADR 0016,
/// ADR 0109 item 2). It loads images and audio from their `https` addresses
/// (ADR 0109 item 1). The policy makes the browser enforce this.
const SECURITY_HEADERS: [(header::HeaderName, &str); 2] = [
    (
        header::CONTENT_SECURITY_POLICY,
        "default-src 'self'; img-src 'self' data: https:; media-src 'self' https:; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
    ),
    (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
];

pub(crate) async fn index() -> Response {
    (
        SECURITY_HEADERS,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        include_str!("../ui/index.html"),
    )
        .into_response()
}

/// The web app manifest. The icons in it are UI files. It has no token and
/// no session, because the browser fetches it without credentials.
pub(crate) async fn manifest() -> Response {
    (
        SECURITY_HEADERS,
        [(header::CONTENT_TYPE, "application/manifest+json")],
        include_str!("../ui/manifest.webmanifest"),
    )
        .into_response()
}

pub(crate) async fn file(Path(path): Path<String>) -> Response {
    match FILES.iter().find(|(name, _, _)| *name == path) {
        Some((_, media_type, bytes)) => (
            SECURITY_HEADERS,
            [(header::CONTENT_TYPE, *media_type)],
            *bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// The UI file paths, for tests.
#[cfg(test)]
pub(crate) fn paths() -> impl Iterator<Item = &'static str> {
    FILES.iter().map(|(name, _, _)| *name)
}

/// The text UI files, for tests.
#[cfg(test)]
pub(crate) fn text_files() -> impl Iterator<Item = (&'static str, &'static str)> {
    let index = [
        ("index.html", include_str!("../ui/index.html")),
        (
            "manifest.webmanifest",
            include_str!("../ui/manifest.webmanifest"),
        ),
    ];
    index.into_iter().chain(
        FILES.iter().filter_map(|(name, _, bytes)| {
            std::str::from_utf8(bytes).ok().map(|text| (*name, text))
        }),
    )
}
