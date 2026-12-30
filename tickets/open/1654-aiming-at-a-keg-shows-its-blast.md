---
id: "1654"
title: "Aiming a spell at a powder keg shows the fuse it lights and the blast to come"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1444"]
nick_input: none
completed:
---

# 1654 — Aiming a spell at a powder keg shows the fuse it lights and the blast to come

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). An attack spell cast
at a keg's tile lights its fuse: three enemy actions later it blows, for 10 to
every unit in its cross ([`magic.md`](../../docs/design/magic.md), *Powder
kegs*). While the player aims, nothing says so: no line about the fuse, no
tint on the tiles the blast would reach. `blast_tiles`
(`crates/core/src/battle/kegs.rs`) works those tiles out.

No shipped battle has a keg yet; 1444 may place some, so this goes first.
1769 rewrote how a spell is aimed at a tile: read the code of the day
(`crates/ui/src/screens/battle/magic.rs`, `Mode::CastTarget`) before
planning, and drop what it already shows.

## Nick input

None: no rule changes. *The agent's starting rules*, new on screen, so list
them in the Completion notes for him:

- The line names the event and the enemy actions left, and no unit's damage,
  since units move before the keg goes off.
- The blast is tinted with the lit keg's tint (`range::BLAST`), kegs that
  would go off next included.

## Scope

**In:**
- The text and tints above, in the map scene (ADR-0038), so
  every map skin draws them, the Playdate's too.
- Words through text keys: `assets/lang/en/ui.ron` and the test pack
  `assets-test/lang/test/ui.ron`.

**Out (do not do):**
- Any number or rule; casts at units, which have the forecast.
- Showing the blast once it happens (1653), the countdown on a lit keg (1751),
  sounds (1666), the bots (1638).

## Implementation steps

Expected size (ADR-0092): about 60 production lines, 120 of tests.

1. **Core.** One query for a cast at a keg's tile: the fuse it lights (or
   that it is lit already) and the blast's tiles, chained kegs included. It
   never rolls and never plays an Overwatch shot at the caster's move, which
   would give the battle's luck away.
2. **The screen.** Fill the panel and the message from it when the target
   changes, never each frame, and add the tint in `add_ranges`.
3. **The dark.** On a dark floor, tint only tiles in the player's sight.
4. `cargo shuyi frame-png` pictures on `test_kegs`, shown with the PR and
   never committed (ADR-0146).

## Acceptance criteria

- [ ] On `test_kegs`, aiming any attack spell at an unlit keg says that its
      fuse is lit and for how many enemy actions, and tints its blast.
- [ ] Aiming at a lit keg says it is lit already.
- [ ] No GDD part changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`core`): the query for one keg, for a chain of two and beside a wall;
  the same answer for any seed with an Overwatch enemy in reach.
- Screen, reading the view and the scene: the acceptance cases; a dark floor.
- Snapshot: the panel with a keg's preview, PC and Playdate.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
