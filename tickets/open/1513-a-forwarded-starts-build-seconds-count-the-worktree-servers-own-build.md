---
id: "1513"
title: "A forwarded `start`'s `build_seconds` counts the worktree server's own build"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1513 — A forwarded `start`'s `build_seconds` counts the worktree server's own build

## Context

Found by ticket 1511 (2026-12-14). The main checkout's MCP server passes a
call for another worktree to that worktree's own server (`cargo shuyi mcp`
started there; the engine's `crates/cli/src/mcp/forward.rs`). That server
first builds the game's tool program. Then `start` builds it again for the
session (`crates/cli/src/mcp/child.rs`), and only that second build is
measured in `build_seconds` and `cold_build`.

1511's run on a fresh worktree: the call held 5m 45s, nearly all of it
the worktree server's own cold build, and `start` answered
`build_seconds` 2 and `cold_build` false. An agent reading the answer
can't tell that the call was a cold build. 1511's acceptance criterion
("`cold_build: true`") couldn't be met as written for that reason.

The fix is in the engine (the forwarding would hand the forwarded
server's build time and coldness on to the answer, or the answer would
add a field for it). It goes through the `engine-change` skill, with
Nick's OK before an engine ticket or PR.

## Nick input

None (the engine step waits for his OK, as every engine step does).

## Scope

**In:**
- ~~An engine change~~: done by engine 4001 (engine PR #966, Nick's OK
  2026-12-14): a forwarded `start` that waited for its server answers
  `server_seconds` (whole seconds, rounded up, its own build included), a
  field of its own; `build_seconds` and `cold_build` don't count it, and
  coldness is read from the time.
- ~~The pin move that brings it~~ (done by the pin move of 2026-12-15),
  and `docs/engine/README.md`'s MCP entry and `work-ticket` §4 updated
  to read `server_seconds`.

**Out (do not do):**
- The relink failure itself (1511, fixed in `crates/content/build.rs`).
- The harness's progress display (ticket 1494) and Codex (ticket 1512).

## Implementation steps

1. ~~Ask Nick for the engine step~~ (done, 2026-12-14).
2. ~~In the engine, measure the forwarded server's build~~ (done by
   engine 4001: `server_seconds`).
3. ~~Move the pin~~ (done by the pin move of 2026-12-15); update the two
   passages, and check on a fresh worktree
   (`git worktree add --detach <folder> HEAD`, then `start` with
   `project` on it).

## Acceptance criteria

- [ ] A fresh worktree's first forwarded `start` answers with the cold
  build visible (its seconds and coldness), seen in the PR.
- [ ] `docs/engine/README.md`'s MCP entry and `work-ticket` §4 say how to
  read it.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The engine's own tests of the forwarding (`forward/tests.rs`,
  `server/tests`), in the engine PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
