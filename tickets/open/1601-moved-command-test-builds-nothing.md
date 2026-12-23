---
id: "1601"
title: "The moved-command test stops building trpg-tools in release: it is the longest test on every CI leg"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1601 — The moved-command test stops building trpg-tools in release

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`a_moved_command_answers_through_xtask` (`crates/xtask/tests/cli.rs`) runs
`xtask playtest --help` to show that a command that moved to `trpg-tools`
(ADR-0129) still answers by its old name. `forward`
(`crates/xtask/src/main.rs`) runs it with cargo, and since 0537 `playtest`
is in `OPTIMISED`, so the test makes a **release build of the whole game**
(thin LTO, one codegen unit) to read one usage line. No cache holds that
build.

| Where | This test | The whole step |
| ----- | --------- | -------------- |
| Windows leg (one run) | 1,151 s | 1,158 s |
| macOS leg (same run) | 804 s | 828 s |
| Ubuntu leg (same run) | 516 s | 534 s |
| Mutants baseline (one run) | 394 s | 685 s, the last 249 s alone |
| `doc-tests` job (a docs PR) | 302 s | 311 s |

Over the runs read, it took 490 to 1,181 s a leg. The certain gain is the
time it runs alone: about 4 minutes on the mutants baseline (every shard
waits for it), 5 on `doc-tests`, 1 to 2 at the end of the Windows leg.
Until then it competes with the other tests for the cores; what that gives
back is an estimate. The local `test` gate makes the same build.

Little coverage rests on the build: `forward_args` and `build_note` have
unit tests in `main.rs`, `--release` included, and CI runs real forwarded
commands (below). Making `playtest` a debug build again is no fix: the
test already ran alone for three minutes on Windows before 0537.

## Nick input

None.

## Scope

**In:**
- The test runs the real `xtask` with a stand-in for cargo, through the
  `CARGO` variable `forward` already reads. It checks the exact arguments,
  that the output passes through, and that the exit code comes back.
- The check on the text `usage: cargo xtask playtest` moves to
  `crates/tools/tests/cli.rs`, on the program the test build already made.
- `.config/nextest.toml`: the test leaves the `ci` priority list, and the
  comment above the list no longer names it.
- The times before and after, in the Completion notes.

**Out (do not do):**
- A guard against other tests that start cargo: too much for one known case.
- Changing `OPTIMISED`, `forward_args` or any workflow.
- The other slow tests (1608), the test legs' build profile (1607) and
  what the mutants baseline runs (1606).

**Expected size:** about 80 lines, no production code but a comment and
an attribute.

## Implementation steps

1. Commit two small stand-ins beside the test, for example
   `crates/xtask/tests/fake-cargo.sh` (mode 100755: `git update-index
   --chmod=+x`) and `fake-cargo.cmd`. Each prints its arguments on one line
   and exits with the code in `FAKE_CARGO_EXIT`. Committed files rather
   than ones the test writes: starting a script another thread has just
   written can fail with "text file busy" on Linux.
2. Rewrite the test. Pick the stand-in with `cfg!(windows)`, set `CARGO` to
   its absolute path (from `CARGO_MANIFEST_DIR`), and run `playtest --help`
   with exit codes 0 and 3. Assert that stdout is
   `run -q -p trpg-tools --release -- playtest --help` and that xtask exits
   with the same code. With xtask's `private-assets` feature on,
   `--features private-assets` follows `--release`: build the expected line
   with `cfg!(feature = "private-assets")`.
3. In the test's comment, name the real forwarded commands CI still runs:
   `cargo xtask skill-pack --check` (job `shuyi-checks`) and `cargo xtask
   playdate --release --device` (job `playdate`). Say that the release
   path of a bots' command rests on this test and
   `the_bots_commands_always_run_optimised`.
4. In `crates/tools/tests/cli.rs`, add
   `playtest_help_prints_its_usage_and_exits_0` with the `tools()` helper
   (`CARGO_BIN_EXE_trpg-tools`).
5. `forward` is `#[mutants::skip]` "as a test of it would build
   trpg-tools". That is no longer true: remove the skip and its comment.
   If CI's mutants job then reports a survivor that a small case here can't
   catch, put the skip back with the true reason.
6. Edit `.config/nextest.toml`.
7. Read the "before" times from the newest full `main` run and the newest
   docs-only PR that ran `doc-tests`, the "after" times from this PR's
   runs (for `doc-tests`, the first later docs PR, or say it is not
   measured yet). If 1473 is still open, add a line to its Context that
   its ten runs start after this ticket's merge.

## Acceptance criteria

- [ ] `cargo test -p xtask --test cli` passes with no `trpg-tools` build:
      `target/release/` is not made or changed by it.
- [ ] The test fails when `playtest` is taken out of `OPTIMISED`, and when
      `forward` always answers 0 (tried by hand, said in the notes).
- [ ] The test passes on CI's Windows, macOS and Ubuntu legs, in under 5 s
      on each.
- [ ] `cargo test -p trpg-tools --test cli
      playtest_help_prints_its_usage_and_exits_0` passes.
- [ ] `.config/nextest.toml` no longer names the test.
- [ ] The Completion notes hold a before and after table: the three `test`
      legs, `doc-tests` and the mutants baseline.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the rewritten test (exit codes 0 and 3) and the new one in
  `crates/tools/tests/cli.rs`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
