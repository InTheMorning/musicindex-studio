# Studio v1 Task 371: The Page Has One Text Module And One Language For Dates

Decisions: musicindex ADR 0162 (R-LANG-2 to R-LANG-5 and R-LANG-8), musicindex ADR 0163 R-DATE-1 and [ADR 0367](../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) item 7. Plan: [translation plan](../plans/translation-plan.md), packet 2.

This task adds the text module, the English text file, the guard and one language for the dates and the numbers. The texts of the date functions and the size functions move to the text file. The subsequent packets move the other texts.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Fluent for JavaScript | new | crates/api/ui/vendor/fluent-bundle/ | Searched crates/api/ui/vendor and `../musicindex-lib`. No module there reads Fluent in a browser. The copy is `@fluent/bundle` 0.19.1. |
| Text module | new | crates/api/ui/text.js | Searched crates/api/ui. No module gives a text for a key. |
| Dates | extend | crates/api/ui/datetime.js | The functions use the page language. The clock times of the pages come here. |
| Size and day of a file | extend | crates/api/ui/assets.js | `sizeText` uses the number form of the language. |
| UI files in the binary | extend | crates/api/src/ui.rs | The table gets the new files and the type of a Fluent file. |
| Commit gate | extend | tools/gate.sh | The Node test command loads the English texts. |

## Work

1. Add the nine files of the folder `esm` with no change, and the Apache-2.0 license.
2. Add `text.js`, `texts/en.ftl`, `ui-tests/texts.mjs` and `ui-tests/text.test.mjs`.
3. `app.js` loads the text files before the first render. It sets the `lang` attribute of the page. A failed load shows a message with **Try Again**.
4. Each API request sends the page language in `Accept-Language`.
5. Each date, clock time, list and number uses the page language. One function in `datetime.js` gives a clock time.
6. The Node test command gets `--import` in `tools/gate.sh`, `ci.yml` and `desktop-release.yml`.
7. ADR 0367 item 7 names the second vendored module.

## Acceptance Criteria

Mechanical:

- The guard fails on a key with no English text, a text with no use, a key that occurs two times and a computed key.
- The guard fails when a language file has no text for an English key. It permits a region file with only the differences.
- A test gives the plural of 0, 1, 2 and 1,000 in English, and of 0, 1 and 2 in French.
- A test finds no date, list or number format in the UI files that uses the language of the system.
- With the browser languages `de` and `en-GB`, the page uses `en-GB` for its dates and its API requests.

Visual:

- The pages with dates and sizes show the same layout at 1280 px and 390 px, in dark and light.

## Choices, Open For The Operator

Operator choice, 2026-12-25, main session. Each line is open for a reversal:

- The page uses English dates and numbers when the browser has no language with a text file. Before, these dates used the system language.
- A clock time has the hour with no zero before it, such as "2:05 PM". The dates with a time had this form before.
- The day of a file removal uses the date form of the other pages: "Nov 8, 2026" and not "8 November" (musicindex ADR 0163 R-DATE-1).
- The editor uses the size function of Settings. A file of 1 GB or more shows its size in GB and not in MB. A whole size of 10 or more has no decimal, such as "10 MB".
- A size of an exact half of the last decimal rounds up. The sheet that copies a release shows 1,150,000 bytes as 1.2 MB and not as 1.1 MB.
- A count of 1,000 or more shows with a group sign.
- The texts have no Unicode isolation marks around a value. The marks are necessary only for a language with a different text direction.
- A failed load of the texts shows an English message in the code, because no text file is available then.
