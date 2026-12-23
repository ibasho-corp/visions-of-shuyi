---
id: "1431"
title: "The pointing hand is cut in half at the screen's left edge (Guides, Loadouts)"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1431 — The pointing hand is cut in half at the screen's left edge (Guides, Loadouts)

## Context

Nick, 2026-11-29, playing the Linux package on a Steam Deck: "the Guides screen
cuts off at top left even though its not filling the viewport".

**Two things were cut there.** 1460 fixed one: the list's title plate stood on
the screen's top row, and the box is now a row lower (`AREA_FRAMED`,
`crates/ui/src/screens/battle/glyph/guides.rs`). The other is still cut, on
every platform: **the white hand that points at the focused topic is half off
the screen.**

**Cause.** In the picture look `focus_row` (`crates/ui/src/frames/cursor.rs`)
draws the hand left of the focused row: `hand_dest` puts its 14 pixels at
`row.x - 15`. The Guides list starts at column 2 (`LIST_X`) and its focused row
one column before it, at pixel 8. So the hand starts at x = -7, and half of it
is cut (its nudge toward the row shows at most 2 pixels more). Seen in a
picture of Guides at 1280 × 720 on 2026-12-22. It may not be what Nick saw:
his report is older than the hand (1382, 2026-12-03), so the title plate is
the other candidate, and one look on the Deck settles it (below).

**The same arithmetic holds in Loadouts** (Preparations): the units list's box
starts at column 0 (`LOADOUT_BOXES_FRAMED` in
`crates/ui/src/screens/preparations/glyph.rs`) and its focused row at column 1.
Read from the code, not yet seen in a picture. A row must start at column 2 or
later. The shop's and the save screen's rows do.

The console is 160 × 45 cells, a 1280 × 720 picture; the Deck shows it at × 1
with a bar of 40 pixels above and below (ADR-0145). So what the PC shows at
scale 1 is what the Deck shows, and no Deck is needed to work on this.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the cause found on the
PC; the stale console sizes and the search on the Deck dropped.

## Nick input

None. A plain bug.

## Scope

**In:**
- Guides and Loadouts in the picture look: the hand whole, at rest and through
  its nudge.
- A guard over every screen that draws the hand.

**Out (do not do):**
- The glyph look: it has no hand, so its layout and snapshots stay as they are.
- The hand's size and nudge at each window scale (1454), the cursor on the
  engine's own screens (1453), the frame's size on the Deck (0935, done).
- Moving the hand itself (inside the row or over the text): 1379 decided where
  it points from.

## Implementation steps

About 20 production lines, 150 changed with tests.

1. **The guard first, failing.** In `problems`
   (`crates/ui/src/frames/guard_tests.rs`), which most screens' tests already
   call through `assert_apart`, add: every `ui/hand.png` sprite's `dest` lies
   inside `buf.pixel_bounds()`. Guides' test
   (`crates/ui/src/screens/battle/glyph/guides.rs`) must fail by it. In the
   Loadouts test the units list must be the one with the cursor
   (`ListState::Focused`, not `Chosen`), or no hand is drawn there.
2. List the callers of `focus_row` (`frames.rs`' menus, Guides, Rewind, the
   shop, Preparations, the save screen). Give each one without an
   `assert_apart` test on a focused row one. Fix any other row the guard finds
   in the same way as below.
3. **Guides:** in the picture look move the list one column right, by a `dx`
   beside the existing `dy` (`frames::place(ctx, 0, 1)`), for the topics, the
   focused row, the divider, the text and the picture with its frame. The
   constants stay for the glyph look. The text's 60 letters still fit.
4. **Loadouts:** move the three framed boxes one column right, the stock a
   column narrower. They must stay two columns apart (1460's rule), which the
   guard checks. The stock needs 46 cells and has far more.
5. Look at both with `cargo shuyi frame-png`, at 1280 × 720 and at the Deck's
   1280 × 800: Guides on every topic, for anything else cut at an edge, and
   Loadouts with the cursor in the units list. The pictures aren't committed
   (ADR-0146). The tests in `glyph/guides.rs` already hold the box, the text's
   width, the long list, the frame and the plate; add a test that a part lies
   inside `PC_SCREEN` only for one they don't hold.
6. The guard's module doc still gives an old console (114 × 32 cells,
   912 × 512): correct it to 160 × 45 and 1280 × 720.

## Acceptance criteria

- [ ] The guard fails on Guides before the fix and passes after, on every
      screen that calls `focus_row`.
- [ ] In Guides and Loadouts the hand's left edge is on the screen in the
      picture look, and the topic's text and picture are whole.
- [ ] The glyph look's snapshots of both screens are unchanged.
- [ ] No Guides topic has anything cut, at 1280 × 720 and 1280 × 800.
- [ ] The completion notes have one line under `### For the Act 1 playtest
      (1064)`: on the Deck, does anything on the Guides screen still look cut?
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the guard itself finds a hand painted for a row at column 1, and none
  for one at column 2 (beside the module's other `found` tests).
- The guard on Guides, Loadouts and every other screen with the hand.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
