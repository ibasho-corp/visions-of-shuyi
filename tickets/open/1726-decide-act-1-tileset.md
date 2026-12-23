---
id: "1726"
title: "Decide: which tileset Act 1's battles after Chapter 1 are drawn with"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1363", "1364", "1365", "1366"] # their pictures are of these maps: which water and trees move depends on the tileset
nick_input: decision
completed:
---

# 1726 — Decide: which tileset Act 1's battles after Chapter 1 are drawn with

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

Chapter 1's battle is drawn with ELV Games' Rogue Adventure: swaying trees,
a moving river, raised rounded hills, a stone keep. Only
`assets-private/content/maps/ch01.map` names that set
(`look: (tiles: "rogue_adventure", …)`). The other 13 built battles
(`ch02` to `ch05`, four skirmishes of their own, two side quests, three
random ones) name none, so they fall back to the older Tiny Tales look,
`"outdoor"` in `assets-src/tilesets/tiny_tales.ron`. In real frames:

- `ch02`, the second battle a player ever sees: flat teal ground, small
  still bushes for a forest, a still river.
- `smugglers_cove`: the beach is the same flat green as every field.
- `ch04` and `ch05`: halls, streets and rooftops are all one gray dungeon
  floor, so inside and roof can't be told apart.

Nobody asks this today. 0096 chose "a new tileset, not more Tiny Tales" and
settled Chapter 1 only (`docs/design/look-and-feel.md`, *Which tileset*);
1318 left the other chapters open, and so does GDD part 7 (*Open questions*).
Tickets 1363 to 1366 pick the moving tiles and drifting effects of Chapters 2
to 5, which depend on which water and trees are there, so they wait for this
one.

**What each set can do today:**

- The `rogue_adventure` look has its own grass, forest floor, trees, road,
  river, bridge, hills, peaks and keep. It draws sea as the river and keeps
  today's pictures for burnt ground, gate, throne and most of what stands
  indoors. So one line in `ch02.map` already gives a real frame.
- Owned and not imported: Rogue Adventure's autumn and winter ground, village,
  interior, ship, sanctuary and crypt sheets; Pixel Grit's old town (outside
  and inside), stronghold, forest and dungeon sheets.
- **Houses:** one tile on our maps, and Nick picked that brown cottage himself
  (0460). Rogue Adventure's village houses are several tiles wide, so they
  can only be scenery. The cottage stays unless he says otherwise.
- Recorded in 0096: Pixel Grit's trees don't move, and Nick called the first
  round of Tiny Tales grounds "bad".

## Nick input

**Decision**, asked with the `ask-nick` skill. Show pictures first: Chapter
2's own map with its units, cottages, ford and dawn light in each option, and
`ch05` in A and B, because indoors is where the sets differ most.

**Which tiles are Act 1's battles after Chapter 1 drawn with?**

- **A. Rogue Adventure everywhere, with its season or area sheets per
  region.** Like the Game Boy Advance Fire Emblems, whose chapters share one
  set of field tiles. One style from the first battle on, and moving water
  and trees at once. Downside: regions differ by color and scenery only, and
  roofs, sand and rooms still have to be imported. Cost: one import ticket,
  then a small data ticket per chapter.
- **B. A set per region:** Rogue Adventure for the open country, Pixel Grit
  for the harbor town, halls and abbey. Like Octopath Traveler, where each
  region has its own look. Most character per place. Downside: two styles
  side by side, Pixel Grit's trees stand still, and about twice the import
  work.
- **C. Rogue Adventure for story battles only;** skirmishes and side quests
  keep today's tiles. Cheapest way to fix the story's look. Downside: the
  drop he would see in the second battle moves to the first skirmish.
- **D. Today's tiles, improved** with Chapter 1's water, trees and hills and
  Tiny Tales' unused beach and rooftop sheets. Matches the characters' own
  artist. Downside: it goes against his 0096 answer; shown as the fallback.

**Recommendation:** A. The importer, the joined edges and the tree rule
already exist, and it is the look he chose for Chapter 1. If rooms look poor
in A's `ch05` picture, take B's indoor sheets for those maps only.

**Or describe your own.**

**Told to him, not asked** (he can veto): the places behind conversations
follow their chapter's set when they show the same ground (1719 asks about
those places); no map's terrain, rules or balance changes.

## Scope

**In:**
- The mockups (throwaway, under `target/`; they show bought art, so never
  committed: ADR-0146).
- His answer, in his words, in `look-and-feel.md` (*Which tileset*) and the
  design index row; GDD part 7's tileset section and its open question
  (`content-change` skill).
- Chapters 6 to 8 (0852 to 0854, not built yet): what they follow, recorded,
  and a line in each of the three tickets.
- The build tickets (step 5) and the links (step 6).

**Out (do not do):**
- Converting or importing anything, one map included.
- Where Chapter 2's houses stand (0867); drifting effects (1363 to 1366);
  the readability of ranges (1716); buying a new pack.

## Implementation steps

1. Read *Which tileset* and *Chapter 1's map* in `look-and-feel.md`,
   `assets/tilesets/README.md`, and `looks` in `tiny_tales.ron`.
2. For A, put `tiles: "rogue_adventure"` into the `look` of a local copy of
   `ch02.map` and `ch05.map` (`assets-private/content/maps/`; maps are
   embedded, so build again), and render with `cargo shuyi frame-png
   <out> --battle ch02 --map` in a build with the bought art. Revert it
   afterwards. For missing pieces and for B and D, paint owned sheets over
   that frame at the map's own pixel size (`ascii-art` skill, *Mockups for
   Nick*).
3. List, for A and B, each terrain Act 1's maps use and whether the set has
   it: sea and its coast, sand, a plank deck, a roof, a room's floor, burnt
   ground, gate, throne. Say in the question what has no picture.
4. Ask; record.
5. File with `write-ticket`:
   - one import ticket for the missing terrains and props. A roof or a deck
     that isn't the ordinary floor needs a second terrain with the same rules,
     or a look for part of a map: decide which there. If the second needs an
     engine change, it says so (Nick's OK first, the `engine-change` skill);
   - one data ticket per chapter (the maps' `look` lines and props), each
     listing its skirmishes and side quests, **Chapter 2 first**, plus one for
     the random skirmishes. Chapter 2's names 0867, which moves houses on
     the same map: whoever comes second keeps the other's change.
6. Add the chapter's data ticket to `blocked_by` of 1371 to 1374, which put
   effects on those maps, and a line with the pick to 1363 to 1366, 0867 and
   0852 to 0854.

## Acceptance criteria

- [ ] `look-and-feel.md` names the tileset of every built Act 1 battle, with
      Nick's words quoted, and says what Chapters 6 to 8 follow.
- [ ] The import ticket and the per-chapter tickets exist, Chapter 2's first,
      and each of the 13 battles is in exactly one (or is recorded as staying
      as it is).
- [ ] 1371 to 1374 wait for their chapter's data ticket; 1363 to 1366, 0867
      and 0852 to 0854 name the pick.
- [ ] GDD part 7 is updated and its open question is gone.
- [ ] No picture and no map change is in the PR; `cargo xtask ticket-lint` passes.

## Tests required

None (a decision). The build tickets carry the tileset checks and pictures.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
