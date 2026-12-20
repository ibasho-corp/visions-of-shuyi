---
id: "1370"
title: "Chapter 1's maps get their drifting effects and touches"
type: content
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["1362", "1334", "1547", "1315", "1316", "1550"]
blocks: ["1064"]
nick_input: answer-first
completed:
---

# 1370 — Chapter 1's maps get their drifting effects and touches

## Context

1362 records Nick's picks for Chapter 1's battle maps (the battle (0803; the green before the chapel, 0741)): each
map's drifting effect and density, moving tiles, touches and creatures,
and any story moment that changes them. The systems are built by 1334
(map touches and creatures), 1315 (moving tiles) and 1316 (drifting
effects); this ticket only sets Chapter 1's data.

Split from the chapter's single ambience ticket (2026-11-26): the sound
beds are 1335's.

**2026-11-28 (1316):** a battle file names its drifting effect in one
line, `effect: "leaves_summer"` (`assets/battles/README.md`); the
effects are `petals_spring`, `leaves_summer`, `leaves_autumn`,
`snow_light`, `ash` and `fireflies` (`assets/effects/README.md`). No
trigger changes one mid-battle, and there is no density field: a
lighter or heavier loop of ByteWright's pack is a new effect file, and
an opacity a field when 1362 asks for one.

**2026-12-02 (1362's answer, `docs/design/look-and-feel.md`, *Chapter
1's battle: what drifts and what lives there*):** the one battle,
`ch01`, gets exactly these:

- **Drifting effect:** `effect: "leaves_autumn"`, as the effect file is
  (full strength: no fainter version, no new effect file).
- **Moving tiles:** 0096's, as built (river, swaying trees, lamps), but
  the trees become **autumn trees**: Rogue Adventure's red variant of
  the same trees, the `_s_03` sheets of its `animated-trees` (bought,
  `library/elv-games/tilesets/rogue-adventure/`, already credited), in
  place of the olive `_s_01` frames the `rogue_adventure` tileset's
  `trees` (big and half) cut today. Only `ch01.map` uses that tileset
  (2026-12-02), so the swap is the tileset's art alone; the half-size
  trees are cut from the red frames the way the olive ones were. The
  grass stays as it is.
- **Creatures:** rabbits, a songbird, a duck and a butterfly, in
  *Ambient Critters*' `forest_autumn` colours; *Claude's starting
  rule:* about five, two of them rabbits. No snail, hare, heron,
  dragonfly or others.
- **No story moment:** nothing changes mid-battle.

**2026-12-19 (1521's answer, `look-and-feel.md`, *Cloud shadows*):**
`ch01` also gets **cloud shadows** under the autumn leaves (Nick: "5
A"). A battle naming two effects is 1550's build, so this ticket waits
on it and names both in the form 1550 builds (for example
`effects: ["cloud_shadows", "leaves_autumn"]`, the shade first, under the
leaves).

**2026-12-20 (1550):** built. A battle file's `effects` is a list,
painted bottom first, and replaces `effect` (`assets/battles/README.md`);
`ch01.ron` takes the line above as it is. The cloud shadows have no
picture file: the game makes their frames while it runs (ADR-0147), so
this ticket imports and credits nothing for them. Options' *Cloud shade
on units* keeps them off the units (`docs/design/options.md`).

The chapter's battles and maps are in the private repository's
`content/` (ADR-0117), so the data changes go through the
`content-change` skill: a pull request there first, then this ticket's,
which moves `assets-private.rev`.

## Nick input

**Answer first:** 1362. Nothing to check after merge: verified by
tests and `frame-png` strips; what's left to judge in play goes on
1064's checklist.

## Scope

**In:**
- `battles/ch01.ron` names `cloud_shadows` and `leaves_autumn` (1521,
  in 1550's form) and the four creatures 1362 picked (Context,
  2026-12-02).
- The `rogue_adventure` tileset's trees, big and half, drawn from
  Rogue Adventure's red `_s_03` sheets (bought art in the private
  `game/`, through `content-change`; its credit's `private` list
  updated if the path is new).
- ~~The four creatures' `forest_autumn` sheets imported and credited, if
  1334 imported other colours.~~ Done by 1547 (2026-12-19): the rabbit,
  songbird, duck and butterfly are in `assets/data/critters.ron`, their
  `forest_autumn` sheets in the private `game/effects/critters/`, credited.
  `ch01.ron` names them as `critters: {"rabbit": 2, "songbird": 1, "duck":
  1, "butterfly": 1}` (`assets/battles/README.md`); the duck starts on
  plain beside water by itself (its `by_water`).
- No story moment (1362 picked none).

Anything on the map goes in the map scene and is painted by the map
skins (ADR-0038); this ticket only names data the systems already read.

**Out (do not do):** sound beds (1335); the systems themselves;
other chapters; script lines.

## Implementation steps

1. Read 1362's answer and the systems' data formats (1334, 1315,
   1316).
2. Edit the private content (`content-change`); import anything new.
3. `frame-png` strips of each map; run the gates with the private
   content checked out.

## Acceptance criteria

- [ ] A content test: `ch01` names `cloud_shadows` and `leaves_autumn`, in that order, and exactly the
      four creatures 1362 picked.
- [ ] The `rogue_adventure` trees (big and half) are Rogue Adventure's
      red autumn frames, still swaying (a `frame-png` strip).
- [ ] A test: the chapter's recorded playthrough replays identically.
- [ ] `frame-png` strips of each map in the PR (cropped, ADR-0118).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Content: the chapter's data loads and names known effects and
  creatures.
- Scene: a map's scene holds its picked effect (read from the scene,
  not cells).

## Lesser targets

The data is the same everywhere; the tiers (1314) decide what plays
(the Playdate shows the map still). GBA: no target.

## Completion notes
