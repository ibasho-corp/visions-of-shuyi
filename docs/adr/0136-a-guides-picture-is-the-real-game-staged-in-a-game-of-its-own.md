# ADR-0136: A Guides picture is the real game, staged in a game of its own

- **Status:** Accepted
- **Date:** 2026-11-28
- **Related tickets:** 0469 (Guides), 1321 (Vix's box); extends ADR-0038
  (graphics are a skin) and ADR-0054 (a screen's view and skin)

## Context

Nick picked an **acted loop** for every Guides topic (ticket 0469,
`docs/design/tutorial.md`, *A picture of each topic*): a few seconds of
the topic happening, such as the cursor walking round, a unit moving, a
forecast and an attack. The same loop goes in Vix's box (1321). ADR-0038
says a picture is a frame of the real game's screen painted by the
skins, never cells drawn for it. Bought art shows only in builds that
have it (ADR-0040).

Three ways were weighed:

1. **Recorded frames** (an APNG per topic made at build time). It is
   out of date as soon as a look or a theme changes, it can't follow the
   player's look, theme or keys, and a build with the bought art can't
   ship the files of one without it.
2. **A scene played by hand**, like the cinematics (`CinematicPlayer`:
   a map and the units' walks and strikes, drawn from the time alone).
   The cinematics have no cursor, ranges, path, threat arrows, menus,
   forecast, rewind list or level-up. Teaching those would copy the
   battle screen's modes into a second player, which would drift from it.
3. **The game itself**: a battle started from its file, the player's
   actions fed in at their times, its frame cropped.

## Decision

**3.** A picture is data, in `data/guide_pictures.ron`
(`trpg_content::guide_picture`). Each picture gives a topic, a battle, the
cell its crop is centred on, and steps: `Wait(seconds)`,
`Act("<action>")`, and `Show((column, row))`, which moves the crop to
where the topic has gone (the forecast in the side panel, a fight's
stage). The content check refuses an unknown topic, battle or
action, a second picture for a topic, and a loop that isn't more than 0
and at most 8 seconds long.

The ui plays it (`screens::battle::guides::picture::Picture`):

- **Its own game.** A `Game` over a `Ctx` of its own, made with
  `Ctx::from_content` on a clone of the content, started with
  `game::start_on_battle`, as `frame-png --battle` and the bench do. The
  staged context copies what paints: the settings (look, zoom, theme,
  language), the map skin, the screen, the platform, idle motion, the
  lead and the layout. Nothing else carries over. It has no tips, no
  lessons, its storage is in memory and its sounds are never played. Its
  clock is its own.
- **The steps** go through `Game::act`, as if their keys were pressed,
  and time goes through `Game::frame`. `Show` only moves the crop. Past the last wait, the context
  comes back (`into_ctx`) and the battle starts afresh.
- **The view** carries the crop: a `GlyphBuffer` of the cells around the
  centre (the frame `blit` into one the crop's size, as the harness's
  `snapshot_of` does), sprites and all. The skin blits it into its
  frame. Guides shows 32 × 12 cells under the text.
- **Only at the `Full` graphics tier** and in the PC's skins
  (ADR-0131). The Playdate (`Reduced`) has none, as Nick decided.

The real game is never touched: a picture holds only `&Ctx` of it.

## Consequences

- A picture always looks as the game does, in the player's look and
  theme. When a screen changes, its picture changes with it, and a
  script that no longer does what it says shows that. The ui's test plays
  every picture's loop and reads the staged battle's scene (ticket 0469).
- The pictures name the game's own battles, which are private (ADR-0117).
  The public stand-in has none, so a fork's Guides has no pictures.
- Each picture costs a second battle's update and draw while it shows.
  That is one battle on the PC and the web. A clone of the content is
  made each time the highlight moves.
- A topic whose moment the staged battles' openings can't reach (a level
  up, low HP) needs a battle staged for it: a
  battle file of its own, or steps that play up to it.
- Vix's box (1321) uses the same `Picture` with a smaller crop.
- **No engine change.** The engine has no "copy this rectangle of one
  buffer into another at an offset" call; the double `blit` through a
  buffer the crop's size stands in for it, as in the harness. Accepted
  (`docs/engine/friction.md`).
