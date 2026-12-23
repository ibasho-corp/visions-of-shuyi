---
id: "1633"
title: "Every army member has a slot in Act 1's random skirmishes and side quests"
type: bug
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1633 — Every army member has a slot in Act 1's random skirmishes and side quests

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

A battle fields only the characters its `player_slots` name
(`Campaign::battle_setup`, `crates/core/src/campaign.rs`); everyone else is
on the bench, and Preparations can trade a benched unit's gear but not swap
it in (`Campaign::bench`). Two of the nine army members, `prizefighter` and
`shieldbearer`, have no slot in five of Act 1's battles
(`assets-private/content/battles/`):

- the random-skirmish pool, `act1_random_ash`, `act1_random_ford` and
  `act1_random_road`, the only battles that repeat for EXP;
- the side quests `side_company_ledger` and `side_letters_home`.

Both have slots in `ch05` and `smugglers_cove`. So they fall behind and the
player can't train them. No check says so.

- **Side quests: planned work nobody did.** Ticket 1072 left the two out
  until they were units, wrote their four death and retreat scenes in each
  script (`side_ledger.dlg`, `side_letters.dlg`, at the end of the battle
  scenes) and handed the wiring to 1071 and 0851. Both closed without it.
- **Random skirmishes: inferred.** No earlier ticket asks for the slots.
  `docs/design/world-structure.md` says these battles are "for training and
  loot", which leaves nobody out.

## Nick input

None. Verified by the tests below; what is left to judge by playing goes
under `### For the Act 1 playtest (1064)` in the Completion notes.

## Scope

**In:**
- The slots in the five battle files, and the eight scenes wired.
- The bots' reference army leaves out whoever isn't recruited by its
  chapter (step 3), so that the new slot doesn't put `shieldbearer` in the
  Ledger's Chapter 4 army.
- A test that every recruit has a slot in every pool battle and side quest.
- The two side quests' replay fixtures, recorded again if they break.
- The bench, whose battle scenarios all play `side_company_ledger` (step 7).

**Out (do not do):**
- New or reworded script lines: dialogue writing is paused. Removing an
  `@if` / `@endif` pair changes no words.
- Retuning the side quests: 0538, which waits for this ticket.
- The bots' gear, pack and item limit: 1634 (either order; both edit
  `crates/bots/src/army.rs`).
- The scenes' `@place` lines: 1635 (either order).
- Swapping a benched unit in at Preparations, and the fixed skirmishes'
  slots.

## Implementation steps

1. Run `cargo shuyi private-assets`, then write the test of step 5 and see
   it fail on the five battles. The battle and script edits are a private
   pull request with its pin file (the `content-change` skill).
2. **Pool files.** Append `prizefighter`, then `shieldbearer`, to
   `player_slots`. Don't use `after_enemies` there: `pool_fits`
   (`crates/content/src/battle.rs`) refuses it. An absent character's slot
   stays empty, so earlier chapters play as before. Free tiles beside the
   others: ash (1, 5) and (2, 6); ford (1, 6) and (2, 7); road (1, 7) and
   (2, 8).
3. **The bots' army.** `battle_campaign` builds the bots' roster from the
   slots, and `field_army` (`crates/bots/src/army.rs`) keeps all of it.
   Make `field_army` first drop each character whom the story recruits
   only after `army.chapter`: in `roster_by(content, "")` (an id that is no
   chapter's gives the whole story), but not in
   `roster_by(content, &army.chapter)`. Someone a battle recruits
   (`UnitFell(…, recruit: true)`, as `prizefighter` is) is in neither list,
   so stays. Unit-test it with `test_story()`'s `TEST_RECRUIT`: gone at
   `test_wm1`, there at `test_wm2`.
4. **Side quests.** In each file:
   - add both slots with `after_enemies: true`, so units 1–7 and the
     enemies keep their numbers. Suggested free tiles: Ledger (9, 13) and
     (12, 12); Letters (2, 3) and (4, 2). They stand among the seven, and
     the player moves first, so an enemy able to reach one in its first
     phase is no worse than today (the Ledger's gate swordsman can already
     reach that side of the bridge). Look at both with
     `cargo shuyi frame-png <out>.png --battle <id>`;
   - wire the four scenes as the others are: `UnitFell(unit: "<id>",
     mode: Some(Classic))` to `side_<ledger|letters>_death_<id>`, and
     `Some(Casual)` to `…_retreat_<id>`, each `once: true`;
   - drop the `@if` and `@endif` lines around those scenes: the presence
     check refuses a block for a character the trigger makes certain;
   - correct the comments that say the slots are still to come (above
     `player_slots`, and the scripts' headers).
5. **The test**, in `crates/ui/tests/it/side_quests.rs` (real content, so
   it starts with `skip_without_the_game`): `every_recruit_has_a_slot`.
   For each of the game's world maps with places that aren't empty (a test
   build also loads `assets-test/`: skip maps and chapters whose id starts
   with `test`, and `quick`), the recruits are the
   New Game roster, every `@joins` of a built chapter's scenes, and every
   `UnitFell { recruit: true }` unit of a battle on the map. Each must have
   a slot in every battle of the map's `skirmishes.pool` and of its
   `NodeKind::SideQuest` places (a quest stays open to the act's end, so
   later recruits count too). Allow exceptions in one constant of
   `(battle, character, reason)`, empty today; the failure message names
   the battle, the character and that constant.
6. **The replays.** In `side_quests.rs`, `army_for` fields every slot:
   leave `shieldbearer` out of the Ledger's army with the file's `without`,
   so the recording is of the smaller army. Correct the unit count in
   `the_company_ledger_plays_from_the_map_to_the_map` (`7 + 15`). Run the
   tests; if a recording no longer wins, record it again:
   `cargo test -p trpg-ui --test it side_quests::record_ -- --ignored`,
   and correct the header it writes ("Units 1-7").
7. **The bench.** The five `battle-*` scenarios of `bench/` open the Ledger
   with every slot filled, so they now draw 24 units, not 22. Check that
   each still plays what it says (`cargo shuyi bench --no-instructions`),
   change the `7 + 15` units in `the_bench_scenarios_play_what_they_say`
   (`crates/tools/src/game_tools/tests.rs`) to `9 + 15`, and correct the
   22 units in `docs/targets.md`. CI's
   `bench` job counts instructions: `battle-idle` on the Playdate last
   measured 1.81 of its 2 million and isn't in the job's `KNOWN_OVER`. If
   it goes over, never raise the budget or add it to `KNOWN_OVER` on your
   own: put the number in the PR and ask Nick, as the job's comments record
   for the earlier ones.
8. Put both quests' bot results from the PR's CI run in the Completion
   notes, for 0538.

## Acceptance criteria

- [ ] `every_recruit_has_a_slot` fails before the content change and passes
      after it.
- [ ] With both characters in the army, a random skirmish and both side
      quests field nine units.
- [ ] The eight scenes play from `UnitFell` triggers, Classic and Casual,
      and no script line's words changed.
- [ ] The Ledger's bots don't field `shieldbearer` (the report's `army`
      line).
- [ ] The `side_quests` tests pass.
- [ ] Every bench scenario still plays what it says, and the PR gives
      `battle-idle`'s Playdate number.
- [ ] No game system changes, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `field_army` drops a later recruit and keeps the rest.
- Integration: `every_recruit_has_a_slot`; the `side_quests` replays.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
