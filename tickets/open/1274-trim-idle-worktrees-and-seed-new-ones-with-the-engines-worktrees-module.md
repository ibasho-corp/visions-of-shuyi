---
id: "1274"
title: "Trim idle worktrees and seed new ones with the engine's worktrees module"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1274 — Trim idle worktrees and seed new ones with the engine's worktrees module

## Context

The engine pin move of 2026-11-16 passed engine PRs #453 (engine ticket
2078), #454 (2076) and #457 (2092). `shuyi_cli::worktrees` is now
public:

- `worktrees::trim::run` deletes the `incremental/` caches of every idle,
  unlocked worktree of the repository (never a worktree, never the
  current one), and with `Options::stale_hashes` the older hashes of a
  crate in `deps/` that no build read in days (on Windows only when
  last-access updates are on). On the engine's machine that is 57% of a
  `target/`.
- `worktrees::seed` starts a new worktree's `target/debug` from a warm
  worktree's: third-party output hard-linked, the workspace's own crates
  built fresh. A faster first build, and the hard links cost no disk.

The engine's own `cargo xtask trim-targets` and `seed-target --into`
are thin wrappers over them. Engine ticket 3403 (engine PR #460) gives
every game `cargo shuyi trim-targets` and `seed-target`, and is in the
pin since the pin move of 2026-11-17, so the game needs no wrapper. The game's worktrees are the biggest users of Nick's
disk (10+ GB each, `AGENTS.md`); `cargo xtask clean-merged-targets`
(ticket 0113) only frees the ones whose PR merged, and 1271 compresses
them.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the setup
times, the order of the two commands and which program the hook runs. **Do
this ticket before the other process tickets:** every new worktree pays for
it. The first `cargo shuyi private-assets` of a session that didn't seed
took a median of about 120 s (60 sessions; 18 took over 190 s), because it
first builds the whole tool program. The two sessions that seeded first took
46 and 81 s (only two, so weak evidence), and the seed alone about 7 s
(median of 4 runs). The engine measured its own first build at 203 s
unseeded and 93 s seeded; the game's is not measured yet.

## Nick input

None.

## Scope

**In:**
- `cargo shuyi trim-targets` (engine#3403, at the pin) on the game's
  worktrees; no wrapper in `crates/xtask`, and nothing in `shuyi.ron` (it
  looks in each worktree's `target/` by itself).
- `cargo shuyi seed-target --into <worktree>`, as above.
- The seed runs **before** `cargo shuyi private-assets`, which is a
  worktree's first build. The `work-ticket` skill's section 2 (*Start*),
  which names only `private-assets` today, lists them in that order.
  `AGENTS.md`'s environment section names both worktree commands beside its
  line on deleting merged worktrees' `target/`.
- **`clean-merged-targets` goes**, replaced by `cargo shuyi trim-targets
  --merged`, which empties the `target/` of a worktree whose branch or pull
  request is merged (`crates/cli/src/worktrees/trim.rs`). Delete
  `crates/xtask/src/clean_targets.rs` (1,019 lines: about 405 production,
  the rest tests), its wrapper, dispatch arm, usage line and tests in
  `crates/xtask/src/main.rs`. `AGENTS.md`, `crates/README.md` (its list of
  xtask commands), `docs/engine/boundary.md` (its table of commands) and the
  `work-ticket` skill name `trim-targets --merged`
  instead. ADRs and old reports keep the old name: they are history.
- The game's `scripts/git-hooks/post-checkout` seeds a new worktree's
  `target/` after `compact`, as the engine's own hook does since engine
  3982 (engine PR #967, the pin move of 2026-12-15). From the main
  checkout, with `GIT_*` unset, it runs the program already built there,
  `target/debug/trpg-tools.exe shuyi seed-target --into <worktree>`, never
  `cargo shuyi`, which could start a build in the main checkout or wait on
  its build lock. (The engine's hook passes `--keep-lock` to its own
  `xtask`; `cargo shuyi seed-target` refuses that argument, so leave it
  out.) When the program is missing it skips the seed. Either way it prints
  one line, `seeded` or `not seeded: <why>`, keeps it in
  `target/.shuyi-seed`, and always exits 0. `work-ticket` keeps the manual
  seed for a worktree the hook didn't seed. About 25 more hook lines.
- Measure, all in the PR: the first `cargo shuyi private-assets` in three
  seeded and three unseeded new worktrees; one seeded worktree's first
  `cargo test --workspace` against an unseeded one's; and the disk
  `trim-targets` frees on Nick's machine (`--dry-run` first).

**Out (do not do):**
- Running the trim from the gates (the engine's gates do; decide in the
  PR whether the game's should, and file a ticket if so).
- Changing the engine's module (an engine ticket, `engine-change`).

Estimate: about 25 hook lines, and about 1,050 lines deleted.

## Implementation steps

1. Read `cargo shuyi trim-targets --help` and `seed-target --help` and
   the pack skill `shuyi-worktrees` at the pin.
2. Add the seed to `scripts/git-hooks/post-checkout`, after `compact`
   (the engine's `scripts/git-hooks/post-checkout` at the pin is the
   model), and its header comment.
3. Add the skill and `AGENTS.md` lines, in the order above.
4. Compare `trim-targets --merged --dry-run` with
   `clean-merged-targets --dry-run` once: they should name the same merged
   worktrees. Then remove `clean_targets.rs` and all that calls it
   (`grep -rn "clean.merged\|clean_targets" crates AGENTS.md .claude/skills`).
   Open tickets 1235, 1602 and 1637 name it: say in the Completion notes
   that it is gone.
5. Run `trim-targets --dry-run`, then for real. Time three worktrees with
   the hook's seed and three without it, one at a time.
6. `run-gates`.

## Acceptance criteria

- [ ] `cargo shuyi trim-targets --dry-run` lists the game's idle worktrees
  and what it would free, and says the current one is left alone.
- [ ] `clean_targets.rs` is gone; `git grep clean-merged-targets` finds only
  ADRs, research, `docs/engine/`'s pin and friction notes, and tickets.
- [ ] A worktree seeded with `seed-target` builds and passes `cargo test
  --workspace`.
- [ ] `git worktree add` with the hook prints `seeded`. With the main
  checkout's `trpg-tools.exe` renamed away it prints `not seeded:` and the
  reason, builds nothing, and the worktree is still made.
  `target/.shuyi-seed` holds the same line.
- [ ] `work-ticket` section 2 lists the seed before `private-assets`.
- [ ] The PR states the six `private-assets` times, the `cargo test` times and
  the disk freed.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None of the game's own: the commands are the engine's and tested there. The
hook is checked by hand, by the acceptance criteria.

## Completion notes

*(Filled in by the session that completes the ticket.)*
