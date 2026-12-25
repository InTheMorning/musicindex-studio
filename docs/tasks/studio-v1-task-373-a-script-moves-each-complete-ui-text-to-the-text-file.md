# Studio v1 Task 373: A Script Moves Each Complete UI Text To The Text File

Decisions: musicindex ADR 0162 (R-LANG-1, R-LANG-4 and R-LANG-8). Plan: [translation plan](../plans/translation-plan.md), packet 5.

This task moves each UI text that is complete and has no value from the UI modules to `crates/api/ui/texts/en.ftl`. A script does the move. The shown texts do not change. The subsequent packets move the texts with a value, a plural, an element or a part of a sentence.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text module | reuse | crates/api/ui/text.js | `t(key)` gives each text. |
| English text file | extend | crates/api/ui/texts/en.ftl | The file gets one group for each module. |
| Guard of the text files | reuse | crates/api/ui-tests/text.test.mjs | It finds an absent key, a key with no use and a computed key. |
| Source with its shown texts | new | crates/api/ui-tests/shown.mjs | Searched crates/api/ui-tests. No helper puts the English texts back into a source. |

## Work

1. The script moves each complete text with no value. It makes each key from the module name and the first words of the text.
2. A text in a table that the module makes when it loads becomes a getter. Thus the page reads the text only when it shows it.
3. A local name `t` that hides the text function gets a different name.
4. `shown.mjs` puts the English texts back into the source. Each test that searches a UI module for a text reads this form.
5. A text stays in the module when the code compares it, stores it, sends it to the server or joins it into a sentence.
6. A technical value stays in the module. Examples are an example address, a media query, a file name and a product name.
7. The message of a failed text load stays in the module in English, because the page then has no texts.

## Acceptance Criteria

Mechanical:

- With the English texts put back, each module is equal to its source before this task. Only the type of quotation mark can be different.
- The guard of the text files passes.
- A test fails when the message of a failed text load comes from the text file.
- The number of Node tests does not decrease, and each test passes.

Visual:

- The full fit walk (each page and each sheet, at 1280, 761 and 390 px) shows the same texts as before.
- The UI gate finds no new fault.

## Choices, Open For The Operator

Operator choice, 2026-12-25, main session. Each line is open for a reversal:

- A script makes the keys. A key contains words of the English text, such as `welcome-add-a-label`. It stays the same when the English text changes.
- Two modules with the same text have two keys. A translator can then give each place its own word.
