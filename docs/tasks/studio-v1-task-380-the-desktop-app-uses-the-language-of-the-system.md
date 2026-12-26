# Studio v1 Task 380: The Desktop App Uses The Language Of The System

Decisions: musicindex ADR 0162 (R-LANG-3, R-LANG-4, R-LANG-7 and R-LANG-8), [ADR 0376](../adr/0376-shell-navigation-and-page-fit.md) items 103 to 134. Plan: [translation plan](../plans/translation-plan.md), packet 10.

This task moves the texts of the tray, the dialogs and the start errors of the desktop app to the Fluent file of the core. A walk with a test language then finds each text of Studio that is not in a text file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text module of the core | extend | crates/core/src/text.rs | It gets the selection of the first language with texts. |
| English text file of the core | extend | crates/core/texts/en.ftl | The file gets the messages. |
| Guard of the core texts | extend | crates/core/tests/texts.rs | It also reads the code of the desktop app. |
| Rule of "Quit" | extend | crates/desktop-app/src/quit.rs | Its words come from the text file. |
| Languages of the system | new | crates/desktop-app/src/language.rs | Searched `../musicindex-lib` and `crates/`. No component reads the languages of the system. HitIt uses the crate `sys-locale` for it. |

## Work

1. The crate `sys-locale` gives the languages of the system. The first language with a text file applies, else English.
2. The titles, messages, buttons and tray items come from messages. The product name stays in the code.
3. The dialogs compare the selected button with the words of the selected language.
4. A start error is one message with the English cause as a value.
5. A line for the terminal or the log stays in English (R-LANG-7).
6. The walk with the test language and the review found texts of the core that did not come from the text file.
   Examples are the statement of a person feed, the names of the source pages and the places of an incorrect address.
   Each text is now in the language of the request.
7. The copy form uses the percent function of `musicindex-lib`. The local copy of its rule is deleted.

## Acceptance Criteria

Mechanical:

- The Rust tests compare each title, button and tray word with the English text of today.
- A test proves the selection: an unknown language, then a known one, gives the known one. An empty list gives English.
- The guard of the core texts reads the desktop app, and it passes.

Visual:

- The tray menu, the question at the first close and the dialog at "Quit" show the same English texts.
- The walk with the test language shows no text of Studio in plain letters. The content of a feed, a name, an address and a cause below "Details" are not texts of Studio.

## Choices, Open For The Operator

Operator choice, 2026-12-26, main session. Each line is open for a reversal:

- The first language of the system that has a text file applies. With no such language, the app uses English.
- An error of the window build now starts with "Studio could not start.".
- The lines for the terminal stay in English.
- On Linux, the tray and the page read the language from different sources. Thus they can select different languages when `LANGUAGE` and `LANG` differ. No test examined this in WebKitGTK.
- The collection keeps the statement of a person feed in the language that the user read.
- The page shows "Loading Studio…" in English, because it shows this text before the text file loads.
- An error about a file with no record can have the name of an untitled feed in the selected language below "Details".
