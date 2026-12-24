---
id: "1227"
title: "The Playdate's facts from the engine's built-in profile: drop the game's copy of targets/playdate.ron"
type: infra
milestone: "Engine: carve"
model: haiku-4.5 / gpt-6-luna
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1227 — The Playdate's facts from the engine's built-in profile

## Context

From the game/engine boundary audit of 2026-11-03. 1200 gave the game's
own Playdate front end its target facts from
`crates/ui/src/playdate_target.ron`, a copy of the engine's
`targets/playdate.ron` (identical bar its comments), because the game
can't `include_str!` a file of a git dependency.
`crates/ui/src/platform.rs` (`playdate_facts`, 12 production lines)
parses it, and `the_playdates_facts_are_the_engines`
(`crates/tools/src/game_tools/tests.rs`) exists only to keep the copy
equal to the engine's at the pin.
[engine#3091](https://github.com/ibasho-corp/shuyi-engine/blob/main/tickets/open/3091-built-in-target-profiles-readable-from-no-std.md)
asked for `shuyi_assets::target::builtin(id)` and
`shuyi_ui::PlatformFacts::builtin(id)`, readable from `no_std`.

**Unblocked by the pin move of 2026-12-24** (`d71b3ed3`, engine PR #1135,
engine 4247): it moved the engine's profiles into `shuyi-assets` and added
`target::builtin(id)`, so the copy can go now. `PlatformFacts::builtin`
isn't there (engine#3091 is still open), and this ticket doesn't wait for
it: `playdate_facts` stays as a few lines over `target::builtin`, so its
callers don't change. The game's own `targets/playdate.ron` (ticket 0140),
which the tools and the bench read, is another file and stays.

Users of `playdate_facts`: `crates/playdate/src/start.rs:27`,
`crates/ui/tests/it/playdate.rs:41`, `crates/tools/src/game_tools.rs:332`
and the test above.

**Either order with 1170** (the Playdate front end on the engine's
backend, which rewrites `crates/playdate/src/start.rs`): if 1170 is
done, its start may take the facts from the engine's backend already;
keep `playdate_facts` for whatever call of it is left, and delete it if
none is. If not, nothing changes in `start.rs`.

## Nick input

None.

## Scope

**In:**
- ~~Move the pin past engine#3091~~ (done by the pin move of 2026-12-24,
  engine PR #1135).
- Delete `crates/ui/src/playdate_target.ron`; `playdate_facts` in
  `crates/ui/src/platform.rs` reads `shuyi_assets::target::builtin("playdate")`.
- Delete `the_playdates_facts_are_the_engines`; keep `engine_facts`,
  which other tests use.
- Delete both `engine-friction: engine#3091` markers (`platform.rs` and
  `crates/tools/src/game_tools/tests.rs`).
- The ticket and doc lines that name `playdate_target.ron`
  (`grep -rn playdate_target docs crates`).

**Out (do not do):**
- Any other target's facts, or the PC backend's (the engine's).
- 1170's port of the front end.

## Implementation steps

1. ~~**Pin** past engine#3091.~~ Done by the pin move of 2026-12-24.
2. In `playdate_facts`, replace `TargetProfile::from_source(…)` and
   `PLAYDATE_PROFILE` with `shuyi_assets::target::builtin("playdate")`; its
   error is the same `Vec<ContentError>`, so the function's type stays.
3. Delete the copied file, the test and the two markers.
4. **Measure** with `cargo xtask code-lines`: about 5 production lines
   and 41 lines of data removed.

## Acceptance criteria

- [ ] `grep -rn "playdate_target\|engine#3091" crates` finds nothing.
- [ ] The Playdate tests in `crates/ui/tests/it/playdate.rs` pass
      unchanged.
- [ ] All gates in the `run-gates` skill pass, including the CI
      `playdate` and no-std builds.

## Tests required

- Integration: the existing Playdate host tests and the xtask
  `the_title_and_options_follow_the_targets_facts`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
