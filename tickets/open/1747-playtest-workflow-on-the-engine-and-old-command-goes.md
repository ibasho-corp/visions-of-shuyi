---
id: "1747"
title: "The playtest workflow runs the engine's command, and the game's old playtest command goes"
type: infra
milestone: "Engine: carve"
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1207", "engine#3447"]
nick_input: none
completed:
---

# 1747 — The playtest workflow runs the engine's command, and the game's old playtest command goes

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)): 1207 was too big
for one PR, so it was split. 1207 grows `Trpg::playtest_plan`
(`crates/tools/src/game_tools/plays.rs`) with the personas, checks and
summary lines, and proves that `cargo shuyi playtest` gives the old
command's tries. This ticket is the second half: CI moves to the engine's
command, then the old one is deleted.

What is there now:

- **The old command**, `cargo xtask playtest <battle> --bot all`:
  `crates/tools/src/playtest.rs` (1,203 lines), `playtest/sure.rs` (178)
  and their tests (1,281), with `fn playtest` and the dispatch arm
  in `crates/tools/src/main.rs`.
- **The workflow**, `.github/workflows/playtest.yml` (530 lines). `detect`
  reads the levers and reuses reports of the same inputs; `build` makes
  `trpg-tools` once; `play` runs one job per battle, two for a battle of
  `SPLIT_BATTLES` (seeds 1-50 and 51-100); `merge` joins those with the
  game's `playtest --merge`; `playtest` gathers and judges.
- **The merge.** The engine has none at today's pin: engine#3447 adds
  `shuyi playtest --merge a.json b.json`, which reads the engine's
  `--report` files. The game's `--json` has another shape, so the parts and
  their merge must switch together. That is why this ticket takes over
  1404's work.
- **The engine's reusable workflow** plays every stage in one job
  (`Play every stage`), with no draft skip and no reuse of reports. One job
  for all the battles ran past 150 minutes here (0530), so today it can't
  replace the game's.

**From 1207** (its session fills this in): what became of `--until-sure`;
which lines of the old report the engine can't print (each unit's share of
EXP and flags, the full army lines); how the engine's threads and try order
compare in time; whether the engine's shared queue is in the pin; the numbers
of its comparison. If those lines are still
missing, printing them needs an engine change (Nick's OK first): a plan adds
a block of text of its own under an entrant, made from its tries. Without
it, name the lost lines in the completion notes; don't keep the old command
for them.

**The shared queue.** The engine deals tries to its threads by a fixed
stride, so on a PC whose thread count is a multiple of 3 each thread plays
one persona only and most wait for the slowest (1207, *The engine's thread
pool*). The 4-core CI runners aren't hit. So the workflow (steps 1-4) doesn't
wait for the engine's fix, but the deletion (steps 5-7) does: see *Implementation
steps*.

## Nick input

None. The game keeps its own matrix unless the engine's reusable workflow
already plays a job per stage. Adding that needs an engine change (Nick's OK
first, the `engine-change` skill): a job per stage in the reusable playtest
workflow. Don't wait for it.

## Scope

**In:**
- `playtest.yml` runs the engine's command in every job, split battles
  joined by the engine's `--merge`.
- Kept as they are: the levers, the report reuse, one job per battle, the
  battles that are split, the draft skip, no canceled push to `main`, the
  one-day `trpg-tools` artifact.
- `.github/playtest-inputs.sh` leaves test files out of its hash.
- The old command, its tests and its dispatch are deleted.
- The commands written in the docs, the work-ticket skill and the open
  tickets are the new ones.

**Out (do not do):**
- The plan, its summary lines and the parity proof (1207).
- Any change to the personas, bands, tries, seeds or split battles.

**Order with other tickets:**
- **1404**: if it is done, `merge` already calls the engine; start from
  that. If it is still open, this ticket does all of it: say so in its
  completion notes and move it to `done/` in the same PR. If Nick dropped
  it, there is nothing to move.
- **1621** (a key per battle), either order. If it is done, keep its key
  module, its store and its summary wording, and replace `playtest.rs` in
  its `.github/playtest-code.sh`. If not, it builds on the workflow left
  here.
- **1601** (the moved-command test), either order: the usage text both its
  test and today's look for becomes the engine's (step 5).
- **1608** step 4 speeds up `playtest/tests.rs`, which goes here: if 1608
  is open, take that step out of it.
- **0507, 0508, 0512, 1021, 1276**: each says what to do with the old
  command if 1207 is open. If one is done and still calls
  `crate::playtest`, move that call to the plan here.

## Implementation steps

Estimate first. About 2,700 deleted lines (less whatever 1207 already
moved), 60 changed in the workflow and scripts, 200 in tests, docs and
tickets. A
deletion this size is over the 2,000 plan and under the 3,000 warning
(ADR-0101). Split it with `write-ticket` if the estimate passes 3,000, or if
the shared queue isn't in the pin and Nick said yes to it: steps 1-4 (the
workflow) are this ticket, steps 5-7 and their criteria the next one, blocked
by that engine ticket. If he said no to the queue, delete anyway and give the
time of `ch01 --entrant all` before and after in the completion notes.

1. Read `cargo shuyi playtest --help`. If it has no `--merge`, the pin is
   behind engine#3447: move it first (`engine-change` §7).
2. **`play`.** CI has only the built program, so it runs
   `target/release/trpg-tools shuyi playtest --stage "$BATTLE" --entrant
   all --brief --no-history`. A whole battle keeps its text and exit code
   as now. A part adds `--seed "$SEED" --tries "$RUNS" --report
   "parts/$BATTLE-$PART.json"`; its exit code is only shown.
3. **`merge`.** `... shuyi playtest --merge parts/$BATTLE-1.json
   parts/$BATTLE-2.json --no-history`, its text and exit code kept as the
   battle's. `playtest` still fails on a blocked battle or one not played;
   the `^try ` filters go, since `--brief` prints no line per try.
4. **The scripts.** 1207 added the file that holds `stage` to
   `playtest-levers.sh` and `playtest-inputs.sh`; take
   `crates/tools/src/playtest.rs` out of both and add any other file the
   plan is in. In
   `playtest-inputs.sh` leave out what the levers do: `*/tests/*`,
   `*/tests.rs`, `*_tests.rs` and `*/testkit.rs` (git's `:(exclude)`
   pathspecs; `crates/bots/src/testkit.rs` is compiled for tests only). Its
   `crates/ui/tests/it/fixtures` entry goes too: no bot has read those
   records since 0531.
5. **Delete** `playtest.rs`, `playtest/` and `fn playtest`.
   - 1207 moved `stage`, `army`, `LEAD_NAME`, `PERSONAS_FILE` and
     `TARGETS_FILE` out: check that nothing else imports from
     `crate::playtest`. The function it made for the old report's extra lines
     goes too if only the old command calls it.
   - 1207's parity test compares with `playtest::play`: replace it with a
     fixture of the same tries' measures.
   - **Keep the name `playtest`** in xtask's `FORWARDED` and `OPTIMISED`,
     and add it to `dispatch`'s first arm, which hands the old names to
     `shuyi`, and to the *moved to Shuyi's tools* list of `USAGE` (a test
     compares the two lists). `cargo shuyi playtest` builds in debug, where a try takes 8 to
     10 times as long (0537). `cargo xtask playtest --stage ch01 --entrant
     all` stays optimized.
   - Replace the CLI tests that ran the old flags
     (`playtest_prints_the_report_and_exits_0` in
     `crates/tools/tests/cli.rs`; `playtest_help_and_bad_args` and
     `playtest_reports_a_battle_and_fails_on_an_unknown_one` in `main.rs`)
     with the same checks on the new command: a report, an unknown battle, a
     blocked one (`quick`, Casual, `--turns 1`). The test of the usage text
     (`a_moved_command_answers_through_xtask` in `crates/xtask/tests/cli.rs`,
     or where 1601 put it) looks for the engine's.
6. **`--until-sure`** (stop a persona once its share is clearly in or out
   of its band): do what 1207 decided (*From 1207*). Dropped, its section
   *Trying a variant cheaply* in `docs/playtesting.md` says `--tries 40`
   instead: it was a screen for trying a variant, never a verdict.
7. **Docs.** `docs/playtesting.md` (*Running it*, *Reading the report*, the
   code list), ADR-0014's Playtest row, the command in ADR-0095 and
   ADR-0129, `boundary.md`'s `playtest` row, a row in
   `docs/engine/friction.md`. Then `grep -rn "xtask playtest \|playtest
   ch0" tickets/open .claude/skills crates` and change `<battle> --bot x
   --runs n` to `--stage <battle> --entrant x --tries n`, `--turn-cap` to
   `--turns`, `--json` to `--report`, and `--bot baseline --mode casual` to
   `--entrant baseline-casual`.

## Acceptance criteria

- [ ] A "Run workflow" run on the branch plays every battle and fails only on
      a battle that is blocked on `main` too. For every battle its success
      counts and verdicts equal those of a `main` run with the same rules,
      content, bots and pin, the split battles (`ch03`, `side_company_ledger`)
      included. Both runs are linked in the completion notes.
- [ ] That run has one `play` job per battle, two per split one.
- [ ] A second push to the pull request with the same inputs plays nothing and says the reports
      were reused.
- [ ] `playtest-inputs.sh` prints the same hash before and after an edit to
      a `tests.rs` file only (shown in the PR body), and another one after
      an edit to a rule.
- [ ] `crates/tools/src/playtest.rs` and `crates/tools/src/playtest/` don't
      exist, and `grep -rn "crate::playtest" crates/tools/src` finds
      nothing.
- [ ] `cargo xtask playtest --stage quick --entrant baseline --tries 2`
      prints the engine's report from a release build.
- [ ] The completion notes give `cargo xtask code-lines` for `trpg-bots`
      and `trpg-tools`, before and after.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/xtask/src/main.rs`): `playtest_levers_skip_comments_tests_and_presentation`
  plays for a change to the plan's file; a test beside it for the inputs'
  hash (unix only, as that one is); `the_bots_commands_always_run_optimised`
  with the new flags. `workflow_guard`'s tests pass unchanged.
- Integration: the CLI checks of step 5, and the workflow runs above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
