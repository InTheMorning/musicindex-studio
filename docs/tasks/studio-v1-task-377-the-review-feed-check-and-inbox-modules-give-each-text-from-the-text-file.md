# Studio v1 Task 377: The Review, Feed Check And Inbox Modules Give Each Text From The Text File

Decisions: musicindex ADR 0162 (R-LANG-4, R-LANG-5 and R-LANG-8). Plan: [translation plan](../plans/translation-plan.md), packet 8.

This task moves the remaining texts of `review.js`, `writeresult.js`, `confirms.js`, `feedcheck.js`, `outsidecheck.js`, `inbox.js` and `inboxpage.js` to `crates/api/ui/texts/en.ftl`. These texts have a value, a plural, an element or a part of a sentence. The English text does not change, except for the changes that the choices give.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text module | reuse | crates/api/ui/text.js | It gives messages, name lists and messages with elements. |
| English text file | extend | crates/api/ui/texts/en.ftl | The file gets the messages. |
| Code of a feed type | extend | crates/api/ui/writeresult.js | `typeCode` gives the code, and `typeWord` gives the word. `releaseCode` of `people.js` gives different types for some feeds. |
| Guard of the text files | reuse | crates/api/ui-tests/text.test.mjs | It finds an absent key and a message with no use. |
| Source with its shown texts | reuse | crates/api/ui-tests/shown.mjs | A test that searches a source for a text reads this form. |

## Work

1. Each sentence is one message with named values. A function that joined parts of a sentence selects a complete message.
2. A plural uses the plural selector. A role, a feed type or a state that changes a sentence uses a selector of the message.
3. The word for a changed field has two forms: a label, and a form for the middle of a sentence. A message selects each form by the key of the field.
4. The buttons of the notice for an outside change have an ID. The page compares the ID and no shown text.
5. An address, a file name, a CSS class, a code and a value of a feed stay in the module. The word `CHANGE` that the user types stays the same in each language.

## Acceptance Criteria

Mechanical:

- The old and the new form of each changed function give the same English text for each branch, each plural form and each role.
- The guard of the text files passes, and each Node test passes.
- No module of this packet makes a plural by hand or joins parts of a sentence.

Visual:

- The shown texts of the page group are equal before and after the task, at 1280 px and at 390 px.

## Choices, Open For The Operator

Operator choice, 2026-12-25, main session. Each line is open for a reversal:

- The summary of a changed `id` says "ID". Before, it said "iD".
- The button of the Inbox sheet says "Accept 1 Link" for one link. Before, it said "Accept 1 Links".
- A fold of Review with one name says "Show the 1 credit" or "Show the 1 entry". Before, it had the plural form.
- A count of 1,000 or more gets the number form of the language (R-LANG-5).
- A person feed that was never written has the word "Feed" in "Discard the Feed…", as before.
- The status of a live item in Review stays the value of the feed, such as `pending`.
- The label of a changed field is one message with a variant for each key. A test compares the variants with the keys of the core.
