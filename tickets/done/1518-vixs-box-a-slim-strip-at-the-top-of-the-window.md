---
id: "1518"
title: "Vix's box a slim strip at the top of the window"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
blocks: ["1064"]
nick_input: decision
completed: 2026-12-15
---

# 1518 — Vix's box a slim strip at the top of the window

## Context

Nick, 2026-12-14, playing the web build on itch.io (Chapter 1, the
*Attacking* lesson open): "figure out a way to condense Vix's tutorial
tips so they don't take up 2/3 of the screen (ie good packing of
information, rearranging stuff)".

Why it is big today (`crates/ui/src/tips/glyph.rs`): the box is the
map view's width, and beside the text sit her face at 2×
(`FACE_CELLS`, 16 × 8 cells) and the topic's picture (`PICTURE_CELLS`,
22 × 12, ticket 1459). The text gets what is left, about 20 cells, so
her line wraps to five rows and each checklist item to two; the box's
height is the picture's 12 rows plus the checklist, about 17 of the
map's 30 rows.

## Nick input

**Decision** (2026-12-14, asked with the question pop-up after mockups
made from real frames of the cursor lesson: today's box; A a slim strip
with the picture at half size; B Vix in the side panel; C a slim strip
with no picture): **A**, "align to top of window, align the columns for
the key icons". So:

- The box is a **slim strip** the map view's width, about a quarter of
  the map's height (the mockup: 126 console pixels, 8 rows inside, for
  the cursor lesson), against the **top of the window** (flush with the
  frame's top edge, not a row below it).
- **Her face at half size** (64 × 64 console pixels, the 64 × 64 bust at
  1× instead of 2×) on the left, under the name tab.
- **Text in the wide middle**: the topic's title, with the lesson's
  "x of y done" on the same row, right-aligned; her line under it,
  wrapped to the room (two or three rows); the checklist under that.
- **The checklist in two columns** when every item fits half the text's
  room, one column otherwise; in each column the **key icons line up**
  (each label padded to its column's widest label).
- **The picture at half size** on the right (11 × 6 cells showing the
  22 × 12 region of today's box).

*Claude's starting rules*, from Nick's words and the mockup:

- The box still moves out of the cursor's way (0456, "a really great
  feature"): when the cursor's tile is under it, it goes against the
  map's bottom edge, above the help bar.
- A tip's box (not a lesson's) takes the same layout: title, her line,
  then `how` under a blank row.
- Where the picture shows a region larger than 22 × 12 cells (1461 grows
  some), Vix's box shows its middle 22 × 12; Guides shows it whole.

Verified by `frame-png` pictures of the cursor, Attacking and Swapping
weapons lessons and one tip, before and after, picture look, staged on
Chapter 1 (crop the box: AGENTS.md *Bought art*, ADR-0118). Whether it
reads well in play goes on the Act 1 playtest's checklist (1064).

## Scope

**In:**
- `crates/ui/src/tips/glyph.rs`: the strip's size and layout for tips,
  lessons and the lessons' end box; the face at half size; the picture
  at half size; two aligned checklist columns; the box flush with the
  frame's top (or the map's bottom edge when moved).
- The picture look's paint of the same box (wherever `paint_frame_sized`
  and the face/picture draw in the picture look; both looks keep one
  layout, ADR-0038/ADR-0054).
- The half-size picture through the engine's `BackdropScale::Half`
  (`GlyphBuffer::set_backdrop_scaled`, engine#3287, already at the pin).
  **Either order with 1461:** if 1461 is done, reuse its half-size frame
  (`Picture::frame`); if not, add the half path for Vix's box here and
  tell 1461 (a line in its Context) that Vix's box is already at half.
- `docs/design/tutorial.md`: *A picture of each topic* and the guide's
  box (*The guide*): the strip as decided, the starting rules above.
- Tests (below) and the `frame-png` pictures in the PR.

**Out (do not do):**
- Putting the box away with a key: 1517 (blocked by this one).
- Rewording any of Vix's lines or item labels (AGENTS.md rule 3:
  dialogue writing is paused); the layout only.
- Guides (in the menu), its picture's size, and the Playdate's box
  (1058, 1062).
- The rewind screen's copy of a lesson box keeps whatever the shared
  layout gives it; no work of its own.

## Implementation steps

Expected size: about 250 production lines (the layout functions in
`tips/glyph.rs` change, not grow much) plus tests.

1. Read `tips/glyph.rs` (`size`, `rect_in`, `lesson_rect_in`,
   `lessons_end_rect_in`, `paint_frame`, `paint_picture`, `paint_text`)
   and the callers in `crates/ui/src/screens/battle/glyph.rs`
   (`lesson_at_bottom`, `clear_at_bottom`, `map_boxes`).
2. Constants: the face's place at half size (8 × 4 cells), the picture's
   place at half (11 × 6), the margins. Height = max(face, picture,
   text rows) + borders.
3. The checklist: if every item's label + mark + key fits half the
   room, two columns, items in reading order (row by row), each column's
   labels padded to its widest so the keys line up; otherwise one column.
4. "x of y done" moves to the title's row, right-aligned in the text's
   room.
5. Place the box with its top border on the frame's row 0 (over the
   map's top rows), or against the map's bottom edge when moved.
6. Face at half: draw the portrait at scale 1 (`draw_portrait_in`);
   picture at half via the backdrop (step 1 of 1461's notes if done).
7. Update the look tests and snapshots; take the pictures.

## Acceptance criteria

- [x] The cursor lesson's box is at most 9 rows tall (borders included)
      and the Attacking lesson's at most 10 (a look test reads the rect).
- [x] The box's top is the frame's row 0 when not moved, and it still
      moves to the bottom when the cursor is under it (the existing
      `lesson_tests` pass, updated for the new rect).
- [x] In a two-column checklist the key icons of each column start on
      one x (a look test).
- [x] The face is drawn at 1× (64 × 64) and the picture at half size
      (the backdrop's scale is `Half`).
- [ ] Before/after `frame-png` pictures (picture look) of the cursor,
      Attacking and Swapping weapons lessons and a tip in the PR.
      (Cursor, Zooming the map and Threat arrows instead: see the
      notes.)
- [x] `docs/design/tutorial.md` says the strip's layout.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (One box's layout: no GDD change.)
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the strip's rect for a tip, a lesson with short items (two
  columns) and one with long items (one column), top and bottom.
- Look: key columns aligned; face at 1×; picture backdrop at half.
- Snapshot / integration: the lesson snapshots updated; every lesson of
  Chapter 1 fits the strip (an integration test over `lessons.ron`).

## Completion notes

- **The strip** (`crates/ui/src/tips/glyph.rs`): tips, lessons and the
  box at the end of the lessons span the map view's width (the picture
  look's room for boxes, `map_boxes`) against its top. Her face is at
  1× (`FACE_CELLS` 8 × 4, from the box's third row so the title plate
  never covers her ears); the heading has the lesson's count (or the
  tip's close hint) right-aligned on its row, falling to the last row
  when it doesn't fit; her line wraps in the middle; a blank row, then
  the checklist (`Checklist`): two columns when both fit side by side
  with a two-cell gap, else one; in each column the keys the labels end
  in start on one column (`key_padded`). One cell (`GAP`) separates the
  face and the picture from the text, and the picture sits against the
  right border: that is what lets the cursor lesson's four items fit two
  to a row, as in the mockup.
- **The picture at half size**: `paint_picture` marks its 11 × 6 cells
  (`PICTURE_PLACE`) see-through and sets the staged frame (still
  `PICTURE_CELLS`, 22 × 12) as the buffer's backdrop at
  `BackdropScale::Half` (engine#3287, at the pin). 1461 was not done, so
  the half path for Vix's box is built here; 1461's Out now says so.
  The harness's `snapshot_of` now copies a backdrop's scale
  (`set_backdrop_scaled`), so a snapshot says `zoom half`.
- **Where it goes**: the box moves to the map's bottom edge only while
  the cursor's tile is under the strip at the top (`under`,
  `lesson_at_bottom`, `end_at_bottom` in `screens/battle/glyph.rs`); it
  used to whenever the cursor was in the map's top half, which a strip a
  third of the map's height doesn't need. A tip's strip is at the top
  (it was a row below it).
- **Heights**, picture look: the cursor lesson 9 rows with its picture
  (it was 17); Zooming the map and Threat arrows 9; every lesson and tip
  of the game stays within a third of the map in both looks' rooms
  (`every_tip_and_lesson_fits_beside_the_face`).
- **Pictures** (picture look, Chapter 1, cropped to the box):
  `docs/img/1518-cursor-before.png`, `docs/img/1518-cursor-after.png`,
  `docs/img/1518-threat-arrows-after.png`.
- **Deviations**: the ticket's pictures of Attacking and Swapping weapons
  weren't taken: the headless run reaches the lessons in Chapter 1's
  order and the forecast lessons need a staged fight; their heights are
  checked by the every-lesson test instead (at most 10 rows). "Align to
  top of window" is read as: the strip's top edge is the box room's top
  (row 0 in the glyph look; row 1 in the picture look, under the title
  plate), the same place a lesson's box had.
- **Engine friction:** estimate 250 production lines, measured 204 added
  (0.8×); no workaround, no third copy, no budget.
- Follow-ups: 1517 (V puts the box away) is blocked by this one; 0937
  (the itch embed's shape) is independent.

GDD: no system change (one box's layout).

### For the Act 1 playtest (1064)

- Vix's box is a slim strip at the top of the map (Nick's layout A): does
  it read well in play, and is her face big enough at 1×?
- *Claude's starting rule:* the strip drops to the map's bottom edge only
  when the cursor's tile is under it.
- *Claude's starting rule:* a tip's box takes the same strip, its close
  hint at the right of its heading.
- The topic's picture at half size: is the action still clear enough?

