---
id: "1660"
title: "Fight playback: the right unit falls, plates start at the real HP, a retreating boss retreats, and footsteps play once"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1660 — Fight playback: the right unit falls, plates start at the real HP, a retreating boss retreats, and footsteps play once

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; none was reproduced in a build. After a command is applied, the
battle screen plays its events (tickets 0404, 0424). One command can hold
several fights ("bouts"): an area art, Line Pierce, or an Overwatch shot
followed by the mover's own attack. The playback was written for one, and
six things come out wrong. All paths are in
`crates/ui/src/screens/battle/`.

1. **The wrong unit falls.** Every fall plays after every bout, and
   `Playback::bout_index` (`playback.rs`) returns the *last* bout during a
   fall. Use Line Pierce (spear rank D) on two enemies in line and kill
   the front one: the picture shows the one behind, alive, while the line
   says the front one has fallen.
   Expected: the picture of the last bout the fallen unit fought in.
2. **A plate starts at the wrong HP.** `Playback::new` changes its `hp` map
   only on `CombatResolved` and its `at` map only on `UnitMoved`. A unit
   with 20 HP that walks onto a charged tile (3 damage) and attacks is
   shown at 20/20; a counter for 5 then drains 8. Damage or a push from a
   reaction between two bouts is missed the same way. `Playback::hp` also
   keeps the first bout's start for good.
   Expected: each bout starts at the HP and tile the unit really has.
3. **A retreating boss is announced as fallen.** `Playback::message`
   always uses `battle.playback.fallen`. A unit with `Defeat::Retreats`
   also leaves with `Event::UnitFell`, and two shipped battle files use it.
   Expected: the line says that it retreats.
4. **One name over every bout.** `playback_banner` (`art_list.rs`) returns
   the first name in the command. An enemy that survives an Overwatch shot
   attacks under the title "Overwatch", and a boss's named art after a
   shot is never named. (Late game: Overwatch is bow rank B.)
   Expected: each name stays with its own bouts.
5. **Footsteps play twice.** `BattleScreen::apply` (`mod.rs`) takes
   `effects.walked` on every command. Walk five tiles, `Equip` another
   weapon, then `Wait` or attack: `Equip` cleared it, so `event_cues`
   plays five more steps while the unit stands still. `Talk` does the same.
   Expected: five steps in all.
6. **An enemy about to die walks in silence.** `Effects::play_sounds`
   (`effects.rs`) looks the walker up with `state.unit(id)` in the battle
   *after* the action. An enemy that dies to the counter is no longer
   there: no steps and no dust, which gives the result away.
   Expected: heard and seen like any other.

## Nick input

None. The retreat line is one new interface string, not a script line: name
it in the PR body so that Nick can reword it. A Casual unit that falls
also "retreats" by `death-and-difficulty.md` but is announced as fallen;
which words it gets is Nick's to choose, so it stays as it is here.

## Scope

**In:**
- The six fixes, and the key `battle.playback.retreats` in
  `assets/lang/en/ui.ron` (`"{name} retreats."`) and
  `assets-test/lang/test/ui.ron`.

**Out (do not do):**
- The order of the beats: falls still come after every bout.
- The Casual units' message.
- Showing damage and falls outside a fight, or a reaction's damage after
  the last bout (1653); holding an action's effects until its walk ends
  (1651); which units a reaction fells (1625). Any order works.
- The old fight box (1667 removes it). It reads the same `Playback`, so
  while it exists it is fixed too.

## Implementation steps

Write each failing test first. About 110 production lines in all.

1. **Falls.** In `bout_index`, for `Beat::Fall { fall }` return the last
   bout whose attacker or defender is `falls[fall]`, else the last bout as
   today. For `Beat::Outro` do the same with the last fall; with no falls,
   the last bout.
2. **HP and tiles.** In `Playback::new`'s event loop also apply
   `ElementDamage`, `BurnDamage`, `CollisionDamage` and `Pushed` (its
   `damage` and its `to`), never below 0, and `Healed`, never above the
   unit's max. In `Playback::hp`, when a later bout has begun (the clock is
   at or past its `Intro`), take that bout's `Fighter::start` for its two
   fighters before counting its strikes. Before it begins, keep the value
   the earlier bouts left.
3. **Retreat.** In `message`, pick the key from the fallen unit's `defeat`:
   `Defeat::Retreats` uses the new one. The skins need no change
   (ADR-0038): they paint the message they are given.
4. **Names.** Make `playback_banner` return one `Option<String>` per
   `CombatResolved`, in order, as `combat_attacks` does. Keep who gets a
   name as it is: an `ArtUsed` or `SkillUsed` of a unit that isn't the
   player's names every bout after it; an `OverwatchShot` names only the
   next bout. `with_banner` takes the list and `banner()` returns the
   current bout's. Update their callers in the tests (`art_tests.rs`,
   `stage/tests.rs`, `playback.rs`): the two in `art_tests.rs` that pass
   only an `ArtUsed`, `SkillUsed` or `OverwatchShot` now need a
   `CombatResolved` after it, or the list is empty.
5. **Steps once.** In `apply_stay` (`mod.rs`), keep `effects.walked` from
   before its `apply` and put it back after.
6. **Dying walker.** Write one lookup in `event_sounds.rs` that finds a
   unit among `state.unit`, then `fallen()`, `down()` and `escaped()`. Use
   it in `play_sounds` and in `event_cues`.

## Acceptance criteria

- [ ] In a playback of two bouts where the first defender falls, the
      picture during the fall is bout 0's and that fighter fades; the outro
      keeps it.
- [ ] A unit shocked for 3 before its attack starts its bout 3 HP lower,
      and a counter for 5 drains 5.
- [ ] A `Defeat::Retreats` unit's message is the new string; any other's
      is unchanged, a Casual player unit's included.
- [ ] A shot, then a plain attack: "Overwatch" over the first bout and no
      name over the second.
- [ ] Walk five tiles, equip, wait: exactly 5 step sounds.
- [ ] An enemy that dies to the counter makes as many step sounds and
      `Stepped` touches as one that lives.
- [ ] This changes no game system, so no GDD part.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, in `playback.rs`: two bouts with a fall in the first; a fallen unit
  that fought in no bout; shock then attack; a splash and a push between
  two bouts (the second starts at the lower HP and the new tile); the
  retreat message.
- Unit, in `art_tests.rs`: shot then plain attack; shot then a boss's art
  (two names); an area art's name on each of its bouts.
- Harness, in `sound_tests.rs`: walk, equip, wait; walk, talk, wait (the
  battle with someone to talk to is in `trigger_tests.rs`); an enemy with
  1 HP that walks 3 tiles, attacks and dies to the counter.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
