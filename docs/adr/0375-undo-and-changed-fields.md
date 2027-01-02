# ADR 0375: Undo And Changed Fields

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0227](../archive/adr/0227-undo-and-redo.md), Undo and redo.
- Supersedes: [ADR 0228](../archive/adr/0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md), Undo in the bar and the rc.28 findings.
- Supersedes: [ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md), People proposals and changed fields.
- Supersedes: [ADR 0301](../archive/adr/0301-a-changed-field-has-an-undo-button.md), Undo for a changed field.
- Supersedes: [ADR 0320](../archive/adr/0320-the-undo-of-a-delete-is-in-the-top-row-of-the-bar.md), Delete undo in the top row.

## Context

Studio has undo for edits before Save or Write and for some changes that Studio saves immediately. A changed field can get its saved value back. People values enter feed drafts through explicit actions. The draft and the collection can have different undo steps.

## Decision

### Page History

1. The feed editor, the person page and Settings use one shared UI component for their histories. Each page has one history. It also holds steps for changes that save immediately. An edit changes the feed draft model or the pending values of the person page or Settings.
2. Each bar shows icon buttons with the accessible names "Undo" and "Redo". When the draft status shows, it follows the buttons. The tooltips are "Undo (Ctrl+Z)" and "Redo (Ctrl+Shift+Z)". Studio disables each button with no step. With the trial of [ADR 0376](0376-shell-navigation-and-page-fit.md) item 37 on, the feed bar can hide the two buttons and the status.

    In a narrow window, the buttons stay in the draft toolbar. The minimum width of the draft status is 10.5em in the wide layout and 0 in the narrow layout. On a narrow feed page, see item 22.
3. Ctrl+Z gives **Undo**. Ctrl+Shift+Z and Ctrl+Y give **Redo**. On a Mac, Cmd replaces Ctrl. The page takes these keys for its history when the focus is in a text field. A page with no history or a field in an open sheet keeps text-field undo.

    On Linux, the page takes the keys before the desktop script. [ADR 0376](0376-shell-navigation-and-page-fit.md) item 127.
4. Typing in one field is one step. A new step starts at a change of focus to a different field or after 1 second without typing. A button, check box, select menu or drag change is one step.
5. **Undo** restores the preceding model or values. **Redo** restores the next model or values. The feed editor sends the draft as after an edit. The person page and Settings mark any pending values. The draft save follows [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 44.
6. A new edit after **Undo** clears the redo steps. The history keeps at most 100 steps in memory for each page and removes the oldest step first. The feed editor keeps at most 100 copies of the draft model in memory for each edited feed.
7. The history stays when the user opens a different page and returns while the app is open. Writing a feed clears its history. **Discard** of pending edits clears the page history. **Save** clears the history of the person page or Settings. Studio keeps no page history after the app ends. On a server, a sign-in with a different account loads the page again, and no history stays. To discard an unwritten feed, see item 12.
8. An operation that changes a draft through a different route from the draft save clears the history. An operation with its own history step keeps the history. For example, a merge or repair can change other records that a draft undo cannot put back. After Studio clears the history, **Undo** is disabled until the next edit. **Discard** stays available.

    A change of a live value is one step. The history starts again when a different window changed the draft before that change. An earlier step would remove the change of the different window.

    A Catalog change keeps the preceding steps of the feed page. This includes a change of the release links or a role change that moves a page. Catalog steps follow [ADR 0383](0383-catalog-and-overview.md) items 99 and 130.
9. **Move the File** records a step for the planned move. **Undo** in the bar cancels the plan with `DELETE /api/v1/feeds/{id}/file-moves`. **Redo** plans it again with `POST`. **Undo** below the address field also cancels a planned move. It puts back the address from before the change and closes the line. [ADR 0384](0384-library-and-file-operations.md) items 131 to 133 and 135.
10. A change of the nickname or the menu **Kind** saves immediately. Each adds one step to the history of the person page or feed editor. **Undo** sends the preceding value through the same route, and **Redo** sends the new value again. The routes are `PATCH /api/v1/people/{id}` and `PUT /api/v1/feeds/{id}/kind`. [ADR 0379](0379-the-page-of-a-person.md) item 15 and [ADR 0381](0381-the-start-and-the-add-pages.md) items 40 and 41.

### Delete History And Status

11. **Delete Person** and **Remove from Collection** require confirmation. [ADR 0332](0332-people.md) item 51 and musicindex ADR 0085 R-CONFIRM-1.
12. For a feed with no written version, **Discard the {Type}…** removes the feed from the collection. The removal uses the delete history subject to item 14. The label and confirmation follow [ADR 0369](0369-review-and-write.md) items 50 and 51.
13. The core stores the deleted rows and the undo record in the same transaction as the delete. The next delete replaces or clears the record. The record can stay in the collection after the app ends. `POST /api/v1/undo` restores the rows with their IDs and consumes the record in one transaction.

    No new row gets the ID of a deleted row, from schema version 77. The step to that version clears an older record of a removal or a merge, because a different row can have one of its IDs. The number of a Catalog step in the record is also not used again.

    The undo of a removed feed omits a change set or a Catalog step that is gone. The removal of a file host also clears the record, because the record can refer to that host. If the library overlaps a local file host at that time, Studio keeps the files of the removed feed.

    The removal of a release also removes its link from the draft of each page that lists it. This occurs only when the written page does not have the link. If the page did not change after the removal, the undo puts back its full draft. After a later change, write or discard, the undo adds only the link, and the later state stays. If Studio has no copy of the current file, the draft starts from the last written copy, and Review merges the page.

    Remove from Collection and its undo skip each table that the collection does not have. This includes `draft_files` after the migration into the library.

    [ADR 0378](0378-credits-and-nostr-keys.md) items 46 and 47 gives the migration that clears a person deletion record. [ADR 0332](0332-people.md) item 52 gives the separate merge undo. [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 189 gives library folder cleanup.
14. A removal with pending files or pending host operations deletes the pending files and gives no undo record. The confirmation says "This cannot be undone." The core cannot restore those files.
15. Studio uses the bar and the keys of item 3 for **Delete Person**, **Remove from Collection**, **Kind** and nickname undo. These operations show no notice. See items 18 to 21 for the delete status. The delete step uses the shared history component and stays while the app is open. The next delete replaces or clears it.
16. `DeleteUndoProvider` gives each action of `DELETE_UNDO_ACTIONS`. Each page uses only these actions and `model` from `useDeleteUndo()`.
17. Studio opens People after **Delete Person** and Overview after **Remove from Collection**. The destination bar shows **Undo** when the delete has a step. Other pages show their own controls. **Redo** shows only after **Undo** succeeds. It repeats the delete without a second confirmation because the user confirmed the first delete. [ADR 0383](0383-catalog-and-overview.md) item 28.
18. The status text is "{name} is deleted." or "{title} is removed from your collection." If **Undo** or **Redo** fails, Studio shows the core error and removes the step. This includes an **Undo** after the core clears the record.
19. At 760 px or less, a page with no draft toolbar has one bar row. The delete controls are at the right of the title button. The status is the first line of the page content. The bar has no delete status text. The line has `role="status"` for screen readers and scrolls with the page.
20. At 760 px or less, the status goes when the user leaves the page. **Undo** stays when the user returns. The line has no timer. A delete undo error uses the same line and stays through page changes until the next **Undo**, **Redo** or delete.
21. Above 760 px, the bar shows the delete controls and status at the right of the title in one row. The status stays while the step exists.
22. [ADR 0383](0383-catalog-and-overview.md) item 99 gives Catalog **Undo** on Overview, the Catalog lists and "Review the changes", with no **Redo**. At 760 px or less, the feed bar keeps the draft toolbar with **Undo**, **Redo** and **Review** in its second row. The bar omits the draft status when the page head shows the same text. An error stays in the bar. [ADR 0376](0376-shell-navigation-and-page-fit.md) item 33 and [ADR 0373](0373-editor-pages-and-fields.md) item 6.

### Operations Without Undo

23. Studio gives no undo for a file host write, a hosted file deletion, a podping, or a Nostr publish. Studio also gives no undo for a change set write, removal of a connected app, or the end of a show grant. **Versions** prepares a new write of a written feed.
24. Studio gives no undo for an import, refresh, scan, download, or change of a file host, the vault or the library folder. Studio gives no undo for desktop collection operations. Studio adds no Undo notice to other operations. For the merge notice, see item 13.

### People Proposals

25. Studio proposes People values for empty places in credits and publisher feeds. Selection follows [ADR 0378](0378-credits-and-nostr-keys.md) items 49 to 52. Studio proposes the default website for an empty `link` of a publisher feed. Studio proposes an `atom:link` with `rel="alternate"` for each other website and for a default that differs from the `link`. Studio proposes a value again when the user removes it. Studio leaves the place empty until the user acts.
26. A field shows its proposal as a muted hint with **Use**. The proposal stays out of the draft. The credit summary and each summary that contains the credit show "From People" with the entries open or closed. [ADR 0373](0373-editor-pages-and-fields.md) item 17.
27. A page with proposals shows "From People" below its header. The panel has one summary line and one **Use All** button for each person. The line gives the person and the count of each kind of value, such as "DuhLaurien: 2 websites" or "HeyCitizen: 1 key, 2 websites". The panel has no open entry.
28. **Use** applies one proposal. **Use All** applies each proposal of that person in scope. In the editor, a proposal for a credit applies only while the credit has the name and the key for which the core made it, and while its field is empty. The key of the same set of proposals is also permitted. In the editor the scope is the current feed. In Review it is the set of feeds that Review writes.

    Studio fills or replaces a People value only when the user selects a button. The short-address correction is the only automatic field change in this rule. When the focus leaves the field, Studio puts `https://` before a short address. [ADR 0378](0378-credits-and-nostr-keys.md) item 53.
29. The core calculates the proposals and the values of **Use** and **Use All**. The UI sends the person, proposal and scope. It shows the result.

    In the editor, each button applies the values of the core through the draft save as one undo and redo step. **Undo** puts back the earlier value. If the attribute was absent, **Undo** removes it. [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 13.
30. In Review, **Use All** calls `POST /api/v1/people/{id}/proposals/use` for the feeds in scope. Studio clears the histories of the feeds that the route changes and reads each diff again. Review shows "From People" when a feed in scope has proposals.
31. When the user opens Review or reads a diff again, Studio applies no People values. The draft revision stays the same. The diff sets `generator` and `lastBuildDate` under [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 49 and 50. Review treats each accepted proposal as an edit. It shows no "Added from People" panel or diff line and no **Leave Them Out** button.
32. The panel for differences from People shows differences in existing credit values, the menu "Key" for a person with more keys, and the picture. Its correction button is **Use the People Values in {n} Feeds** or **Use the People Values in 1 Feed**. [ADR 0369](0369-review-and-write.md) items 43 to 45 and [ADR 0378](0378-credits-and-nostr-keys.md) items 49 and 52.
33. The People check in Review reads the credits and payees of each draft in scope. The core then rolls back the temporary rows. **Apply to the Drafts** removes the findings it corrects. **Discard** shows them again.

### Changed Fields And Counts

34. The saved value of a feed field comes from the hosted file that the draft started from. A newer file found by an outside check does not supply this value. With no hosted file, the feed shows no changed-field mark.
35. The core gives `changed_places` with each draft answer. The UI uses those places and does not compare feed models. The marks follow edits, **Undo**, **Redo**, **Discard**, a merge and a write. [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 13.
36. A changed field keeps its tint and edge. A round Undo button with a teal return arrow follows the field. The button name and tooltip are "Not saved. Undo". The field label gives the accessible description.

    The button follows its field in the Tab order and returns focus to that field after use. Studio asks no confirmation. Studio copies the tokens from `../musicindex-assets`. Musicindex ADR 0113 R-UNDO-1 and R-UNDO-3, musicindex ADR 0105 R-CHANGED-2 and R-CHANGED-3, and musicindex ADR 0032 R-DOT-2. Tinted buttons and tags on a changed row follow musicindex ADR 0131 R-ACT-14 items 4 to 6.
37. The UI sends one place from `changed_places` to `POST /api/v1/feeds/{id}/draft/put-back`. The core puts back only that place. The core removes a place that the source does not have. A field that holds a list of values, such as the roles of a credit, is one place. The restore uses the draft save and counts as one edit. **Undo** in the bar reverses this edit, and **Redo** applies it again.
38. A new entry, a list with a removed entry, and a closed entry with a changed field show a count. It follows the summary line or heading, as in "Credits (2)". Its accessible name is "Credits, 2 changes not saved". These places have no field Undo button. The controls "Hide from apps", "OP3 statistics" and the rule of one platform write more than one value. Thus each of them also shows a count and no field Undo button. **Discard** and **Undo** in the bar can restore an entry.
39. A tab with changes shows a count, as in "General (2)". Its accessible name is "General, 2 changes not saved" or "General, 1 change not saved". For a feed, the UI counts the changed places that the core gives for each tab, entry and list. The role and group of one credit count as one change because one control changes them. The core gives one place in `computed` for each control that writes more than one value, so such a control counts one time. Settings follows [ADR 0376](0376-shell-navigation-and-page-fit.md) item 80. Musicindex ADR 0113 R-UNDO-2.
40. A pending control on the person page has an Undo button. It puts back the saved person value in the page with no API request. A Settings field follows [ADR 0376](0376-shell-navigation-and-page-fit.md) item 80. [ADR 0379](0379-the-page-of-a-person.md) item 10. Each use of a field Undo button is an edit on the feed page, the person page or Settings. **Undo** in the bar can reverse that edit.
41. A pencil on an editable value opens the editor for that value, for example a nickname. The Catalog pencil marks the feed state "Changes not written". [ADR 0370](0370-changes-from-outside-and-merges.md) items 46 and 48.

    Select the Catalog pencil to open the menu with the heading "Changes not written". It names each page and release in the scope of that row that has changes to write. Each name opens its page.

### Notices And Other Controls

42. The notice after a write with a podping has **Dismiss** in the waiting, no-reply and confirmed states. The notice stays until the user selects **Dismiss** or leaves the page. A write with a move shows only the move notice of [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 24, 144, 146, 171 and 172. Hidden feeds follow [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 108 and 188. The write that hides a feed sends a podping but shows no notice.
43. Studio asks Music Index at intervals of 20 seconds, for a maximum of 15 interval requests. The limit applies only to these interval requests. When a page opens more than 5 minutes after the write, Studio sends one check request. With no confirmation, the page shows the no-reply state. **Check Again** starts the wait again. [ADR 0388](0388-feed-check.md) item 25.
44. The waiting text is "You wrote this feed at {time}. Music Index reads it after it gets the podping." The no-reply text is "Music Index has not read your write of {time} yet." The confirmed text is "Music Index has your write of {time}." The time is local.

    The confirmed state shows no podping line or **Send the Podping Again**. On the same day, the podping tag shows the hour and minute. On a different day, it shows a short date and time. The notice menu and the resend action follow [ADR 0376](0376-shell-navigation-and-page-fit.md) items 135 to 137 and [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 144 and 145.
45. The notice keeps its height when its state changes. While the page waits for Music Index to answer, it keeps the space of an unconfirmed write notice. The space shows a wait animation and the text "Studio asks Music Index if it has your write of {time}. This can take a few seconds." The time is local.
46. The narrow navigation stack and the control that opens the outline follow [ADR 0376](0376-shell-navigation-and-page-fit.md) items 39, 44, 50 and 54.
47. Review leaves the other notices in their positions when it shows a write error. [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 19 gives the XML order, the "File operations ({n})" fold and the error above "Send a podping" and the write button. The error uses a maximum of 25 % of the window height. A longer error scrolls in its own area.
48. A Nostr key that Studio found shows its source, for example "Found in a Nostr profile". A key that the user added shows no source text or separator.
49. A person with a linked page gets **Find Another Page** as a quiet text button in the role line. A member feed and a read-only page link each count. A person with no linked page gets **Find a Page for {name}** below the role line. [ADR 0379](0379-the-page-of-a-person.md) item 48.
50. The group Releases on an artist page follows [ADR 0383](0383-catalog-and-overview.md) items 69 and 72. The Catalog tree indent follows item 47 of that ADR.
51. [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 103 to 106 give the leftover-copy rule, the move exception and the delete guard.

## Rejected Options

- Undo keys alone leave phones without a control. A menu needs two taps.
- History after restart needs more storage.
- An undo notice that replaces confirmation or goes after 4 or 10 seconds can hide an available action. Musicindex ADR 0026 R-NOTICE-1 item 3.
- A delete that waits for a timer can fail if the app closes first.
- A second bar row for delete controls uses space on list pages.
- An automatic People fill changes the draft when the user only wants to read it.
- The accent color already identifies the selected control. A pencil can look like an edit action.
- An Undo button on an entry or list can delete or restore an entry without confirmation.
- A restore in the UI can miss parts of the lossless feed tree.
- A delete with only a warning can delete the copy that Music Index reads.

## Open Points

- The Catalog pencil can get a different icon for its feed state.
- The Linux desktop key check stays open. The iPhone checks for delete undo and the outline and podping menus stay open.
- The changed field can lose its tint on hover or focus. See [UI findings](../reviews/2026-11-23-ui-findings.md#finding-228-a-changed-value-loses-its-teal-tint-below-the-pointer-and-with-the-focus), finding 228.
- The desktop check of **Use All** in the credits stays open. See check 22 in the [operator human checks](../runbooks/operator-human-checks.md#desktop-app-release-binary-of-91a687f-or-later).
- A moved credit shows as a new entry and a removed entry in Review. A design is necessary. See the [UI findings](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files).

## How This Decision Is Checked

- `crates/api/ui-tests/undohistory.test.mjs` checks step grouping, keys, the history limit, the bar controls and operation steps. `settingsdraft.test.mjs` checks undo, redo and the history clear with a Settings draft.
- The Catalog reload check in `undohistory.test.mjs` checks the source for the call that keeps the earlier steps after a release link change.
- `crates/core/src/people.rs` checks row restore with IDs and a removal with pending files. It checks that a second delete replaces the first record. It also checks removal and restore without `draft_files`. `crates/api/src/tests.rs` checks a removal with pending host operations.
- `crates/api/ui-tests/undonotice.test.mjs` checks delete steps, status and errors. It checks that the UI source omits the old notice class. It checks the names of delete undo actions. `delete-undo-layout.test.mjs` checks the bar and the first line.
- `crates/core/src/change_set.rs` checks proposal values, scope and a removed website. `crates/api/src/tests.rs` checks proposal reads, use of a proposal and a second diff read for one feed. `crates/api/ui-tests/proposals.test.mjs` checks summary text and undo of an absent field. `review.test.mjs` checks that the model rows of a changed credit website have no `added` property.
- `crates/api/ui-tests/feedcheck.test.mjs` checks proposal counts, the **Use All** label and the correction button labels. `crates/api/src/tests.rs` checks the findings after **Apply to the Drafts** and after **Discard**.
- `crates/core/src/review.rs` checks changed places and restore of a channel, track and live item field. `crates/api/src/tests.rs` checks the restore route. `crates/api/ui-tests/changemark.test.mjs` checks the button name, description, focus target and counts. `people.test.mjs` and `settings.test.mjs` check local restore.
- `crates/api/ui-tests/changed-mark.test.mjs` checks the `changed` tone and the paths of changed fields and entries. `changemark.test.mjs` rejects a pencil and the accessible name "Not saved" on the same source line. It checks that a credit role and group count as one change. `pages.test.mjs` and `people.test.mjs` check the tab counts.
- `crates/api/ui-tests/outsidecheck.test.mjs` checks the write notice states, request limits and menu. It checks the wait text for an unconfirmed write. It checks the Catalog pencil menu and its entries. `review.test.mjs` checks the positions of the XML, fold and footer. `people.test.mjs` checks the key source and Find button.
- `crates/core/tests/feed_retire.rs` checks different addresses, equivalent addresses, missing addresses and the source address of a Studio move. `crates/api/src/tests/feed_retire.rs` checks the leftover-copy delete guard. `crates/api/ui-tests/feeddelete.test.mjs` checks the sheet text.
- Before the commit, examine the screenshots of each changed screen at 1280 px and 390 px. Run `tools/gate.sh` before the commit. The gate must pass. [ADR 0387](0387-process-packages-and-releases.md) items 59 and 61.
- At 1280 px and 390 px, examine the enabled and disabled buttons. Undo and redo an edit in the feed editor, the person page and Settings. Examine the bar after both delete operations and after **Undo**.
- At 390 px with touch, examine the status line and the top row in Light and Dark. Open a different page. Go back to the list. Verify that the line is gone and only **Undo** shows. Select **Undo**. Verify that **Redo** now shows in the top row.
- At 1280 px, examine the bar after a delete. Verify that the bar has one row with the status text and only **Undo** before the first undo.
- In Light and Dark, at 1280 px and 390 px, examine a proposal on a closed credit and its track summary. Open the credit and examine **Use**. Examine the panel before and after **Use All**. Examine a changed title, a changed credit and the teal Catalog pencil.
- At both widths and in both themes, change two fields in one release tab. Check both field Undo buttons and the count "(2)". Restore one field with its button. Check the focus and the count "(1)". Examine the count in the heading of a credit list with a new credit. Examine a pending person control and a pending setting.
- Examine the waiting and confirmed notices at 1280 px and 390 px for equal height. At 390 px, open the podping menu beside **Dismiss** in the write notice. Verify that the no-reply menu shows **Check Again** and **Send the Podping Again** for a sent podping. Open the outline from **⋯** by the feed name.
- In Review, examine the closed file operations fold. Examine the write error directly above "Send a podping" and the write button. Examine **Find Another Page** in the role line. Examine the group Releases on the artist page and the Catalog tree indent.
- For desktop check 22, add a website to a person. Open a release of that person. Select **Use All** in the credits. Examine each changed field before Review. See the [operator human checks](../runbooks/operator-human-checks.md#desktop-app-release-binary-of-91a687f-or-later).
- In the Linux desktop app, press Ctrl+Z in an editor text field. Repeat on a page with no history. Check the page undo in the editor. Check the field undo on the page with no history.
- On the iPhone after deployment, discard an unwritten release. Examine the status line and top row. Open another page and return. Touch **Undo** and check the restored release and **Redo**. Check the outline and podping menus on the iPhone. Follow checks 8 and 9 in the [operator human checks](../runbooks/operator-human-checks.md#server).

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0227 | 1: 1. 2: 2, 22. 3: 3. 4: 4. 5: 5. 6: 6. 7: 7. 8: 7. 9: 3. 10: 8, 9, 29, 30. 11: 6. 12: 1, 15. 13: 10, 12, 15, 18. 14: 11, 12. 15: 12, 13, 15. 16: 13. 17: 12, 14. 18: 10. 19: 18, 20. 20: 23. 21: 24. 22: 23, 24. Consequences: 6, 8, 13. |
| ADR 0228 | 1: 10, 15. 2: 10. 3: 12, 13, 17, 18, 19, 21. 4: 13, 15, 18, 20. 5: 17. 6: 11, 12, 14. 7: 1, 15. 8: 42, 43, 44. 9: 44. 10: 45. 11: 46. 12: 46. 13: removed by a later decision. 14: 47. 15: 47. 16: 47. 17: 48. 18: 49. 19: 50. 20: 51. 21: 51. 22: 51. Consequences: 13, 15, 51. |
| ADR 0280 | 1: 25, 28, 29. 2: 26. 3: 27. 4: 28. 5: 29. 6: 30. 7: 31. 8: 30, 31. 9: 25. 10: 25, 32, 33. 11: 29. 12: 34, 36. 13: 38. 14: 35. 15: 36, 39, 41. 16: 28. |
| ADR 0301 | 1: 34, 36. 2: 34, 37. 3: 35, 37. 4: 37. 5: 37. 6: 38. 7: 39. 8: 39. 9: 40. 10: 40. 11: 41. 12: 41. Invariants: 35, 36, 37, 40. |
| ADR 0320 | 1: 12, 13, 17. 2: 17. 3: 15, 18, 20. 4: 22. 5: 19. 6: 18, 19. 7: 20. 8: 19. 9: 18, 20. 10: 22. 11: 21. |
