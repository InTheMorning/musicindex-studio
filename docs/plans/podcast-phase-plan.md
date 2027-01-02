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
It keeps chapters and song payments unchanged, but it has no controls for them.
The core reads and writes `podcast:valueTimeSplit`. It has no model of `podcast:chapters` or of the chapter file.

The term "song payments" is the project term for the `podcast:valueTimeSplit` elements of an episode.

## Facts That Shape The Work

These counts come from the four podcast feeds in `crates/core/tests/corpus`.

- Homegrown Hits has 1,999 song payments in 162 episodes. Mutton, Mead & Music has 2,090 in 165 episodes.
- Almost each song payment points to a song with `podcast:remoteItem`. The two feeds have seven with their own recipients.
- Many song payments overlap the next one: 479 of 1,834 pairs, and 1,361 of 1,925 pairs. Thus an overlap alone is not a defect.
- Three song payments are empty, two have a misspelled start attribute, and one has a misspelled feed GUID attribute.
- Almost each episode has a chapter file. In the examined episodes, the song start times agree with the chapter times.

Stophammer ADR 0114 admits a podcast as a music podcast when its episodes have sufficient song payments with a `podcast:remoteItem`.
Thus the song payments editor also decides if Music Index can show a new podcast.

## Phase A: Music Podcasts

| Step | Work | Needs | Operator layout decision |
| --- | --- | --- | --- |
| A1 | Correct the credit and Undo defects that a music podcast can meet (task 387, findings 266 and 269) | Nothing | No |
| A2 | The feed check finds a defective song payment. Examples are no start time, no song, no feed GUID, and a start after the episode end | Nothing | No |
| A3 | The song search gives the artist, the duration and the image of each song, with its feed GUID and item GUID | Nothing | No |
| A4 | The core reads and writes `podcast:chapters` and the JSON chapter file, and keeps each unknown field | Nothing | No |
| A5 | The core calculates song payments from a list of start times and songs | A3, A4 | No |
| A6 | The song payments editor: find a song, set its start time, duration and share, change it and remove it | A3 | Yes |
| A7 | The chapters editor: title, start time, link and image. Studio writes the chapter file to the file host | A4 | Yes |
| A8 | One sheet takes the start times of a chapter file into the song payments | A5, A6 | Yes |
| A9 | Check the three podcasts of [ADR 0380](../adr/0380-live-shows-playlists-and-podcasts.md) item 20: The OnlyBoosts Social Hour, Bowl After Bowl and Plebchain Radio | A6, A7 | No |

The sequence is A1, A2, A3 and A4, then A5. The mockups for A6, A7 and A8 start after A1, because they need no code.
A6 comes before A7. The song payments have the largest effect for an artist, and the chapter file also needs an upload to the host.

Some parts of A3 can belong in `musicindex-lib`. The task of A3 examines the library first. The `lib` session gets each library change through the orchestrator.

### Gaps That Studio Does Not Close In Phase A

- The show log of a live show. The future episode export of HitIt owns the change from the log to an episode. Studio can read its chapter file with A8.
- The live start times of a show. They differ from the times in the published episode by 7 to 48 seconds in the examined shows.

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

1. A6: the song payments editor.
2. A7: the chapters editor, and the relation of its list to the song payments.
3. A8: the sheet that takes start times from a chapter file.
4. B2 and B3: the position of the new fields.
5. B4 and B5: the function itself, then its screen.

## Open Points

- The shown words. The shared glossary has "Value time splits" for these elements on musicindex.org, and Studio says "song payments". Recommendation: the musicindex session adds "Song payments" to the glossary for the editor.
- The start value of the share. The examined feeds use 80, 95 and 99 percent for the song. The mockups of A6 give a recommendation.
- The end of a song payment that overlaps the next one. Apps differ. The mockups of A6 show a cut at the next start as an option.
