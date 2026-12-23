---
id: "1076"
title: "Playdate: the exit area and a downed enemy get looks of their own, and the map's marks are checked to differ"
type: bug
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1076 — Playdate: the exit area and a downed enemy get looks of their own

## Context

From the retro of the last 50 PRs (2026-10-22). 0319 (#393, the escape
objective and the boss who can't die) and the Playdate battle skin 1038
(#392) were built side by side, and 0319 gave the Playdate's map two
marks that reuse a look that already means something:

1. **The exit area looks like an enemy.** `assets/data/palettes/playdate.ron`
   sets `exit_area` to `#808080`, the same 50% checker as
   `map_enemy_tile`, which is how the Playdate tells enemies apart
   without colour (`docs/design/playdate.md`, *Telling things apart
   without colour*: "Enemies: the two letters on a grey tile"). The
   Playdate snapshot `it__playdate__playdate_battle.snap` now names the
   enemy tile's background `exit_area`.
2. **A downed enemy looks like your unit that has acted.**
   `crates/ui/src/map_view/playdate/units.rs`, `look`, draws a unit that
   `is_down()` with `inks.acted` whatever its side: an outlined white
   tile with black letters, which on the Playdate means "your unit, done
   this turn". Only its empty HP line differs.

Neither look is in `playdate.md`. Nick's rule (Q3 E) is that the
one-bit map tells these things apart without colour; Chapter 6 (0852)
is an escape map, so both show in Act 1 on the device Nick plays it on.

Since 1263 a role (`exit_area`) is an RGB value in `playdate.ron`, which is
only a name for a look, and `playdate@onebit.ron` beside it says how each
role is drawn; roles with the same value must have the same patterns (a
content test). `exit_area` and `map_enemy_tile` are both `#808080`
(`Dither50`). Taken by other marks of the map: `Dots` (move range),
`DiagonalDown` (attack and heal range), `Checker2` (danger zone), `VLines`
(`seize_point`), `Dither75` (`map_beast_tile`), `Dither25` (`map_unlit`)
and `HLines` (`map_glow`).

The pattern map's `distinct` groups name roles that must stay apart, and
`the_pattern_map_covers_every_role` (`crates/content/src/playdate_palette.rs`)
runs the engine's check of them. Today they hold the unit tiles in one
group and three ranges in another, so nothing compares `exit_area` with
an enemy's tile.

Amended 2026-12-22 (full audit): names the palette files as they are
since 1263, and checks the marks added since ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None before building. The two new looks are *the agent's starting looks*:
write them into `playdate.md` as such, show them in `cargo shuyi
frame-png --playdate` pictures in the PR, and list them in the
Completion notes for the Act 1 playtest's checklist (1064), where Nick
sees them on his Playdate.

## Scope

**In:**
- A look for the **exit area** that no other map mark has. Options, in
  order of preference: (a) a mark that isn't a fill, e.g. a border
  drawn round the area's edge in a style no range uses, or a glyph in
  each exit tile's corner, like the map's other marks in
  `map_view/playdate/marks.rs`; (b) a new RGB value for `exit_area` in
  `playdate.ron` with its own row in `playdate@onebit.ron` (any of the
  engine's patterns no other mark uses, edged or inverted). Either way
  `exit_area` no longer shares the enemy tile's value. Pick the one that
  reads at 1× on the device's 400 × 240 screen.
- A look for a **downed unit** that keeps its side: a downed enemy keeps
  the grey tile (or its letters' edge) and adds what says "down" (the
  outline, a glyph, letters without the edge); a downed player unit (if
  any battle downs one) likewise keeps its black tile's meaning, and a
  downed beast its dark grey tile.
- A test that the map's marks differ: every pair of fills that can be on
  the map at once is drawn by different patterns: `map_player_tile`,
  `map_enemy_tile`, `map_beast_tile`, `map_acted_tile`, `move_range`,
  `attack_range`, `danger_zone`, `exit_area`, `seize_point`, `map_unlit`
  and `map_glow`. One `distinct` group in `playdate@onebit.ron` can hold
  them all. `map_eyes` is a glyph's colour, not a fill, so compare it with
  the other glyph colours. Name each allowed pair beside its reason:
  `heal_range` = `attack_range` is decided (1037), and `map_eyes` shares
  black edged in white with `map_enemy_letters` and `map_marked_glyph`
  (its glyph tells it apart). If the test finds another clash, give the
  later mark a look of its own the same way.
- `playdate.md`: both looks under *the agent's starting rules from building
  the map*, with this ticket's number.
- The snapshot changes, reviewed.

**Either order with 1178:** if 1178 (the arrows at the map's edges on
the Playdate) is done, its arrows' role is in the distinct-marks test;
if not, 1178 adds it.

**1213** (the danger zone's edge from the kit's skins) is blocked by
engine#3203, so an exit-area border is drawn in
`map_view/playdate/marks.rs`, beside `danger_edges`; 1213 moves it onto
the kit's outline with the danger zone's. If 1213 is done after all,
`marks.rs` is gone: add `range::EXIT` to that outline.

**Out (do not do):**
- The PC skins (they have colour: the exit area's tint there is fine).
- Allies' and neutral units' looks (waiting for a chapter that has them).
- The arrows at the map's edges (1178).

## Implementation steps

1. **Read** `assets/data/palettes/playdate.ron` and `playdate@onebit.ron`,
   `map_view/playdate/units.rs`
   (`look`, `Inks`), `map_view/playdate/marks.rs`, the map scene's
   `range::EXIT`, `docs/design/playdate.md` (*Telling things apart
   without colour*, the 1037 starting rules) and the snapshots in
   `crates/ui/src/map_view/playdate/snapshots/`.
2. **The tests first**: the distinct marks (the pattern map's group, or a
   test in `map_view/playdate/tests.rs`) fail today on `exit_area` =
   `map_enemy_tile`; a test on `look` fails on a downed enemy's look = an
   acted player unit's.
3. Make the exit area's look; make `look` keep the side for a downed
   unit.
4. Pictures: `test_escape` (the exit area beside an enemy) and
   `test_hold` (the boss down beside one of your units that has acted),
   `cargo shuyi frame-png --playdate`.
5. `playdate.md` and the snapshots.

Expected size: about 40 production lines (the look's branch, the exit
mark), plus the test.

## Acceptance criteria

- [ ] The distinct-marks test passes, and fails if `exit_area` is set
      back to `#808080`.
- [ ] A downed enemy, a downed beast and an acted player unit all look
      different (a test on `look`).
- [ ] Both pictures are linked from the PR (private repository,
      `pictures/pr/1076/`, ADR-0146).
- [ ] `playdate.md` lists both looks as *the agent's starting rules*.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `look` for a downed enemy and a downed beast; the distinct-marks test.
- Snapshot: the Playdate map snapshots with the exit area and a downed
  unit.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
