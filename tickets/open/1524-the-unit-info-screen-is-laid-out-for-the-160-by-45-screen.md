---
id: "1524"
title: "The unit info screen is laid out for the 160 × 45 screen"
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0267"]
nick_input: none
completed:
---

# 1524 — The unit info screen is laid out for the 160 × 45 screen

## Context

Ticket 0267 made the PC console 160 × 45 cells (1280 × 720, ADR-0145).
The unit info screen (`crates/ui/src/screens/battle/glyph/info.rs`)
spans the whole map view and side panel (`INFO`, 160 × 43), but its
painter places everything at fixed cells from the screen's top left
(`PORTRAIT`, `LEFT_X`, `MID_X`, `RIGHT_X`, `EFFECT_X`, fixed rows 1–16,
the HP bar's `Rect`), laid out for 100 × 30. On the new screen its
contents sit in the top-left two thirds of a big empty panel. 0267 tried
a 100 × 30 window centred over the map and backed out: a dozen places
draw at absolute cells, not through the `Pen`.

## Nick input

None. Verified by the info screen's tests and `frame-png` pictures at
1280 × 720 and 1920 × 1080; what is left to judge by playing goes on the
Act 1 playtest's checklist (1064).

## Scope

**In:**
- Every cell the painter draws is placed from the info box's own corner
  (an origin on the `Pen`, and `PORTRAIT`, the HP bar, the supports'
  rows through it), then the box is a 100 × 30 window centred over the
  map and the side panel, or its columns spread over the 160 columns,
  whichever reads better in the pictures (the agent's choice; say which
  in the PR).
- The picture look's frame (`INFO_FRAMED`), the unnamed enemy's page, the
  Playdate's pages untouched (`layout::info_pages`).
- Guides' picture regions on the info screen (private
  `content/data/guide_pictures.ron`: Tip "skills", its second region) moved
  with it.
- Snapshots re-recorded, each looked at.

**Out (do not do):**
- What the screen shows (its rows and wording).
- The Playdate's info pages.

## Implementation steps

1. Give `Pen` an origin and route every draw in `glyph/info.rs` through
   it; tests unchanged must still pass at origin (0, 0).
2. Move the box; fix the tests that read fixed cells by deriving them
   from `INFO`.
3. Guides' region, snapshots, pictures.

## Acceptance criteria

- [ ] At 1280 × 720 the info screen's contents are centred or spread,
  nothing stranded in a corner (pictures in the PR).
- [ ] `frames::guard_tests` pass for the info screen.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: the info screen's tests, the skill tests that
  read it, re-recorded snapshots.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
