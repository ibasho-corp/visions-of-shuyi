---
id: "1634"
title: "The bots know their item limit, weigh Evacuate, and shop at the right chapter"
type: bug
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1634 — The bots know their item limit, weigh Evacuate, and shop at the right chapter

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Faults in
`crates/bots` make Act 1's battles look harder or easier than they are, so
tuning by today's numbers would fix the wrong thing. This lands before
0538, 0876 and 0867 tune anything.

1. **A persona doesn't know its own item limit.** Success means at most 3
   items for Normal and 1 for Hardcore (`targets.ron`, `success`), but the
   bot only pays a flat `items` cost (−50, −300; `personas.ron`). To Normal
   a Potion heals 20 HP × 5 points = 100, so it always pays. In CI run
   50604723422 (seeds 1–100), tries won with nobody dead against tries that
   succeeded; the gap is the item limit alone:

   | Battle | Bot | Deathless wins | Succeeded |
   | --- | --- | --- | --- |
   | side_company_ledger | Normal | 56 | 11 |
   | ch02 | Normal | 51 | 45 |
   | ch01 | Hardcore | 64 | 41 |
   | ch03 | Hardcore | 71 | 65 |
   | ch04 | Hardcore | 61 | 51 |
   | ch05 | Hardcore | 50 | 33 |
   | side_company_ledger | Hardcore | 67 | 55 |

   The deathless column is an upper bound for the fix: refusing a Potion
   may lose some of those wins.
2. **Evacuate is cut before it is weighed.** `PersonaHooks::classify`
   (`persona.rs`) lists `Seize` and `Escape` as `Kind::Extra` (0849, 0517),
   but `Evacuate` falls to `Kind::Other`, last, where the cap of 10 or 12
   candidates cuts it. It is weighed only when it is the enemy AI's own
   pick, which is an attack whenever any unit has one. Standing houses are
   goals, so a unit's advance is a `Wait` on the house's tile, which saves
   nothing. How many houses this costs is unknown: not measured.
3. **An unbuilt chapter shops at Chapter 1.** `shop_chapter` (`army.rs`)
   uses 1 for a chapter with no file. `side_letters_home` says
   `bots_army: (chapter: "ch06", …)` and the chapters stop at `ch05`;
   Chapter 1's shop sells nothing, so CI's report says `pack empty`.
4. **The reference army swaps good weapons for worse.** `gear` replaces a
   unit's weapons with the shop's best, even when its own are better: at
   Chapter 4 the shop sells iron, and two units lose the steel they start
   with. This is the rule `docs/playtesting.md` documents (*The reference
   army*, Gear); this ticket changes it on purpose, since no player would
   make that trade.
5. **The win recorder counts green allies as enemies.** `worth`
   (`record.rs`) takes `200 + hp * 3` off for every unit that isn't the
   player's, so it prefers a dead green ally. No Act 1 battle has a green
   unit yet, so no recording changes.

## Nick input

None. These are faults of the tool: no battle, band or success rule
changes.

## Scope

**In:** the five fixes, a test for each, the docs below, and one run of the
affected battles with the numbers recorded.

**Out (do not do):**
- `targets.ron`, and any battle's numbers (0538, 0876, 0867).
- The existing weights and settings of `personas.ron`: they are fixed. The
  new weight teaches every persona its success rule, as `houses` did
  (0313); it is never adjusted to bring a battle into its band.
- Tile casts and kegs (1638, which waits for this ticket) and the bots'
  speed (1624, either order).
- The slots of the side quests, and leaving later recruits out of the
  reference army (1633). Either order.

## Implementation steps

1. **Item limit.**
   - `Targets::item_allowance(&self, entrant: &str) -> Option<i64>`
     (`playtest.rs`): the `max` of the `items` condition in `success`.
     Casual has none.
   - Give `BattleEntrant` a builder, `with_item_allowance`, and pass the
     allowance on to `PersonaBot` in `bots()`. Call it in both places that
     build persona entrants: `play` (`crates/tools/src/playtest.rs`) and
     `tuned_plan` (`crates/tools/src/game_tools/balance.rs`).
   - `PersonaBot::choose` counts the `UnitAction::UseItem` commands it
     returns. Don't use the pack's length: the pack can gain items in a
     battle (`BattlePack::gain`). Share the count with the scoring closure
     (an `Rc<Cell<i64>>`, as the memo is shared).
   - A feature `items_over` in `FEATURES` and `Tally` (17 becomes 18; the
     number is in several types): `max(0, used + tally.items − allowance)
     − max(0, used − allowance)`, and 0 with no allowance.
   - Its weight: −15000 for Normal and Hardcore (what `unit_fell` costs
     them, since either one loses the try), 0 for Casual. Say why in
     `personas.ron`'s comments.
2. **Evacuate.** Classify it as `Kind::Extra` group 1, before the `foes`
   test, so it stays listed with no enemy left. `once` holds a unit, a
   target unit and a number, so number the house's tile with a new `Way`
   variant: each ready unit then has each house it can reach, once. If
   these fill the list with several units near several houses, keep only
   each unit's nearest house.
   `each_command_is_what_the_order_makes_of_it` asserts the old class:
   change it on purpose. `the_order_is_the_recorded_one` has no houses and
   must pass unchanged. Update item 4 of `order`'s doc comment.
3. **Shop chapter.** For a chapter missing from `content.chapters`, use the
   number of the last of `story_chapters`. A chapter with a file but
   outside the story keeps its own number, as the tests expect. In `army`
   (`crates/tools/src/playtest.rs`; export what it needs from `trpg_bots`) add the warning to the report's line,
   for example `reference army lv 12 by ch06 (not built: shops as in
   ch05)`. A loader error would refuse a file that is right.
4. **Gear.** For each weapon kind the class fights with, keep the better of
   the unit's own usable weapon and the shop's, by the same (rank, might,
   price); the same for armor, by price.
5. **Recorder.** In `worth`, take the `200 + hp * 3` off only for units
   where `is_hostile_to(Faction::Player)`; for an `Ally` take its missing
   HP off once; ignore `Neutral`.
6. **Docs.** `docs/playtesting.md` (*How the personas think*: the candidate
   list and the weights table; *The reference army*: Gear, and an unbuilt
   chapter), and a clause in ADR-0095's Status for `items_over` and
   Evacuate's place in the order.
7. **Measure once, at the end.** The PR's CI plays every battle on seeds
   1–100. Run seeds 101–200 (`--seed 101`) for `ch01` to `ch05`,
   `side_company_ledger`, `side_letters_home`, `millhaven_road` and
   `smugglers_cove`. Put a before and after table in the PR and in
   `docs/playtesting.md`, bands missed included. Change no battle, whatever
   it says: 0538, 0876 and 0867 start from this table.

## Acceptance criteria

- [ ] With 3 items used, Normal leaves the last Potion alone for a wounded
      unit that isn't at risk; with 2 used it may drink it.
- [ ] With another unit able to attack, an evacuation is among the first
      `candidates` commands, and a persona beside a standing house saves it
      instead of waiting on it.
- [ ] `side_letters_home`'s report shows 4 items in the pack and names the
      chapter it shops as.
- [ ] A unit with a steel weapon keeps it where the shop sells only iron.
- [ ] Of two states alike but for a green ally, the one where it lives is
      worth more to the recorder.
- [ ] The table of step 7 is in `docs/playtesting.md`; `targets.ron` and
      every battle file are unchanged.
- [ ] No game system changes, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one for each criterion above, in `persona/tests.rs`, `army.rs` and
  `record/tests.rs`; `item_allowance` read from the real `targets.ron`; the
  new weight in `the_personas_keep_every_setting_and_weight`.
- The bots' runs of step 7, reported in the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
