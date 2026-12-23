---
id: "1473"
title: CI's job-minutes are re-measured after the dependency cache fix
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["1465", "1601"]
nick_input: none
completed:
---

# 1473 — CI's job-minutes are re-measured after the dependency cache fix

## Context

1465 found why `ci.yml`'s `deps-cache` rebuilt cold in 3 of 10 `main` runs
(its Completion notes). It fixed two causes:

- a lookup that ignored an older cache when `Cargo.lock` changed;
- the runner images' preinstalled toolchains changing rust-cache's key.

Its re-measurement needs 10 full `main` runs after it merges, so the PR
that fixed it couldn't hold them. This ticket takes that step and 0198's
unticked timing box (`tickets/done/0198`, line 73) over.

The "before" figures, from 1465's Context, are 10 full `main` runs from
11-26 to 11-27. They averaged 86.1 job-minutes net of #901's coverage
removal and sonar. The Windows test leg took 19.8, macOS 16.6 and Ubuntu
13.0. After #917 the average was 94.3, and deps-cache added 9.3 a run.

2026-12-14: Amended by the 2026-12-14 retro (docs/research/retro-2026-12-14-prs-958-1026.md): two post-merge criteria other PRs left unticked were checked in production by the retro, and belong in this measurement's notes: #995 (1464) made a `[pin] Land` fold's CI docs-only, and 2 of the 3 folds since were (c99959d7, 49b620c0; 1fa349ce ran full CI, 88.1 job-minutes). Only 49b620c0 came under 1464's 10 job-minutes (7.1): c99959d7 took 14.9, because the four `deps-cache` legs ran on a docs-only push (Windows 7.1 of it). #992 (1466) "base moved" was confirmed, per the retro, by a run that tested 0 of 133 mutants.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
this ticket now waits for 1601, because a slow test spoils the comparison.
`a_moved_command_answers_through_xtask` builds `trpg-tools` inside the
tests of every leg. Since 0537 (merged 12-03, a day before 1465) that is a
release build. Before it, the same test made a debug build, so the
"before" runs hold a smaller version of the same cost. The
`Run the tests` step went from about 840 s to 1,100 s on Windows and from
about 735 s to 1,030 s on macOS (medians of 12 and 13 `main` runs with a
wide spread: approximate). 1601 takes the build out of the test.

What the audit measured on `main`, before 1601:

| Job-minutes a run | Before 1465 | 12-19 to 12-21 |
| --- | ---: | ---: |
| Mean of 13 full pushes | | 98.4 (97.2 net of sonar) |
| The same without two cold runs after a dependency change | | 91.2 |
| Another count, 9 successful runs | 86.1 net of sonar | 93.1 (91.9 net of sonar) |
| Windows / macOS / Ubuntu test legs (the 9 runs) | 19.8 / 16.6 / 13.0 | 20.7 / 15.8 / 13.3 |
| The four `deps-cache` legs together | 9.3 | about 1.6 |

So 1465's cache fix works, and the total is above 86 mainly for another
reason. After 1601 the legs may fall below the "before" figures, also for
a reason that isn't the cache.

## Nick input

None.

## Scope

**In:**
- Measure 10 full `main` runs that started after 1601's merge, all jobs.
  Count them the way 1465's Context did: the sum of all jobs'
  minutes, net of sonar.
- In the Completion notes, a table of the 10 runs (run id, total, net of
  sonar, deps-cache, Windows, macOS and Ubuntu test legs) and the means
  beside the "before" ones. If 1612 has merged, a push whose files its PR
  already tested skips the test legs: it isn't a full run, so look further
  back or wait for ten. Say which of 1603, 1607, 1608 and 1612, which
  change these jobs too, had merged by then.
- For each test leg, note two times apart: the test build (the log's
  `Finished` line of the test profile) and nextest's `Summary` line, so a
  slower build and slower tests can be told apart.
- Judge 1465 by the `deps-cache` job's minutes and the test build time,
  not by the total alone.
- In `tickets/done/0198`, tick the line 73 box or amend it with the
  measured numbers and a pointer here.
- The three `[pin] Land` folds above, in the same table. `deps-cache`
  should not run on a docs-only push: all it can do there is look up a key.
  1603 makes that one-line change; here, only note whether it had merged.
  Tick or amend
  `tickets/done/1464`'s line 72 box with those numbers.
- Check that `deps-cache` now restores on a miss: on a run whose
  `Cargo.lock` changed, its log shows `Restored from cache key … full
  match: false`, and the job takes minutes, not half an hour.

**Out (do not do):**
- Changing the workflows again. If the mean is still above 86, name what
  is left in the notes and file a ticket (`write-ticket`) for it.

## Implementation steps

1. Check that 1601 has merged, and when. List the runs: `gh run list --workflow ci.yml --branch main --event push
   --json databaseId,createdAt,conclusion -L 100`. Keep full runs, the ones
   where `deps-cache` and the three `test` legs ran.
2. For each run, sum each job's minutes from `gh api
   repos/ibasho-corp/visions-of-shuyi/actions/runs/<id>/jobs --paginate`
   (`completed_at - started_at`).
3. Write the table, tick or amend 0198 and 1464, and run the gates.

## Acceptance criteria

- [ ] The Completion notes hold the 10-run table and the means against
      the "before" ones.
- [ ] The mean is under 86 job-minutes net of sonar, or the notes say
      why not and name the ticket (an open one, or one filed) for what is
      left.
- [ ] The notes say, from the `deps-cache` minutes and the test build
      times, whether 1465 did its job.
- [ ] `tickets/done/0198`'s line 73 box and `tickets/done/1464`'s
      line 72 box are ticked or amended.
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None: a measurement.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
