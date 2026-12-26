# Studio v1 Task 378: The Editor Module Gives Each Text From The Text File

Decisions: musicindex ADR 0162 (R-LANG-4, R-LANG-5 and R-LANG-8). Plan: [translation plan](../plans/translation-plan.md), packet 9.

This task moves the remaining texts of `editor.js` to `crates/api/ui/texts/en.ftl`. These texts have a value, a plural, an element or a part of a sentence. The English text does not change, except for the changes that the choices give.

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
3. A constant that holds a text becomes a function or a getter, because the texts load after the modules.
4. Code that compared a shown text compares an ID or a kind.
5. An address, a file name, a CSS class, a code and a value of a feed stay in the module.

## Acceptance Criteria

Mechanical:

- The old and the new form of each changed function give the same English text for each branch, each plural form and each role.
- The guard of the text files passes, and each Node test passes.
- No text of `editor.js` makes a plural by hand or joins parts of a sentence.

Visual:

- The shown texts of the editor pages are equal before and after the task, at 1280 px and at 390 px.

## Choices, Open For The Operator

Operator choice, 2026-12-25, main session. Each line is open for a reversal:

- After "Save all", one file shows as "1 file". Before, it was "1 files".
- A count of 1,000 or more gets the number form of the language (R-LANG-5).
- "Nostr" stays in the module, because it is a product name.
