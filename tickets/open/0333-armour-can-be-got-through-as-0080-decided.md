---
id: "0333"
title: "Armour can be got through, as 0080 decided"
type: feature
milestone: M2 Core rules
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["0534"]
blocks: ["1064"]
nick_input: none
completed:
---

# 0333 — Armour can be got through, as 0080 decided

## Context

Nick played the Act 1 build (Chapters 1 to 4) on 2026-11-08:

> "Aske the archer is too weak to even get XP so she snowballs inversely
> and becomes useless almost immediately. Her STR + wep are not enough to
> go thru the heavily armored units. Some things that might make this
> better are more thorough bots automated balancing (i.e. tweaking not
> just the enemy but also the player classes and units and levelups) OR
> introducing piercing mechanic with a guaranteed min hit i.e. 2 or 3 min
> hit for piercing damage"

> "Mages (i.e. Rue) are too necessary ... armored knights are literally
> impossible to kill without mages so she gets too much combat and thus
> snowballs"

**0080 decided it (2026-11-22):** Nick picked "Piercing: min hit", then
**"bow min 2 spear min 3"**. Every bow hit deals at least 2 damage, every
spear hit at least 3, for both sides, like the axe's 5. The rule set and
its edge cases are in `docs/design/weapons-and-items.md`, *Piercing*
(with the Chapters 2–4 table) and Example W5, and in
`docs/design/stats-and-combat.md`, *Attack and damage*. Nick's other
answer (the bots only *report* player-side changes) is ticket **0533**,
not this one.

**The numbers today.** Damage (`crates/core/src/combat.rs`, rules in the
module doc, `forecast`, `side`):
`power = Str (or Mag) + might × eff_mult`;
`mitigation = max(0, Def (or Res) − pierce) + terrain Def`;
`damage = max(0, power − mitigation)`, halved for a Resist affinity, then
an axe's minimum (`WeaponTrait::AxeMinDamage(5)`, the `kinds:` list of
`items.ron`, `assets/data/items.ron` and the private content's). There
is no other minimum. Each kind has exactly one trait there today (bow
`Effective(Flying, 3)`, spear `Effective(Mounted, 2)`), so a bow and a
spear need their minimum **beside** their trait. `CombatMods::pierce`
(Piercing Lance, pierce 5) is a different thing: it ignores Def. Don't
name the new field `pierce`.

The army the bots brought on 2026-11-22 (`trpg_bots::arrival`, Classic;
before 0528 and 0610, so print these numbers again first), against the
guards (the only Armored enemies in Chapters 2–4, `hound_guard` /
`warden_guard`, Chain Mail +4 Def): Chapter 2's Lv 5 (23 HP, Def 15),
Chapter 3's Lv 6 (24 HP, Def 15, 18 on the gate at 15,8), Chapter 4's
Lv 9 (26 HP, Def 17, 20 on the gate at 13,12). Aske (Lv 3, Str 6, Iron
Bow, power 12) does 0 to all of them today and 2 ×2 under the rule;
Hollis's Iron Spear 1 → 3; Tamsin's Iron Spear 1 → 3 ×2.

**Every recorded battle is touched**, not only Chapters 1 to 4: there are 11
recorded wins in `crates/ui/tests/it/fixtures/` (Chapters 1 to 5, four fixed
skirmishes, two side quests), and the bots keep their own lines in
`crates/bots/wins/` (ADR-0130). **Prefer 0535 first**: it makes recording the
11 again one command. It isn't needed.

Amended 2026-12-22 (full audit): both traits of a bow or a spear don't
fit on one row of the unit info screen, so *On screen* and its acceptance
say how they are laid out; and the re-balance covers every battle with a
recording or a band. Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None: he answered in 0080. Verified by property and unit tests,
`cargo shuyi frame-png` pictures of the forecast in the PR, and the bots;
what is left to judge by playing goes on the Act 1 playtest's checklist
(1064).

## Scope

**In:**

- **The minimum for bows (2) and spears (3)**, in the axe minimum's place
  in `side`: after mitigation (terrain included), before the sword
  follow-up and crit. The numbers are data, not code (ADR-0004): a field
  on the kind's entry in `items.ron` (e.g. `(kind: Bow, trait:
  Effective(Flying, 3), min_damage: Some(2))`, the session's choice of
  shape), read by `trpg_content::item`, carried into the weapon of
  `CombatantInput` (`WeaponStats`). The axe keeps `AxeMinDamage(5)`, or
  moves to the same field if that is simpler: the session decides,
  without changing what an axe does. When an art raises an axe's minimum
  (Crushing Swing, 8; Felling Blow), the largest minimum applies.
- **The rule's edges** as the design doc says: both sides (enemy archers,
  guards and riders pierce too); every bow and spear, the special ones
  too (Tor's Bow, the Fordwarden's Spear); arts and actives made with
  one (Piercing Lance ignores 5 Def first, then the minimum holds); a
  broken bow or spear keeps its minimum; a miss deals 0; magic, swords
  and gauntlets have none.
- **EXP needs no change**: a combat that deals the minimum is a damaging
  combat already (`progression.rs`, `exp_for_combat`). One test shows
  Aske's 22.
- **On screen** (the design doc's *agent's starting rules*): the forecast
  shows the number only, no mark, as for the axe's minimum. The unit
  info screen's trait text (`trait_text`,
  `crates/ui/src/screens/battle/art_list.rs`; it fills `InfoRankView` in
  `crates/ui/src/screens/battle/info.rs`) names both traits,
  `×3 vs Flying` and `min damage 2`, reusing `battle.art.desc.axe_min`
  ("min damage {n}") or a string of its own, in every language pack the
  string checks cover.
  - **The PC's screen** (`paint_left`,
    `crates/ui/src/screens/battle/glyph/info.rs`, both PC looks): beside
    the rank there are 14 cells, and a trait on a row of its own holds
    23 and is cut there. `×3 vs Flying, min damage 2` is 26 cells and
    `×2 vs Mounted, min damage 3` is 27, so the number that matters would
    be cut off. When the two don't fit on one row, the multiplier stays
    beside the rank and the minimum goes on the row under it:

    ```text
    Bow      D ×3 vs Flying
      min damage 2
    ```

    So the view hands the skin the traits apart (`InfoRankView::trait_`
    becomes a list), never one joined string.
  - **The Playdate's page** (`paint_ranks`,
    `crates/ui/src/screens/battle/playdate/info.rs`): both fit on the
    rank's row, joined with a comma (the trait has 33 cells there).
  - **What is under the ranks:** each bow or spear rank takes a row more,
    which pushes the affinities and supports down. Supports stop at the
    box's border; affinities don't check it. The box is a row shorter in
    the picture look (`INFO_FRAMED`), so check there.
  - `trait_text` also makes the forecast's note (`effect_note`): the
    minimum must not appear there.
- The AI and the persona bots read forecasts, so they follow the rule
  with no change; check one AI test that scores an attack on a guard.
- **The doc comments**: `combat.rs`'s module doc (the formula block and
  the Axe line) and the header comment of both `items.ron` files say the
  new rule. The design docs already say it (0080), but for one line of
  `weapons-and-items.md`, *Weapon types and traits*, that shows the info
  screen's trait: add the second one, as laid out above.
- **The game's own `items.ron` and the GDD are private files:** change them
  with the `content-change` skill (a private pull request and its pin
  file). In the GDD, part 3's open point on the minimums goes; in part 4,
  *Piercing* no longer says "decided, not built", and the line under it
  shows the info screen's two traits as laid out above.
- **Record and measure every battle again.** Every bow and spear damage
  changes, so:
  - every `*_winning.ron` that no longer wins is recorded again, in story
    order, side quests and guard fights included, and the bots' lines too
    (step 4);
  - the bots run on every battle that has a band in
    `crates/bots/targets.ron`, both seed ranges. Tune a story battle or
    skirmish that this change moves out of its bands (`cargo shuyi
    autobalance --stage <id>`), as 0524 and 0855 did. A battle that was out
    before the change is reported, and stays with the ticket that owns it;
  - **the two side quests** (`side_company_ledger`, `side_letters_home`) are
    reported, and tuned only if this change takes them out of their bands.
    0538 tunes them otherwise.

  The tables go in `docs/playtesting.md`, with 0527's per-unit lines before
  and after (Aske's *can hurt* share and EXP share should rise).
- **0527's test of the old rule** (`crates/bots/src/units/tests.rs`,
  `at_chapter_2_aske_cant_hurt_the_hound_guards_and_rue_can`) fails once
  a bow's minimum is in: change it to say Aske can now hurt both
  `hound_guard`s, and check a unit that still can't (Maud: her Iron
  Gauntlets' power 4 against Def 15, and no attack spell).

**Out (do not do):**
- The options Nick didn't pick (0080): ignoring Def, a minimum for every
  hit, softer guards, an Armorslayer, an attack vow for Maud, Rending
  Arrow at rank D.
- The bots trying player-side changes: **0533**.
- Who wields the Houndmaster's Axe (0332). **Either order:** whichever lands
  second re-records the playthroughs and re-runs the bands with the first
  in. Joss's stats (0870) come after this ticket.
- A mark on the forecast for the minimum (*On screen*, above).
- New Combat Arts or skills.

## Implementation steps

1. Print the Context's army numbers again with today's army, and correct them
   in the PR. Run the bots on every battle with a band, for the *before*
   table. Read the design doc's *Piercing* and Example W5, `combat.rs` (`side`,
   `CombatRules`, `CombatMods`, `WeaponStats`), its tests
   (`crates/core/src/combat/`), `trpg_content::item` (the kinds' list),
   and the done tickets 0524 and 0855 for how a re-balance was run.
2. Add the kind's minimum to the data and to the weapon's stats; apply it
   in `side`; keep `core` pure.
3. Update the doc comments and the unit info screen's trait text, with
   its snapshot tests.
4. Record again every `*_winning.ron` that no longer wins, in story order:
   `cargo xtask record-wins --all` if 0535 is done, else each winnable test's
   `record`, as its header says. Read each new fixture's last lines (who
   fell, how many turns). Then the bots' lines: `cargo xtask bot-wins --all`.
5. Run the bots on every battle with a band, seeds 1–100 and 101–200
   (`cargo xtask playtest <battle> --bot all`, then with `--seed 101`);
   autobalance as the Scope says; record the tables.
6. Change the GDD's lines.

**Expected size** (ADR-0101): about 60 production lines (a data field,
its loading, one line in `side`, the trait text), 200 of tests, the
re-recorded fixtures (generated) and the playtesting tables.

## Acceptance criteria

- [ ] The rule is the one in `weapons-and-items.md`, *Piercing*, with its
      numbers in the data, not in code.
- [ ] Unit tests of Example W5: Aske (Iron Bow) against a Lv 5
      `hound_guard` on a plain gets `dmg 2 ×2`, no counter; on a gate
      still 2; Hollis (Iron Spear) gets 3 and the guard's counter 3.
- [ ] A unit test: a crit of a minimum bow hit deals 6; a broken Iron Bow
      still deals 2; Piercing Lance against a guard gives the larger of
      its damage and 3.
- [ ] Property tests (below) pass.
- [ ] The unit info screen shows `×3 vs Flying` and `min damage 2` for
      bows, `×2 vs Mounted` and `min damage 3` for spears, each whole. A
      snapshot of a unit with an axe, a bow and a spear rank (the
      `warchief`'s, the tallest real case) shows every trait whole, and
      its element, affinities (one, set by the test) and supports still
      inside the box in the picture look.
- [ ] The Playdate's third page shows both traits of a bow and a spear
      whole (its test in `playdate/info/tests.rs`).
- [ ] `frame-png` pictures of the forecast of Aske's attack on a guard,
      in the picture look and the Playdate skin, are in the private
      repository's `pictures/`, linked from the PR.
- [ ] `at_chapter_2_aske_cant_hurt_the_hound_guards_and_rue_can` has a new
      name and checks the new rule.
- [ ] GDD parts 3 and 4 say the minimums are built (`assets-private/gdd/`,
      AGENTS.md rule 11).
- [ ] Every recorded win replays to a win (chapters, guard fights, side
      quests), and `crates/bots/wins/` is recorded with the rule in.
- [ ] No battle with a band leaves a band it was in before the change, on
      either seed range; the before and after tables, both side quests
      included, are in `docs/playtesting.md` and the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the worked examples (W5, W5b, W5c) and the edges above, in
  `crates/core/src/combat/` tests; the content loader reading the field.
- Property (`proptest`, as the combat tests do): a minimum never lowers
  damage (new damage ≥ old damage for every input); a bow hit that lands
  deals at least 2 and a spear hit at least 3; damage still never rises
  with the defender's Def; nothing changes for a sword, gauntlet, axe or
  spell.
- Snapshot: the unit info screen's traits, on the PC (the tall case above)
  and on the Playdate.
- Integration: the replay of every recorded win; the bots' runs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
