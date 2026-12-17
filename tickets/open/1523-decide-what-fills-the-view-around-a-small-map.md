---
id: "1523"
title: "Decide what fills the view around a small map"
type: design-decision
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1522"]
nick_input: decision
completed:
---

# 1523 — Decide what fills the view around a small map

## Context

On the 160 × 45 console (ticket 0267) the battle's map view is 130 × 43
cells. Zoomed out (2×, ticket 1522) it shows 32 × 21 tiles, more than
Chapter 1's 24 × 16 map, so the map sits in the middle of a black field.
Nick (2026-12-15), picking the 4× / 2× zooms: "we should fill the void
in the zoom out toggle with something more interesting than blackness".
The same space shows around any map narrower or shorter than the view
(small skirmish maps at 4× too).

2026-12-16 (ticket 1522, built): the title cinematic's last map shot
(the whole field at 2×, song time 1:44.5) shows the same black round
Chapter 1's map on the 1280 × 720 screen (768 × 512 of it in the middle):
whatever fills the battle's view may fill it too, or say why not.

## Nick input

**Decision** (asked before building, with the `ask-nick` skill, pictures
in the picture look of Chapter 1 zoomed out at 1920 × 1080, real
renders or mockups made from them): what fills the space around the map.
Options to show, each drawn from a real game:
- the map's own edge terrain continued outward and darkened (as many
  SNES/GBA tactics games do past a map's playable edge);
- a picture of the place behind it, darkened (the battle's backdrop, as
  Fire Emblem Engage frames its map views);
- a table or parchment the map lies on, like a war map (Triangle
  Strategy's diorama table, Unicorn Overlord's map board);
- drifting cloud or mist over dark ground;
- describe your own.

## Scope

**In:**
- The decision, recorded in `docs/design/look-and-feel.md` (*Zoom*),
  and the GDD's part if it describes the map view.
- A build ticket for the answer (`write-ticket`), blocked by this one.

**Out (do not do):**
- Building it (the follow-up ticket).
- The glyph look and the Playdate.

## Implementation steps

1. Render Chapter 1 zoomed out at 1920 × 1080 with each option (a
   mockup is fine: the map from a real render, the fill painted around
   it from bought art; never hand-drawn character art).
2. Ask Nick (`ask-nick`, the question pop-up, an artifact page with the
   pictures side by side).
3. Record the answer and file the build ticket.

## Acceptance criteria

- [ ] Nick's answer and the rule are in `look-and-feel.md`.
- [ ] The build ticket exists and names this one in `blocked_by`.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
