---
id: "1207"
title: "Use the engine's playtest command history and workflow"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["1180", "1404", "engine#2532", "engine#2533", "engine#2021"]
nick_input: none
completed:
---

# 1207 — Use the engine's playtest command, history and workflow

## Context

This is the command/workflow half of 1180, split by the 2026-11-01 PR
review before implementation. 1180 moves weighted personas, targets,
threats and candidate order onto the engine, preserving the game's
semantic hooks and seeded behavior. It leaves the old xtask command
working so this ticket has a baseline to compare with.

Engine 2532 already owns playtest plans, entrant groups, threads, defaults,
timing and reports; 2533 owns summaries and history; 2021 owns the reusable
workflow. All three shipped before the game's 2026-10-25 engine pin move
to `b4591a81`, and the current pin has passed them. The game still copies
those responsibilities in `crates/tools/src/playtest.rs` (664 lines) and
its tests (641 lines), plus a workflow loop. This ticket removes those
copies, as the original 1180 required
([ADR-0095](../../docs/adr/0095-playtest-personas-plan-their-turn-and-score-what-a-player-sees.md)).

2026-11-17 friction sweep ([report](../../docs/research/friction-2026-11-17.md),
bucket B5 with 1180, 0173, 1170, 0182 and 1294): the copy keeps
growing. `playtest.rs` is now 747 lines and its tests 733;
`playtest.yml` is 251 (it was 94). Order: 1180, then this.
Nick chose on 2026-11-18 to land 0173 as built (PR #747) rather than
wait for this ticket, so its levers, report reuse and seed-range split
are on `main` already, on the game's workflow: this ticket carries them
over to the engine's workflow rather than building them.

**The hook chain** (2026-11-16, either order): if 1276 (the grinder bot) lands first, carry its grinder entrants and margin over from `crates/tools/src/playtest.rs`.

**2026-12-03, ticket 0537:** `crates/tools/src/playtest.rs` now plays the
tries from one shared queue, the persona that thinks most first
(`work_order`, an `AtomicUsize` over the list), defaults `--threads` to
five sixths of the cores (`default_threads`, from 0537's threads table)
and has `--until-sure` (`playtest/sure.rs`: a 99% Wilson interval every
10 tries from 20 on, the stop the same on any thread count; the report's
`stopped at 40 of 100 (sure: outside)`, `Played::stopped` in the JSON).
The engine's playtest runner (engine#2532) carries all three over,
through the `engine-change` skill with Nick's OK, or this ticket keeps
them on the game's side.

**2026-11-27, ticket 1395:** `crates/tools/src/playtest.rs`'s import of the
playtest runner moved from `shuyi_core::bots::playtest` to the engine's
prelude, `shuyi_platform::prelude::test` (the same items). A `use` line
only: engine#2532 needs no change for it.

**2026-12-11, ticket 1180:** a persona is now the engine's
`shuyi_core::Persona<PersonaGame>` (its mode in `game`, its weights a map
by feature name), which isn't `Copy`: `crates/tools/src/playtest.rs`
clones it into `BattleEntrant::persona`. `targets.ron` is the engine's
`Targets<Difficulty>` (kinds `skirmish` and `hold`, the old `faster` as
a `medians` entry), read by the game's `Targets::from_ron`. A clone and
a type only: engine#2532 needs no change for it. What 1180 leaves for
this ticket: the command, its history and summary lines, the workflow
and the xtask wrapper, all unchanged by 1180.

2026-12-14: Amended by the 2026-12-14 retro (docs/research/retro-2026-12-14-prs-958-1026.md): `.github/playtest-inputs.sh` hashes all of `crates/core`, `crates/content` and `crates/bots`, test files included, so a test-only push misses the report cache and replays every battle. Four test-only commits did in the window (c64767df, 2a71e160, f36de35e, 6704db1e), roughly 250 job-minutes. `playtest-levers.sh` already skips `*/tests/*`, `*/tests.rs` and `*_tests.rs` (its line 71). When this ticket rewrites the hash's file list, leave those out too. A few lines; the plan stays within its 2,000.

## Nick input

None. Reports and seeded results are verified against the existing
command, not by a new gameplay sign-off.

## Scope

**In:**
- `Trpg::playtest_plan` in `crates/tools/src/game_tools.rs`, reusing its
  existing `playtest_stages` and `playtest_defaults` (100 tries, seed 1,
  turn cap 60). Stage ids are the battles in `assets/battles/`; build a
  `BattleStage` from that battle's player slots and the same lead/army
  initialization the old command uses.
- Entrants `baseline`, `casual`, `normal`, `hardcore`, with modes as their
  labels; `all` means the three personas, default entrant is `baseline`.
  The baseline's `--mode classic|casual` remains a game option; personas
  keep their own modes. Use 1180's `BattleEntrant` and targets' checks
  for the stage's difficulty.
- Declare the old report lines as engine summary items over the same
  named measures: won, deaths in Classic or retreats in Casual per try,
  most fallen unit, items median/max and turns median, and 0527's units
  table (a line per player unit at the start, `Record::units`: its
  level, `can hurt h/n`, the medians of `dealt`, `kills` and `levels`,
  its share of the army's EXP and its flags, `trpg_bots::flags`). The engine
  supplies seconds per try, `was ...`, previous date/commit, history,
  report serialization, `--brief`, groups and threads.
- Delete the old `crates/tools/src/playtest.rs` and its generic wrapper
  tests, the module/dispatch/help in `main.rs`, and the old command's
  direct CLI tests there. Retain game-specific construction and semantic
  regression coverage through the new plan and `crates/xtask/tests/cli.rs`.
  Do not relocate a runner, worker pool, history reader or formatter.
  `playtest::stage` (the `BattleStage` builder, about 20 lines) is the
  exception: `game_tools/plays.rs` calls it for `bots` and `replay`, so
  it moves beside the plan rather than going with the file.
- `.github/workflows/playtest.yml` calls the engine's reusable workflow
  pinned to `shuyi-engine.rev`, with the game's lever script
  `bash .github/playtest-levers.sh`, required macroquad system packages,
  release tool build and `cargo shuyi playtest --every-stage --entrant
  all --brief`. Missing plans are errors, not `allow-no-plan` successes.
  Preserve 0514's lever filtering and 0515's concurrency: each push runs
  to completion; a newer PR commit may cancel its previous run.
  Preserve what 0172 and 0174 added, if done: the lever expansion from
  the `assets-private.rev` pins (0172; if not done, whichever lands
  second merges the other's lever-script lines); the draft skip and
  `ready_for_review` (0174).
- **From 0173 (done, PR #747):** keep `.github/playtest-levers.sh`
  (the narrower code levers, the comment/test-only stripping) and its
  unix-only test `playtest_levers_skip_comments_tests_and_presentation`;
  `.github/playtest-inputs.sh` and the report reuse in `detect` (the
  cache, and the merged PR's run on `main`); and the seed-range split
  of `SPLIT_BATTLES` with its `merge` job. Rewrite the hash's file list
  against the plan's paths, not the deleted
  `crates/tools/src/playtest.rs`, leaving out test files (`*/tests/*`,
  `*/tests.rs`, `*_tests.rs`, as `playtest-levers.sh` does; `testkit.rs`
  too only if nothing outside tests compiles it), and put `--merge` (today in that file)
  where the engine's playtest command can join parts, or ask the engine
  for it.
  Preserve 0530's split too: one job per battle (all its personas in
  one run) and a job that gathers their summaries, since one job
  playing every stage in turn runs out of time. If the engine's
  reusable workflow can't split by stage, that is an engine ticket
  first (the 2026-11-17 sweep found it can't yet, a per-battle matrix;
  ask Nick before filing it, the `engine-change` skill).
- Replace the deleted wrapper's path in `.github/playtest-levers.sh`
  with the plan's new paths. Ensure `engine-pin` moves the reusable
  workflow's engine SHA with the dependency pin, using its existing
  pin-update mechanism and regression tests.
- Update `docs/playtesting.md`, ADR-0095's ownership notes,
  `docs/engine/boundary.md`, command references and this ticket's
  friction row. Keep 1180's before/after counts to verify the original
  combined reduction across `trpg-bots` and `xtask`.

**Out (do not do):**
- 1180's bot/helper migration, which is needed first. No persona tuning,
  new bands/floors, success rules or measure names.
- Training a bot (0507), human calibration (0508), campaign play (0512)
  or the modkit (1021), beyond adapting an already-shipped consumer to
  the same report. Their own feature work remains theirs.
- Reimplementing shipped engine APIs, a new engine feature, or a ticket
  only to move the engine pin.

**From 1240 (done):** `Trpg::playtest_plan` exists (`plays::plan` in
`crates/tools/src/game_tools/plays.rs`) with the plain `baseline` run in
Classic, no checks, and its play record written by the `Recorded`
entrant's `record`: grow that plan with the stages, personas, checks and
summary here, keeping its record. The `Recorded` wrapper forwards four
methods only to add the record (friction log, 2026-11-07): when the plan
grows, write the record from `trpg_bots::BattleEntrant` itself (its
battle and `PlayRecord` moved into `trpg-bots`) and drop the wrapper.

**Either order with 0507, 0508, 0512 and 1021:** if one is done, migrate
its command/report use to `cargo shuyi playtest` here, preserving its
output (`playtest-compare` still reads personas through 1180's engine
`Persona`); if not, update its ticket to use the engine command when it
lands. 1180 independently owns the shared bot-type adaptation. 0509's
autobalance already shipped: preserve its report and plan integration;
do not resurrect its deleted private search command.

**Either order with 0520:** if it is done, reuse its shared campaign-army
provider for the plan/stage adapter and preserve its carried levels,
resources, pack setup and Chapter 2 reports. If not, retain the existing
starting-army behavior here and leave 0520 the active plan/provider paths
and engine command syntax. Do not restore a fresh-army setup over 0520's
correction or make that balance correction wait for this cleanup.

**Either order with 1233:** if 1233 is done, its xtask `playtest` row
(`docs/engine/boundary.md:270`) says "moves with 1207": write it as
moved with the rest of this ticket's `boundary.md` change; if not,
change that row here, and 1233 leaves it.

## Implementation steps

1. Before changes, save the old command's Chapter 1 persona and baseline
   reports (20 tries, seed 1, turn cap 60) outside the repository. Include
   both baseline modes and representative test battles. Keep per-try
   measures, checks/verdicts and displayed summary numbers; timing is
   recorded but cannot be compared for exact equality.
2. Read the engine's current `GameTools::playtest_plan`, `PlaytestPlan`,
   `Summary` and reusable workflow contract. Implement the small plan
   adapter from the game's existing `BattleStage`, entrants and targets.
3. Run matching `cargo shuyi playtest --stage <id> --entrant all --tries
   20 --seed 1 --turns 60 --report <file>` and baseline cases. Compare
   normalized per-try measures and verdicts, not JSON formatting. Find
   any behavior difference; do not retune the personas to conceal it.
4. Remove the old wrapper and replace direct CLI coverage with tests of
   the engine command via the game's tool program; retain only tests of
   game-owned semantics and adapters in the game.
5. Replace the workflow loop, preserve lever/concurrency behavior and pin
   updates, then update docs and consumer references. Exercise the
   reusable workflow on this PR and record its run.
6. Measure production lines and PR size, write the friction row and
   completion evidence, and run the gates including
   `cargo xtask ticket-lint --check-engine`.

**Expected size:** about 80–100 new production lines for the plan and
about 2,050 deleted wrapper/test lines (measured on 2026-11-28: `playtest.rs` 1,063 and
`playtest/tests.rs` 988; 1,305 when written, 1,480 later), plus a small replacement workflow,
focused CLI tests, dispatch removal, docs and the ticket move. Plan about
1,950–2,000 total changed lines, including deletions and tests, rather
than counting added production lines alone. Re-estimate before coding;
if the full diff no longer fits, split a standalone piece without
dropping any acceptance requirement (ADR-0101). Carrying 0173's
levers, reuse and split over is mostly moving lines, not writing them.

## Acceptance criteria

- [ ] The pin is past the three named engine tickets and the plan runs;
      `cargo xtask ticket-lint --check-engine` passes.
- [ ] `crates/tools/src/playtest.rs` and its wrapper tests are gone;
      `cargo xtask playtest` reports unknown command or xtask usage.
- [ ] New-command persona and baseline runs on the same seeds give the
      old command's per-try measures and check verdicts, including both
      baseline modes; no persona settings or decoded target values change.
- [ ] Every original summary metric listed in Scope has the same number
      and mode meaning. Seconds per try is still reported; the second
      matching run shows `was ...` and previous date/commit from history.
- [ ] `--threads 1` and the default give the same ordered tries,
      measures, verdicts and summary values, ignoring only measured
      wall-clock timing and history timestamp/commit metadata.
- [ ] `all` selects exactly the three personas, the default is baseline,
      and an unknown stage/entrant or invalid mode gives a clear error.
- [ ] The PR's Playtest workflow uses the engine reusable workflow and
      passes, with every battle's table in its job summary; a missed
      band is reported and only a floor/tool failure fails the run.
- [ ] The lever regression tests still skip art/dialogue-only changes
      and play for the new plan's changes; push runs cannot cancel one
      another, and the next pin update moves the workflow SHA too.
- [ ] 0173's levers, report reuse and split still work on the engine's
      workflow: its lever test passes, a docs-only push reuses from
      cache, and ch03 still plays in two parts joined into one report.
- [ ] `playtest-inputs.sh` gives the same hash before and after a change
      to a `tests.rs` file only (shown in the PR body).
- [ ] Against 1180's recorded pre-migration baseline, combined
      `trpg-bots` and `xtask` production lines are down by at least 700,
      measured with `cargo xtask code-lines`, with no relocated copies.
- [ ] The friction log has this step's measured row, and completion
      notes name the engine PRs and link the workflow and comparisons.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the game tool program exposes the plan; the CLI tests
  invoke `cargo shuyi playtest` on test battles, including modes/groups,
  bad options, threads and history's second-run comparison.
- Behavior: preserve `crates/bots/tests/baseline.rs`; keep a small seeded
  per-try measure/verdict fixture if it runs within a minute.
- Workflow: lever-script and pin-update regressions, plus the real PR run
  through the reusable workflow and its complete stage summary.

## Completion notes

*(Filled in by the session that completes the ticket: comparisons,
engine PRs, workflow run, line counts, deviations and friction evidence.)*
