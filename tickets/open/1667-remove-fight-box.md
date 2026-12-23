---
id: "1667"
title: "Remove the old fight box: with combat animations off it only shows by accident"
type: infra
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1667 — Remove the old fight box: with combat animations off it only shows by accident

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; nothing was run.

The fight box (0404) was how a fight looked before the combat stage (0413):
a small window at the top of the map with both names, HP and the result.
Now a fight plays on the stage with **Combat animations** on, and with them
off "fights aren't shown at all" (`docs/design/look-and-feel.md`, *Combat
screen*). The box is still built whenever the mode is `Mode::Combat` with no
stage (`BattleScreen::view` in `crates/ui/src/screens/battle/mod.rs`). With
animations off, `apply` skips the playback at once, so it shows only by
accident:

1. **Behind a story line.** When a line stops the skipped fight, the box
   sits still behind the dialogue. `trigger_tests.rs` pins this.
2. **For one frame after an enemy's fight.** When an `AiAction` ends,
   `Mode::tick` returns the already skipped `Combat`, that frame is drawn,
   and only the next tick ends it.

`playback::box_view` also repeats the blink and result logic of
`stage::view_for`, which every change to fights has to keep in step (1093).

## Nick input

None. The design already says that these fights aren't shown. What the
player sees change: no still box behind a line and no one-frame flash, with
Combat animations off.

## Scope

**In** (paths under `crates/ui/src/screens/battle/`):
- Delete `view/fight_box.rs`, `glyph/fight_box.rs`, `playdate/fight_box.rs`,
  `playback::box_view`, `BattleView::fight_box` and its wiring, and the
  tests that only exercise the box.
- Keep what others use: the EXP and class boxes' rectangle, `result_text`,
  `Playback::blink` and `with_banner` (the stage uses these three).
- The Playdate's corner pop-ups stay hidden while a skipped fight waits
  behind a line.
- The documents and open tickets that still describe the box.

**Out (do not do):**
- Any change to the stage, the EXP, level-up and class pages, or their
  places. No snapshot changes.
- When map effects and sounds play around an enemy's fight (1651, 1660).
- 1234's other tidying.

**Either order with 1234:** its item 3 removes the blink and shown strike
written twice. Once the box is gone only `stage::view_for` computes them, so
`Playback::flash_on` and `shown_strike` aren't needed; only `result_text`
matching on `stage::blow` is left. If 1234 is still open, change its item 3,
Scope line, `flash_on` test and line estimate to say so. If it is done,
delete those two helpers if nothing but the stage calls them.

## Implementation steps

Expected size: about 220 production lines and 250 test lines removed, 20 and
50 added.

1. Write the "no frame" test below and see it fail on today's code.
2. **Move the shared rectangle.** `BOX` and `BOX_W` go from
   `glyph/fight_box.rs` into `glyph/progress.rs` (its `EXP_BOX` and class
   box use them); `box_rect` goes into `playdate/progress.rs`. Give them
   names and comments that don't mention the fight box. `BOX_COLUMNS`,
   `BOX_BAR_CELLS` and `columns` go.
3. **Playdate pop-ups.** `browsing()` in `playdate.rs` reads
   `view.fight_box`. Replace that with a plain fact in the view, for example
   `BattleView::fighting: bool` (the mode is `Mode::Combat`).
4. **Delete** the three files, `box_view`, the field, and its uses in
   `glyph.rs`, `playdate.rs`, `view.rs`, `view/texts.rs` and `mod.rs`.
   Remove helpers and imports the compiler then calls unused.
5. **Tests:**
   - `playback.rs`: delete
     `the_box_flashes_the_striker_then_shows_the_result_under_the_target`
     (`stage/tests.rs` covers the same beats). Move the box half of
     `a_reactions_name_takes_hits_place_or_goes_before_critical` to the
     stage: the same test calls `stage::view(&ctx(), &pb, None, "noon")` and
     its result reads `MELT -8` as the hit lands (`melted()` is private to
     these tests, so it stays here).
   - `art_tests.rs`: read the art's name from `pb.banner()`.
   - `trigger_tests.rs`,
     `a_scene_in_a_combat_plays_over_the_stage_or_the_plain_box`: with
     animations off, only the map is behind the line. Rename it.
   - `view_tests.rs`,
     `without_the_stage_the_fight_box_plays_then_the_exp_bar_and_both_go`:
     keep the part where the EXP bar follows the fight and closes. Rename.
   - `playdate/tests.rs`: delete the two box tests, and the box from the
     third (keep its EXP bar).
6. **Comments and documents:** `grep -rniE "fight.?box|box_view|plain box"
   crates docs tickets/open`. Fix:
   - `docs/design/playdate.md`: the list in the 1039 rules, *The fight box*,
     *The EXP bar* ("where the fight box was"), and "as in the fight box"
     under the stage's plates;
   - `docs/design/look-and-feel.md`, *Combat screen*: drop the offer to
     bring the old box back for the glyph look;
   - `docs/adr/0056-…md`: a status note, with this ticket, that §3's "0404's
     box is drawn instead" no longer holds and nothing is drawn;
   - open tickets 0068 (its list of screens) and 1093 (its Context says the
     box shows with animations off; no fight does, and its step 4 already
     sends no presses then), 1620, 1653, 1660 and 1723 where they name the
     box or `box_view`, if still open.
   Leave `docs/engine/friction.md` and `tickets/done/`: they are records.
7. Measure with `cargo xtask code-lines`.

## Acceptance criteria

- [ ] `grep -rniE "fight.?box|box_view|plain box" crates` finds nothing.
- [ ] With Combat animations off, no frame of an enemy phase shows a fight,
      and only the map is behind a line inside a fight.
- [ ] On the Playdate, the corner pop-ups are still hidden behind such a
      line.
- [ ] The EXP and class boxes are where they were on the PC and the
      Playdate: no snapshot changes.
- [ ] `playdate.md`, `look-and-feel.md`, ADR-0056 and the open tickets no
      longer say that the box is shown.
- [ ] All gates in the `run-gates` skill pass. No game system changes, so
      the game design document stays as it is.

## Tests required

- Unit, in `settings_tests.rs`: with animations off, play the enemy phases
  frame by frame (`ai_phases` and `through_ai_phases` show how) and paint
  each frame. Whenever `view.progress` is `None`, the cell at the EXP box's
  top-left corner isn't the box's `╔`. Assert that at least one enemy fight
  happened, or the test proves nothing.
- Unit: `browsing()` is false while a skipped fight waits behind a line.
- Snapshot: all battle and Playdate snapshots unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
