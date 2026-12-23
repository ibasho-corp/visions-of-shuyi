---
id: "1706"
title: "The bots play the random-skirmish pool at its real levels and army, and carry the chests players open"
type: infra
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1633"]
blocks: ["1444"] # it retunes the pool and Chapters 4 and 5 with these runs
nick_input: none
completed:
---

# 1706 — The bots play the skirmish pool as players meet it

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The playtest bots
(`docs/playtesting.md`, *The army*) measure two things with an army no player
has, and 1444 is about to tune by those numbers.

**1. The random-skirmish pool.** In the game a pool battle is rebuilt for its
group: `random_skirmish` (`crates/content/src/battle.rs`) keeps the first `size`
enemies and puts each at the group's level, which is the enemy level of the
story battle just won minus `level_offset`
(`Campaign::spawn_skirmishes`, `crates/core/src/worldmap/skirmish.rs`): about 8
after Chapter 4 and 10 after Chapter 5 with today's files. The playtest does
none of it. `stage` (`crates/tools/src/playtest.rs`) takes the file as written;
the three `act1_random_*` files have no `bots_army`, and `arrival`
(`crates/bots/src/arrival.rs`) returns `None` because no chapter fights them. So
a party fresh from the character data (the lead at level 1) meets enemies at
their templates' own levels. 1070 said its runs "isn't balance" and left it to
later; no ticket took it up.

**2. Chapter 3's chests.** They hold 800 gold, an Elixir (3,000) and a Focus
Charm (1,500). Chapter 3 has no turn limit, so a player who wants them can take
them all. In the bots' 24 recorded wins (`crates/bots/wins/ch03.ron`) only 4 of
72 are opened: neither the recorder's `worth` (`record.rs`) nor a persona's
`FEATURES` (`persona.rs`) counts a chest. Those wins make the army that
Chapters 4 and 5 are judged with. How much it moves them is not measured, and it
may be little, so this ticket measures before it builds.

## Nick input

None. No enemy, band, success rule or existing persona setting changes.

## Scope

**In:**
- Part A: the pool's stage, its report, autobalance on it, Chapter 5's recorded
  wins.
- Part B: one measurement and, only if it moves the numbers, the chest rule and
  new recordings.
- `docs/playtesting.md` (*The army*, *How the personas think*).

**Out (do not do):**
- Any battle file (one exception, step 6), `targets.ron`, or the weights
  already in `personas.ron`.
  1444 retunes the pool, from this ticket's table.
- The missing army slots of the pool files (1633, first: without it the army is
  two units short).
- The bots' item limit, Evacuate and shop chapter (1634), tile casts and kegs
  (1638). Either order; all three touch `persona.rs`.
- Playing the whole campaign with skirmishes in it (0512).
- How often groups come and what they hold (1708). Build the stage from the
  map's `SkirmishRules`, so that a new rule needs no change here.

## Implementation steps

**Part A: the pool** (about 250 production lines, 700 changed with tests)

1. **Chapter 5's wins.** The army after the last built chapter needs that
   battle's recorded wins, and `won_on_the_way` leaves them out. Keep the last
   chapter's battle when its world map has a random pool (`arrival/tests.rs`
   adds that battle by hand, and would then count it twice). Record it with
   `cargo xtask bot-wins ch05` (`crates/bots/wins/*.ron` is generated, so
   `pr-size` doesn't count it).
2. **The cases**, in `crates/bots/src/arrival.rs`: for a battle in some world
   map's `skirmishes.pool`, one case per built story battle on that map, in
   story order:
   - its group: `RandomSkirmish` with level = the place's `WorldNode::level`
     minus `level_offset`, held to the map's `levels` as `spawn_skirmishes` does
     (share that sum, don't copy it); size = the largest the rules allow; the
     file's seed; no reward;
   - its army, per line: `campaign_before` that chapter, then its battle won by
     the line's recorded win, then `setup` with that chapter's shop.
   A pool file with a `bots_army` keeps using it, and a pool on a map with no
   built story battle plays as today.
3. **`stage`** builds the pool battle from the group and lists the armies case
   by case within each line (line 1 case 1, line 1 case 2, line 2 case 1, …), so
   `line_of` spreads the same 100 tries evenly over the cases and CI time stays
   about the same.
4. **The report.** The `army` line names the cases (`campaign after ch04, foes
   lv 8 · campaign after ch05, foes lv 10`), and each bot gets a line per case
   with its successes and 95% interval. The verdict stays on all the tries,
   against the Easy skirmish band that `targets.ron` already gives. `--merge`
   must still accept two parts of one run.
5. **Autobalance** calls `stage` with a battle whose enemy list the search has
   changed. `random_skirmish` reads the embedded file again and would drop that
   change: split it so that the group can be laid over a given file text, and
   pass the tuned text (`BattleText::text`). For a pool battle offer only the
   class knobs, as `generated_knobs(…, pool: true)` does and explains.
6. A pool battle's stage now also depends on the world map (its places and
   levels), so a change to `assets-private/content/worldmaps/` must make CI's
   bots play. 0172 teaches `.github/playtest-levers.sh` the private content and
   lists `skirmishes/` but not `worldmaps/`: add it there if 0172 is done, else
   add it to 0172's list. Then run the three pool battles,
   `--bot all`, seeds 1–200, and put the table in `docs/playtesting.md`.
   Out of band is a result, not a failure: 1444 starts
   there. **If Casual falls under 20%** in one, the `playtest` check fails and
   the PR can't land: the one exception to "no battle file" is to change that
   battle's enemy classes with autobalance until Casual is over the floor, and
   no further. Say so in the PR and in 1444.

**Part B: the chests**

7. **Measure first.** In a local change that is not committed, give each line's
   campaign what its Chapter 3 win left in the chests, right after that win: the
   gold, and the items to the stock. (The bots don't change gear in Preparations,
   so the charm stays in the stock; the Elixir is packed first.) Play `ch04` and
   `ch05`, `--bot all`, seeds 1–200, with and without it.
8. **Decide by this rule:** the bands "move" if any bot's success share changes
   by 10 points or more, or its verdict changes. If neither happens, write the
   table and "chests: measured, not worth a rule" in `docs/playtesting.md`, and
   stop here.
9. **If they move,** teach the bots, as `houses` was added in 0313:
   - a feature `chests` in `FEATURES` and `Tally` (opened chests, by
     `BattleState::is_opened` over the map's chests), the same weight for all
     three personas, 500 like `houses`, set once and never adjusted to make a
     battle pass (ADR-0095: add a clause to its Status);
   - `UnitAction::Open` in `PersonaHooks::classify` as `Kind::Extra` group 1,
     beside `Escape` and `Seize`, so the cap never cuts it;
   - unopened chests a unit can walk to count as goals (`Goals::of`) only while no
     enemy can reach a player unit;
   - the recorder's `worth` gives a chest what it gives a house saved, 300;
   - `chests` in the report's try lines;
   - `cargo xtask bot-wins ch03`, which records Chapter 3 and all after it again.
     Then run steps 6 and 7's battles once more, for the final table.
   If 0876 is still open, add a line to it: it starts from these recordings.
   If the PR passes about 2,000 changed lines, move this step to a ticket of its
   own that blocks 1444.

## Acceptance criteria

- [ ] `cargo xtask playtest act1_random_road --bot all` names both cases, every
      foe at its case's level and six of them, and fields the army Chapter 4 or 5
      leaves.
- [ ] A class changed by autobalance in a pool battle is the class the bots
      fight.
- [ ] A story battle's, a guard's and a `bots_army` battle's stage are the same
      as before Part A (tests).
- [ ] The before and after table for the pool, `ch04` and `ch05` is in
      `docs/playtesting.md`, with Part B's outcome.
- [ ] If step 9 ran: a persona on a small map opens a safe chest before it ends
      the battle, and doesn't walk a unit to its death for one.
- [ ] `targets.ron` and the existing weights are unchanged, and so is every
      battle file, but for step 6's exception.
- [ ] No game system changes, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`arrival/tests.rs`, `crates/tools/src/playtest/tests.rs`): the case list
  of a test map with two story battles; levels and size from its rules; the
  armies' order; the per-case lines; a merge of two parts; the tuned file text.
- Unit, if step 9 ran: `Tally` counts chests; the order keeps `Open`; the two
  persona tests above; the recorder prefers the state with a chest opened.
- The bots' runs of steps 6 and 7, reported in the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
