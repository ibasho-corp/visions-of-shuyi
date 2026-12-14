---
id: "1493"
title: "The game's play.ron: scenarios `cargo shuyi verify` plays, as a gate and in CI"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] `cargo shuyi verify` passes locally and in CI, with at least the
  three scenarios above.
- [ ] `cargo xtask gates` runs `verify` in `shuyi-checks`.
- [ ] A scenario changed to expect a wrong value fails with its name and
  the frame (checked once by hand, said in the PR).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `cargo shuyi verify` itself, as a gate.
- Unit: the gates' table test, if `gates.rs` has one for its commands.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
