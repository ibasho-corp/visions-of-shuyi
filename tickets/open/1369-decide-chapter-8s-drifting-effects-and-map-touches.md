---
id: "1369"
title: "Decide: Chapter 8's drifting effects and map touches"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: blocked
blocked_by: ["0096", "1323", "0854", "1398"]
blocks: ["1064"]
nick_input: decision
completed:
---

# 1369 — Decide: Chapter 8's drifting effects and map touches

## Context

Nick (2026-11-23) wants the game to have more life, taking from Stardew
Valley's small touches (drifting petals, hit particles, birdsong) without
copying a life sim, "chapter by chapter". His full words are in 1322.

Two palette decisions say *what kinds* of life the battle map has:
**0096** (moving tiles; drifting petals, leaves, ash, snow, fireflies,
and cloud shadows from 1521;
battle map only, `look-and-feel.md`) and **1323** (hit particles; dust,
splashes and creatures on the map). This ticket picks, for Chapter 8's
battle maps only, which of them each map gets, so the
chapters differ from each other and each fits its story.

Split from the chapter's single ambience ticket (2026-11-26) so the
sounds don't wait for the hit particles' decision (1323): 1331 picks
the sound beds, 1369 the drifting effects, moving tiles and map
touches. One round with Nick may still ask both if both are ready.

Chapter 8's maps: Saltmere Docks (0854): a dock held while the ship loads, against Hounds from three streets. Each map's mood, time of day and
beats are in the chapter's beat sheet and battle files (the private
repository's `story/` and `content/`, ADR-0117; `cargo shuyi
private-assets`).

The battle is 0854's (open), so this decision waits for
it: the pictures are of the real map. It also waits for 1398, whose answer
says whether Chapter 8's effects come before the Act 1 playtest at all.

**What the game can do today** (1316, 1547, 1550):
- A battle file names a list of drifting effects, painted bottom first, and
  how many of which creature. There is no density field: a lighter or
  heavier one is a new effect file made from another of the pack's loops.
- **Nothing can change an effect during a battle.**
- The effect files are petals, leaves, snow, ash, fireflies and cloud
  shadows (`assets/effects/README.md`). Any other loop is a new
  `assets/effects/<id>.ron`, with its sheet in the private `game/effects/`.
- The creatures are the rabbit, songbird, duck and butterfly
  (`assets/data/critters.ron`). They stand only on the `plain` terrain
  (`Ground` in `crates/ui/src/screens/battle/critters.rs`).

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the
starting list names loops we own, the limits above are stated, and recording the answer brings 1377 up to
date.

The 00xx block is full (0099), so this decision takes a 13xx number.
Several chapters may be asked in one round with Nick; each ticket's PR
records only its own chapter.

## Nick input

**Decision** (`ask-nick`; expect two rounds). For each map, show a
moving loop of the real frame (`frame-png` frames in the picture look,
cropped per ADR-0118; the map's bed from 1331 under it if picked)
of two or three options, plus "none". The agent's starting list to show,
**not decided**:

- rain: `rain_light`, `drizzle` or `rain_storm`, with `rain_ground` under it;
  or `fog_thin`. All are in ByteWright's *Weather Overlays*, which we own
  (`library/bytewright/effects/weather-overlays/overlays/`), and none is
  imported or in 0096's palette, so a pick extends the palette and
  `look-and-feel.md` records it
- creatures: `gull` and `crab` (*Ambient Critters*, `sprites/*/coast/`, not
  imported). The gull hops, walks and runs from a unit; it never takes off
- cloud shadows drifting over the ground (1521: the game's own loop, it can lie under another effect such as leaves), or none

Questions, per map: the drifting effect or effects (a lighter or heavier
one is a new effect file), moving tiles (0096's palette), the touches and
creatures (1323's), and any story moment that changes them mid-battle (a
turn, a trigger, a death). Plus "describe your own". Every comparison to
another game is checked before it is shown.

Say these with the options they belong to:
- **If he picks rain**, ask in the same round whether it is only a look or
  also wets the tiles (`magic.md`, *Element states on tiles*). A rule is its
  own ticket.
- **A creature on a dock** changes 0096's rule that creatures keep to open
  plain. Count the map's `plain` tiles first and say what the pick changes.
- **A change mid-battle** isn't built, so that pick adds a build ticket.

## Scope

**In:** the loops (throwaway, never committed); Nick's picks in the
private repository's `story/design/` (its look part, through the
`content-change` skill), with a public line in `look-and-feel.md` that
names this ticket and says only what isn't story; 1377 brought up to date
(step 4); and the feature tickets a pick needs (`write-ticket`), each in
1377's `blocked_by`, unless 1363–1368 already filed the same one:
- a creature off the plain: an optional `ground: [terrain ids]` per creature
  in `critters.ron`, default `["plain"]`;
- a change mid-battle: a battle event that sets the `effects` list, a look
  only (`core` and the play records don't know it), right after a rewind and
  in a resumed save;
- rain that wets tiles, if he wants the rule.

**Out (do not do):** sound beds (1331); talk scenes and the world
map (no drifting effects there, `look-and-feel.md`); building anything
(1377, and the systems 1315, 1316, 1334); the fight's hit bursts
(1333, the same for every chapter); other chapters; changing the script
(AGENTS.md rule 3).

## Implementation steps

1. Read the palette answers (0096, 1323) and Chapter 8's beat sheet and
   battle files.
2. Pick the palette's effects for each map; build the loops.
3. Ask; record.
4. Bring 1377 up to date: its Context gets the format (`effects:
   ["cloud_shadows", "ash"]`, bottom first; `critters: {"rabbit": 2}`;
   `assets/battles/README.md`) and loses the words on density and triggers;
   each new effect or creature to import is its own line in In (its row or
   file, its private sheet, its credit); the private change is a private
   pull request and its pin file (`cargo xtask assets-pin --add`, ADR-0135),
   never an edit of `assets-private.rev`; its `frame-png` strips go in the
   private `pictures/pr/1377/`, linked in the PR body (ADR-0146).

## Acceptance criteria

- [ ] Every map listed above has a recorded pick (or "none"), Nick's
      words quoted.
- [ ] 1377 lists exactly those picks, in the built format, with each import
      as its own item.
- [ ] Every pick the game can't show today has a feature ticket in 1377's
      `blocked_by`.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Lesser targets

The Playdate shows the map still (1314); this ticket only notes a map
that should differ there.

## Completion notes
