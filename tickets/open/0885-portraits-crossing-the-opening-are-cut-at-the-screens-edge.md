---
id: "0885"
title: "Portraits crossing the opening are cut at the screen's edge, not squeezed against it"
type: bug
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: low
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

`panel_border` used to squeeze that frame, corners and all, into whatever
part of it was on screen. **The engine at the game's pin no longer does**
(`crates/ui/src/frame/draw.rs`):

```rust
let inside_buffer = outer.intersect(&bounds) == Some(outer);
let dest = match widened.intersect(&bounds) {
    Some(cut) if inside_buffer => cut,
    _ => widened,
};
```

A face whose own box is partly off the screen now has its frame at full
size, cut by the edge. No game test holds that: the cinematic's tests and
snapshots are of the glyph look's cells.

**A short squeeze is left.** The frame reaches 43 px outside the box
(`outset` in `assets/ui/frames.ron`). While the box is wholly on screen
but within 43 px of the edge, the rule above still fits the frame to the
edge. For about 0.2 s as each face comes in and again as it leaves, a
whole border stands at the screen's edge, tight against the face, and
then jumps. That rule is right for a still window, so the shot has to
draw its own frames without it.

Amended 2026-12-22 (full audit): the engine's part is done and in the pin,
so the engine ticket, its pull request, the workaround and the pin move
are dropped; what is left was seen in `frame-png`
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None. A frame past the edge is cut there, as in the glyph look and as
anything sliding off a screen is.

## Scope

**In:**
- The characters shot draws each portrait frame at its full size and
  place at every moment, cut by the screen's edge, in the picture look.
- A test that holds it, half off each edge and in the last 43 px, for the
  frame and for the name's plate under it (`title_plate` doesn't fit itself
  to the screen, so the plate should be right already).
- A look at the game's other panels that slide past the screen's edge.

**Out (do not do):**
- Any engine change: `GlyphBuffer::nine_slice`, which the pin has, draws
  a frame without fitting it. If that turns out not to do, say so in the
  Completion notes and stop there; an engine change needs Nick's OK first
  (the `engine-change` skill).
- The still portraits of a conversation, squeezed at the screen's side,
  and the gap between a frame and its box (1658).
- The faces' speed, spacing or order (`FACE_SPACING`, `first_x`), and which
  way they look (1686).
- The map shots' moving tiles (0884), the debug hint's key cap (0266),
  snapshot tooling for the picture look (1516).

## Implementation steps

Expected size: about 20 production lines and 50 of tests.

1. **Tests first**, in `crates/ui/src/cinematic/shot_tests.rs`, with
   `crate::frames::tests::framed_ctx()` (the bought frames' stand-ins) and
   the existing `when_gone(columns)` for the moments. Read the buffer's
   sprites. Half off an edge passes today; the last 43 px fails.
2. `FaceFrame` (`screens/dialogue/glyph.rs`, built there, in
   `dialogue/playdate.rs` and in `faces.rs`) says whether its frame is
   fitted to the screen: the conversation's is, as today; `draw_faces`
   (`cinematic/faces.rs`) asks for whole frames. The Playdate's
   `draw_face` ignores it.
3. In `draw_face`, for a whole frame: fill the box's cells with the
   frame's background as `panel` does, then lay the frame with `buf.nine_slice(&slice, dest,
   Layer::Under)`, where `slice` is `frames::frame(ctx, PORTRAIT)`'s with
   `CenterFill::Empty`, and `dest` is the box in pixels (`frames::px`)
   widened by its `outset`. Keep it inside the `paint_lifted` closure, so
   the frame keeps its lift. If 1658 is done first, keep its fill.
4. Look at the motion: `cargo shuyi frame-png <out.png> --wait 31.6
   --every 0.1 --count 12 --columns 3 --scale 1` (a face coming in; one
   `--wait` takes at most 33 s) and `--wait 30 --wait 6.8 --every 0.0667
   --count 12 --columns 3 --scale 1` (the first face leaving), in a build
   with the private assets.
5. Look for other panels that slide past the screen's edge (a banner, a
   window easing in) and list them in the Completion notes. One that shows a
   squeezed frame gets its own ticket.

## Acceptance criteria

- [ ] In the characters shot, at a moment when a face's frame is half
      off the left edge (and one half off the right), the frame's sprite
      items lie where a whole frame would, cut at the buffer: no corner
      piece on screen at the edge it crosses (a test in
      `crates/ui/src/cinematic/shot_tests.rs` reading the buffer's
      sprites, in the picture look).
- [ ] The same while the box is wholly on screen but within 43 px of
      either edge: the frame has the size it has in the middle of the
      screen, cut at the buffer.
- [ ] The name's plate is cut the same way at both edges (the same test).
- [ ] The Completion notes list the other sliding panels looked at.
- [ ] A conversation's frames don't change.
- [ ] Step 4's two picture sheets, which hold the still-whole-on-screen
      moment, show no border jumping at the edge; they are in the private
      repository's `pictures/pr/0885/`, linked from the PR (ADR-0146).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the characters shot's frame sprites half off each edge, and in
  the last 43 px before each.
- Snapshot / integration: the glyph-look snapshots are unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*

### For the Act 1 playtest (1064)

- The opening's portraits slide in and out of the screen without a frame
  squeezed against its edge.
