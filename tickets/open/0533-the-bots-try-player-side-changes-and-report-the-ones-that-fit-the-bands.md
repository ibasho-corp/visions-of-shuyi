---
id: "0533"
title: "The bots try player-side changes and report the ones that fit the bands"
type: feature
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0533 — The bots try player-side changes and report the ones that fit the bands

## Context

After playing Chapters 1–4 (2026-11-08) Nick suggested "more thorough
bots automated balancing (i.e. tweaking not just the enemy but also the
player classes and units and levelups)". Asked in 0080 whether the bots
should report player-side changes, also apply small ones inside limits,
or neither, he picked **"Report only"** (`docs/design/playtest-bots.md`,
*The player's side: proposed, never applied*): the bots try changes to
the player's side and report which ones put each chapter in its band;
Nick picks, and a ticket makes the change (as 0864 asked him about
Tamsin). The autobalancer itself still changes only the battle.

Today the search (`cargo shuyi autobalance`, `crates/bots/src/balance.rs`,
`knobs` ~:112) has only enemy knobs, and the player's army comes from
the content: the arrival army (`crates/bots/src/arrival.rs`, `arrival`)
is built from `Content` (characters, classes, growths) by the recorded
playthroughs. **0527** (done; `crates/bots/src/units.rs`)
added the per-unit report (who can't hurt the enemies, who falls behind in level or EXP) and its flags; this ticket
starts from those flags.

**A changed growth can break a recording.** Since ADR-0130 the arrival
army comes from the bots' recorded wins (`crates/bots/wins/*.ron`, 24
lines a battle), replayed as fixed commands. A changed growth or stat
changes damage and kills in Chapter 1, and a recording the rules no longer
win stops every later chapter with an error (`docs/playtesting.md`,
*Recording the lines*). Recording every line again takes about 2 minutes
on all 24 threads, too slow for each knob step.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): unblocked,
and a method that survives a changed growth.

## Nick input

None. The report goes to Nick only as proposals inside a later balance
ticket's question (`ask-nick`); this ticket builds the tool and runs it
once on Chapters 1–4 for `docs/playtesting.md`.

## Scope

**In:**

- **Player-side knobs**, applied to an in-memory copy of the `Content`
  (never written to a file): for one named unit, a growth **±5 or ±10**
  points, a base stat **±1 or ±2**, its starting weapon one tier up or
  down (as the enemy knobs' `tier`, `balance.rs` ~:93, steps a weapon); for a class, a growth
  ±5 or ±10 points. The steps are *the agent's starting values*, as named
  constants with a comment.
- **A report-only search**: a command (e.g. `cargo shuyi autobalance
  --stage chNN --player-side`, or a `playtest` flag; the session
  decides, and says it in `docs/playtesting.md`) that tries the knobs for
  the units 0527 flags first, then the others, gets the arrival army for
  the changed content in one of two ways, plays the
  chapter with the bots, and prints the changes that bring each bot into
  its band, best first, e.g.
  `ch03  poacher str growth 45→55  normal 58→66 ✓  casual 41→44 ✓`.
  - **(a) to search:** keep each line's levels and EXP from the unchanged
    recordings, and re-roll only the changed unit's level-ups (for a
    class, its units'). Compare it with the same unit re-rolled on the
    same seeds at its old growth, so the dice aren't read as the change.
    No replay, so a step stays cheap. The report says
    it assumes the kills, and so the EXP, didn't change.
  - **(b) to confirm:** for the best three changes from (a), record the
    lines again with the changed content, in memory or under `target/`,
    and play the chapter with those armies. The report shows both numbers.

  It prints the change and its numbers, never applies it, and never
  touches `characters.ron` or `classes.ron`.
- A line per change says which unit it was for and the flag that made
  the search try it (0527's flags).
- `docs/playtesting.md`: how to run and read it, and its first run on
  Chapters 1–4 (with 0333's piercing in, if 0333 is done first).
- `docs/design/playtest-bots.md`, *What the report shows*: one sentence
  pointing at the new report.

**Out (do not do):**
- Applying any change to the player's side, in data or in a battle file.
- Changing the bands, the personas or the enemy knobs.
- **1207**, which still moves the playtest command to the engine's plan.
  Either order: if it is done first, use its command's names. 1180 is
  done, so the game's knobs are on the engine's `Knob` already.
- Changing the committed recordings in `crates/bots/wins/`.
- Not on the Act 1 playtest's chain (1064): it is a tool for the
  balance tickets, not part of the game.

## Implementation steps

0. Before the knobs, check that a level-up can be re-rolled apart from the
   replay without changing `core`. `level_up` and `apply_gains`
   (`crates/core/src/progression.rs`) are public and take the unit, class
   and random source. Find where a line's campaign gives each unit's
   levels gained (`campaign_before`, `arrival.rs`), and handle a unit that
   changed class on the way and a personal spell learned at a level. A
   base stat or starting weapon needs no re-roll, only the changed value. Fix
   the re-roll's seed per line, so a run is deterministic. If it can't be
   done outside `core`, stop and write down what is missing.
1. Read 0527's report and flags, `balance.rs` (the `Knob` trait,
   `tier`, `enemy_numbers`), `arrival.rs` and how the autobalance
   command prints (`crates/tools/src/game_tools.rs`).
2. Write the content knobs (unit growth, unit base stat, unit weapon tier,
   class growth) as `Knob`s over a `Content` copy, with tests that each
   one changes exactly its number.
3. Write the report-only search: for each knob step, the armies by (a),
   the bots on the chapter, the band check; then (b) for the best three.
   A line that finds no win when recorded again is reported as that, and
   the run goes on.
4. Print the table; run it on Chapters 1–4; write `docs/playtesting.md`.

**Expected size** (ADR-0101): about 600 production lines (four knobs, the
re-roll, the search loop, the confirming recordings, the table) and 400 of tests, plus
docs. If the search needs an engine change to carry content knobs, follow
`engine-change` (the game never waits: a game-side knob type is fine).

## Acceptance criteria

- [ ] Each knob changes exactly one number of a copy of the content, and
      the files on disk are unchanged after a run (test).
- [ ] A test: raising a flagged unit's Str growth gives that unit a
      higher Str in the arrival army of a later chapter.
- [ ] A knob that would break a recording is handled, not an error (test):
      a change under which a line's recorded win no longer wins still gets
      its numbers from (a), and (b) reports what happened.
- [ ] With no change, (a) gives the same armies as `arrival` (test).
- [ ] The command prints, for a chapter outside its band, the changes
      that bring it in, with each bot's rate before and after, and the
      unit and flag each change was tried for (a test of the printing,
      and the output in the PR).
- [ ] The first run on Chapters 1–4 is in `docs/playtesting.md`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each knob; the order the search tries them (flagged units first).
- Integration: a short run on a test battle whose band a known change
  fixes.

## Completion notes

*(Filled in by the session that completes the ticket.)*
