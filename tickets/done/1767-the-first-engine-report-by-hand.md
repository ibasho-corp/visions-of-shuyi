---
id: "1767"
title: Report on an unreleased engine commit by hand, and see the engine's release check read it
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: ["1766"]
nick_input: none
completed: 2026-12-25
---

# 1767 — Report on an unreleased engine commit by hand, and see the engine's release check read it

## Context

The game builds on Shuyi Engine's releases since 1766
([ADR-0148](../../docs/adr/0148-the-game-builds-on-the-engines-releases-and-on-a-commit-only-between-two.md)),
and the engine refuses to release a commit the game hasn't reported green
(`cargo xtask game-green`, engine#3551). `.github/workflows/engine-report.yml`
gives that report. 1766 ran all of it but its last job from a branch: GitHub
starts a workflow by hand only when `main` has its file, and the
`engine-status` environment, which holds the token, lets only `main` in. So
the first status it sets can only be seen after 1766 merged.

Do this before the engine's next release: without it that release is
refused.

## Nick input

None.

## Scope

**In:**
- One run of `engine-report.yml` from `main` on a commit of the engine's
  `main` that no release has, and the engine's check reading its answer.
- A fix here when the run or the status fails for a reason that is the
  workflow's.

**Out (do not do):**
- Moving the game's pin. If the report is red because the engine broke the
  game, that is the answer: the `engine-pin` issue (or the
  `engine-pin` skill) does the move.
- A change in the engine's repository, or releasing it.

## Implementation steps

1. Take the engine's newest commit, and check that it isn't the last
   release's (`gh api repos/ibasho-corp/shuyi-engine/compare/v0.1.0...main
   --jq .status` says `ahead`; use the newest release's tag).
2. `gh workflow run engine-report.yml -f commit=<its 40 hex digits>`, then
   read the run once it ends (about as long as a CI run on `main`).
3. Read the status: `gh api
   repos/ibasho-corp/shuyi-engine/commits/<commit>/statuses`. Its context is
   `visions-of-shuyi`, its state what the run's `ci` job said, its
   `target_url` the run.
4. In a clone of the engine, `cargo xtask game-green <commit>`: it prints
   the game's report for that commit.
5. Check that the run saved no Actions cache (`gh cache list --ref
   refs/heads/main --sort created_at --limit 10`: none made by it).

## Acceptance criteria

- [x] The run set `visions-of-shuyi` on the unreleased commit, green or
      red as its `ci` job was (links in the PR).
- [x] `game-green` on that commit names the report and its state (its
      output in the PR).
- [x] The run saved no cache for `main`.
- [x] Changes no game system (no GDD part to update).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None new, unless the workflow or `scripts/engine-status.sh` changes: then
  a case in `crates/xtask/src/engine.rs`'s tests of the script.

## Completion notes

The report works from `main`, and nothing in the workflow or the script had
to change.

- **The run** (linked in the PR): by hand from `main` (`11ea22151b72`) on
  the engine's `9cf83846`, two commits past `v0.1.0`. Every job that ran
  passed, in 24 minutes, and the ones that build the engine built that
  commit. Its `report` job set `visions-of-shuyi: success` there, linked to
  the run.
- **`game-green 9cf83846`** answered "it hasn't reported on this commit"
  (exit 1) before the run and "green at 9cf83846" (exit 0) after it.
- **No cache saved:** every Rust cache step ran with `save-if: false`, and
  the caches that appeared on `main` meanwhile came from the CI run of the
  merge itself. The `playdate` job's two caches (the SDK, the ARM compiler)
  aren't gated on it. They were there, so nothing was saved; if they were
  missing, a report would save them, and as they hold nothing of the engine
  that is right.
- **One commit per report:** the answer holds for `9cf83846` alone. A release
  of a later commit needs the workflow run on that commit.
- The merge of 1766 also reported on `v0.1.0`'s own commit through `ci.yml`,
  finding it by the release's tag for the first time.

GDD: no system change.
