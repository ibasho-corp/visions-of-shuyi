---
id: "1529"
title: "The ship bar's pause sees the battle's map menu"
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1527"]
nick_input: none
completed:
---

# 1529 — The ship bar's pause sees the battle's map menu

## Context

Ticket 1527 wrote `play.ron`'s ship bar and ran `cargo shuyi verify
--complete` (engine 4002, engine PR #987). Its `pause` part failed:

```
FAIL  pause [SH2203]
      in play, ship.pause opens "battle", not the pause screen "pause" (ship.pause_screen)
```

The game does pause: Cancel with nothing to cancel opens the map menu
(Options, Save, End turn; `docs/design/controls.md`, the Map menu row).
But the map menu is a mode of the battle screen (`Mode::MapMenu`,
`crates/ui/src/screens/battle/mode.rs`, `map_menu.rs`), not a screen, and
the bar's pause check (the engine's `crates/cli/src/contract/verify/ship.rs`,
`fn pause`) compares the top screen's name with `ship.pause_screen`. The
battle's scene data (`crates/tools/src/game_tools/scene.rs`,
`battle_data`) doesn't say the menu is open either.

Setting `pause_screen: "battle"` would pass without checking anything
(AGENTS.md rule 5: never weaken a gate).

## Nick input

None.

## Scope

**In:**
- Make the bar's `pause` part hold for the map menu, by one of:
  1. an engine change: the bar's pause also accepts a scene pointer that
     says play is paused (a `pause_at`-style field of `ship:`), with the
     battle's scene data saying the map menu is open; or
  2. game-side: the map menu as a screen of its own pushed over the
     battle, if the battle's code makes that small.
  Judge it with the `engine-friction` skill; the engine route follows
  `engine-change` and waits for Nick's OK before the engine ticket or PR.
- `play.ron`'s `ship:` written for it; its comment on `pause` updated.

**Out (do not do):**
- Any change to what the map menu holds or how it opens (a design
  question: `docs/design/controls.md`).
- The bar's other failing parts (1530–1533).

## Implementation steps

1. Read the engine's `fn pause` and `Ship` at the pin, and the battle's
   map menu mode.
2. Pick the route (above), with the estimate (ADR-0092).
3. Write `play.ron`'s `pause`/`pause_screen` (or the new field); run
   `cargo shuyi verify --complete` and record the `pause` line.

## Acceptance criteria

- [ ] `cargo shuyi verify --complete` reports `pass  pause`.
- [ ] `cargo shuyi verify` still passes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `cargo shuyi verify --complete`'s `pause` line; a Harness
  or tools test that Cancel on an idle battle opens the map menu as the
  bar reads it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
