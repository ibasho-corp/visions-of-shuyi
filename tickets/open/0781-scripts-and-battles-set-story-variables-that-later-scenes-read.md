---
id: "0781"
title: "Scripts and battles set story variables that later scenes read"
type: feature
milestone: M6 Story & dialogue
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0780"]
nick_input: none
completed:
---

# 0781 — Scripts and battles set story variables that later scenes read

## Context

0780 (2026-12-01) decided that the story remembers
(`docs/design/battle-scenes-and-recruitment.md`, *What the story
remembers*):

- a reply the player picks in any scene can be remembered and read by a
  later scene, a camp event's condition or a world map place's
  condition, with an impact from one line to a whole side quest (left to
  the writer);
- a **won** battle remembers what it already tracks: how many of a
  village's houses stood, whether an optional enemy was beaten, whether a
  boss got away;
- no choice asked in the middle of a battle (deferred), and nothing shown
  to the player but what later scenes say.

The engine's side is done (engine PR #763, engine ticket 2140, in the pin
since 2026-12-01): a `.dlg` file declares story variables
(`@var $met_hedda false`), sets them (`@set $met_hedda = true`) and tests
them (`@if $met_hedda`, `@if hollis and not $paid`), kept in the save as
`shuyi_core::story::StoryState` (the `shuyi-dialogue` skill, *Story
variables*; `cargo shuyi docs StoryState`).

The game has the other half, unused: `Campaign.flags`
(`crates/core/src/campaign.rs`, about line 365, `BTreeMap<String, bool>`,
saved), read by camp events (`CampEvent.flags`, `crates/core/src/camp.rs`,
about line 51) and world map places (`NodeCondition::Flag`,
`crates/core/src/worldmap.rs`, about line 320), and set only by tests and
the debug menu's test world map (`test_skirmishes`,
`crates/ui/src/flow.rs`, about line 425). The pin move of 2026-12-01
made the game refuse `@var`, `@set` and `@if <test>` with an error naming
ADR-0055 (`parse_dlg` and `story_steps` in
`crates/content/src/dialogue.rs`); this ticket lifts it.

## Nick input

None. The design is 0780's. Which scenes set or read which variables is
the hired writer's (0766); no script line is added here. What is left to
judge by playing goes under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- Story variables kept in the campaign and the save, set by scenes and
  read by scenes, camp events and world map places.
- A battle file naming the story variables its result sets.
- ADR-0055 amended, the public format notes and the writer's cheat sheet
  and guide (private) updated.

**Out (do not do):**
- Writing or rewording any dialogue line, or choosing which scenes set
  variables (dialogue writing is paused: 0766, `AGENTS.md` rule 3). Tests
  use test scenes in `assets-test/` or inline strings.
- Choices asked in the middle of a battle (0780 deferred them).
- Anything that shows the player what was remembered (0780: no note, no
  journal).
- A switch per variable in the writer's script preview
  (`trpg-story-preview`): new writer tooling waits for 0773's lane rule;
  file it only if the hired writer or Nick asks. The writer's
  `story-check` needs nothing of its own: it runs the game's checks.
- Any engine change.

## Implementation steps

Expected size: about 330 production lines (about 250 for the scenes,
the save and the checks, judged by 0715's `@if` blocks, which touched the
same files; about 80 for the battle side, judged by the village's rule in
`crates/core/src/battle/village.rs`), about 900 changed lines with tests,
docs and this file.

1. **The campaign keeps a `StoryState`.** `Campaign.flags` becomes
   `story: StoryState`. A save from before reads each old flag `name` as
   the boolean `$name` (ADR-0039: a new `SAVE_VERSION` and its migration
   test). After loading, `story.reconcile(&decls)` (engine 2174, PR #843,
   in the pin since 2026-12-11) adds each variable declared since at its
   default, resets one whose declared type changed, and drops one no
   longer declared; a non-empty `Reconciled` is logged with its
   `Display`.
2. **Scenes keep their declarations.** `parse_dlg` keeps what
   `engine::parse_dlg_file` already reads; the pin move's refusal goes
   (`story_steps` and its `refused` errors, about 40 lines removed). The
   content's `StoryDecls` (`scripts.story`) is built with the rest of the
   content, and a name declared twice with two defaults is a content
   error naming both files.
3. **Scenes play over the story.** `DialoguePlayer::with_story` in
   `crates/ui/src/dialogue.rs` and `crates/ui/src/cinematic/talk.rs`;
   when a scene ends its `story_changes()` go to the campaign as one
   `Command` (ADR-0004: `core` applies them with `story.apply`), where its
   `@dies` are applied (`FlowScreen::play`, `crates/ui/src/flow.rs`). A
   scene in battle sets nothing in the campaign until the battle is won
   (losing, restarting and rewinding undo it, as for recruits).
4. **Camp events and world map places read it.** `CampEvent.flags` and
   `NodeCondition::Flag` test the declared booleans; a name not declared,
   or not a boolean, is a content error with its file. Consider letting
   both take a test string (`Test::parse`), so a place can need
   `$ch2_houses >= 4`; take it if it costs under about 40 lines, else
   note it here.
5. **Battles set variables.** A battle file gets an optional list of what
   its win sets (the agent's format, documented in the battle format's
   `README.md`): the houses still standing in its village (a number
   variable), an enemy unit beaten (a boolean), an enemy unit that got
   away (a boolean, 0069's `Defeat::Retreats`). `Campaign::apply_result`
   sets them. A name not declared, or of the wrong type, is a content
   error.
6. **Docs.** ADR-0055 amended (`@if` takes a test as well as a character
   id; supersede it if the `write-adr` skill says an amendment is too
   big). `assets/dialogue/README.md` documents `@var`, `@set` and
   `@if <test>`. The writer's cheat sheet (*Conditions: there are no
   flags or variables*) and guide (*A choice sets nothing*) in
   `assets-private/story/` say what a reply and a battle can now set,
   through the `content-change` skill (format only, no script lines).
7. Gates (`run-gates`), `cargo xtask code-lines` against the estimate.

## Acceptance criteria

- [ ] A test scene's reply `@set`s a variable and a later scene's
      `@if $var` plays the matching part, through the flow (integration
      test).
- [ ] A save from before this ticket loads with its old flags as `$name`
      booleans (migration test), and the new `SAVE_VERSION` is recorded.
- [ ] A camp event and a world map place appear only once their variable
      is set (tests); an undeclared name is a content error.
- [ ] A won test battle with a village sets its houses-standing variable;
      a lost or restarted one sets nothing (tests).
- [ ] `@var`, `@set` and `@if <test>` no longer give the ADR-0055 error;
      the refusal code is gone (`git grep -n "story_steps"` finds
      nothing).
- [ ] ADR-0055 amended; `assets/dialogue/README.md` and the private
      cheat sheet and guide updated (pin file added).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `StoryState` save migration; content errors for an undeclared
  or wrongly typed name in a camp event, a place and a battle file.
- Property: a scene's `story_changes()` applied twice leave the same
  state as once (`apply` is idempotent for `@set` of literals).
- Snapshot / integration: a reply remembered across two scenes in the
  flow; a battle win setting its variables; a camp event appearing.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
