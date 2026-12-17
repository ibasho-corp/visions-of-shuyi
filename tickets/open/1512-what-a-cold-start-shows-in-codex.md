---
id: "1512"
title: "What a cold `start` shows in Codex"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1512 — What a cold `start` shows in Codex

## Context

Ticket 1494 checked what a cold MCP `start` does in Claude Code. The
results are in `docs/engine/README.md` (the MCP server's entry):

- the call held for 4 minutes;
- no progress reached the agent;
- a second call sent beside it went out only after it answered.

Codex couldn't be checked: the session had no Codex to run. The engine
reports progress (engine PR #935): a task's `statusMessage`, and
`notifications/progress` to a call that sent `_meta.progressToken`. It
answers a client without tasks only when the call ends, and meanwhile
answers its other requests.

## Nick input

None.

## Scope

**In:**
- In a Codex session in a fresh worktree, run one cold `start`. Record
  whether Codex sends a `progressToken`, shows the progress, and sends
  a second `shuyi` call beside it. Record the answer's
  `build_seconds` and `cold_build`.
- Add a **Codex** line next to the Claude Code lines in
  `docs/engine/README.md`, replacing the "not checked" line. Change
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
