---
id: "0535"
title: "One table-driven test replays every recorded win, and record-wins records them"
type: infra
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0535 — One table-driven test replays every recorded win, and record-wins records them

## Context

Split from 0531 before coding (ADR-0101): 0531 kept the bots' stable
army, and this ticket took the four items its 2026-11-17 sweep added
(B4, [report](../../docs/research/friction-2026-11-17.md), findings
"Each chapter battle needs a hand-chained test module" and "Public
tests pin private content values"). Together they were past 2,500
changed lines.

Each recorded win is its own hand-written module,
`crates/ui/tests/it/ch01_winnable.rs` to `ch05_winnable.rs` (about 900
lines, 130–275 each), plus `skirmishes.rs` (253) and `side_quests.rs`
(340). `chapter_N()` calls `chapter_{N-1}()`, so a new battle edits the
one before it too (#588 edited `ch04_winnable.rs`). There are 11
`*_winning.ron` fixtures and 11 `#[ignore]` `record` tests, run one at
a time; #731 (one stat change) re-recorded 9 of them. The replay tests
also pin tuned values (`ch01_winnable.rs`, `campaign.gold == 1000`), so
a balance change in the private repository edits a public test.

About 6 battles are left on the Act 1 path (0852–0854, 1090, 1083,
1084), each about 200–350 test lines and 8 small edits today. **Either
order** with them: a battle ticket done before this one adds its module
the old way, and this ticket folds it in.

What 0531 changed (read its Completion notes and ADR-0130 first): the
bots no longer build their arrival army from these fixtures, so
re-recording one moves no bot army. The fixtures stay the UI's. The
bots record their own wins, 8 lines a battle, with `cargo xtask
bot-wins` (`crates/tools/src/bot_wins.rs`) and the search moved to
`trpg_bots::record`; `crates/ui/tests/it/playthrough.rs` still keeps its
own copy of that search for the UI's 11 `record` tests, since `trpg-ui`
may not depend on `trpg-bots` (`crates/xtask/src/main.rs` checks it).

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)): what goes from `playthrough.rs` and
what stays, the known differences between the two copies, and a wrong
score in both.

The two copies of the search have drifted. The bots' (`record.rs`) is the
one kept, and it differs from the UI's in three ways, so a win recorded
again may come out different:

- `worth` moves toward every unit hostile to the player, beasts included;
  the UI's looks only at `Faction::Enemy`.
- `seize_walk` uses the unit's own movement type, so a mounted lord counts
  as mounted; the UI's `seize_field` uses the class's.
- `try_phase` stops after 1,000 commands (`MOST_COMMANDS`); the UI's has
  no stop.

Both copies of `worth` share a bug: the last `else` takes 200 + 3 x HP off
for every standing unit that isn't the player's, so a green ally
(`Faction::Ally`) counts as an enemy and the search prefers plays where it
dies. No story battle has a green unit today, only
`assets-test/battles/test_green.ron`.

## Nick input

None.

## Scope

**In:**
- **One table-driven recorded-win test.** Replace the hand-chained
  `chNN_winnable.rs`, `skirmishes.rs` and `side_quests.rs` replay tests
  with one test that walks every battle with a
  `fixtures/<battle>_winning.ron` in story order (the chapters, then
  the world map's guards and side quests) and replays each by id. What a
  win must leave (joins, items, houses, nobody lost) goes in the
  fixture's header or is read from the data, not a module per battle.
  The army each battle starts with is built by one function, shared by
  the replay test and the recorder. A battle on the story path (the
  chapters, and `aldwater` and `salt_road`) starts from the campaign
  after the earlier recorded wins, as the game applies them. The other
  four (`millhaven_road`, `smugglers_cove`, `side_company_ledger`,
  `side_letters_home`) start from the army their battle's `bots_army`
  describes, as `side_quests.rs` `army_for` does today.
- **Where the function lives:** in `trpg-ui`, under its `harness` feature
  (beside `crates/ui/src/harness.rs`). The UI's tests and `trpg-tools`
  both see it there; `trpg-bots` must not depend on `trpg-ui`, nor the
  other way round. 1760 needs it from `trpg-tools` too.
- **The walks through the real game stay covered.** The chapter modules
  also play New Game through each chapter on screen
  (`chapter_2_plays_from_new_game_into_chapter_3` and its like), and check
  who joined, the roster's size and the items won. Keep one walk from New
  Game to "To be continued" that makes the same checks after each battle,
  and the side battles' in-game tests. No check is dropped.
- A battle on the story path with no fixture is reported by its id, not
  skipped silently.
- **`cargo xtask record-wins [<battle>|--all]`**: runs the `record` step
  for one battle or for all of them in story order (each from the army
  the ones before it leave), so a re-record after a balance change is
  one command. One `record` entry point, not 11 `#[ignore]` tests: it
  uses `trpg_bots::record` from the game's tool program, beside
  `bot-wins` (one command for both is fine). It takes `--out <dir>`, as
  `bot-wins` does. Each battle keeps its seed, its header and what its win
  must do (`millhaven_road`'s recruit beaten, today `record_where`'s
  `wanted`) as one table entry.
- **The recording half of `playthrough.rs` goes**: `Wanted`, `worth`,
  `seize_field`, `try_phase`, `plans`, `record` and `record_where`, about
  225 lines. `play`, `play_others` and `lost` are kept, with `commands` and
  the `play_in_game` helpers: the UI's replay tests use them, and `trpg-ui`
  may not depend on `trpg-bots`. Those the army function needs move beside
  it.
- **`worth` in `crates/bots/src/record.rs` counts only hostile units**: the
  200 + 3 x HP comes off only for a unit where
  `is_hostile_to(Faction::Player)` is true. A standing green unit costs
  nothing. No recorded win should change.
- **Relations, not tuned numbers, in public tests.** The replay test
  reads what it expects from the loaded data (the campaign's gold
  equals the battle's `clear_gold`, the fallen equal the enemies at the
  start). Any test that must pin an exact tuned value moves to the
  private repository's `content/tests/` (ADR-0118 §3) with the
  `content-change` skill. Mechanism tests on `assets-test/` keep their
  literals.
- The demo's play-through (0914) and any other caller of
  `chapter_1_fought` and the other per-chapter helpers keep working
  through the shared function.

**Out (do not do):**
- The bots' arrival army (0531).
- Reaching a battle through one Harness call: 1289 did it. Use its helper
  where it fits.
- Moving public value tests outside the recorded wins (for example
  `crates/content/tests/it/skills.rs`).
- Retuning anything; committing re-recorded fixtures. The ones there
  still replay, and new ones would add thousands of lines to the PR.

## Implementation steps

1. Read `crates/ui/tests/it/playthrough.rs`, the seven replay modules,
   their callers (`grep -rn "winnable::" crates/ui/tests`), and 0531's
   ADR.
2. Measure with `cargo xtask pr-size` as you go; plan at about 1,800
   lines (mostly deletions).
3. Write the shared army function and the table test; move the
   per-battle expectations to fixture headers or relations.
4. Fix `worth` in `record.rs`, its test first. Check that no recorded win
   changes: run `cargo xtask bot-wins ch01 --lines 1 --out <scratch
   folder>` before and after the fix and compare the two folders (not with
   `crates/bots/wins/`, which may be older than the rules).
5. Delete the per-battle modules and the recording half of
   `playthrough.rs`; add `record-wins` (xtask, or the
   game's tool program, ADR-0129).
6. Run `cargo xtask record-wins --all --out <scratch folder>` once and
   check that every battle is won with nobody lost. A recording may differ
   from the committed fixture, by the three differences in Context or
   because the rules moved since; leave the committed one.

## Acceptance criteria

- [ ] One test replays every `*_winning.ron` fixture by id;
      `ls crates/ui/tests/it/ch0*_winnable.rs` finds nothing.
- [ ] A test shows a story battle with no fixture is reported by its id.
- [ ] `cargo xtask record-wins --all` re-records every fixture in story
      order, and `cargo xtask record-wins ch03` one battle; `--out` writes
      them elsewhere.
- [ ] One Harness test walks New Game to "To be continued" on the recorded
      wins, with the checks the chapter modules made.
- [ ] `grep -rn "gold, 1000" crates/ui/tests/it` finds nothing: the
      replay test reads tuned values from the data, and any exact pin
      left is under the private `content/tests/`.
- [ ] `grep -nE "fn (worth|seize_field|try_phase|plans|record)"
      crates/ui/tests/it/playthrough.rs` finds nothing.
- [ ] The score of a state with a green unit is no higher once that unit is
      gone (test), and step 4's two recordings are the same.
- [ ] `docs/playtesting.md` and the fixtures' headers say how to record
      a win.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the table-driven replay test over every fixture, and the
  missing-fixture report.
- Unit: the shared army function (the same content and fixtures give
  the same army).
- Unit, `crates/bots/src/record.rs`: `worth` with one green unit standing
  and without it.

## Amended by the 2026-11-28 retro

From the [retro of PRs #736–#844](../../docs/research/retro-2026-11-28-prs-736-844.md).

Its only blocker (0531) is done: clear the stale `blocked_by`/`status` and work it. The search is duplicated between `crates/ui/tests/it/playthrough.rs` and `crates/bots/src/record.rs` (the list is in Scope); of the 2 later PRs that edited the search, #888 changed both copies and #892 only `record.rs`.

## Amended by the 2026-12-04 retro

From the [retro of PRs #846–#956](../../docs/research/retro-2026-12-04-prs-846-956.md).

Second retro to ask (T2). `blocked_by` cleared: 0531 has been done since #797 (11-22). The recorded wins were regenerated 3 times in 5 days: #927 (16 files, 7,364 lines, for a 19-line rule; open 14.4 h), #956 (8,621) and #970 (8,993), about 25,000 lines. Work this before the six balance tickets that will re-record again: 0333, 0534, 0867, 0868, 0870 and 0876.

## Completion notes

*(Filled in by the session that completes the ticket.)*
