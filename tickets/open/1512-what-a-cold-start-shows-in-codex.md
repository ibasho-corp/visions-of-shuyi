---
id: "1512"
title: "What a cold `start` shows in Codex"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: setup
completed:
---

# 1512 — What a cold `start` shows in Codex

## Context

Ticket 1494 checked what a cold MCP `start` does in Claude Code. The
results are in `docs/engine/README.md` (the MCP server's entry):

- the call held for 4 minutes;
- no progress reached the agent;
- a second call sent beside it went out only after it answered.

**Only a Codex session can work this ticket; a Claude Code session skips
it.** Codex couldn't be checked by 1494: that session had no Codex to run.
Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the Codex desktop app is on Nick's machine now (its package folders are there).
It wasn't started, so whether it is signed in and loads the repository's
`.mcp.json` is unchecked.

The engine reports progress (engine PR #935): a task's `statusMessage`, and
`notifications/progress` to a call that sent `_meta.progressToken`. It
answers a client without tasks only when the call ends, and meanwhile
answers its other requests.

## Nick input

**Setup:** open a Codex chat on a fresh worktree and tell it to work ticket
1512.

## Scope

**In:**
- In a Codex session in a fresh worktree, run one cold `start`. Record
  whether Codex sends a `progressToken`, shows the progress, and sends
  a second `shuyi` call beside it. Record the answer's
  `build_seconds`, `cold_build` and `server_seconds` (how long the
  worktree's own server took to start, its build included; left out when the
  call didn't wait for one).
- Add a **Codex** line next to the Claude Code lines in
  `docs/engine/README.md`, replacing the line that says it was
  not checked because this machine had no Codex to run. Change
  `work-ticket` §4 only if Codex behaves differently.

**Out (do not do):**
- The `SH3005` failure on a fresh worktree's first `start` (ticket 1511).

## Implementation steps

1. Open Codex in a new worktree. Call `start`, and in the same turn a
   `docs` call. Note what Codex shows and when each call answers.
2. Rewrite the line.

## Acceptance criteria

- [ ] `docs/engine/README.md` has a Codex line with the date, the Codex
  version and what was seen.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates: docs only.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
