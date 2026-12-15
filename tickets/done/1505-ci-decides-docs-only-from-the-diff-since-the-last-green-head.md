---
id: "1505"
title: CI decides docs-only from the diff since the last green head
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 1505 — CI decides docs-only from the diff since the last green head

## Context

`.github/workflows/changes.yml` decides whether a run is "code" (every
job) or "docs" (the `docs` job and the crates that read a touched
Markdown file, ADR-0098). On a pull request it diffs the whole PR:
`pull_request) base=HEAD^1; head=HEAD ;;` (line 91), the merge commit
against the base tip. So a PR with any code is "code" on every push,
even a push that only adds a ticket's Completion notes or moves the
ticket to `done/`. `ci.yml`, `codeql.yml` and `mutants.yml` all call it.

The retro of PRs #958–#1026
([`docs/research/retro-2026-12-14-prs-958-1026.md`](../../docs/research/retro-2026-12-14-prs-958-1026.md),
§3 and §6, *Docs-only CI from the diff since the last green head*)
counted 15 heads in that window that changed only bookkeeping on top of
an earlier head, and each ran the full code set: 78–101 job-minutes where
sampled (12be5a98, 858b7af7, df0513f2, b1a0601c), about 15–20 job-hours
in all (an upper bound). Spot checks: #966's df0513f2 (one ticket file)
ran Playtest, Security, Mutants and Demo; #1016's fa6add36 (2 lines in, 2
out) ran full CI; #1004's fd0972b3 (one line) ran full CI and was then
cancelled. The skeptic's corrections:

- `work-ticket` already archives the ticket before the push, so many of
  these pushes departed from the skill; the process side is in 1507 (its
  part c: CI-only facts go in the PR body, not a commit).
- 3 of the 15 were pin pushes, which 1255 covers (a pin PR pushes once).

Even with the skill followed, a review fix to a ticket or a doc after a
green run still reruns everything. This ticket makes CI judge such a
push by what it changed.

Sibling tickets of the retro's *CI cost* bucket: 1506 (the pre-push
hook refuses a clashing number), 1500 (apt sources, in PR #1027), and
the amended 0176, 0185, 1207, 0175, 0134 and 1473.

## Nick input

None.

## Scope

**In:**
- In `changes.yml`'s classify step, on a `pull_request` event of type
  `synchronize`: when the previous head (`github.event.before`) has a
  green `ci-result` check, diff `before..after` (the PR's own heads, not
  the merge commit) and classify those paths with the existing `case`
  rules. If that diff is docs-only, the run is docs (`code=false`, and
  `workflows` and `doc_crates` from that diff).
- Every other case stays as today (whole-PR diff): no `before`, a
  `before` that can't be fetched (force-push), a `before` without a green
  `ci-result`, or any other event.
- The base moving under the PR: if the merge commit's base tip differs
  from the one the green run tested, and code paths changed on `main`
  between them, fall back to the whole-PR diff. (A docs-only `main`
  change in between doesn't force it.) The session picks how to read
  the green run's base (its merge commit's first parent, or the run's
  `pull_request.base.sha`) and says so in a comment.
- The required checks (`ci-result`, `codeql-result`, `mutants (diff)`;
  ADR-0014) still report on the new head, as they do for any docs run
  today.
- `cargo xtask gates` runs this same classify script locally
  (`crates/xtask/src/gates.rs`, `classifier`) with its own env: the new
  branch must leave the local run as it is (it never sees a
  `synchronize` event). The script's tests (`crates/xtask/src/gates/tests.rs`)
  get cases for each branch above.

**Out (do not do):**
- Pin PRs pushing twice: 1255.
- How a change to the pins alone is judged (1464, and 1482 for a pin that
  changes only the GDD). Either order with 1482: both edit the classify
  step; whichever lands second rebases onto the other.
- The `push` event on `main` (it already diffs `before..after`).
- Any change to which paths count as docs.

## Implementation steps

1. Read `changes.yml`, how `gates.rs` extracts and runs its classify
   step, the script's tests in `gates/tests.rs`, and
   `scripts/ci-result.sh` for how a check's verdict is read on a head.
2. Add the `synchronize` branch: fetch `before`; ask the checks API
   (`gh api repos/$REPO/commits/$BEFORE/check-runs`, the job already has
   `GH_TOKEN`; it may need `checks: read`) whether `ci-result` concluded
   `success` there; check the base as Scope says; then diff `before..after`.
   Print which diff it used and why, as the step does today.
3. Pass `github.event.action`, `github.event.before` (on `pull_request`
   it is the previous head) and the repository into the step's env.
4. Tests for: docs-only push on a green head (docs), code push on a
   green head (code), docs-only push on a red or missing `ci-result`
   (whole-PR diff), force-push (whole-PR diff), base moved with code on
   `main` (whole-PR diff).
5. After the merge, the first PR that pushes only its ticket move on a
   green head shows the docs job set; a comment on this PR names it.

Expected size: about 60 lines of shell in `changes.yml` and 150 of tests.

## Acceptance criteria

- [x] A `synchronize` push that changes only docs paths on top of a head
      whose `ci-result` passed runs only the docs jobs, and `ci-result`,
      `codeql-result` and `mutants (diff)` still report on it (an xtask
      test of the classify step, plus the first real case named in a PR
      comment after the merge).
- [x] Each fallback in Scope runs the whole-PR classification, with a
      test each.
- [x] The step's log says which diff it classified and why.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass. (Locally fmt through machete
      passed; clippy and the rest couldn't build here, see the notes: CI's
      run is the check.)

## Tests required

- Unit: the classify script's tests in `gates/tests.rs` (step 4).
- Property: none.
- Snapshot / integration: the first real docs-only push after the merge.

## Completion notes

- `changes.yml`'s classify step has a `synchronize` branch (ADR-0143,
  new): when the previous head's newest green `ci-result` ran in a run
  whose every job passed or was skipped, and that run recorded the base it
  tested, and the new head descends from the old one (compare API
  `ahead`), and no code changed on `main` between that base and the base
  now, `before..after` is classified; docs-only makes the run docs.
  Anything else classifies the whole PR as before, and the log says which
  diff it used and why (`Classifying <base>..<head>: …`, and a `Not
  judging the push alone: …` line for each fallback).
- **Deviation, the green run's base.** The ticket offered the green
  run's merge commit's first parent or its `pull_request.base.sha`.
  Neither can be read: a check run's `pull_requests[].base.sha` is the
  PR's base now (every open PR's showed the same old base on 2026-12-14),
  and the merge commit is gone after the next push. So each non-draft
  pull-request run prints `::notice title=Tested base::<HEAD^1>` on its
  `detect` job, and the next push reads it from the annotations. A
  draft's run records none, since it skips the heavy jobs.
- **Added beyond Scope, for safety:** `ci-result` also passes a run that
  a newer push cancelled (`scripts/ci-result.sh`), so a green `ci-result`
  alone doesn't prove the code was tested. Every job of its run must have
  passed or been skipped.
- The step's path loop is now a function, `classify`, run on the chosen
  diff (and quietly on the two checks). `cargo xtask gates` still parses
  its `case` arms the same way.
- `checks: read` added to `changes.yml` and to the `changes` job of each
  caller (`ci.yml`, `codeql.yml`, `mutants.yml`, `security.yml`).
- Tests: `gates::tests::since_green` runs the step on a scratch
  repository with `gh` stubbed: docs push (docs, `doc_crates` from the
  push), the draft notice, code push, `opened`, no previous head, no
  `ci-result`, a cancelled job, no recorded base, force-push, `main` moved
  by code (whole PR) and by docs (the push alone). It runs the script from
  a file: Windows' command line broke the stub's quotes under `bash -c`.
- After the merge, the first real case (the first PR whose last push only
  moves its ticket on a green head) gets a PR comment naming it
  (Implementation step 5, the acceptance criterion's second half).
- Size: the ticket estimated 60 lines of shell. The step grew by about
  110 lines, with its comments; no production Rust (`code-lines` 0).
- Local gates: fmt, typos, the ticket lint, mentions, the skill loaders,
  the tickets' checks, deny and machete passed, and xtask's gate tests
  (31, the new one included) passed on their own. Clippy and the rest
  couldn't build: the machine was out of commit memory (Windows
  `0xc000012d`, 1.9 of 73 GB free, held by other sessions' cargo), so
  rustc failed to load `std`. CI runs them on the PR.
- GDD: no system change (CI tooling).
- Nothing for the playtest: CI tooling, no gameplay.
