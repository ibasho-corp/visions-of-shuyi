---
id: "1698"
title: "Balance numbers in one command: a matchup table from the real forecast, and the playtest report's enemies and pace"
type: infra
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1698 — Balance numbers in one command: a matchup table from the real forecast, and the playtest report's enemies and pace

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Balance tickets
keep needing three things that no command prints:

- **Who does what to whom.** 0333, 0870 and 0074 each carry a table of
  damage and strikes made by hand, and 1695 waits for this one. A
  hand-made copy of the formulas is easy to get wrong. The playtest report only has
  `can hurt h/n` per player unit (`can_hurt`, `crates/bots/src/units.rs`).
- **What each enemy did.** The report's unit table (0527) covers player
  units only. Nick's complaints (0084, 0528) were about enemies: a far
  archer who takes no part, and enemies who stand still.
- **How the battle is paced.** `BattleMeasures` (`crates/bots/src/measures.rs`)
  keeps turns, falls, items and commands. Nothing says when the first blow
  lands, how many turns pass without one, or how long the boss lasts.

This is a tool for tuning. It changes no rule, no battle and no gate.

**Order.** 1695 is blocked by it (its `blocked_by` says so). It is also best
done before 0868 and 0876, so that they have before and after numbers. If
they land first, run it on their battles afterwards.

## Nick input

None. Its tables go to him only inside other tickets' questions.

## Scope

**In:**

1. **`cargo xtask matchups <battle>`**, beside `playtest`:
   - Army: the one the bots field (`stage`, `crates/tools/src/playtest.rs`),
     as one mean unit per character: the rounded mean of each stat over the
     army lines, with the gear, class and spells of the first line that has
     the character (a line may have lost one). The Classic army. `--line N`
     takes one line as it is.
   - Enemies: every enemy placed in the battle file, on its own tile.
     Reinforcements are listed too, on their arrival tile and marked.
   - Each pairing, both ways (the unit attacks, the enemy attacks): damage ×
     strikes, hit, crit, and the chance that the target falls in that
     combat. All of it comes from `BattleState`'s own forecast
     (`threat_forecast`) and `combat.rs`, never from a second copy.
   - `--unit <id>` shows one unit. `--set poacher.str=+2` (repeatable)
     changes one unit's or weapon's number in memory, never in a file.
   - The output is a Markdown table; with `--set`, before → after.
2. **A table of the enemies** in the playtest report, one line per enemy:
   name, tile, its `ai`; the share of tries it attacked in; the median turn
   of its first action (a move, attack or skill); median damage dealt;
   median turn it fell. One flag: `never attacked in 80% of tries`. The flag
   skips `Hold` units (bodyguards) and archers on a tile that gives Def or
   Avoid (tower archers), whose job is to deny space, and `Healer`s and the
   raiders of a village battle, who have another job. A boss's line adds the
   share of the damage he took from out of his reach.
3. **One `pace` line per bot**: the turn of the first blow by either side;
   quiet turns (player turns in which no enemy lost HP); the share of player
   actions that were a Wait, split into moved and stayed; attacks on the
   boss, and the turns from the first to the last of them.
4. `docs/playtesting.md`: how to run and read all three, and the first
   tables for Chapters 1 to 5. One line in `.claude/skills/ask-nick/SKILL.md`
   saying that a balance question starts from `matchups`.

**Out (do not do):**
- Any gate, band or CI check on the new numbers.
- "What +2 of each stat would change", warnings in the matchup table, and
  arts chosen one by one.
- Tuning anything the tables show: 0868, 0876, 0870 and later tickets.
- 0533's search over player-side changes.
- The random-skirmish pool's army (1706).

## Implementation steps

Expected size: about 550 production lines (matchups 250, enemies 180, pace
120) and 400 of tests.

1. **Matchups.** New `crates/tools/src/matchups.rs`, dispatched in
   `main.rs`; add the name to the list in `crates/xtask/src/lib.rs`, and to
   `OPTIMISED` in `crates/xtask/src/main.rs` if replaying the wins is slow in
   a debug build.
   Build the mean army on the finished `BattleSetup`, not on `Content`: the army is
   made by replaying recorded wins, and a changed stat can break a replay.
   Apply `--set` there too (`BattleSetup::items` is an `Arc<ItemTable>`: change
   a copy; a unit is named by its `Unit::character`, and a generic enemy, which
   has none, by its template's id or its display name: say which in the
   usage text). For each weapon or spell a unit can equip, make the state
   with it equipped and keep the best one. `enemies_hurt`
   (`crates/bots/src/units.rs`) does it with `Command::Equip`, but that
   works only for a unit whose phase it is: for an enemy, set
   `loadout.equipped` in the setup instead. `threat_forecast` gives `None`
   for a unit not on the map, so move a reinforcement into `units` of a copy
   of its own, one at a time, as its arrival tile may be taken.
   `threat_forecast` may choose an art or active: name it in the cell.
2. **Chance to fell.** The AI already walks every hit and miss (`Odds::of`,
   `crates/core/src/ai.rs`, private). Expose its kill chance through one
   small public function in `core`; don't write another walk. It ignores
   crits: say so in the table's note. 1627 fixes that walk and 1682 adds
   tile reactions; either order works, since this reads their result.
3. **0533** has knobs for a unit's stats and growths. Whichever lands second
   uses the first one's names for them. If this is first, add a line to 0533.
4. **Enemies.** Extend `BattleMeasures` with a tally per hostile unit. Names
   repeat ("Hound Raider"), so key the measures by name and start tile. Check
   that the key is the same for army lines of different sizes, because the
   medians join them. Print the table after `units_table`, only for runs
   that have the data: old history and `--merge` must still work. Count
   only the tries an enemy was on the map in (a reinforcement may never
   arrive).
5. **Out of his reach** means that the strike came from a tile the boss
   could not have attacked from where he stood (`threats_at`,
   `crates/core/src/movement.rs`: a `Stationary` boss has only his range).
   `observe` sees the battle only after the command, when he may have fallen
   or been pushed: keep the units as they were before it, as `hp` is kept.
6. **Pace.** `observe` gets only events. Pass it the command as well
   (`BattleMeasure::observe`, `crates/bots/src/playtest.rs`, has it and drops
   it), so that a `Wait` is read from the command and "moved" from the
   unit's `UnitMoved` event (there is none if it stayed).
7. If 1207 (the engine's playtest command) lands first, add the measures and
   lines where it put the game's own.
8. **Spread, not only a median.** For the turn of the first blow, the quiet
   turns and an enemy's first action, print the 10th, 50th and 90th
   percentile with the engine's `shuyi_core::bots::playtest::quantiles`
   (engine 4050, in the pin since 2026-12-24). Don't write another
   percentile. `cargo shuyi playtest --json` already gives the three for
   every measure (`quantiles`), so make each number a measure of
   `BattleMeasure`. The engine's `Check::quantile` can hold one in a band,
   but that is a gate: out of this ticket.

## Acceptance criteria

- [ ] `cargo xtask matchups ch02` prints the table without playing a try;
      the PR says how long it took.
- [ ] Every cell equals `BattleState`'s forecast for that pairing (test).
- [ ] `--set` changes the cells of that unit or weapon only, and the files on
      disk are unchanged (test).
- [ ] On a test battle with one `Guard` nobody can reach, the report flags
      him, and does not flag a `Hold` unit in the same spot (test).
- [ ] A scripted battle gives the expected first blow, quiet turns, moved and
      stayed Waits, and boss attacks and turns (test).
- [ ] A history file from before this ticket still loads, and `--merge` joins
      two parts with the new numbers (test).
- [ ] The first tables for Chapters 1 to 5 are in `docs/playtesting.md`.
- [ ] This ticket changes no game system, so no GDD part changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the tallies in `measures.rs` (scripted battles, as the existing
  tests), the flag, the mean army, reading `--set` and its errors.
- Integration: `matchups` and `playtest` on a small test battle.

## Completion notes

*(Filled in by the session that completes the ticket.)*
