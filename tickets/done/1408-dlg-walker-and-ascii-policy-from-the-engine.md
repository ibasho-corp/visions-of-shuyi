---
id: "1408"
title: "The .dlg checks on the engine's step walker and its ASCII text policy"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 1408 — The `.dlg` checks on the engine's walker and ASCII policy

## Context

The third engine-friction sweep (1397, `docs/engine/friction.md`) found
two pieces of engine-shaped code in `crates/content/src`:
- the same recursion over a scene's steps and their lines (zip `steps`
  with `lines.steps`, `blocks.next()`, recurse into replies and `@if`
  branches) in five files: `dialogue/deaths.rs`, `openings.rs`,
  `presence.rs`, `setting.rs`, `stand_in.rs` (plus a mutable copy over
  the text in `stand_in.rs`);
- ADR-0045's plain-ASCII rule, done by removing the engine's
  control-character errors by their wording in `dialogue.rs`
  `parse_dlg`, then a pass whose table copies the engine's
  `ascii_spelling` (`not_ascii`), which also needs its own
  `scripts_from_sources` and an `AsciiDlg` format (`formats.rs`).

Engine ticket 2289 adds `ParsedScene::walk`, `Scene::texts_mut` and a
`TextChars::Ascii` policy on `DialogueLimits`. Each item it replaces is
marked `// engine-friction: engine#2289, moves (game 1408 deletes it)`.

2026-12-01 (pin move `4a7b556f` → `81ff016f`, engine #763, engine
2140): a scene has a second kind of `@if` block, `Step::IfTest`, and
each walk took it beside `If`. The pin PR also added a sixth walk,
`story_steps` in `dialogue.rs`, that finds `@set` and `@if <test>` lines
for `parse_dlg` to refuse (ADR-0055; ticket 0780 decides whether the
game takes them). Engine 2289's text names `Choice` options and `If`
branches: check that its `walk` visits `IfTest` parts too (the engine's
own `Step`, so it should), and move `story_steps` onto it; the refusal
itself stays the game's until 0780 says otherwise.

## Nick input

None.

## Scope

**In:**
- ~~Move the pin past engine 2289 if it isn't (`engine-change` §7).~~
  (done by the pin move of 2026-12-04)
- The five checks on `walk`; `stand_in`'s text pass on `texts_mut`.
- The game's limits choose `TextChars::Ascii`; `not_ascii`, the
  `retain` on the message, `AsciiDlg` and the game's
  `scripts_from_sources` go, `Dlg<Stage>` is registered instead.
- ADR-0045 gets a line saying the engine enforces the rule now.

**Out (do not do):**
- What each check decides (deaths, openings, presence, setting, stand-in
  rules): it stays.
- Changing any script (dialogue writing is paused; only the check moves).

## Implementation steps

1. Estimate: about 200 lines removed, 30 added.
2. ~~Move the pin if needed.~~ (done by the pin move of 2026-12-04)
3. The policy first: the content tests' error messages may change
   wording (the engine's), which is allowed when the line and column
   stay; update their expected text.
4. The five walkers, one at a time, with the dialogue tests after each.

## Acceptance criteria

- [x] `grep -n "engine#2289" crates/` finds nothing.
- [x] A script with `’` still fails the content check at its line and
      column, suggesting `'` (a content test).
- [x] The dialogue checks' tests pass with the same errors at the same
      lines.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The existing dialogue and content tests; one test of the ASCII rule
  through the engine's policy.

## Completion notes

- **The policy**: `dialogue::LIMITS` choose `TextChars::Ascii`; the
  engine's parser now reports a non-ASCII character of a script's text at
  its line and column, suggesting its ASCII spelling. `not_ascii`, the
  `retain` on the control-character message and `AsciiDlg` are gone;
  `formats.rs` registers the engine's `Dlg<Stage>` with the same policy.
  Every error kept its line and column; only the wording is the engine's
  (`'’' (U+2019) in dialogue text isn't plain ASCII; write ' instead`,
  and a tab is now the engine's control-character error). The engine
  checks a script's text (speech, narration, replies, captions,
  directions), not every line but a comment as `not_ascii` did; a
  non-ASCII id or directive argument still fails as a bad id or argument.
  New test: `the_registry_reads_scripts_as_plain_ascii_and_refuses_story_lines`.
- **The walks**: deaths, openings, presence, setting (its directives and
  its top-level `@opening` lines) and `story_steps` (now `refused`) are
  on `ParsedScene::walk`, which visits `IfTest` parts too; stand-ins'
  text pass is on `Scene::texts_mut`.
- **Deviation: the game's `scripts_from_sources` and `parse_dlg` stay**,
  thinner. The refusal of `@var`, `@set` and `@if <test>` stays the
  game's until 0780 (this ticket's Context), and the engine's
  `scripts_from_sources` neither refuses them nor takes the stand-ins
  out (`stand_in::take`), and returns the engine's `Scripts`. So the
  game's parses with the engine's `parse_dlg_file_with` and the
  refusal moved into `ScriptsLoad::of`, which every load path goes
  through (the registry's files, `scripts_from_sources`, the preview's
  check, the writer's `story-check`); `parse_dlg` (the tests' entry)
  adds it too.
- **Engine friction**: estimate 30 added, measured 146 added, net −181:
  a refactor, no ratio. Two workarounds (signals), both engine
  ergonomics, shipped and marked `engine-friction: 1475`: `StepAt` doesn't
  say which part of an `@if` a step is in (presence compares each step's
  line with the `@else`'s first step), and `Scene::texts_mut` visits
  captions with no way to tell them from lines (stand-ins tell a line by
  its text's address; new test
  `a_caption_takes_no_stand_in_from_the_lines_around_it`). Follow-up
  ticket 1475; its engine ticket waits on Nick's OK.

### For the Act 1 playtest (1064)

Nothing for the playtest: the checks moved, what they decide did not,
and no script changed.
