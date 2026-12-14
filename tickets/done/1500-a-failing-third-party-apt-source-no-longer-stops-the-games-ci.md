---
id: "1500"
title: "A failing third-party apt source no longer stops the game's CI: every apt-get update lets the install run, with a warning"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 1500 — A failing third-party apt source no longer stops the game's CI: every apt-get update lets the install run, with a warning

## Context

Found by the engine pin move of 2026-12-13 (`670e4f93` → `c9b95f1a`, issue #1012), reading engine PR #930 (engine ticket 3952).

GitHub's `ubuntu-latest` image can carry a packages.microsoft.com apt
source that answers 403, so `apt-get update` exits 100 even after it
refreshed every Ubuntu list, and a step that writes `apt-get update &&
apt-get install` (or runs it under `set -e`) fails before building. The
engine made every update tolerant; its PR body flags that the game's
own workflows have the same problem. They have about 19 such sites:
`.github/workflows/ci.yml` (8), `mutants.yml` (5), `playtest.yml`,
`private-land.yml`, `proptest-explore.yml`, `long-run.yml` and
`release.yml` (inside the Steam sniper SDK container) (`grep -rn
'apt-get update' .github/`). The game's CI on `main` is green, so the
image hasn't hit it yet.

## Nick input

None.

## Scope

**In:**
- Write each as `sudo apt-get update || echo "::warning::apt-get update
  failed for some source; installing from the lists it refreshed"`, with
  the install on its own line, so the step's status is the install's.
- A guard like the engine's `an_apt_update_is_followed_by_or_alone`: an
  xtask test that scans `.github/` and `scripts/` and fails an `apt-get
  update` with no `||` after it, naming the file and line.

**Out (do not do):**
- Other changes to the workflows.

## Implementation steps

1. Find every site (`grep -rn 'apt-get update' .github scripts`).
2. Rewrite each; run zizmor on the changed workflows.
3. Add the guard; expected about 120 lines (workflows 40, guard 50,
   tests 30).

## Acceptance criteria

- [x] No `apt-get update` in `.github/` or `scripts/` without `||`.
- [x] The guard fails on a fixture with one, naming its line.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the guard on a passing and a failing fixture.

## Completion notes

- All 18 `apt-get update` sites (ci.yml 8, mutants.yml 5, playtest.yml,
  private-land.yml, proptest-explore.yml, long-run.yml, release.yml's
  sniper container) now read `apt-get update || echo "::warning::..."`
  with the install on its own line; a one-line `run:` became a `run: |`
  block. `scripts/` had none.
- Guard: `ci_rules::apt_updates_without_fallback` names the file and line
  of an update with no `||` after it (an `&&` or `;` before the `||`
  doesn't count); `every_apt_update_in_ci_lets_the_install_run` scans every
  file under `.github/` and `scripts/`, and
  `an_apt_update_is_followed_by_or_alone` checks it on a passing and a
  failing fixture.
- zizmor on the seven changed workflows: the same findings before and
  after (47 pre-existing `self-repository` helps).
- Deviation: the ticket counted about 19 sites; there were 18.
- GDD: no system change (CI tooling).
- Follow-ups: none.

### For the Act 1 playtest (1064)

Nothing for the playtest: CI tooling only.
