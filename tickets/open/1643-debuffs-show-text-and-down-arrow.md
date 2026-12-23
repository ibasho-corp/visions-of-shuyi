---
id: "1643"
title: "Disarmed, marked, off-balance and rooted units show what is wrong with them, and a down arrow"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1643 — Disarmed, marked, off-balance and rooted units show what is wrong with them, and a down arrow

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; no picture was taken.

A unit's timed effects are `TimedMods` (`crates/core/src/skill.rs`), which
hold `CombatMods` (`crates/core/src/combat.rs`). Lists of their fields
kept by hand fell behind the structs:

- `mods_text` (`crates/ui/src/screens/battle/skills.rs`) leaves out
  `avoid_debuff`, `hit_taken`, `crit_taken`, `cascade`, `power` and
  `mitigation`; `timed_text` leaves out `disarmed` and `rooted`.
- `hinders` (`crates/ui/src/map_view/scene.rs`) looks at none of
  `avoid_debuff`, `hit_taken`, `crit_taken`, `disarmed` and `rooted`, and
  `UnitView::of` shows a bonus for every effect that doesn't hinder.
- `Check::mods` and `Check::timed` (`crates/content/src/skill/ranks.rs`),
  which hold a higher skill rank to "the same skill with bigger numbers",
  compare 11 of the 17 `CombatMods` fields and none of `stops_enemies`,
  `reaction`, `disarmed` and `rooted`. No skill today is wrong because of
  it.

**Steps:** hit a unit with the art that disarms, the one that marks or the
one that puts it off balance (`arts.ron`: `on_first_hit_status`,
`on_first_hit_avoid`), or freeze the wet tile it stands on. Look at it on
the map, then open its unit info.

**Expected:** the down arrow of a penalty (`look-and-feel.md`, *A sprite
unit under an effect*: up for a bonus, down for a penalty), and a line that says what the effect does.

**Actual:** the up arrow of a bonus; unit info shows the effect's name, an
empty line and until when it lasts.

## Nick input

None. Nick decided the two arrows (0039). *Which arrow* is Claude's
starting rule (0436): "an effect that lowers any of the unit's numbers is a
penalty", written before these four effects. Read to the letter it calls
disarmed and rooted a bonus, so this ticket completes it. Keep its
*Claude's starting rule* mark.

## Scope

**In:**
- The missing cases in `mods_text`, `timed_text`, `hinders` and the rank
  checks.
- In those functions and in `CombatMods::add` (already complete), take the
  structs apart by naming every field, with no `..`, so that a new field
  doesn't compile until each list handles it.
- Words in `assets/lang/en/ui.ron` for the unit's own effects.
- *Which arrow* in `docs/design/look-and-feel.md` names disarmed, marked,
  off balance and rooted as penalties.

**Out (do not do):**
- How many effects and skills unit info can hold: 1662.
- What these effects do in a fight (1627, 1628).
- The arts' own notes (`battle.art.note.*`): they describe the attacker's
  art ("disarms on hit") and stay as they are.

## Implementation steps

Expected size: about 60 production lines, 100 of tests.

1. Write the failing tests first (below).
2. `hinders`: also true when `avoid_debuff`, `hit_taken` or `crit_taken`
   is above 0, or `disarmed` or `rooted` is set. Those three numbers are
   stored positive although they hurt the unit. The flags that only help
   are named and ignored.
3. `mods_text` and `timed_text`:
   - `avoid_debuff: n` reads as avoid lowered by `n`, through the existing
     `battle.mods.avoid` (`-20 avo`);
   - new keys for hit and crit taken, disarmed and rooted, for example
     `hit taken +20`, `disarmed`, `can't move`;
   - `cascade`, `power` and `mitigation` can reuse the words of
     `battle.art.desc.*` (`art_list.rs` builds them today; share the
     helper). `art_effect_text` calls `mods_text` with `hit` alone, so
     nothing shows twice.
   The effects column cuts a line at 18 cells in the glyph skin
   (`EFFECT_W`) and 22 on the Playdate (`HALF_W`). A mark carries hit and
   crit together (20 and 10), so give the pair wording that fits in 18, or
   say in the PR that the end is cut and add a line to 1662 if it is still
   open.
4. Ranks: `number` for the fields that add (`avoid_debuff`, `hit_taken`,
   `crit_taken`, `cascade`), `same` for `power`, `mitigation`,
   `stops_enemies`, `reaction`, `disarmed` and `rooted`.
5. The other callers of `mods_text` and `timed_text` (skill lists, an
   art's stance note) keep their text: no snapshot of theirs changes. The
   map skins, the Playdate's and the cinematic read `UnitView`'s bonus and
   penalty and need no change.

## Acceptance criteria

- [ ] `UnitView::of` a unit that is only disarmed, only marked, only off
      balance or only rooted has `penalty` and not `bonus` (one test each,
      in `map_view/scene/tests.rs`, reading the scene).
- [ ] Each of the four gives its own text in `timed_text`; none says "on
      hit".
- [ ] `every_effect_an_art_leaves_has_a_text`: for every art in the
      content tables, `first_hit_mods()` and the stance have a non-empty
      `timed_text`, and `first_hit_mods()` hinders.
- [ ] A rank 2 that differs from rank 1 only in `reaction` or `disarmed`
      is refused, in `skill/ranks`'s tests.
- [ ] `mods_text`, `timed_text`, `hinders`, the two rank checks and
      `CombatMods::add` take the structs apart with no `..`: a field added
      to `CombatMods` for a try fails to compile in each list of its
      fields.
- [ ] A `cargo shuyi frame-png` picture of unit info on a disarmed unit,
      linked from the PR and not committed (ADR-0146).
- [ ] The ticket changes no game system: no GDD part changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the texts, `hinders`, the rank checks.
- Snapshot: unit info with one of the four effects.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
