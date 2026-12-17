---
id: "1511"
title: "A fresh worktree's first `start` fails relinking the tool program its own server runs"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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

- [x] A fresh worktree's first `start` answers with no `SH3005`, seen in
  the PR with its `build_seconds` (2). It answered `cold_build: false`, not
  `true`: the cold build is the forwarded server's own, which `start`
  doesn't measure (ticket 1513).
- [x] The two passages no longer say to call `start` again.
- [x] The ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- A test of the build step if the fix is in the game's code. The engine's
  own tests if the fix is in the engine.

## Completion notes

**Cause.** `crates/content/build.rs` (`watch_content`) makes the empty
`assets-private/` folder when there is no private checkout, so cargo
isn't left watching a missing path. It made the folder during its own
run, after cargo had stamped the run's start, so the folder was newer
than the run. The next build ran the script again, rebuilt `trpg-content`
and everything on it, and relinked `target\debug\trpg-tools.exe`. In a
forwarded `start`, that next build is the session's, right after the
worktree's own server (`cargo shuyi mcp`) had started from that exe. The
third build was fresh, which is why calling `start` again worked, and
`cargo shuyi private-assets` first made the folder exist before any
build. Nothing in the engine: the forwarding and the session run the same
`cargo run -q -p trpg-tools`. The cargo variables the forwarding doesn't
clear (`CARGO_PKG_*`, engine 3932's finding) changed no unit here.

**Seen.** A fresh worktree with the bug: the exe was written at 13:59:23
by the server's build, the server started from it, and the session's
build wrote it again at 13:59:50, compiling `trpg-content`'s build script,
`trpg-content`, `-ui`, `-bots`, `-writer` and `-tools` (25 s). That time
Windows let the replace through; in 1494 it refused (`Access is
denied`). Built by hand: build 1 makes the folder, build 2 compiles
`trpg-content` again with nothing changed, build 3 is fresh.

**Fix.** `crates/content/src/watched_folder.rs`: `make_dated` makes the
folder dated 2000-01-01, before any build. A clone into it dates it then,
so the watch still sees `private-assets`. Its tests are
`tests/it/watched_folder.rs`. With it, build 2 is fresh (0.26 s). A fresh
worktree's first forwarded `start` built the exe once (14:13:14) and
answered `ok`, `build_seconds` 2, `cold_build` false; the call held 5m 45s.

**Who fails.** A session in another folder and a session opened in the
new worktree both reach the worktree through the main checkout's server
here: this session, opened in its own worktree, had its first `docs` call
forwarded to the worktree's server. Both took the same path and the same
fix.

**Deviations.** The acceptance criterion asked for `cold_build: true`. A
forwarded call's cold build is the worktree server's own, which `start`
doesn't count, so it reads false. Follow-up 1513 (an engine change, with
Nick's OK).

**Harness problems.** The machine's commit memory was used up (1.3 GB free
of 73 GB, about 129 Claude processes holding 37 GB). Every cold build
crashed `rustc` (`memory allocation failed`, `0xc0000409`) until Nick
closed idle sessions. The probes ran with `[build] jobs = 4` in their
own throwaway config.

GDD: no system change.

Nothing for the playtest: tooling only.
