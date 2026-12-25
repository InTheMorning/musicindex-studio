# Studio v1 Task 372: The Core Gives Its Sentences In The Language Of The Request

Decisions: musicindex ADR 0162 (R-LANG-3, R-LANG-4, R-LANG-7 and R-LANG-8). Plan: [translation plan](../plans/translation-plan.md), packet 3.

This task moves the shown sentences of the core and of the API from the Rust code to one Fluent file. English stays the only language. No English text changes.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Language and number form | reuse | crates/api/src/language.rs | `RequestLanguage` gives the `Language` of the shared crate. Its `number_formatter` gives the number signs. |
| Text module of the core | new | crates/core/src/text.rs | Searched crates/core/src and the crate `musicindex-language`. The shared crate has only the messages of the shared file, and it gives no function for the file of a client. |
| Guard of the text files | new | crates/core/tests/texts.rs | Searched crates/core/tests. The Node guard reads only the UI files. |
| Feed check | extend | crates/core/src/feed_check.rs | Its functions get the language as a parameter. |
| Inbox | extend | crates/core/src/inbox.rs | The view has the language already. Its sentences do not use it. |

## Work

1. Add `text.rs`, `crates/core/texts/en.ftl` and the guard.
2. Part a: the feed check, the places of the address fields and of the key fields, the missing files, and the lines of Review.
3. Part b: the Inbox and its requests.
4. Part c: the texts of live shows, streams, the host test, the host layout, the backup and a folder move. It also has the names of a feed and a track with no title.

These texts stay in the code:

- The message of an API error. The page shows it below "Details" (musicindex ADR 0162 R-LANG-4 item 4). Packet 4 gives the titles.
- A text that Studio writes into a feed, a file, an event or a message to a different person.
- A log line and a text of the terminal.

## Constraints

- A function that makes a shown text gets `language: Language` as a parameter. No function reads the language from a global value.
- The code gives each key as a text in quotes in the call. Thus the guard finds it.
- One sentence is one message with named values. The code does not join parts of a sentence.
- The code makes no decision from a shown text.
- The position of a track is a text and not a count. Thus the English text of a position of 1000 or more does not change.
- A stored value stays without a language. Studio makes its text when it reads the value.

## Acceptance Criteria

Mechanical:

- The guard fails on a key with no English text, a text with no use and a key that occurs two times.
- The guard fails on a computed key and on a message that Fluent cannot read.
- The guard fails when a language file has no text for an English key, or names a different value.
- A message of a language file that Fluent cannot complete gives the English text.
- The tests of the core and of the API pass. Their expected English texts do not change.
- The two texts of a feed with 1 file and with 2 files come from one message with a plural.
- An API test with the header `fr` gives the English text for each message with no French text.

Visual:

- None. The walk of packet 8 compares the pages that show these texts.

## Choices, Open For The Operator

Operator choice, 2026-12-25, main session. Each line is open for a reversal:

- The Inbox shows "Untitled feed" for a feed with an empty title. Before, the title was missing in the sentence.
- **Accept** writes a link with no title when the other feed has no title. Before, Studio wrote "Untitled feed" into the feed of the user.
- The request to a different person stays in English, because Studio does not know the language of that person.
- An old row of a person feed has no name of the credit. Its sentence shows the title of the person feed.
- A count of 1000 or more now has a thousands separator, for example "5,000 files" in the warning of a backup.
- The warning and the suggestions about a passphrase come from the text file of Studio. Before, a Rust library gave them.
- The text that the user confirms before a person feed stays in English, because the collection keeps the exact text.
- The cause of a stopped announcement stays in English, because the queue keeps it.
- A stored host test keeps its English texts for an older version of Studio. It also keeps the facts that give each text.
