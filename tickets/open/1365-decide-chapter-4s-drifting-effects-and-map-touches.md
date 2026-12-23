---
id: "1365"
title: "Decide: Chapter 4's drifting effects and map touches"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1398"]
blocks: ["1064"]
nick_input: decision
completed:
---

# 1365 — Decide: Chapter 4's drifting effects and map touches

## Context

Nick (2026-11-23) wants the game to have more life, taking from Stardew
Valley's small touches (drifting petals, hit particles, birdsong) without
copying a life sim, "chapter by chapter". His full words are in 1322.

Two palette decisions, both done, say *what kinds* of life the battle map has
(`docs/design/look-and-feel.md`): **0096** (moving tiles; drifting petals,
leaves, snow, ash, fireflies, and cloud shadows from 1521; the battle map
only) and **1323** (hit particles; dust, splashes and creatures on the map).
This ticket picks, for Chapter 4's battle maps only, which of them each map
gets, so the chapters differ from each other and each fits its story. 1362 is
Chapter 1's, already answered: ask as it did.

1327 picks the chapter's sound beds; one round with Nick may ask both.

Chapter 4's maps, by battle id:

- `ch04`: Veyne Hall stormed (0850), the hall and the ground outside it on
  one map.
- `aldwater` (*Aldwater Toll Bridge*) and `millhaven_road` (*Millhaven
  Road*), the fixed skirmishes (1071).
- `act1_random_road`, `act1_random_ford` and `act1_random_ash`: the world
  map's random skirmishes, the battles a player repeats most. They open with
  the world map in Chapter 4 and no other effects ticket names them.

Each map's mood, time of day and beats are in the chapter's beat sheet and
battle files (the private repository's `story/` and `content/`, ADR-0117;
`cargo shuyi private-assets`).

The 00xx block is full (0099), so this decision takes a 13xx number. Several
chapters may be asked in one round with Nick; each ticket's PR records only
its own chapter.

**Ask 1398 first:** it decides whether this chapter's effects come before the
Act 1 playtest (1064).

Amended 2026-12-22 (full audit): waits for 1398, and the options are cut to
what the game and the bought packs can show
([report](../../docs/research/2026-12-22-full-audit.md)).

### What the game can show today

- **An effect covers the whole map** (`effects: [..]` in the battle file, a
  list painted bottom first; `assets/effects/README.md`). It can't sit at one
  spot, such as a house or a cave's mouth.
- **There is no density setting.** A lighter or heavier one is a new effect
  file from another loop of the pack (`fog_thin` and `fog_thick`, say); a
  fainter one would need new code.
- **Creatures stand only on `plain` terrain** (`critters: {"rabbit": 2}`;
  `crates/ui/src/screens/battle/critters.rs`), 0096's rule. Count the map's
  `plain` tiles before offering one. Another ground changes that rule: say so
  in the question, and it needs a small feature ticket (an optional
  `ground: [terrain ids]` per creature in `critters.ron`, default `plain`).
- **Nothing can change an effect during a battle.** A battle's trigger only
  plays a scene. A pick that changes one (a turn, a trigger, a death) needs a
  feature ticket.
- **Already on every map, nothing to pick:** the dust, leaves and splashes
  under units' feet (1334), and the tileset's own moving tiles (1315).

## Nick input

**Decision** (`ask-nick`; expect two rounds). For each map, show a moving
loop of the real frame (`frame-png` frames in the picture look, cropped per
ADR-0118; the map's bed from 1327 under it if picked) of two or three
options, plus "none". The agent's starting list to show, **not decided**
(files are the `_16px` ones of ByteWright's *Weather Overlays*, and the
creatures ByteWright's *Ambient Critters*, both bought):

| Option | File in the pack | Already imported? | Where it shows |
| ------ | ---------------- | ----------------- | -------------- |
| dust in the passages (`ch04`) | `overlays/ambient/dust` | no | whole map |
| `leaves_summer` or `leaves_autumn` (the roads, the ford) | `overlays/seasons/` | yes | whole map |
| `ash` (`act1_random_ash`) | `overlays/snow_and_cold/ash` | yes | whole map |
| `cloud_shadows`, alone or under the leaves | none, the game makes it | yes | whole map |
| songbird, rabbit, butterfly; duck (by the water) | Ambient Critters | yes | `plain` tiles: `ch04` 216, `aldwater` 150, `millhaven_road` 158, the random ones 110 to 119 |

- Dust in `ch04` would drift over the ground outside the hall too.
- If leaves of a color are picked, say which trees the map has: for Chapter 1
  he wanted autumn trees under autumn leaves (1362).
- Birds here startle and run a few tiles; they never fly off.
- A loop marked "no" that isn't one of 0096's kinds widens its palette: show
  it as a new kind.

Questions, per map: the drifting effect or effects, the creatures and how
many, and whether any story moment should change them mid-battle. When showing
a pick that needs a feature ticket, say that it adds one and roughly what it
costs, before he chooses. Plus "describe your own". Every comparison to
another game is checked before it is shown.

## Scope

**In:**
- The loops (throwaway, never committed).
- Nick's picks in the private repository's `story/design/` (its look part,
  through the `content-change` skill), with a public line in
  `look-and-feel.md` that names this ticket and says only what isn't story;
  a new kind he accepts is added there to 0096's palette.
- **1373 brought up to date with the picks:**
  - the battle files' `effects: [..]`, bottom first, and
    `critters: {"rabbit": 2}` (`assets/battles/README.md`), with no density
    and no trigger;
  - the three random skirmishes' files too, beside `ch04` and the fixed ones;
  - each new loop as its own In item (`assets/effects/<id>.ron`, its sheet in
    the private `game/effects/`), and each new creature (its row in
    `assets/data/critters.ron`, its sheet in the private
    `game/effects/critters/`);
  - private files through `content-change` with a pin file (`cargo xtask
    assets-pin --add`, ADR-0135), and pictures in the private
    `pictures/pr/1373/`, linked from the PR (ADR-0146).
- **A feature ticket for each pick that needs one** (`write-ticket`), in
  1373's `blocked_by`: an effect that changes during a battle, a creature on
  other ground, an effect at one spot. File each feature once: if another
  chapter's decision (1363–1369) already filed it, add this chapter to it.

**Out (do not do):** sound beds (1327); talk scenes and the world map (no
drifting effects there, `look-and-feel.md`); building anything (1373 and the
feature tickets); the fight's hit bursts (1333, the same for every chapter);
other chapters; changing the script (AGENTS.md rule 3).

## Implementation steps

1. Read `look-and-feel.md` (*Moving tiles and effects*, *Creatures on the
   map*, *Chapter 1's battle: what drifts and what lives there*), Chapter 4's
   beat sheet and its battle files.
2. Count each map's `plain` tiles; pick two or three options a map; build the
   loops.
3. Ask; record; bring 1373 up to date; file the feature tickets, if any.

## Acceptance criteria

- [ ] Every map listed above has a recorded pick (or "none"), Nick's
      words quoted.
- [ ] 1373 lists exactly those picks, in the battle file's format, with each
      import as its own item.
- [ ] Every pick the game can't show today has a feature ticket in 1373's
      `blocked_by`.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Lesser targets

The Playdate shows the map still (1314); this ticket only notes a map
that should differ there.

## Completion notes
