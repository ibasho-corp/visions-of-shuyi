---
id: "1494"
title: "Agents' session notes: step until the game's scene says so, and what a long `start` shows"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] The worked `until` example in `docs/engine/README.md` runs as
  written (said in the PR, with its answer).
- [ ] The cold-`start` passages say what the harnesses do now, each with
  what was seen.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates: docs only.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
