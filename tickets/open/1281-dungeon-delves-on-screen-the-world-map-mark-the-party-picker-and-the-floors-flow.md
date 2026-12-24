---
id: "1281"
title: "Dungeon delves on screen: the world-map mark, the party picker and the floors' flow"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1277", "1632"]
nick_input: decision
completed:
---

# 1281 — Dungeon delves on screen: the world-map mark, the party picker and the floors' flow

## Context

Nick's storefront-hook search (2026-11-16) settled the game's hook:
legendary beasts hidden at the bottom of dungeon delves, fought as a
raid. The chain is 0085–0088, 0772, 1091–1099 and 1275–1281. 1277
builds the delve's rules: `NodeKind::Delve`, `DelveDef` and `DelveState`,
the floor generator, the Way Down and the Way Out, and the commands on
`Campaign`: `start_delve`, `go_on`, `finish_floor`, `set_delve_pack`,
`swap_units` (`set_party` after 1632), `retry_delve` and `leave_delve`.
The entrance is a stop too, like a Way Out floor without the rest: the pack
is set and units swapped there, and `go_on` starts the floor. The work was
split when 1277 was written, because rules and screens together were 2,700–3,200 changed
lines (ADR-0101). This ticket is the screen half, so a player can reach
a delve from the world map and play it through.

The rules come from 0088's answers in `docs/design/delves.md`
(2026-11-30). Where this ticket's text differs from it, `delves.md`
wins. What the screens need from it:

- **The party:** the dungeon sets the size (3–6); the lord is always in
  it; on a Way Out floor units can be swapped with the ones at camp.
- **The count:** one 7-turn count per floor, shown in the screen's top
  corner from the first turn, for example `Hole caves in: turn 2 of 7`.
  The first time, a Vix tip says the hole will cave in; its words wait
  for the writer (0766, `AGENTS.md` rule 3).
- **A Way Out floor** (every third floor) is a stop on arrival (the
  starting rule in `delves.md`, *Open sub-questions*): HP restored,
  Preparations, the swap, then `Leave` (home with the haul) or `Go on`.
- **A defeat** offers Rewind or Retry from the last Way Out floor (or the
  entrance), nothing kept.
- **Entering** starts at the top or at any Way Out floor reached before.
- **The mark:** a cave mouth (a dark arch) on a stone-grey square, the
  enemy level above it; the panel reads the dungeon's name, `Dungeon`,
  `Lv 8 · 6 floors` and `Deepest: floor 3` (`delves.md`, *The mark on
  the world map*). It is the low-resolution stand-in until 1082's icons.

**What it builds on:**
- The world map screen: `crates/ui/src/screens/world_map.rs` with
  `PlaceMark` and `FindKind` in `world_map/view.rs`, painted by
  `glyph.rs`, `picture.rs` and `playdate.rs`.
- The game flow: `crates/ui/src/flow.rs`.
- Screens are built as logic, then a view, then a skin (ADR-0054), as the
  engine's `screens/options.rs` is.
- Keys work through `Action`s only (the `keyboard-input` skill).
- No screen today lets the player pick who deploys, and a delve needs one.
- 1632 changes the delve's functions before this ticket calls them:
  `Campaign::set_party` replaces `swap_units` (the whole party in one call),
  and `DelveEvent::WayOut` holds the arrival's `rewards` (`BattleRewards`:
  the bonus for unused rewinds and its level-ups).

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the gaps
below, which this ticket would have hit, none reachable by a player today:

- **Gold spent in Preparations.** `Campaign::finish_floor`
  (`crates/core/src/delve.rs`) counts the gold found on a floor as the
  battle's gold less the campaign's. Preparations spends the battle setup's
  gold and leaves the campaign's alone. So with 1,000 gold, a 500 gold
  purchase and a 50 gold chest, nothing is found, the army still has 1,000
  gold and keeps the item: the purchase was free and the chest's gold lost.
- **An authored last battle.** A delve's `last` may name any battle, but
  `finish_floor` gets only the `DelveDef` and the state, so it can't give
  that battle's `clear_gold`, `clear_items` or recruits as
  `Campaign::apply_result` does. 1632 records the win in `battles_won` and
  makes the loader refuse those rewards until the rules give them; step 2
  gives them. No shipped delve has a last battle yet, and 1280's part
  materials (1098) are not affected.
- **Sight on a dark floor** is worked out from nothing about a dozen times
  a frame (counted in the code): `BattleScreen::sight`
  (`crates/ui/src/screens/battle/mod.rs`) keeps no answer, and the scene,
  the threat view, the panel, the tips and the critters each ask it.
- **Saves inside a delve.** `Campaign::delve` is saved, but nothing in
  `flow.rs` reads it. `FlowScreen::resume` (Continue) finds the battle with
  `world_fight` and `trpg_content::skirmish::battle`, which don't know a
  generated floor, so a suspended floor would not continue.
  `FlowScreen::begin_world` (Load) always opens the world map, and there
  `start_delve` answers `DelveError::InDelve` while a visit is open: the
  party could enter no delve again.
- **Arriving at a delve does nothing.** `WorldMapScreen::enter`
  (`world_map.rs`) lets `WorldEvent::DelveAhead` fall into its catch-all.
- **The test delve can't be reached by hand.** Its place (`mine` in
  `assets-test/worldmaps/test_world.ron`) opens on the flag `test_delve`,
  which only a test sets.
- **A rest doesn't gather the party.** Units the cave-in left behind
  (`DelveState::left_behind`) and the enemies that followed
  (`DelveState::followers`) still start apart from the group in the Way Out
  floor's battle, after the party has rested and swapped units. That is
  1277's starting rule; `delves.md` doesn't say (the second question below).

1457 (moving into or near an enemy you can't see) is best asked before this
lands, since this is where players first meet dark floors. It isn't a
blocker.

The same audit found that nothing shows the delve's own moments:

- **The hole has no picture.** It is a plain `floor` tile with the exit area's
  tint (`BattleScreen::add_ranges`, `crates/ui/src/screens/battle/mod.rs`).
- **The cave-in has no moment.** No screen reads `Event::CaveIn`, or
  `DelveEvent::LeftBehind` and `Followed`: the floor ends, another begins.
- **The map menu's objective line is an escape's** (the `WayDown` arm in
  `crates/ui/src/screens/battle/map_menu.rs`), left for this ticket.
- **The floors have no sound bed.** `battle::floor`
  (`crates/content/src/battle.rs`) passes `ambience: None`, and
  `AmbienceTable::battles` (`crates/content/src/ambience.rs`) knows only
  battles that have a file.

**What comes first:** 1703 (does the player see the hole from the start, what
do enemies do in the dark, can finds be used on the way down) and 1655 (one
scene function for dark floors) name this ticket in their `blocks`. Follow
1703's answers in `delves.md` and wait for the build tickets it adds here.

## Nick input

**Answered by 0088** (`delves.md`): the party, the Way Out floor's
stop, retrying, entering and the mark (Nick picked the cave mouth from
four rendered candidates). Preparations comes before the first floor as
before any battle, and again on each Way Out floor.

**Decision** (two questions in one message, the `ask-nick` skill, before the
flow is built).

**1. The shop.** `delves.md` says only "Preparations opens (items from the convoy)",
so whether its **Shop tab** shows inside a delve is open:

- **A. No shop, at the entrance or on a Way Out floor.** Buy before you go
  down. Supplies then matter. Downside: a player who forgot has to walk
  back to a town.
- **B. At the entrance only.** Close to *Darkest Dungeon*, where provisions
  are bought before the expedition sets off. Downside: the same tab is there
  once and gone later, so the screen has to say why.
- **C. At the entrance and on every Way Out floor.** *Slay the Spire* puts
  merchants on the way up. Kindest, and no extra rule to learn. Downside: a
  shop at the bottom of a cave, and gold replaces planning.
- Or describe your own.

Recommendation: **B**. Each is a few lines (which shop the flow hands to
Preparations). The gold is counted right whichever he picks (step 1).

**2. After a rest, does the party gather?** When a hole caves in on the floor
above a Way Out floor, some units are left behind and some enemies follow.
The party then rests, opens Preparations and swaps units. When its battle
starts:

- **A. Everyone gathers, and the followers are lost.** The rest is a clean
  start. Downside: a cave-in just above a rest costs almost nothing.
- **B. Everyone gathers, and the followers start at a distance.** The
  cave-in still costs a harder fight. Downside: enemies wait politely while
  the party shops and rests.
- **C. As built: units stay scattered**, and the stop's screen says who
  starts apart before `Go on`. The cave-in keeps its full price. Downside: a
  unit rests with the party, then starts alone beside enemies, and a unit
  swapped in needs a rule for where it starts.
- Or describe your own.

Recommendation: **A**, because `delves.md` calls the floor a rest. Each is a
small change: A clears two lists on arrival, B also places the followers, C
adds a line to the stop's screen.

The look has a question of its own, asked by the ticket split off for it
(*The look*, below).

## Scope

**In:**
- `PlaceMark::Delve` (the cave mouth on its stone-grey square) and its
  panel lines in the glyph, picture and Playdate world-map skins. No
  `FindKind` row (0088 named none).
- Where to start: the top or a Way Out floor reached before, asked on
  entering when there is a choice.
- **Counting the gold right:** what Preparations changed goes back to the
  campaign when it closes, before a floor's battle or `Leave` (step 1).
- **An authored last floor's rewards** (step 2, in `core`).
- **Sight kept, not recomputed** (step 7): before dark floors reach
  players, the player's sight and the hint tiles are kept until the battle
  or the moved unit's drawn tile changes. Independent of 1458, which changes
  how the dark is painted: either order works.
- The Shop tab inside a delve and whether a rest gathers the party, as Nick
  answers above (the second with a core test); both answers go into
  `delves.md` (*Between floors*), and into the GDD's Part 6
  (`assets-private/gdd/`) if its text would then be wrong.
- **Saves.** A suspend on a floor continues on that floor:
  `FlowScreen::resume` builds its battle from `Campaign::delve` through
  `trpg_content::delve::floor_battle`, not `world_fight`. A campaign loaded
  with `Campaign::delve` set opens at its stop (the entrance or the Way Out
  floor), never on the world map. That the player can save at a stop is
  *the agent's starting rule* (`delves.md` doesn't say): record it there as
  one, in *Open sub-questions*.
- **Test data:** a debug-menu entry of its own (`crates/ui/src/debug.rs`,
  beside "Test world map") that starts the test world with the flag
  `test_delve` set. "Test world map" and its snapshots don't change.
- The party picker: lists the roster and toggles units in and out within
  the size range, the lord always in, with a Playdate skin. The same
  screen does the swap on a Way Out floor, where a party already short may
  stay short (`set_party`'s rule, 1632), so a small army is never stuck.
- The count's corner line on a delve floor, in every battle skin; the
  Vix tip's trigger, once its words exist (until then, add the tip to
  the writer's list in 0766's Completion notes or its follow-up). The map
  menu's objective line gets its own words too.
- The ticket for the look, filed before coding (*The look*, below).
- The Way Out floor's stop: rest, the arrival bonus for unused rewinds
  with the usual level-up screen for each unit that levels (from
  `DelveEvent::WayOut`'s `rewards`), Preparations, the swap (`set_party`),
  `Leave` or `Go on`.
- The flow: `WorldEvent::DelveAhead` → where to start → the picker →
  Preparations → each floor's battle → `finish_floor` → the next floor,
  a Way Out floor's stop, or the world map. `Leave` returns to the world
  map. A defeat's Game Over offers Retry from the last Way Out floor.
- Snapshots and frame-png pictures.

**Out (do not do):**
- The other rules (1277, 1632), darkness (1278), hunts and lairs (1279,
  1280); what 1703 decides, and building it.
- The hole's picture, the cave-in's moment and the cave sound bed: they are
  the look's ticket. Until it lands the hole keeps its tint.
- A card between floors ("Floor 4 of 6"): 0813 decides changes between
  screens.

## Implementation steps

**Size (ADR-0092):** about 850 production lines (one list screen with
toggles, a world-map mark, the Way Out stop's menu and the corner line: 550;
the last floor's rewards 100; the kept sight 50; saves, Continue and the
debug entry 150) and about 2,200 changed lines with tests. That is past the
planning size of 2,000 even without the look, so **split first** (`write-ticket`), once 1277's and
1632's code is read: the party picker and the mark (steps 4 and 5) in one
ticket, with their acceptance criteria and tests, and the flow and the saves
in this one, which adds the new ticket to its `blocked_by`. If this one is
still over, steps 2 and 7 go next.

1. **Gold.** One place in the flow, whenever Preparations closes at a stop
   (the entrance or a Way Out floor): write everything it changed back to the
   campaign, so that `finish_floor` counts only the floor's own gold and
   `Leave` right after it loses nothing. That is the setup's gold, stock and
   pack (`DelveState::pack`), the bench, and the loadouts of the party's
   units; take only the loadout from those, since their id and position are
   the floor's. `flow.rs`'s `prepared` does it for the bench alone today
   (`Campaign::set_members`). `set_delve_pack` takes the pack out of the
   stock, and the setup's stock has given it up already, so don't take the
   items twice. A Retry
   builds Preparations again from the campaign's retry point, not from how
   the player last left them, so a purchase and its gold are undone
   together. Write the failing test first.
2. **An authored last floor**, in `core`. `Campaign::finish_floor` also
   takes the floor's `BattleDef`. When the floor is the last and the delve
   names a `last` battle, before `go_home` it puts `clear_gold` and
   `clear_items` in the haul, adds `state.recruited()` to the roster and
   records the battle's id in `battles_won`, through one helper shared with
   `Campaign::apply_result`. Generated floors are unchanged. Lift the
   loader's refusal of these rewards that 1632 added
   (`crates/content/src/delve.rs`), with its tests and the format's
   description, and update the callers in `crates/bots/tests/baseline.rs`.
3. Read `docs/design/delves.md`, 1277's completion notes and its code,
   `world_map.rs`, `flow.rs`, and one list screen in the engine.
4. **The mark:** `PlaceMark::Delve` in `world_map/view.rs`, drawn by the
   three world-map skins; its panel lines. If 1082 is done, add the
   delve's icon to its icon table. If not, add the delve to 1082's list.
5. **The party picker:** a screen (logic, then view, then skin, ADR-0054)
   that toggles units with `Confirm`, moves with the cursor Actions,
   leaves with `Cancel`, keeps the lord in, and refuses to start outside
   the size range (the view says why, through text keys); reused for the
   swap on a Way Out floor. PC and Playdate skins
   (`crates/ui/src/screens/playdate/`). It goes on the game's screen list
   so `cargo shuyi check --target` sees it.
6. **The flow** in `crates/ui/src/flow.rs`: the path above, with the
   Way Out floor's stop, its bonus and level-up screens, and Retry from it.
   `floor_battle` returns a battle with `preparations: false`, so `restart`
   would skip Preparations: the delve's stop opens that screen itself, and
   only there.
   Handle `WorldEvent::DelveAhead` in `WorldMapScreen::enter`. Then the two
   save paths of the Scope: `resume` on a floor, `begin_world` at a stop
   (`DelveState::stop`). Write their failing tests first. The module doc gets
   the delve's path.
7. **The kept sight.** In the battle screen, keep the `TileSet` of `sight()`
   with the moved unit and its drawn tile as its key, and drop it where
   `threat.battle_changed` and `guide.battle_changed` are called. Keep the
   hint tiles that `dark::lay` works out (`battle/dark.rs`) beside it, keyed
   the same way plus the Unseen enemies option. On a lit map build no set.
   Add a dark battle to `bench/`, once a delve floor can be started there.
8. **The count's line** in the battle screen's corner, in every skin,
   from the floor's objective (1277), its text by lang key. It is the same
   widget as the corner line for the turn and the objective that 1718 asks
   Nick about: whichever is built second reuses the first. So make it one
   small view (a line of text, and whether it is urgent), not a delve's own.

### The look: split it off before coding

This ticket is already past 2,000 changed lines, and the look adds about 250
production lines and 650 changed. So first file it with `write-ticket`,
`blocked_by` 1281, with `blocks: ["1280"]` and `nick_input: decision`, from
these notes:

1. **Find the art** (`cargo shuyi private-assets --library`). Dark pits with
   drawn edges are in the owned `tiny-tales/tilesets/`:
   `dungeons-1/Images/Set_A_Mines1.png` and `Set_A_Fortress1.png`,
   `dungeons-2/Images/Set_A_Mines2.png`. Dust, rubble and shattering effects
   are looked for in `bytewright/effects/pixel-vfx-sfx-mega-pack/`
   (`catalogue.png`), which has the sounds `rockfall`, `rubble` and
   `amb_cave`; one more loop is `soundscape_cave_loop.ogg` in
   `bytewright/creatures/ambient-critters/soundscapes/`. The audit found no
   drawn hole closing, so it may be a pit covered by a drawn effect. Listen to
   each sound first.
2. **Then ask Nick one question** (`ask-nick`) with moving mockups in the
   picture look, with sound, of the same dark floor: how does the cave-in
   look, and which hole picture?
   - A. *The hole falls shut:* the view goes to it, the screen shakes, drawn
     rubble closes it over a few frames with a rockfall sound, then a line
     names who was left behind (recommended; about 150 lines). About 2
     seconds each time.
   - B. *The whole floor goes:* the shake, drawn dust and stones over the
     view, then dark, then the line. More dramatic; the hole itself is hidden.
     About 150 lines.
   - C. *Short:* the shake, the sound and the line; the tile changes at once.
     Quick, and flat. About 80 lines.
   - Or describe your own.
3. **Build:** the hole as a mark in the map scene (ADR-0038), shown when 1703's
   rule shows it and painted by every map skin, in place of the bare tint. The
   moment plays once on `Event::CaveIn`, before the floor's result; the names
   are `DelveState::left_behind` after `finish_floor`. Fast and skip work as in
   other battle moments. On the Reduced and Minimal tiers, and with idle motion
   off, nothing shakes and the last frame shows (0093's switch too, if it
   exists). The shake is the engine's `Ctx::shake` (engine 4153, in the pin):
   it already obeys idle motion and the player's settings, but not the
   graphics tier, so ask for it only on the Full tier. Drawn frames only: never bend, slide or crumble a still by code.
4. **The cave bed:** an optional `ambience` in the delve file (`RawDelve`,
   `crates/content/src/delve.rs`), checked like a battle file's, that reaches
   the battle screen for a floor's battle (its id is `<delve>_floor_<n>`).
5. A credit for each file used; the answer in `delves.md` (*The hole down*);
   GDD Part 6 if its text would be wrong. Critters on the floors are out.

## Acceptance criteria

- [ ] The world map shows the delve's mark in the glyph, picture and
      Playdate looks (snapshot tests), and frame-png pictures of them are
      in the private repository's `pictures/` (ADR-0146).
- [ ] The party picker refuses a party outside the size range or
      without the lord, and at a Way Out floor lets a party that is already
      short go on (screen test); its frame-png pictures go there too.
- [ ] A Way Out floor's stop offers the swap, Preparations, `Leave` and
      `Go on`; `Leave` returns to the world map with the haul in the
      stock (flow test).
- [ ] Buying an item in Preparations and then opening a gold chest on the
      floor leaves the army charged for the item and the chest's gold in the
      haul (flow test), at the entrance and at a Way Out floor.
- [ ] Buying an item, packing it, changing a unit's weapon and then choosing
      `Leave` keeps each item once, the gold spent (flow test).
- [ ] A last floor's gold, item and recruit each arrive once, in Classic
      and Casual, and a generated last floor gives only what was found.
- [ ] Arriving at a Way Out floor with unused rewinds shows the bonus and
      the level-up screen of a unit that levels (flow test).
- [ ] On a dark floor, ten idle frames work the sight out once, and the
      `bench` job plays a dark battle.
- [ ] Nick's answer on the shop is in `delves.md`, and Preparations inside a
      delve follows it (flow test).
- [ ] Nick's answer on gathering is in `delves.md`, with a core test of where
      left-behind units, followers and a swapped-in unit start after a rest.
- [ ] Suspend on floor 2 of the test delve, then Continue: the same floor,
      turn, count, haul and rewinds (flow test).
- [ ] A save made at a stop loads at that stop (flow test, at the entrance
      and at a Way Out floor).
- [ ] After either, leaving by the Way Out lets the party enter a delve again
      (flow test).
- [ ] The world map's panel no longer reads a delve's place as empty
      (`world_map.kind.empty`; view test).
- [ ] The debug menu reaches the test delve, and the Test world map's
      snapshots are unchanged.
- [ ] The count's corner line shows on a delve floor (scene test), and the
      map menu's objective names the hole, not an exit.
- [ ] The look's ticket is in `tickets/open/`, blocked by this one and named as
      a blocker of 1280.
- [ ] A flow test enters the test delve from the test world map, picks a
      party, plays its floors with the bots and is back on the world map
      after the Way Out.
- [ ] `cargo shuyi check-keys` and `cargo shuyi lint` pass (no key named
      in code).
- [ ] What is left to judge by playing is in the Completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the picker's toggles and size check.
- Unit, `crates/core/src/delve/tests.rs`: an authored last floor's gold,
  item and recruit, each once, in Classic and Casual; its id in
  `battles_won`; a generated last floor.
- Unit, battle screen: the kept sight equals a fresh one after a move, a
  walk step, a command and a rewind.
- Snapshot / integration: the mark in three skins; the picker; the
  delve's flow end to end on test data.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
