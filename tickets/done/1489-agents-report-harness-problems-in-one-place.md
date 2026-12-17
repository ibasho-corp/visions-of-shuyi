---
id: "1489"
title: "Agents report harness problems in one place: a rule, a PR-body line, and a ticket when it recurs"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 1489 — Agents report harness problems in one place: a rule, a PR-body line, and a ticket when it recurs

## Context

Sessions in this repository often run with nobody watching: Auto-fix is
on for every PR, and ticket sessions run in their own worktrees. When
the environment is broken (no access to the private repository, the
`shuyi` MCP server's "Connection closed", a held `trpg-tools.exe`, `gh`
not logged in, a hook that fails, an instruction that contradicts the
code), nothing says where to write it down. A few skills have one-off
lines for one case each:

- `work-ticket:104-105`: "Without access it fails and the game builds on
  the public files: say so in the PR."
- `work-ticket:112-113`: "If this command fails, carry on: it never
  blocks the ticket." (`clean-merged-targets`)
- `work-ticket:211-212`: "Without access to the private repository, say
  so in the PR and file a ticket for the GDD update."
- `work-ticket:374-376`: "if a gate is genuinely wrong, write a ticket
  about it and explain in the PR."
- `engine-pin` step 8 (`.claude/skills/engine-pin/SKILL.md:203-208`)
  lists the PR body's lines, with no place for an environment problem
  (its step 3 runs `cargo shuyi mcp --ready`, which can fail).

Everything else is worked around silently, retried, or kept only in
one person's memory, so the next session meets the same problem. The
harness audit of 2026-12-13 raised this (finding M23 of its merged
report; first-pass leads A12, B11, D1; the harness-audit playbook's
*Worth adding: a way to report a broken task or environment*). The
audit's form was a new `cargo xtask harness-report` command appending to
one `harness`-labelled issue; this ticket does the lighter form first:
a rule, one PR-body line, and a ticket when the problem recurs.

## Nick input

None (process; technical).

## Scope

**In:**
- `AGENTS.md`, one new hard rule after rule 11. Proposed text:
  "12. **Report a harness problem; don't loop on it.** When the
  environment or tooling is broken (missing access, a tool, hook or MCP
  server that fails or hangs, an instruction that contradicts the code),
  work around it if that is safe, add it to a `Harness problems:` line
  in the PR body (what failed, the command, what you did instead; never
  a secret or a file's contents), and carry on with the work that
  doesn't depend on it. If it will recur, or a `Harness problems:` line
  of an earlier PR already names it, file a ticket (`write-ticket`)."
- `.github/pull_request_template.md`: a `## Harness problems` section,
  "None" by default.
- `work-ticket`: the four one-off lines above point at rule 12 instead
  of each naming its own route ("say so in the PR" becomes "a
  `Harness problems:` line (rule 12)"); the GDD case keeps its own
  follow-up ticket, since that ticket is the work itself, not a
  harness fix. §6's PR body list names the line ("when there is one").
- `engine-pin` step 8: the PR body names the line when there is one.
- `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`.

**Out (do not do):**
- A `cargo xtask harness-report` command or a `harness` GitHub issue
  (the audit's heavier form). If the PR-body lines turn out to be missed,
  a later ticket can add it.
- The retro skill's per-agent "couldn't read" field (audit lead C10): a
  separate change to `retro`.
- Fixing any of the problems named above.
- `.claude/skills/shuyi-*` (the engine's pack).

## Implementation steps

1. Add rule 12 and the template section.
2. Edit the four `work-ticket` lines and §6, and `engine-pin` step 8.
3. Run the sync script and `cargo xtask gates --fast`.

Either order with 1485, 1486 and 1492 (they edit other parts of
`AGENTS.md`). 1490 restructures `work-ticket` and is blocked by this
ticket, so it keeps these pointers.

## Acceptance criteria

- [x] `AGENTS.md` has rule 12 as above (or shorter, with the same
      parts: work around, the PR-body line, no secrets, a ticket when it
      recurs).
- [x] `grep -n "Harness problems" .github/pull_request_template.md
      .claude/skills/work-ticket/SKILL.md .claude/skills/engine-pin/SKILL.md`
      finds each file.
- [x] `work-ticket` has no "say so in the PR" left for an environment
      failure.
- [x] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates (docs only).

## Completion notes

- `AGENTS.md` rule 12 as proposed: work around a broken environment
  when safe, a `Harness problems:` line in the PR body (what failed, the
  command, what was done instead; no secrets or file contents), carry
  on, and a ticket when it recurs.
- `.github/pull_request_template.md`: a `## Harness problems` section,
  "None" by default.
- `work-ticket`: the private-assets, `clean-merged-targets`, GDD and
  wrong-gate lines point at rule 12; the GDD case keeps its own
  follow-up ticket; §6's PR body list names the line.
- `engine-pin` step 8 names the line, with step 3's `mcp --ready` as
  an example. Its step-5 "say so in the PR" (an engine fix not yet on
  `main`) is not an environment failure and stays.
- Loaders synced; `-Check` passes.

GDD: no system change.

Nothing for the playtest: process docs only.
