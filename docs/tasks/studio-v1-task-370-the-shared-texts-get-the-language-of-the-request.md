# Studio v1 Task 370: The Shared Texts Get The Language Of The Request

Decisions: musicindex ADR 0162 (R-LANG-1, R-LANG-3, R-LANG-4 and R-LANG-7) and [ADR 0374](../adr/0374-interface-components.md). Plan: [translation plan](../plans/translation-plan.md), packet 1.

Studio gives some sentences of musicindex-lib: the words of a link state, the role words, the search notes and the field list of the search. At `7bfe14a`, these functions take a language. This task gives them the language of the request. The page asks for English until each text of Studio has a message.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Language of a text | reuse | Cargo.toml | `musicindex-language` of musicindex-lib gives `Language` and `from_tag`. |
| Words of a link state | extend | crates/core/src/link_state.rs | `LinkStateWords::new` takes a language. |
| Role words | extend | crates/core/src/publisher.rs | `role_kind` and `role_label` take a language. |
| Search notes and field list | extend | crates/core/src/musicindex.rs | The callers of musicindex-search take a language. |
| Rows of the Inbox | extend | crates/core/src/inbox.rs | The functions that make a shown row take a language. |
| Request language | new | crates/api/src/language.rs | Searched crates/api/src, crates/server/src and `../musicindex-lib`. No extractor reads `Accept-Language`. |
| Requests of the page | extend | crates/api/ui/app.js | `api` sends the tag of the page language. |

## Work

1. Move each musicindex-lib pin to `7bfe14a0ccd77752da2276760314295462f42815`. Add `musicindex-language` to `studio-core` and `studio-api` with the same pin.
2. Pass `Language` as a parameter from the route to each function that makes a shown text. Use no global value and no thread value.
3. Add an extractor for `Accept-Language` in `studio-api`. It uses the first tag. An absent or incorrect header gives English.
4. The page sends `Accept-Language: en` with each API request, because its own texts are in English.
5. A text that goes into the collection database, a feed, a log line or an outgoing message stays in English.

Operator choice, 2026-12-25, main session: the view of the Inbox makes the kind word of each row again from the current collection. When the user removes a feed from the collection, the word can change before the next refresh.

## Acceptance Criteria

Mechanical:

- Each core test and each API test that gives an English text passes with no change of the text.
- An API test asks for the field list with `fr-CA` and gets the French description of musicindex-lib. The same request with no header gets English.
- A core test gives the French words of a link state.
- A Node test finds no request of the UI files that goes around the header of the page language.
- No stored value changes when the language of the request changes. A core test reads the outgoing rows after a view in French.

Visual: none. The shown texts do not change.
