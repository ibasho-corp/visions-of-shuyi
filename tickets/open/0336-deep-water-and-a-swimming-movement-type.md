---
id: "0336"
title: "Deep water that only fliers and swimmers cross"
type: feature
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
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
so it needs none yet). Moving tiles are built (1315). The glyph look's terrain
glyphs are in the terrain table (ADR-0018, ADR-0038).

Getting off a mount (0334) needs code for a swimming rider, in two places:

- `on_foot()` in `crates/content/src/class.rs` gives a class an on-foot
  movement type only when its `movement_type` is `MOUNTED`. A `swimming`
  High Lancer would get none, so `Unit::can_dismount` is false and it
  loses Dismount.
- `check_mount` in `crates/core/src/battle/mount.rs` checks the tile only
  for getting on (`NoHorseHere`), never for getting off, so the High
  Lancer could then get off onto deep water. This is a bug today: an
  armored rider (Iron Rider, Juggernaut) can enter a mountain (`mounted`
  5) and get off there, where an armored unit on foot can't stand.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the two core changes above, the crossing drawn as a ford, Chapter 2's map
left to 0867, the ford skirmish's missing ford, and the files the rename
missed.

- **Chapter 2's crossing doesn't look like a ford.** On `ch02.map` it is the
  plain `road` tile, so the picture look draws a dry brown causeway with
  banks that cut the river in two, and the terrain window says "Road". This
  ticket makes a `ford` terrain for it.
- **0867 owns `ch02.map`.** It makes Chapter 2's river deep and lays the
  `ford` tile there, in the same change as the houses, so that the chapter
  is recorded and balanced once. It waits for this ticket.
- **The ford skirmish has no ford.** `act1_skirmish_ford.map` ("A shallow
  ford") crosses its river only by a row of four bridge tiles at y 4. With
  the rest of the river deep, one tile's width would be the only way over.

## Nick input

None left: 0099 answered. The ford below changes only the crossing's look
and name, never its rules. Whether a ford should count as **water** for
the elements (Ice freezes it, Lightning carries through it) is a
follow-up question for 1444's round with him, not for this ticket. Whoever
asks it says that it adds a third kind of water to 0099's two, and that he
once chose rivers that are slow to wade over a shallow ford
(`terrain.md`, Q2).

Nothing to check after merge: verified by the
tests below and `frame-png` pictures in the PR; anything left to judge
by playing goes on 1064's checklist.

## Scope

**In:**
- Rename the `sea` terrain to `deep_water` (name "Deep water"), everywhere
  the **battle terrain** is meant:
  - data: `assets/data/terrain.ron`, `elements.ron` and `spells.ron`, and
    the private `content/data/spells.ron` (ice and tile states read the id);
  - the looks: `assets-src/tilesets/tiny_tales.ron`, the test tilesets
    (`assets-test/tilesets/`), the Playdate's terrain patterns;
  - code: `crates/ui/src/screens/battle/critters.rs` and
    `crates/tools/src/test_auto.rs`;
  - every map legend that uses it (in `assets-private/content/maps/`: ch03,
    ch04, ch05, greywater_boathouse, greywater_causeway, saltmere_quay,
    side_letters_home, smugglers_cove; check again with `grep '"sea"'`);
  - the tests, the UI text, the READMEs under `assets/`, and the design docs
    that name the `sea` id (`magic.md`'s tile-state tables,
    `look-and-feel.md`'s terrain list).
- **Two other things called `sea` keep their name:** the palette color
  (`palette.ron`, `palettes/`, the title's logo, `bg: "sea"` in the terrain
  table) and the world map's ground (`crates/content/src/worldmap.rs`, and
  `crates/bots/src/skirmish.rs`, whose `ground_at` and `tile_of` read the
  world map).
- A `swimming` movement type in `terrain.ron` with a cost on every
  terrain (the table in `terrain.md`), and the High Lancer's
  `movement_type: "swimming"`, keeping its `Mounted` tag. Getting off
  (0334) treats it as a rider; it can't get off on deep water.
- No rider gets off where its on-foot movement type can't enter. For
  armored riders on a mountain this is *the agent's starting rule*: list
  it in the PR and the Completion notes, and add it to `terrain.md`
  (*Getting off and back on a horse*).
- Deep water's look animated in every look that has it (the outdoor and
  indoor looks today), clearly deeper than shallow water beside it: name an
  animated tile's frames in `assets-src/tilesets/tiny_tales.ron` for the
  looks that need them (1315 built this; read its Completion notes). 1315
  found that Tiny Tales' own loops repeat one picture, so look first at
  ELV's animated water (`RA_Animated_Water.png`), then the other bought sets.
- Ice and fire on deep water as on shallow water (frozen for good,
  melted by fire; a swimmer isn't bumped).
- The AI and bots read move costs through core already; check they
  treat deep water as a wall for everyone but swimmers and fliers (a test).
- **A `ford` terrain**, named "Ford": the `road` row's exact numbers (every
  ground unit and fliers 1, swimmers as on road, Def 0, Avoid 0, no heal)
  and, like road, no element state of its own. It is drawn as shallow water
  over stones, in the tileset looks, the glyph look and the Playdate
  palettes. The water beside it joins up to it with no dirt bank between.
- **The ford skirmish** (`act1_skirmish_ford.map`), through the
  `content-change` skill: keep the bridge, and beside it add a shallow ford,
  tiles that stay `water` (a foot unit wades them at 5 a tile), **at least
  two tiles wide** (*the agent's starting value*: say so in the PR). The rest
  of the river becomes `deep_water`.
- **The `ford` tile is on no shipped map yet** (0867 lays it), so show it on a
  small staged map in `assets-test/`, with shallow and deep water beside it.

**Expected size** (ADR-0101): about 1,000 changed lines: 150 of production
Rust, 350 of tests, the rest data, tilesets and docs. If the estimate passes
2,000, split off the ford terrain and the skirmish's map (`write-ticket`):
the rename, the swimmer and getting off stand alone.

**Out (do not do):** Chapter 2's map, its reach test, its recordings and its
bands (0867); Chapter 1's river (Nick: it keeps the shallow river);
the High Lancer's new name, mount and art (Nick: later); currents (0339);
maps of later chapters (their own tickets); rebalancing (the skirmish's
bands are reported here, and tuned by 1444); a ford that is water for the
elements (above); the splashes as units cross it (1363).

## Implementation steps

1. Data: rename `sea` to `deep_water` (the Scope's list, then `git grep
   -w sea` and the same in the private content), add `swimming` and its costs to
   `assets/data/terrain.ron`, and the `ford` row (put the new movement
   type and the new terrain last in their lists: ids are positions); load and validate in
   `crates/content/src/terrain.rs` (every terrain has a cost for every
   movement type). High Lancer to `swimming` in `classes.ron` (public
   stand-in and private content). In `class.rs`, `on_foot()` covers
   `swimming` as well as `MOUNTED` classes: `foot`, or `armored` for an
   `Armored` class.
2. Core, getting off: `check_mount` refuses it when `class.on_foot` can't
   enter `dest` (`enterable`, as getting on does), with a new
   `CommandError` beside `NoHorseHere` (for example `NoFootingHere(Pos)`)
   and its message. The menu line then hides itself: `actions_at` asks
   `can_change_mount`, which calls `check_mount`.
   `a_rider_put_in_a_river_may_get_off_there` must still pass (a foot
   unit can stand in shallow water), but its comment, "Only getting on
   looks at the tile", and the module's doc need the new rule.
3. Look for other places that compare the movement type with `mounted` by
   name: `git grep -nE 'MOUNTED|"mounted"' -- '*.rs'`. Known today:
   `step_sound` (`crates/ui/src/screens/battle/event_sounds.rs`), which
   would make the High Lancer silent (give `swimming` the `step_mounted`
   it has now), and `every_mounted_class_can_get_off_and_an_iron_rider_keeps_armored`
   (`crates/content/tests/it/riders.rs`), which expects no `on_foot` for
   a class that isn't `mounted`.
4. Core, moving: costs are table-driven, so only tests, in
   `crates/core`: that a foot, mounted or armored unit can't path through
   deep water, a flier pays 1 and a swimmer pays 2 (1 in shallow water);
   that frozen deep water is walkable and a swimmer stays when it melts.
5. Look: the animated deep-water tile in each look of
   `assets-src/tilesets/tiny_tales.ron`. Run `cargo xtask tileset-import`
   to look at it, and commit only the mapping: the packed sheet stays
   uncommitted, and the land packs it (ADR-0141). The glyph
   look as the old sea (`≈` on the darker ground); the Playdate pattern, clearly different from shallow water.
   The ford the same way, from the bought water tiles; if none has stones
   under the water, take the shallowest water tile and say so in the PR.
6. Info: the terrain window names them "Deep water" and "Ford", by the
   same means as the other terrains.
7. Before touching the skirmish's map, run `cargo xtask playtest
   act1_random_ford --bot all`, so there are numbers to compare.
8. The ford skirmish's map (Scope), via `content-change`, then the same run
   again. Put before and after in the PR and in `docs/playtesting.md`. The
   numbers come from an army no player has until 1706 lands: compare them
   only with step 7's.
9. Run the winnable tests (`cargo test -p trpg-ui --test it --no-fail-fast`).
   No recorded win is played on the skirmish's map today; if one breaks,
   record it again as its header says.
10. The terrain table of GDD Part 3 (`assets-private/gdd/`) and
    `terrain.md`: deep water, swimmers and the ford.

## Acceptance criteria

- [ ] No battle terrain has the id `sea`; maps, tests and docs say
      `deep_water` / deep water. What `git grep -w sea` still finds is the
      palette color, the world map's ground, story text or Nick's words.
- [ ] A core test shows foot, mounted and armored units can't enter deep
      water; flying (1) and swimming (2) can; swimming pays 1 in shallow
      water.
- [ ] The High Lancer moves as `swimming` and still counts as mounted.
- [ ] The High Lancer can get off on land and in shallow water, not on
      deep water: there the command is refused and the action menu has no
      Dismount line.
- [ ] An armored rider can't get off on a mountain, and still can on
      plain.
- [ ] A test: the `ford` terrain's costs and bonuses equal `road`'s, and
      the terrain window says "Ford" on it.
- [ ] A content test: the ford skirmish's river is `deep_water` but for its
      bridge and a `water` crossing at least two tiles wide, and a foot unit
      can cross by that ford with the bridge closed.
- [ ] `cargo shuyi frame-png` pictures of the ford skirmish and of the staged
      `ford` map are linked from the PR (never committed, ADR-0146), in the
      picture look and the Playdate skin: the deep stretches, the shallows
      and the ford read as such. Chapter 1's river is unchanged.
- [ ] Ice on deep water behaves as on shallow water (a test).
- [ ] `ch02.map` is not changed.
- [ ] The branch commits no packed tileset (`tiny_tales.png` or `.ron` in the
      private `game/tilesets/`).
- [ ] The bots' numbers on `act1_random_ford` before and after are in the PR.
- [ ] GDD Part 3 is updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: move costs and pathing through deep water per movement type.
- Unit (`crates/core/src/battle/tests/mount.rs`): each getting-off case
  above, before moving (`SetMount`) and after (`Act`'s `mount`). Write
  the armored rider on a mountain first; it fails today.
- Unit: the loader gives a `swimming` class an on-foot movement type.
- Property: no path for a unit that isn't flying or swimming ever ends
  on or crosses deep water.
- Snapshot: the terrain window naming deep water and the ford.
- Integration: the winnable tests still pass.

## Lesser targets

The Playdate draws terrain one-bit by pattern: deep water needs a
pattern clearly different from shallow water's, and the ford one that
reads as a way across. GBA has no target yet:
nothing to do.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
