---
id: "1461"
title: "Guides shows its picture four times bigger, and its keys as key caps"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1462"]
nick_input: none
completed:
---

# 1461 — Guides shows its picture four times bigger, and its keys as key caps

## Context

Each Guides topic's picture names a *region* of its staged screen (1459:
`show` and `Show`, `trpg_content::guide_picture::Rect`), and two boxes show
it (`Picture::frame`, `crates/ui/src/screens/battle/guides/picture.rs`):

- **Guides** at 1:1, in 32 × 12 cells (`PICTURE`,
  `crates/ui/src/screens/battle/glyph/guides.rs`);
- **Vix's box** a frame of 22 × 12 cells (`PICTURE_CELLS`,
  `crates/ui/src/tips/glyph.rs`), always at half size since 1518 made the
  box a slim strip.

Every region was picked to fit Vix's box, so wide things are cut in Guides
too: the forecast's last column, a skill's effect line, the Arts list's
last column, the end-turn question. A fight is drawn at 4× (1522): a
fighter is up to 48 × 24 cells and the two stand 120 columns apart, so no
box here can hold both.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): this ticket used
to show a big region at half size. The screen has grown to 160 × 45 cells
since, and the page right of the topic list is about 120 cells wide and
mostly empty. A picture of **64 × 24 at 1:1** fits under the text: it
starts on row 16 and leaves the text 10 rows, and the loaders cap a
topic's text at 9. That is four times the area, pixel-sharp, with no new
drawing path. engine#3287's half size is used by Vix's box already; the
marker for it in `picture.rs` is stale.

1462 goes first: it lets a region on the map name tiles instead of cells,
in the same loader, the same private rows and the same test. This ticket
then picks the regions again once, in that format. *Proposal for Nick:*
merge 1462 into this ticket, for one private pull request instead of two.

The audit also found that Guides prints its keys as plain letters and
arrows, while Vix's box draws the same tip with **key caps**. The cause is
copied code:

- `GuidesScreen::list_view` (`screens/battle/guides.rs`) rebuilds the text,
  items and `how` of `TipView::new` and `LessonView::new`
  (`tips/view.rs`) with `fill_placeholders` instead of `fill_styled`;
- `GuidesScreen::picture` and `play_picture` repeat `BoxPicture`
  (`screens/battle/guide_picture.rs`);
- the guide's face is looked up in four places: `TipView::new`,
  `LessonView::new`, `LessonsEndView::new` and `guide_note`
  (`screens/title.rs`).

## Nick input

None. He picked the picture's place, under the text, on 2026-11-28, and
that stays. Verified by `frame-png` pictures and tests. What's left to
judge by playing goes under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- Guides' `PICTURE` becomes 64 × 24, still a plain 1:1 blit under the text.
- A region may be up to 44 × 24 cells (twice Vix's frame); the loader
  refuses a bigger one.
- The regions 1459 cut grow back where they are cut: the forecast, the
  whole end-turn question, the Arts list, a skill's effect line, the
  zoomed-out map, and in a fight the fighter the blow lands on. They are in
  the private repository's `content/data/guide_pictures.ron`
  (`content-change` skill).
- Vix's box: a region up to 22 × 12 is whole, a bigger one shows its
  center. Where the center reads badly, the region gets an optional second,
  smaller region that only her box uses. The forecast and the end-turn
  question will probably need one.
- Guides' keys as key caps, and the copied code above written once.
- The `engine-friction: engine#3287` marker is removed.
- `docs/design/tutorial.md`, *A picture of each topic*: the new sizes.
- ADR-0140: a dated note that replaces its rule *Regions fit the smaller
  box* (and its line in `docs/adr/README.md`).

**Out (do not do):**
- Half size in Guides, or any other scale.
- Both fighters of a fight in one picture.
- Vix's box's size, place or half-size picture (1518).
- The Playdate: no pictures there. Its Guides page keeps working through
  the same view.
- The region format and framing the same tiles in the glyph look: 1462
  (done first).
- Moving the styled-help helpers to the engine: 1412. Either order.

**Expected size:** about 40 to 50 production lines fewer than today for the
key caps and the shared code, and about 40 more for the regions.

## Implementation steps

1. `glyph/guides.rs`: `PICTURE` is `Rect::new(TEXT_X, TOP_ROW + LIST_ROWS -
   1 - 24, 64, 24)`. Update its comment, the comment on `PICTURE_ZOOM` and
   the size test beside it.
2. `trpg_content::guide_picture`: a loader error for a region over 44 × 24
   cells. A tile region (1462) is measured as the picture look stages it, 4
   × 2 cells a tile, so 11 × 12 tiles; the glyph look's are smaller.
   Add the optional smaller region to `show` and `Show`: at most 22 × 12,
   inside the big one. `Picture` keeps it beside `region`, and the caller
   of `Picture::frame` says whether it is Vix's box. `frame_at` stays as it
   is: it already centers a region that is too big.
3. Re-pick the regions by watching each loop in the picture look: tiles
   where they are on the map, cells for a window (1462's format). List in
   the Completion notes each topic whose center alone reads badly in Vix's
   box, and give it a smaller region.
4. `tips/view.rs`: `guide_face(ctx, expression) -> Option<FaceView>`, used
   in the four places.
5. One function for a tip and one for a lesson that returns the body in
   parts: what the guide says, then the styled `how` or items, unbound
   items left out (1545). `TipView`, `LessonView` (which adds each item's
   tick) and `GuidesView` (which puts a blank row between the parts) build
   from them. `GuidesView::lines` becomes `Vec<StyledText>`, painted with
   `print_styled`; `GuidesView::texts` (`view/texts.rs`) and the skin tests
   that build the view with plain strings change with it. Follow the
   `keyboard-input` skill: no key is named in code.
6. `GuidesScreen` holds a `BoxPicture`, asked by the focused topic's
   `picture_of()`. `BoxPicture::frame` takes the box, so each caller gets
   its own size and region.
7. `tutorial.md`: the picture is about 16 × 12 map tiles (it says 8 × 6),
   the line on what 4× would hold, what Vix's box shows of a big region,
   and the sentence that promises half size "when the engine can" goes.
   The ticket list at the end of the file says "1461 at half size": correct
   it. In ADR-0140, say what a region's limits are now, the smaller region
   for Vix's box, and that a bigger one without it shows its center there.

## Acceptance criteria

- [ ] In Guides, every region of every topic is whole at 1:1.
- [ ] In Vix's box, every region up to 22 × 12, and every smaller region,
      is whole; a bigger region without one shows its center.
- [ ] A region over 44 × 24, and a smaller region over 22 × 12 or outside
      the big one, is a loader error naming the topic.
- [ ] The longest topic text the loaders allow ends above the picture's
      frame.
- [ ] A key in a Guides topic is in a key span, the same one Vix's box
      shows; an item whose key is unbound is left out in both.
- [ ] The guide's face is looked up in one function, and `GuidesScreen` has
      no picture code of its own but the focused topic.
- [ ] No `engine-friction: engine#3287` marker is left.
- [ ] `frame-png` pictures of the Guides page at 64 × 24 (the forecast, the
      end-turn question, a fight) and of the same topics in Vix's box, from
      the public Quick Battle, are in the private repository's `pictures/`
      and named in the PR; never in this repository (ADR-0146).
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the loader's bounds; which region each box frames; a big region's
  center; the body functions with a key, an unbound item and no `how`.
- Look test: a Guides line paints its key as a cap, in both skins' frames.
- Integration (private assets): rewrite
  `every_topics_picture_frames_its_whole_region_in_both_boxes`
  (`crates/ui/tests/it/guides.rs`). Today it wants every region whole in
  both boxes; it becomes the first two criteria, at every step of every
  loop, in both map looks as 1462 left it.
- Snapshots change only where a key or a picture is drawn.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
