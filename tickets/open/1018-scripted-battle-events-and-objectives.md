---
id: "1018"
title: "Scripted battle events and objectives for mods"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1017", "0781"]
nick_input: none
completed:
---

# 1018 — Scripted battle events and objectives

## Context

A battle file (`assets/battles/README.md`) already holds data for what can
happen: objectives (Rout, Seize, Defeat boss, Survive N turns, within N
turns; `turn-structure.md`), reinforcements on set turns, and dialogue
triggers at moments (turn start, a unit ending its move in an area, a
boss's lines; ADR-0030). Mod makers will want more: "the bridge collapses
on turn 5", "win when both bridges are held", "reinforcements come
when the boss falls below half HP".

1017 gives `core` a deterministic, read-only script runtime. This ticket
lets a battle file name scripts that run **at moments the battle already
has** (phase start, after an action) and return **things the battle
already knows how to do**: spawn listed reinforcements now, play a named
scene, change a tile's terrain (as a burned house already does), declare a
win or a loss. Exact list: 1011's ADR.

## Nick input

None.

## Scope

**In:**
- Battle files may list `scripts: [(moment: PhaseStart | AfterAction,
  script: "...")]`.
- Each script sees the same read-only view as 1017 plus the battle's
  objective state, and decides at its moment whether to start a sequence.
  What a moment does is an `EventSequence<Outcome>` run by a
  `SequenceRunner` kept in `BattleState` (since the pin move of
  2026-12-13, engine #900). `Do(outcome)` cues are the closed outcome
  set, `Dialogue(scene)` plays through the existing
  `Event::SceneTriggered` path, `finish` comes back as a command, and
  `Wait(n)` counts phases. The script decides, not the sequence, because
  a sequence's `If` reads story variables only, while this ticket's
  conditions (a boss below half HP, both bridges held) read battle state.
- Outcomes become ordinary `Event`s through existing code paths, so
  playback, rewind and saves need nothing new.
- A custom objective: `objective: Script("...")` whose script returns
  win / lose / not yet, checked where objectives are checked today.

**Out (do not do):** new kinds of outcome that need new rules (each is its
own ticket); scripts in the shipped game's battles; the map editor's UI
for scripts (1085 only names them).

## Implementation steps

1. Read ADR-0030, ADR-0035, `turn-structure.md`, 1017's code and the
   battle's objective checks in `crates/core/src/battle*`. Also
   `cargo shuyi docs SequenceRunner` and the engine book's *Scenes that
   wait*.
2. Add the battle-file fields to `trpg-content`'s battle loader. The
   sequences a battle's moments start are files read by
   `shuyi_assets::sequence::SequenceRon<Outcome>`, registered in
   `trpg-content`'s `formats::register` (the listing test in
   `crates/content/src/formats/tests.rs` gains its row), and checked by
   `sequence::check(&sources, scenes, decls)` (engine #922). That check
   already refuses an unknown `Run`, a cycle, a chain past `MAX_DEPTH`,
   `Wait(0)`, an unknown scene and an undeclared or wrongly typed
   variable, each with file and line. It takes the content's
   `StoryDecls`, which 0781's step 2 builds. The game keeps only the
   checks that a battle names a known sequence id, that the script
   compiles and that the moment is known.
3. Run the scripts at their moments in `core`; a script that fires starts
   its sequence in the `SequenceRunner`, and each `Do(outcome)` becomes
   ordinary events. Order: objectives as today, then scripts in file
   order (write it in the ADR's table if it isn't there). The runner is
   plain state that saves, hashes and replays with the rules (engine
   ADR-0212), so rewind and replay of a scripted outcome come from it,
   not from game code.
4. Test mod battles: a bridge that turns to water on turn 3, and a "hold both
   bridges" objective (no plain villages since 0069).

## Acceptance criteria

- [ ] The bridge test battle: on turn 3 the bridge tile becomes water and a
      unit on it is handled as the existing terrain rules say (test).
- [ ] The two-bridges objective wins exactly when a player unit stands on
      the second bridge at its turn end (test).
- [ ] Rewinding past a scripted outcome undoes it; replaying the same
      commands repeats it (test).
- [ ] Bad scripts or moments are content errors with file and line (test).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: outcome → event conversion.
- Integration: the test battles, with rewind and save/load.

## Completion notes
