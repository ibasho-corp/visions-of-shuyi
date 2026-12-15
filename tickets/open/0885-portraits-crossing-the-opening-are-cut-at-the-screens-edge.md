---
id: "0885"
title: "Portraits crossing the opening are cut at the screen's edge, not squeezed against it"
type: bug
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0885 — Portraits crossing the opening are cut at the screen's edge

## Context

Nick, 2026-12-14, on the title's opening cinematic in the picture look:
"the sliding portraits have their edges always rendered which looks
totally wrong, like they are in frame for longer than they should be".

The characters shot (0818, `crates/ui/src/cinematic/faces.rs`) slides
the dialogue screen's portrait frames across the screen, partly off it
as they come in and leave. Each frame is drawn by
`screens/dialogue/glyph.rs`'s `draw_face`, which since 1381 puts the
portrait in the UI kit's picture frame (`frames::PORTRAIT`) through the
engine's `GlyphBuffer::panel` → `panel_border`.

`panel_border` (engine, `crates/ui/src/frame/draw.rs` at the pin) fits
the frame's nine-slice to the buffer whenever the panel touches the
screen at all:

```rust
// Never past the buffer: a panel at its edge keeps its corners.
let on_screen = outer.intersect(&self.pixel_bounds()).is_some();
let dest = match widened.intersect(&self.pixel_bounds()) {
    Some(cut) if on_screen => cut,
    _ => widened,
};
```

That rule was meant for a still panel against the screen's edge whose
`outset` would poke past it. For a panel that is itself partly off the
screen it squeezes the whole frame, corners and all, into the part on
screen: a face one column in still shows a whole (thin) frame at the
edge. In the glyph look the box's cells past the edge are simply not
drawn, which is right, and the cinematic's tests and snapshots are all
of the glyph look's cells, so nothing caught it.

## Nick input

None. A frame past the edge is cut there, as in the glyph look and as
anything sliding off a screen is.

## Scope

**In:**
- The engine: a panel whose own rectangle (not only its outset) goes
  past the buffer draws its frame at its full size, cut by the buffer's
  edge; a panel inside the buffer whose outset alone would poke out
  keeps today's rule (its corners whole). The same for the title plate
  if it fits itself to the buffer the same way (check `title_plate`),
  and for any other nine-slice the engine fits to the buffer.
- This follows the `engine-change` skill: **Nick's OK before the engine
  ticket and PR** (AGENTS.md, *Who decides what*), an engine ticket
  closed by the engine PR, then this game's PR moves the pin.
- The game: a test that the characters shot's frames are cut, not
  squeezed (below).
- If Nick hasn't given his OK when this is worked, the game does not
  wait (rule 9): `draw_face` may paint the frame into an off-screen
  buffer wide enough to hold it and copy the part on screen, marked
  `// engine-friction: engine#NNNN, moves (game 0885 deletes it)`, and
  the engine ticket is filed for later.

**Out (do not do):**
- The faces' speed, spacing or order (`FACE_SPACING`, `first_x`).
- The map shots' moving tiles (0884), the debug hint's key cap (0266),
  snapshot tooling for the picture look (1516).

## Implementation steps

1. Estimate the lines first (ADR-0092): engine about 10 to 20 plus a
   test; game about 30 of tests (plus the pin).
2. Engine (after Nick's OK): in `panel_border`, fit to the buffer only
   when `outer` lies wholly inside it; otherwise keep `widened` and let
   `nine_slice_sprites`'s clip (`self.pixel_bounds()`) cut it. Engine
   test: a panel half past the right edge has its left corners where
   they would be and no right corner on screen.
3. Game: move the pin (`engine-change` §7), or the marked workaround.
4. Look for other panels that slide past the screen's edge (a banner,
   a window easing in) and check they now look right; list them in the
   Completion notes.

## Acceptance criteria

- [ ] In the characters shot, at a moment when a face's frame is half
      off the left edge (and one half off the right), the frame's sprite
      items lie where a whole frame would, cut at the buffer: no corner
      piece on screen at the edge it crosses (a test in
      `crates/ui/src/cinematic/shot_tests.rs` reading the buffer's
      sprites, in the picture look).
- [ ] A still panel at the screen's edge keeps its corners whole (the
      engine's existing test, or a new one).
- [ ] `cargo shuyi frame-png` of the opening's characters shot at two
      moments (a face coming in, a face leaving) in the PR, cropped as
      ADR-0118 says.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (engine): a panel past the edge is cut; a panel at the edge
  keeps its corners.
- Unit (game): the characters shot's frame sprites at the edges.
- Snapshot / integration: the glyph-look snapshots are unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*

### For the Act 1 playtest (1064)

- The opening's portraits slide in and out of the screen without a frame
  squeezed against its edge.
