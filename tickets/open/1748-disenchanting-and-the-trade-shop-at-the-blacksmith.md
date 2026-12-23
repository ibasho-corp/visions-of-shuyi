---
id: "1748"
title: "Disenchanting and the trade shop at the blacksmith"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1099", "1275"]
nick_input: none
completed:
---

# 1748 — Disenchanting and the trade shop at the blacksmith

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)): 1275 asked for
three things at a town Blacksmith but had steps and checks for only one, the
Forge tab. This ticket is the other two. Both were decided by 0087:

- **Disenchanting** (`docs/design/weapons-and-items.md`, *Forging*): when a
  forged weapon is outgrown, its **traits** come off and go onto a new base
  weapon of a later tier. *The agent's starting rules* there: the old weapon
  goes back to its plain base and loses its number boosts, it costs gold,
  and the new base's trait slots limit how many traits it takes. The beast's
  **element** moves with the traits (1099).
- **The trade shop** (`docs/design/beasts.md`, *The trade shop*): it sells
  the parts of beasts already slain, never a living one's, for a **generic
  material** instead of gold. *Starting rule:* it is a tab of every town
  Blacksmith.

1099 builds the rules: `Campaign::disenchant`, `Campaign::trade_material`,
the slain beasts the campaign remembers, the prices. 1275 adds the Forge
tab. The type and function names of both are plans until they are built:
**read their code first**, and where it differs from this text, the code
wins.

The shared shop flow (1216, `crates/ui/src/screens/shop.rs`):

- `Tab` and `Tab::of(kind)`: which tabs a shop has.
- `ShopRow<T>`: one line (the trade, item, gold, `enabled`).
- `ShopLines::rows(tab)` gives a tab's lines and `Trader::make` does the
  trade. The town's are `TownTrader`'s in `crates/ui/src/screens/town.rs`,
  which dims a line whose trade would be refused (today by trying it on a
  copy of the campaign; 1099 replaces that with a read-only check, so use
  that one, and if it doesn't answer for `disenchant` and `trade_material`,
  extend it in `core` rather than copy the campaign).
- `ShopPicker` holds the cursor, the tabs and the questions; its `view`
  builds the `ShopScreenView` (`screens/battle/view/shop.rs`) that the PC
  skin (`screens/battle/glyph/shop.rs`) and the Playdate's
  (`screens/battle/playdate/shop.rs`) paint (ADR-0054).

1280 (the first beast) needs this ticket: its fight pays in the generic
material, which only the Trade tab spends.

## Nick input

None: 0087 decided both. What the screen adds beyond it (step 1) is the
agent's starting rule, named in the Completion notes. It is verified by
tests, snapshots and pictures in the PR.

## Scope

**In:**
- A `Disenchant` tab on a **town** Blacksmith: pick a forged weapon, then
  the base that takes its traits.
- A `Trade` tab there: the slain beasts' parts, priced in the generic
  material.
- Both on the PC skin and the Playdate's one-bit skin.

**Out (do not do):**
- The Forge tab, its question and its note line (1275).
- The rules, prices, data and checks (1099).
- The Blacksmith on a battle map and the shop in Preparations: their tabs
  stay as they are (0087: town Blacksmiths only).
- A name for the trade shop: `beasts.md` leaves it to the writer. The tab
  says `Trade`.
- New Actions or default keys.

**The other places that draw with the shop's painter:** the battle's shop
(`screens/battle/shop.rs`) and the Preparations shop
(`screens/preparations/shop.rs`) share the view and both skins. They must
look the same as before; their snapshots prove it. The title's cinematic
doesn't use the shop. The debug tools read it through `scene` (step 6).

## Implementation steps

1. Read *Forging*, *The trade shop*, 1099's and 1275's code and completion
   notes. Starting rules to use where those are silent: the Trade tab shows
   only once a beast is slain, the Disenchant tab always (empty, it says
   `battle.shop.empty`), and buying a part doesn't ask first, as Buy
   doesn't.
2. **Tabs.** `Tab::Disenchant` and `Tab::Trade`, with keys
   `battle.shop.disenchant` and `battle.shop.trade`, after 1275's Forge, in
   the town's own tab list and never in `Tab::of`.
3. **Disenchant.** The first list: every forged weapon in the stock, then
   those held, with the holder's name as Repair shows it, and its traits in
   the detail; names go through 1099's one function for a weapon's name.
   Confirm opens a second list: the party's weapons of a later tier (stock,
   then held), each with its trait slots (used / all) and the gold; one
   `Campaign::disenchant` refuses (another kind too, if 1099 refuses that) is
   dimmed. Cancel goes back to the first list on the same line; left and right
   do nothing in the second list. `ShopPicker` has no second list yet:
   suggested, an `onto: Option<usize>` (the forged line picked) that `rows`
   gets from the trader.
4. **The question.** Confirm on a base asks, cursor on No, since it can't be
   undone: which weapon goes back to its plain base, and which one gets the
   traits. Use 1275's question for forging with another text key. Yes calls
   `Trader::make` and returns to the first list, where the old weapon is
   gone; No and Cancel go back to the bases.
5. **Trade.** One line per part of a slain beast: its name, how many the
   party has, and the price as `have / need` of the generic material in the
   detail. The gold column stays empty. Confirm buys one through
   `Campaign::trade_material`; a line the party can't pay is dimmed, and
   Confirm there plays the denied sound.
6. **Scene.** The town shop's data in `crates/tools/src/game_tools/scene.rs`
   (`town`) names both tabs, the forged weapon picked and each part's price.
7. **Skins.** Both draw what the view says. On the Playdate the tabs don't
   fit as they are: four tabs take 38 of the row's 50 cells, and the town's
   name is cut at 20. Cut the name to the room the tabs leave.
8. **Text** in `assets/lang/en/ui.ron` and the `test` pack, American
   English; keys only through placeholders (the `keyboard-input` skill).
9. **Test data** on the debug menu's Test world map
   (`FlowScreen::test_world_map`, `crates/ui/src/flow.rs`): a forged weapon,
   a later base, one test beast slain and one not, and the generic material
   for one part but not for a rarer one.

Expected size: about 250 production lines (disenchanting 130, the trade
tab 60, the skins, scene and text 60), judged by `town.rs`'s 232 lines, and
about 900 changed lines with tests. Measure with `cargo xtask code-lines`;
at 3 times that, the `engine-friction` skill (ADR-0092).

## Acceptance criteria

- [ ] `town::tests`: a town Blacksmith shows Disenchant, and Trade once a
      beast is slain; an Armory, a Tailor and the battle's Blacksmith show
      neither.
- [ ] The Disenchant tab lists a forged weapon in the stock and one held
      (holder named), and no plain weapon. Each base shows its trait slots.
- [ ] Yes: the traits are on the later base, the old weapon is its plain
      base, the gold is taken, and the campaign the screen pops with has all
      three.
- [ ] No and Cancel, at the question and at the list of bases, leave the
      campaign equal to the one before.
- [ ] The Trade tab lists the slain test beast's parts and none of the
      other's. Buying one takes its price in the generic material, adds the
      part and leaves the gold as it was.
- [ ] A base without enough slots, a base with too little gold for it, and a
      part the party can't pay are dimmed; Confirm there changes nothing.
- [ ] The Playdate's row of four tabs and the town's name don't overlap (a
      test on the painted row).
- [ ] The other shops' snapshots are unchanged.
- [ ] `cargo shuyi frame-png` pictures of the bases' list, the question and
      the Trade tab, PC and `--playdate`, are in the private repository's
      `pictures/pr/1748/` and linked from the PR, never committed here
      (ADR-0146).
- [ ] The GDD already describes both (`assets-private/gdd/parts/`, part 04
      *Forging*, part 05 *One fight per beast, and the trade shop*): checked
      against what was built, and edited only where it is now wrong.
- [ ] `cargo shuyi check-keys` and `cargo shuyi check-text` pass.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the tabs per shop, both lists of Disenchant, the parts listed, what
  is dimmed, the campaign after Yes, No, Cancel and a purchase.
- Snapshot: the bases' list, the question and the Trade tab, on both skins.
- Integration: a Harness script from the Test world map: town, Blacksmith,
  disenchant, buy a part, leave; the map's campaign has the changes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick. What is left to judge by playing
goes under `### For the Act 1 playtest (1064)`.)*
