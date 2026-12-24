---
id: "1094"
title: "Steal the Turn: a perfect parry freezes the enemy phase for one move of yours"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1093"]
nick_input: answer-first
completed:
---

# 1094 — Steal the Turn

## Context

Nick's search for the game's storefront hook (2026-11-16) chose
legendary beasts fought as a raid, on top of three battle systems that
make the enemy's turn the exciting part (0085–0088, 0772, 1091–1099,
1275–1281). The third is **Steal the Turn**: a perfect parry freezes the
current enemy (or beast) phase, the world drains to grey, one of your
units gets one move, then the phase resumes from the changed board.
Nick: "this sounds more interesting"; on the grey freeze, "yea this
sounds ok"; of a rough animation of it, "works quite well". 1280 uses
it. (0087, 2026-11-30: every break gives the rare material, so 1098 no
longer reads the stolen move.)

**The rules come from 0086's answers** in `docs/design/timing.md`,
*Steal the Turn*: when (any perfect parry or only against bosses and
beasts; how many per phase), who moves (the parrier, any unit, or the
parrier or an ally next to them), what the move is (full action, act
only, move only; arts, spells, items; the parried unit as a target), a
unit that already acted, and the look (grey, banner, reduced flash).
Where they differ from the sketch here, the decision wins.

What it builds on:
- 1092: a strike records its press (`Strike::press` in
  `crates/core/src/combat.rs`), so a perfect parry is in the command's
  `Event::CombatResolved`; 1093 shows it and its flash. On the Playdate
  every press is Good until 1093's follow-up ticket, so no steal happens
  there before it: its look is tested from a scripted state.
- Phases (`turn-structure.md`; `Phase`, `end_phase`, `start_phase`,
  `check_ready` in `crates/core/src/battle.rs`): a unit acts only in its
  own phase, once. A move after an attack is a `PendingMove` answered by
  `Command::MoveAfter`, which `legal_commands` (`crates/core/src/legal.rs`)
  and `next_command` (`crates/core/src/ai.rs`) handle first.
- The engine's bot loop and history ask `Sides::side_to_move` (the
  phase today, `impl Sides for BattleState`). The game's own loops ask
  `state.phase()`: `crates/bots/src/record.rs` (`play_others`,
  `try_phase`), `crates/bots/src/testkit.rs` (`next_player_phase`),
  `crates/playdate/src/chapter_1.rs`; the battle screen's `ai_phase()`
  (`crates/ui/src/screens/battle/mod.rs`). So do the screen's checks of
  what the player may do now (step 7).
- The map's look: units are `UnitView`s
  (`crates/ui/src/map_view/scene.rs`) painted by `GlyphUnits`,
  `SpriteUnits` and `OneBitUnits`; the ground by the kit's skins through
  `MapSkin::paint` and `with_looks` (`crates/ui/src/map_view/skin.rs`);
  a map's light greys and tints the ground's pictures
  (`assets/data/lighting.ron`, ADR-0058) but not the glyph map.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the list of phase
checks a stolen move must pass, and old saves keep loading.

## Nick input

**Answer first:** ticket 0086 (through 1093). Nothing after merge:
verified by tests and `cargo shuyi frame-png` pictures; how a steal
feels goes in Completion notes for a later playtest.

## Scope

**In:**
- The steal in `core`: when it starts, who may move and how, the
  command that uses it (or passes), the resume, one per phase (or
  0086's count), its events, and saving it with the battle.
- Everyone who asks whose move it is asks `side_to_move`; what ends the
  player's phase still asks `phase()`.
- The battle screen hands control to the player mid-phase and back,
  with the banner, the grey world in every map skin and the help bar.
- A reduced-flash option, if 0086 decides one.
- **Either order with 1095** (the Beast Phase): the steal is written
  for any AI phase. If 1095 is done, a parried beast blow steals too
  (`a_perfect_parry_in_the_beast_phase_steals_the_turn` here); if not,
  1095 adds that test.

**Out (do not do):**
- The Beast Phase itself (1095).
- Bots that parry perfectly (they press Good, so never steal; tests
  script the steal).

## Implementation steps

Expected size (ADR-0092): about **670 production lines**: `core` ~300,
`bots` ~20, `ui` ~350 (control, banner, the grey world, help).
Comparable: 0326's Overwatch (an action in the enemy's phase) with its
look on the map. Measure with `cargo xtask code-lines`; at 3× run
`engine-friction`.

1. Read `docs/design/timing.md`, `turn-structure.md`, ADR-0004, ADR-0020,
   ADR-0039, the *Versions* docs of `crates/core/src/save.rs` and 1092's
   ADR.
2. **The state.** `BattleState::stolen: Option<StolenMove { phase,
   parrier, movers }>` and the phase's steal count, with `pub fn
   stolen(&self)`. Both are saved, and left out of a save at their
   default (`#[serde(default, skip_serializing_if = ..)]`), as
   `Campaign::world` is. So `SAVE_VERSION` stays and players' saves still
   load: a save of another version is refused, not migrated. Raise it only
   if this can't be done, and say why in the PR.
3. **It starts** at the end of an AI unit's action (after its
   `MoveAfter`, if it gets one), when that command's combats hold a
   perfect parry by a player unit, the battle isn't over, the phase has
   a steal left and 0086's other conditions hold:
   `Event::TurnStolen { phase, parrier }`, after `UnitActed`.
4. **During it.** `side_to_move()` is `Phase::Player`; `phase()` stays
   the AI's. `check` accepts only an `Act` (with presses or without) by a
   unit in `movers`, shaped as 0086 says (a move-only steal is `Wait`; an
   act-without-moving steal has `dest` its own tile), and its
   `MoveAfter`. The stolen move ignores `acted` (`check_ready` takes the
   steal into account) and leaves the unit's flag as it was before.
   `Wait` on its own tile passes. Anything else is
   `CommandError::TurnStolen`. `legal_commands` lists only those
   commands; `next_command` returns `None` while a steal is open.
5. **It ends** after the stolen action (and its `MoveAfter`):
   `Event::TurnResumed { phase }`, then the outcome check; the AI goes
   on. A steal never starts in a stolen move. Write the rules in
   `battle.rs`'s *Phases* (on `Phase`'s docs since 1510, 2026-12-15).
6. **Whose move.** `impl Sides for BattleState`: `side_to_move` is the
   player during a steal. Switch the game's loops to it:
   `crates/bots/src/record.rs` (`play_others`, `try_phase`),
   `crates/bots/src/testkit.rs`, `crates/playdate/src/chapter_1.rs` and
   `BattleScreen::ai_phase()`. Then grep `crates` for `phase() ==
   Phase::Player`, `phase() != Phase::Player` and `== state.phase()`, and
   judge each by step 7's rule.
7. **What the player may do now** (`crates/ui/src/screens/battle/`):
   - These ask `side_to_move`: `threat.rs` (`threat_target`), `doable.rs`
     (`any_left`), `guide.rs` (`settle_lessons`).
   - Whether a unit can be picked (`is_ready` in `mod.rs`,
     `is_ready_player` in `mode.rs`) compares its faction with `phase()`
     and reads `acted`: during a steal the answer is "it is in `movers`".
     Give `core` one public method for it, which `check_ready` reads too.
   - These stay on `phase()`: the map menu's `End Turn` (`map_menu.rs`,
     `MapEntry::EndTurn`) and `check_auto_end` (`mod.rs`), so neither
     offers or sends an `EndPhase` the rules refuse; and `lessons_phase`
     (`triggers.rs`), so no lesson starts in a stolen move.
   - Whether Rewind opens during one (`can_open_rewind`, `mod.rs`)
     follows 0086's answer on rewind (its question 8). If `timing.md`
     doesn't say, it stays closed, as in the rest of the AI's phase, and
     the Completion notes say so.
8. **The AI's plan.** Either order with 1051: if the AI plans once per
   phase, a steal's events invalidate the plan like any other command;
   if not, nothing to do.
9. **The screen.** On `TurnStolen` (after the fight's playback): the
   banner (`banner.rs`, `Banner::for_event`; words in `assets/lang/`,
   0086's), the cursor on the parrier, the camera saved and restored as
   `player_view` does for phases, the help bar for the stolen move.
   Danger zone and threat arrows work as in the player phase. On
   `TurnResumed` the AI phase plays on.
10. **The grey world** (ADR-0038: on the map, in the scene, painted by
   every map skin). A `UnitView` flag for units drawn grey (all but the
   movers), painted by the three unit painters; the ground grey through
   `MapSkin::paint`: a greyed copy of the palette for the glyph look, a
   `stolen` light in `lighting.ron` for the picture look, and 0086's
   look on the Playdate's one bit. The drain eases in over a *tunable*
   0.3 s. If greying the ground on the game side grows past 3× its
   estimate, run `engine-friction` (a kit-wide drain is generic).
11. **Reduced flash** (if 0086 decides it): a setting and its Options
    row as 1093's Timed presses row, which turns the perfect parry's
    veil into a soft one. Use the engine's `Settings::flashing` and
    `OptionRow::flashing()` (engine 2340, in the pin), not a setting of the
    game's own, unless 0093 decided otherwise; `SettingsFile` must save it.

## Acceptance criteria

- [ ] Battle tests (scripted acts with presses):
      `a_perfect_parry_in_the_enemy_phase_steals_the_turn`,
      `only_one_steal_per_phase` (or 0086's count),
      `a_good_parry_steals_nothing`,
      `the_stolen_move_is_the_only_legal_command`,
      `waiting_passes_the_stolen_move`,
      `the_enemy_phase_resumes_from_the_changed_board`,
      `a_stolen_move_that_wins_ends_the_battle`.
- [ ] `side_to_move_is_the_player_during_a_steal`; the bots' loops end
      (a bot test plays a battle with a scripted steal to its end).
- [ ] Rewind to a point inside a steal and replay gives the same state.
- [ ] A Harness test: an enemy attacks, the parry is perfect, the
      banner shows, the player moves one unit, the enemy phase goes on.
- [ ] Harness tests: `threat_arrows_show_during_a_stolen_move`,
      `end_turn_is_not_offered_during_a_stolen_move`,
      `auto_end_does_not_end_the_phase_during_a_stolen_move`.
- [ ] Snapshot tests of the map scene during a steal (grey flags), and
      `cargo shuyi frame-png` pictures of the grey world in the glyph,
      picture and Playdate looks, in the PR.
- [ ] `SAVE_VERSION` is unchanged, and the golden saves from before this
      ticket (`crates/core/tests/fixtures/save_v2_*.ron`) still load and
      write back the same; a save made during a steal loads with it open.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the start conditions; the checks during a steal; the count per
  phase.
- Property: no command sequence leaves a steal open at a phase's end;
  replaying a battle with steals is deterministic.
- Integration: the Harness steal; what the player may do during one;
  rewind across a steal; the bots' loop; old saves.
- Snapshot: the scene during a steal; the banner.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
