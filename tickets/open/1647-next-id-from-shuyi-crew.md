---
id: "1647"
title: "Ticket and ADR numbers are reserved through Shuyi Crew, so two sessions can't take the same one"
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1483"]
nick_input: none
completed:
---

# 1647 — Ticket and ADR numbers are reserved through Shuyi Crew

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`cargo xtask next-id ticket <block>` and `next-id adr` read `origin/main`,
the checkout and the open pull requests, and print the next number. They
reserve nothing: two sessions that ask before either has opened its PR get
the same one, and `id-check` finds out only later, when one must renumber.

Shuyi Crew, which 1483 installs at the release in `shuyi-crew.version`,
already does this: `shuyi-crew id new` reserves each number it gives as a
ref on `origin`, `refs/shuyi-crew/ids/<kind>/<number>`, made so that only
one of two racing sessions can win it. This ticket needs nothing from the
engine. 1423 also planned to replace `next-id`, from an engine crate that is
still undecided; this ticket takes that part over.

What Shuyi Crew's [`docs/ids.md`](https://github.com/ibasho-corp/shuyi-crew/blob/v0.3.0/docs/ids.md)
says (read at v0.3.0; read it again at the pinned release):

- A project's `shuyi-crew.ron` gets an `ids` section: `of`, a command that
  reads paths on stdin and prints `<kind> <number> <path>` for those that
  are ids; `kinds`, each with `digits`, `from` and `below`; and `open`, a
  command that prints the open PRs as JSON.
- A kind has one range, so each two-digit ticket block is a kind of its own.
- `id check` judges the checkout. With `--base <rev>` each finding is an
  error; without it, only a warning. It needs `main`'s whole history,
  because a number once given is never given again.
- It posts no commit status, and nothing in `ids.md` warns that a PR edits a
  ticket another PR is working.

## Nick input

`None.`

## Scope

**In:**
- The `ids` section, with `cargo xtask ids-of` and `cargo xtask ids-open`
  behind it. The profile's `new_id` line (from 1483) goes: it points Shuyi
  Crew's `id new` back at `cargo xtask next-id`, which now calls `id new`.
- `cargo xtask next-id ticket <block> | adr` keeps its name and its output
  (the number alone on stdout, notes on stderr) and runs the pinned program:
  `id new ticket-<block>` or `id new adr`. Add `--dry-run`, and
  `next-id reserve ticket|adr <number> [--for <owner>/<repo>:<branch>]` for a
  number chosen by hand (`id reserve`).
- `cargo xtask id-check` runs `id check`, on a PR and in the pre-push gate,
  and keeps `worked_ticket_edits`' warning, with the PR list it reads.
- Removed: `ticket_next`, `Next`, `pr_ticket_numbers`, `next_free`,
  `NEXT_USAGE` and the `ticket-next` command (`tickets.rs`, `main.rs`);
  `next_adr`, `collisions`, `Collision`, the local mode's `local_pr` and
  `local_verdict`, and the commit status `ids` with `post_status` (`ids.rs`),
  with their tests, those in `crates/xtask/tests/cli.rs` too. `ids` is not a
  required check on `main`, so nothing waits for it.
- The `write-ticket`, `write-adr`, `work-ticket`, `run-gates` and `retro`
  skills, `AGENTS.md`'s line on the pre-push hook and the head of
  `scripts/git-hooks/pre-push`, where they describe picking or checking a
  number; an ADR (`write-adr`).

**Out (do not do):**
- The ticket lint (with its `check_unique_ids`), `pr-size`,
  `check-mentions` and the gates runner: 1423, behind the engine's decision.
- Changing Shuyi Crew, or how it is installed (1483).
- Copying the engine's reservation code or reading its refs.

**Neighbors.** 1637 makes today's checks read every file of a big PR. Either
order: if it is done, `ids-open` uses its full lists; if not, `ids-open`
says `complete: false` for a PR whose list `gh` cut short, and 1637 drops
that fix. 1423: if it is done first, remove only what is left; if not, take
`next-id` out of its text.

**Expected size:** about 1,600 changed lines: 450 added (code, tests, docs),
the rest removed.

## Implementation steps

1. Read `docs/ids.md` and `docs/shuyi-crew-ron.md` at the pinned release.
   If a fact above has changed, follow the release and say so in the notes.
2. **`ids-of`**: `ids::number_of` already tells a ticket and an ADR path
   from any other. Print `ticket-NN <number> <path>` or `adr <number>
   <path>`.
3. **The kinds**: `ticket-NN` for each block of `tickets/README.md`'s table
   in use (`from: NN00`, `below: Some(NN00 + 100)`, 4 digits; `ticket-00`
   from 1) and a few blocks past the highest, and `adr` (from 1). A test
   fails when a ticket file's block has no kind. A full block is an error
   from Shuyi Crew, as `next-id` gives today.
4. **`ids-open`**: `gh pr list` turned into the JSON of `ids.md`: `head` as
   `<owner>/<repo>:<branch>`, `paths`, `complete`, `name`.
5. **`next-id`** runs `target/shuyi-crew/<version>/bin/shuyi-crew`. `target/`
   is per worktree, so a new one has no program: run 1483's install first,
   with its output on stderr. If that fails, fail and name `cargo xtask
   crew`. A number that couldn't
   be reserved (offline) is printed with Shuyi Crew's warning; `id-check`
   catches it before the merge.
6. **CI's `tickets` job**: install or restore the program as 1483's `crew`
   job does; check out the whole history (`fetch-depth: 0`); on a PR run
   `id check --base HEAD^1 --head "$HEAD"`, the head passed through `env`,
   never written into the script. This stays a failing check. The step on
   pushes to `main` and the job's `statuses: write` go: a merge can no
   longer take a number reserved for another PR.
7. **The pre-push gate** (`id-check --local` in `gates.rs`): use `--base
   origin/main`, so a finding still fails the push. `id check` also exits 1
   when it can't read `origin`, so ask first (`git ls-remote`): when `origin`
   can't be reached, warn and pass, as today. Do the same, naming `cargo xtask
   crew`, when the program isn't installed in this worktree: a push must not
   wait for a build, and CI still judges the PR. The error's hint names `cargo xtask
   next-id`. Give the gate's time in the PR: the hook must stay quick.
8. **Work under way.** Numbers taken before this merges aren't reserved.
   Just before the PR is ready, list each open PR's new numbers and give
   Nick the `next-id reserve … --for <owner>/<repo>:<branch>` lines in the
   PR body, or run them. The check's message tells any other branch what to
   run after it merges `main`.
9. Update the skills, then run `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] `cargo xtask next-id ticket 03` prints one number and leaves its ref
      on `origin`, owned by the current branch; `--dry-run` leaves none.
- [ ] Two runs from two branches with no PR open give two numbers. Try it
      once for real, then delete the refs it made, and only those.
- [ ] A PR that adds a ticket or an ADR with an unreserved number, or one
      reserved for another branch, fails the `tickets` job with the command
      that fixes it.
- [ ] Moving a ticket to `done/` or changing its slug needs no reservation.
- [ ] The warning about editing a ticket another PR works still shows.
- [ ] `ticket_next`, `pr_ticket_numbers`, `next_free`, `next_adr` and
      `collisions` are gone, and nothing posts the status `ids`.
- [ ] `shuyi-crew.ron` has no `new_id`, and 1483's `crew` job passes.
- [ ] The skills say that a number is reserved;
      `scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] All gates in the `run-gates` skill pass, and zizmor on `ci.yml`. (No
      game system changes, so no GDD part.)

## Tests required

- Unit: `ids-of` on a ticket in each folder, an ADR, the ADR template and
  index, and other paths; `ids-open`'s JSON from a saved `gh` answer, a cut
  list included; the kinds against the ticket files.
- Integration (`crates/xtask/tests/cli.rs`), with a fake `shuyi-crew`
  program and no network: `next-id`'s output and arguments, the message when
  the install fails, `id-check --local` with `origin` out of reach and with
  no program.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
