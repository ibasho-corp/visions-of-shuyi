---
id: "1530"
title: "The battle's scene counts the game's battles, for the ship bar's levels"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["1527"]
nick_input: none
completed:
---

# 1530 — The battle's scene counts the game's battles, for the ship bar's levels

## Context

Ticket 1527 wrote `play.ron`'s ship bar. Its `levels` part reads a
pointer into the scene in play that counts the game's levels (a number,
or a list with an item a level) and wants at least `min`:

```
FAIL  levels [SH2209]
      ship.levels isn't written: say where the scene in play counts the levels and the fewest, levels: (at: "/scene/data/levels", min: 3)
```

The battle's scene data (`crates/tools/src/game_tools/scene.rs`,
`battle_data`) holds `turn`, `phase`, `units`, `fallen`, `down`,
`escaped` and `outcome`, and nothing that counts the battles the game
ships, so 1527 left `levels` out of the bar with a comment.

## Nick input

None.

## Scope

**In:**
- A value in the battle's scene data (the tools' scene, not `core`'s
  state) that counts the game's story battles from the loaded content
  (`ctx.game.content`), as a number or a list of their ids.
- `play.ron`'s `ship: (levels: (at: ..., min: N))`, with `N` the number of
  story battles the content holds when this ticket is worked (read from
  the content, never invented), and the comment 1527 left replaced.

**Out (do not do):**
- Adding or changing battles.
- The bar's other failing parts (1529, 1531–1533).

## Implementation steps

1. Find where the content lists the story battles (the world map's
   `NodeKind::StoryBattle`, or `content.battles`), and which ones count
   (test battles from `assets-test/` don't).
2. Add the value to `battle_data`'s answer; it has the harness, so the
   content is at hand.
3. Write `levels` in `play.ron`; run `cargo shuyi verify --complete`.

About 15 lines of Rust and 3 of `play.ron`.

## Acceptance criteria

- [ ] `cargo shuyi verify --complete` reports `pass  levels`.
- [ ] `cargo shuyi verify` still passes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the tools' scene of a battle holds the count, and test battles
  aren't in it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
