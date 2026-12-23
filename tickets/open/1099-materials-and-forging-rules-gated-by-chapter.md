---
id: "1099"
title: "Forging rules, gated by chapter"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1098", "1434"]
nick_input: decision
completed:
---

# 1099 — Forging rules, gated by chapter

## Context

Nick's storefront-hook search (2026-11-16) ended on legendary beasts
hidden at the bottom of dungeon delves. Their reward is **forging**. Nick
on the balance: "we shouldnt go overboard with [traits] or else we turn
from SRPG to looter", and "we need gated progression gates like you
cannot get tier 3 weps super early … we can prob gate based on
act/chapter like we're doing w steel".

This ticket builds the rules and the data; the screens are 1275 (forging)
and 1748 (disenchanting, the trade shop), the materials and what gives
them are 1098, and the grinder bot that keeps crafting optional is 1276.
**The rules are 0087's answers** in
`docs/design/weapons-and-items.md` (*Forging*) and
`docs/design/beasts.md` (*Breaks*, *Drops at the kill*, *The trade
shop*); the trait list is 1434's. Where they differ from the sketch
here, the decision wins. 0087 decided (2026-11-30):

- **Forging is onto a base weapon** the player owns (Iron, Steel…), with
  beast materials and gold, at a town Blacksmith. The result is the same
  weapon, forged: same kind, tier and rank, with **traits** and better
  numbers.
- **Numbers:** at most Mt +2, Hit +10, Crit +10 over the base, and Mt
  never reaching the next tier's weapon of the same kind (at most its
  Mt − 1). Weight, range, durability and repair price stay the base's.
- **Trait slots by the base's tier:** Iron and Steel 1, the next tier 2,
  the top tier 3.
- **A beast's element comes on top, not in a slot:** a weapon forged from
  its material carries it, and every strike with the weapon, plain ones
  too, takes that element (`magic.md`, *Element states on tiles*).
- **Moving up is disenchanting:** a forged weapon's traits come off onto
  a new base; the old weapon goes back to its plain base (*the agent's
  starting rules*: the boosts aren't moved, it costs gold).
- **Materials:** each part's rare material, the body's commons, and a
  **generic material** (delve floors and beast fights). **No farming:**
  each beast is fought once.
- **The trade shop:** once a beast is slain, it sells that beast's parts
  for the generic material (*tunable*: common 3, rare 15); *the agent's
  starting rule*: a tab of every town Blacksmith.

What it builds on:

- **Items** (`crates/core/src/item.rs`): `ItemDef` (Weapon, Armour,
  Accessory, Consumable, Seal), `ItemTable`, `WeaponDef` (its `special`
  and `WeaponPassive::mods` are the model for a built-in effect),
  `WeaponInstance { def, durability_left }` and the party `Stock`.
  Loaded by `crates/content/src/item.rs` (`RawWeapon`, …) from
  `assets/data/items.ron`, the public stand-in of the private
  `content/data/items.ron` (ADR-0117).
- **The chapter gate** of the basic shop: `shop::Unlock::Chapter(n)` and
  `BasicStock::shop(chapter)` (`crates/core/src/shop.rs`,
  `crates/content/src/basic_shop.rs`), the number from
  `ChapterDef::number` (`crates/ui/src/flow.rs`, `basic_shop`). Iron from
  Chapter 2, Steel from Chapter 5, a third tier at Act 2 a placeholder.
- **Trades between battles**: `Campaign::trade` with `TownTrade`
  (`crates/core/src/worldmap.rs`) and `shop.rs`'s `buy`, `sell`,
  `repair`, `pay`, each checking before it changes anything. Repairs of
  rare weapons with materials were deferred "until materials exist"
  (`weapons-and-items.md`, *Durability*).
  Which weapon a repair means is written twice today: `prep::WeaponAt {
  Stock(usize), Held(PrepUnit, usize) }` for Preparations, and
  `TownTrade`'s `RepairStock` and `RepairHeld` for a town. The forge
  needs the same address, so step 5 makes one type of them first.
- **Combat**: `CombatMods` and `Unit::combat_input`, which already add a
  special weapon's passive to each of its strikes.
- **Element states on tiles** (1091: `BattleState::react`,
  `Event::TileStateChanged`), for a trait that leaves a state (step 6).
- **Materials** (1098): `ItemDef::Material` with its rarity and beast,
  counted in the party `Stock`; `Campaign::gain_material`, which every
  source uses (a won fight's spoils, a delve's haul); the stand-in and
  test materials.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the forge shares one `WeaponAt<U>` with the town's trade and
Preparations instead of adding a third copy (step 5); the material kind,
`gain_material` and the delve's materials moved to 1098; one model of a
forged weapon, its base plus a forging (step 2); a material's traits can be
looked up from the material (step 4); and Nick is asked what a forged weapon
is called before the save format is fixed.

## Nick input

**Answer first:** ticket 1434 (the trait list).

**Then a decision, before coding** (the `ask-nick` skill), because the
answer is saved with every forged weapon. Nothing about names is decided:
two Iron Swords forged with different traits would differ only in their
detail text. Record the answer in `weapons-and-items.md` (*Forging*).

*What is a forged weapon called?*

- **A. The base's name:** "Iron Sword". Nothing to build; two forged ones
  look the same in every list.
- **B. The base's name with a mark:** "Iron Sword+", as in Three Houses.
  Shows that it is forged, not which one it is. About 10 lines.
- **C. The player can name it**, with a suggestion already filled in, so
  Confirm skips it. Path of Radiance and Awakening let you name a forged
  weapon. A weapon that stays with a unit all game gets a name of its own,
  for one more step at each forge. About 80 lines, here and in 1275.
- **Or describe your own.**

Recommendation: C.

*If it has a name or mark of its own, does it follow the traits onto a new
base when the weapon is disenchanted?* **Yes** (recommended): to the player
it is still the same weapon; the old one goes back to its base's name. **No:**
simpler to explain, and the name he chose is lost with each move up.

Nothing is asked after merge: it is
verified by tests; the agent's starting rules and anything left to judge
by playing go in the Completion notes for the Act 1 playtest's
checklist (1064) or the next playtest after this chain.

## Scope

**In:**
- **One weapon address**, `WeaponAt<U>`, for the town's trade,
  Preparations and the forge, and the two shops' Repair rows built once
  (step 5).
- **Forged weapons**: a base weapon with **traits** (1434's table),
  number boosts and the beast's **element**, and their effects in combat.
- **A forged weapon's name**, as Nick answers: the rule, the saved field if
  it needs one, and one function that every list shows a weapon's name
  through. If he picks C, the step that asks for the name is 1275's: add it
  to 1275 when his answer is recorded.
- **From a material to its traits** (step 4), so that a beast part's info
  panel (1097) and the forge (1275) can say what a material forges. If 1097
  is done, add those words to its panel line; if not, 1097 does.
- **Recipes** (base kind or weapon + materials + gold → the traits and
  boosts it gives), in a new data table; **tiers** with their trait slots
  and chapter unlocks.
- `Campaign::forge` and `Campaign::disenchant`, checked before they
  change anything.
- **The trade shop's rules:** what it stocks (the slain beasts' parts:
  the campaign remembers which beasts were slain) and its prices in the
  generic material; `Campaign::trade_material`.
- Content checks: a forged weapon never passes 0087's caps, never more
  traits than its tier's slots, recipes name real weapons and materials.
- Public stand-in data, test data, and the real data in the private
  repository (`content-change` skill).

**Out (do not do):**
- The forge screen (1275), the disenchant and trade screens (1748). The
  material kind and what gives materials: breaks, kills, delve floors
  (1098) and hunts (1279). Beasts and their parts (1095–1097). The
  grinder bot (1276).
- Typing a weapon's name on the Playdate (it keeps the suggestion) or in
  Chinese (0262).
- Forging armour or accessories, forging at an on-map Blacksmith or in
  Preparations (0087: town Blacksmiths only, a starting rule).
- Materials as rewards for stars or visions (0048's decision).
- The frost wyrm's own materials and recipes (1280).

## Implementation steps

1. Read *Forging* (`weapons-and-items.md`), `beasts.md`, *The grinder
   bot* (`playtest-bots.md`) and 1434's trait list. Measure the trait
   list: if more than about six traits need new combat code (not
   `CombatMods` fields that exist), or disenchanting and the trade shop
   push the estimate past about 2,000 lines, split it before coding with
   `write-ticket` (this number keeps the forged model, recipes, tiers and
   the traits that reuse `CombatMods`; the rest is a new ticket blocked by
   it, which 1276, 1280 and 1748 then name in `blocked_by`; 1275 too if
   the Forge tab needs what was split off). Step 5's `WeaponAt<U>`
   and shop part stands alone, so it is the first thing to split off.
2. **The model of a forged weapon** (`item.rs`): it stays the same item,
   its base. `WeaponInstance` gets `forged: Option<Forging>`, `Forging {
   traits: Vec<TraitId>, boosts: Boosts, element: Option<Element> }`
   (boosts: Mt, Hit, Crit), left out of a save when `None` (ADR-0039). If
   Nick picks a player's name, it goes in the `Forging` too (`name:
   Option<String>`), no longer than the weapon lists have room for (as
   `ItemDef`'s `short_name`). `WeaponDef` gets nothing, and no recipe
   makes another item: traits move between bases, and an item for every mix
   would not work. Record it in an ADR if it is a new pattern
   (`write-adr`). Everything that reads a weapon's numbers for combat, the
   forecast, unit info and the bots adds the boosts in **one** place.
   Selling, stocking and repairing go by the base.
3. **Traits** (`item.rs`): `TraitId`, `ForgeTrait { name, effect:
   TraitEffect }` in a new `ItemTable::forge_traits` (battle data, so it
   stays in `GameTables::items`). `TraitEffect` has one variant per kind of
   effect 1434 lists; a trait made of combat numbers returns `CombatMods`,
   added in `Unit::combat_input` next to the passive's mods.
   **The element** is set there too, as the strike's own (the combat
   input's `weapon.element`, which the battle's `element_of` reads): the
   reactions with the target and its tile then come from
   `BattleState::react_to_hits` with no new code. *The agent's starting
   rules:* a weapon has one element, so a later forge's replaces it, and
   disenchanting moves it with the traits.
4. **Recipes and tiers** (new `crates/core/src/forge.rs`): `Tier { id,
   unlock: Unlock, slots, next: BTreeMap<WeaponKind, ItemId> }` (the next
   tier's shop weapon of each kind, whose Mt a forged one may not reach),
   `Recipe { id, base, tier, materials: Vec<(ItemId, u32)>, gold: Gold,
   gives: Forging }`, where `base` is a weapon kind or one weapon's
   `ItemId`, `ForgeTable { tiers, recipes, trade }`, and
   `ForgeTable::recipes_for(&self, weapon, chapter) -> impl Iterator`.
   Reuse `Unlock` (so a special unlock, 0044, works here too).
   Also the table read backwards: `ForgeTable::forges(&self, material) ->
   impl Iterator`, the traits the recipes using that material give, each
   once, in the table's order; nothing for a material no recipe uses. No
   text or trait is stored on the material, so the two can't disagree.
5. **One weapon address, then forging.**
   - *The address* (`crates/core/src/prep.rs`, `worldmap.rs`): make
     `WeaponAt<U> { Stock(usize), Held(U, usize) }` generic over how a
     unit is named: `PrepUnit` in Preparations, the roster's index
     (`usize`) in a town and the forge. `TownTrade`'s `RepairStock` and
     `RepairHeld` become `Repair(WeaponAt<usize>)`. The trade rules stay
     where they are (`ShopSession`, `shop::repair`).
   - *The shops' rows* (`crates/ui/src/screens/shop.rs`): one builder for
     the Repair rows (the stock's, then each unit's slots) and one for
     the holder's name, replacing `repairs` and `holder` in both
     `screens/town.rs` and `screens/preparations/shop.rs`.
   - *Whether a line can be chosen:* `TownTrader::rows` clones the whole
     campaign for each line and tries the trade on the copy. Give `core`
     a read-only check that answers what `Campaign::trade` would, without
     changing or copying anything, and use it there. Both screens' rows
     and enabled lines stay as they are (no snapshot changes). Expect 30
     to 60 lines saved in all; this is tidying, and its speed was not
     measured, so claim none.
   - *Forging* (`forge.rs` and `campaign.rs`): `forge(recipe, copy,
     stock, gold, chapter, items) -> Result<Forged, ForgeError>` checks
     that the tier is reached, the recipe takes this copy's base, the free
     trait slots hold what it gives, and the materials and the gold are
     there; then it takes them and adds the traits and boosts to the
     copy's `forged`. Forging a copy again never passes 0087's caps: the
     boosts stop there (*the agent's starting rule*). Its durability left
     and its repair price don't change; a repair costs gold only (0087).
     `Campaign::forge(&mut self, forge, items, chapter, order:
     &ForgeOrder) -> Result<Forged, ForgeError>` with `ForgeOrder { recipe,
     at: WeaponAt<usize> }`, the address a town's repair uses. On `Err`
     nothing changes. The chapter number is the caller's, as
     `BasicStock::shop` takes it.
6. **On-hit traits.** A trait that does something on a hit (leaves a
   tile state, 0087's example) does it where the strike resolves, by
   calling `BattleState::react` (`crates/core/src/battle/elements.rs`), so
   its events, replays and rewind are 1091's. `react` is `pub(super)`: the
   call goes inside the `battle` module, not in `combat.rs` or `forge.rs`.
7. **The trade shop.** The campaign remembers the slain beasts (e.g.
   `Campaign::slain_beasts`, added to when a won battle felled one, saved
   with `#[serde(default, skip_serializing_if = …)]` so older saves load, ADR-0039); the trade
   shop stocks exactly their parts, priced in the generic material
   (`ForgeTable::trade` data, *tunable* common 3, rare 15), through
   `Campaign::trade_material(order) -> Result<…>`, checked first like
   `TownTrade`. **Disenchanting:** `Campaign::disenchant(from, onto)`
   moves the traits into the new base's free slots, and the element, sets the old
   weapon's `forged` to `None` and takes the gold; refused over the slots.
8. **Content** (`trpg-content`): a `RawTrait` list in `item.rs`; a new
   `crates/content/src/forge.rs` modelled on `basic_shop.rs`
   (`FORGE_PATH = "data/forge.ron"`, `TableRon::<ForgeTable>` registered
   in `formats.rs`, `Content::forge`). Every error reported (ADR-0005):
   an unknown item, a base that isn't a weapon, a material that isn't one,
   an unknown tier or trait, **more traits than the tier's slots**, and
   **boosts over 0087's caps**, checked for every weapon a recipe can take:
   Mt +2 over the base and below the next tier's Mt, Hit +10, Crit +10. Add
   `data/forge.ron` to the tables `.github/playtest-levers.sh` lists: the
   private one's path if 0172 is done (it adds the arm for the content); if
   not, the public `assets/data/forge.ron` beside `basic_shop.ron`, and a
   line in 0172 naming the private one.
9. **Data**: the public stand-in `assets/data/forge.ron` and its traits in
   `assets/data/items.ron` (plain, no story names), each format described
   in the file's comment as `basic_shop.ron` does; test recipes on 1098's
   test materials (ids `test_…`) and a test weapon copy already forged, in
   the test files' part (`bundle::test_part`, as
   `assets-test/data/characters.ron` is merged; give the forge loader one);
   the game's real tiers and traits, and any recipe that isn't a beast's
   (those come with their beast, 1280), in the private `content/data/`
   through the `content-change` skill (a pull request there, the pin
   moved here).
10. The GDD's text on forging, `assets-private/gdd/parts/`
    (`04-units-classes-and-growth.md`, *Forging*, first; `grep -l orging`
    finds the others), where it would now be wrong (`content-change` skill).
11. Expected size: about 600 production lines (`forge.rs` about 250, like
    `shop.rs`'s 426 for less; the content loader about 170; items, campaign
    and traits about 180), plus tests and data: about 1,500 changed lines
    in all, before step 5's `WeaponAt<U>` and shop part (a few hundred
    changed lines more, fewer production lines than now) and the name
    (about 80 if Nick picks C). That is close to 2,000: count again in
    step 1, and if it passes, file the shop part as its own ticket first.
    Measure with `cargo xtask code-lines`; at 3× run `engine-friction` (ADR-0092).

## Acceptance criteria

- [ ] `forge::tests`: a recipe forges in its tier's chapter and is
      refused before it (`ForgeError::TierNotReached`), without the
      materials or the gold, or on another weapon; on every refusal the
      stock, gold and weapon are unchanged.
- [ ] One `WeaponAt<U>` names a weapon in a town's trade, Preparations
      and the forge; the Repair rows and the holder's name have one
      builder in `screens/shop.rs`; `TownTrader::rows` no longer clones
      the campaign; the town's and Preparations' shop tests and snapshots
      pass unchanged but for the renamed type.
- [ ] `Campaign::forge` forges a stock copy and a held weapon; the
      forged copy keeps its slot and its equip.
- [ ] `a_material_names_the_traits_it_forges`: each trait once for a
      material of two recipes, none for an unused one.
- [ ] A forged weapon's name is what Nick chose in every list, survives a
      save, and disenchanting moves or drops it as he said (tests).
- [ ] A plain strike with a weapon forged with an element reacts with the
      target's tile, and one with the plain base doesn't (`battle` test).
- [ ] Each trait in 1434's list has a test that shows its effect in a
      combat (`combat` or `battle` tests), and a forged weapon's
      forecast matches the strike it forecasts.
- [ ] No gold shop stocks a forged weapon; the trade shop stocks only
      slain beasts' parts, at their generic-material prices
      (`shop::tests`, `campaign` tests).
- [ ] A forged weapon keeps its name's item, its durability left and its
      repair price; repairing it costs gold only (tests).
- [ ] Disenchanting moves the traits onto a later base within its slots,
      returns the old weapon to its plain base, and is refused over the
      slots (tests).
- [ ] The content check reports each bad recipe, trait and tier above
      (one test each), and passes on the real content with
      `cargo shuyi check`.
- [ ] A save made before `slain_beasts` and `forged` loads, and a weapon
      never forged is saved as before (test).
- [ ] The PR's playtest job (`.github/workflows/playtest.yml`) reports
      every Act 1 battle's numbers unchanged from `main`'s (the bots'
      army never forges).
- [ ] The GDD's text on forging is updated (AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: recipes per chapter, forging,
  disenchanting and trading and every refusal, each trait's effect, the
  content checks.
- Property: the read-only check agrees with `Campaign::trade` for every
  line of every tab, over generated stocks, gold and shops.
- Property: forging, disenchanting and trading never change gold, stock
  or weapon on `Err`; a forged weapon is never over 0087's caps or its
  tier's slots (generated recipes against the checker).
- Snapshot / integration: a battle replay with a forged weapon gives the
  same hash twice (determinism); the bots' Act 1 numbers unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
