# ADR-0143: A push on a green head is classified by its own diff

- **Status:** Accepted
- **Date:** 2026-12-14
- **Related tickets:** 1505

## Context

`changes.yml` decides whether a run is code (every job) or docs (the
`docs` job and the crates that read a touched Markdown file; ADR-0014,
ADR-0098). On a pull request it diffs the merge commit against the base
tip: the whole pull request. A pull request with any code is code on
every push, even a push that only fills in its ticket's Completion notes
or moves the ticket to `done/`. The retro of PRs #958–#1026 counted 15
such heads, each running the full code set (78–101 job-minutes where
sampled).

To judge a push by what it changed, the run needs to know what the
previous head's green run tested: the code (its head) and the base it
merged with. GitHub's API gives the head, but not the base:

- A check run's `pull_requests[].base.sha` is the pull request's base
  *now*: on 2026-12-14 every open PR's check runs showed the same base,
  older than `main`'s tip and unrelated to when they ran.
- The run's merge commit (`refs/pull/N/merge` at the time) is replaced on
  the next push and can't be fetched later.

## Decision

1. **Every non-draft pull-request run records the base it tested**: its
   `detect` job prints `::notice title=Tested base::<HEAD^1>`, an
   annotation on its check run. A draft's run skips the heavy jobs, so it
   records none.
2. **On `synchronize`, the push alone is classified when it is docs-only
   on top of a green head.** The previous head (`github.event.before`)
   must have a green `ci-result` (the newest, if several) whose run has
   every job passed or skipped (ci-result also passes a run a newer push
   cancelled) and a recorded tested base; the new head must descend from
   it (compare API `ahead`: no force-push); and no path the classifier
   counts as code may have changed on `main` between the tested base and
   the base now. Then `before..after` is classified with the same `case`
   rules; docs-only makes the run docs, with `workflows` and `doc_crates`
   from that diff.
3. **Anything else classifies the whole pull request, as before**: any
   other event or action, no previous head, a missing or red check, no
   recorded base, a commit that can't be fetched, code on `main` since the
   tested base, or a push that changes code.
4. A docs run on top of a green head records its base too, so a chain of
   docs pushes keeps judging each push alone: each run's base check
   covers `main` since the one before.
5. The callers' `changes` jobs and `changes.yml` get `checks: read`.

## Consequences

- A ticket move, Completion notes or a review fix to a doc after a green
  run runs the docs jobs only; `ci-result`, `codeql-result` and
  `mutants (diff)` still report on the new head, as for any docs run.
- Each pull-request run shows one more notice in its summary (one per
  workflow that calls `changes.yml`).
- Every fallback costs what CI cost before this ADR: nothing is skipped
  that the whole-PR diff would run, except on a docs-only push on top of
  code that already passed at a base whose code `main` hasn't changed.
- The check uses four `gh api` calls; a failure in any one falls back.
- `xtask`'s `gates::tests::since_green` runs the step with a stubbed `gh`
  on a scratch repository, one case per branch. `cargo xtask gates` parses
  the step's `case` arms as before and never takes the new branch.

## Alternatives considered

- **Read the green run's base from `pull_requests[].base.sha`**: not the
  base the run tested (above).
- **Take the merge base of the previous head and `main`**: always safe,
  but older than the tested base, so any code merged to `main` while the
  pull request was open would fall back, and `main` moves many times a day.
- **Read the merge commit from the green run's checkout log**: needs
  `actions: read` and parses a third-party action's log text.
