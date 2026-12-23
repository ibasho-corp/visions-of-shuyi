---
id: "1275"
title: "The forge at the blacksmith"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1099"]
nick_input: answer-first
completed:
---

# 1275 — The forge at the blacksmith

## Context

Part of the 2026-11-16 hook chain (legendary beasts, their parts, and
forging; Nick's search for the game's storefront hook). Back in town, the
blacksmith forges a beast's material into a weapon that *does* something
new, never stronger than the chapter allows. 1099 builds the rules
(`crates/core/src/forge.rs`: `ForgeTable`, `Recipe`, `Tier`,
`Campaign::forge` with `ForgeOrder`, `ForgeError`), on 1098's materials
(`ItemDef::Material`, in the party `Stock`). This ticket is the screen. **The rules come from 0087's
answers** in `docs/design/weapons-and-items.md` (*Forging*) and
`docs/design/beasts.md` (*The trade shop*); where they differ from the
sketch here, the decision wins. 0087 decided (2026-11-30): forging is
onto a **base weapon** the party owns, giving it **traits** (slots by the
base's tier: Iron and Steel 1, then 2, then 3) and **number boosts** up to
just under the next tier; you move up by **disenchanting** (the traits
onto a new base); and once a beast is slain, a **trade shop** sells its
parts for a generic material. All of it is at a **town** Blacksmith, never
in Preparations or on a battle map (*0087's starting rules*). **This ticket
is the Forge tab only**; 1748 adds disenchanting and the trade shop.

1099 keeps a forged weapon the same item, its base, with a `forged` part
(traits and boosts) on the copy. So a line shows one weapon's name with the
trait it gets and its numbers before and after; no weapon turns into
another. 1099's names are plans until it is built: read its code first, and
where it differs from this text the code wins.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
rewritten for the shared shop flow (1216, done) and the decided forging;
disenchanting and the trade shop moved to 1748.

What it builds on:

- **The shared shop flow** (`crates/ui/src/screens/shop.rs`, 1216): `Tab`
  and `Tab::of(kind)` (a Blacksmith has only `Tab::Repair`); `ShopRow<T>`,
  one line; `ShopLines::rows(tab)` and `Trader::make`; `ShopPicker`, which
  holds the cursor, the tabs and the questions. Its `special` field is an
  `Ask<bool>` before a special weapon is sold (`choose`, `step_special`,
  `special_view`): the model for the forge's question.
- **The town's side** (`crates/ui/src/screens/town.rs`): `TownTrader` has the
  town's rows and makes the trades on the campaign. `repairs` (the stock's
  weapons, then each held weapon, `holder` naming whose) is the model for
  the forge's list.
- **The look**: `ShopScreenView` (`screens/battle/view/shop.rs`), painted by
  the PC skin (`screens/battle/glyph/shop.rs`) and the Playdate's
  (`screens/battle/playdate/shop.rs`) through `SKINS` (ADR-0054). The
  battle's shop and Preparations' use the same view and skins.
- **The tools' scene** (1202): `town` in
  `crates/tools/src/game_tools/scene.rs` names the tab and lists the rows.
- **Opening a town** (`crates/ui/src/screens/world_map.rs`,
  `open_town`/`on_town`): one shop opens at once, several are listed by
  `kind_key`.
- **The test world map** (debug menu "Test world map",
  `FlowScreen::test_world_map` in `crates/ui/src/flow.rs`;
  `assets-test/worldmaps/test_world.ron`, whose capital has a
  Blacksmith; its chapters `test_wm1`–`3` are number 4).
- **Text** in `assets/lang/en/ui.ron` (`battle.shop.*`); key names only
  through placeholders (`{Confirm}`, …), never a hard-coded key
  (`keyboard-input` skill).

## Nick input

**Answer first:** ticket 0087 (decided, above) and 1434 (the trait
list, for the trait text). Never a check after merge: it is verified
by tests, snapshots and `cargo shuyi frame-png` pictures. The
agent's starting rules below and how forging feels go in the Completion
notes for the next playtest's checklist (1064's, or the chain's).

## Scope

**In:**
- A `Forge` tab on a **town** Blacksmith, after `Repair`: each weapon the
  party has that a reached recipe forges, one line per (weapon, recipe).
  The battle's Blacksmith keeps `[Repair]`.
- Each line: the weapon, the trait it gets and its numbers before → after
  (e.g. `Mt 5 → 7`), the materials it takes (have / need), the gold, and the
  trait's text; dimmed when the materials or the gold are short, or the
  base's trait slots are full (as an unaffordable Buy line is).
- A yes/no question before forging (it can't be undone), cursor on No, as
  the special-weapon sale asks.
- The PC skin and the Playdate one-bit skin.

**Out (do not do):**
- Disenchanting and the trade shop (1748).
- The rules, the data and the checks (1099). The grinder bot (1276).
- Forging at an on-map Blacksmith in battle or in Preparations (0087:
  town Blacksmiths only).
- Showing recipes not reached yet, or a weapon tree view (0087 didn't
  ask for them).
- New Actions or default keys.

## Implementation steps

1. Read *Forging* in `weapons-and-items.md` and 1099's code and completion
   notes. Anything about the screen they don't decide is *the agent's
   starting rule*, named in the Completion notes.
2. **The tab.** `Tab::Forge` in `screens/shop.rs`, with its key
   `battle.shop.forge`. `ShopPicker::new` takes its tabs from `Tab::of`:
   let the town hand it its own list, `[Repair, Forge]` for a Blacksmith and
   `Tab::of(kind)` for the others. `Tab::of` stays as it is, so the battle's
   Blacksmith doesn't change.
3. **The rows**, in `TownTrader::rows`. `TownTrader` needs the forge table
   and the chapter's number, from
   `ctx.game.content.chapters.get(&campaign.chapter)` (`ChapterDef::number`;
   no number, no forge lines). For each stock weapon copy, then each held
   one, a line for every recipe of `forge.recipes_for(weapon, chapter)`.
   Whether a line can be chosen comes from 1099's read-only check, not from
   a copy of the campaign. *Suggested* trade type, to settle once 1099 is
   built: the town's `Trade` becomes an enum of its own with `TownTrade` and
   `ForgeOrder` in it, unless 1099 put the forge in `TownTrade`. Then
   `TownTrader::make` calls `Campaign::trade` or `Campaign::forge`, and
   `holder` names whose weapon it is.
4. **The line**: name `Iron Spear`; gold the forge's price; detail the trait
   and the numbers that change (`Frostbite  Mt 5 → 7`), the materials
   (`Rime Shard 2/2`) and the holder. The focused line's trait text
   (`Frostbite: a hit leaves frost on the target's tile`) goes in a new
   `ShopScreenView::note: Option<String>`, `None` on every other tab. Paint
   the note in `glyph/shop.rs` under the list and in `playdate/shop.rs`
   wrapped by the engine's rule (1077). Check on both that the longest line
   fits; if it doesn't, the materials move to the note. Every other shop's
   view sets `None`, so their snapshots don't change. Add the tab, the trait
   and the materials to the town's scene data in `scene.rs`.
5. **The question.** Generalize the picker's `special`: a question on a
   line, with its text key, opened by `choose` for a special weapon's sale
   and for every Forge line. Its text is `battle.shop.forge_ask` ("Forge
   {trait} onto {item}? It can't be undone."). Yes calls `Trader::make`,
   with the picker's own sounds; No and Cancel go back to the list. The list
   then rebuilds: the same weapon, now forged. The help line while asking
   stays `battle.shop.help_special`. The special weapon's sale works as
   before.
6. Text keys in `assets/lang/en/ui.ron`, American English; key names as
   placeholders; the `test` language pack gets them too.
7. Test data: give the test world map's campaign
   (`FlowScreen::test_world_map`) the test materials and a test weapon of
   1099's test recipes: one recipe forgeable (its tier reached by
   chapter 4), one short of a material, and none of a tier past chapter 4.
8. Expected size: about 200 production lines (the forge list about 80,
   like `repairs`; the tab list, the question and the forge call about 50;
   the view field, two skins and the scene about 70). Measure with `cargo xtask code-lines`
   (ADR-0092). It adds no rule, so the GDD's text (part 04, *Forging*)
   should still be right: check it.

## Acceptance criteria

- [ ] `town::tests`: a town Blacksmith shows `Repair` and `Forge`; an
      Armory, a Tailor and the battle's Blacksmith don't show `Forge`.
- [ ] The Forge tab lists a stock weapon and a held weapon (holder
      named) for each reached recipe, and nothing for a recipe whose tier
      the chapter hasn't reached.
- [ ] A line short of a material or of gold is dimmed and Confirm does
      nothing.
- [ ] A line shows the weapon's own name, its trait, and its numbers before
      and after.
- [ ] Confirm, Yes: the same weapon now has the trait and the new numbers,
      the materials and gold are taken, and the campaign the screen pops with has them;
      Confirm, No (or Cancel) changes nothing.
- [ ] Snapshots of the Forge tab and of its question (PC); the other
      shops' snapshots are unchanged, and so is a special weapon's sale.
- [ ] `cargo shuyi frame-png` pictures of the Forge tab, PC and
      `--playdate`, in the private repository's `pictures/pr/1275/` and
      linked from the PR, none committed here (ADR-0146), from the debug menu's Test world map (as 1007's
      pictures: `--keys "F2"` then the menu's keys to the town).
- [ ] `cargo shuyi check-keys` and `cargo shuyi check-text` pass.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the tabs per shop, the forge lines per chapter, enabling, the
  question, the campaign after forging.
- Snapshot / integration: the Forge tab and its question; a Harness
  script from the test world map: town → Blacksmith → Forge → Yes →
  leave → the stock and gold changed on the map's campaign.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
