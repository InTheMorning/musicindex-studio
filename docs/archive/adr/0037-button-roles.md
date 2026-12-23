> Archived: superseded by [ADR 0374](../../adr/0374-interface-components.md) on 2026-12-23. ADR 0374 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0037: Button Roles

- Status: Superseded by ADR 0374
- Date: 2026-10-23
- Owner: operator, with the technical choices of the planning model
- Changed by: musicindex ADR 0085 R-CASE-1, on 2026-10-25. A button label is title case. [ADR 0010](0010-studio-uses-the-afterglow-direction.md#rules-that-musicindex-replaces) names the change.
- Changed by: [ADR 0287](../../adr/0287-library-and-file-operations.md) item 110, on 2026-12-01. It restates the change of the archived [ADR 0180](0180-the-files-page-has-a-folder-picker-and-one-step-for-each-copy.md) of 2026-11-12. The examples of the action role replace "Move to hostB" and "Reference" with **Use This Copy**.

## Context

In the visual check of milestone 7a, the operator found that the buttons do not show what they do. "Copy to…", "Move to…" and "Delete" had the same quiet style. That style has the same fill as the surface below it. The operator asked for the button roles of the Apple Human Interface Guidelines (HIG). An action button has the accent color, and a destructive button has red. A button does not have the same fill as the surface below it.

The HIG gives four roles: normal, primary, cancel and destructive. A primary button has the accent color and is the most likely selection of a view. A destructive button uses red, and is not the primary button. The HIG also says: "Avoid applying similar colors to button labels and content layer backgrounds."

## Decision

1. Each labeled button has one of these roles. The class of the button gives its role.

   | Role | Class | Look | Use |
   | --- | --- | --- | --- |
   | Primary | `button primary` | Accent fill, white label | The most likely action of a sheet or a page, such as "Write to the host" or "Add 2 tracks". A maximum of one in each sheet, and one in each page. |
   | Action | `button action` | Accent label on an accent tint | Each other action that adds or changes something, such as "Copy to hostB", "Use This Copy", "Import files" or "Scan the hosts". |
   | Normal | `button` | Text label on a neutral fill | A selection with no change, such as "Cancel", "Examine the changes" or "Continue". |
   | Destructive | `button destructive` | Red label on a red tint | Each action that removes or deletes, such as "Delete", "Remove", "Remove the track" or "Discard the draft". |

2. A destructive button is not a primary button.
3. The red of a destructive button is the `--error` token of [ADR 0362](../../adr/0362-vault-and-keys.md). The accent tint and the red tint are tokens, `--accent-tint` and `--error-tint`, with a light and a dark value.
   Operator choice (2026-12-23, findings 224 and 226): a destructive button also has the tint plate of musicindex ADR 0131 R-ACT-14 items 1 and 4. It has the plate in a page header with a glow, on a row, in a drop area and in a notice.
   Operator choice (2026-12-23, finding 226): below the pointer and during a press, only the alpha of the red tint changes. The tokens are `--error-tint-hover` and `--error-tint-pressed`. In the dark theme the tint becomes weaker. A stronger tint has almost no margin there: an alpha of .12 gives the label 4.50:1 on `--level-3`. No filter changes the button, because a filter also changes its label.
4. The fill of each button is different from the fill of the surface below it, on each background level of [ADR 0277](0277-shell-and-navigation.md) items 55 to 60.
5. The class `button quiet` has no fill. It is only for an icon button, such as the close button of a sheet or the theme button. A button with a text label does not use it.
6. A `button link` stays for a link in text.

## Alternatives Considered

- Keep the quiet style for actions in a list, as before. Not chosen by the operator: the actions do not show what they do.
- A filled red destructive button. Rejected: the HIG says to avoid prominence for a destructive action, so that the user does not select it by accident.
- An accent fill for each action button. Rejected: the HIG limits the prominent style to one or two buttons in a view.

## Consequences

- Each screen changes the class of its buttons.
- A test enforces item 5.

## Invariants

- A button with a text label is not a `button quiet`.
- A destructive button is not a `button primary`.
