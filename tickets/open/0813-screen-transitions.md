---
id: "0813"
title: Transitions between screens (title, scenes, battle)
type: feature
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0801"]
nick_input: decision
completed:
---

# 0813 — Screen transitions

## Context

Screens replace each other instantly (screen stack, ADR-0017, ticket 0205): title →
mode select → lead select → scene → battle → scenes → "To be continued". Only
music fades (0212). Found while listing Chapter 1 gaps (2026-09-29).

How screens change is look and feel, so Nick decides; don't add a transition
as if it were decided.

## Nick input

**Decision** with the `ask-nick` skill. Show each option as a short recorded
or animated mockup (an Artifact page that plays it), for example:

- **A. Instant cut** (today).
- **B. Fade to black and back**, about 0.3 s each way (*tunable*).
- **C. Glyph wipe:** cells turn to blank row by row or column by column.
- **D.** "Describe your own."

Sub-question: the same transition everywhere, or only between big steps
(scene ↔ battle) and a cut inside menus.

## Scope

**In:**
- A transition done in `ui` over the glyph buffer (e.g. dimming every
  cell's colours toward black), driven by the frame clock `ui` already gets
  (ADR-0004: no clock in `core`). Input is ignored while it plays.
- The transition covers **everything in the frame**: cells, rectangles and
  sprite items (0231, ADR-0038), so portraits and any sprite skin fade or
  wipe with the text. `GlyphBuffer::dim` changes only cells; if 0231 is
  done, treat items as well (rectangles by colour, sprites by `opacity`,
  or cut them for a wipe). If it isn't, add a line to 0231.
- Used between the screens Nick names.
- Respect 0805's animation setting if it exists (`anim_speed`): Fast halves
  the time. If 0805 isn't done, add a note there.
- Record the choice in `docs/design/look-and-feel.md`.

**Playdate:** if 1044 (the Playdate title screen) is done, give the
transitions a Playdate paint too, chosen by `ctx`'s `SkinSet` (1037);
if not, 1044 does it.

**Out (do not do):**
- Transitions inside the battle screen (phase banners, combat playback).
- Chapter title card (0812).

**On the engine's transitions** (the engine's redundancy sweep of 2026-11-28): engine#2339 builds the cut,
fade, wipe and dissolve over cells, rectangles and sprite items, with
input held while one plays and a one-bit paint. So this ticket is Nick's
choice of look (and where it applies), plus one call to 2339's
transition where the game's screens change. The game writes no blend,
no clock, no input lock and no Playdate paint. The time comes from the
game, so 0805's `anim_speed` Fast halves it. Mockups made for Nick's
choice before 2339 lands go to it as its acceptance examples.

**Landed** (the pin move of 2026-12-15): engine 2339 (PR #991) gives the
cut and a fade through a colour on a veil every painter draws, and
engine 4105 (PR #993) the wipe (`TransitionLook::Wipe`, an `Edge`) and a
Bayer-ordered dissolve (`TransitionLook::Dissolve`); a screen plays one
through `Ctx::transition_look` (`cargo shuyi docs transition`). Show
Nick the dissolve too, beside A–D, and make the mockups with the real
looks. `docs/design/look-and-feel.md` already decides a few fades
(Game Over, victory into darkening, the title menu into the cinematic):
those are not a general rule, so ask about the rest.

## Implementation steps

1. Run the decision; record it.
2. Add the transition to the screen stack or `ui::flow` so any `Transition`
   can request it.
3. Harness tests use the existing frame stepping to run it to the end.

## Acceptance criteria

- [ ] Nick's choice is recorded.
- [ ] Unit: the transition's colour at 0 %, 50 % and 100 % of its time.
- [ ] Harness: title → New Game still reaches the same screens; input during
      a transition is ignored.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: transition blend.
- Snapshot / integration: a mid-transition snapshot; existing flow tests
  still pass.

## Completion notes

*(Filled in by the session that completes the ticket.)*
