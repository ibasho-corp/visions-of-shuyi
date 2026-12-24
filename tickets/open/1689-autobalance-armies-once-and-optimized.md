---
id: "1689"
title: "Autobalance builds a battle's armies once per setting and always runs the bots optimized"
type: infra
milestone: M4 Enemy AI
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1689 — Autobalance builds a battle's armies once per setting and always runs the bots optimized

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

Autobalance changes a battle's enemies until the three persona bots land
in their bands. A search has taken from 40 minutes to 2.5 hours
(`docs/playtesting.md`). Two things make it slower than it has to be.

**It rebuilds the armies for every try.** The `play` closure in
`tuned_plan` (`crates/tools/src/game_tools/balance.rs`) loads the battle
and calls `playtest::stage` for each single try. For a story battle after
the first, `stage` calls `arrival` for Classic and again for Casual, and
each call replays the 24 recorded lines of every earlier battle
(`arrival_with`, `crates/bots/src/arrival.rs`): 48 replays a try for
`ch02`, 288 for `ch05`. The armies depend on the battle's id and its
setting, never on the try's seed. ADR-0110 called the replays cheap when
there was one line and one chapter.

From the times of CI's unoptimized tests, `ch05` should get about twice as
fast. **That is an estimate: no autobalance was timed.** `ch01` and the
battles with a `bots_army` replay nothing and gain little.

**The documented command runs the bots unoptimized.** `cargo shuyi` is a
dev build. 0537 measured the bots 8 to 10 times slower that way, so xtask
always builds `playtest` and `bot-wins` optimized (`OPTIMISED`,
`crates/xtask/src/main.rs`), but not this search. About ten open tickets
and the `work-ticket` skill name the slow form; `docs/playtesting.md`
gives a fast one, then the slow one as if they were equal.

## Nick input

None.

## Scope

**In:**
- The earlier campaigns are played once per run, and a setting's
  `BattleStage` is built once, with the same results as now.
- `cargo xtask autobalance …`, always optimized; a one-line warning from
  an unoptimized run; the command corrected everywhere it is named.
- The two arrival tests that replay the story once per battle.

**Out (do not do):**
- Another search, options parser or report: the command stays the
  engine's `shuyi autobalance`. 0509, 1183 and 1188 ruled out a
  `cargo xtask autobalance` with its own search. This is only a way to
  start the engine's, and the docs say so.
- The engine: how its thread pool shares out the tries, and an option for
  the build profile of the MCP tools. Both need an engine change (Nick's
  OK first, the `engine-change` skill).
- Bands, personas, knobs and battle files.

**Either order:**
- **0533** (player-side changes) changes the `Content`, and with it every
  earlier campaign. The cached campaigns belong to one `Content`: if 0533
  is done, make them again for each changed one; if not, add that line to
  0533.
- **1180**, **1207** (the bots on the engine's pieces) and **1428** (the
  autobalance tests): keep whichever shape is there.

**Expected size:** about 160 production lines, 180 of tests, and the text
edits.

## Implementation steps

1. **Time it first.** `cargo run --release -q -p xtask -- shuyi
   autobalance --stage ch05 --budget 1 --threads 20`; note the options,
   the time and the report.
2. **`crates/bots/src/arrival.rs`.** Split `arrival_with` in two:
   - `campaigns_before(content, battle_id, mode, lead, wins)` gives each
     line's `Campaign` and its chapter. Own the chapter (a clone or its
     id): the result must outlive the borrow of `content`;
   - a function that makes a `BattleSetup` for a `BattleDef` from each of
     those, with the existing `setup`.

   `arrival` and `arrival_with` become the two in a row.
3. **`crates/tools/src/playtest.rs`.** Split `stage` the same way, so that
   a stage can be built from campaigns already played. `stage` itself
   keeps its signature and result.
4. **`tuned_plan`.** Play the campaigns once, Classic and Casual, and
   share them with the closure (`Arc`). Keep the stage of the setting
   being played: a mutex over the last `TunedBattle`'s `text.foes` and an
   `Arc<OnceLock<Result<BattleStage, String>>>`. Hold the mutex only to
   fetch or replace the entry, never while building or playing. Build the
   `fielded` line from the same stage. `skirmish new` uses `tuned_plan`
   too and must keep working. Play each try with
   `shuyi_core::bots::playtest::play_try_lean` in place of `play_try`
   (engine 4050, in the pin since 2026-12-24): a search keeps no record, and
   `BattleMeasure` never reads the report's commands, so the results are
   the same and no try holds its commands in memory.
5. **`crates/bots/src/arrival/tests.rs`.** A test-only walk plays the
   story once per line and keeps each battle's setup before winning it,
   from `steps`, `recruit`, `setup` and `win`. Use it in
   `the_lines_halves_bring_armies_alike` (504 replays today, 144 needed)
   and `the_guards_on_the_way_are_won_first`. Every assertion stays.
6. **The command.** Add `autobalance` to the names `trpg-tools`'
   `dispatch` passes to `shuyi(name, args)`, to xtask's `FORWARDED` and to
   `OPTIMISED`, and to both usage texts. The build note then works by
   itself.
7. **The warning.** `Trpg::autobalance_plan` prints one line on stderr
   when `cfg!(debug_assertions)` is on: the bots run 8 to 10 times slower
   in this build, use `cargo xtask autobalance`. It never refuses.
8. **The text.** `cargo xtask autobalance --stage <id>` replaces the old
   command in `docs/playtesting.md` (*Autobalancing*; leave the records of
   past runs), the `work-ticket` skill §5b (then
   `pwsh -File scripts/sync-agent-skills.ps1`) and the open tickets that
   name it (`grep -rn "autobalance" tickets/open`; 1444's command lacks
   `--stage`). In the docs, also:
   - suggest a `--threads` that 3 doesn't divide (20 on a PC of 24
     threads) until the engine shares tries out from one queue. Thread
     `w` takes every 24th try from `w`, and the tries go round the 3
     personas, so with 24 threads each plays only one persona, and a third
     of them get all the slow tries;
   - say to use this command, not the MCP tool, for more than a few tries.

## Acceptance criteria

- [ ] The run of step 1 gives the same report, but for its times, before
      and after. The Completion notes have both times.
- [ ] A run plays each earlier campaign once per mode and builds one stage
      per setting (the counting test).
- [ ] `cargo xtask autobalance --stage test_too_hard --tries 20 --quick 10
      --budget 40 --turns 20` runs an optimized `trpg-tools` from a debug
      xtask, and `cargo shuyi autobalance` prints the warning.
- [ ] No open ticket, skill of the game's own or how-to in
      `docs/playtesting.md` names `cargo shuyi autobalance` as the command
      to run. The copied `shuyi-balance-bots` skill is the engine's: leave
      it.
- [ ] The ticket changes no game system (no GDD edit).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: for the battle as authored and for one step of each kind of knob,
  on a later battle of the test story, the cached stage equals
  `stage(content, &battle.load()?)` (compare its armies).
- Unit: with a counter in the builder, tries of two settings on several
  threads build two stages; an error is given to every try of its setting.
- Unit: on `test_story()`, the walk of step 5 equals `arrival_with` for
  every battle, with two recorded lines; and on the game's content, one
  line's army at the last story battle equals `start_of`'s.
- Unit (`xtask`): `the_bots_commands_always_run_optimised` and the build
  note's test cover `autobalance`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
