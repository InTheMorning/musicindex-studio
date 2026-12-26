# Studio v1 Task 379: The Main Module Gives Each Text From The Text File

Decisions: musicindex ADR 0162 (R-LANG-4, R-LANG-5 and R-LANG-8). Plan: [translation plan](../plans/translation-plan.md), packet 10.

This task moves the remaining texts of `app.js` to `crates/api/ui/texts/en.ftl`. These texts have a value, a plural, an element or a part of a sentence. The English text does not change, except for the changes that the choices give.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text module | reuse | crates/api/ui/text.js | It gives messages, name lists and messages with elements. |
| English text file | extend | crates/api/ui/texts/en.ftl | The file gets the messages. |
| Guard of the text files | reuse | crates/api/ui-tests/text.test.mjs | It finds an absent key and a message with no use. |
| Source with its shown texts | reuse | crates/api/ui-tests/shown.mjs | A test that searches a source for a text reads this form. |

## Work

1. Each sentence is one message with named values. A sentence with a part under a condition has complete messages or a selector.
2. A plural uses the plural selector. A role, a feed type or a state that changes a sentence uses a selector of the message.
3. A component that got a part of a sentence gets a code. This applies to `LoadErrorNotice` and to the fields of a secret.
4. A constant that holds a text becomes a function or a getter, because the texts load after the modules.
5. An address, a file name, a CSS class, a code and a value of a feed stay in the module.
6. The text for a failed load of the text file stays in the module, in English.

## Acceptance Criteria

Mechanical:

- The old and the new form of each changed function give the same English text for each branch, each plural form and each role.
- The guard of the text files passes, and each Node test passes.
- No text of `app.js` makes a plural by hand or joins parts of a sentence.

Visual:

- The shown texts of each page are equal before and after the task, at 1280 px and at 390 px.

## Choices, Open For The Operator

Operator choice, 2026-12-26, main session. Each line is open for a reversal:

- A count or a byte count of 1,000 or more gets the number form of the language (R-LANG-5), for example "1,234 bytes".
- With no selected backup file, the button "Import Backups" has one space between its words in the source. Before, it had two, and a browser showed one.
- The hidden word after a count on Overview ("releases") is its own message, because the count is a separate element.
