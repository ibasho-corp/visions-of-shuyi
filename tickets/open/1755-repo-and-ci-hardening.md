---
id: "1755"
title: "Repository hardening: scanning settings, CI's public output, the SDK download"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: setup
completed:
---

# 1755 — Repository hardening: scanning settings, CI's public output, the SDK download

## Context

Found by the full audit of 2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md)).
Three small gaps between what the ADRs promise and what is set up:

- **Settings.** [ADR-0014](../../docs/adr/0014-ci-gates-skip-docs-only-prs.md)'s
  table lists secret scanning and push protection as always on (ticket 0103).
  They are repository settings, so no file keeps them on and nothing
  notices a change. The repository also has no `SECURITY.md`.
- **CI's output.** A public repository's logs and artifacts are public.
  `assert_private_snapshot!` (`crates/ui/tests/it/main.rs`) compares screens
  drawn from the private content, and insta's default on a failure is to
  print the difference. `mutants.yml` keeps `mutants.out`'s logs out of its
  cache because they can quote the content, but its `pr` and `weekly` jobs
  upload the folder whole, with no `retention-days`.
  [ADR-0117](../../docs/adr/0117-the-games-content-from-the-private-repository-in-every-build-that-has-it.md)
  §4 accepts that a failing log quotes *a line*; this ticket keeps it to that.
- **The Playdate SDK.** `ci.yml`'s `playdate` job unpacks the download with
  only its version pinned. The other downloaded tools check a SHA-256
  (`.github/actions/binaryen`).

This file and the pull request are public: describe the hardening only.
Whatever a scan finds goes to Nick in chat, never into a ticket, a PR, a
commit or a log.

## Nick input

**Setup**, a few minutes. The code part doesn't wait for him: open the PR,
then ask.

1. On `https://github.com/ibasho-corp/visions-of-shuyi`, *Settings* →
   *Advanced Security*, turn on **Secret Protection**, **Push protection**,
   **Dependabot alerts** and **Private vulnerability reporting**. All are
   free for a public repository. Or he says yes, and the session makes the
   `gh api` calls after showing them to him.
2. A yes or no to deleting the old `mutants-pr-*` and `mutants-weekly-*`
   artifacts. It can't be undone; nothing in the game reads them.

## Scope

**In:**
- `INSTA_OUTPUT: minimal` in every workflow that runs tests with the private
  files; the mutation artifacts cut to names; a guard for both.
- The SDK's SHA-256.
- `SECURITY.md`, a local settings check that only warns, ADR-0117 §4 and
  ADR-0014 (0008 is superseded: leave it).

**Out (do not do):**
- A CI gate on the settings: CI's read-only token may not see them.
- Splitting the workflows' tokens by environment (0901).
- The CRA's support period and declaration (0938). Either order: if 0938 is
  done, `SECURITY.md` names the contact Nick chose there; if not, it names
  GitHub's private vulnerability reporting, 0938's default.
- Hiding a plain `assert_eq!` that quotes a line (ADR-0117 §4 accepts it).
- `release.yml`'s rustup installer, which has no fixed version to pin.

**Other open tickets on these files, either order:**
- **1400** moves the upload rule to the engine's `shuyi check-leaks`. Done
  first: change its `uploads` list in `shuyi.ron`, and put the
  `INSTA_OUTPUT` and retention checks where the kept workflow checks live.
  Not done: update 1400's `uploads` list, and say in it that these two
  checks stay in the game.
- **1425** replaces `mutants.yml` with a call to the engine's workflow. Not
  done: add a line to it that the call must keep `INSTA_OUTPUT: minimal`
  and upload no logs. Done: the change is the engine's; stop and ask (an
  engine change needs Nick's OK first).
- **1606**'s step 1 counts failing tests from the logs in a finished run's
  artifact. If it is still open, make that count **before** the upload is
  cut and the old artifacts go, and write only the number into 1606.

## Implementation steps

Expected size: about 120 lines, half of them tests and docs.

1. **Snapshots.** Add `INSTA_OUTPUT: minimal` to the workflow-level `env:`
   of `ci.yml`, `mutants.yml` and `proptest-explore.yml`. Check
   `playtest-itch.yml` too: it runs `cargo test -p trpg-content … --test it
   private_assets::` with the content, so set it there as well (it costs
   nothing if that module has no snapshot). With insta 1.49 the test still
   fails and names itself, but prints no snapshot text. The comment beside
   it says so, and that the difference is seen by running the test locally.
2. **Mutation artifacts** (`mutants.yml`). In `pr`, delete the step *Upload
   mutants.out*: *Upload the outcome lists* already keeps the names for 7
   days. In `weekly`, replace the upload by the same two steps (copy
   `caught`, `missed`, `unviable`, `timeout`, then upload with
   `retention-days: 7`), plus `outcomes.json` if a look at one shows only
   names, times and exit states.
3. **The guard** (`crates/xtask/src/workflow_guard.rs`, `check`, and its
   test in `main.rs`). In a job that checks out the private files: refuse an
   upload whose path is `mutants.out` or its `log` folder, and refuse any
   upload with no `retention-days`. The only other upload the second rule
   finds should be `release.yml`'s `package`: write today's default there,
   `retention-days: 90`. Add a check that a workflow with such a job that
   runs `cargo test`, `cargo nextest`, `cargo llvm-cov` or `cargo mutants`
   sets `INSTA_OUTPUT: minimal`.
4. **The SDK** (`ci.yml`, job `playdate`). Add `PLAYDATE_SDK_SHA256` beside
   `PLAYDATE_SDK_VERSION`. Download to a file with `--proto '=https'
   --tlsv1.2 --retry 40 --retry-delay 10 --retry-all-errors` (a runner's
   network blip of a few minutes then doesn't fail it), check it with `sha256sum --check --strict`, then unpack, as
   the binaryen action does. Put the checksum in the cache key. The comment
   says how to get a new one: Panic's own if it publishes it, else the same
   from two downloads on two networks.
5. **`SECURITY.md`** at the root, under 20 lines: report privately through
   GitHub's *Report a vulnerability*, not in an issue; only the newest
   release gets fixes.
6. **The settings check.** `cargo xtask repo-settings` reads
   `repos/ibasho-corp/visions-of-shuyi` (`security_and_analysis`),
   `…/private-vulnerability-reporting` and `…/vulnerability-alerts` through
   `gh`, prints one `warning:` line per setting that is off or can't be
   read, and always exits 0. Judge the answers in a pure function, so tests
   need no network. Call it at the end of a `cargo xtask gates --full` run,
   outside the `Gate` table (each row there mirrors a CI job, or guards the
   push), so it never changes the run's result. Name it in the `run-gates`
   skill.
7. **ADRs.** Amend ADR-0117 §4 (its status line too) with the rules of steps
   1–3. ADR-0014's *Secret scanning* row says which settings, that `repo-settings` checks
   them, and which are off on purpose, if Nick leaves one off.
8. **With Nick's yes:** turn the settings on, read the secret-scanning
   alerts over the whole history, and tell him in chat what to replace.
   Delete the old artifacts. The PR says only "done".

## Acceptance criteria

- [ ] On a draft PR, a temporary snapshot test whose stored text **and** value
      are both made up (never a real private snapshot: if the setting failed,
      its text would be public) gives a red test whose log names the test and
      shows neither text. The commit is then dropped.
- [ ] A finished `mutants (diff)` run has no `mutants-pr-*` artifact, and its
      summary still lists the missed mutants.
- [ ] The guard's tests fail on a planted whole upload of `mutants.out`, on
      an upload without `retention-days`, and on a missing `INSTA_OUTPUT`.
- [ ] A wrong `PLAYDATE_SDK_SHA256` fails the step before anything is
      unpacked (tried once on the draft PR).
- [ ] `cargo xtask repo-settings` prints no warning once Nick's setup is
      done, or the PR names what he left off.
- [ ] `SECURITY.md` exists; ADR-0117 and ADR-0014 are amended; 1400, 1425 and
      1606 say what this ticket changed for them.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the guard's three new checks, each with a passing and a failing
  workflow text; the settings check on answers that are all on, one off, and
  missing the field.
- Integration: the draft PR's runs above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
