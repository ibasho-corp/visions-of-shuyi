---
id: "1499"
title: One apt-install step with retries for the macroquad libraries
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1499 — One apt-install step with retries for the macroquad libraries

## Context

Filed by the retro of PRs #958–#1026
([`docs/research/retro-2026-12-14-prs-958-1026.md`](../../docs/research/retro-2026-12-14-prs-958-1026.md),
§3 and §6, *apt retry*), bucket *CI cost*. Its siblings there are 1497
(CI decides docs-only from the diff since the last green head), 1498 (the
pre-push hook refuses a clashing ticket or ADR number) and the amended
0176, 0185, 1207, 0175, 0134 and 1473.

On #1011, the Playtest run 48932019932 failed at "Install macroquad
system libraries" twice and passed on attempt 3, and Mutants run
48929198867 lost shard 2 in the same step: about 40 minutes of wall time
for a flaky package mirror. The step is a bare
`sudo apt-get update && sudo apt-get install -y …` copied 16 times in 7
workflows, with no retry and no timeout:

| Workflow | Lines |
| --- | --- |
| `ci.yml` | 85, 142, 224, 288, 511, 777 (with `valgrind`) |
| `mutants.yml` | 189, 235, 275, 492, 530 |
| `playtest.yml` | 271 |
| `proptest-explore.yml` | 61 |
| `private-land.yml` | 184 |
| `long-run.yml` | 47 |
| `release.yml` | 169 (inside the sniper container, no `sudo`) |

The Playdate job (`ci.yml` around line 426, ticket 0150) already does it
right: `timeout 180`, `-o Acquire::Retries=3`, and one retry of the whole
fetch with a `::warning::`. The retro also saw the runner's
`packages.microsoft.com` list fail `apt-get update`; that 403 was not
re-confirmed, so dropping the list is a cheap guard, not a proven cause.

## Nick input

None.

## Scope

**In:**
- A composite action, `.github/actions/apt-install/action.yml`, with one
  input `packages` (space-separated). It:
  - removes `/etc/apt/sources.list.d/microsoft-prod.list` (and any other
    `packages.microsoft.com` list) if present, since no job installs from it;
  - runs `apt-get update` and `apt-get install -y --no-install-recommends`
    with `-o Acquire::Retries=3`, each under `timeout` (about 180 s), and
    on a failure warns (`::warning::`) and tries the pair once more, as
    the Playdate job does.
- Every runner-side copy in the table above uses it, with the same
  packages it installs today (`ci.yml:777` keeps `valgrind` and its
  `valgrind --version` line after the action).
- A comment in the action naming this ticket and 0150's pattern.

**Out (do not do):**
- `release.yml:169`: it runs as root in the sniper container, installs a
  different list (git, curl, the SDK's build tools) and runs only on a
  release. Leave it, or give it `-o Acquire::Retries=3` inline only; no
  composite action there.
- The Playdate job's ARM compiler download (`ci.yml` 420–450): it caches
  `.deb` files and already retries. Leave it as it is.
- No change to which packages a job installs, or to any job's
  `timeout-minutes`.
- No caching of `.deb` files for the macroquad libraries.

## Implementation steps

1. Write `.github/actions/apt-install/action.yml` (`runs: using:
   composite`, one `shell: bash` step with `set -euo pipefail`). Use a
   small `try()` function like the Playdate job's `fetch()`; keep it
   under about 30 lines.
2. Replace each runner-side line in the table with
   `- uses: ./.github/actions/apt-install` and `with: packages: >-
   libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev libudev-dev`. Keep
   each step's `name:` so the job logs read the same. A composite action
   needs the repository checked out first: check that each job's
   `actions/checkout` comes before the step (it does for the local
   `rust-toolchain` action that sits beside most of them).
3. `grep -rn "apt-get update" .github/` afterwards lists only
   `release.yml`, the new action and the Playdate job.
4. CI's `zizmor` audit of the workflows (`gates.rs`, CI only) and the
   PR's own CI run are the test: every job that installed the libraries
   still builds.

## Acceptance criteria

- [ ] `.github/actions/apt-install/action.yml` exists with retries,
      timeouts and the Microsoft list removed.
- [ ] `grep -rn "apt-get update" .github/workflows/` shows no bare
      macroquad install; only `release.yml` and the Playdate job keep
      their own lines.
- [ ] The PR's CI run is green on every job that uses the action
      (Playtest and Mutants included, through their path filters or a
      `workflow_dispatch` run named in the PR body).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (It changes none.)
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit / property: none (workflow YAML only).
- Integration: the PR's own CI run, plus a `workflow_dispatch` run of any
  touched workflow its paths don't trigger (name the run ids in the PR
  body, not in a commit).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
