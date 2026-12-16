---
id: "1431"
title: "The Guides screen cut off at its top left on the Steam Deck"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1431 — The Guides screen cut off at its top left on the Steam Deck

## Context

Nick, 2026-11-29, playing the Linux package on a Steam Deck (engine ticket
3032's listening copy: this game's `main` at 2a4ab1af on the scratch branch
`scratch/engine-3032-listen`): "the Guides screen cuts off at top left even
though its not filling the viewport".

The Guides list (0458, `crates/ui/src/screens/battle/guides.rs`) is pushed
over the battle and painted by the battle skin in a fixed box
(`crates/ui/src/screens/battle/glyph/guides.rs`: `AREA`, `LIST_X`,
`TEXT_X`, `PICTURE`). Since 0469 the highlighted topic's picture plays under
its text (`guides/picture.rs`): a staged game whose map is cropped around a
cell (`Picture::centre`) into `PICTURE`. On the Deck the frame was drawn at
× 1 in a 1280 × 800 screen (0935 is that), so "not filling the viewport" is
the frame's border; what is cut off is inside the frame.

Not known yet: whether it is the list's box, the text or the picture that
loses its top-left, in which topic, and whether it happens off the Deck too.
Two likely places: the picture's crop near the map's top-left corner (a
centre whose crop would start at a negative cell), or something painted in
window coordinates rather than the frame's at a window bigger than the frame
(an engine placement problem, which then goes to the engine with the
`engine-change` skill).

2026-12-03: 1459 replaces the picture's centre cell with a region and
fits it to each box (Nick: important parts cut off in the pictures), and
1460 keeps every window's frame on screen and apart. Either order: if one
of them lands first, reproduce this on its result and say here whether
the cut is still there.

2026-12-03 (1459 done): the picture's frame now starts at
`frame_at(region, box, screen)`, clamped onto the staged screen (a
property test: every region that fits is whole and the frame is on the
screen), so a crop starting at a negative cell, the first suspect
above, can't happen for the picture. The Deck reproduction itself
wasn't run (no Deck in 1459's session); on the PC at × 1 the
Guides screen's pictures (`frame-png`) show no top-left cut. Still to
check on the Deck: the list's box and the text.

2026-12-03, 1460: in the picture look the Guides box was on the screen's
top row and its title's plate ("Guides", at its top left) was cut by the
screen, at every window size. 1460 moves the box a row down there
(`glyph::guides::AREA_FRAMED`, its list as long). If what Nick saw was
that plate, this ticket may be done by 1460: reproduce it on the Deck
first.

2026-12-15 (ticket 0267): the console is now 114 × 32 cells, a 912 × 512
picture (16:9, ADR-0145); on the Steam Deck it is drawn at × 1.40 with thin
bars at the top and bottom, and the Guides box spans the 114 columns. Check
the repro on the new grid before building anything.

## Nick input

None. The session reproduces it with `cargo shuyi frame-png` at the Deck's
size (1280 × 800, the `desktop` target), every topic in turn. Only if no
picture shows it does it ask Nick for a Deck screenshot (Steam + R1 in Game
Mode) of what is cut off.

## Scope

**In:**
- Reproduce: Guides open on each topic, at 1280 × 800 and at the frame's own
  800 × 512, as pictures.
- Find the cause and fix it in the game, so the whole screen (box, list,
  text and picture) is inside the frame at every topic.
- A test that fails before the fix: a snapshot of the topic that was cut, or
  a test that every topic's picture crop stays inside the map and `PICTURE`.

**Out (do not do):**
- The frame's size on the Deck (0935) or the Deck's full screen (engine
  ticket 3012).
- New topics or pictures (1427).
- An engine fix: if the cause is the engine's placement, write the engine
  ticket with the `engine-change` skill and leave this ticket waiting on it.

## Implementation steps

1. Take `frame-png` pictures of Guides on every topic at 1280 × 800 and
   800 × 512 (the battle with its map menu open, then Guides).
2. Find which part is cut off and why; check `Picture`'s crop against the
   map's edges and the skin's rectangles against the frame.
3. Fix it, add the test, and put the before and after pictures in the PR.

## Acceptance criteria

- [ ] Pictures at 1280 × 800 show every topic's Guides screen whole.
- [ ] A test that failed before the fix passes.
- [ ] The cause is named in the completion notes (the game's, or an engine
      ticket's number).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the crop stays inside the map and the picture's rectangle for every
  topic, if that is the cause.
- Snapshot: the Guides screen on the topic that was cut.

## Amended by the 2026-12-04 retro

From the [retro of PRs #846–#956](../../docs/research/retro-2026-12-04-prs-846-956.md).

Re-check this on the Steam Deck after #982 (1460) before building anything (T1). The Deck shows the same 100×32 console, and #982 fixed about 20 windows cut at the top or overlapping and added a geometry guard. If #982 fixed it, close this with that evidence.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
