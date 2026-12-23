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
ADR-0055 (`refused` in `crates/content/src/dialogue.rs`, called from
`parse_dlg` and `ScriptsLoad::of`); this ticket lifts it.

Amended 2026-12-22 (full audit): the refusal's function name, the
declarations `Scripts::with` drops, a save step that keeps players' saves,
the camp's scenes, the test world's undeclared names, and an acceptance
search that can fail. 1074 no longer waits for this ticket.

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

1. **The campaign keeps a `StoryState`.** `Campaign` gets a field
   `story: StoryState`, left out of the save while it has no variable and
   empty when a save has none, as `battles_won` is
   (`#[serde(default, skip_serializing_if = ...)]`). `SAVE_VERSION` stays
   2: nothing migrates saves, so raising it would refuse every save made so
   far (ADR-0039), and only tests and the debug menu ever set a flag, so
   there is nothing to carry over. Leave the `flags` field in the struct,
   so the golden saves (`crates/core/tests/it/save_format.rs`) still read and write back the
   same, with a comment that nothing reads it and that the next
   `SAVE_VERSION` drops it. A new campaign starts from the declarations'
   defaults (`decls.start()`). After loading,
   `story.reconcile(&decls)` (engine 2174, PR #843,
   in the pin since 2026-12-11) adds each variable declared since at its
   default, resets one whose declared type changed, and drops one no
   longer declared; a non-empty `Reconciled` is logged with its
   `Display`.
2. **Scenes keep their declarations.** `parse_dlg` keeps what
   `engine::parse_dlg_file` already reads; the pin move's refusal goes
   (`refused` and its two calls, in `parse_dlg` and `ScriptsLoad::of`,
   about 40 lines removed, with the tests that expect its error changed on
   purpose). The game's `Scripts` gets a `story` field: `Scripts::with`
   keeps only `table` and `parsed` of the engine's `Scripts` and drops its
   `story` today. The
   content's `StoryDecls` (`scripts.story`) is built with the rest of the
   content, and a name declared twice with two defaults is a content
   error naming both files.
3. **Scenes play over the story.** `DialoguePlayer::with_story` in
   `crates/ui/src/dialogue.rs` and `crates/ui/src/cinematic/talk.rs`;
   when a scene ends its `story_changes()` go to the campaign through one
   method of `Campaign` that calls `story.apply` (beside `dies_in_scene`;
   the battle's `Command` has no part in it). Two places play them: the
   flow (`FlowScreen::play`, `crates/ui/src/flow.rs`) and the camp, for
   camp events and supports (`watch`, `crates/ui/src/screens/camp.rs`). A
   scene in battle sets nothing in the campaign until the battle is won
   (losing, restarting and rewinding undo it, as for recruits).
4. **Camp events and world map places read it.** `CampEvent.flags` and
   `NodeCondition::Flag` test the declared booleans; a name not declared,
   or not a boolean, is a content error with its file. In the same commit as
   the check, or every debug and test build stops loading its content:
   - `assets-test/worldmaps/test_world.ron` uses `test_skirmishes` and
     `test_delve`, which nothing declares: add `@var $test_skirmishes false`
     and `@var $test_delve false` to `assets-test/dialogue/test_world.dlg`.
     Check that both are declared too in a build with the private content
     laid over it (`assets-private/content/` checked out).
   - What sets a flag for a camp event or a place sets the story variable
     instead (`campaign.flags.insert` today): `FlowScreen::test_world_map`
     (`crates/ui/src/flow.rs`), the tests of `flow`, `screens/world_map` and
     `crates/tools/src/game_tools`, and `core`'s `camp`, `campaign` and
     `worldmap` tests. The save tests keep `flags` (step 1).
   - `Flag("anything")` in `crates/content/src/worldmap/tests.rs` and the
     flag `f` in `crates/content/src/camp/tests.rs` get a declaration, or
     become the undeclared-name error cases of the acceptance criteria.

   Consider letting both take a test string (`Test::parse`), so a place can
   need `$ch2_houses >= 4`; take it if it costs under about 40 lines, else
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
- [ ] A save from before this ticket loads, with every variable at its
      default (test); the golden saves and `SAVE_VERSION` are unchanged; a
      save with variables set reads back the same.
- [ ] A camp event and a world map place appear only once their variable
      is set (tests); an undeclared name is a content error.
- [ ] The debug menu's test world map still opens its skirmishes, and its
      delve once `$test_delve` is set (tests).
- [ ] A won test battle with a village sets its houses-standing variable;
      a lost or restarted one sets nothing (tests).
- [ ] `@var`, `@set` and `@if <test>` no longer give the ADR-0055 error;
      the refusal code is gone (`git grep -n "isn't read by this game"
      crates` finds nothing).
- [ ] ADR-0055 amended; `assets/dialogue/README.md` and the private
      cheat sheet and guide updated (pin file added).
- [ ] The GDD's *What the story remembers* (`assets-private/gdd/`, part 02)
      no longer says that it isn't built (AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a save without `story`, and one with it; content errors for an
  undeclared
  or wrongly typed name in a camp event, a place and a battle file.
- Property: a scene's `story_changes()` applied twice leave the same
  state as once (`apply` is idempotent for `@set` of literals).
- Snapshot / integration: a reply remembered across two scenes in the
  flow, and one picked in a camp event; a battle win setting its variables; a camp event appearing.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
