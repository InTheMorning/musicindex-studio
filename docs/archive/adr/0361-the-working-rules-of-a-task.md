> Archived: superseded by [ADR 0387](../../adr/0387-process-packages-and-releases.md) on 2026-12-23. ADR 0387 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0361: The Working Rules Of A Task

- Status: Superseded by ADR 0387
- Date: 2026-12-22
- Owner: operator
- Accepted: 2026-12-22. The operator gave rules 1 to 9, through the orchestrator session.
- Class: durable. The rules tell how an agent does a task. They do not depend on a design.
- Bar: opposite choice by mistake. Before this record, an agent reported a UI task as built with an open human check that an agent can do. It closed a finding on one screen while the same defect stayed on a different screen. It wrote a new ADR for a walk finding, and it added history to `AGENTS.md`.

## Context

- The operator found defects in the app that a walk of the screen shows at once.
- `AGENTS.md` and `docs/README.md` grew with each task, because each task added a sentence about its build.
- The current ADR set grew with records for small choices.

## Decision

1. A UI task is not built before the agent walks each changed screen with `tools/drive-ui.mjs` and Chromium. The agent reads each screenshot as a user and corrects each defect before the commit. The report names the screens of the walk and the defects that the agent corrected. A report does not give a check as an open human check when an agent can do that check.
2. Before an agent closes a finding, it searches for the same defect on the other screens, sheets and menus. It corrects each occurrence in the same task, and the report names the places that it examined.
3. Before each commit that changes code, a different model reviews the diff. Astra with the effort `high` reviews code from a different model, and Sol with the effort `high` reviews code from Astra. The agent corrects each finding that it confirms. The agent also reads the diff and runs `tools/gate.sh`.
4. One task is in work at a time. The next task starts only after the commit of the current task.
5. A walk finding, a defect correction or a choice on one field gets no new ADR. It gets an "Operator choice" line in the task file or in the findings review. A new ADR needs one of these conditions, and its line "Bar" names the condition:
   - The choice crosses modules or repositories.
   - The choice is difficult to change later.
   - An agent can make the opposite choice by mistake without the record.
6. A task adds no history to `AGENTS.md` or to `docs/README.md`. It changes the sentence that states a rule. It adds no sentence that says which task built a record.
7. A task file holds the base components table, the work and the acceptance criteria. It does not state the text of an ADR again.
8. A change of a current ADR edits its text in place. A current ADR has a maximum of three "Changed by" lines.
9. A report is short. It gives what changed, what the agent checked, and what needs a person.

## Checks

No test enforces these rules. The manual check is the last review of the main session before each commit. A test cannot do this check, because the rules are about the work of an agent and not about the code.

## Consequences

- A UI task takes longer, because the walk and the review come before the commit.
- The operator gets fewer human checks. Only a check that needs a real file host, a real device or a deploy stays with the operator.
- The items of ADR 0305, ADR 0326 and other current records change in place for a UI finding, and their text stays the one source.
