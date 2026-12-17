---
id: "1494"
title: "Agents' session notes: step until the game's scene says so, and what a long `start` shows"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 1494 — Agents' session notes: step until the game's scene says so, and what a long `start` shows

## Context

Found by the engine pin move of 2026-12-13 (`670e4f93` → `c9b95f1a`, issue #1012), reading engine PR #929 (engine ticket 3790). Also engine PR #935 (engine ticket 3785).

#929: a session's `step` takes `until: { path, equals }` and
`max_frames`, and runs frames until that value of the scene matches,
answering `until` (`met`, `frame`). Agents checking a change through
`start`/`step`/`scene` today guess a `wait`.

#935: the MCP server's long tools report progress (a task's
`statusMessage`; `notifications/progress` for a call that sent
`_meta.progressToken`), and such a call from a client without tasks is
answered when it ends while the server answers other requests. `start`
answers `build_seconds` and `cold_build`. `docs/engine/README.md`
(lines 83-89) and `.claude/skills/work-ticket/SKILL.md` §4 say a cold
`start` holds the call about two minutes and Claude Code sends no other
`shuyi` call until it answers, since the server answered early only to a
tasks client (ticket 1394).

## Nick input

None.

## Scope

**In:**
- `docs/engine/README.md` *The session's scenes* and `work-ticket` §4:
  wait on the game's own scene values with `until` (grid map `/phase`
  and `/outcome`, world map `/walking`) instead of a guessed `wait`,
  with one worked example on the game's data.
- Check in a fresh worktree whether Claude Code (and Codex) send a
  `progressToken`, show the progress, and send a second call beside a
  cold `start`; rewrite the two passages on the cold `start` from what
  you see, and name `build_seconds`/`cold_build` as how to tell a cold
  build from a warm one.

**Out (do not do):**
- Code: the game's scene is hand-built JSON
  (`crates/tools/src/game_tools/scene.rs`); this ticket only checks
  that the pointers it names are the ones `until` reads.

## Implementation steps

1. Start a session on the game, `step` with `until` on `/phase` after
   an end of turn, and note the answer.
2. Start a cold `start` in a fresh worktree, watch what the harness
   shows, and try a second call beside it.
3. Rewrite the passages.

## Acceptance criteria

- [x] The worked `until` example in `docs/engine/README.md` runs as
  written (said in the PR, with its answer).
- [x] The cold-`start` passages say what the harnesses do now, each with
  what was seen.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates: docs only.

## Completion notes

Done 2026-12-14, in Claude Code 2.1.345 (desktop app).

- **`until`, step 1.** `start` with `--battle side_company_ledger`, then
  `step` with `act` `EndTurn` and `Confirm`, `until` `/phase` = `"Player"`
  and `max_frames` 3600. It answered `until: { met: true, frame: 964 }`,
  turn 2. Then `until` `/outcome` = `"Victory"` with `max_frames` 60
  answered `{ met: false, frame: 1024 }` (still `ok`). The pointers
  `/phase`, `/outcome`, `/turn` (grid map) and `/walking` (world map) are
  the ones `crates/tools/src/game_tools/scene.rs` writes. The values
  serialize as `Phase` and `Outcome` in `crates/core/src/battle.rs`.
  `docs/engine/README.md` *The session's scenes* has the example as run.
- **Cold `start`, step 2.** It ran on a throwaway `git worktree add`
  with no `target/`, passed as `project`, and was removed afterward.
  The call held 4m 6s and the agent saw nothing until it answered.
  Claude Code's MCP log (`mcp-logs-shuyi`) has only its own "still
  running (Ns elapsed)" line every 30 s, and no progress line. A `docs`
  call in the same message went out at 06:13:03.7Z, just after `start`
  answered (sent 06:08:57.5Z, 246 s). The cold `start` then failed with
  `SH3005`: the worktree's own MCP server (a child of the main
  checkout's) was running from `trpg-tools.exe` while the build tried to
  replace it. Calling it again answered in 7 s (`cold_build` false).
  Follow-up: 1511.
- **Warm starts.** In this worktree, after `cargo shuyi private-assets`
  had built the tool program, `start` answered with `build_seconds` 26 and
  `cold_build` false, and 3 s later on. The docs now say so.
- **Deviation.** Codex was not checked: it isn't installed on the
  machine this session ran on. Follow-up: 1512. Whether Claude Code sends
  a `progressToken` couldn't be seen directly. What was seen is that no
  progress reached the agent or Claude Code's MCP log, and the docs say
  only that.
- **Passages rewritten.** The MCP server's entry in
  `docs/engine/README.md` (what was seen, with `build_seconds` and
  `cold_build` as how to tell cold from warm), a new `until` paragraph
  under *The session's scenes*, and `work-ticket` §4.

Follow-up tickets: 1511 (a fresh worktree's first `start` fails with
`SH3005`), 1512 (the same check in Codex).

GDD: no system change.
