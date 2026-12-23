---
id: "1744"
title: "The bots can play a campaign: chapters in a row, saving and loading at every node"
type: feature
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["0512"]
nick_input: none
completed:
---

# 1744 — The bots can play a campaign

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

0512 has the bots play all of Act 1 before Nick does (1064). It waits for
the act's last chapters, but its runner doesn't: five chapters, their
guards and two side quests are built. This ticket builds the runner and
runs it on them, so that softlocks, save faults and trouble with a carried
army show up while Chapters 6–8 are being made. 0512 stays the full run,
on this runner.

What exists, in `crates/bots` (`docs/playtesting.md`, ADR-0033, ADR-0095):

- `BattleEntrant` (`playtest.rs`): a persona or the baseline plays **one**
  battle on the engine's playtest runner (`Entrant`, `play_try`).
- `arrival.rs`: the army for a later battle, from **recorded** wins of the
  battles before it. The runner needs its `recruit` and `prepare`, but
  plays every battle itself.
- `trpg_core`: `Campaign::battle_setup`, `apply_result`, `world_command`,
  `clear_node`, and `SaveFile`.

The order of a campaign (scenes, battle, next chapter or map) is in the
game's `FlowScreen` (`crates/ui/src/flow.rs`), and `trpg-bots` must not
depend on `trpg-ui` (ADR-0038).

## Nick input

None. The run's rules below are tooling choices, not game rules.

## Scope

**In:**
- A campaign entrant for `casual`, `normal`, `hardcore` and the baseline.
- `cargo xtask playtest --campaign <first chapter>` in place of the battle
  id, its report, softlocks and the save check. It takes New Game's first
  chapter or the test world map's (`test_wm1`) and refuses any other.
- A run on the chapters built today, its findings filed as tickets.

**Out (do not do):**
- 0512's certification run, its balance bands and the Playdate
  measurements.
- Tuning a battle or a persona; fixing what the run finds.
- The newcomer bot (0536), delves, crafting, camp events and supports.
- Playing the screens: scenes are applied, not shown. The flow's own tests
  cover the screens.
- A campaign run in the gates or CI beyond the test act.

**Either order with 1207** (the playtest command moves to the engine's):
keep the runner in `trpg-bots`, with only the option and printing in
`trpg-tools`, so 1207 moves little. If 1207 is done, make the campaign a
stage of `cargo shuyi playtest`. **Either order with 1629** (a seed per
campaign): the runner sets `Campaign::rng` from its own seed.

## Implementation steps

Expected size: about 500 production lines, 1,200 changed in all.

1. **One copy of the flow's rules.** Move the parts of `flow.rs` that
   decide, not show, into a module of `trpg-content`, and have `FlowScreen`
   call them: `world_fight` (the battle at the army's place); a scene's
   deaths and recruits (the start of `play`, with `first_lines::present`);
   entering a chapter (`start_chapter`: `Campaign::chapter` and
   `enter_world`); what follows a world-map win (`world_won`: the place
   cleared, then map, next chapter or end). The battle itself comes from
   `trpg_content::skirmish::battle`, which builds a random group's. No
   behavior changes; the flow's tests pass unedited. The crate also builds
   without `std`.
2. **The run as rules** (`crates/bots/src/campaign.rs`). The engine's
   runner plays anything with `TurnRules` and `Sides`, so make a
   `CampaignRun`: the campaign, the open battle if any, and commands that
   are either a battle's or a campaign step (travel, enter, start the
   battle, go on). One try is one campaign from one seed. The bot builds a
   fresh `PersonaBot` for each battle and passes its choice on. The engine
   needs no change. The runner stops a try once `Sides::turn` passes its
   limit, so let `turn` count the battles tried and pass a limit no campaign
   reaches; `CampaignRun` keeps the cap per battle itself (`--turn-cap`, 60).
   A command the rules refuse would end the try as an error with no report:
   make it the run's outcome (step 4) instead.
3. **The run's rules**, written in `docs/playtesting.md`:
   - Route: guards on the way first, then each open optional battle once,
     then the story battle; ties by the map file's order. Random skirmishes
     only when they block the way.
   - Towns: enter each open town once and, where a shop repairs, repair worn
     held weapons while the gold lasts (`trpg_core::shop::repair`). Before a
     battle with Preparations, `arrival::prepare`.
   - Luck: each battle try gets a seed made from the campaign's seed, the
     battle and the try's number.
   - A lost battle is tried again from the same army, up to 10 times for a
     required one, a guard on the way included (then the run is stuck), and
     3 for an optional one (then skipped). A try the turn cap stops counts
     as lost. A win counts as it is, its deaths included.
   - Bots never rewind (decided, `docs/design/playtest-bots.md`), so all
     charges count as unused, as in `arrival.rs`.
4. **Softlocks** end the run with an outcome naming the place and the
   cause: a required battle not won in its tries (say how many the turn cap
   stopped); a place that can't be reached or entered; a chapter, scene or
   battle missing; a refused command. For a battle, write its first state and commands as a
   `trpg_ui::crash::BattleRecord` under `target/`, which `cargo shuyi
   replay` already plays, and print the campaign's seed. `trpg-tools` writes
   it, since `trpg-bots` can't name the type.
5. **The save check.** At every place visited and every chapter's end,
   make the `SaveFile` the game would (`world_map`, `chapter_cleared`),
   write and read it with the game's own `trpg_ui::save::encode` and
   `decode` (passed in from `trpg-tools`, so `trpg-bots` stays free of
   `ui`), and compare. Then give the loaded campaign the same next step:
   result and state must match. A difference is a finding like a softlock.
6. **The report**, per persona and chapter: battles won on the first try
   and tries needed, turns, units lost, mean level and gold on arrival;
   then how far each campaign got, the findings, and the time per
   campaign. Carry the numbers as the runner's named measures. Name the
   game's and engine's revisions.
7. **Run it** on the real content from Chapter 1 with the three personas:
   start with one campaign each to see the time, then as many as fit in
   about an hour. Put the report in the PR. File each finding with
   `write-ticket`; it gets `blocks: ["1064"]` only if it would spoil the
   playtest.

8. If the command or the report differs from what 0512 says of them,
   correct 0512.

If the change outgrows about 2,000 lines, land step 1 as its own PR first
(a ticket by `write-ticket`).

## Acceptance criteria

- [ ] `cargo xtask playtest --campaign ch01 --bot all --runs 1` plays from
      New Game to the last chapter built and prints the report; each persona
      gets there, or its stop is a filed ticket.
- [ ] The same seed gives the same campaign, on any `--threads`.
- [ ] A required battle that can't be won, and a place that can't be
      reached, each end the run with the place, the cause and the seed; the
      battle's record plays in `cargo shuyi replay`.
- [ ] The save check runs at every place and chapter end, and a campaign
      changed on purpose after loading is reported.
- [ ] `FlowScreen` and the runner share step 1's functions, and
      `trpg-bots` doesn't depend on `trpg-ui`.
- [ ] A battle's playtest without `--campaign` prints what it did before.
- [ ] `docs/playtesting.md` has the command, the run's rules and how to
      read the report.
- [ ] The ticket changes no game system (no GDD part).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration (`crates/bots/tests/`): the test world map's chapters in
  `assets-test/` (`test_wm1` to `test_wm3`: a town, story battles, optional
  places, a second map), started as `FlowScreen::test_world_map` does, with
  the baseline bot so that it stays fast. Add test files only for what
  those lack. Here the save check gets a plain RON writer and reader.
- Integration (`crates/tools`): one short test campaign with the game's own
  `encode` and `decode`.
- Integration: the two softlocks above (`test_too_hard` is balanced too
  hard on purpose, but no chapter plays it: add a test chapter that does,
  and pick a seed that loses it), and a retry after a loss.
- Property: save and load equality over the test act, for a few seeds (a
  case plays several battles; keep the gates fast).
- Unit: the route's order; step 1's functions in `trpg-content`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
