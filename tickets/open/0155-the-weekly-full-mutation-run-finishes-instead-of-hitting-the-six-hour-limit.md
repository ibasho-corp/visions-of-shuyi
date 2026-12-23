---
id: "0155"
title: The full mutation run goes in nightly slices that finish within the job limit
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0155 — The full mutation run goes in nightly slices that finish within the job limit

## Context

Found by 0153's measurement (`docs/research/0153-keeping-the-story-private.md`,
§1.4). The full mutation run (`mutants.yml`, jobs `weekly-baseline` and
`weekly`) ran every Monday and never gave a result: ten scheduled runs in a
row were cancelled at GitHub's 6-hour job limit or failed, at about 1,445
runner minutes a week. The schedule is off since 1429, so the jobs run only
by hand (`workflow_dispatch`), and there has been no full mutation report
since the code grew.

The PR gate fixed the same problem with small shards. ADR-0047 introduced
the shards with nextest; ADR-0100 limits a shard to about 60 mutants and 150
minutes, planned by the `plan` job. The `weekly` job still runs
`cargo mutants --shard N/4 --baseline=skip` over the whole workspace, with
no nextest, no timeout and no plan.

The repository is public, so the minutes are free today, but every job
holds one of the 20 the account runs at once (ADR-0100), and every PR's CI
waits for the same 20.

**The whole workspace is too much for one run.** On 2026-11-30 it had
22,201 mutants: `ui` 10,826, `tools` 3,464, `content` 2,682, `core` 2,503,
`xtask` 1,227, `bots` 782, `engine-watch` 340, `playdate` 318 and `writer`
59. The PR shards take about 39 s of shard time a mutant, so a full run
would take about 14,400 job-minutes, some 12 hours of every runner, and at
60 mutants a shard 371 jobs, over the 256 a matrix allows. The PR gate
already tests every mutant of every diff, so what this run adds is a
mutant whose catching test was later changed or removed (ADR-0100, *What
this gives up*). So each night tests one slice of the code, and the slices
together cover the workspace in about 20 nights.

Amended 2026-12-22 (full audit): a rotating nightly slice replaces the full
run ([report](../../docs/research/2026-12-22-full-audit.md)). Best worked
after 1606 (a mutant's own module's tests first) and 1609 (warm shards),
which make every shard cheaper; it doesn't need them.

## Nick input

None.

## Scope

**In:**
- A plan job that lists the whole workspace's mutants in CI and records the
  count.
- One slice of at most 1,200 mutants a run, picked from the date: shards of
  about 60 mutants (ADR-0100), at most 10 at once, with nextest, the
  `mutants` profile, `--jobs 2` and the PR gate's `--timeout 720`.
- Files whose own tests changed on `main` in the last day go first,
  whatever their slice.
- A `slice` input of `workflow_dispatch`, to run any slice by hand.
- Each slice's missed list kept, and the newest list of every slice joined
  in the run's summary.
- A nightly schedule, added only once a slice run by hand has finished.
- An ADR amending ADR-0100 (`write-adr` skill): the slices, their order,
  and what a rotating run gives up (a missed mutant can wait 20 nights).

**Out (do not do):**
- Changing the PR gate (`mutants (diff)`), its shard size or its timeout.
- Fixing the missed mutants the report finds: file them as tickets
  (`write-ticket`).
- Running mutation testing on Nick's PC (never).

**Either order with 1425** (the engine's redundancy sweep of 2026-11-28):
if 1425 is done, `mutants.yml` is a call to the engine's workflow, so the change needs an engine change
(Nick's OK first, the `engine-change` skill): a full run in rotating
slices, or one of the inputs 1425 passes. If not, change the game's file as
planned, and 1425 carries it into the inputs.

## Implementation steps

1. Read `.github/workflows/mutants.yml` (`plan`, `baseline`, `pr`,
   `mutants-result`, `weekly-baseline`, `weekly`), ADR-0047 and ADR-0100.
2. **The count.** Add a `full-plan` job that runs
   `cargo mutants --list --json` over the workspace (it builds nothing) and
   writes the total and the count per crate to the job's summary. Check out
   with `fetch-depth: 0`, for step 3's look at the last day's changes.
3. **The slice.** Put the choice in a pure function of
   `crates/xtask/src/mutants_rules.rs`, with an xtask command that reads the
   list and prints the files and the shard count:
   - the number of slices is a constant, enough that each holds at most
     1,200 mutants. At the count above: 15 for the crates that ship or test
     the game, and 5 for `tools`, `xtask` and `engine-watch`, which never
     ship. Take the real numbers from step 2;
   - deal the files, each group into its own slices, the biggest file left
     into the smallest slice each time. Ties go by path, so the same tree
     always gives the same slices;
   - the slice is the `slice` input, or else the days since 1970 modulo the
     number of slices (`$(date +%s) / 86400 % N`);
   - in front come the source files whose own tests changed on `main` in
     the last day: `x.rs` or `x/mod.rs` for a changed `x/tests.rs` or
     `x_tests.rs`, and a file with a changed line inside its own
     `#[cfg(test)]` module. Add them up to 240 mutants; the summary names
     any that didn't fit. None on a run by hand;
   - the shards: the run's mutants over 60, rounded up. Print the slice's
     number, its files and its count in the summary, and a warning when a
     slice is over 1,200 (the constant must grow).
4. **The shards.** Point `weekly` at that matrix: one `-f <file>` for each
   file of the run, `--shard` over them with `--sharding round-robin`,
   `--test-tool=nextest`, `--baseline=skip`, `NEXTEST_PROFILE: mutants`,
   `--jobs 2`, `--timeout 720`, `timeout-minutes: 150`, `max-parallel: 10`,
   and an artifact per shard. `weekly-baseline` runs the unmutated tests
   under nextest with the same profile, as `baseline` does. Rename both jobs:
   they are no longer weekly. The workflow's `concurrency` group cancels a
   running run on the same ref: add the event and the slice to it for these
   runs, so a run by hand on `main` doesn't cancel the nightly one.
5. **The report.** Add a result job that merges the shards' `missed.txt`
   into one artifact named for the slice (`mutants-missed-slice-<n>`, kept
   30 days or more), then downloads the newest such artifact of every other
   slice (`actions: read`) and writes one summary: the missed mutants by
   slice, each with its date, and the slices with no list yet. It fails only
   on a job error, not on missed mutants (this run reports; it gates
   nothing). Today's shard step has `continue-on-error: true`, which hides
   real errors too: drop it, and let the step pass on cargo-mutants' exit
   codes 0, 2 (missed) and 3 (timed out) and fail on any other.
6. Run one slice by hand (`gh workflow run mutants.yml -f slice=0`), watch
   it once, and put its run link, the total count, the shard count, its
   job-minutes and how many nights cover the workspace in the completion
   notes.
7. Only if that run finished with every shard under 150 minutes, add the
   nightly `schedule:`, at an hour with few merges, and let the jobs' `if:`
   accept the `schedule` event beside `workflow_dispatch`. Otherwise leave
   it out and say so in the completion notes.

## Acceptance criteria

- [ ] A `workflow_dispatch` run of one slice finishes with every shard
      under 150 minutes (run linked in the completion notes), and the notes
      say how many nights cover the workspace.
- [ ] The run's summary has the workspace's mutant count.
- [ ] The slices together hold every mutated file exactly once, and none is
      over 1,200 mutants (unit test on made-up counts; today's checked by
      the command's output).
- [ ] No more than 10 shards run at once.
- [ ] The missed mutants are listed in one artifact for the slice and joined
      with the other slices' newest lists in the summary.
- [ ] `mutants.yml` has a `schedule:` only if the run of step 6 finished.
- [ ] The ADR has the mutant count, the slices and the nights they take.
- [ ] The PR gate's jobs are unchanged (`git diff` shows no change to `pr`
      or `mutants-result` beyond shared steps).
- [ ] zizmor passes on the changed workflow.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`mutants_rules.rs`): made-up counts give slices that are complete,
  without overlap, even and within the limit; the tool crates are only in
  their own slices; the same input gives the same slices; the files whose
  tests changed come first and stop at 240 mutants; the day picks the slice.
- The workflow is checked by its run (step 6) and zizmor.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
