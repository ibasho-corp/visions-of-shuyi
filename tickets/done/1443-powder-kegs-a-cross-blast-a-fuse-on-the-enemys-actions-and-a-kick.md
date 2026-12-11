---
id: "1443"
title: "Powder kegs: a cross blast, a fuse on the enemy's actions, and a kick"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["1091"]
nick_input: none
completed: 2026-12-05
---

# 1443 — Powder kegs

## Context

0085 (2026-12-01, `docs/design/magic.md`, *Element states on tiles* →
*Powder kegs*) kept powder kegs for **some maps only** (Nick: "its ok
but we shouldnt have on every map just some"; "Yes, own ticket"):

- The blast is a **cross** that stops at walls, like Bomberman's bombs
  (2 tiles each way, *tunable*). It breaks fences, burns forest, cracks
  frozen tiles, sets off other kegs in it, spills oil on the tiles it
  reaches, and does **10** to each unit in it (*tunable*).
- The **fuse counts enemy actions** (3, *tunable*), so it goes off
  during their turn. Fire on a keg sets it off at once (the agent's
  starting rule).
- A unit next to a keg can **kick** it, like Bomberman's kick: it slides
  until it hits something, and on frozen tiles the whole lane.
- **2–4 kegs on a map at most.**

It stands on 1091's tile states (oily, burning, frozen) and their
reactions.

## Nick input

None: the rules are decided (0085). The keg's picture is a sprite item
from bought or free art under ADR-0013; if none fits, ask Nick with
`ask-nick` and picture-look mockups before drawing anything. Nothing
after merge: verified by tests, `cargo shuyi frame-png` pictures and the
bots.

## Scope

**In:**
- A keg on the map from a battle file (`kegs: [(x, y)]`, at most 4, on
  tiles a unit could stand on), blocking its tile.
- When the fuse is lit: when the keg is first hit, kicked or caught in
  fire or a blast (the agent's starting rule in `magic.md`; 0085 didn't
  settle it).
- The cross blast and its effects through 1091's `react` (fire on
  forest, oil spilled, frozen cracked, fences broken if 0097's
  barricades exist; else leave fences to them), chains of kegs, damage
  events.
- The kick: an action for a unit next to a keg; the slide.
- The scene and every map skin (ADR-0038); the forecast and the threat
  display show a keg's blast area while its fuse burns.
- The test chapter in `assets-test/` gets a keg battle.

**Out (do not do):**
- Kegs in Act 1's battles (1444 picks the maps).
- The AI kicking kegs on purpose (the AI avoids standing in a lit keg's
  cross; more is a ticket of its own if the bots show a need).

## Implementation steps

Expected size (ADR-0092): about **600 production lines**: `core` ~350,
`ui` ~200, data ~50. Comparable: 1091's reactions and Shove
(`battle/skills.rs`). PR about 1,700.

1. Read `magic.md` (*Element states on tiles*, *Push spells*), 1091's
   `element.rs`, and `assets/battles/README.md`.
2. Kegs in the battle file and `BattleState` (saved: raise
   `SAVE_VERSION`, regenerate the golden saves).
3. The fuse, counted in `apply` for each enemy action; the blast at the
   count.
4. The kick action (`Kick`, in the action menu when allowed; through the
   player's keymap, never a key; the `keyboard-input` skill).
5. The look: the keg and its lit fuse in the scene and every skin; the
   blast area while lit.
6. A `frame-png` picture of a lit keg and its blast area in the PR.

## Acceptance criteria

- [x] `a_kegs_blast_is_a_cross_that_stops_at_walls`,
      `a_blast_sets_off_kegs_in_it`, `a_blast_spills_oil_and_burns_forest`,
      `a_fuse_counts_enemy_actions`, `fire_on_a_keg_sets_it_off_at_once`,
      `a_kicked_keg_slides_the_whole_frozen_lane`.
- [x] The content check refuses a fifth keg on a map.
- [x] A snapshot of the scene with a lit keg.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cross, the slide.
- Property: a replay gives the same events twice.
- Snapshot: the scene; the action menu with `Kick`.

## Completion notes

**Done.** Powder kegs are in the rules, the data, the scene and every map
skin. `BattleMap::kegs` holds them (`Keg { id, pos, fuse }`), placed by a
battle file's `kegs: [(x, y)]` (at most 4, `MAX_KEGS`; on keg ground, not
on a unit's start, once; `assets/battles/README.md`). A keg blocks its
tile (`BattleMap::blocks`: movement, pushes, bumps, arrivals). The numbers
are `elements.ron`'s `keg: (reach: 2, damage: 10, fuse: 3, slick:
Some("frozen"))` (`KegRules`). `battle/kegs.rs` carries it out: the fuse
(lit by a tile cast at the keg or a kick, `Event::KegLit`; each Enemy-phase
`Act` burns the fuses lit before it, `Event::KegFuse`), Fire setting it
off at once (a Fire tile cast at it, its tile set burning, another
blast), the cross (`blast_tiles`, `Event::KegBlew`: 10 to each unit, then
Fire and then Oil react with every tile through 1091's `react`, chains in
order), the kick (`UnitAction::Kick`, `ActionKind::Kick`, `kick_end`,
`Event::KegKicked`), and the AI keeping out of a lit keg's cross
(`BattleState::blast_area`, `ai.rs`). The rules are in `battle.rs`'s
module docs, *Powder kegs*.

The look: the scene places each keg as a prop (`keg`, `keg_lit`:
`map_view::scene::keg`) and tints a lit keg's cross (`range::BLAST`). The
picture look draws the Tiny Tales Exteriors set's closed barrel from the
tileset (`assets-src/tilesets/tiny_tales.ron`, every look's
`small_props`); the glyph look paints `()` in wood, a lit one in fire; the
Playdate's one-bit look `()` in its other units' ink, a lit one white in
its cross's black fill. The action menu has `Kick` (after Mount), which
picks among the kegs next to the unit (`Mode::KickTarget`, the cursor
keys cycle them, through the player's keymap), with its help line and
the rewind list's line in `en` and the `test` pack. Picture:
`docs/screenshots/1443-lit-keg-and-its-blast.png` (the test map,
`--features private-assets`, the tileset packed locally: a screenshot of
the game).

**Tests.** The six the ticket names, plus the slide (before a unit, a
keg, the edge; kicking refused with no keg or none next), the AI
(checked to fail without the rule), and a property test (a replay of
random legal commands on a keg map gives the same events and state; kegs
stay apart, on the map, off units, never left at 0). Content: a battle's
kegs, the errors and a fifth refused, `elements.ron`'s keg numbers.
Screen: the scene with a lit keg (snapshot, with its props), the glyph
look's `()`, the action menu with `Kick` (snapshot) and the picker. The
importer: a one-tile prop. The bots: `test_kegs` (baseline, 100 tries)
won 100/100, Test Mage making 2 kills a try (the brigands stand in the
first keg's cross).

**Deviations.**
- `SAVE_VERSION` is not raised, as 1091 did for the states: `kegs` is
  left out of a save while empty, so every save still reads and writes
  back the same and the golden saves pass unchanged.
- The kegs live on the battle's map (`BattleMap::kegs`), as 1091's
  states do: a battle file's ride in with the map, and they are saved
  with it.
- The test chapter keeps its one battle (the game-flow tests run it):
  the keg battle is `assets-test/battles/test_kegs.ron`, beside 1091's
  `test_elements`.
- No fences break: barricades aren't built (0337), so the blast leaves
  them to it, as the ticket says.
- The blast's tint is the palette's `fire`: the palette is at the debug
  sampler's 65 colours (`debug.rs`, `PALETTE_HEADROOM`), so a colour of
  its own didn't fit.
- The forecast and the threat display show a lit keg's cross because
  the scene always tints it while a fuse burns (under the danger zone and
  the mode's ranges); the forecast panel has no keg line.
- The importer gained `small_props` (props one tile tall): the closed
  barrel has a signpost above it on its sheet, and `props` are two tiles
  tall. The tileset is packed when this lands (ADR-0141), so until then a
  fresh checkout's picture look draws no keg picture, only the tint.
- The barrel is bought art that fits, so Nick wasn't asked about it.

**Engine friction:** estimate 600 production lines (the ticket's),
measured 470 (0.8×), under 2×. The search's closed tiles
(engine#2151) and the Playdate units' `paint_under` (engine#3203) gained
the kegs: dated lines in 1419 and 1213, both the game's.

**PR size:** estimate 1,700, measured about 1,500.

### For the Act 1 playtest (1064)

*The agent's starting rules*, where `magic.md` is silent:

- "Hit" is a tile cast at the keg's tile: any element but Fire (or a
  spell with only a terrain effect) lights the fuse. Nobody can attack a
  keg with a weapon.
- Only the Enemy phase's actions burn a fuse: not the player's, a
  beast's or a green unit's. An enemy that falls before it acts (an
  Overwatch shot, a charged tile) burns nothing. The action that lit it
  doesn't count.
- A blast reaching another keg sets it off at once (Bomberman), and that
  arm of the blast stops on it.
- A wall stops a blast: a tile nothing can enter (walls, doors,
  thickets, furniture), but a fire doesn't. Water, sea and peaks don't.
- The blast does its damage first (10 to every unit in it, either side;
  Def and Res don't reduce it; it can fell), then Fire reacts with every
  tile (forest burns, ice cracks and bumps, water steams, oil blazes),
  then Oil (open ground, the keg's own tile too, gets oil; a fire burns a
  round longer). Its fires burn out at the acting side's next phase.
- Any unit may kick a keg next to it, after moving; it ends the action
  and lights the fuse (a keg that can't move is still lit). It slides
  straight away until the next tile holds a unit or a keg, is off the
  map, a wall or water; forest, hills and forts stop it on them, unless
  frozen; ice never does, so on a frozen river it slides the whole lane.
- The AI never kicks, and never ends a move in a lit keg's cross (its
  own, not the chain's) unless it has no other tile.
- A keg can't stand in water or the sea (ice is fine).
- To judge by eye: the lit keg looks like the unlit one in the picture
  look, told apart only by its cross's fire-coloured tint; the tint's
  strength over the barrels.
