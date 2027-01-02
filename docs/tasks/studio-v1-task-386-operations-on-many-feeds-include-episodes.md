# Studio v1 Task 386: Operations On Many Feeds Include Episodes

Decision: [ADR 0389](../adr/0389-podcast-episodes-and-new-podcasts.md) item 25.

A change of a recipient or a person in many feeds includes the episodes of a podcast.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Change set | extend | crates/core/src/change_set.rs | The functions that read and change items leave out a podcast at five places. |
| Change set page | reuse | crates/api/ui/app.js | The page shows each changed feed and its entries. |

## Work

1. Remove the podcast exclusion from each recipient operation and each People operation in `change_set.rs`. Find each other place in `crates/core/src/people.rs` and `crates/core/src/wallets.rs` that reads credits or recipients and leaves out episodes.
2. Keep each `podcast:valueTimeSplit` unchanged.
3. Name an entry of a podcast "episode" in each text of the change set.
4. Measure a change of one recipient in the corpus feed with 162 episodes. Give the time for the plan and for the draft save.
   Also measure the draft save after one title edit and the draft save after **Add an Episode** in the same feed. `prepare_episodes` and `match_episodes` run at each draft save. If a time is more than approximately 300 ms, report it with a recommendation before the commit.
5. Update ADR 0377 item 60 and its check text, and `docs/user-guide/podcasts.md`.

Constraint: No feed rule in the UI (ADR 0367).

## Acceptance Criteria

Mechanical:

- Change Address, Rename, Remove and Add apply to the value block of each episode. Each `podcast:valueTimeSplit` keeps its bytes.
- A changed person name applies to the episode credits.
- The entry text says "episode".

Visual:

- A change set with 162 changed episodes is readable at 1280 px and at 390 px.
