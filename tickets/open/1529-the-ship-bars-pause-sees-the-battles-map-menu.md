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

Ticket 1531 edits the same `ship:` block of `play.ron`: never work the two
in parallel. The bar's pause starts from where `ship.play` ends, and today
that is the lead's element question, not the battle: 1531 adds the missing
Confirm, so work 1531 first, or add that Confirm here.
Amended 2026-12-22 (full audit): that order, and who makes the release wait
on the bar ([report](../../docs/research/2026-12-22-full-audit.md)).
*Proposal for Nick:* fold this ticket into 1531.

## Nick input

None.

## Scope

**In:**
- Make the bar's `pause` part hold for the map menu with the engine's
  `ship: pause_at` (engine 4048, engine PR #1017, in the pin since the
  move of 2026-12-17): `battle_data` (`crates/tools/src/game_tools/scene.rs`)
  gains a `map_menu` boolean, true while the battle is in
  `Mode::MapMenu`, and `play.ron`'s `ship:` writes
  `pause_at: "/scene/data/map_menu"` beside `pause: [act("Cancel")]`
  (`pause_screen` left at the engine's default).
- `play.ron`'s `ship:` written for it; its comment on `pause` updated
  (the comment's "fails (SH2203): ticket 1529" goes).
- **The release waits on the bar:** the last of 1529, 1531, 1532 and 1533
  to land makes the `package` job wait on `ship-bar`. See that bullet in
  1533's Scope; if this ticket is the last, do it here.

**Out (do not do):**
- Any change to what the map menu holds or how it opens (a design
  question: `docs/design/controls.md`).
- The bar's other failing parts (1531, 1532, 1533).

## Implementation steps

1. Read the engine's `fn pause` and `Ship::pause_at` at the pin (`cargo
   shuyi docs pause_at`; `cargo shuyi explain SH2203`), and the battle's
   map menu mode.
2. Estimate the lines (ADR-0092): the scene field and its test, and
   `play.ron`; done by the pin move of 2026-12-17 for the engine half.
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
- Unit: a tools test that `battle_data` has `map_menu: false` on an idle
  battle and `true` after Cancel.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
