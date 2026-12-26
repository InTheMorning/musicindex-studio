//! The two names that Studio gives without a question to the user.
//!
//! The collection keeps the English name. The API gives the name in the
//! language of the request, only while it is the unchanged default. A name
//! that the user changed shows as stored (translation plan, operator choice
//! of 2026-12-26).

use crate::text::{self, Language};

/// A name that Studio gives without a question to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultName {
    /// The first collection.
    MainCollection,
    /// The temporary area of a server.
    TemporaryArea,
}

impl DefaultName {
    /// The name as Studio stores it.
    #[must_use]
    pub const fn stored(self) -> &'static str {
        match self {
            Self::MainCollection => "Main collection",
            Self::TemporaryArea => "Temporary area",
        }
    }

    fn text(self, language: Language) -> String {
        match self {
            Self::MainCollection => text::text(language, "name-main-collection", &[]),
            Self::TemporaryArea => text::text(language, "name-temporary-area", &[]),
        }
    }

    /// The name to show for the stored name `name`.
    #[must_use]
    pub fn shown(self, name: &str, language: Language) -> String {
        if name == self.stored() {
            self.text(language)
        } else {
            name.to_owned()
        }
    }

    /// The name to store for the text `entered` of a form. A form starts with
    /// the shown name, so a save with no change keeps the default name.
    #[must_use]
    pub fn to_store(self, entered: &str, language: Language) -> String {
        if entered.trim() == self.text(language) {
            self.stored().to_owned()
        } else {
            entered.to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_default_name_has_a_text_and_a_changed_name_stays() {
        for name in [DefaultName::MainCollection, DefaultName::TemporaryArea] {
            assert_eq!(name.shown(name.stored(), Language::En), name.stored());
            assert_eq!(name.shown("My area", Language::Fr), "My area");
            let shown = name.shown(name.stored(), Language::Fr);
            assert_eq!(
                name.to_store(&format!(" {shown} "), Language::Fr),
                name.stored(),
                "translation plan, operator choice of 2026-12-26: a save of the shown name must \
                 keep the default name. Fix DefaultName::to_store."
            );
            assert_eq!(name.to_store("My area", Language::Fr), "My area");
        }
    }
}
