---
id: "1772"
title: "The Playdate's Options show Open towns on arrival"
type: bug
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1772 — The Playdate's Options show Open towns on arrival

## Context

Moved out of 1048 when it was parked (1770). `PC_ONLY` in
`crates/ui/src/screens/options.rs` leaves out `Open towns on arrival`
(`Row::Towns`), because the Playdate had no world map when the row was added.
It has had one since 1066, and a town opens on arrival there with no way to
turn it off. `docs/design/options.md`, *Open towns on arrival*, promises the
row once there is a world map.

## Nick input

None. The design document already decides it.

## Scope

**In:**
- `Row::Towns` leaves `PC_ONLY`, and the list's doc comment follows.
  `shown_rows` already drops the row when the game has no world map (the demo).
- The label fits. The Playdate's skin (`screens/options/playdate.rs`) cuts a
  label at `LABEL_W`, 20 cells, and this one takes 21. Make room in the skin
  (the value starts at column 27, its left arrow at 25). Never change the PC's
  text for it.
- `docs/design/options.md`: the sentence that the Playdate leaves the row out
  becomes: the Playdate shows it too.

**Out (do not do):**
- The other rows of `PC_ONLY`.

**Either order with 1168** (the rows as one list): if it is done, change the
entry's condition instead of `PC_ONLY`.

## Implementation steps

1. Change the test below and see it fail.
2. The list, the skin, the design document.

## Acceptance criteria

- [ ] `the_towns_row_shows_only_with_a_world_map`
      (`crates/ui/src/screens/options/tests.rs`) expects the row under the
      Playdate's skins with a world map, and not without one.
- [ ] A look test shows the whole label on the Playdate.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the test above.
- Look: the Playdate's Options snapshot, read before accepting.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
