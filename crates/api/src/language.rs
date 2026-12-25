//! The language of one request (musicindex ADR 0162 R-LANG-7).
//!
//! A handler that gives a shown text takes [`RequestLanguage`]. It passes the
//! language as a parameter to each function that makes such a text.

use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::http::request::Parts;
use musicindex_language::Language;

/// The language of the first tag of `Accept-Language`. It is English when the
/// header is absent, empty or not ASCII.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RequestLanguage(pub Language);

impl<S: Sync> FromRequestParts<S> for RequestLanguage {
    type Rejection = Infallible;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let tag = parts
            .headers
            .get(ACCEPT_LANGUAGE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split([',', ';']).next())
            .map_or("", str::trim);
        std::future::ready(Ok(Self(Language::from_tag(tag))))
    }
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderValue, Request};

    use super::*;

    async fn language_of(header: Option<HeaderValue>) -> Language {
        let mut request = Request::new(());
        if let Some(value) = header {
            request.headers_mut().insert(ACCEPT_LANGUAGE, value);
        }
        let (mut parts, ()) = request.into_parts();
        let Ok(RequestLanguage(language)) =
            RequestLanguage::from_request_parts(&mut parts, &()).await;
        language
    }

    async fn of(text: &'static str) -> Language {
        language_of(Some(HeaderValue::from_static(text))).await
    }

    #[tokio::test]
    async fn the_first_tag_gives_the_language() {
        assert_eq!(of("fr-CA").await, Language::FrCa);
        assert_eq!(of("fr-FR,en;q=0.8").await, Language::Fr);
        assert_eq!(of(" fr ;q=0.9, en").await, Language::Fr);
        assert_eq!(of("en,fr-CA").await, Language::En);
    }

    #[tokio::test]
    async fn an_absent_or_incorrect_header_gives_english() {
        assert_eq!(language_of(None).await, Language::En);
        assert_eq!(of("").await, Language::En);
        assert_eq!(of("*").await, Language::En);
        let not_ascii = HeaderValue::from_bytes(b"fr\xff").expect("a header value");
        assert_eq!(language_of(Some(not_ascii)).await, Language::En);
    }
}
