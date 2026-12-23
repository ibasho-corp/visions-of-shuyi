---
id: "1096"
title: Beasts that cover several tiles, with parts that break
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1095"]
nick_input: none
completed:
---

# 1096 — Beasts that cover several tiles, with parts that break

## Context

Part of the legendary-beasts chain from Nick's storefront-hook search
(2026-11-16; 0085–0088, 0772, 1091–1099, 1275–1281). 1095 gives the game
a beast army and its Beast Phase, with single-tile beasts. This ticket
makes a beast **cover several tiles, each tile belonging to a part** (head,
ice claw, tail…) **with its own HP; each beast attack belongs to a part, and
breaking the part removes that attack**. 1097 then shows the player which
part is about to attack and what breaking one does; 1098 says what a
broken part leaves on the map.

**The rules come from 0087's answers** in `docs/design/beasts.md`
(*Body and parts*). 0087 decided (2026-11-30): **each body tile belongs
to one part, and a part may cover several tiles**; **every hit on a part also
lowers the beast's total HP**, and the beast falls when the total
reaches 0, whatever parts are left; **the part you hit strikes back**
like any unit; a broken part's tiles stay the beast's (0087's starting
rule); no retreat. Where they differ from the sketch here, the decision
wins. The beasts' story framing is 0087's and
0772's, in the private repository; none of it goes here.

**What the game does today:**

- **One unit, one tile.** `Unit.pos` (`crates/core/src/unit.rs`)
  is a single tile, and the battle compares positions directly in many
  places, all under `crates/core/src/`: occupancy (`battle.rs`
  `plan_tile_cast` and `arrive`, `battle/elements.rs` `standing_on`,
  `battle/skills.rs` `push_step`, `battle/kegs.rs` `kick_end`), distances
  (`Pos::manhattan` in `battle.rs` `plan_attack`, `fight_forecast`,
  `plan_cast` and `plan_item`, `battle/arts.rs`, `battle/skills.rs`,
  `battle/marks.rs`, `ai.rs` `best_attack`), and movement (`movement.rs`:
  `reachable` and `search` put every other unit on its one tile;
  `mover_info` gives the mover's movement type and Mov).
- **Acting** (`Command::Act { unit, dest, action }`, `battle.rs`)
  moves one unit along `plan_move`'s path and makes it act; the
  unit is then `acted`.
- **Falling**: a unit at 0 HP leaves the map (`Event::UnitFell`)
  or goes down (`Defeat`, `unit.rs`).
- **The map scene** (`crates/ui/src/map_view/scene.rs`): one `UnitView`
  per unit, at `pos`, painted by the glyph skin
  (`map_view/glyph/units.rs`, `draw_unit`), the picture skin
  (`map_view/sprite/units.rs`, its picture from
  `Tileset::unit_picture`, `crates/content/src/tileset.rs`, by
  character then class) and the Playdate's (`map_view/playdate/units.rs`).
  The engine's kit scene (`shuyi_ui::grid::scene::MapUnit`) knows one
  `pos` per unit. While a unit walks, the screen draws it at
  `Mode::drawn_pos` (`screens/battle/mod.rs` `drawn_pos`,
  `add_units`; `walk.rs`).

- **Elements, marks, spells and kegs** (1091, 1439, 1441 and 1443, all
  done) reach units by their tile, in `crates/core/src/battle/`:
  - *Many tiles at once:* an area art's tiles (`arts.rs` `area_tiles`:
    Arrow Rain the target and the 4 around it, Wide Swing and Comet Lance
    3); `elements.rs` `hurt_on` (overload's `HurtAround`, `Shock`,
    `Blaze`) and a keg's blast (`kegs.rs` `blow_kegs`); the mark reaction
    `Jump` (`marks.rs`).
  - *Moving one unit:* `skills.rs` `push_step` and `apply_push` (Shove,
    Wind's push, overload's `PushAround`) and `elements.rs` `bump` (ice
    melting under a unit) set that one unit's `pos`.
  - *One tile:* `elements.rs` `root` and `shock_on_arrival` (a charged
    tile), `battle.rs` `burn_out` (a burning tile).

  Left as they are, one Arrow Rain could hit one part up to five times,
  and a push slides one claw off its body.

**A part may cover several tiles, so "a part is a unit on its one tile" is
not enough.** The frost wyrm's mockup is a 4 × 4 body with 4 parts: on that
model 12 of its 16 tiles would be empty, walkable and impossible to hit.
`Unit.pos` is one `Pos`, `movement::search` closes one tile per unit, and
about 38 lines of `core` and `bots` outside tests measure a distance
between two single tiles (`manhattan`). The session picks one of these two
models in an ADR (`write-adr` skill) and says why not the other:

- **A. A part is a `Unit` with a list of tile offsets** (e.g. `cells`, one
  tile by default and left out of a save then), with its own HP, stats,
  loadout (its attack) and label. One helper on `Unit` (e.g. `tiles()` and
  `distance_to`) answers which tiles it stands on and how far it is, and
  occupancy, targeting, range, the danger zone and tile effects all use it.
  One HP and one attack per part, as the rules say; the cost is moving
  every caller to the helper.
- **B. Every body tile is a `Unit`**, and the tiles that share a part id
  share one HP pool and one break. Occupancy and distances stay as they
  are; the cost is keeping several units' HP, `acted` and fall as one, and
  hitting a part once when an area covers two of its tiles.

Both make the parts of one beast a **body**, which moves as one and acts
once per phase. The rest of this ticket is written for A; under B read "a
part's tiles" as "the units of a part".

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): parts of several
tiles, the beast table split off (step 1), and a table of starting rules
for the effects that reach a body.

## Nick input

None: 0087 is decided (above). 1704 (the beast's phase) blocks this
ticket: if its answers changed how often a body acts, they win over
*Acting once* below. The table of rules for what reaches a body goes into
`beasts.md` marked as the agent's starting rules, which Nick may veto: put
it in the PR body in plain words, examples included, so that he can. Two
points to name there: a beast can't be pushed, and an area hit over three
parts takes three hits off the total (Nick's rule as written; counting only
the largest would change it, so that is his to say).
Verified by tests; what is left to judge by playing
goes in the Completion notes for the playtest of the first beast fight
(1280).

## Scope

**In:**

- **Core** (ADR-0004: only `Command`s and `Event`s change the state; a
  new module, e.g. `crates/core/src/beast.rs`):
  - `BodyId`, `Body { id, name, parts: Vec<UnitId>, core: UnitId }` in
    `BattleState` (e.g. `bodies: Vec<Body>`, from `BattleSetup`), and
    `Unit::body: Option<BodyId>` (left out of a save when `None`,
    ADR-0039). Every part is `Faction::Beast` (1095).
  - **A part's tiles.** No unit can enter, stop on or pass through any
    tile of a body but the body itself. A part is in range if **any** of
    its tiles is, and its own attack reaches from any of its tiles. What an
    area, a push or a tile's effect does to it is in the table below.
  - **Moving as one.** A part's reach is its body's: a step is allowed
    only if every tile of the body, moved the same way, can be entered
    by the body's movement type, isn't blocked and holds no unit but its
    own parts; it can stop only where every moved tile is free. The step
    costs the most of its tiles' costs (*the agent's starting rule*). A
    tile the body already stands on never blocks it (*the agent's starting
    rule*): after the ice melts under it, a beast in the river can walk
    out instead of being stuck there for good.
    `movement::reachable` answers this for a part, so `plan_move`, the
    AI, `legal_commands`, the danger zone and threat arrows all get it.
  - **Acting once.** `Command::Act` with a part as `unit` moves the
    whole body by `dest − unit.pos` (one `Event::UnitMoved` per part, the
    acting part first, then body order) and makes that part act; every
    part is then `acted`. A sibling's own `Act` that phase is refused
    (`CommandError::AlreadyActed`). The AI needs nothing new: each part
    "decides" and the best-scoring one acts, its siblings then done.
  - **The total.** The body has a total HP (`Body::hp`, its maximum
    from the battle's setup). Every hit on a part lowers the part's HP **and**
    the total by the damage dealt (`Event::BodyHurt { body, hp }` or the
    existing damage events carrying it).
  - **Breaking.** A part at 0 HP **breaks**: `Event::PartBroken { body,
    part }`; its attack goes with it (it no longer attacks or
    counters). It **stays on its tiles** (0087's starting rule: the
    picture still shows it) and can still be attacked there, the hit
    lowering only the total; it never breaks again. How a broken part
    keeps its tiles without counting as fallen (a part HP apart from the
    unit's, or a broken flag the fall checks read) is this ticket's
    call, in the ADR.
  - **Falling.** When the total reaches 0 the beast is defeated: every
    part leaves (`Event::UnitFell` each; `is_defeated(core)` true), so a
    `DefeatUnit` objective names the core part, which is only the body's
    anchor (its offsets are measured from it), not a weak point.
  - **Counters:** a part counters like any unit, with its own attack if
    it reaches the attacker (0087); no flag.
  - **What reaches a body.** *The agent's starting rules* (but the
    total, which is Nick's), written with
    their examples in `beasts.md` (*Body and parts*). The forecast and the
    AI's odds show the same numbers.

    | What happens | Rule | Example |
    | --- | --- | --- |
    | An area hit: an area art, a reaction that spreads, a keg's blast | Each part it touches is damaged once, however many of its tiles are hit, and each of those hits comes off the total too (Nick's rule: every hit on a part does). A strike and the reaction it sets off are two hits. | Arrow Rain covers two tiles of the Ice Claw and one of the Back: the claw loses 8, the back 6, the total 14. |
    | A push or a bump: Shove, Wind, overload, ice melting under it | A beast is **too heavy**: it isn't moved and takes no damage from it, and the forecast says "too heavy to push". Swirl moves nobody: it marks parts as it marks units. | Shove on the tail can't be chosen, and says why. Overload next to the beast still deals its 5, and pushes only the soldier beside it. |
    | A root | It holds the whole body, which can still attack from where it stands. An Oil mark's −1 Mov slows the whole body, once. | Ice on the claw standing in water: the beast doesn't walk in its next phase. |
    | An element mark or a stat debuff | It stays on the part that was hit. | The claw is marked with Fire: Water sets off the reaction on the claw, not on the head. |
    | A burning or charged tile | It hurts a body once per phase, however many of its tiles stand on one: the first part in body order that does, and the total once. | The beast walks onto three charged tiles: one shock, not three. |
- **A test beast built in test code** (a helper beside the core tests, used
  by the UI's too): three or four parts, **at least one of two or more
  tiles**. The beast table and the battle file are the second ticket's
  (step 1).
- **UI** (ADR-0038: the map scene, painted by every skin): the scene gives
  every tile of a part, with the part's label and picture (the tileset's
  picture for the part's class or id; the test tileset by `cargo xtask
  test-tileset`) on each and one HP bar per part. `UnitView` gets the body
  (e.g. `body: Option<BodyId>`) and, under model A, the part's tiles; its
  text says `body=N`. While the body walks, every tile is drawn at its own
  place plus the walking part's offset (`Mode::drawn_pos`). The cursor on
  any tile of a part is on that part. The kit's scene knows one `pos` per
  unit: check first how it can draw model A, and run the `engine-friction`
  skill if it can't. The glyph, picture and Playdate skins draw nothing new
  unless a part's look needs it.
- `docs/design/beasts.md` gets the table above, and the other starting
  rules 0087 left open; `battle.rs`'s rules (*Beasts* is on `Phase`'s docs since 1510,
  2026-12-15; its module head lists where each section is) and
  `movement.rs`'s module docs; the ADR.

**Expected size** (ADR-0092, ADR-0101): about 850 production lines (core
~700: tiles, the body, its reach, acting, breaking, and ~150 for the table;
UI ~150) and 800 of tests, about 2,000 changed lines with docs and the
ticket. If the estimate runs past that, the table of rules is the next piece
to split off, and no battle may hold a beast before it. The ticket step 1
splits off is about 250 production lines and 700 changed. Comparable: 0313
(save the village), a battle rule with its own state, events and AI.

**Either order with 1419** (movement on the engine's reach): the body's
reach goes through whichever `search` is there; if 1419 is not done, tell it
in its Context what a body needs.

**Out (do not do):**
- The glowing next part, the part bar in the forecast, the beast's combat
  picture, the target cycle's part names (1097).
- What a broken part leaves on the map, carving, drops (1098).
- The beast table, the battle-file entry and `test_beast.ron`: the ticket
  step 1 files.
- One picture drawn across several tiles: each part has its own picture
  here. 0087's aiming look needs one picture over the body; that is the
  ticket 1097 splits off.
- Beasts that fly, swim or push units.
- The real beasts and their numbers (1280).

## Implementation steps

1. **Split before coding** (`write-ticket`): file "The beast table, a
   battle file's beasts, and the test beast", `blocked_by` this ticket, and
   add its id to `blocked_by` in 1097, 1098, 1280 and 1707. It takes:
   - a beast table (e.g. `crates/content/src/beast.rs` reading
     `data/beasts.ron`): per beast its name, movement type, total HP and
     parts, each with an id, name, map label, the **offsets of its tiles
     from the core tile**, stats (a template and level, as an enemy entry),
     loadout (its attack) and whether it is the core;
   - `beasts: [(beast: "…", pos: (x, y), ai: …)]` in a battle file, which
     `BattleLoader` expands into the parts and a `Body`, checking that
     every tile is on the map, enterable and free, and that no two parts
     share a tile;
   - a public stand-in `assets/data/beasts.ron` with one test beast like
     this ticket's (ADR-0121's table gets its row; if it should rather take
     test entries from `assets-test/data/` as ADR-0057's tables do, an ADR
     says so), the format in the stand-in's notes, the entry in
     `assets/battles/README.md`, and `assets-test/battles/test_beast.ron`;
   - these criteria: content checks (parts that overlap, a part off the
     map); `test_beast` has a part of two or more tiles; `cargo shuyi
     frame-png` pictures of it whole, mid-walk and with a part broken in
     the glyph, picture and Playdate looks (in the private repository's
     `pictures/`, named in the PR, ADR-0146); `cargo xtask playtest
     test_beast` with each bot's result in the PR.
2. Read 0087's answers, 1095's code, `movement.rs` (`search`,
   `mover_info`, `threat_area`, `ThreatPlanner`), `battle.rs`
   (`plan_move`, `act` and the fall), `ai.rs`'s ordering,
   `legal.rs`, `scene.rs`, and the functions of `arts.rs`, `skills.rs`,
   `elements.rs`, `marks.rs` and `kegs.rs` that *Context* names.
   List every place that reads `Unit.pos` as
   the tile a unit fills or measures from
   (`grep -rn "\.pos\|manhattan" crates/core/src crates/bots/src`).
3. Write the ADR (model A or B), then the tiles helper and its callers,
   `beast.rs`, the body in `BattleState` and `BattleSetup`, and
   `Unit::body`.
4. The body's reach in `movement.rs`; route every caller through
   `reachable` (`grep -rn "reachable\|search(" crates/core`), and add a
   test that each of them (danger zone, threat arrows, the AI) sees a
   body's reach.
5. Acting and breaking in `battle.rs`; the AI's tests. Then the table, a
   row at a time, its test first: the hits of one art, reaction or blast go
   through one helper in `beast.rs` that counts each part once, and
   a push, a bump and a root ask it whether the unit is part of a body. The previews (`preview_attack`, `marks.rs` `preview_reaction`) use
   the same helper.
6. UI: the scene fields, the walk; snapshots.
7. The Act 1 bots' results are the same as before (no beast is in Act 1's
   battles yet).

## Acceptance criteria

- [ ] The test beast has at least one part of two or more tiles. That part
      can be hit from beside any of its tiles, an area attack over two of
      them hits it once, and no unit can enter any of them (core tests).
- [ ] One test per row of the table:
      `an_area_hit_counts_once_on_each_part_it_touches`,
      `a_beast_is_too_heavy_to_push`, `a_root_holds_the_whole_body`,
      `a_mark_and_a_debuff_stay_on_the_part_hit`,
      `a_burning_or_charged_tile_hurts_a_body_once_a_phase`. For the first
      two, the forecast says the same as the battle.
- [ ] `beasts.md` holds the table with its examples, marked as the agent's
      starting rules.
- [ ] The test beast moves as one: after its `Act` every
      part stands moved by the same offset, and no part ever ends on a
      tile that another unit holds, or that it can't enter and the body
      wasn't already on (core tests). A beast whose ice melted under it can
      walk out of the water (test).
- [ ] A body acts once per Beast Phase; a sibling's `Act` after it is
      refused (tests).
- [ ] Breaking a part emits `Event::PartBroken`, removes its attack (the
      AI's next choice never uses it, and it doesn't counter) and leaves
      the other parts fighting; the broken part stays on its tiles and a
      hit there lowers only the total (tests).
- [ ] Every hit on a part lowers the total too; the total at 0 defeats
      the beast, with parts left unbroken, and wins a `DefeatUnit` on it
      (tests).
- [ ] A player unit's move range, the danger zone and the threat arrows
      treat every tile of every part as a hostile unit's (tests).
- [ ] A suspend and resume and a rewind keep bodies, parts and broken
      parts; older saves load unchanged (tests).
- [ ] Snapshots of the test beast on the map whole, mid-walk and with a
      part broken, in the glyph, picture and Playdate skins; every tile of
      a two-tile part is painted, and its HP bar once.
- [ ] The beast-table ticket is filed and named in the `blocked_by` of
      1097, 1098, 1280 and 1707.
- [ ] The GDD (Part 5, *Magic, Elements, Combat Arts and Beasts*, and Part 3's
      short version) says what this built (how a beast moves and what
      reaches it), through the `content-change` skill (AGENTS.md rule 11), or the PR says why its
      text is still right.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the body's reach (walls, water, units in the way, its own parts
  never blocking it), acting, breaking, the total, defeat, range to and
  from a part of several tiles, each row of the table.
- Property: for random boards and bodies, every tile of a body's reach
  keeps the whole body on free tiles that it can enter or already stood
  on; a body's parts keep
  their offsets after any command sequence (`legal.rs` random play), on
  boards with water, ice and kegs and an army that also plays Shove, Wind,
  overload, a thaw under the beast and a lit keg beside it.
- Snapshot / integration: the scene's text with a body; the three skins;
  the save round trip.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
