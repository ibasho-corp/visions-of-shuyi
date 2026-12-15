---
id: "0884"
title: "The opening's map shots move: flowing water, swaying trees and the map's other clock-driven looks"
type: bug
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0884 — The opening's map shots move

## Context

Nick, 2026-12-14, watching the title's opening cinematic in the picture
look: "the animated tiles don't animate in the cutscene". On the battle
map the same water flows and the same trees sway.

Why: the two features never met.

- **The map shots** (0817, 0827, and 1154, which moved the map picture
  and the pan to the engine) paint each battle's map **once**, when
  `CinematicPlayer::new` builds the shot (`crates/ui/src/cinematic.rs`,
  `Stage { scene, picture }`), from `battle_scene`, which makes a
  `MapScene::new` whose `clock_ms` is 0. Each frame pans over that one
  picture (`paint_pan`). A shot with an `action` paints its scene again
  each frame, but still with `clock_ms` 0: the `clock_ms` in
  `Built::scene` is the action's clock for `action_state`, never put on
  the scene.
- **Moving tiles** (1315, ADR-0131; trees 1315/`sprite/trees.rs`) draw a
  tile's frame from the scene's `clock_ms`
  (`crates/ui/src/map_view/sprite/moving.rs`, `frame_skin`). The battle
  sets it each frame (`crates/ui/src/screens/battle/mod.rs`,
  `scene.clock_ms = clock_ms(ctx)`). 1315 tested the sprite skin with a
  scene at several clocks; it never named the cinematic, which builds its
  own scene, and the cinematic's tests and snapshots are of the glyph
  look's cells, where water doesn't move.

Everything else the map skin draws from `clock_ms` is frozen in a map
shot the same way: the units' idle bounce (`sprite/units.rs`,
`BOUNCE_MS`), the edge arrows' pulse (`map_view/edges.rs`), the dark's
glow and eyes (`map_view/darkness.rs`).

A cinematic draws every frame from the time alone (ADR-0060): the
scene's clock must come from the shot's time, never from a real clock,
so a test and `frame-png` at a time stay the same picture.

## Nick input

None. The tiles move as they do on the battle map; nothing new is
decided.

## Scope

**In:**
- A map shot's scene carries a clock taken from the cinematic's time
  (the time since the cinematic's start, `moment.t_ms`, so water doesn't
  jump at a cut between two shots of one map), in both the still pan
  and the shot with an action.
- What the shot shows then moves as on the battle map: moving tiles,
  swaying trees, the units' idle bounce, the dark's pulse. Each keeps
  its own rules for standing still (idle motion off, a graphics tier
  below its own: the Playdate's water stays still, as on its battle
  map).
- Keep a map shot cheap. Painting the whole map each frame is what the
  picture-once design avoided. Pick and record in the Completion notes:
  - a picture per distinct frame of the map's loop (the moving tiles'
    frames repeat: `TileFrames` has a loop; the units' bounce has
    `BOUNCE_MS`), cached on the `Stage`, or
  - painting only the cells on screen each frame from the scene with
    its clock, or
  - another way, if `cargo shuyi bench` (or a frame-time check of the
    title, `shuyi-perf`) shows it within the PC budget, and the Playdate
    is unchanged (it paints no moving tiles).
- One place sets a map scene's clock for a cinematic, so a later
  clock-driven look is in the shots without a change here.

**Out (do not do):**
- New moving art or new kinds of motion.
- The portraits' frames at the screen's edge (0885) and key caps in the
  debug hint (0266).
- Snapshot tooling for the picture look (1516).
- The talk, characters, logo and combat shots: they already draw from
  the time.

## Implementation steps

1. Estimate the production lines first (ADR-0092): about 60 to 120
   (the clock on the scene, the cache or the per-frame paint, and the
   painter's change).
2. In `crates/ui/src/cinematic.rs`, give `Built::scene` the moment, and
   set `scene.clock_ms` from it. Make the still pan paint from a scene
   with that clock too (by the way chosen in Scope).
3. Check `MapPicture::paint` and the engine's `paint_pan`
   (`shuyi_ui::cinematic`): if the engine's picture can't hold more
   than one frame cheaply, keep the cache on the game's `Stage`. No
   engine change is expected; if one is needed, follow the
   `engine-change` skill (Nick's OK first) and keep the game working
   meanwhile.
4. Tests (below), then the gates.

## Acceptance criteria

- [ ] In a map shot over water, the sprite items drawn for a water tile
      differ at two times that fall on different frames of its loop, and
      are the same at one time drawn twice (a test in
      `crates/ui/src/cinematic/shot_tests.rs` or beside it, with the
      `test_auto` tileset as `map_view/sprite/moving.rs`'s tests use it).
- [ ] The same in a map shot with an action.
- [ ] With idle motion off, the water shows its first frame in a map
      shot, as on the battle map.
- [ ] A unit's idle bounce shows in a map shot as it does on the battle
      map at the same clock.
- [ ] `cargo shuyi frame-png` of the title cinematic at two times a few
      hundred milliseconds apart shows the water in two frames (pictures
      in the PR, cropped as ADR-0118 says).
- [ ] The title's frame time stays within the PC budget
      (`docs/targets.md`); the numbers are in the Completion notes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the map shot's sprites at two clocks and at one clock twice;
  idle motion off; a shot with an action.
- Snapshot / integration: existing cinematic snapshots unchanged (the
  glyph look has no moving tiles); `title_cinematic` tests still pass.

## Completion notes

*(Filled in by the session that completes the ticket.)*

### For the Act 1 playtest (1064)

- The opening's water and trees move like the battle map's.
