---
id: "1098"
title: "A broken part falls as terrain, and its material and the kill's drops come home"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1096"]
nick_input: none
completed:
---

# 1098 — A broken part falls as terrain, and its material and the kill's drops come home

## Context

Part of the legendary-beasts chain from Nick's storefront-hook search
(2026-11-16; 0085–0088, 0772, 1091–1099, 1275–1281). 1096 lets a beast's
parts break. This ticket is what a broken part **leaves**, and what the
beast gives when it falls. It also builds the **material** item kind itself,
and how materials come home from a delve, since it is the first to need
them. The materials feed forging (1099, 1275) and the grinder bot's balance
check (1276).

**The rules come from 0087's answers** in `docs/design/beasts.md`
(*Breaks: terrain, and the material*, *Drops at the kill*). 0087 decided
(2026-11-30), after an animation of a break freezing a river:

- **A broken part lands as terrain** beside the beast and stays for the
  fight (the ice claw's shards freeze the river into a bridge both sides
  can cross). Nick: lairs must be "very carefully constructed" so a break
  does something meaningful; that is each lair's content (1280).
- **No carving.** Nick: "just make the material be yours at break but
  only at fight win, no carve necessary". The part's material is
  credited at the break and kept only if the battle is won.
- **Every break gives that part's rare material** (each beast is fought
  once, so every break is its first); no stolen move needed.
- **When the beast falls, its body gives common materials, generously**
  ("enough for like half a party to upgrade", with some breaks), and the
  fight gives some of the generic material the trade shop takes (0087's
  starting rule).
- **Delve floors drop a little of the generic material** (`beasts.md`, *The
  trade shop*), and materials are part of a delve's haul (`delves.md`).

Where they differ from the sketch here, the decision wins. What the
materials forge into is 1099's and each beast's.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the material kind,
`gain_material` and the delve's materials moved here from 1099, so this no
longer waits for the trait list (1434); the landing rule is one rule.

**What the game does today, and what this builds on:**

- **Terrain changes in battle** (`crates/core/src/battle.rs`, module doc
  *Terrain* ~:70): the battle's own map copy changes only through
  `Event::TerrainChanged { pos, from, to }` (~:953); a tile cast
  (`cast_on_tile` ~:3379) and a raider's burning (`battle/village.rs`)
  make it. Movement and combat read the changed tile at once. Terrains
  and their glyphs are `assets/data/terrain.ron` (public); their pictures
  are the tilesets' (the test tileset made by `cargo xtask
  test-tileset`). Every map skin already paints any terrain, and the
  scene's `TileView::flashes` mark a change.
- **Element states on tiles** (1091, from 0085's answers in
  `docs/design/magic.md`, *Element states on tiles*): a tile holds one
  element state (`StateId`, kept in `BattleState::tile_states` as a
  `TileState`, read with `tile_state(pos)`) and an element meeting it
  reacts through its `ReactionTable` (`Event::TileStateChanged`, then
  `Event::TerrainChanged` if the terrain changes). A falling part's
  effect on the tiles around it (the shards freezing the river) is one of
  those states, set through 1091's code and events, never a second way
  of changing tiles.
- **Loot** (`battle.rs` `gain_loot` ~:3353): a chest's or a house's
  reward goes to the gold, the pack or the stock (`crates/core/src/item.rs`
  `Stock` ~:625); the stock carries into the campaign after the battle.
  **Materials** don't exist yet: `ItemDef` has Weapon, Armour, Accessory,
  Consumable and Seal. `Stock::items` already counts items by id;
  a reward outside a battle goes through a new `Campaign::gain_material`.
- **The delve's haul** (`crates/core/src/delve.rs`, 1277): `Haul { gold,
  items }` is what the party found; `Campaign::finish_floor` calls
  `take_haul` after a won floor, adds it to `DelveState::haul` and emits
  `DelveEvent::Found`; `go_home` pays it into the gold and the stock and
  emits `DelveEvent::Home(haul)`; `retry_delve` goes back to the retry
  point's copy. `take_haul` reads only gold and opened chests' items.
  **Every beast fight is a delve's last floor**, so spoils put straight
  into the stock would be missing from what the coming home lists.
- The message line after a chest (`screens/battle/loot.rs`, `Got
  Potion.`) and the results screen's rewards after a won battle.
- **Every legal command** (`crates/core/src/legal.rs`): candidates per
  action kind, kept if `BattleState::check` accepts them; the bots and
  random-play tests use it.

## Nick input

None: 0087 is decided (above). 1704 (the beast's phase) blocks this
ticket: its answer on who gets what the enemy column breaks or fells wins
over the spoils below. Verified by tests, `cargo shuyi frame-png` pictures
and the bots; what is left to judge by playing goes in the Completion
notes for the playtest of the first beast fight (1280).

## Scope

**In:**

- **Materials** (`crates/core/src/item.rs`): `ItemDef::Material(MaterialDef
  { name, rarity, beast })` (rare, common or generic; the beast it comes
  from, if any), `ItemTable::material`, and an arm in every `match` on
  `ItemDef` in `core`, `content`, `ui` and `bots` (`grep -rn
  "ItemDef::Seal" crates` finds most). No gold shop stocks or buys one
  (*the agent's starting rule*, as seals), and one is never packed or
  equipped. `RawMaterial` in `crates/content/src/item.rs`.
- **`Campaign::gain_material(&mut self, item, count)`**, the one way
  materials reach the stock outside a battle; 1279's hunts use it too.
- **Materials in a delve:** `Haul::materials` (id and count, left out of a
  save while empty, ADR-0039), added up floor by floor, listed by
  `DelveEvent::Found` and `Home`, paid out in `go_home` through
  `gain_material`; and what generic material each won floor gives, an
  optional field of `DelveDef` (the delve files; *tunable*, 0087).
- **Part data** (the beast table 1096 splits off): per part, what it falls
  as and where (e.g. `falls_as: Some((terrain: "ice_shards", landing: [(0,
  1), (1, 1)], state: Some((state: "frozen", radius: 1))))`, the state a
  1091 `StateId`), what it drops (a material id: its rare material); per beast, the body's drops at the kill (common
  materials and counts) and the generic material it gives. Checked at
  load: known terrains, states and materials.
- **Core** (ADR-0004; the new rules in `battle.rs`'s module doc):
  - **Falling as terrain.** The part's tiles stay the beast's (1096). Its
    data lists **landing tiles** as offsets from the part's first tile
    (they move with the beast). Right after `Event::PartBroken`, each
    landing tile that is on the map, not under the beast and not under a
    unit becomes the `falls_as` terrain (`Event::TerrainChanged`), and the
    part's element state is laid round it through 1091's rules
    (`Event::TileStateChanged` and any reaction it sets off). A landing
    tile that is taken is skipped; if all are taken, no terrain falls and
    only the state is laid, round the part's own tiles (*the agent's
    starting rule*). The terrain stays for the rest of the battle.
  - **The material at the break:** `Event::PartDropped { part, material
    }`, kept in the battle's won-only rewards (e.g. `BattleState::spoils`,
    left out of a save when empty, ADR-0039).
  - **The drops at the kill:** when the beast falls (1096),
    `Event::BeastDropped { body, materials }` adds the body's common
    materials and its generic material to the spoils.
  - **On a win** in a delve, the spoils go into `Haul::materials` with the
    floor's other finds and come home with it; in any other battle they go
    into the stock through `Campaign::gain_material`. On a loss, a restart
    or a delve's retry they are gone.
- **Content:** the remains terrains in `assets/data/terrain.ron` (name,
  glyphs, colours, movement costs and bonuses: *starting rule*, rough
  ground that costs 2 and gives no bonus), their pictures in the test
  tileset; the test beast's parts in the stand-in `assets/data/beasts.ron`
  fall and drop test materials. Stand-in materials in the public
  `assets/data/items.ron` (plain, no story names), test ones (`test_…`)
  where the test files' items come from, `assets-test/delves/test_delve.ron`
  gets an amount per floor, and the real generic material and the real
  delves' amounts go in the private content (`content-change` skill).
- **UI:** the message line at a break (`loot.rs`: `Rime Shard: yours if
  you win.`, *the agent's starting words*, in `assets/lang/en/ui.ron`)
  and the materials in the results screen's rewards after a win; 1097's
  part bar gets its "Drops …" line if 1097 is done (else 1097 adds it).
  The map shows the remains as terrain, so every skin paints them with no
  new skin code (ADR-0038); the Playdate's terrain look comes from the
  same tileset.
- **The bots:** nothing to choose (no carving); the grinder bot that
  counts every material is 1276.

**Expected size** (ADR-0092, ADR-0101): about 600 production lines (the
materials ~250: the kind and its match arms, the haul, the floors' amount;
core ~180: the fall, the spoils, the kill's drops; content ~80; UI ~90) and
650 of tests, about 1,700 changed lines with data and the ticket.
**If your own count passes 2,000, file the material half first**
(`write-ticket`): "Materials: the item kind, the stock, and what delve
floors give", with nothing in `blocked_by`, named in this ticket's and
1099's `blocked_by`. It needs no beast, so it can be worked at once.
Comparable: 0313 (save the village: an action, a tile's state, a terrain
change and a reward) at about half its size, plus the materials.

**Out (do not do):**
- Forging, prices, the trade shop, where materials can be spent (1099,
  1275, 1748).
- A delve's other loot, its chests and its Way Out (1277, 1703).
- The grinder bot and its farming (1276).
- The real beasts' parts, terrains, materials and pictures (1280; the
  frost wyrm's in the private repository's content, `content-change`).
- A part's fall pushing or hurting units (none in 0087's sketch; if
  0087 asks for it, it is its own ticket).

## Implementation steps

1. Read `beasts.md`, 1091's element-state code and events, 1096's code and
   its beast table's ticket, `delve.rs`'s module docs, `battle.rs`
   (`gain_loot`, `cast_on_tile`), the results screen and `loot.rs`. Count
   the lines; split now if they pass 2,000 (Expected size).
2. Materials: the item kind and its match arms, `gain_material`,
   `Haul::materials`, the floors' amount, the stand-in and test data. In
   1279's ticket, the line that names 1099 as the owner of
   `gain_material` now names this one.
3. Part and beast data and their checks.
4. Core: the fall and its landing tiles, the remains, the spoils, the
   kill's drops, the win (`Campaign::finish_floor` in a delve,
   `Campaign::apply_result` elsewhere); module docs.
5. Content (terrains, test tileset, test beast's data).
6. UI: the message line, the results' materials, the part bar's drop.
7. Snapshots, `frame-png` pictures and `cargo xtask playtest
   test_beast`.
8. The GDD's part on the beasts and the delves (`assets-private/gdd/`,
   `content-change` skill), if its text would now be wrong.

## Acceptance criteria

- [ ] In `test_beast`, breaking a part turns each free landing tile its data
      lists into its remains terrain and lays its element state round it,
      through 1091's events; the part's own tiles don't change and stay
      the beast's (core tests).
- [ ] A landing tile off the map, under the beast or under a unit is
      skipped; with every landing tile taken, no terrain changes and the
      state is still laid (tests).
- [ ] Every break gives that part's rare material into the spoils, and
      the beast's fall adds its body's commons and generic material
      (tests).
- [ ] After a won battle outside a delve the spoils are in the campaign's
      stock; after a lost one they aren't (integration tests through
      `crates/core/src/campaign.rs`).
- [ ] A won last floor's `DelveEvent::Home` lists its spoils with the other
      floors' materials, and they are in the stock after it; a retry from a
      Way Out floor drops every material found since and keeps those from
      before it (`crates/core/src/delve/tests.rs`).
- [ ] Each won floor of `test_delve` adds its amount of the generic
      material to the haul (test).
- [ ] No gold shop stocks or buys a material (`shop::tests`).
- [ ] A suspend and resume and a rewind keep the remains and the spoils;
      older saves, one inside a delve included, load unchanged (tests).
- [ ] `cargo shuyi frame-png` pictures of remains on the map (glyph,
      picture and Playdate looks), the message line and the results'
      materials, in the private repository's `pictures/` and named in the
      PR (ADR-0146).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: materials in the stock and the haul, part and beast data checks,
  the fall and its landing tiles, the spoils, the kill's drops.
- Property: over random `test_beast` play, the spoils hold exactly one
  rare material per broken part, and they are gained only on a win.
- Snapshot / integration: the message line, the results' materials, the
  remains in three skins, the save round trip.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
