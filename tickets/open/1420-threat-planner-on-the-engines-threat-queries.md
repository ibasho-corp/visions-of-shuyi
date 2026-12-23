---
id: "1420"
title: "The threat planner and threat areas on the engine's threat queries"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["1419", "engine#2152"]
nick_input: none
completed:
---

# 1420 — The threat planner on the engine's threat queries

## Context

The third engine-friction sweep (1397) found that `ThreatPlanner` and
`ThreatAreas` (`crates/core/src/movement.rs`, about lines 637–934) are
written in the game and named in no engine ticket. They work out which
hostile units could strike a unit if it stood on a tile. Each hostile
unit is searched once, and searched again only when the unit's new tile
could change its moves. That is about 280 code lines, plus the caches
in `crates/ui/src/screens/battle/threat.rs` that drive them, against
about 60. Engine ticket 2152 adds them to the tactics kit, generic over
the piece and the search.

This ticket is blocked by 1419: the planner's searches are the reach that
1419 moves onto engine 2151, so doing it after changes those calls only
once.

Three leftovers beside the planner go with it:

- **The zone is searched twice.** `ThreatAreas::new` searches the same
  hostile units as `danger_zone`, for the same areas (one rule since
  0450). `ThreatDisplay` (`battle/threat.rs`) uses both: with the danger
  zone shown and the cursor on one of the player's units, each enemy is
  searched twice after a command.
- **The AI keeps an old rule.** `ai_danger_zone` counts a unit that never
  moves (`AiBehavior::Stationary`) as if it walked; the player's zone,
  since 0450, counts it from its own tile only. `AreaFn` and the `area`
  argument of `hostile_threats` and `zone_of` exist only for that. Every
  `Stationary` unit in the built battles is an enemy, so enemy turns
  should stay the same. Only the AI playing the player's side (the bots)
  or a green unit can see a difference, and there the old rule is wrong.
- **A slow path only tests call.** `threat_enemies` (`battle/threat.rs`)
  is called only by `battle/threat_tests.rs`, and the free `threats_at`
  (`movement.rs`) only by it and by core's tests. It is the slow answer
  the planner and the areas are checked against, so the tests keep it.

Amended 2026-12-22 (full audit): these three were added, and the done
blocker 1180 dropped ([report](../../docs/research/2026-12-22-full-audit.md)). They are a
clean-up, not a speed-up: nobody has measured the time they save.

## Nick input

None.

## Scope

**In:**
- Move the pin past engine 2152 (`engine-change` skill, §7) if it isn't
  there yet.
- `ThreatPlanner` and `ThreatAreas` become the engine's, built with the
  game's closures:
  - the search with a unit off the map (`movement::search`'s `absent`);
  - the ranges;
  - `AiBehavior::Stationary`;
  - the stance that stops enemies.
- `battle/threat.rs` keeps its display and its caches, on the engine's
  types.
- **One set of areas.** On a lit map, `ThreatDisplay`'s danger zone is the
  union of the kept `ThreatAreas`' areas, which `battle_changed` keeps for
  the arrows instead of dropping. A dark floor keeps its own search
  (`danger_tiles`), as only the units the player sees count there. The
  public `danger_zone` stays: that search, the AI and the tests call it.
  If another ticket already made the display share the areas, only move
  that onto the engine's type.
- **One danger rule.** `Planner::danger` (`ai.rs`) calls `danger_zone`.
  `ai_danger_zone`, `AreaFn` and the `area` arguments go;
  `hostile_threats` calls `threat_tiles`.
- **The slow path is the tests'.** `threat_enemies` and its re-export in
  `battle/mod.rs` go. The free `threats_at` leaves core's public API
  (`lib.rs`) and becomes a `#[cfg(test)] pub(crate)` helper that the tests
  in `movement/tests.rs` and `ai/tests.rs` reach.

**Out (do not do):**
- Any change to which threats are shown.
- Tuning the AI or a battle if a bots' number moves: report it.
- Keeping some enemies' searches across commands.

## Implementation steps

1. Write the engine-friction estimate first: about 325 lines removed and
   50 added.
2. Move the pin and build the engine's planner from the game's
   closures.
3. Delete the marked code (`// engine-friction: engine#2152`).
4. Make the danger zone from the kept areas. engine#2152 as written names
   no way to read the areas or their union. If the type at the pin has
   none, that needs an engine change (Nick's OK first, the
   `engine-change` skill): the union of all the areas a `ThreatAreas`
   keeps. Until then the zone keeps its own search, with a marker.
5. Move the AI to the one rule. In `battle/tests/mount.rs`, the test of
   the rider on foot keeps one of its two zones. The scenes of `holding`
   in `ai/tests.rs` don't change, as that enemy is walled in; only the
   comment does. Correct the old-rule notes in the docs of `ai.rs` and
   `movement.rs`.
6. Run the baseline bot and the three personas on every built Act 1
   battle before and after (`cargo xtask playtest <battle> --bot
   baseline`, then `--bot all`), and put any change in the PR.
7. Move `threats_at`, and delete `threat_enemies`: `threat_tests.rs` asks
   a fresh `ThreatDisplay`'s `arrows` instead, for the same tiles. Correct
   the text and doc links that name `threats_at`: `movement.rs`,
   `battle/threat.rs`, `docs/design/turn-structure.md` (*Threat arrows*;
   the function's name only) and `docs/engine/boundary.md`.
8. Run the threat tests: `movement` tests, `battle/threat_tests.rs`,
   and the search-count tests (`search-count` feature, 1247 and 1251).
   Each must give the same answers with no more searches.

## Acceptance criteria

- [ ] `grep -rn "engine#2152" crates` finds nothing.
- [ ] The threat tests expect the same answers as before (how
      `threat_tests.rs` asks may change), with the search counts the same
      or lower.
- [ ] `grep -rnE "threat_enemies|ai_danger_zone|AreaFn" crates` finds
      nothing, and `threats_at` isn't in core's `lib.rs`.
- [ ] On a lit map, with the danger zone shown and the cursor on one of
      the player's units, each enemy that moves is searched once after a
      command (or the marker of step 4 says why not yet).
- [ ] The bots' numbers before and after are in the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the existing ones; the AI's zone counts a `Stationary` enemy from
  its own tile only.
- Property: over the random battles of `movement/tests.rs`, the union of
  the kept areas equals `danger_zone`.
- Unit: the search count of the shown zone, beside the arrows'.

## Completion notes

*(Filled in by the session that completes the ticket.)*
