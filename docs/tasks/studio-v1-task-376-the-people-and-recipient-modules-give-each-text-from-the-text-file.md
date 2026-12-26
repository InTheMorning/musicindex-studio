# Studio v1 Task 376: The People And Recipient Modules Give Each Text From The Text File

Decisions: musicindex ADR 0162 (R-LANG-4, R-LANG-5 and R-LANG-8). Plan: [translation plan](../plans/translation-plan.md), packet 7.

This task moves the remaining texts of `people.js`, `peoplepages.js`, `recipients.js` and `values.js` to `crates/api/ui/texts/en.ftl`. These texts have a value, a plural, an element or a part of a sentence. The English text does not change, except for the changes that the choices give.

The task also moves the texts of `addressrow.js` and `pickers.js` that the two groups share.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text module | reuse | crates/api/ui/text.js | It gives messages, name lists and messages with elements. |
| English text file | extend | crates/api/ui/texts/en.ftl | The file gets the messages. |
| Guard of the text files | reuse | crates/api/ui-tests/text.test.mjs | It finds an absent key and a message with no use. |
| Source with its shown texts | reuse | crates/api/ui-tests/shown.mjs | A test that searches a source for a text reads this form. |

## Work

1. Each sentence is one message with named values. A function that joined parts of a sentence selects a complete message.
2. A plural uses the plural selector. A role, a feed type or a state that changes a sentence uses a selector of the message.
3. A text that a module made when it loaded becomes a function or a getter.
4. Code that compares a shown label, such as "LNURL address", compares a type, a kind or a role.
5. Code that changes the letter case of a translated text, or splits it, uses a message for each form.
6. An address, a file name, a CSS class, a code and a value of a feed stay in the module.

## Acceptance Criteria

Mechanical:

- The old and the new form of each changed function give the same English text for each branch, each plural form and each role.
- The guard of the text files passes, and each Node test passes.
- No module of this packet makes a plural by hand or joins parts of a sentence.

Visual:

- The shown texts of the page group are equal before and after the task, at 1280 px and at 390 px.

## Choices, Open For The Operator

Operator choice, 2026-12-25, main session. Each line is open for a reversal:

- The source line of a value says "publisher feed" for a feed with the role `hosting` (ADR 0383). Before, it said "hosting feed".
- The line for a credit with a different picture and a different information address says "differ". Before, it said "differs".
- A place in People has a code for its type (`playlist`, `podcast`, `person`, `label`, `artist` or `release`). The messages select the word from the code.
- A count of 1,000 or more gets the number form of the language (R-LANG-5).
- The notice of a failed load gets a noun phrase such as "the wallets" from the page. Packet 10 changes this notice, because its component is in `app.js`.
- The word for a role in a wallet feed comes from the label that the API gives. The API gives no code for this role.
- Three messages get a phrase as a value: `people-pays-the-address`, the messages of `people-correct-place` and `recipients-studio-found-this-address`. A language with cases can need complete sentences there.
