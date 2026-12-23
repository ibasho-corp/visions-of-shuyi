---
id: "0175"
title: A PR that changes a dispatch-only workflow runs it as a dry run
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0175 — A PR that changes a dispatch-only workflow runs it as a dry run

## Context

Three workflows never run on a pull request: `story-kit.yml` (by hand and
nightly), `playtest-itch.yml` (push to `main` and by hand) and
`release.yml` (a `v*.*.*` tag and by hand). A change to one is merged
without ever running. In the week of the retro
([report, T13](../../docs/research/retro-2026-11-17-prs-616-735.md)),
#694 added story-kit's web leg with no run on its branch, the nightly
failed, and #699 found a second shipped bug in it: `sed | head -1` under
`set -euo pipefail` (`head` closes the pipe, `sed` gets SIGPIPE, the step
fails). `story-kit.yml` still has three pipes of that shape: one `sed … |
head -1` in `plan`, and two `find … | head -1` in "The program holds no
script line". Pages was red on 20 pushes in a row for the same reason; it is
gone now (ADR-0127).

`demo.yml` already shows the pattern: a path-filtered `pull_request`
trigger that builds and checks, and uploads nothing. A second `[[bin]]`
in `trpg-app` is already caught by #690's xtask test
(`every_export_without_a_bin_can_pick_its_program`), so the export
targets are not part of this ticket.

All three are on `ci_rules::LIGHT` (`crates/xtask/src/ci_rules.rs`, 0174):
`changes.yml` counts a change to one as docs, so it doesn't start the whole
CI. `ci_rules::light_problems` therefore fails when such a workflow's
`pull_request` trigger names any path but its own file or another light one.
So each new trigger below names only the workflow's own file. What that gives
up: a change to a shared action or script (`.github/actions/private-assets`,
`binaryen`, `butler`, `scripts/check-release-package.sh`) still starts none
of these three. A PR that needs that too takes the workflow off `LIGHT` and
off `changes.yml`'s `workflow, tested by xtask` line, in the same PR; this
ticket doesn't.

The 2026-12-14 retro
([report](../../docs/research/retro-2026-12-14-prs-958-1026.md)) added one
more case: #996 made `private-land.yml` push straight to the private
repository's `main`, which takes pull requests only, and nothing had tried
it. This PR's own runs can't try that workflow (its token's environment is
`main`'s alone), so its check is a ticket of its own (see **Out**).

Amended 2026-12-22 (full audit): the trigger paths, the list of workflows
and the private-land check
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- `story-kit.yml`, `playtest-itch.yml` and `release.yml` run on a
  `pull_request` that changes them: they build and check, and push,
  upload or attest nothing.
- The three `| head -1` pipes of `story-kit.yml`.
- An xtask test: every workflow runs on a PR that changes it, or is on an
  allowlist with a reason.

**Out (do not do):**
- **The check of `private-land.yml`'s writes.** The session that works this
  ticket files it as its own (`write-ticket`): before a step writes to the
  private repository's `main`, read that branch's rules (`gh api
  repos/<assets>/rules/branches/main`) or run `git push --dry-run`, and fail
  with a clear message if the write would be refused. Key it on the remote,
  so the public fold, which the token may push, is left alone. A by-hand run
  shows it.
- Exporting every target and edition on PRs (#690's test covers the bin
  case; the retro dropped the rest).
- Running `private_assets::` on PRs that change the art or the content
  (1741, a `ci.yml` job of its own). Here `playtest-itch.yml`'s PR trigger is its
  own files only.
- Linting `$?` and `PIPESTATUS` in run blocks, and checking for a dispatch
  run on a PR's head SHA (dropped by the retro's verifier).
- The `rust-cache` steps' cache settings (0171): keep them as they are.
- The itch.io push in `release.yml` (0901). Either order: 0901's push
  steps key on `dry_run == 'false'`, so a PR run pushes nothing.
- The web preview's itch.io push in `story-kit.yml`: 0775 moves it to
  `demo.yml`'s by-hand run. Either order: today its push already runs only
  by hand (0778); if 0775 is done, those steps are gone.

## Implementation steps

1. **The pipes.** In `story-kit.yml`, replace each of the three `| head -1`
   (`built=`, `program=` and `pack=`) with `| awk 'NR == 1'`, as the script
   line's `sed` does (0769), with the same short comment once.
2. **story-kit.yml.**
   - `on:` gets `pull_request: paths:` with
     `.github/workflows/story-kit.yml` alone, and a comment that says why
     (`light_problems`, 0174).
   - `plan`: on `pull_request`, skip the mirror query (no
     `STORY_MIRROR_TOKEN` is needed), print `build=true` and the previews
     without macOS. On a fork's PR (`github.event.pull_request.head.repo.fork`)
     print `build=false` with a notice: the content key isn't there.
   - `build`: skip "Upload to the release kit" on `pull_request`.
   - `preview`: skip "Zip and upload to the release kit" on
     `pull_request`. The butler and itch steps already run only by hand.
     "The program holds no script line" still runs.
   - `publish`: `if: github.event_name != 'pull_request'`.
   - `concurrency`: PR runs get their own group per ref and
     cancel in progress; the nightly and by-hand runs keep `story-kit`
     with `cancel-in-progress: false` (they write to the mirror).
   - Update the header comment: what a PR run does.
3. **playtest-itch.yml.** `on:` gets `pull_request: paths:` for its own
   file alone. The job is skipped on a fork's PR (job-level `if`). "Can it
   publish?" prints `ready=false` on `pull_request`, so the content test and
   the web build run and nothing is pushed. Concurrency is already per ref.
   Update the header comment.
4. **release.yml.** `on:` gets `pull_request: paths:` for its own file
   alone. In `check-version` a dry run is any event but `push`:
   `if [ "$EVENT_NAME" != push ]`. The rest already keys on `dry_run`: the
   debug-file upload and `attest` are skipped, and `private-assets` is not `required`, so a fork builds with
   the public files. Add one line to `docs/releasing.md`, "A dry run": a
   PR that changes the workflow runs one; a change to its scripts alone is
   tried by hand.
5. **The test.** In `crates/xtask/src/ci_rules.rs`, beside
   `light_problems`, add a function that takes the workflows as (path, text)
   and names each one no pull request that changes it would run, built on
   the file's `pull_request_trigger` and `trigger_paths`:
   - with a `pull_request:` that has `paths:`, the list must name the file
     itself; with no `paths:`, it passes;
   - otherwise the file must be in a
     `const NOT_ON_PRS: &[(&str, &str)]` of (file, reason).

   Fill the list with today's files that have no such trigger, one honest
   reason each: `changes.yml` (`ci.yml` and others call it),
   `engine-watch.yml`, `long-run.yml` (too long for a PR),
   `private-land.yml` (its token is for `main` alone),
   `proptest-explore.yml` (random seeds, on `main`), `scorecard.yml`,
   `sonar-triage.yml` and `story-mirror.yml`. If one has no honest reason,
   file a ticket for its dry run and name it in the reason. An entry whose
   file is gone, or now has the trigger, fails too. Whichever of this ticket,
   0176 (`main-health.yml`) and 0190 (`sonar-triage.yml` goes) lands later
   updates the list.
   The test over the real files,
   `every_workflow_runs_on_the_prs_that_change_it`, sits beside the one that
   calls `light_problems`. A second test gives the function two made-up
   workflows (one by hand only, one whose `paths:` leaves itself out) and
   expects both to be named.
6. **Run them.** This ticket's PR changes all three files, so each runs.
   Check in each run's log that every upload, push and attest step is
   skipped.

Expected size: about 60 lines of workflow, 90 of check and tests, 5 of docs.

## Acceptance criteria

- [ ] `story-kit.yml` has no `| head -1` in a command.
- [ ] The PR's checks show Story kit, Playtest page and Release runs on
      the `pull_request` event, all green; the Completion notes link them.
- [ ] In those runs no step that uploads to the mirror, pushes to itch.io,
      uploads a debug file or attests ran (named in the notes).
- [ ] `cargo test -p xtask every_workflow_runs_on_the_prs_that_change_it`
      passes, and fails when `pull_request:` is taken off `story-kit.yml`
      (tried, said in the notes).
- [ ] `light_workflows_are_called_by_no_pull_request_workflow` passes
      unchanged, and `ci_rules::LIGHT` still lists the three.
- [ ] The ticket for `private-land.yml`'s write check is filed and named in
      the notes.
- [ ] `zizmor` (`security.yml`) passes on the changed workflows.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the workflow test and its made-up workflows (step 5).
- Property: none.
- Snapshot / integration: the three dry runs on the PR (step 6).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
