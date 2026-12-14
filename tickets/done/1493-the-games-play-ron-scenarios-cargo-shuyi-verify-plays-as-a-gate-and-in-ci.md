---
id: "1493"
title: "The game's play.ron: scenarios `cargo shuyi verify` plays, as a gate and in CI"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 1493 — The game's play.ron: scenarios `cargo shuyi verify` plays, as a gate and in CI

## Context

Found by the engine pin move of 2026-12-13 (`670e4f93` → `c9b95f1a`, issue #1012), reading engine PR #908 (engine ticket 3475).

The engine now reads a `play.ron` at a game's root: what the game is
(`about`), how it is won and lost (`win`/`lose`, pointers into the
scene), and scenarios. A scenario is steps written as a script writes
them (`act("Confirm")`, `wait(…)`) and values that must hold after them,
at pointers into `run`'s answer. `cargo shuyi verify` plays each scenario
in a fresh headless game and fails on the first expectation that doesn't
hold, naming it, the value found and the frame. `verify --guide` prints
the controls by screen from the keymap. `cargo shuyi check` now reads
`play.ron` too and fails on one that doesn't read.

The pack's `shuyi-gates` skill (copied in at this pin) lists `cargo
shuyi verify` between the tests and `check`, and `shuyi-test` says a
game made before the template had it adds it to CI. The game has no
`play.ron` and runs `verify` nowhere: `crates/xtask/src/gates.rs`'s
`shuyi-checks` gate and `ci.yml`'s shuyi-checks steps have no `verify`.
Engine #911 (3774) gave new games a `play.ron` and an AGENTS.md line
saying an agent reads `verify --guide` first.

## Nick input

None.

## Scope

**In:**
- `play.ron` at the repository root: an `about` line; `win`/`lose` on
  the grid map scene's `/scene/data/outcome` (`docs/engine/README.md`,
  *The session's scenes*); scenarios: the title opens; New game reaches
  the first battle's grid map scene (`/scene/data/turn` exists); one
  cursor move and Confirm on the map.
- `cargo shuyi verify` in `cargo xtask gates`' `shuyi-checks` gate, the
  matching `ci.yml` step and `run-gates`' list of what each gate means.
- A line in `AGENTS.md` or `work-ticket` saying an agent can read `cargo
  shuyi verify --guide` for the controls by screen.

**Out (do not do):**
- Scenarios that need `until` in a scenario (engine 3469): a step
  that would wait on the AI phase uses a `wait` until then.
- Whole-chapter playthroughs: the bots and `cargo xtask playtest` do
  that.

## Implementation steps

1. Read `cargo shuyi docs play.ron` and the pack's `shuyi-test` and
   `shuyi-gates` skills for the format and the gate.
2. Write `play.ron`. Steps name Actions only, never keys (AGENTS.md
   rule 7). Run `cargo shuyi verify` and `cargo shuyi verify --guide`.
3. Add `verify` to `gates.rs`' `shuyi-checks` gate and to `ci.yml`. A
   failure prints the frame's characters and CI's jobs carry the private
   content (ADR-0117): either run the step where no private text reaches
   the public log, or wait for engine 3784 (a private-files run keeps
   its text out of the log). Say which in the PR.
4. Update `run-gates` and the agents' line.

## Acceptance criteria

- [x] `cargo shuyi verify` passes locally and in CI, with at least the
  three scenarios above.
- [x] `cargo xtask gates` runs `verify` in `shuyi-checks`.
- [x] A scenario changed to expect a wrong value fails with its name and
  the frame (checked once by hand, said in the PR).
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `cargo shuyi verify` itself, as a gate.
- Unit: the gates' table test, if `gates.rs` has one for its commands.

## Completion notes

- `play.ron` at the root: `about`; `win`/`lose` as the grid map scene's
  `/scene/data/outcome` (`Victory`/`Defeat`); three scenarios: the title
  opens; New game (Classic, the first familiarity answer, the lead's
  Start, the chapter card, 56 Confirms through the opening scenes)
  reaches the first battle's grid map scene on turn 1, the player's
  phase, no outcome; a cursor move and Confirm on the map pick the unit
  below the lead (`/scene/text` holds its path). Steps name Actions only.
- `cargo shuyi verify` is in `cargo xtask gates`' shuyi-checks gate and a
  step of CI's shuyi-checks job; a test in `gates/tests.rs` checks both.
- Private text and CI's log (step 3): the CI step doesn't wait for engine
  3784 (still open). It writes verify's output to a file in
  `$RUNNER_TEMP`, prints only the lines `play.ron`'s own text makes (each
  scenario's pass/FAIL, the failed expectation, the count), then deletes
  the file. The value found (`/scene/text` is the whole private map) and
  the frame (the opening's lines) never reach the log; locally `cargo
  shuyi verify` shows them.
- Checked by hand: `path (4,13)` changed to `path (4,14)` failed with
  `FAIL  a cursor move and Confirm pick the unit below the lead`, the
  expectation, the value found and the frame, exit 1; restored.
- `run-gates` names the scenarios under shuyi-checks; AGENTS.md has a
  paragraph pointing at `cargo shuyi verify --guide`.
- Deviations: the third scenario starts on the first battle with
  `--battle ch01` instead of after New game, so a change in the opening
  scenes' length fails only the second scenario. The second's Confirm
  count is the scenes' length: a story import that changes it fails
  `verify` on its own PR, and `play.ron`'s comment says how to find the
  new count. A build without the private content has no battles, so
  `verify` needs the content, as CI's shuyi-checks job has.

GDD: no system change.

Nothing for the playtest: tooling only, no rule or look changed.
