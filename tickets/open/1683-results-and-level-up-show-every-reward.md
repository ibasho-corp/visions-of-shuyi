---
id: "1683"
title: "After a battle the player sees and hears everything won: items, house rewards, recruits, weapon ranks and level-ups"
type: bug
milestone: M5 Progression
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1683 — After a battle the player sees and hears everything won: items, house rewards, recruits, weapon ranks and level-ups

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code and pictures of the game. Rewards are given that the player is never
told about:

1. **Results screen** (`crates/ui/src/screens/results.rs`).
   `death-and-difficulty.md` says "A won battle shows what it gave on one
   results screen". It shows gold, rewinds and bonus EXP. Missing:
   - the battle's `clear_items`, which `Campaign::apply_result` puts in the
     stock without a word;
   - the rewards of saved houses (`Event::HouseReward`): no UI code reads it;
   - who joined during the battle: `BattleRewards::joined` is filled and read
     by no screen.

   In `ch02` that is two special weapons and an Elixir.
2. **Its sounds.** The EXP bars and level-up pages there are silent, though
   `audio.md` gives them cues. The page still waits 1.1 s for a fanfare that
   never plays. Only `BattleScreen::play_progress_sounds`
   (`screens/battle/mod.rs`) calls `Progress::take_sounds`.
3. **Weapon ranks.** Every rank teaches a Combat Art, but nothing in the UI
   reads `Event::WeaponRankUp`: the new art just appears in the Arts menu.
4. **`Learned: <name>`** doesn't say what the new thing does, though the
   text exists (`effect_text` in `battle/skills.rs`, the Arts menu's lines
   in `battle/art_list.rs`).
5. **Two numbers for one stat.** The level-up page shows bare stats
   (`Gathered::pages`, `battle/progress.rs`); the battle's side panel shows
   them with gear. In a Leather Vest the lead reads Res 5 on the panel and
   `Res 3 → 4` on the page.

It blocks 1064 because Act 1's best prizes and every new art arrive unseen,
which would skew what the playtest says about rewards.

## Nick input

`None.` List as the agent's starting rules, under
`### For the Act 1 playtest (1064)`: the rows' wording and order, one shared
fill sound for all bars, the rank line's wording, the effect line, and gear
counted in the level-up page's stats (Nick asked for that on the side panel
and unit info: `look-and-feel.md`, "prob with gear").

## Scope

**In:** the five points above, `death-and-difficulty.md` (*Results screen*),
and GDD part 3 (*The results screen*).

**Out (do not do):**
- New sounds, the promotion page's silence, and enemies' or green units' rank
  ups.
- Signs on the battle map for chests, houses and new members (1718), and
  stars or a grade (0046).
- Someone who joins in a scene after the battle: the scene shows it.
- Rewording effect texts (1728): this ticket uses the texts that exist.
- The Playdate's Results paint: 1046 draws the new view fields. If 1046 is
  done, add them there. The Playdate's `Learned` box
  (`playdate/progress.rs`) is in.
- A delve's haul (1281, 1632): they can reuse these rows.

## Implementation steps

Expected size: about 300 production lines, 350 of tests. Comparable code:
the results' own `TallyView` and painter.

1. **Core.** Add `items: Vec<ItemId>` (the clear items that reached the
   stock) and `house_rewards: Vec<Loot>` to `BattleRewards`, filled in
   `apply_result`. The stock already holds the house rewards by then, so
   work them out from the final state: share the "first `saved - minimum`
   rewards" rule with `reward_village` (`battle/village.rs`) in one method.
2. **Results view.** Add a list of reward rows to `TallyView`, between the
   rewinds and the bars: one per clear item (name and its short effect or
   stats, from the function the shop or Pack uses), one per house reward
   under a label with the houses saved (`5 of 5`), one per unit that joined
   (name, class, level). An empty group shows nothing. All texts go in
   `assets/lang/en/ui.ron`. They are on screen from the start: no new
   animation.
3. **Room.** The panel is 72 × 24 cells with 14 unit rows. Measure the most
   any built battle needs (units deployed plus rewards). If it doesn't fit
   with the units on every row, put the rewards in two columns. Never drop a
   row silently: test it. With no rewind left there is no bonus and no unit
   row, and `paint_tally` returns before the rule: the rewards must still be
   drawn then.
4. **Sounds.** Move the body of `play_progress_sounds` and its
   `progress_sound` handle into a small type in `battle/progress/sounds.rs`,
   used by both screens. In `ResultsScreen::update`:
   - `exp_fill` once when the bars start to move, after the 0.5 s intro, and
     cut with the same 60 ms fade if the player hurries them;
   - `exp_full` once, when the first bar passes a level;
   - while paging, the pages' own sounds.
   No bars, no sound. The victory jingle may still be playing when the
   screen opens; say in the PR how the two overlap.
5. **Weapon ranks.** Handle `WeaponRankUp` in `progress_unit` and
   `Gathered::add`, for player units. The class box then shows a rank line
   (`Sword rank C`) and a `Learned:` line for each art of that kind above the
   unit's old rank and up to the new one that its class can use. Add the art
   table to `ProgressTables`. A rank alone opens the box, makes it wait for
   Confirm, and plays `class_mastered`, as `Learned:` does.
   A promotion can raise ranks too (`raise_to_start_ranks` in
   `progression/class_change.rs`) and sends no event: send `WeaponRankUp`
   from `enter` for each kind raised.
6. **What it does.** Make `ClassPage::learned` hold the name and an effect
   line. Skills use `effect_text`, arts `art_effect_text` and the cost, spells
   the spell list's numbers (`battle/magic.rs`). The effect goes on
   its own line under the name,
   wrapped to the box (`LINE_W`, 38 cells); the box grows downward.
7. **Stats.** Show the numbers of `StatCard::without_effects`: gear and
   standing passives, no timed effects. Move that part of
   `BattleState::stat_card` (`battle/skills.rs`) to a function that needs no
   battle, since the class-change screen has none. Work out both the before
   and the after number with it: a lowered stat stops at 0, so adding a fixed
   difference can be wrong. A promotion can send gear to the stock: use the
   gear worn after it for the "after" number. If that makes a row whose gain
   doesn't match its two numbers, show bare stats on the promotion page with
   a `without gear` label, and say so in the PR.
8. `cargo shuyi frame-png` pictures of the new Results screen and the box,
   shown to Nick with the PR and never committed (ADR-0146).

These follow ADR-0054: the screens build views, and the skins paint them.

## Acceptance criteria

- [ ] Winning a battle with clear items, houses past the minimum and a
      recruit lists all of them on Results; one with none looks as it does
      today.
- [ ] A skirmish that pays an item shows it.
- [ ] A bonus level-up plays `exp_fill`, `exp_full`, `level_up` and the stat
      notes in order. Pressing Confirm on the bars stops the fill. No
      level-up plays no fanfare.
- [ ] A unit that reaches Sword C sees `Sword rank C`, `Learned: Riposte` and
      what Riposte does, after a fight in either phase.
- [ ] The level-up page and the side panel show the same number for every
      stat of a unit in armor with no timed effect on it, before and after.
- [ ] `death-and-difficulty.md` and the GDD part are updated, and the private
      pull request is linked.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`core`, `campaign/tests.rs`, `battle/tests/village.rs`): both new
  fields, a gold house reward, none below the minimum; `WeaponRankUp` from a
  promotion.
- Unit (`ui`, `progress/tests.rs`): a rank up alone; a rank whose art the
  class can't use (only the rank line); an enemy's (nothing); a jump of two
  ranks; the stats with a vest, with plate that lowers Res to 0, with no
  gear.
- Harness: the Results sounds in order, a hurried fill, six units asking for
  one `exp_fill`, no bonus and no sound.
- Content: every skill's, spell's and art's effect line fits the box in each
  language.
- Snapshot: Results with every kind of row and the most units; Results with
  rewards and no rewind left; the class box with a rank and an art.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
