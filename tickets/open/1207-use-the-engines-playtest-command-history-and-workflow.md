---
id: "1207"
title: "The engine's playtest command plays the three personas, the baseline in both modes, the checks and the summary"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["1180", "engine#2532", "engine#2533", "engine#2021"]
nick_input: none
completed:
---

# 1207 — The engine's playtest command plays the three personas, the baseline in both modes, the checks and the summary

## Context

The bots' balance runs are played by the game's own command
(`cargo xtask playtest <battle>`, `crates/tools/src/playtest.rs`), which
copies what the engine's `cargo shuyi playtest` already does: options,
threads, timing, history and the report
([ADR-0095](../../docs/adr/0095-playtest-personas-plan-their-turn-and-score-what-a-player-sees.md)).
The engine's command runs on this game too, but its plan
(`plays::plan`, `crates/tools/src/game_tools/plays.rs`, ticket 1240) has
one entrant, the `baseline` bot in Classic, and no checks or summary.

This ticket grows that plan until it gives the same tries and verdicts as
the old command. The old command and the Playtest workflow stay as they
are. **1747** then moves the workflow onto the engine's command and
deletes `playtest.rs` (1,203 lines), `playtest/sure.rs` (178) and
`playtest/tests.rs` (1,112).

What is there to build on: 1180's personas and targets are the engine's
types; `trpg_bots::BattleEntrant` plays one; `Targets::checks_of(tier,
kind, hold, names)` gives a battle's checks; `Trpg::playtest_stages`
lists every battle and `playtest_defaults` is 100 tries, seed 1, 60
turns (`crates/tools/src/game_tools.rs`).

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): split in two.
This half needs neither the engine's `--merge` (engine#3447) nor 1404,
so it can start now.

## Nick input

No design question: the results are compared with the old command's, try by
try. The engine steps below (its shared queue, and an early stop if
`--until-sure` is kept) need his OK before anyone files or builds them: ask
once, and finish this ticket without waiting for the answer.

## Scope

**In:**
- **The stage.** `playtest::stage` (the `BattleStage` builder: a
  battle's `bots_army`, the armies the chapters before it leave, or fresh
  characters) moves to `game_tools/plays.rs` or a module beside it, with
  what its other callers import from `playtest.rs`: `LEAD_NAME`, `army`,
  `PERSONAS_FILE` and `TARGETS_FILE` (`bot_wins.rs`,
  `game_tools/balance.rs`). `army` returns `Army`, so `Army`, `ArmyLine`
  and `mean_levels` go with it. The old command calls it there. The personas
  and targets are read from under the repository's root, as
  `balance::plan` reads them.
- **The new home is a balance lever.** Add the file that now holds
  `stage` to `.github/playtest-levers.sh` and
  `.github/playtest-inputs.sh`, beside `crates/tools/src/playtest.rs`.
  Without that, an edit to the armies would play nothing and reuse old
  reports.
- **The entrants.** The three personas (`casual`, `normal`, `hardcore`,
  each in its own mode, which is its label) from `personas.ron`, and the
  baseline in both modes, as two entrants: `baseline` (Classic) and
  `baseline-casual`. Two entrants rather than a `--mode` option, because
  a game's options are one list shared with `frame-png`. The group `all`
  is the three personas; `default_entrants` is `baseline`.
- **The checks:** `Targets::checks_of` with the battle's difficulty, kind
  and `is_hold`, given the names that play.
- **The summary items** (`Summary`), in each entrant's order: won; deaths
  per try 0, 1, 2, 3+ (Classic) or retreats (Casual); the unit that fell
  most (`Summary::most("fell ")`, skipping the suffix `" turn"`); items
  median and max; turns median. The engine adds seconds per try,
  `was ...` and the previous run.
- **The army line and the units table.** The title is one line (the
  engine's workflow finds a stage's block by it): the battle, its tier
  and where the army comes from (`campaign after ch01, 24 lines`). A
  unit's medians (damage dealt, kills, levels) can be `Summary::Median`
  items labeled with its name. Its share of the army's EXP, its flags
  (`trpg_bots::flags`) and the full army lines can't be said by a
  `Summary` or a one-line title. Build them as a function of the stage
  and an entrant's tries that both commands can call, move the old
  command onto it, and record what the engine's report still can't
  print (*For 1747*).
- **The play record.** Move `PlayRecord` and the battle's id into
  `trpg-bots`, so `BattleEntrant` writes its own record, and drop the
  `Recorded` wrapper, which forwards four methods only to add it.
- **Decide `--until-sure`** (`playtest/sure.rs`: a persona stops once its
  share of successes is clearly inside or outside its band). The engine's
  command has no such stop. Either it is kept, which needs an engine
  change (Nick's OK first, the `engine-change` skill): *stop an entrant's
  tries early once its check is clear, the same stop on any thread
  count*; or it is dropped with its section of `docs/playtesting.md`.
  Look for real uses first (`docs/playtesting.md`, *Trying a variant
  cheaply*). Write the choice and the reason in 1747.

**Out (do not do), all 1747's:**
- `.github/workflows/playtest.yml`, `--merge` and joining split battles.
- Deleting `playtest.rs`, `sure.rs`, their tests, the dispatch and the
  help text in `main.rs`.

**Also out:** tuning a persona, a band or a floor; new measures; training
a bot (0507), human calibration (0508), campaign play (0512, 1744).

**Either order with 1276** (the grinder bot): if it is done, its entrants
and margin join the plan; if not, 1276 adds them to the plan.

**Either order with 1624:** it speeds up the bots and gives the same
picks; if both are open, compare on one commit.

**The engine's thread pool** (not needed to finish this ticket, needed
before 1747 deletes the game's queue). The engine CLI's `run_until`
(`crates/cli/src/pool.rs`) deals tries out by a fixed stride: thread `w`
takes items `w`, `w + threads`, and so on. The list goes seed by seed, each
persona in turn, so with 3 personas on 24 threads (Nick's PC) each thread
plays only one persona, and most sit idle while the slowest finishes.
Simulated from 0537's times per try, 100 tries each take 105 s that way and
50 s from one queue; that is not a timed run. The fix needs an engine change
(Nick's OK first, the `engine-change` skill): **the pool's threads take the
next item from a shared queue, the answers still in the list's order**.
Optional in the same change: the slowest entrant's tries first, and a
default of five sixths of the cores (0537's). It also speeds up
`autobalance` and the MCP playtest, which use the same pool. Ask him in this
ticket. Until it is in the pin, the game keeps its own queue
(`crates/tools/src/playtest.rs`), which this ticket leaves alone.

## For 1747

Before finishing, fill in 1747's *From 1207* paragraph:
- the `--until-sure` decision;
- which lines of the old report the engine can't print, and the generic
  engine feature that would (*a plan adds a block of text of its own
  under an entrant, made from its tries*; Nick's OK first);
- how the engine's default threads and try order compare with the old
  command's (five sixths of the cores, the slowest persona's tries
  first), with the times of one battle, and whether the engine's shared
  queue (above) is in the pin: until it is, 1747 doesn't delete the game's;
- the comparison's numbers, as its baseline.

## Implementation steps

1. Save the old command's `--json` for `ch01`, one later chapter battle,
   one skirmish and one battle with a `bots_army`: `--bot all`, and the
   baseline with `--mode classic` and `--mode casual`; 20 tries, seed 1,
   turn cap 60, outside the repository.
2. Move `stage`, and add its file to the two scripts and to the lever
   test (`playtest_levers_skip_comments_tests_and_presentation`,
   `crates/xtask/src/main.rs`).
3. Grow the plan: entrants, group, default, checks, summary, title.
4. Run `cargo shuyi playtest --stage <id> --entrant all --tries 20
   --seed 1 --turns 60 --report <file>`, and the two baselines. That alias
   builds in debug, where a try takes 8 to 10 times as long (0537): run
   `cargo run --release -p trpg-tools -- shuyi playtest ...` instead. Compare
   each try's measures and each check's verdict, not the JSON's shape.
   A difference is a bug in the plan: find it, never retune a persona.
5. Move `PlayRecord`; drop `Recorded`. Records written before still
   replay (`VERSION` stays 1).
6. Update `docs/playtesting.md` (the engine's command beside the old
   one), ADR-0095's note on who owns what, `docs/engine/boundary.md`'s
   `playtest` row ("the plan is done; the command and workflow move with
   1747") and the `engine-friction` markers naming 1207 in `playtest.rs`,
   which become 1747's.

**Expected size:** about 150 production lines added and 170 moved (a moved
line counts twice), about 200 lines of tests; with docs, under 1,000
changed lines. Measure
`trpg-bots` plus `trpg-tools` with `cargo xtask code-lines`.

## Acceptance criteria

- [ ] For the battles of step 1, each try's measures and each check's
      verdict are the same from both commands, for the three personas and
      the baseline in both modes (a table in the completion notes).
- [ ] The won, deaths or retreats, most fallen, items and turns numbers
      are the old report's, with the right word for the mode.
- [ ] `--entrant all` plays exactly the three personas, no `--entrant`
      plays `baseline`, and an unknown stage or entrant is a clear error.
- [ ] 1747 says what Nick answered about the engine's shared queue (with
      the engine change's number if there is one), or that the question is
      still open.
- [ ] `--threads 1` and the default give the same tries and verdicts.
- [ ] `cargo xtask playtest` and the Playtest workflow work as before.
- [ ] A change to the file that holds `stage` plays the bots (the lever
      test) and changes `playtest-inputs.sh`'s hash.
- [ ] A record written before this ticket still replays.
- [ ] 1747 holds every point of *For 1747*.
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the plan of a test battle has the entrants, group, default,
  checks and summary above; the title is one line.
- Parity: a quick test battle, a few tries, one persona and the baseline
  in both modes: the plan's measures equal `playtest::play`'s. 1747
  replaces it when it deletes the old command.
- Integration: `cargo shuyi playtest` on a test battle in
  `crates/tools/tests/cli.rs`: the group, a bad stage, a bad entrant, and
  a second run that shows `was ...`.

## Completion notes

*(Filled in by the session that completes the ticket: the comparison,
the `--until-sure` decision, line counts, deviations.)*
