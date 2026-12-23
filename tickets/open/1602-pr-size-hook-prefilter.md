---
id: "1602"
title: "The pr-size hook reads the command before it starts cargo, and xtask's own checks never wait for a game build"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1602 — The pr-size hook reads the command before it starts cargo

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`.claude/settings.json` has six `PreToolUse` entries (three for Bash, three
for PowerShell), each running `cargo xtask pr-size --hook`
([ADR-0101](../../docs/adr/0101-a-game-pr-stays-under-about-3000-changed-lines-by-estimate-and-warning.md),
1488). Two things make them slow.

- **They fire on commands that are no PR step.** Claude Code also runs an
  `if` entry when it can't analyze the command (a `$VAR`, a `$(...)`).
  `runs_a_pr_step` (`crates/xtask/src/pr_size.rs`) then answers "nothing",
  but only after cargo has started, three times for one command. In 260
  recent session transcripts, 2,688 of 7,665 Bash calls (35%) held `$`, a
  backtick or a heredoc and were no PR step; 185 were one.
- **`cargo xtask` waits for game builds.** The alias in
  `.cargo/config.toml` builds xtask in `target/debug`, the folder the game
  builds in. Cargo takes that folder's lock even when xtask is up to date,
  so the hook, the pre-push hook and the ticket checks wait for any build
  running in the same checkout. How often that happens is not measured.

ADR-0101 refused a hook written as a shell script because it would be a
second implementation that drifts. This is only a coarse filter in front:
the decision and the message stay in Rust, with their tests.

## Nick input

None.

## Scope

**In:**
- The same filter in front of cargo in all six entries.
- xtask builds in a folder of its own, `target/xtask` (`.cargo/config.toml`,
  and `.gitignore`, step 3).
- ADR-0101 (*Consequences*: the filter, and why it isn't the refused
  alternative) and ADR-0129 (the alias), a line or two each.
- 1423 later moves pr-size to the engine's crate and edits this hook: if it
  is still open and doesn't say so yet, add to its step 4 that the filter
  stays.

**Out (do not do):**
- Removing or merging the `if` entries: 1488 showed that six is the fewest,
  and an entry with no `if` starts a shell on every command.
- Changing `runs_a_pr_step`, `hook_answer` or the thresholds.
- Forwarded commands (`playtest`, `skill-pack`, …): they build `trpg-tools`
  in `target/` and still wait for that lock.
- What the local gates run (1604, 1605).

**Expected size:** about 120 lines.

## Implementation steps

1. **The filter.** Put this in each entry's `command`, on one line:

   ```sh
   in=; while IFS= read -r l || [ -n "$l" ]; do in="$in$l "; done; case "$in" in ''|*commit*|*push*|*gh*pr*create*) printf '%s' "$in" | cargo xtask pr-size --hook ;; esac
   ```

   It uses only shell built-ins, works in `sh` and `bash`, reads all of
   stdin (the JSON may span lines) and **fails open**: empty input still
   runs cargo. `*gh*pr*create*`, not `pr create`, because
   `runs_a_pr_step` accepts any spacing between the words. Check in the
   hooks docs that a PowerShell entry's `command` also runs in Git Bash
   by default; if not, set the entry's shell.
2. **A test of it** in xtask: read `.claude/settings.json`, take every
   command holding `pr-size --hook`, and assert that there are six and that
   they are the same. On Unix (`#[cfg(unix)]`), run that command with
   `sh -c`, with a stand-in for cargo put before it as a shell function,
   `cargo() { echo "$*"; cat; }; `, so no script file or `PATH` change is
   needed. Every command that
   `only_a_commit_a_push_or_a_new_pr_is_a_pr_step` accepts, wrapped in the
   hook's JSON, must reach the stand-in and parse to the same JSON (the
   filter turns line ends into spaces). Empty input must reach it too;
   `for f in *; do echo "$f"; done` must not. Keep the filter's words out
   of the JSON's `cwd`. Share that test's
   table of accepted commands instead of copying it.
3. **The folder.** Change the alias to
   `run -q -p xtask --target-dir target/xtask --`, with its comment. Check:
   - `cargo xtask` run from a subfolder. `--target-dir` is relative to the
     **current** folder, so it may make `crates/<x>/target/xtask`, which
     `.gitignore`'s `/target/` doesn't cover and pr-size would count as
     untracked files. Ignore `target/` at any depth (no tracked path has a
     folder of that name today).
   - `cargo xtask gates`: it starts itself through `current_exe`, and its
     child cargo commands must still build in `target/`.
   - `forward`: its child cargo and `release_tools_stale` must still use
     `target/release`.
   - `clean-merged-targets` deletes the folder with the rest of `target/`.
   - CI's `tickets`, `shuyi-checks` and `playdate` jobs, which call `cargo
     xtask`: compare their times. xtask is 15 crates, about 15 s cold; if
     one of the last two gets slower by more than that, say so in the notes.
4. **Measure**, before and after: 20 plain Bash commands holding a `$VAR` in
   one session, and `cargo xtask pr-size` while `cargo build --workspace`
   runs. Also note the size of `target/xtask`.
5. Hooks load when a session starts: try the new entries in a fresh
   headless session (`claude -p`), as 1488 did, with `git -C <worktree>
   commit --dry-run` on a scratch branch past 2,000 lines.

The two parts are independent. If step 3's checks fail for a reason that
can't be fixed cleanly, ship the filter, leave the alias, and say why.

## Acceptance criteria

- [ ] The six entries hold the same filter, and the new xtask test passes
      and fails when `*push*` is taken out of all six (that part runs on
      Unix only: on Windows, try the same command by hand in Git Bash and
      say so in the notes).
- [ ] A Bash command with a `$VAR` and none of the filter's words starts no
      cargo process.
- [ ] In a fresh session, `git -C <worktree> commit --dry-run` past 2,000
      lines still gets the pr-size warning (recorded in the notes).
- [ ] `cargo xtask pr-size` finishes while a `cargo build --workspace` is
      running in the same checkout, instead of after it.
- [ ] `cargo xtask` run from `crates/ui` leaves `git status` clean.
- [ ] The Completion notes hold step 4's numbers.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the entries are six and alike.
- Integration (Unix): the filter with a stand-in `cargo`, over the shared
  table of PR steps, a multi-line JSON, empty input and a plain loop.
- Manual: one headless session through the real hook.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
