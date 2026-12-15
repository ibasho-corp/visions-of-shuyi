---
id: "1506"
title: The pre-push hook refuses a clashing ticket or ADR number
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 1506 — The pre-push hook refuses a clashing ticket or ADR number

## Context

`cargo xtask id-check` (`crates/xtask/src/ids.rs`, ticket 0144) fails a
PR that adds a ticket id or ADR number another open PR already adds; the
PR opened later renumbers. It runs only in CI (`ci.yml`, the `tickets`
job: `cargo xtask id-check --main HEAD^1 --pr "$PR" --post-status`). The
pre-push hook (`scripts/git-hooks/pre-push`, ticket 0145) runs `cargo
xtask gates --fast`, whose ticket gates are `ticket-lint`,
`check-mentions` and `push-guard` (`crates/xtask/src/gates.rs:218–230`),
so a clash shows only after a full CI round, and the fix is another push
and another round.

The retro of PRs #958–#1026
([`docs/research/retro-2026-12-14-prs-958-1026.md`](../../docs/research/retro-2026-12-14-prs-958-1026.md),
§3 and §6, *id-check before push*) counted 5 renumber pushes (#960, #962,
#978, #980, #1006) at about 538 job-minutes. Each clashing PR was already
open before the first push (for example #959 opened at 06:42:51 and #962
pushed at 07:02). With late engine references, about 920 job-minutes
(~5% of the window) were avoidable. A pin PR can't know its own number
before it exists, so that part stays with 1255.

Sibling tickets of the retro's *CI cost* bucket: 1505 (docs-only from the
diff since the last green head), 1500 (apt sources, in PR #1027), and
the amended 0176, 0185, 1207, 0175, 0134 and 1473.

## Nick input

None.

## Scope

**In:**
- A local mode of `cargo xtask id-check` for a branch before or after its
  PR exists, for example `cargo xtask id-check --main origin/main
  --branch <name>`:
  - the numbers to check are the ones HEAD adds over `origin/main`
    (`held`/`tree_paths` on both trees);
  - if an open PR's `headRefName` is the branch, it judges as `--pr
    <that number>` does today;
  - if not, the branch counts as a PR opened now (so it is the later one
    against every open PR), and any number another open PR adds fails it;
  - a number `origin/main` already holds under another file fails, as in
    CI.
- A gate `id-check` in `GATES` (`gates.rs`), `.fast()`, with the
  `tickets` area and `Filter::Always`, next to `ticket-lint`, running the
  local mode with the `{pr-branch}` placeholder `ticket-lint` uses. Its
  hint says to take a new number with `cargo xtask next-id`.
- With `gh` missing or offline it passes with the note it already prints
  (`open PRs not checked (…); ticket-lint still checks this tree`), so the
  hook never blocks a push for the network.
- `scripts/git-hooks/pre-push`'s comment and the `run-gates` skill's list
  of what `--fast` runs name the new gate.

**Out (do not do):**
- CI's `id-check` step and its `ids` commit status: unchanged.
- A pin PR's own number in `docs/engine/pins.md`: 1255.
- `next-id`: unchanged.

## Implementation steps

1. In `ids.rs`, add the `--branch` mode to `check_command` (and to
   `CHECK_USAGE`): build a `Pr`-like record of the branch's added files
   from `git diff --name-status origin/main...HEAD`, find its own open PR
   by `head_ref`, and reuse `collisions`.
2. In `gates.rs`, add the gate after `ticket-lint`. It compares against
   the local `origin/main` without fetching it (the hook stays fast); the
   open PRs come fresh from `gh`, which is where the clashes were.
3. Tests with the PR list from a file (`--pr-list`, as the existing tests
   do, so no test reaches the network): a branch with no PR clashing with
   an open PR fails; the same branch with an open PR of its own that is
   older than the other passes; no clash passes; a number on
   `origin/main` under another file fails; `gh` failing passes with the
   note.
4. Update the hook's comment and `.claude/skills/run-gates/SKILL.md`, then
   `pwsh -File scripts/sync-agent-skills.ps1` (AGENTS.md).

Expected size: about 80 production lines and 120 of tests.

## Acceptance criteria

- [x] `cargo xtask gates --fast` on a branch that adds a ticket number an
      open PR already adds fails, naming that PR and `cargo xtask next-id`
      (a test with `--pr-list`).
- [x] With `gh` unavailable it passes and prints the note (a test).
- [x] CI's `id-check` step behaves as before (its existing tests pass
      unchanged).
- [x] The pre-push hook's comment and the `run-gates` skill name the gate.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `ids.rs` tests for the branch mode (step 3); a `gates.rs` test that
  the gate is in `--fast`.
- Property: none.
- Snapshot / integration: none.

## Completion notes

- `cargo xtask id-check --main <rev> --local [--pr-branch <name>]`
  (`ids.rs`: `local_pr`, `local_verdict`, `head_changes`) judges what HEAD
  adds over `<rev>` (`git diff --name-status --no-renames <rev>...HEAD`
  over `tickets/` and `docs/adr/`, so an archive is a delete plus an add
  and keeps its number) with the existing `collisions`. When an open PR's
  head is the branch, HEAD's files stand in for that PR's pushed ones and
  it keeps that PR's place in the order; with none, the branch is a PR
  opened now (number 0, "this branch" in the message), later than every
  open PR. `gh` missing or offline, a bad `--pr-list` or an unreadable
  `<rev>` prints the warning and passes.
- Gate `id-check` in `GATES` after `ticket-lint` (`tickets`,
  `Filter::Always`, `.fast()`), step `cargo xtask id-check --main
  origin/main --local {pr-branch}`, hint naming `cargo xtask next-id`. It
  also runs in a full `cargo xtask gates`.
- Deviation: the flag is `--local` plus ticket-lint's `--pr-branch`, not
  `--branch <name>`, so the `{pr-branch}` placeholder fits as is and a
  detached HEAD (no branch, no placeholder words) still checks HEAD as a
  new PR instead of falling back to CI's report of every open PR.
- The hook's comment, the `run-gates` skill and AGENTS.md's Environment
  line name the gate; `sync-agent-skills.ps1` run (no loader changed).
- Engine friction: estimate 80, measured 100 (1.25×).
- GDD: no system change (tooling).
- Nothing for the playtest: tooling only.
