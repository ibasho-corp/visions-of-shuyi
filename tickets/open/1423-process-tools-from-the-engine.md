---
id: "1423"
title: "The ticket lint from the engine's shuyi-process, with the game's rules as config"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3448"]
nick_input: none
completed:
---

# 1423 — The ticket lint from the engine's `shuyi-process`

## Context

The engine's redundancy sweep of 2026-11-28 found that the game's
process crate (0188) keeps old forks of the engine's tools. They have
grown since; in `crates/xtask/src/` on 2026-12-22:

| File | Lines | Before its tests | Whose |
| ---- | ----- | ---------------- | ----- |
| `tickets.rs` | 1,789 | 794 | this ticket |
| `pr_size.rs` | 1,363 | 623 | the second ticket |
| `gates.rs` | 919, and 1,197 in `gates/tests.rs` | 917 | the second ticket |

Engine#3448 moves the engine's ticket lint into a light crate,
`shuyi-process` (only `serde`, `serde_norway` and `serde_json`), set up by
a config file per repository. Engine#3449, which comes after it, adds
pr-size, its hook and the gates runner. All of it in one PR would be past
ADR-0101's limit, and the lint would wait for both, so this ticket takes
the lint only.

**Ticket and ADR numbers aren't part of this.** Engine#3448 leaves
`next-id` and the reservation of numbers to Shuyi Crew, and the game takes
them from there in 1647, which waits for neither engine ticket.

**The mention check stays the game's.** No engine ticket's Scope carries
`mentions.rs` (94 lines), and the check that stops an accidental GitHub
mention must not vanish. The same goes for the Rust line scanner in
`code_lines.rs`.

Amended 2026-12-22 (full audit): `next-id`, pr-size and the gates runner
left this ticket, the mention check stays, and the sizes were counted again
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None here: engine#3448 asks him. The question has been open since
2026-11-28, and every port made meanwhile is deleted by a yes (the
[retro of PRs #846–#956](../../docs/research/retro-2026-12-04-prs-846-956.md)
counted 2,794 lines in three). It is a yes or no:

> May the engine ship its process tools (the ticket lint, pr-size and the
> gates runner) to games?

- **Yes:** this ticket is worked once engine#3448 is done.
- **No:** the game keeps its tools, and 0143 and 0147 port as planned.
  This ticket is then only the fallback: port the engine's two checks that
  0181 used to port, `check_parked` (`crates/xtask/src/tickets.rs`) and the
  size lint (`crates/xtask/src/tickets/size.rs`), into the game's
  `tickets.rs` with their tests. Rewrite its title, `blocked_by` and Scope
  to say so.

**0143 and 0147 should wait for the answer** before they port anything: a
yes makes their Rust part this ticket's.

## Scope

**In:**
- The process crate depends on `shuyi-process` at the pin.
- `tools/process.ron` holds the game's rules for the lint:
  - the id blocks;
  - `engine#` as the other repository's prefix;
  - how a parked ticket is marked: a `Parked:` title with `status:
    blocked`, as 1004 and 1005 are and 0181 chose. engine#3448 gives
    `status: parked` as the game's example, but the game's lint knows no
    such status;
  - an empty `blocked_by` allowed on a blocked ticket waiting on an
    engine ticket;
  - the size thresholds of ADR-0101 (about 3,000 lines).
- The parked check and the size lint come with the engine's crate: turn
  them on in the config. Open tickets they flag are fixed here, or the
  check starts as a warning.
- The game's own rules stay as hooks it passes, unless the crate has the
  same check by then:
  - the playtest headings (`playtest_notes.rs`, which stays);
  - the bare mention in an open ticket's title (`mentions::bare_mentions`,
    called by `parse_ticket` today);
  - the old repository owner's name in an open ticket or a skill
    (`old_owner_errors`, `check_skills_old_owner`; 1467);
  - the Nick-quote warning, which 0147 plans: it isn't in the game's lint
    yet, so write it here if 0147 isn't done.
- Delete the game's `tickets.rs` but for a thin caller. Keep its game-only
  test cases as tests of the hooks. 0131 and 0144 are done: keep their lint
  cases too, except the number checks, which are 1647's.
- **Either order with 0143 and 0147:** if one is done, delete its port
  along with the rest. If not, and the engine's crate covers its Rust part,
  this PR does its skill and doc edits and moves it to `done/` with the
  note "Done by 1423".
- **0181** keeps its own work (the stub rule, lean notes, the estimate line)
  and gets a line in its Context: its parked and size checks came with
  1423. Move it to `done/` only if nothing else is left in it.
- File the second ticket (`write-ticket` skill), described under Out.

**Out (do not do):**
- `pr_size.rs` with its moved-marker warnings and commit hook, and the
  gates runner, keeping the game's own list of gates and its push guard:
  the second ticket, `blocked_by: ["1423", "engine#3449"]`. Give it these
  points:
  - `cargo xtask pr-size` gives the same counts on the last 10 merged PRs,
    apart from differences its completion notes list;
  - `cargo xtask gates --fast --list` prints the same steps and reasons as
    before;
  - 0145 and 1488 are done: keep their cases (`runs_a_pr_step`,
    `hook_answer`) as tests of the hooks.
- `mentions.rs`, `cargo xtask check-mentions` and `code_lines.rs`: they
  stay until an engine ticket's Scope carries them.
- Changing a lint rule: every open and done ticket lints as before, apart
  from the parked and size checks and those 0143 and 0147 planned to add.
- Picking, reserving and checking ticket and ADR numbers (`next-id`,
  `id-check`, `ids.rs`): 1647. **Either order:** if it is not done,
  `next-id` and what it uses of `tickets.rs` (`ticket_next` and its
  helpers) move to `ids.rs` unchanged, for 1647 to remove. `ids.rs` also
  calls `is_valid_ticket_filename`: use the crate's, or move it there.
- The CI noise fixes (0150).

**Estimated size:** about 2,200 changed lines: some 1,700 removed from
`tickets.rs`, and 500 added (the config, the hooks, their tests, the docs).
It is over the planned 2,000 only through deletions, so it isn't split again.

## Implementation steps

1. Read engine#3448's completion notes for the config's fields and the hook
   API. ADR-0129 says the process crate depends on no crate of the engine's,
   so that it builds in seconds: amend it (`write-adr` skill), and give a
   clean build's time before and after in the PR.
2. Write `tools/process.ron`. Run the engine's lint with it over
   `tickets/`, and compare its findings with the game's lint. Make every
   difference a config field or a hook, or accept it in the completion
   notes.
3. Make `cargo xtask ticket-lint` a thin caller, and delete the fork.
4. Update the `work-ticket` and `write-ticket` skills, `tickets/README.md`
   and AGENTS.md where they name the old file or the new checks; then run
   `pwsh -File scripts/sync-agent-skills.ps1`.
5. File the second ticket.

## Acceptance criteria

- [ ] `cargo xtask ticket-lint` passes on `main`'s tickets with the
      engine's crate, and fails on the same broken fixtures as before.
- [ ] A bare mention in an open ticket's title still fails the lint, and
      `cargo xtask check-mentions` still checks the PR title in CI.
- [ ] A parked ticket marked wrongly, and an estimate over the threshold,
      are reported.
- [ ] `crates/xtask/src/tickets.rs` is gone, or is only a caller under 60
      lines (plus `next-id`'s part, if 1647 isn't done).
- [ ] 0143 and 0147 are in `done/`, or the completion notes say what the
      engine's lint doesn't cover.
- [ ] The second ticket is in `tickets/open/`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the game's hooks (the playtest headings, the mention in a title)
  with the old tests' cases, and the Nick quote with 0147's.
- Integration: the lint over `tickets/` in CI's `tickets` job.

## Completion notes

*(Filled in by the session that completes the ticket.)*
