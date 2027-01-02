# Studio podcast phase plan

- Status: In progress
- Date: 2027-01-02
- Scope: the work after tasks 383 to 386, first for music podcasts and then for each podcast
- Owner of the rules: [ADR 0389](../adr/0389-podcast-episodes-and-new-podcasts.md). This plan makes no rule.

## Goal

A person who makes a music podcast can do all the feed work of an episode in Studio.
The person adds the episode, its chapters and the payments to each played song.
After that, Studio also has the fields that a podcast with no music needs.

## State Before Phase A

Studio edits, adds and removes episodes, and it makes a new podcast.
It keeps chapters and time splits unchanged, but it has no controls for them.
The core reads and writes `podcast:valueTimeSplit`. It has no model of `podcast:chapters` or of the chapter file.

A time split is a `podcast:valueTimeSplit` element. A song payment is a time split with a `podcast:remoteItem`.

## Facts That Shape The Work

These counts come from the four podcast feeds in `crates/core/tests/corpus`.

- Homegrown Hits has 1,999 time splits in 162 episodes. Mutton, Mead & Music has 2,090 in 165 episodes.
- Almost each time split is a song payment. The two feeds have seven with their own recipients.
- Many time splits overlap the next one: 479 of 1,834 pairs, and 1,361 of 1,925 pairs. Thus an overlap alone is not a defect.
- Three time splits are empty, two have a misspelled start attribute, and one has a misspelled feed GUID attribute.
- Almost each episode has a chapter file. In the examined episodes, the song start times agree with the chapter times.

Stophammer ADR 0114 admits a podcast as a music podcast when its episodes have sufficient song payments with a `podcast:remoteItem`.
Thus the song payments editor also decides if Music Index can show a new podcast.

## Phase A: Music Podcasts

| Step | Work | Needs | Operator layout decision |
| --- | --- | --- | --- |
| A1 | Correct the credit and Undo defects that a music podcast can meet (task 387, findings 266 and 269) | Nothing | No |
| A2 | The feed check finds a defective time split (task 388). Examples are no start time, no recipient, no feed GUID, and a start after the episode end | Nothing | No |
| A3 | The song search gives the artist, the duration and the image of each song, with its feed GUID and item GUID | Nothing | No |
| A4 | The core reads and writes `podcast:chapters` and the JSON chapter file, and keeps each unknown field. Its functions take data and not only the values of the editor ([ADR 0389](../adr/0389-podcast-episodes-and-new-podcasts.md) item 30) | Nothing | No |
| A5 | The core calculates song payments from a list of start times, titles and song GUIDs, with the same input as A4 | A3, A4 | No |
| A6 | The song payments editor: find a song, set its start time, end and share, change it and remove it | A3 | Decided: ADR 0389 items 27 to 29. The start value of the share is open |
| A7 | The chapters editor: title, start time, link and image. Studio writes the chapter file to the file host | A4 | Yes |
| A8 | One sheet takes the start times of a chapter file into the song payments | A5, A6 | Yes |
| A9 | Check the three podcasts of [ADR 0380](../adr/0380-live-shows-playlists-and-podcasts.md) item 20: The OnlyBoosts Social Hour, Bowl After Bowl and Plebchain Radio | A6, A7 | No |
| A10 | A connected app sends the songs and the start times of a show to an episode | A4 to A7, and a decision on a new grant scope | Yes |

Steps A1 and A2 are built. The sequence of the others is A3 and A4, then A5. The mockups for A6, A7 and A8 start after A1, because they need no code.
A6 comes before A7. The song payments have the largest effect for an artist, and the chapter file also needs an upload to the host.

Some parts of A3 can belong in `musicindex-lib`. The task of A3 examines the library first. The `lib` session gets each library change through the orchestrator.

### Step A10: Chapters From A Connected App

Operator direction, 2027-01-02: the work of the live publisher and HitIt is a possible future source of chapters, through a grant. The typed editor of A6 and A7 is the manual path. No route is built now.

This is a proposal. It needs a decision record that changes [ADR 0364](../adr/0364-connected-apps-and-grants.md).

- **Grant.** No existing scope fits. A feed grant covers only the live items of the feed (ADR 0364 items 34 and 35), and a granted write plans no file operation (item 45). The new scope permits an app to propose chapters and songs for an episode of one feed. It permits no write.
- **Route.** HitIt makes each Studio call, and the live publisher makes none (ADR 0364 item 51). A possible route is `POST /app/v1/feeds/{grant_id}/episodes/{guid}/chapters`. Its body is the list of ADR 0389 item 30. The limit of 64 KiB applies (ADR 0364 item 14).
- **Review.** Studio keeps the list as a proposal, and it changes neither the draft nor the host. The **Chapters** tab shows the name of the app and the list. After the user selects **Use**, the entries go into the draft. Review then shows them as each other edit, and the user writes. Thus the app needs no host secret.
- **Time correction.** In Homegrown Hits 160, each live start time is 7 to 48 seconds after the published start time. Thus a list from a live show is not correct for the episode before a correction. One constant offset does not correct it.

Open points of this step: the owner of the time correction (HitIt, or the user in Studio), and the method by which the app finds the episode before it has an item in the feed.

## Phase B: Each Podcast

| Step | Work | Needs | Operator layout decision |
| --- | --- | --- | --- |
| B1 | The core models the tags below, with checks and Review labels | A1 to A5 | No |
| B2 | Podcast fields: `podcast:locked`, `itunes:complete`, `podcast:updateFrequency`, `podcast:trailer`, `podcast:license` and `podcast:location` | B1 | Yes |
| B3 | Episode fields: `podcast:soundbite`, `podcast:location`, `podcast:license`, `podcast:chat` and `podcast:socialInteract` | B1 | Yes |
| B4 | A later publication time for an episode | A decision on who writes the file at that time | Yes |
| B5 | A link from a podcast to an artist, label or publisher page | A decision, because [ADR 0380](../adr/0380-live-shows-playlists-and-podcasts.md) item 13 permits no new link | Yes |

B4 is the most difficult step. A desktop has no timer when Studio is not open, and a server cannot open the vault without the user.

## Decisions For The Operator

Mockups with options come before each of these decisions.

1. A7: the image and the link of a chapter in the list of ADR 0389 item 27.
2. A8: the sheet that takes start times from a chapter file.
3. A10: the grant scope, then the proposal on the **Chapters** tab.
4. B2 and B3: the position of the new fields.
5. B4 and B5: the function itself, then its screen.

## Open Points

- The end of a song payment that overlaps the next one. Apps differ. The mockups of A6 show a cut at the next start as an option.
