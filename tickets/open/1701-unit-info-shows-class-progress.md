---
id: "1701"
title: Unit info shows the class level, the points to the next one, and the next thing the class teaches
type: feature
milestone: M5 Progression
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1701 — Unit info shows the class level, the points to the next one, and the next thing the class teaches

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

A player's unit earns class points in fights. Every 10 (tier 1) raise its
class level, some levels teach a spell, and level 10 is mastery, which
teaches a passive for good (`docs/design/progression.md`, *Class levels,
class points and mastery*). Mastery takes about six battles, and the player
can't look up how far along a unit is:

- Unit info's `Exile  Lv 1` is the **character** level
  (`crates/ui/src/screens/battle/info.rs`, `view`). Of the screens, only
  class choice reads `Unit::class_records` (`class_change.rs`,
  `column_view`), and it opens only from the debug menu (0606).
- A class level shows once, in the box after a fight (`Exile  CL 2 → 3`).
- In play, the passive and a spell taught later (the Mage's and the Mystic's
  at class level 5) are named nowhere before they are learned. The bottom
  third of unit info's right column is empty for most units.

## Nick input

**Decision**, one message (`ask-nick`), before the Playdate page, the tests
and the snapshots are made. Build steps 1 to 3 first and show him one
`frame-png` picture with the bought art, of a unit part-way through a class
level. Ask: *does this block belong on Unit info, and is this the place?*

- **A (recommended). Three lines under the spells:** `Class level 4/10` with
  a bar and the points left, the next thing the class teaches, and the
  mastery passive with its effect. Final Fantasy Tactics also gives each job
  a level of its own beside the character's, and lets the player look up
  what a job teaches. Downside: more to read on a full screen. Cost: this ticket.
- **B. Only the first line, under EXP.** Quieter, but it doesn't say what
  the points are for. Cost: about half.
- **C. Not here**, only where a class is changed (0606). The after-fight box
  stays unexplained. Cost: none; record the answer and close.
- Or describe your own.

Record the answer in `docs/design/look-and-feel.md`. The steps below
describe A.

## Scope

**In:**
- The class block for units of the **Player** side, as view data, painted by
  the glyph/picture skin and by the Playdate skin.

**Out (do not do):**
- Enemies and allies: they earn no class points; their screen stays as it is.
- Growth percentages, and a mark on the talent stat.
- The after-fight box (1683); cut skills and effects here (1662); how skills
  describe themselves (1728); promotion and seals (0606, 0184);
  Preparations (1727), camp and the side panel.
- The title, its cinematic shots and the debug tools: none paints this box.

**With other tickets:** 1662, 1720 (item icons) and 1723 (each spell's
numbers) change the same painter. Either order works: whoever comes second
keeps the class block whole and lets the spell list stop above it.

## Implementation steps

Expected size: about 130 production lines, judged by the supports list of
the same screen (`info::supports` and its painting).

1. **Core** (`crates/core/src/progression.rs`, pure): a function giving a
   unit's progress in its current class: class level, the cap
   (`ClassTable::class_level_cap`), points earned inside this level, points
   a level needs (`cp_per_class_level(classes, tier)`), the next spell to
   learn with its level, and the passives taught at the cap.
   - Level `n` starts at `(n - 1) × points per level`. Subtract saturating:
     the debug menu and the bots make mastered records with 0 points.
   - A missing record counts as `ClassRecord::UNLOCKED`, as in
     `grant_class_points`. An unknown class, or a tier needing 0 points,
     gives `None`.
   - Next spell: the lowest level above the current one in `ClassDef::spells`
     whose spell isn't in `unit.learned`.
   - Passives: leave out one the unit wouldn't learn, because it has the
     same or a higher rank of its family. That test is inside
     `Unit::learn_skill` (`crates/core/src/skill.rs`); move it to a helper
     both call.
2. **View** (`battle/view/info.rs`, `battle/info.rs`): add
   `class_progress: Option<InfoClassView>` to `InfoView`, holding ready
   text and the bar's numbers. `None` unless `unit.faction` is
   `Faction::Player`. Passive effects come from `skills::effect_text`. Add
   its lines to `InfoView::texts` (`view/texts.rs`).
   Text goes in `assets/lang/en/ui.ron` under `battle.info.class.*`. Write
   "Class level" in full: `Lv` beside it is the character level.
   - `Class level 4/10`, the bar, `7 to next`; at the cap a full bar and
     `Mastered`, with no other line.
   - `At 5: Frost`, only when a spell is still to come.
   - `At 10: Black Magic 1` and its effect, one per passive.
3. **PC skin** (`battle/glyph/info.rs`), right column (42 cells wide). In
   the picture look the last row inside the box is 27 (`INFO_FRAMED`), so
   the block takes at most rows 24 to 27 (the same rows in the glyph look)
   and keeps an empty row above it. `paint_spells` stops above that; if spells
   are left over, its last row says `+n more` (reuse 1662's text if it is
   there). The bar is 10 cells, as the HP bar: the 20 of the EXP bar don't fit
   (`Class level 4/10`, the bar and `7 to next` on one row).
   `glyph::progress::paint_exp_bar` always fills out of 20
   (`EXP_BAR_CELLS`, in `bar_cells`), so give `bar_cells` the bar's length
   and pass `rect.w`; its callers (the EXP box, the results screen and the
   Playdate's EXP box) keep their 20 cells and look the same.
   What isn't learned yet is `TextDim`. An effect goes after the skill's name when it fits, else on
   the row under it (`At 10: Bow Focus 2` and its effect don't fit one row).
   If two passives need more rows than there are, drop their effects first.
4. **Show Nick the frame** (above). Pictures stay under `target/`: none goes
   into a commit (ADR-0146). For a unit part-way through a level, change
   its record locally and don't commit that.
5. **Playdate skin** (`battle/playdate/info.rs`), page 1, left half, the
   rows under the stats: the same lines, 22 cells wide, a 4-cell bar
   (`meter_cells` and `bar_cells`, as `playdate/progress.rs`), no points and
   no effect text; at the cap `Mastered` goes on the row under the bar.
   A blank row stays above them unless a class needs four lines (the Mystic:
   a spell and two passives). The timed effects keep the right half.
   Update *Unit info* in `docs/design/playdate.md`.

## Acceptance criteria

- [ ] Nick's answer is in `docs/design/look-and-feel.md`, and the screen follows it.
- [ ] For a Mage at class level 4 with 33 points, unit info reads `Class level 4/10`, `7 to next`, `At 5: Frost`, and `At 10: Black Magic 1` with its effect.
- [ ] At class level 5 the Frost line is gone; a mastered class shows only `Class level 10/10`, a full bar and `Mastered`.
- [ ] Enemy and ally units show no class block, and `an_unnamed_enemys_info_screen_snapshot` doesn't change.
- [ ] Nothing in the block is cut or drawn over the frame, in the picture look, the glyph look and on the Playdate, for every class a player's unit can enter.
- [ ] No GDD part changes: this is one screen's layout (AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (core): level 1 with 0 points, inside a level, a level's first point,
  the cap with full and with 0 points; no record; an unknown class; a spell
  already learned; a passive whose higher rank the unit has.
- Property (core): after any run of `grant_class_points`, the points inside
  the level stay below what a level needs until mastery.
- View (never cells): the Mage cases, a mastered unit, an enemy, an ally.
- Skin: `bar_cells` at 4, 10 and 20 cells (empty, part, full); every class a
  player can enter fits its rows and width on the PC and the Playdate; more spells than fit end in `+n more`.
- Snapshot: player units' info screens re-recorded and looked at.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
