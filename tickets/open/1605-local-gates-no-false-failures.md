---
id: "1605"
title: "The local gates stop failing on causes outside the branch: a moved private pin and no free commit memory"
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1602"]
nick_input: none
completed:
---

# 1605 — The local gates stop failing on causes outside the branch: a moved private pin and no free commit memory

## Context

Three failures that recent PRs name in their `Harness problems:` lines. Each
cost a gates run of about 15 minutes or a detour, and none was about the
branch's change:

1. **"moves back" on a pin the branch never touched** (#1062, #1063,
   #1077). `assets_pin::check` (`crates/xtask/src/assets_pin.rs`) reads the
   old pin with `git show <base>:assets-private.rev`, and the gate's base is
   `origin/main`, main's tip. When main's pin moves after the branch
   started, the branch's older pin looks like a move back.
2. **A fresh worktree on the wrong private commit** (#1055, #1082). The
   `work-ticket` skill runs `cargo shuyi private-assets`, which checks out
   `assets-private.rev` alone. CI builds the effective pin: that commit
   merged with every file of `assets-private.d/`
   ([ADR-0135](../../docs/adr/0135-a-changes-own-pin-file-landed-by-the-games-merge.md)).
   While another change's pin file is on `main`, the local tests fail on
   its content.
3. **Windows out of commit memory** (about 14 PRs from #992 to #1101).
   Many idle sessions use up the machine's commit limit and rustc dies with
   errors that look like compiler or code bugs. Sessions got through by
   setting `CARGO_BUILD_JOBS` by hand to between 1 and 4.

1602 comes first because it removes many stray cargo processes, so the
memory thresholds are measured on what is left.

Found by the full audit of 2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- `assets_pin::check` compares with the merge base.
- `work-ticket` §2, `run-gates` and AGENTS.md's *Environment* run
  `cargo xtask assets-pin --resolve` after `cargo shuyi private-assets`.
- `cargo xtask gates` on Windows reads free commit memory, lowers the build
  jobs when it is low, and explains an out-of-memory failure in one line.
- A dated line in 1402's Context: the engine's `--check` and `--resolve`
  must keep both pin behaviors.

**Out (do not do):**
- Failing a gate because memory is low, retrying a failed gate, or stopping
  any process. It warns and slows down, nothing else.
- Changing what `judge` and `judge_pin` allow, the pin files' scheme, or
  `resolve.sh`.
- Records of passed gates (1604; either order).
- **If 1402 is done first**, the pin check is the engine's: item 1 needs an
  engine change (Nick's OK first, the `engine-change` skill): the check
  reads the old pin at the merge base. Do the rest here.

## Implementation steps

1. **Failing test first** for the pin, in `assets_pin.rs`, with the scratch
   repositories its tests already make (`git`, `commit_file`): a branch
   starts, main's pin then moves forward, and `check(root, "main")` on the
   untouched branch must pass. It fails today.
2. In `check`, find `git merge-base <base> HEAD` and read the old pin there.
   Name the base and the merge base in the messages. CI passes `--base
   HEAD^1` on a merge commit, where the merge base is `HEAD^1` itself, so
   its verdict stays the same.
3. The skills and AGENTS.md: run `--resolve` right after `private-assets`
   in a new worktree. Without pin files it checks out the base pin. It
   detaches `assets-private/` and refuses uncommitted changes, so say that
   it is for a fresh checkout, and that a session on its own private branch
   follows `content-change` instead. Run `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.
4. **Memory**, in a new module `crates/xtask/src/gates/memory.rs`:
   - One `pwsh` call reads `FreeVirtualMemory` (in KB) of
     `Get-CimInstance Win32_OperatingSystem` and counts the `claude`,
     `cargo` and `rustc` processes. On other systems, or when it fails,
     there is no reading and nothing changes.
   - `gates` reads it once before the first gate that builds (never with
     `--fast` or `--list`). A pure function gives the jobs for a reading.
     Start from under 12 GB: 4 jobs, under 6 GB: 1 job. These are guesses
     from PR notes: check them against the peak use of one full run and put
     the measured values in, with that number in a comment.
   - Set `CARGO_BUILD_JOBS` on the child processes and add a line to the
     summary, such as `6 GB of commit memory free: built with 4 jobs`. A
     value the user set wins: the variable itself, or `jobs` under
     `[build]` in the home folder's cargo config.
5. **The explanation.** `spawn` hands the children this program's stderr,
   so their text is not seen. Pass it through line by line instead (stdout
   and stderr on one pipe, still written to stderr as it comes, with
   `CARGO_TERM_COLOR=always` when stderr is a terminal) and look for the
   signatures:
   - sure ones: `memory allocation of … bytes failed`, `LLVM ERROR: out of
     memory`, `0xc000012d`, `os error 1455`;
   - unsure ones, which code can cause too: `STATUS_STACK_BUFFER_OVERRUN` or
     `0xc0000409`, and `E0463`. They count only when a reading, before the
     run or at the failure, was under the threshold.

   A failed gate with a match gets one more line: this looks like the
   machine's memory, not the code; how much is free; how many processes of
   each kind are alive; ask Nick to close idle sessions, or run again. The
   gate stays failed.
6. One line on it in `run-gates`' *Environment facts*.

Expected size: about 10 production lines for the pin, 150 for the memory.

## Acceptance criteria

- [ ] `cargo xtask assets-pin --check` passes on a branch behind a main
      whose pin moved, and still fails on a branch that moves the pin back
      or to a private branch's commit.
- [ ] CI's step (`--check --base HEAD^1`) passes on the PR.
- [ ] `work-ticket` §2, `run-gates` and AGENTS.md name both commands, in
      that order.
- [ ] With a low reading, `gates` builds with fewer jobs and says so; with
      `CARGO_BUILD_JOBS` set it keeps that value.
- [ ] The gates' output still appears while they run.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`assets_pin.rs`): step 1's case; the branch's own move back fails;
  its own move to a commit that is not on the private `main` fails.
- Unit (`gates/memory.rs`): the jobs for readings around each threshold,
  with no reading and with the user's value; each signature found in a
  sample of output; the unsure ones ignored with plenty of memory; an
  ordinary compiler error matches nothing.
- Unit (`gates/tests.rs`): the summary's memory line.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
