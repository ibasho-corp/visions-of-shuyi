---
id: "0606"
title: Promote and reclass from the between-battle menu
type: feature
milestone: M5 Progression
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0603", "0801", "0408"]
blocks: ["1064"]
nick_input: answer-first
completed:
---

# 0606 — Promote and reclass from the between-battle menu

## Context

Ticket 0603 built the promotion and reclass rules
(`trpg_core::progression::class_change`: `promote`, `reclass`,
`promotion_targets`, `reclass_targets`) and the class-choice screen
(`crates/ui/src/screens/class_change.rs`, `ClassChangeScreen`). Nick decided
there that **no seal works in a battle**: a unit promotes or changes class
**between battles** only (`docs/design/progression.md`, *Promotion* and
*Reclass*; seals live in the party's stock).

The screen is only reachable from the debug menu
(`ClassChangeScreen::demo`, a test knight with one of every seal), and it
works on its own copy of a unit and a stock: nothing it changes is kept.
This ticket puts it in the real game, opened from a between-battle menu.
The game flow (`FlowScreen`, `crates/ui/src/flow.rs`) owns the campaign
(`trpg_core::Campaign`), and there are two such places today:

- **Camp** (`CampScreen`, `crates/ui/src/screens/camp.rs`) works on its own
  copy of the campaign and pops with it; the flow takes it back
  (`Stage::Camp`). The flow opens camp only when `CampScreen::has_anything`
  finds a support talk or a camp event. Act 1 lists neither (`supports.ron`
  has no pair, `camp.ron` no event), so **camp never opens in Act 1**, and
  an entry added there would never be seen.
- **Preparations** (`PreparationsScreen`) works on a
  `trpg_core::Preparations` value (`setup`, `bench`, `shop`) copied from the
  campaign, not on the campaign. `Fight!` pops with it: the flow writes the
  benched units back at once (`prepared`), and the deployed units and the
  stock come back when the battle is won (`Campaign::apply_result`).

2026-11-17 friction sweep
([`docs/research/friction-2026-11-17.md`](../../docs/research/friction-2026-11-17.md),
bucket B1): promotion is built but can't be reached even after this
ticket. The private `items.ron` defines three seals (`tier_2_seal`,
`tier_3_seal`, `reclass_seal`), and no shop, battle, world-map node or
chapter in Act 1 gives one (`seal` appears in no battle, skirmish,
chapter or world-map file; `basic_shop.ron` names it only in a
comment). So 0184 asks Nick first whether Act 1 promotes at all, and if
so where seals come from. Until that answer, nothing is decided here.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the facts below,
questions 2 to 5, the detail panel, the rule that no seal is placed before
its art, the personal weapon bug (step 6), and how camp and Preparations
hold the army today (step 2).

**Facts for 0184's promotion question** (show them, with no
recommendation: 0184 gives none in that bundle):

- A promotion is worth about 6 to 9 levels at once: 17 to 24 stat points
  in one go (tier 1 to 2, `classes.ron`).
- Only the mage and the lead get near mastery by Chapter 5. It takes 90
  class points; the bots' recorded wins before Chapter 5 give them about
  51 and 40, the guard captain 33 and the others 18 to 24. That is a lower
  bound: counterattacks and kills aren't counted.
- No promoted class has a combat picture yet, so each promotion a player
  can reach needs art (below).

**What a promoted unit looks like today.** Of the 16 tier-2 classes none
has a combat picture (`assets-private/game/battlers/`) and 3 have a map
sprite (`outrider`, `iron_rider`, `lancer`, in
`game/tilesets/tiny_tales.ron`). Both looks try the character's own
picture, then the class's, then a fallback. So five companions and the
female lead keep exactly their old picture in a fight, while the male lead
and the Cleric drop to the placeholder figure
(`assets/battlers/default.png`); on the map, a class with no sprite
becomes the generic adventurer unless the character has its own. 0878
leaves promoted classes out.

**The moment itself** is a still portrait, `PROMOTED!` and the stat rows,
in silence (`Page::Promotion(_) => {}` in
`crates/ui/src/screens/battle/progress/sounds.rs`): less than an ordinary
level up, which has a fanfare, rays of light and a pluck per stat.

**The choice screen says little.** `column_view` in `class_change.rs`
shows each class's name, tier, movement, tags, weapons, the active skill's
*name* and the stats before and after; not what the active does, the
mastery passives, the class's spells, or that gear will go to the stock.

**Two effects of today's rules** (`class_change.rs`): `promote` pays its
full bonus every time, so a unit that reclasses back and promotes again is
paid again; and a Reclass Seal straight into a new tier-2 class pays
nothing (`progression.md`: "gives no promotion bonus"), where the ordinary
seal pays 17 to 24 points.

**Reclassing also makes a bug reachable.** `unusable()` in
`crates/core/src/prep.rs` checks a weapon's kind and rank but not its
personal wielder (`SpecialWeapon::wielder`), which `Unit::can_wield`
(`crates/core/src/item.rs`) does. So Preparations shows a personal weapon
as usable to another unit of the right class, puts it in the slot and
sends the old weapon to the stock; `refit` then finds nothing the unit can
wield, and it starts the battle unarmed with no warning. No unit of
today's roster but the owner uses the kind of the one personal weapon
(`tors_bow`); after a reclass another can.

## Nick input

**Answer first** (the `ask-nick` skill, before writing code). Read 0184's
answer on whether Act 1 promotes first. **Questions 2 to 5 are asked only
if it does.** Ask 1 to 3 in one sitting, 4 and 5 in a second with the
mockups. Each also takes "or describe your own".

**1. Where does the player promote and reclass?** Offer real
examples, e.g. a `Promote` / `Class change` entry on each unit in the
Preparations screen's unit list (FE GBA's preparations "Items → use"),
a camp activity (Three Houses' class change in the menu between battles),
or both. Tell him that the game skips camp today when it has nothing to
list, and that Act 1 lists nothing: if he picks camp, it opens when a unit
can promote or change class. Chapter 1 has no Preparations screen (`chapter-1.md`), so also ask
whether Chapter 1's "between battles" (after the victory scenes, before the
next chapter) needs the entry, or whether nobody can promote that early
anyway (no unit masters a class in Chapter 1, `progression.md`).

**2. Do slower units get class points faster?** Today: 2 for a combat, +2
for a kill, 2 for a heal, tile cast or active skill.
- A. As now. Those who fight most promote first. Free. Downside: the
  healer and the archer may not promote in Act 1 at all.
- B. More for heals, support skills and fights without a kill. Downside: a
  safe heal every turn becomes a way to farm. Small, plus a bots' run.
- C. A few points for everyone deployed in a won battle. Downside: standing
  at the back pays. Small, plus a bots' run.

**3. Does a promotion's bonus pay once, or every time?**
- A. Once per class per unit, the first time it enters that class,
  whichever seal takes it there; so a Reclass Seal into a new tier-2 class
  pays too. Closes the loop, and no seal is a trap. Downside: it changes
  the written "a reclass gives no promotion bonus"; say so. Medium (a mark
  in the class record, which is saved). *Recommended.*
- B. Every time, as now. Repeating a promotion is slow and costs two rare
  seals. Downside: the best use of seals is to loop one unit. Free; the
  screen then warns when a class gives no bonus.

As decided, stats still carry over and a reclass never lowers them.

**4. How does a promoted unit look?** (Mockups from packs we own, on two
companions.)
- A. One picture and map sprite per tier-2 class, shared by everyone in it,
  the portrait unchanged, as in the GBA Fire Emblems. Downside: a named
  character loses their own picture.
- B. A promoted picture for each companion, chosen so that hair and colors
  still match. The strongest moment. Downside: the most art to find; only
  the promotions Act 1 can reach need it. *Recommended.*
- C. The same picture, recolored. Cheapest. Downside: the weakest moment.

Ask with it whether the `PROMOTED!` page shows the old and the new picture
side by side.

**5. How does the promotion look and sound?** (A short moving mockup each.)
- A. On the combat stage, light swallows the old class picture and the new
  one steps out, then the stats, as in the GBA Fire Emblems. About 300
  lines; needs both pictures. *Recommended*, with D's sound.
- B. The picture turns into a white silhouette, then the new one is
  revealed, as in Pokémon's evolutions. About the same cost; a longer wait.
- C. The map sprite changes in the level up's rays, then the page. About
  100 lines, no combat picture needed. Downside: small.
- D. The page as now, with a longer fanfare than a level up's and a pluck
  per stat. About 30 lines and a listening page.

A class with no picture falls back to the map sprite (C). Ask also whether
the page names the new active skill with its effect (*recommended: yes*).

If he has said that Act 1 doesn't promote, say so in the Completion notes,
take 0606 off 1067's `blocked_by`, do step 6 (it needs no answer) and the
`PROMOTES_AT` check of the Scope, and stop: the other criteria are then "not
needed". If 0184 hasn't asked yet, ask its question 3 first, with
the facts above. If he said it does and named where seals come from, that
placement needs its own content ticket (`write-ticket`), which 1064
waits on; this ticket still only wires the screen and its detail panel.

No check after merge (Nick, 2026-10-21: he checks only design and the
full Act 1 playtest, 1064). Verification is by tests and `cargo shuyi
frame-png` pictures in the PR; what is left to judge by playing goes
on 1064's checklist. The PR's integration test promotes and reclasses a unit
and checks the change is still there in the next battle.

## Scope

**In:**
- The menu entry Nick chooses, shown per unit, enabled when the change is
  possible.
- `ClassChangeScreen` changes the unit and the stock of the place it was
  opened from, and the change is kept.
- **One detail panel** for the focused class (not more rows in every
  column: four crowded columns are worse than today): the active's one-line
  effect and cost (the texts unit info uses), the mastery passives with
  their effect (one the unit has is dimmed and says `known`), the class's
  spells with their class level, a before-and-after preview (the stat rows
  there today may move here), and a warning line when worn weapons or armor
  will go to the stock or when the class gives no bonus. Show Nick its
  frames with question 4. Growth arrows and "leads to" are optional extras
  to offer in those frames. 1067 waits for this ticket, so its one-bit
  version is made once.
- **The rule that no seal is placed in the game until the units it can
  promote have art**, written in `progression.md` (*Where the tier seals and
  Reclass Seals come from*) and in every content ticket that places a seal.
- **Follow-up tickets** (`write-ticket`), filed with Nick's answers: the
  class points (2) and the once-only bonus (3) if he changes them; the
  lookup of a battler and a map sprite by *character in a class* (for example
  `heretic` in `sorcerer`), tried before the character's own (4, about 60
  lines); the art itself, beside 0878, for every promotion Act 1 can reach
  (4); the look and sound of the moment (5). Each that a seal in Act 1
  needs goes in the seal ticket's `blocked_by`.
- A line in 0852 (it has one: correct it if needed), 0853 and 0854 saying
  which army they assume: promoted or not. If Act 1 doesn't promote, also
  check that `PROMOTES_AT` (`crates/bots/src/army.rs`) never promotes an
  Act 1 reference army; it also sets skirmish enemies' tiers through `tier_at`, which must not
  change.
- GDD Part 4 (promotion), through the `content-change` skill, if an answer
  changes what it says.
- Preparations refuses a personal weapon to a unit that isn't its wielder,
  and says why.

**Out (do not do):**
- Any way to use a seal during a battle (Nick: "cannot be used in battle").
- Where seals come from (shop lists, chests, story rewards): chapter and
  shop data.
- Changing the rules in `class_change.rs` (question 3's follow-up), or the
  screen's columns beyond what the panel needs.
- Building the promotion's look and sound, or importing art (the follow-ups).
- The class level in unit info (1701) and how skills are worded (1728).

## Implementation steps

1. Run the `ask-nick` questions above and record the answers in
   `docs/design/progression.md` (replace the *Which between-battle menu…*
   line under *Open sub-questions*); the look in `look-and-feel.md`, the
   sound in `audio.md`. File the follow-up tickets.
2. Give `ClassChangeScreen` its result a way back to the caller. Today
   `ClassChangeScreen::new(ctx, kind, unit, stock)` takes copies and
   `unit()` / `stock()` read them, but a popped screen is dropped: make it
   pop with the changed unit and stock (`Transition::pop_with`), and with nothing when
   cancelled. Keep `new` for tests and the debug tool. The place that opened
   it writes them back:
   - **Camp:** into `CampScreen`'s own campaign copy (the roster unit and
     `stock`), which the flow already takes back. Also make
     `CampScreen::has_anything` true when some unit can promote or change
     class now (step 3's rule), or the entry is never reached.
   - **Preparations:** the stock into `prep.setup.stock`, and the unit into
     `prep.setup.units` when it is deployed or `prep.bench` when it is
     benched (`PrepUnit` says which). Leaving Preparations without fighting
     drops the change, seal included, as it drops today's trades.
3. Add the entry in the chosen menu, per unit. The two rules are one
   function in `core`, which `has_anything` calls too:
   - `Promote`: enabled when `promotion_targets` is not empty, the unit has
     mastered its class (`has_mastered`) and the stock holds the seal of
     that tier (`Stock::seal(SealKind::Tier(n), items)`). Otherwise dimmed.
   - `Class change`: enabled when the stock holds a Reclass Seal and
     `reclass_targets` is not empty.
   Choosing one pushes the screen; after it pops, the menu shows the unit's
   new class.
4. Keys and help text through `Action`s and the keymap (`keyboard-input`
   skill).
5. The detail panel: view data in `ClassChangeScreen`'s view (ADR-0054),
   painted by the glyph and the picture look. What goes to the stock is the
   difference between the unit and `option.after`.
6. The personal weapon (failing test first):
   - Add `Unusable::Personal` (no payload, so the enum stays `Copy`) and
     return it from `unusable()` when the weapon's wielder isn't this
     unit's `character`. Keep kind and rank first, so their reasons still
     show. `gear_from_stock` and `gear_from_unit` both go through
     `unusable()`, so they need no change of their own.
   - `reason_text` (`crates/ui/src/screens/preparations.rs`) gets the new
     arm and a key, `prep.reason.personal`, in `assets/lang/en/ui.ron`
     and every other language pack that has `prep.reason.rank`. A short
     text like its neighbors ("needs rank D").
   - Update the module doc's *Usable only* rule.
7. Leave the debug menu's two class change tools as they are.

**Expected size:** about 380 production lines (menu and campaign 150, panel
200, the personal weapon 30) and 350 of tests.

## Acceptance criteria

- [ ] Nick's answers are recorded in the design docs, and the follow-up
      tickets are filed.
- [ ] A test: the detail panel shows the focused class's active with its
      effect and cost, a passive the unit has as `known`, its spells, and
      the warning when worn armor goes to the stock.
- [ ] `progression.md` says that no seal is placed before its art, and 0852,
      0853 and 0854 say which army they assume.
- [ ] Harness: from the menu, promote a unit that has mastered its class with a tier seal in stock → the roster unit's class and stats changed, the seal is gone from the campaign's stock, and the next battle starts with the promoted unit.
- [ ] Harness: with no support pair and no camp event, and one seal in stock
      that a unit can use, the place Nick chose opens and shows the entry. If
      it is camp: with no seal, camp is still skipped.
- [ ] Harness, if Preparations is chosen: a deployed unit promoted there is
      still promoted in the campaign after the battle is won, with the seal
      gone; so is a benched one; and `Retry` keeps it.
- [ ] Harness: reclass a unit → class changed, stats the same, one Reclass Seal used.
- [ ] `Promote` is dimmed without a seal or without mastery; `Class change` without a Reclass Seal.
- [ ] Cancelling the screen leaves the campaign unchanged.
- [ ] In Preparations, a unit that isn't a personal weapon's wielder sees
      it dimmed with its reason and can't take it, from the stock or from
      another unit; the wielder can.
- [ ] GDD Part 4 is updated (`assets-private/gdd/`, AGENTS.md rule 11), or
      the notes say why its text is still right.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the entries' enabled rules.
- Unit (`crates/core/src/prep/tests.rs`): a non-owner is refused a
  personal weapon with `Unusable::Personal`, from the stock and from a
  unit; the owner is accepted; in a trade, the personal weapon its owner
  gives up goes to the stock, not to the other unit.
- Property: any weapon `unusable()` accepts for a unit, `can_wield`
  accepts too.
- Snapshot / integration: Harness tests above; a snapshot of the menu with the entries, and
  of the choice screen with its panel for a promotion and a reclass.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
