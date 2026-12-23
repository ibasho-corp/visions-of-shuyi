---
id: "1513"
title: "The docs say that a forwarded `start` answers its wait as `server_seconds`"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1513 — The docs say that a forwarded `start` answers its wait as `server_seconds`

## Context

Found by ticket 1511 (2026-12-14). The main checkout's MCP server passes a
call for another worktree to that worktree's own server (`cargo shuyi mcp`
started there). That server first builds the game's tool program, and only
then does `start` run its own build, the one `build_seconds` and
`cold_build` measure. So a fresh worktree's first `start` held the call for
5m 45s and answered `build_seconds` 2 and `cold_build` false: an agent
couldn't tell that it had been a cold build.

The engine's part is done by engine 4001, in the pin since 2026-12-15: a
forwarded `start` that waited for its server also answers
`server_seconds`, how long that server took to its first answer, its own
build included. `build_seconds` and `cold_build` still don't count it, and
nothing reports the server's coldness: it is read from the time. A server
already built takes a second or two; minutes mean it was built. (The
engine's `docs/contract.md` has the field's description.)

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): only the game's docs
are left. Two passages still say that the wait isn't counted, and never name
`server_seconds`:

- `docs/engine/README.md`, the MCP server's entry, the bullet *That cold
  `start` failed*: its last sentence ("…which `build_seconds` doesn't
  count");
- `.claude/skills/work-ticket/SKILL.md` §4: the sentence that starts "A call
  for another worktree first builds that worktree's own server".

## Nick input

None.

## Scope

**In:**
- Both passages name `server_seconds` and say how to read it.

**Out (do not do):**
- Any engine change.
- The relink failure itself (1511, done).
- The harness's progress display (1494) and Codex (1512).

## Implementation steps

1. Make a fresh worktree (`git worktree add --detach <folder> HEAD`). From
   a session whose MCP server runs in another checkout, call `start` with
   `project` set to that folder. The call holds for minutes. Keep the
   answer's `server_seconds`, `build_seconds` and `cold_build`.
2. Rewrite the two passages: a forwarded `start` answers `server_seconds`;
   minutes there mean a cold build, whatever `cold_build` says.
3. Run `pwsh -File scripts/sync-agent-skills.ps1 -Check`. Remove the
   worktree you made.

## Acceptance criteria

- [ ] A fresh worktree's first forwarded `start` answers `server_seconds`,
      quoted in the PR.
- [ ] `docs/engine/README.md`'s MCP entry and `work-ticket` §4 name
      `server_seconds`, and say that minutes there mean a cold build
      whatever `cold_build` says.
- [ ] All gates in the `run-gates` skill pass. (No game system changes, so
      no GDD part.)

## Tests required

- None beyond the gates: docs only.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
