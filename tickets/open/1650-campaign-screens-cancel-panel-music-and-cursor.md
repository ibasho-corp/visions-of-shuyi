---
id: "1650"
title: "Campaign screens: Cancel on the element question keeps the new game, and the world map's panel, music, town list and Preparations' cursor are right"
type: bug
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1650 — Campaign screens: Cancel on the element question, the world map, Preparations' cursor

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Items 1 to 4
were read in the code; item 5 was also seen in pictures. All are in
`crates/ui/src`. The first is why this blocks the Act 1 playtest.

1. **Cancel on the element question loses the new game.**
   `ElementQuestionScreen::new` (`screens/element_question.rs`, ticket
   1441) builds `Menu::new(items)`, which can be canceled by default.
   `pick_one` (`screens/mod.rs`) turns Cancel into `Transition::Pop`
   with no answer, `advance` (`flow.rs`) does nothing for
   `Stage::LeadElement` without one, and the flow closes to the title.
   Steps: New Game, answer its questions, play or skip Chapter 1's opening
   scenes, press Cancel on "Choose your element for this battle."
   Expected: nothing happens. Actual: the title, with nothing saved.
   The screen's doc says it can't be backed out of. Tests miss it because
   the test `Harness` turns on the engine's action guard, which drops
   actions a screen doesn't declare; the shipped game leaves it off.
2. **The world map panel's text runs out of its box.** `paint_panel`
   (`screens/world_map/glyph.rs`) prints the act and chapter line without
   wrapping. The box is 30 cells wide, so 26 fit inside; the line is 38
   characters in Chapter 4 and 34 in Chapter 5. In the picture look the
   title's plate also covers the tops of its letters.
3. **The map's music goes silent after Options or Save.**
   `WorldMapScreen::uncovered` (`screens/world_map.rs`) always sets `music =
   None`, so `tick_music` starts a new schedule, but the engine ignores a
   request for the track already playing. Options closed 150 s into the
   162 s track: it ends with no fade, then about 3 minutes of silence
   instead of 30 s. Closed during the quiet, the track starts at once.
4. **Leaving a shop leaves the town.** `uncovered` also closes the town's
   list of shops, so each shop of a town with several means entering
   the town again, and the music switches each way.
5. **Preparations' lists open with no row highlighted.** `open_tab`
   (`screens/preparations.rs`) and `open_shop`
   (`screens/preparations/shop.rs`) focus a list without fitting its
   cursor to a list that shrank meanwhile. Quick Battle, Pack: cursor on
   the last stock row, Cancel, sell that item in Shop, back to Pack: no
   highlight, and Confirm does nothing. Shop, Sell: cursor on the last
   line, Cancel, equip that item in Loadouts, back to Shop: no highlight,
   and Confirm asks to sell another item.

## Nick input

None. Item 4 adds to one of *Claude's starting rules* in
`docs/design/world-structure.md` (*A town with several shops lists them
first*), not to a decision of Nick's; say so in the PR.

## Scope

**In:**
- The five fixes, each with its test, item 1 first.
- A line in `world-structure.md`, *Claude's starting rules*, for item 4.

**Out (do not do):**
- The engine's `QuestionScreen` (1418) or its music rotation (1414). Both
  wait on the engine; don't wait for them. If 1414 lands first, make
  item 3's fix on its `Rotation`.
- New text or a new look: item 2 only wraps and moves lines.
- Find on the world map (1665) and Load Game with no saves (1659).
- The Playdate's world map skin, which already cuts its text to fit.

**Expected size:** about 60 production lines, 200 of tests.

## Implementation steps

1. **Element question.** Write the two failing tests first (*Tests
   required*), then add `.without_cancel()` to the menu, as
   `SavePromptScreen` (`screens/save.rs`) does.
2. **Panel.** In `paint_panel`, wrap `panel.act` and each of
   `panel.lines` to the box's inner width (its width less 4) with
   `CellWidths`, so Chinese measures right; `screens/playdate.rs`'s `wrap`
   does it. Let the rows flow: the act line's rows, a blank row, the
   kind, then the lines. When the panel wears its picture frame, start one
   row lower, clear of the plate. With a short title the glyph look's
   panel must not change.
3. **Music.** In `uncovered`, keep `self.music` unless another track
   replaced the map's:
   - `ctx.music_clock` names another cue: set `music = None`, as today;
   - back from Camp: set it to `None` too, even in silence. Camp has a
     quiet between its own tracks, when `music_clock` is `None`, so
     remember that Camp was the screen opened;
   - otherwise (the map's own track, or silence): leave the schedule alone.
     `CampMusic::tick` catches up if the track ended meanwhile.

   Don't copy `CampScreen::uncovered` as it is: it resumes whenever
   nothing plays, which would restart a track that has just ended.
   `town_music` already clears `music` when a town's own cue starts.
4. **Town list.** In `uncovered`, leave `open` and `place_cue` alone when
   `open` is `Open::Town`: the menu keeps its row, and the town's cue isn't
   asked for again. Cancel on the list goes to the map. A town with one shop
   never opens the list, so its visit is unchanged. Correct the doc comment.
5. **Preparations.** Call `resize_list` for `spare` and `pack` (with
   `glyph::LIST_ROWS`) in `open_tab` and `switch_side`. Give `ShopPicker`
   (`screens/shop.rs`) a method that takes the trader and calls its private
   `resize` with the current tab's number of rows, and call it from
   `open_shop`.
6. **Optional, never holding up the rest:** a table test that feeds each
   screen that declares its actions every action it doesn't declare, guard
   off, and expects no `Pop`, `Push` or `Quit`. If it finds other
   screens, file a ticket for them.

## Acceptance criteria

- [ ] Cancel on the element question, with the action guard off, leaves it
      on top of the stack and the new game running.
- [ ] No text of the world map's panel touches its border or passes it, in
      either look, for every chapter that has a `world_map`.
- [ ] Options opened and closed 150 s into the map's track: it still fades
      3 s before its end and starts again 30 s after it.
- [ ] Leaving one of several shops shows the town's list on the same row
      with no music request; leaving a town's only shop shows the map.
- [ ] In both of item 5's sequences a row is highlighted as soon as the tab
      opens.
- [ ] `world-structure.md` says what leaving a shop does.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, `element_question/tests.rs`: `update` with `[Cancel]` returns
  `Transition::None`.
- Flow, `flow/tests.rs`: Cancel on the question in the plain `ScreenStack`
  of `a_battle_without_preparations_starts_at_once`; it stays on top.
- World map, `world_map/tests.rs`:
  - the panel painted for every world-map chapter, border cells intact;
  - with the `Speaker` helper: Options at 150 s, Options closed in the
    quiet (the track doesn't start early), and Camp closed in its own quiet
    (the map's track starts);
  - `a_shop_opens_from_a_town_and_its_campaign_comes_back` now expects the
    list; the same for a town with one shop expects none.
- Snapshot: the panel with a long chapter title, made in the test so no
  private title is in this repository.
- Preparations, `preparations/tests.rs`: item 5's two sequences, each
  asserting that the view's cursor is less than its number of rows.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
