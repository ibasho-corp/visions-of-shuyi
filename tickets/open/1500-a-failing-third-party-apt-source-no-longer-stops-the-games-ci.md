---
id: "1500"
title: "A failing third-party apt source no longer stops the game's CI: every apt-get update lets the install run, with a warning"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] No `apt-get update` in `.github/` or `scripts/` without `||`.
- [ ] The guard fails on a fixture with one, naming its line.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the guard on a passing and a failing fixture.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
