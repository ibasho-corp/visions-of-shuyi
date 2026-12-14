---
id: "1473"
title: CI's job-minutes are re-measured after the dependency cache fix
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["1465"]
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

2026-12-14: Amended by the 2026-12-14 retro (docs/research/retro-2026-12-14-prs-958-1026.md): ready since 1465 merged (12-04) and still unworked, with its payoff unproven; work it next among the CI-cost tickets. Two post-merge criteria other PRs left unticked were checked in production by the retro, and belong in this measurement's notes: #995 (1464) made a `[pin] Land` fold's CI docs-only, and 2 of the 3 folds since were (c99959d7, 49b620c0; 1fa349ce ran full CI, 88.1 job-minutes). Only 49b620c0 came under 1464's 10 job-minutes (7.1): c99959d7 took 14.9, because the four `deps-cache` legs ran on a docs-only push (Windows 7.1 of it). #992 (1466) "base moved" was confirmed, per the retro, by a run that tested 0 of 133 mutants.

## Nick input

None.

## Scope

**In:**
- Measure 10 full `main` runs that started after 1465's merge, all jobs.
  Skip the first: every rust-cache key changes once, when 1465 lands.
  Count them the way 1465's Context did: the sum of all jobs'
  minutes, net of sonar.
- In the Completion notes, a table of the 10 runs (run id, total, net of
  sonar, deps-cache, Windows, macOS and Ubuntu test legs) and the means
  beside the "before" ones.
- In `tickets/done/0198`, tick the line 73 box or amend it with the
  measured numbers and a pointer here.
- The three `[pin] Land` folds above, in the same table, and whether
  `deps-cache` should run on a docs-only push at all (if not, file it
  with `write-ticket`; this ticket changes no workflow). Tick or amend
  `tickets/done/1464`'s line 72 box with those numbers.
- Check that `deps-cache` now restores on a miss: on a run whose
  `Cargo.lock` changed, its log shows `Restored from cache key … full
  match: false`, and the job takes minutes, not half an hour.

**Out (do not do):**
- Changing the workflows again. If the mean is still above 86, name what
  is left in the notes and file a ticket (`write-ticket`) for it.

## Implementation steps

1. List the runs: `gh run list --workflow ci.yml --branch main --event push
   --json databaseId,createdAt,conclusion -L 40`. Keep full runs, the ones
   where `deps-cache` and the three `test` legs ran.
2. For each run, sum each job's minutes from `gh api
   repos/ibasho-corp/visions-of-shuyi/actions/runs/<id>/jobs --paginate`
   (`completed_at - started_at`).
3. Write the table, tick or amend 0198, and run the gates.

## Acceptance criteria

- [ ] The Completion notes hold the 10-run table and the means against
      the "before" ones.
- [ ] The mean is under 86 job-minutes net of sonar, or the notes say
      why not and name the ticket filed for what is left.
- [ ] `tickets/done/0198`'s line 73 box and `tickets/done/1464`'s
      line 72 box are ticked or amended.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None: a measurement.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
