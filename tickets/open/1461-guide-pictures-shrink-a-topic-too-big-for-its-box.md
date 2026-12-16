---
id: "1461"
title: "Guide pictures shrink a topic too big for its box to half size"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1461 — Guide pictures shrink a topic too big for its box to half size

## Context

1459 made each Guides topic's picture name a *region* of its staged
screen (`show`, `Show`: `trpg_content::guide_picture::Rect`) and each box
frame it whole at 1:1 (`Picture::frame`,
`crates/ui/src/screens/battle/guides/picture.rs`; `frame_at`). The
engine can't draw a picture smaller than 1:1, so 1459 shipped its
fallback: Vix's box grew to 22 × 12 cells (`PICTURE_CELLS`,
`crates/ui/src/tips/glyph.rs`) and every region was picked to fit it.
What is wider is cut to its most important part (1459's completion
notes list them): the forecast's last column (the enemy's HP after),
a fight (only the side the blow lands on), the end-turn question
("ready?"), a skill's effect line, the Arts list's last column, the
zoomed-out map. The code carries `// engine-friction: engine#3287`.

Nick approved the engine ticket (2026-12-03):
engine#3287 adds a backdrop drawn at half size (`BackdropScale::Half`,
`GlyphBuffer::set_backdrop_scaled`). This ticket uses it: 1459's rule
in full, as its ticket wrote it: "where the region fits the box at
1:1, is exactly today's crop; where it doesn't, the staged screen is
shown **scaled down** so the whole region fits, at the largest
whole-or-half scale that fits (1, 1/2), never below 1/2."

2026-12-16 (ticket 1522): a fight is drawn at 4× now, on a stage the map
view's whole height: a fighter is up to 48 × 24 cells (the sergeant on
its horse), the two 120 columns apart. 1522 re-cut the fight regions to
the part of the target where the blow lands; at half size a region of 44
× 24 holds about one fighter, never both. The map in a picture stays at
2× whatever the player's zoom (`PICTURE_ZOOM`), so the map regions are
as 1459 left them.

## Nick input

None. Verified by `frame-png` pictures of the topics 1459 cut, before
and after, staged on the public Quick Battle (ADR-0118). What's left
to judge by playing goes on 1064's checklist.

## Scope

**In:**
- ~~Move the pin past engine#3287 (`engine-change` skill, step 6, with the
  `engine-pin` review of the engine PRs it passes).~~ Done by the pin move
  of 2026-12-11.
- `Picture::frame` returns how it is shown: at 1:1 (today's frame), or
  at half size: a frame of twice the box's cells, centred on the region
  by `frame_at`, which the box shows at `BackdropScale::Half`.
- Both skins: the Guides picture (`crates/ui/src/screens/battle/glyph/guides.rs`,
  `paint_list`) and the tip box (`crates/ui/src/tips/glyph.rs`,
  `paint_picture`) mark the picture's cells see-through and set the
  frame's backdrop to the half-size frame; the 1:1 case stays a blit.
  The view keeps plain data (ADR-0054): the picture and its scale.
- The regions 1459 cut grow back to the whole part (the forecast's
  lines, both fighters, the whole question, the Arts list, the
  zoomed-out map), in the private repository's
  `content/data/guide_pictures.ron` (`content-change` skill); the
  loader allows a region up to twice Vix's box.
- Remove the `engine-friction: engine#3287` marker.

**Out (do not do):**
- Other scales (a third, smooth zoom): engine#3287's Out.
- The box's size and text (1459's 22 × 12 stands; it may shrink back
  only by an `ask-nick` question, not here).
- Vix's box's size: 1518 (Nick, 2026-12-14) makes it a slim strip
  whose picture is always at half size, 11 × 6 cells showing a 22 × 12
  region. **Either order with 1518:** if 1518 is done, only Guides'
  picture needs the half path here, and a region over 22 × 12 shows its
  middle in Vix's box (whole in Guides); if not, build both and 1518
  reuses the half frame.
- The glyph look's regions: 1462. **Either order with 1462:** if 1462
  is done first, write the grown regions in its format (tiles where
  they are on the map); if not, nothing to do (1462 rewrites them).

## Implementation steps

1. ~~Move the pin (engine-change §6, engine-pin's review and ledger).~~
   Done by the pin move of 2026-12-11.
2. `Picture::frame` → a `Framed { buffer, half: bool }` (or the scale);
   unit tests: a region that fits is 1:1 and today's frame; one that
   doesn't is half, its frame twice the box and centred on it; never
   below half (a region over twice the box shows its middle at half).
3. The two skins paint a half frame as a backdrop; a look test reads
   the backdrop (`buf.backdrop()`: clip = the picture's place, scale
   `Half`) and that the picture's cells are see-through.
4. The regions, re-picked by watching each loop (1459's notes list the
   cut ones), and the loader's bound (twice Vix's box).
5. `docs/design/tutorial.md`'s *A picture of each topic*: the rule as
   built.

## Acceptance criteria

- [ ] A region that fits a box shows at 1:1, unchanged (1459's tests
      pass).
- [ ] A region that doesn't fit shows whole at half size in that box;
      the integration test beside 1459's
      `every_topics_picture_frames_its_whole_region_in_both_boxes`
      checks it for every topic.
- [ ] The forecast, both fighters, the end-turn question and the Arts
      list show whole in Vix's box: before and after `frame-png`
      pictures on the public Quick Battle in the PR.
- [ ] No `engine-friction: engine#3287` marker is left.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the frame's scale and position for regions that fit, that
  need half, and that are too big even at half.
- Look test: a half-size picture's backdrop clip is the picture's
  place, its scale `Half`, its cells see-through, in both skins.
- Integration (private assets): every topic, every `Show`, both boxes,
  the region whole at the scale shown.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
