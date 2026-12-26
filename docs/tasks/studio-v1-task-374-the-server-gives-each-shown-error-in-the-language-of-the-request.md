# Studio v1 Task 374: The Server Gives Each Shown Error In The Language Of The Request

Decisions: musicindex ADR 0162 (R-LANG-4, R-LANG-7 and R-LANG-8), [ADR 0367](../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md). Plan: [translation plan](../plans/translation-plan.md), packet 4.

Before this task, some places of the UI showed the English message of an API error outside "Details". Three places read a word of that message to find a field. This task gives each such error a text of the text file, and it removes the reads.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text function of the core | extend | crates/core/src/text.rs | It gets the type `Message`: an English text, and an optional key with its values. |
| English text file of the core | extend | crates/core/texts/en.ftl | Each shown error gets one message. |
| Guard of the core texts | extend | crates/core/tests/texts.rs | It must read the key of a `Message` also. |
| Language of the request | reuse | crates/api/src/language.rs | `RequestLanguage` gives the language. |
| API error | extend | crates/api/src/error.rs | The answer gets `error.text`. |
| Steps of the errors | extend | crates/api/ui/errors.js | `errorLine` and `noticeParts` show `error.text`. |

## Work

1. Each error type of the core keeps a `Message` in place of a `String`. A plain text stays English and has no key. A conversion between two error types keeps the key and the values.
2. The answer of an error with a key has `error.text` in the language of the request. `error.message` stays English, for "Details" and for the logs.
3. The UI shows `error.text`. With no `error.text`, it shows the step of the code, or the general step. It shows `error.message` only below "Details".
4. An error of a form field gives `details.field`. An import error gives `details.cause`. The UI reads these values and no English word.
5. A place where any error can arrive shows a general sentence, and `error.message` goes below "Details".
6. Each common code with no text in `errors.js` gets a sentence that tells the user the next step.
7. A success answer with a shown English sentence, such as the plan of a backup, gives the sentence in the language of the request.

## Acceptance Criteria

Mechanical:

- An error with a key gives `error.text`, and its `error.message` is the English text. An error with no key gives no `error.text`.
- A core error that becomes an API error through a pipeline or publisher error keeps its key.
- A guard finds a UI module that shows the message of an error outside "Details".
- No UI module compares a word of the message of an error.
- The guard of the core texts reads each key of a `Message`.

Visual:

- A form error, an import error and a write error show a full sentence at 1280 px and at 390 px.

## Choices, Open For The Operator

- The text of the server shows in place of the step of the code, because it names the cause. For a path or an address, the step also shows after the text.
- The error `service_error` has no text for an HTTP status. The page gives the step, and "Details" gives the address and the status.
- A failed check of the public addresses after a write names each address and its HTTP status in the text.
- The text of the warning `keyring_not_saved` is the heading of its notice. The page then shows the step of [ADR 0362](../adr/0362-vault-and-keys.md) item 35.
- The error `index_holds_feed` has one text for each state of the feed in Music Index. The text gives the next step.
- The error `stale_revision` says that the page changed in a different place. The English text was "The draft changed after Studio read it."
- A changed host key error tells the user to select **Check the Connection** and to accept the new key.
- The texts say "on this file host" and "desktop app". Before, some said "in this file host" and "desktop shell".
- The refusal of a folder with other feeds is one message that lists the titles.
- The error `archive_invalid` keeps its cause in `details.cause`. Its message has no code word at the start.
- An Inbox contact that Studio cannot read gives a sentence in `error` and the English cause in `cause`.
- A move into the library gives the title of each feed that did not move.

These limits stay:

- A release or a page with no title has its English name in the text of `role_taken`.
- The cause from a file host or from a code library stays English and shows only below "Details".
- Some texts state only the fact, because the code gives no clear next step. Examples are `error-hosted-guid`, `error-move-guid` and `error-release-no-folder`.
