//! The language of the texts of the desktop app: the language of the system
//! (musicindex ADR 0162 R-LANG-3).

use std::sync::LazyLock;

use studio_core::text::{Language, first_language};

/// The app reads the languages of the system one time, at the first text. A
/// test gets English, so that each computer gives the same result.
static LANGUAGE: LazyLock<Language> = LazyLock::new(|| {
    if cfg!(test) {
        Language::En
    } else {
        first_language(sys_locale::get_locales())
    }
});

/// The language of each title, message, button and tray item.
#[must_use]
pub fn language() -> Language {
    *LANGUAGE
}
