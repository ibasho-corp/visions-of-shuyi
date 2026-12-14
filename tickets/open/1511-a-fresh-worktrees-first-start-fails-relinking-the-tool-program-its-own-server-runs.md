---
id: "1511"
title: "A fresh worktree's first `start` fails relinking the tool program its own server runs"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1511 — A fresh worktree's first `start` fails relinking the tool program its own server runs

## Context

Found by ticket 1494 (2026-12-14, Claude Code 2.1.345 in the desktop app).
Claude Code runs the main checkout's MCP server (`cargo shuyi mcp`). It
passes a call for another project folder to that folder's own server: a
`cargo shuyi mcp` started in the folder, running its
`target\debug\trpg-tools.exe`. Ticket 1494 called `start` with
`project` set to a worktree just made by `git worktree add`, with no
`target/` yet. The call built for 4m 6s and then failed:

```
SH3005: the game's tool program stopped before it answered (exit code 101):
error: failed to remove file `...\t1494-cold-probe\target\debug\trpg-tools.exe`
Caused by: Access is denied. (os error 5)
```

At that moment that worktree's own server (`trpg-tools.exe shuyi mcp`,
child of the main checkout's server) was running from that exe. Windows
can't replace a running exe. The same `start` called again answered in
7 seconds (`cold_build` false). It was seen once. A worktree whose tool
program was already built by `cargo shuyi private-assets` started warm
with no failure.

`docs/engine/README.md` and `work-ticket` §4 tell agents to call `start`
again when this happens (1494).

## Nick input

None.

## Scope

**In:**
- Reproduce: a new worktree with no `target/`, then a `start` on it from
  a session in another folder, and a session opened in the new worktree
  itself. Record which of them fail.
- Find which build replaces `trpg-tools.exe` after that folder's server
  started from it. Compare the forwarding's build with the session's,
  their features and environment.
- Fix it where it lives. In the game, that is `crates/tools`, its
  `shuyi.ron` or `.mcp.json`. In the engine, it is the forwarding or the
  session's build, through the `engine-change` skill with Nick's OK
  before an engine ticket or PR.
- Drop the "call it again" sentence from `docs/engine/README.md` and
  `work-ticket` §4 once the fix has landed.

**Out (do not do):**
- Other session tools, and the progress the harness shows (ticket 1494).

## Implementation steps

1. Reproduce with `git worktree add --detach <new folder> HEAD` and a
   `start` with `project` on it. Watch `Get-Process trpg-tools`, each
   process's path and parent.
2. Read the session's build in the engine at the pin
   (`cargo shuyi docs "start build tool program"`, then the source with
   `cargo xtask engine`).
3. Fix it, test it, and update the two passages.

## Acceptance criteria

- [ ] A fresh worktree's first `start` answers with `cold_build: true` and
  no `SH3005`, seen in the PR with its `build_seconds`.
- [ ] The two passages no longer say to call `start` again.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- A test of the build step if the fix is in the game's code. The engine's
  own tests if the fix is in the engine.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
