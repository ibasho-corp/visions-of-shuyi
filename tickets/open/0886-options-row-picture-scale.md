---
id: "0886"
title: "Decide and build: an Options row for the picture's size, filling the screen or whole steps only"
type: feature
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0886 — Decide and build: an Options row for the picture's size, filling the screen or whole steps only

## Context

The game's picture is 1280 × 720. It grows to the largest size that fits
the window (`ScaleMode::Fit`, ADR-0138, ADR-0145), so on some screens it is
drawn at a fraction. `docs/design/options.md`, *A big screen*, says: "The
same for every player: **no Options row** yet (a player's own pick of whole
steps is engine ticket 3240's setting)", and ADR-0138 calls the row "a design
question for Nick when it comes".

It has come: the engine's PR #1116 (engine 3240) is in the pin since the move
to d71b3ed3. It has:

- `Settings::scale: Option<ScaleMode>`, `None` until the player picks;
  `Ctx::scale_mode()` is the one in use, and every frame is shown by it;
- a ready row, `OptionRow::scale()` (key `options.row.scale`, const
  `SCALE_ROW`), whose values are `ScaleMode::ALL`: `options.value.sharp` and
  `options.value.fill`. Stepping back to the game's own default stores
  `None` again.

The game shows no such row and its saved form has no such field
(`SettingsFile`, `crates/ui/src/settings.rs`).

What each value draws (worked out from the engine's `place`; the test
`the_pc_console_fills_common_windows` in `crates/ui/src/console.rs` holds the
filled sizes):

| Screen | Fill the screen (today) | Whole steps only |
| ------ | ----------------------- | ---------------- |
| 1280 × 720, 2560 × 1440, 3840 × 2160 | fills it | the same |
| Steam Deck, 1280 × 800 | × 1, thin bars | the same |
| 1920 × 1080 | × 1.5, fills it; sprites sharp, text slightly soft | × 1: a 1280 × 720 picture in wide bars, two thirds of the width and height; text sharp but small |
| 1600 × 900 | × 1.25, fills it; sprites slightly soft | × 1, in bars |
| smaller than 1280 × 720 | shrunk to fit | × 1 with **the edges cut off** |

The last row is the engine's rule for whole steps (`place` in its
`crates/ui/src/frame/console/place.rs`: "at least 1, so a too-small window
crops the edges evenly"). It would hide parts of menus on a small laptop's
window or browser page, so the row can't ship before the engine shrinks the
picture there.

## Nick input

**Decision** (`ask-nick`, one message, before building), with two pictures
of the battle at 1920 × 1080, one per value. `cargo shuyi frame-png` draws
whole scales only, so take them from the running game's window. They show
bought art: never committed here (ADR-0146).

1. **Should a player be able to choose whole steps only?**
   - **A. No row; the picture always fills the screen**, as now. Sprites are
     already sharp at 720p, 1080p, 1440p and 4K. Downside: a player who
     minds slightly soft text at 1080p can't change it.
   - **B. A row under `Fullscreen`**, starting on filling the screen.
     Downside: one more row in a long list (1549 may split it into tabs), and
     at 1080p its other value gives a much smaller picture.
   - **C. Describe your own.**
2. **If B, its words.** The engine's are "Picture: Sharp pixels / Fill the
   screen". Two problems to show him: `Map look` and `Window look` already
   have a value called "Pictures", and at 1080p the sprites are sharp either
   way. Another wording to offer: "Screen size: Fill the screen / Whole steps".
3. **If B, OK for a small engine change?** In plain words: "with whole steps
   picked, a window smaller than the picture would shrink it to fit instead of
   cutting off its edges."

## Scope

**In:**
- Nick's answer, with his words, in `docs/design/options.md` (*A big
  screen*), replacing the "no Options row yet" rule.
- If A: a line in ADR-0138's status or consequences that the row was
  decided against, and nothing else.
- If B: the engine step (step 2), then the row, its texts and its saved
  field.

**Out (do not do):**
- Changing the default: it stays `ScaleMode::Fit`
  (`ShuyiSettings::DEFAULT_SCALE`), and `shuyi.ron`'s targets stay
  `scale: fit`.
- The Playdate: it shows its display 1:1, so the row is in `PC_ONLY`.
- The map's own zoom (`Row::MapZoom`), the text's size (1714) and tabs
  (1549).

**Either order:**
- 1619 (the *Frame rate* row) adds a neighboring row the same way. Whichever
  is second keeps the other's place. If neither is asked yet, ask both rows
  together, at most three questions in one message.
- 1549: if its tabs are built, the row goes with the display settings. If
  not, its list of coming rows already names this ticket: write Nick's answer
  there.
- 1168: with its part A done, the row is an entry of the list with its
  condition, not a `Row` variant.
- 1668: with it done, `scale` may already be among the engine's fields that
  are saved. Then skip step 4.

## Implementation steps

Expected size for B: about 25 production lines, 60 of tests, 25 of docs in
the game. The comparable code is another ready engine row, `Row::Fullscreen`.

1. Ask, and record the answer. If A, stop there.
2. With Nick's OK (question 3), file the engine ticket through the
   `engine-change` skill: `ScaleMode::Integer` shrinks the picture by the
   fraction that fits when even × 1 doesn't, as `Fit` does. Put its
   `engine#NNNN` in this ticket's `blocked_by`, and go on once the pin has it.
3. `crates/ui/src/screens/options.rs`: `Row::Scale` after `Row::Fullscreen`
   in `Row::ALL` (its length goes up by one), its key `options.row.scale`,
   `OptionRow::scale()` in `Row::option`, and the row in `PC_ONLY` (its
   length goes up by one too), with the reason in that const's doc comment.
4. `crates/ui/src/settings.rs`: `SettingsFile` gets
   `scale: Option<ScaleMode>` with `skip_serializing_if =
   "Option::is_none"`; `file` writes `s.scale` and `from_ron` reads it. The
   version stays 5: a missing field is `None`, the game's default.
5. `assets/lang/en/ui.ron`: `options.row.scale`, `options.value.sharp` and
   `options.value.fill`, with Nick's words.
6. ADR-0138: its consequence "A player who prefers whole pixels can't pick
   them yet" gets a note naming this ticket.

## Acceptance criteria

- [ ] `docs/design/options.md` no longer says "no Options row yet"; it has
      Nick's answer in his words.
- [ ] If B: a new profile, and settings saved before this ticket, still
      fill the window (`Ctx::scale_mode()` is `ScaleMode::Fit`).
- [ ] If B: the row is under `Fullscreen` on the PC and never on the
      Playdate; it follows Keep, Discard and `Restore defaults`; a kept pick
      survives a restart.
- [ ] If B: with whole steps picked, the game's console in an 800 × 600 window
      is placed inside it, with no edge cut.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system (one Options row is not one).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

For B (A needs only `cargo xtask ticket-lint`):

- Unit (`settings.rs`): no pick is left out of the saved text; both values
  round-trip; an old save reads as none picked.
- Unit (`screens/options/tests.rs`): the row in
  `every_setting_row_changes_its_own_setting` and
  `rows_show_their_values`; absent in
  `the_playdate_leaves_out_the_rows_that_mean_nothing_there`; Discard puts
  the old value back.
- Unit (`console.rs`): `ScaleMode::Integer` at 1920 × 1080 and at 800 × 600,
  beside `the_pc_console_fills_common_windows`.
- Snapshot: the Options screen's snapshots that gain the row.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
