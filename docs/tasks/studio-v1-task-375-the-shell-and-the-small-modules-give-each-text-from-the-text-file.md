# Studio v1 Task 375: The Shell And The Small Modules Give Each Text From The Text File

Decisions: musicindex ADR 0162 (R-LANG-4, R-LANG-5 and R-LANG-8). Plan: [translation plan](../plans/translation-plan.md), packet 6.

This task moves the remaining texts of the shell, the small shared modules, and the add, move, copy, delete and upload pages to `crates/api/ui/texts/en.ftl`. These texts have a value, a plural, an element or a part of a sentence. The English text does not change.

The modules `people.js`, `peoplepages.js`, `recipients.js`, `values.js`, `review.js`, `feedcheck.js`, `inbox.js`, `inboxpage.js`, `outsidecheck.js`, `writeresult.js`, `editor.js` and `app.js` are in packets 7 to 10.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text module | extend | crates/api/ui/text.js | `nameList` gives names as "A, B and C" in the page language. |
| English text file | extend | crates/api/ui/texts/en.ftl | The file gets the messages, and four shared messages for the role words. |
| Guard of the text files | extend | crates/api/ui-tests/text.test.mjs | It also counts a message that a different message uses. |
| Source with its shown texts | reuse | crates/api/ui-tests/shown.mjs | A test that searches a source for a text reads this form. |

## Work

1. Each sentence is one message with named values. A function that joined parts of a sentence selects a complete message.
2. A plural uses the plural selector. A role, a feed type or a state that changes a sentence uses a selector of the message.
3. A text that a module made when it loaded becomes a function or a getter.
4. Code that compares a shown text compares an ID, a kind or a state.
5. An address, a file name, a CSS class, a code and a value of a feed stay in the module.

## Acceptance Criteria

Mechanical:

- The old and the new form of each changed function give the same English text for each branch, each plural form and each role.
- The guard of the text files passes, and each Node test passes.
- No module of this packet makes a plural by hand or joins parts of a sentence.

Visual:

- The shown texts of the page group are equal before and after the task, at 1280 px and at 390 px.

## Choices, Open For The Operator

Operator choice, 2026-12-25, main session. Each line is open for a reversal:

- The role words are four shared messages (`role-word`, `role-noun`, `role-noun-a` and `role-nouns`). A translator can use one of them, or write the sentence for each role.
- The error of an empty required field gives the label of the field to the message. A translator can write a sentence with the full label, so the sentence needs no article.
- A count of 1,000 or more gets the number form of the language, for example "1,000 releases" (R-LANG-5).
- The buttons of a changed file address and the steps of a retirement have an ID. The page compares the ID and no shown text.
- A name that is not there gets a fallback text, for example "a removed file host" or "the library". A language with cases can need a complete sentence for each fallback.
- The walk tool waits for the API answers before each check (ADR 0376 item 145). Before, it examined some pages during their load.
