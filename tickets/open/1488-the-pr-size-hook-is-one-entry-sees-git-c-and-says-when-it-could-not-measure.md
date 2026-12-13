---
id: "1488"
title: The PR-size hook is one entry, sees git -C and git -c, and says when it could not measure
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1488 — The PR-size hook is one entry, sees git -C and git -c, and says when it could not measure

## Context

ADR-0101 added a Claude Code hook that runs `cargo xtask pr-size --hook`
before `git commit`, `git push` and `gh pr create`, and warns past 2,000
and 3,000 changed lines without ever blocking. `work-ticket` §3 tells
the session "a hook runs `pr-size` before each commit, push and PR"
(`.claude/skills/work-ticket/SKILL.md:132`), so silence reads as "this
branch is small". The harness audit of 2026-12-13 (findings M2 and M3
of its merged report, and L2) found two ways silence can mean something
else, plus a settings file that repeats itself:

- **Six entries.** `.claude/settings.json` holds six identical hook
  entries, one per `if` pattern: `Bash(git commit*)`, `Bash(git push*)`,
  `Bash(gh pr create*)` and their three `PowerShell(…)` twins.
- **M2, `git -C` is not seen.** The `if` patterns match only commands
  that start `git commit` or `git push`, and the hook's own check,
  `runs_a_pr_step` (`crates/xtask/src/pr_size.rs:394-405`), looks for
  the word pair `git commit`/`git push`. Agents whose shell resets
  between calls use `git -C <worktree> commit`; `git -c k=v push` and
  `git --no-pager push` are missed the same way.
- **M3, a failed measurement is silent.** `hook_answer`
  (`pr_size.rs:419-442`) turns any git error (an unknown base, a fetch
  that never ran) into `String::new()`, the same answer as a small
  branch. The test at `pr_size.rs:906` pins that:
  `assert_eq!(ask("wt-ticket", "git push", "no-such-ref-0161"), "")`.

What stays (Nick's rules, ADR-0101): the 2,000 and 3,000 thresholds,
warn-only (the hook never blocks a command), and the nudge on every PR
step past the plan (he asked for the repetition). ADR-0101 *Alternatives
considered* rejected a shell-script hook (a second implementation that
would drift, with no tests); the decision stays in Rust.

## Nick input

None (tooling; his thresholds and the warn-only design are unchanged).

## Scope

**In:**
- **One entry.** `.claude/settings.json` gets one PreToolUse entry for
  the pr-size hook instead of six, if Claude Code's hook syntax allows
  one entry that (a) fires on the `git -C`/`git -c` forms and (b) does
  not start `cargo` for every shell command: a `cargo` run waits on the
  build lock while another build runs, and a cold build can take the
  hook's whole 180 seconds (ADR-0101 *Consequences*). Read the current
  hooks documentation first (whether one `if` can hold several patterns
  or a wildcard such as `Bash(git *)`, and whether an entry with no `if`
  can still be cheap). If one entry can't meet both, use the fewest that
  can (for example `Bash(git *)` and `Bash(gh pr create*)` and their
  PowerShell twins), and say why in the Completion notes. Keep
  `timeout` and `statusMessage`. ADR-0101 still describes the hook
  correctly (it runs before a commit, a push and a new PR), so it is not
  edited (accepted ADRs aren't; `work-ticket`, *Don'ts*).
- **M2.** `runs_a_pr_step` skips git's global options before the
  subcommand: `-C <dir>`, `-c <key=value>`, `--git-dir <dir>`,
  `--work-tree <dir>` and `--namespace <name>` take a value; other
  options (`--no-pager`, `--git-dir=<dir>`) don't. Proposed code
  (audit hunk M2a):

  ```rust
  words.iter().enumerate().any(|(i, word)| {
      *word == "git" && matches!(git_subcommand(&words[i + 1..]), Some("commit" | "push"))
  })
  // …
  fn git_subcommand<'a>(rest: &[&'a str]) -> Option<&'a str> {
      let mut words = rest.iter();
      while let Some(word) = words.next() {
          match *word {
              "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace" => {
                  words.next();
              }
              option if option.starts_with('-') => {}
              subcommand => return Some(subcommand),
          }
      }
      None
  }
  ```
- **M3.** A `cwd` outside any repository stays silent; an exempt branch
  (`engine-pin/`, `sonar/`) stays silent; a measurement that fails inside
  a repository answers one non-blocking line through `hook_json`
  (`pr_size.rs:152`). Proposed message: "could not measure this branch
  against {base} ({error}), so its size was not checked; CI's `tickets`
  job measures it on the PR".
- The doc comments of `runs_a_pr_step` and `hook_answer` say what each
  answer means.

**Out (do not do):**
- The thresholds (`PLAN`, `LIMIT`), the warn-only design or the repeated
  nudge (ADR-0101, Nick's).
- The audit's measure items on the cap (MS1): no new numbers.
- Blocking anything.
- **Either order with 1423** (pr-size moves to the engine's
  `shuyi-process`, `engine#3449`): if 1423 has landed and
  `crates/xtask/src/pr_size.rs` is gone, the M2 and M3 fixes are an
  engine change (the `engine-change` skill, with Nick's OK first), and
  this ticket does only the settings part and files the engine ticket.
  If this lands first, 1423 keeps the new tests among the game-only
  cases it ports.

## Implementation steps

1. Read the hooks documentation for the `if` field; decide the entry
   form; edit `.claude/settings.json`.
2. M2: the code and tests in `pr_size.rs` (`only_a_commit_a_push_or_a_new_pr_is_a_pr_step`).
3. M3: `hook_answer` and the test near `pr_size.rs:906`.
4. Hooks load at session start: try the new entry in a fresh headless
   session (`claude -p`) on a scratch branch past 2,000 lines with
   `git -C <worktree> commit`, as ADR-0101 *Consequences* did, and record
   the result.

## Acceptance criteria

- [ ] `.claude/settings.json` has one pr-size hook entry, or the fewest
      that meet (a) and (b), with the reason written down.
- [ ] `runs_a_pr_step` is true for `git -C D:/w/t1 commit -m x`,
      `git -c core.hooksPath=x --no-pager push -u origin HEAD` and
      `git --git-dir=D:/w/.git commit -m x`, and still false for
      `git -C D:/w/t1 status`, `git commit-tree abc` and `gh pr view 641`
      (unit tests).
- [ ] `hook_answer` with an unknown base inside a repository returns one
      `hookSpecificOutput` JSON line containing "could not measure";
      outside a repository and on an exempt branch it returns nothing
      (unit tests).
- [ ] A fresh session's `git -C <worktree> commit` on a branch past
      2,000 lines gets the warning (recorded in the Completion notes).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `runs_a_pr_step` cases above; `hook_answer`'s three silences and
  the new "could not measure" line.
- Manual: one headless session through the real hook.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
