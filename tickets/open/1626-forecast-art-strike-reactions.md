---
id: "1626"
title: The forecast counts and shows element reactions for Line Pierce and the area arts
type: bug
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1626 — The forecast counts and shows element reactions for Line Pierce and the area arts

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; nothing was run.

`docs/design/magic.md`, *The forecast always shows it*: every reaction an
attack would cause is in its forecast before the player commits (Nick:
"Always"). An art's extra strikes break this. Line Pierce strikes the unit
behind the target; Wide Swing, Comet Lance and Arrow Rain strike each unit
of an area **instead of** a combat, the picked target included.

- `one_strike` (`crates/core/src/battle/arts.rs`) works out such a strike's
  numbers without `set_boosts`, so with no ×1.5 (melt, vaporize) or +5
  (ignite). `preview_attack_after` takes that plain damage off the row's HP.
- When the attack is played, `clash` (`battle.rs`) does set the boosts and
  honors a Deflect stance, so the result differs from the row.
- `preview_attack_after` fills `reactions` and `tiles` only if
  `step.fights()`, which is false for every area art: no reaction line, even
  for the picked target.

1439 left this out because no art struck with an element until 1441. 1441
then gave every art its user's element, and nothing came back to it.

**Reproduce it (Chapter 1's party can):** a Fire unit with Spear D uses Line
Pierce on enemy A while enemy B, right behind A, stands on a wet tile (which
counts as a Water mark). If the plain hit does 10, B's row takes 10 off.
Expected: 15 off, with a `Vaporize ×1.5` line. Actual when played: B loses
15, which can be a kill the panel never showed.

## Nick input

`None.` The rule is decided. Only if the lines don't fit the panel (step 6),
show him a mock-up of two or three layouts before building one.

## Scope

**In:**
- The right numbers in every struck row: boosts, Deflect, Absorb.
- The mark and tile reactions of every such strike in `AttackPreview`.
- Their lines in the forecast panel, in every skin that draws it: the
  battle's shared panel (`glyph/forecast.rs`, which the picture look uses
  too) and the Playdate's (`playdate/forecast.rs`).

**Out (do not do):**
- **Chaining.** Rows are worked out from the board as it stands before the
  attack. What an earlier strike's reaction would change for a later row
  (a swirl's mark, a push, a new tile state) is not followed. Say so in the
  docs of `AttackPreview` and in `magic.md`.
- Reaction damage in the HP rows or the kill mark: the reaction's line
  shows it, as for the main combat today.
- The AI's odds (1627). `attack_forecast` hands the AI these same forecasts,
  but its odds ignore boosts until 1627. Either order works; the second one
  to land runs `cargo xtask playtest` with both in.
- Previews of tile casts and kicks (1654).
- The title, its cinematic shots and the debug tools don't draw this panel.

## Implementation steps

Expected size: about 60 production lines in `core`, 60 in `ui`, 250 of tests.

1. **Boosts.** In `one_strike`, call `set_boosts` with the striker at
   `fight.dest`, the victim on its tile and `[element, Element::None]`, and
   fill `forecast.reactions` through `reactions(…)` first, as `plan_attack`
   does. Do the same in `chain_strikes` with the ally on its own tile (its
   weapon has no element today; 1099 changes that). `clash` works these out
   again from the live board, so play doesn't change.
2. **Rows.** In `preview_attack_after`, take a row's HP from
   `if_all_hit(&s.forecast, …)` rather than `before - damage`: it already
   knows boosts, a deflected strike (no HP change) and Absorb (which heals).
3. **Once per unit.** Only Chain Strike strikes a unit twice. The first hit
   uses up a Deflect, and the mark if that hit has an element. If the main
   combat or an earlier row already struck a unit (it is in `left`), clear
   the row's deflects, and its boosts if one of those strikes had an
   element, before step 2.
4. **Reactions.** For each strike that isn't deflected, at a unit no earlier
   strike with an element was made at, add `preview_reaction` and `preview_tile_reaction`, in strike
   order after the main combat's. Give `TileReactionPreview` the unit struck
   (`at`), as `ReactionPreview` has. Correct the doc comment that says an
   art's strikes show none.
5. **Lines.** `reaction_notes` (`crates/ui/src/screens/battle/forecast/reactions.rs`)
   groups by striker only. Group by striker and unit struck. When the
   reactions reach more than one unit, start a group's first row with the
   struck unit's name, in the form the counter's row has today
   (`Counter: Frozen`). Names and text go through `Words` and the language
   files.
6. **Room.** `paint_notes` drops the rows that don't fit, without a sign.
   Measure it: Line Pierce with two reactions, and Arrow Rain on five units
   with a reaction each, in both skins. If lines are lost in a case a player
   can reach, make the mock-ups (`ascii-art` skill, `cargo shuyi frame-png`)
   and ask Nick through `ask-nick`.
7. `cargo shuyi frame-png` pictures of a Line Pierce and an area art, shown
   to Nick with the PR and never committed (ADR-0146).

## Acceptance criteria

- [ ] In the case above B's row and the played damage agree, and the panel
      names the reaction and B.
- [ ] An area art on a marked target shows the target's reaction; its row
      agrees with the panel's main numbers.
- [ ] A row for a unit on Deflect shows no HP lost; for an absorbing one it
      shows the healing.
- [ ] No replay, bot win or combat result changes from this ticket alone.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md
      rule 11), or the ticket changes no game system (expected: none).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`core`, `battle/tests/strikes.rs` and `marks.rs`): Line Pierce with
  the unit behind marked Oil, Water and Ice, and on a wet tile; Wide Swing on
  a marked target and a marked side unit; Arrow Rain at a deflecting unit; an
  absorbing victim; Fire on a second victim in a forest with no mark.
- Property (`core`): with hit 100 and crit 0, each row's HP after equals the
  strike's `target_hp_after` when the attack is applied, for attacks where no
  earlier strike's reaction touched that unit.
- Unit (`ui`): `reaction_notes` with one unit (unchanged text), with two
  units, and with a counter as well.
- Snapshot: the panel with two struck units that react, in both skins.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
