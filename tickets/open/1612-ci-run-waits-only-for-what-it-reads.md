---
id: "1612"
title: "SonarCloud waits only for the Linux tests, and main doesn't test again a tree its PR already tested"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["1601", "1603"]
nick_input: none
completed:
---

# 1612 — SonarCloud waits only for the Linux tests, and main doesn't test again a tree its PR already tested

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Two waits in
`.github/workflows/ci.yml` that buy nothing:

1. **`sonar` waits for Windows and macOS.** It has `needs: [clippy, test]`,
   and `test` is a matrix of three systems, but it reads only clippy's
   `clippy.json` and the Ubuntu leg's `lcov.info`. In 30 of 31 full runs it
   was the last job before `ci-result`, the required check. Median ends:
   Ubuntu 14.0 minutes, macOS 16.5, Windows 23.8, `sonar` 25.1,
   `ci-result` 25.4. So this saves a little over a minute a run.
2. **`main` tests a merge again.** `changes.yml` judges a push only by its
   own commits, so each code merge runs the whole matrix. In 5 of 12
   sampled merges (PRs 1099, 1097, 1094, 1092, 1089) `main` hadn't moved
   since the PR's last run, so the push tested the very same files: about
   92 job-minutes each, among them macOS runners that PRs queue for.

1601 takes a nested release build out of the tests and 1603 makes other jobs
restore their dependencies. Both change the times above and the same file,
so they come first.

ADR-0014 holds the gates. Ticket 1505 (ADR-0143) built what part 2 reuses:
`green_head` in `changes.yml`, which finds a PR head's green `ci-result`,
checks that every job of that run passed or was skipped, and reads a notice
its `detect` job wrote (`Tested base`).

## Nick input

None.

## Scope

**In:**
- The Ubuntu coverage leg becomes its own job, `test-linux`; `sonar` needs
  `clippy` and `test-linux`.
- Windows tests in two parts, **only if** still slow (step 3).
- A push to `main` whose tree a green PR run tested skips `ci.yml`'s heavy
  jobs.
- ADR-0014 (its table and a dated note) and the comments in both files.

**Out (do not do):**
- Reasoning about trees that differ, even by docs alone: only an identical
  tree skips.
- Splitting macOS: its runners already queue.
- Skipping anything in `codeql.yml`, `security.yml`, `mutants.yml` or
  `playtest.yml`.
- Which jobs are required, or whether SonarCloud is (0190). `deps-cache`
  and the caches (1603), optimization levels (1607), and `private-land.yml`
  and `playtest-itch.yml` (1611).

## Implementation steps

1. **Split the job.** Move the Ubuntu leg of `test` to `test-linux` (system
   libraries, llvm tools, coverage run, doc tests, `coverage-report`
   upload, the same `env` and `deps-test` cache). `test` keeps Windows and
   macOS and loses its `if: matrix.os == 'ubuntu-latest'` steps. A draft
   runs `test-linux` alone (ticket 0174), so `test`'s `if:` also asks that
   the PR isn't a draft. `deps-cache` keeps its Ubuntu `test` leg.
   Then `sonar` has `needs: [clippy, test-linux]`, and `ci-result`'s
   `needs` gains `test-linux`.
2. **The mirrored lists.** In `crates/xtask/src/gates.rs` add a
   `test-linux` gate, `ci_only` ("the `test` gate, on Linux with coverage").
   In `gates/tests.rs`, `cis_test_jobs_run_without_a_gh_login` lists it.
   Search `crates/xtask`, `scripts/`, `.claude/skills/` and the open tickets
   for `test (ubuntu-latest)`, and for text that calls the Ubuntu leg part
   of `test`. Of the open tickets, 0177, 1482 and 1607 name that leg:
   correct the job's name in those still open. Either order works with all
   three.
3. **Windows, measured.** Take the Windows leg's median over the last 10
   full runs since 1601 merged (fewer, if there aren't ten yet: say how
   many). Over about 12 minutes: give Windows two
   matrix entries that run `cargo nextest run … --partition hash:1/2` and
   `hash:2/2`, which together run each test once. Otherwise change nothing.
   Write the number in the notes either way. Never share a built test
   archive between jobs: it would hold the private content (ADR-0117).
4. **Record the tree.** In `changes.yml`, where a pull request's run writes
   the `Tested base` notice, also write one titled `Tested tree` with
   `git rev-parse HEAD^{tree}` (HEAD is the PR's merge commit). Not on a
   draft, as today. It is right on a run that judged a docs push alone too:
   1505's rules already hold the code to an earlier green run.
5. **Read it on a push.** Add a `workflow_call` input to `changes.yml`,
   `reuse_tested` (default false), that only `ci.yml` sets, so the other
   callers' answers don't change. With it, on `push`, after the push is
   classified as code:
   - keep `code=true`, and look no further, if the push changed a `Cargo.toml`,
     `Cargo.lock`, `rust-toolchain.toml` or anything in `.github/`: only
     `main`'s runs save the caches, and workflows act differently on `main`;
   - find the merged pull request whose `merge_commit_sha` is this commit
     (`gh api repos/$REPO/commits/$SHA/pulls`), and its head;
   - check that head's run as `green_head` does (move the shared part into
     one function), and read its `Tested tree`;
   - equal to `git rev-parse HEAD^{tree}`: `code=false`, empty `doc_crates`,
     and a notice linking the PR's run. Anything else, missing or failing:
     run everything, and say why in the log.
   Reading pull requests needs `pull-requests: read` in `changes.yml`. A
   caller must grant at least what a reusable workflow asks for, or it
   won't start: add it to every caller's `changes` job (`ci.yml`,
   `codeql.yml`, `mutants.yml`, `security.yml`).
6. **SonarCloud on such a push** is skipped, since its `needs` are. Its
   dashboard of `main` then stays at the last push that ran everything, and
   catches up at the next one, because a scan reads the whole tree. Say so
   in ADR-0014. The weekly triage may see findings a few merges late.
   `bench` is skipped too: the PR's run holds that tree's numbers.
7. `ci-result` and `engine-status` still run on such a push and report
   green: a skipped job passes. Say that in ADR-0014 too.

## Acceptance criteria

- [ ] In the PR's own run, `sonar` starts when `clippy` and `test-linux` are
      done, while a Windows or macOS leg still runs.
- [ ] A draft PR's run has `test-linux` and no Windows or macOS leg.
- [ ] Each test still runs on Windows, macOS and Linux, and the doc tests
      once.
- [ ] The Windows median, and over how many runs, is in the notes, with
      what was done.
- [ ] On `main`, a merge whose tree the PR tested skips the heavy jobs, with
      the notice, and a merge onto a moved `main` runs them. These need
      later merges: give the PR numbers to look at in the notes.
- [ ] ADR-0014's table and note match the workflows.
- [ ] The GDD needs no change: no game system changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

In `crates/xtask/src/gates/tests.rs`, beside 1505's classifier tests (scratch
repositories and a stub `gh`), a push to `main` with `reuse_tested`:

- the same tree and a green run: `code=false`;
- run everything for each of: a different tree; a red, canceled or missing
  run; no `Tested tree` notice; no pull request; a changed `Cargo.lock`, a
  crate's `Cargo.toml` and a workflow file;
- without `reuse_tested`, the same push is code;
- a pull request's run writes both notices, and a draft's writes neither.

`every_ci_job_is_a_gate_with_its_filter` covers the new job.

## Completion notes

*(Filled in by the session that completes the ticket.)*
