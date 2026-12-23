---
id: "1065"
title: "The act ends: the closing scene, \"Act 1 ends\", and the army carried over"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1065 — The act ends

## Context

Act 1 ends with Chapter 8, "The Last Watch"
(`assets-private/story/outline.md`): after the story battle at Saltmere
Docks and its closing scene comes "*Act 1 ends.*" The scene is written
(0750); the closing scene's id is in `ch08.dlg`'s header
(`assets-private/content/dialogue/`). Act 2 isn't written yet.

What is already built, in `crates/ui/src/flow.rs`:

- `world_won()`: after a story battle whose chapter has no `next`, it
  clears the place, asks "Save your progress?" and sets
  `AfterSave::TheEnd` (0869). The save written there is a world-map save
  of the cleared state.
- `after_save()` then calls `the_end()`, which shows "To be continued"
  (`ToBeContinuedScreen`, `crates/ui/src/screens/game_over.rs`) and goes
  back to the title.
- 1007's act change: winning a map's `final_node` moves the army onto the
  next act's map, if there is one (`Campaign::clear_node`,
  `crates/core/src/worldmap.rs`).

What is missing: no scene can play between the save prompt and the end,
the end has no words of its own for an act, and loading that save goes
through `begin_world()` straight to the world map with the last battle
cleared, as if the act weren't over.

`world-structure.md` (*Continents and acts*): "*the agent's default, Nick
may veto:* the whole army, stock, gold and support progress carry over
to the next act, like one continuous campaign." So the player's Act 1
army must survive the end of the act in a save Act 2 can start from.
The save already holds all of it.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the scope is what
0869 left.

## Nick input

None. No check after merge (Nick, 2026-10-21: he checks only design and
the full Act 1 playtest, 1064); the end of the act is on 1064's
checklist.

## Scope

**In:**
- **Closing scenes:** an optional `closing_scenes` list in the chapter
  file (`crates/content/src/chapter.rs`, beside `victory_scenes`), played
  after the save prompt, saved or not, and before `the_end()`. The
  loader checks that each named scene exists, as it does for the others.
- **The act's card:** when the battle just won is the map's `final_node`,
  the end says "Act 1 ends" (the words from the language pack, the number
  from the map's `act`) on today's "To be continued" screen, then the
  title. No new art. The last built chapter of an unfinished act still
  says "To be continued".
- **Loading the save of a finished act:** `begin_world()` shows the act's
  card and returns to the title when the act is complete and the
  campaign's chapter has no `next`. Once Act 2's first chapter exists
  (`next` is set), the same save starts it with the whole army, stock,
  gold and support points.
- **"Act complete" is derived, not stored.** Try first to tell it from the
  campaign's state: the army is on a map whose `final_node` is in
  `world.cleared`. Then there is no new field and no `SAVE_VERSION` bump.
  Test that it still holds once a next chapter and map exist. Only if it
  can't be derived, add a field and a plain method on `Campaign` (as its
  other changes are made; not a `Command`), bump `SAVE_VERSION` and test
  the migration.
- **Either order with 0854** (Chapter 8's battle and chapter file):
  whichever lands second sets `closing_scenes` in `ch08.ron` and tests
  that the scene plays.

**Out (do not do):**
- Act 2 (content and its world map).
- New Game+, a post-game, credits changes (the credits screen stays as
  it is; whether it plays after "Act 1 ends" is unchanged from today's
  "To be continued").
- Chapter 8's script (0750, done) and battle (0854).
- The title's `Continue`: it only resumes a suspended battle.

## Implementation steps

1. Read `flow.rs` (`AfterSave`, `world_won`, `after_save`, `the_end`,
   `begin_world`, `next_scene`), 0869's completion notes and
   `Campaign::clear_node`.
2. Add `closing_scenes` to the chapter data, the loader's checks and the
   places that list a chapter's scenes (search for `victory_scenes`);
   document it in `assets/chapters/README.md`.
3. Write the derived "act complete" check with its unit tests: before the
   final battle, after it, and with a next chapter and map.
4. In `flow`: final victory → victory scenes → save prompt → closing
   scenes → the act's card → title. Loading the save of a finished act
   goes to the card.
5. Test data in `assets-test/`: a test act whose last chapter has a
   closing scene (start from `chapters/test_wm*.ron` and `worldmaps/`).

## Acceptance criteria

- [ ] Winning the test act's final battle plays its victory scenes, the
      save prompt, the closing scene and "Act 1 ends", then the title
      (harness test).
- [ ] The save written at the end keeps every unit, the stock, gold and
      support points, and reads as a finished act (round-trip test).
- [ ] Loading it shows "Act 1 ends" and returns to the title; with a next
      chapter in the test data, the same save starts that chapter with
      the same army.
- [ ] Winning a last built chapter that isn't the act's final battle
      still shows "To be continued", and its save still loads on the map.
- [ ] If 0854 is done, `ch08.ron` names its closing scene and a test
      plays it; if not, the completion notes say that 0854 sets it.
- [ ] Chapter 1 still plays exactly as before (existing tests pass).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the "act complete" check; the loader's check of closing scenes.
- Integration: the scripted end of the test act; save → load of
  a finished act, with and without a next chapter.
- Snapshot: the "Act 1 ends" card.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
