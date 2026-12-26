# Studio Translation Plan

- Owner of the rules: musicindex ADR 0162. This plan makes no rule.
- The state of each packet is in its task file.
- Size, counted by a script at `6789f08`: approximately 3,500 different texts in the UI files and 300 shown texts in the core. Approximately 15 of each 100 candidates are not texts.

## Goal

Each text that Studio owns is one Fluent message. English is the only language until all packets are complete.
Then Studio can add the French file with no code change.

## Choices, Open For The Operator

Orchestrator choices of 2026-12-25:

1. The core gives its sentences in the language of the request, from Fluent files in Rust (musicindex `8ec300a`).
2. A message below "Details" stays in English as a cause.
3. The work goes in packets by page group. The date functions, the number functions and the plurals are first.
4. No French release occurs before all packets are complete. The operator examines each French text.

Choices of this plan:

5. The page uses `@fluent/bundle` 0.19.1 (Apache-2.0). It is a copy of the nine files of its folder `esm`, with no
   change and no dependency. The size is 45 KB. The rules of ADR 0367 item 7 apply to the copy.
6. One new module `crates/api/ui/text.js` has the function `t(key, values)`. It has no Preact and no browser state.
   The start of the page gives it the language and the texts. A model module calls `t` when it makes a text, not
   when the module loads.
7. The UI texts are in `crates/api/ui/texts/en.ftl`. The core texts are in `crates/core/texts/en.ftl`.
8. The Node tests load `en.ftl` through one import file. The test command in `tools/gate.sh`, `ci.yml` and
   `desktop-release.yml` gets the option `--import`.
9. The page sends its language in the header `Accept-Language` of each API request. It contains the full tag of the
   labels. Thus the server gets one tag and not the list of the browser.
10. The tray and the window of the desktop app use the language of the system.
11. Packet 5 moves the simple texts of all pages in one step. The packets by page group then have only the
    texts that need an edit by hand.
12. Packet 5 goes before packet 4, because its script uses the text positions of the present source.

## Packets

| Packet | Content | Check |
| --- | --- | --- |
| 1 | Pin `7bfe14a` of musicindex-lib. Each text call gets the language of the request. | The API gives the same English texts. |
| 2 | The vendored module, `text.js`, the loader and the guard. The date, number and duration functions use the page language. ADR 0367 item 7 changes. | The guard fails on an absent key. The walk shows the same texts. |
| 3 | The core texts: feed check, Inbox, Review and the other shown texts (approximately 297). | A core test compares the texts with the current English texts. |
| 4 | `error.text`: the server gives each shown error in the language of the request (task 374). The pages show it, or the step of the code. The English message shows only below "Details". | A guard finds a page that shows the message of an error. A core test finds an absent key. |
| 5 | Each complete UI text with no value, in all modules (approximately 3,400 places). A script moves them. | A script puts the English texts back into the source and compares it with the old source. Full walk. |
| 6 | The remaining texts of the shell, the small shared modules, and the add, move, copy, delete and upload pages. | Walk of the page group |
| 7 | The remaining texts of `people.js`, `peoplepages.js`, `recipients.js` and `values.js`. | Walk of the page group |
| 8 | The remaining texts of the Review, Feed Check and Inbox modules, and of `writeresult.js`, `outsidecheck.js` and `confirms.js`. | Walk of the page group |
| 9 | The remaining texts of `editor.js`. | Walk of the page group |
| 10 | The remaining texts of `app.js`, and the desktop tray. | Full fit walk, and a walk with a test language |

The remaining texts have a value, a plural, an element or a part of a sentence. They need an edit by hand.
There are approximately 1,000 of them. The test language changes each letter of each message, so a walk shows
each text that is not in the file.

## Rules For Each Packet

- One sentence is one message with named values (R-LANG-4).
- A plural uses the plural selector of Fluent.
- The English text does not change. A text change is a different commit.
- A test that searches a UI source file for a text reads the source with its English texts put back.
- A guard finds a key with no message and a message with no use.
- A walk compares each page of the group before and after the packet. The shown texts must be equal.

## Questions To Answer During The Work

- A core sentence with a date goes to the orchestrator before a change.
- `tools/control-labels.json` has English labels. The walk opens the page in English.
- A text in the browser storage or in the collection database keeps its language.

## Operator Choices Of 2026-12-26

- Credit roles: each app shows the names of the roles and groups in the language of the reader. The feed value stays
  the English word of the taxonomy (musicindex ADR 0162 R-LANG-10, ADR 0378 items 14 and 15).
- Stored names: Studio translates "Main collection" and "Temporary area" when it shows them. This applies only while
  the stored name is the unchanged default. A name that the user changed shows as stored. The choice covers only
  these two names.
- Listed roles in English: each place shows the name of the list, for example "Vocalist" for `vocalist`
  (R-LANG-10 item 4). A role that is not in the list shows as the feed gives it.
- French role names: a neutral form such as "Vocaliste", or the two forms such as "Invité / Invitée" (R-LANG-10
  item 9).

Task 381 builds the first three choices. This work stays open:

- The neutral French names wait for a new pin of musicindex-lib. Some names become longer. Thus the role menus get a fit
  check in French after the pin.
- [Finding 242](../reviews/2026-11-23-ui-findings.md) needs a correction before the first French page file.
