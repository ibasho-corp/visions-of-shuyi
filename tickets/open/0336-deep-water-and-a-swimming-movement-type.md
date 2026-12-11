---
id: "0336"
title: "Deep water that only fliers and swimmers cross"
type: feature
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0099"]
nick_input: none
completed:
---

# 0336 — Deep water that only fliers and swimmers cross

## Context

From Nick's notes from a new player's Chapter 1 session (2026-11-22): shallow water
keeps today's rule, deep water is crossed only by flying or swimming
units. 0099 decided the rest (`docs/design/terrain.md`, *Deep water and
who swims*): one **deep water** tile, which is today's `sea` renamed
(Nick: sea *is* deep water, never "sea" vs "deep river"), always
animated, its look per map; a `swimming` movement type for the **High
Lancer** (shallow 1, deep 2, land as mounted); ice freezes deep water as
it freezes shallow water; Chapter 1 unchanged; Chapter 2 and the ford
skirmish get deep stretches.

Today: `assets/data/terrain.ron` holds the terrains and their costs per
movement type; `crates/core/src/terrain.rs` has `MovementTypeId(u8)` and
`move_cost` (`None` = can't enter); the loader is
`crates/content/src/terrain.rs`. Four movement types: foot, mounted,
armored, flying. Ice turns `water` and `sea` to frozen (0310, `magic.md`
*Element states on tiles*). The tileset skin is
`assets-src/tilesets/tiny_tales.ron`, packed by `cargo xtask
tileset-import` (0437): the outdoor look draws `sea` with the World Map
set's Deep Water corners, still; Chapter 1's `rogue_adventure` look draws
`sea` and `water` with one picture (no map of that look has deep water,
so it needs none yet). Moving water is 1315's. The glyph look's terrain
glyphs are in the terrain table (ADR-0018, ADR-0038).

## Nick input

None left: 0099 answered. Nothing to check after merge: verified by the
tests below and `frame-png` pictures in the PR; anything left to judge
by playing goes on 1064's checklist.

## Scope

**In:**
- Rename the `sea` terrain to `deep_water` (name "Deep water"):
  `terrain.ron`, the tileset looks, the Playdate palettes, every map
  legend that uses it (in `assets-private/content/maps/`: ch03, ch04,
  ch05, greywater_boathouse, greywater_causeway, saltmere_quay,
  side_letters_home, smugglers_cove; check again with `grep '"sea"'`),
  the tests, the UI text, and the design docs that name the `sea` id
  (`magic.md`'s tile-state tables, `look-and-feel.md`'s terrain list).
- A `swimming` movement type in `terrain.ron` with a cost on every
  terrain (the table in `terrain.md`), and the High Lancer's
  `movement_type: "swimming"`, keeping its `Mounted` tag. Getting off
  (0334) treats it as a rider; it can't get off on deep water.
- Deep water's look animated in every look that has it (the outdoor and
  indoor looks today), clearly deeper than shallow water beside it; if
  1315's moving water isn't in yet, pick the animated tile from the
  bought sets (`Standard_Coast`'s deep tiles, ELV's animated water) or
  stack on 1315.
- Ice and fire on deep water as on shallow water (frozen for good,
  melted by fire; a swimmer isn't bumped).
- The AI and bots read move costs through core already; check they
  treat deep water as a wall for non-swimmers and fliers (a test).
- Chapter 2 (`ch02.map`) and the ford skirmish
  (`act1_skirmish_ford.map`): deep water except the ford (Chapter 2's
  road over the water at x 9) and the bridges, through the
  `content-change` skill.

**Out (do not do):** Chapter 1's river (Nick: it keeps the shallow
river); the High Lancer's new name, mount and art (Nick: later); currents
(a set-piece map's ticket); maps of later chapters (their own tickets);
rebalancing a chapter beyond moving its tiles (each chapter's balance
ticket, or the bots' bands, report it).

## Implementation steps

1. Data: rename `sea` to `deep_water` everywhere (see Scope; `git grep
   -w sea` and the private content), add `swimming` and its costs to
   `assets/data/terrain.ron`; load and validate in
   `crates/content/src/terrain.rs` (every terrain has a cost for every
   movement type). High Lancer to `swimming` in `classes.ron` (public
   stand-in and private content).
2. Core: nothing new if costs stay table-driven; add tests in
   `crates/core` that a foot, mounted or armored unit can't path through
   deep water, a flier pays 1 and a swimmer pays 2 (1 in shallow water);
   that frozen deep water is walkable and a swimmer stays when it melts.
3. Look: the animated deep-water tile in each look of
   `assets-src/tilesets/tiny_tales.ron`, re-run `cargo xtask
   tileset-import`; the glyph look as the old sea (`≈` on the darker
   ground); the Playdate pattern, clearly different from shallow water.
4. Info: the terrain window names it "Deep water" (text by key,
   `assets/text/`).
5. Maps: Chapter 2 and the ford skirmish, via `content-change`.
6. Run the bots on the two changed maps (`cargo shuyi playtest`) and put
   the bands in the PR.

## Acceptance criteria

- [ ] No terrain is called `sea` any more; maps, tests and docs say
      `deep_water` / deep water.
- [ ] A core test shows foot, mounted and armored units can't enter deep
      water; flying (1) and swimming (2) can; swimming pays 1 in shallow
      water.
- [ ] The High Lancer moves as `swimming` and still counts as mounted.
- [ ] `cargo shuyi frame-png` pictures of Chapter 2's river with its deep
      stretches and ford, in the picture look and the Playdate skin, are
      in the PR (Nick doesn't need glyph renders), and Chapter 1's river
      is unchanged.
- [ ] Ice on deep water behaves as on shallow water (a test).
- [ ] The bots' bands on the two changed maps are in the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: move costs and pathing through deep water per movement type.
- Property: no path for a unit that isn't flying or swimming ever ends
  on or crosses deep water.
- Snapshot: the terrain window naming deep water.

## Lesser targets

The Playdate draws terrain one-bit by pattern: deep water needs a
pattern clearly different from shallow water's. GBA has no target yet:
nothing to do.

## Completion notes

