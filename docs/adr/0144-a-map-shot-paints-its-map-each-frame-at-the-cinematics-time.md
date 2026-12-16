# ADR-0144: A map shot paints its map each frame, at the cinematic's time

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 0884
- **Amends:** ADR-0061 ("A shot with no action is painted once when the
  player is made")

## Context

A cinematic's map shot (ADR-0060, ADR-0061) paints a battle's map from a
`MapScene` that `battle_scene` builds, whose `clock_ms` was 0. A shot
with no action painted that scene once, when the player was made, and
panned over the picture. A shot with an action painted it again each
frame, still at clock 0.

The map skins draw several looks from the scene's clock: moving tiles
and swaying trees (ADR-0131, ticket 1315), the clouds' drift, the
effect arrows' bounce, the dark's glow and eyes, the edge arrows' pulse.
The battle sets the clock each frame; the shots never did, so in the
opening's map shots the water stood still (Nick, 2026-12-14).

0884 offered three ways to keep a shot cheap: a picture per distinct
frame of the map's loop, cached; painting only the tiles on screen; or
painting the whole map each frame, if the numbers allow it.

## Decision

1. **One place gives a shot's map its clock**: `Built::scene` in
   `crates/ui/src/cinematic.rs` sets `clock_ms` to the time since the
   cinematic's start (`Moment::t_ms`), never a real clock (ADR-0060: the
   same time is the same frame). Across a cut between two shots of one
   map the clock goes on, so the water doesn't jump. A look added to a
   map skin later moves in the shots with no change here.
2. **Every map shot paints its scene each frame**, at that clock, with
   or without an action: the whole map, by the skin `ctx` has then, as
   the action shots already did. The picture painted when the player is
   made stays, for where the pan's points are in its pixels and for a
   frame that can't be painted.
3. Each look keeps its own rules for standing still (idle motion off, a
   graphics tier below its own); the shot only gives it the clock.

## Consequences

- The opening's water, trees and lamps move as on the battle map.
- A still pan costs what an action shot costs. Measured headless on the
  title, with the bought art, on Nick's machine (2026-12-15, draw time
  per frame): the still pan 0.09 ms before, 1.4 ms after; an action
  shot 2.0 ms, as before; the Chapter 1 battle map 1.07 ms; a frame at
  60 a second has 16.7 ms. The bench (`docs/targets.md`) has no title
  scenario: the PC's budget in instructions isn't measured for it.
- The Playdate paints its one-bit map each frame in a still pan too, as
  it already did in the title's action shots (shots 5, 7, 9, 10 and 11):
  the title's slowest frame there is unchanged. Its water stays still
  (`Reduced`).
- A test of a map shot's scene compares its units, or a scene with the
  clock set: `scene(t).clock_ms` is `t` in milliseconds.

## Alternatives considered

- **A picture per distinct frame, cached** — the loop isn't one number:
  each moving tile has its own, the arrows bounce on 375 ms, each pair of
  eyes in the dark blinks on its own beat, and the clouds drift on no
  loop. A cache keyed by them would need a change here for each new look,
  which decision 1 rules out.
- **Painting only the tiles on screen** — cheaper again, but the picture
  behind the screen is then a part of the map, not the whole: every
  snapshot of a pan (which shows the backdrop whole) changes, and a tall
  picture (a tree, a lamp) or the dark's glow at the edge of the part
  needs a margin to come out the same. Worth it if a bigger map makes a
  shot slow; not now.
