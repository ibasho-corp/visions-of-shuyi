---
id: "0143"
title: The ticket a PR is for comes from its title, and a ticket-only PR has its own branch
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0143 — The ticket a PR is for comes from its title, and a ticket-only PR has its own branch

## Context

`check_pr_branch` (`crates/xtask/src/tickets.rs`), the check that a PR's
ticket is in `tickets/done/`, reads the ticket only from a
`t<NNNN>-<slug>` branch:

- **Harness branches skip it silently.** 64 of the 129 ticket PRs among
  the last 150 merged (2026-12-22) used another branch shape, mostly
  `claude/<slug>-<hex>`. #570's ticket was archived that way with every
  box unticked.
- **A ticket-only PR on a `t<NNNN>-` branch fails**, since the lint
  expects the ticket in `done/`. #552 and #567 were closed and redone for
  this.

Titles are consistent, so the title is the dependable signal. The engine
has finished this check (engine 2051, done at the pin): `pr_kind` in
`crates/xtask/src/tickets/pr.rs` and `crates/xtask/src/pr_title.rs`, with
their tests. **Port them; don't design a new one.**

**How a ticket starts** goes with it. `work-ticket` §2 and `engine-pin`
step 2 begin with `git switch main && git pull --ff-only`. In a worktree
git refuses that, because the main checkout has `main`; in the main
checkout it moves the branch under whichever session works there. #1083,
#1084, #1089, #1092 and #1095 all report such a collision.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): port the
engine's check, never restart CI on a body edit, more title forms, and
the start of a ticket. `cargo xtask gates` already runs `ticket-lint`
with the branch, so that point is gone.

## Nick input

None. The list of stray files (step 6) is his to clear when he likes.

## Scope

**In:**
- `ticket-lint` takes the PR's title, and the title decides the kind:
  - `[NNNN] …`: a work PR, whose ticket must be in `done/`;
  - ticket-only: `Ticket NNNN: …`, `Tickets …: …`, `[ticket] NNNN: …`,
    `[tickets] …` and `Retro of …`. Its diff touches only `tickets/`,
    `docs/ROADMAP.md`, `docs/decisions.md` and `docs/research/`;
  - `Engine pin: …`, Dependabot and `sonar(…)` keep their treatment.
- A `t<NNNN>-` branch must match the title's ticket; other branch shapes
  pass when the title says what the PR is. A ticket-only PR's branch is
  `tickets-<slug>`, and the error for a `t<NNNN>-` branch suggests it.
- CI reads the title **when the job runs**, and a retitle re-runs only
  the title's job, from a small workflow of its own. Never add `edited`
  to `ci.yml`'s `pull_request` types: any edit of a PR's body would
  restart all of CI.
- How a ticket starts (`work-ticket` §2, `engine-pin` step 2):
  - in a worktree (`git rev-parse --git-dir` differs from
    `--git-common-dir`): `git fetch origin`, then `git switch --no-track
    -c t<NNNN>-<slug> origin/main`, or rename the harness's `claude/…`
    branch with `git branch -m` before the first push (a rename after the
    PR opens closes it);
  - in the main checkout: first `git worktree add --no-track -b
    t<NNNN>-<slug> .claude/worktrees/t<NNNN>-<slug> origin/main`, and
    work there;
  - one line: "The main checkout is shared: never switch its branch,
    leave files in it or build a ticket there." Logs go under `target/`.
- `write-ticket`, `tickets/README.md` and `engine-change` name the
  ticket-only form.

**Out (do not do):**
- The engine's lint; number collisions (0144, done).
- The PR-body checks (0181).
- Deleting anything in the main checkout.

**1423 first asks Nick** whether the engine ships its process tools to
games (its *Nick input*). Until he has answered, don't port anything
(steps 1–4): do steps 5 and 6, or take another ticket. If he says no, port
as below. If yes, 1423 brings the Rust part with the engine's crate; do only
the rest here. **0189** (rules text budget): replace lines in
`work-ticket` instead of adding them, and stay within its budget if it is
done.

## Implementation steps

1. Port `pr_kind`, `title_kind`, the ticket-only path check and
   `pr_title.rs` with their tests; replace `check_pr_branch`. Drop the
   engine's own kinds (`Game NNNN:`, `Post:`, `Crew pin:`) and add the
   game's forms above. A `[tickets]` or `Retro of` title names no id.
   Keep today's rule that a draft's findings only warn.
2. Run the new `pr_kind` over `gh pr list --state merged --limit 150`.
   Some `Ticket(s) NNNN: …` titles there were really work (#980, #1017,
   #1047, #1058): the error tells such a PR to use `[NNNN] …`. Any other
   form that fails gets a case, or a reason in the notes.
3. In `ci.yml`'s `tickets` job, read the title from GitHub at run time
   (`gh api`, through `env:`) for both the lint and the `check-mentions`
   step: a re-run job keeps the old event's title.
4. Add `.github/workflows/pr-title.yml` from the engine's file of that
   name, with `scripts/pr-title-rerun.sh`: on `edited` with a changed
   title, it re-runs only the job that read the old one (and `ci-result`,
   which needs it). Least permissions, zizmor clean.
5. Edit the skills and `tickets/README.md`, then run `pwsh -File
   scripts/sync-agent-skills.ps1`. In `engine-pin` step 2, `git fetch
   origin && git switch --detach origin/main` is enough: a later step
   makes the branch.
6. List the main checkout's untracked files (`git -C <main checkout>
   status --short`) in the final message, for Nick to clear. Start with
   the untracked ticket numbered 0911 in `tickets/open/`: it isn't in git,
   0911 is a done ticket's number, and its text may exist nowhere else,
   so offer to file it under a free number. The rest
   were logs and notes named `target-*`, `test-*` and `pin-report-*`.

Expected size: about 300 Rust lines ported with 300 of tests, 200 of
workflow and script, and 40 of skill text.

## Acceptance criteria

- [ ] A `claude/x-1a2b3c` branch titled `[0143] …` fails while 0143 is in
      `open/`, and passes once it is in `done/`.
- [ ] A `tickets-x` branch titled `Ticket 0143: …` that only adds the
      ticket passes. A `t0143-x` branch whose PR is ticket-only fails
      with the suggestion.
- [ ] A ticket-only title whose diff touches `crates/` fails.
- [ ] Editing a PR's body starts no CI job; editing its title re-runs
      only the title's job and `ci-result` (runs linked in the notes).
- [ ] No skill tells a session to `git switch main` in the game's
      repository (`git grep "git switch main" .claude/skills`).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `pr_kind` over each title form above, one case each (`Ticket
  NNNN:`, `Tickets …:`, `[ticket] NNNN:`, `[tickets] …`, `Retro of …`,
  `[NNNN]`, engine pin, Dependabot, sonar), and each branch shape; the
  check with changed-file lists.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
