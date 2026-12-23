---
id: "1276"
title: "The grinder bot, a shop-only balance check, and the bots play a whole delve"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1099", "1098", "1703"]
nick_input: answer-first
completed:
---

# 1276 — The grinder bot, a shop-only balance check, and the bots play a whole delve

## Context

Part of the 2026-11-16 hook chain (legendary beasts, their parts and
forging). Nick on crafting and balance: "if we require a minmax build the
game becomes grindy which stalls the SRPG flow. If we don't require a
minmax build then the game gets bloated numbers if a player does grind",
and "yes we would need a grinder bot". So battles are balanced against
**shop-only gear** (crafting is never required), and a **grinder bot**
farms and forges everything the rules allow, and must stay within a
**margin** Nick sets of the shop-only army. **The rules come from 0087's
answers** in `docs/design/playtest-bots.md` (*The grinder bot*) and
`weapons-and-items.md` (*Forging*); where they differ from the sketch
here, the decision wins. 0087 decided (2026-11-30): for each bot, the
grinder army may win at most **20 points** more often and at most **2
turns** faster on average than the shop-only army (*tunable*; the margin
for each bot is 1435, Nick: "very dependent on the bot style"); a miss
is reported, never blocks; **no farming** (each beast is fought once),
so the haul is finite: every break, every kill's drops, and the trade
shop bought out with the most generic material delve floors and beast
fights could give.

What it builds on:

- **The bots' army** (`docs/playtesting.md`, *The army*):
  `crates/tools/src/playtest.rs` `stage` builds a `BattleStage` (a
  `BattleSetup` per mode, `crates/bots/src/playtest.rs`) for the playtest
  and the autobalance alike; a story battle's army comes from
  `trpg_bots::arrival` (`crates/bots/src/arrival.rs`: earlier chapters won
  by their recorded playthroughs, then `prepare` fills the pack; weapons
  and armour stay as they are). That army never forges: it **is** the
  shop-only army.
- **Entrants and checks**: `BattleEntrant` (mode, `Player`, `start` picks
  `stage.setup_for(mode, seed)`), `Targets` from `crates/bots/targets.ron` turned
  into the engine's `Check::Rate` and `Check::Median`
  (`Targets::checks_of`, the `Faster` comparison). The engine's
  `Targets::gaps` gives a `Check::Gap` between two entrants' rates wherever
  both play (engine#2149, at the pin). It has no gap between two medians;
  its `PlaytestReport` keeps every `Tried` with its measures, so the game
  computes that one.
- **Forging** (1099): `ForgeTable` (`Content::forge`), `Campaign::forge`,
  `ForgeOrder`, the tiers' unlocks, `Campaign::disenchant`, the trade
  shop (`Campaign::trade_material`). **Materials from beasts** (1098):
  each part's rare material, the body's drops, the generic material.
- CI: `.github/workflows/playtest.yml` plays every battle with `--bot all`,
  one job per battle (0530), when `.github/playtest-levers.sh` names a
  changed lever.

**Either order with 1207** (the engine's playtest command): if 1207 is in
`done/`, the grinder entrants go in `Trpg::playtest_plan`
(`crates/tools/src/game_tools/plays.rs`) and the margin is a summary item
there; if not, they go in `crates/tools/src/playtest.rs` (`Bot`, `stage`,
`render`) and 1207 carries them over with the rest.

**The delve's numbers** are the second half of this ticket. Nick took the
7-turn cave-in on the condition that the balance bots check it isn't too
harsh (`docs/design/delves.md`, *The hole down*), and the enemies per floor
are "checked by the bots" too (*Floors*). Nothing checks either. The only
run is `baseline_bot_plays_the_test_delve_down_to_its_way_out`
(`crates/bots/tests/baseline.rs`): three floors, one enemy on each, one
pass. The baseline bot can't tell more, since on a floor with a hole the
player's side of the core AI runs for it and never attacks
(`crates/core/src/ai.rs`, *Escaping*). The personas can: their scoring reads
`Objective::WayDown` (`crates/bots/src/persona.rs`) and still values fights.

Also unmeasured: **pile-ups.** After a cave-in the enemies left alive follow
(Nick's rule), and `plan_floor` (`crates/core/src/delve/floor.rs`) adds the
floor's full number on top. If nobody is killed, a floor set to 6 holds 12
after one cave-in and 18 after two. A follower with no free tile (`land`
returns `None`) is dropped without a word.

Amended 2026-12-22 (full audit): the whole-delve run added; this ticket used
to say none was needed. The rate margin uses the engine's gap check, and the
grinder follows today's `BattleStage`, a list of armies. ([report](../../docs/research/2026-12-22-full-audit.md))

## Nick input

**Answer first:** ticket 0087 (decided, above). Build with its one margin
for all three bots. 1435 (a margin for each bot) waits for this ticket's
report and changes the two files of step 6 later. Never a check after merge:
verified by tests and the bots' reports in the PR.

The delve's rules come from 1703 (is the hole hidden, what enemies do in the
dark), which changes every number of the table. If its answers gave build
tickets for those two, wait for them too (add them to `blocked_by`). If the
table shows that the 7 turns miss, or pile-ups that can't be won, put it to
Nick as one question (`ask-nick`) with the numbers: for the pile-up, add them
all as now, or add them up to a ceiling. Never change his numbers here.

## Scope

**In:**
- **The grinder's haul**: what the rules let a player gather by a battle
  (every beast reachable by then with every part broken and its body's
  drops, the other one-time sources won by then, and the trade shop
  bought out with the most generic material the delve floors and beast
  fights could give), computed from the data, not played.
- **The grinder's army**: the shop-only army, then before the battle's
  Preparations every forge the haul, the gold and the reached tiers allow,
  equipped (disenchanting onto a later base when the haul allows it).
- **Grinder entrants** (`casual+grind`, `normal+grind`,
  `hardcore+grind`) and the **margin check** against the same persona's
  shop-only rate and turns, in the report and the CI.
- **The shop-only check**: a test that no story battle's bots army holds a
  forged weapon or forges, so the bands are always met without crafting.
- `docs/playtesting.md`, *The grinder*.
- **The delve run**: a small loop that plays a delve with each persona, and
  its short table per floor (step 10), in `docs/playtesting.md`, *Delves*.

**Out (do not do):**
- Changing battles, recipes or traits to meet the margin (a tuning
  ticket per miss; the autobalance keeps tuning against the shop-only
  army only).
- Playing farm battles, delves or hunts (1279) to earn the grinder's haul:
  it is an upper bound from data. (The delve run of step 10 measures the
  delve's own rules and feeds nothing to the haul.) Either order with 1279:
  if delve and hunt loot is in `done/` data, `haul` reads it; if
  not, it joins when they land (they hand materials
  over through `Campaign::gain_material`).
- The frost wyrm's lair (1280), which runs both checks on its own delve.
- A target band for delves, a new fight-or-run rule for the personas, or a
  change to the rules in `core`.

## Implementation steps

1. Read *The grinder bot* and *Forging*. The
   shop-only army stays as it is (0087 didn't ask it to buy the
   chapter's best shop weapons).
2. `crates/bots/src/grinder.rs`: `haul(content, chapter) ->
   BTreeMap<ItemId, u32>`: every material of the story battles,
   guards and side quests won before the battle (`clear_items`, chests'
   `Loot::Item`, beast parts' drops from 1098's data, the rare one
   included, the bodies' drops), plus the trade shop bought out with the
   most generic material the chapters so far could give. Document it as
   an upper bound.
3. `grind(campaign, content, chapter_number)`: adds the haul to the stock,
   then forges greedily and deterministically: units in roster order;
   for each, the reached recipe of the highest tier (then recipe order)
   whose base it holds or the stock holds and that it can wield
   (`Unit::can_wield`; a forged weapon is its base plus a forging, 1099); `Campaign::forge` while materials and gold last;
   then the default equip. Forging pays from the campaign's gold before
   `prepare` buys the pack (*the agent's starting rule*, written in
   `docs/playtesting.md`).
4. `grinder_stage(content, def) -> Option<BattleStage>`: the army `stage`
   builds today (`arrival`, whose recorded playthroughs stay valid since
   nothing changes until the target battle; or a `bots_army`'s reference
   army, ground by its `chapter`), then `grind`, then `prepare`. `None`
   for an army fresh from the character data, and when the grinder's
   setups equal the shop-only ones (no recipe reached or nothing
   forgeable): the check is skipped and the report says so.
5. Entrants: a `BattleStage` is a list of `StageArmy`s (`classic` and
   `casual`), and a try's seed picks one (`setup_for`, `line_of`). Give
   **each army its own ground version**, in the same order, so one seed plays
   the same army line shop-only and ground; anything else compares two
   different armies. `BattleEntrant` gets a `Gear::{ShopOnly, Grinder}`
   field, and `start` and `new` (its cast and first measures) pick by it;
   the names add `+grind`. Only the personas the margin names play it (each
   persona try is costly: `docs/playtesting.md`, *Running it*).
6. The margin, in two parts, both only reported (✗) on a miss, like a missed
   band (0087); only a floor blocks.
   - *Rate:* `gaps` entries in `crates/bots/targets.ron`, one per persona: a
     `GapTarget` with `entrant: "<persona>+grind"`, `than: "<persona>"`, that
     persona's `success` conditions and `most: 20`. The engine judges it and
     its table prints the line (`casual+grind · 60/100 succeed (casual
     45/100) · at most 20 points over ✓`); the game only adds the data.
   - *Turns:* `grinder_margin(report, targets) -> Vec<MarginVerdict>`, from
     the report's tries with each persona's success conditions: at most 2
     turns faster. `targets.ron` is read as the engine's own `Targets`, which
     has no field for this, so its numbers go in a small file of the game's
     beside it (`crates/bots/grinder.ron`; `playtest-levers.sh` already
     counts everything in `crates/bots/`).
   Both numbers hold for every persona until 1435.
7. The report: an `army · grinder …` line (what was forged, for whom) and
   one margin line per persona; `--grinder` on the playtest command (off
   by default), and CI's playtest job passes it for story battles.
   `assets-private/content/data/forge.ron` is a lever (1099 added it,
   after 0172; check).
8. Tests use the test files, never the private content: `grind` on a
   campaign built in `crates/bots/src/testkit.rs` with 1099's test
   materials and recipes; and a test battle with a `bots_army` (a
   chapter whose number reaches a test recipe) and a test material in
   its haul, for the command and the stage.
9. **Size.** The grinder: about 310 production lines (`grinder.rs` about
   200, like `army.rs`'s reference army; entrants and stage about 60; the
   turns margin and the report about 50), about 1,000 changed lines with tests and docs. The
   delve run: about 150 production lines, 450 changed. If the whole passes
   about 2,000 changed lines, split the delve run off **first** with
   `write-ticket` (blocked by 1703, in 1280's `blocked_by`); it needs nothing
   of the grinder. Measure with `cargo xtask code-lines` (ADR-0092).
10. **The delve run**, `crates/bots/src/delve.rs`, in the shape of the
    baseline's test: `Campaign::start_delve`, then for each floor
    `trpg_content::delve::floor_battle`, the persona against the enemies,
    and `Campaign::finish_floor` (1632 changes the party's calls at a stop;
    either order), over many seeds.
    - *The delve:* a delve by id. No real one exists yet, so also a sweep of
      the test delve at a real size: clone the test `Content`, and in its
      world map's `delves` set 6 floors and 3, 4, 5, then 6 enemies, with
      parties of 3 and 6. Don't edit `test_delve.ron`: its size keeps the
      tests quick. The army is `field_army` (`crates/bots/src/army.rs`, or
      `trpg-content` if 1707 has moved it) at the delve's level; say in the table that enemies and army are test
      ones.
    - *The table,* a row per floor and persona: how often it ended by
      walking out, by clearing, by a cave-in or in a defeat; median turns;
      units left behind; rewinds used; and the enemies standing at the start
      of a floor after none, one and two cave-ins in a row, with the
      followers dropped for lack of a tile.
    - *Dropped followers:* compare the `Followed` count of `finish_floor`
      with `plan_floor`'s `followers`; no change in `core`.
    - Watch a few runs first. If a persona only runs or never reaches the
      hole, say so beside the table; don't tune the personas here.
    - Run it as `--delve <id>` of whichever command holds the playtest then
      (1207, 1747). The engine's command may only take single battles: then
      it is a small command of the game's tools. Not a CI job: it is run
      when a delve's numbers change.

## Acceptance criteria

- [ ] `grinder::tests`: the haul by a test chapter counts each one-time
      material once, the trade shop's purchases at most what the generic
      material allows; `grind`
      forges the expected weapons for the expected units, the same every
      run.
- [ ] `shop_only_army_never_forges`: for every story battle of the
      content, the bots' army (`stage`) holds no forged weapon.
- [ ] `cargo xtask playtest <test battle> --bot all --grinder` prints the
      grinder army line and a margin line per persona; a test with a
      scripted report shows a pass and a miss.
- [ ] On a stage with two armies, a seed fields the same army line for
      `<persona>` and `<persona>+grind` (a test).
- [ ] On the real content before any recipe is reached, the report says
      the grinder check was skipped and every number is unchanged.
- [ ] CI's playtest job runs the grinder on story battles and stays
      within its time limit; the PR names the added minutes per battle.
- [ ] `docs/playtesting.md` has *The grinder* (haul, forging order,
      margin, what a miss does).
- [ ] The delve run prints its table for the test delve, the same for the
      same seeds; `docs/playtesting.md`, *Delves*, holds the sweep's table and
      says in a line whether 7 turns is too harsh at each enemy count.
- [ ] A miss, or a pile-up that can't be won, was asked of Nick or is an open
      decision ticket named in the completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the haul, the forging order, the stage with and without
  anything to forge, one ground army per line, the turns margin from a
  report, the rate gap read from `targets.ron`.
- Property: the grinder army's setup is deterministic (same content,
  same setup); it never holds a weapon of a tier not reached.
- Bots / integration: the playtest command on a test battle with
  `--grinder`; the shop-only test over every story battle.
- The delve run: a delve of three floors counts each way a floor can end from
  scripted results; a floor too full to land every follower reports how many
  were dropped.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
