---
id: "1648"
title: "A battle holds one GameTables, and test battles and units come from shared fixtures"
type: infra
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1646"]
nick_input: none
completed:
---

# 1648 — A battle holds one `GameTables`, and test battles and units come from shared fixtures

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

The seven content tables a battle reads (terrain, classes, items, spells,
skills, arts, supports) are written out as seven `Arc` fields in three
types of `crates/core`:

- `GameTables` (`campaign.rs`), public, what `Content::tables()` returns;
- `Tables` (`battle.rs`), a private copy held by `BattleState`;
- `BattleSetup` (`battle.rs`), as seven loose fields among its others.

`BattleState::new`, `BattleState::restore_tables` and
`Campaign::battle_setup` copy them field by field. The same seven lines
stand in 31 places in all, most of them tests. An eighth table edits nearly
every one, and the beast table that 1096 splits into a ticket of its own
will be one.

The tests also write whole values by hand. 1237 made fixtures for the
content definitions (`crates/core/src/testing.rs`) but none for a unit or a
setup, so besides `replay.rs` (which stays, below) three test files hold a
full 32-field `Unit` and nine a full `BattleSetup`. Every new field edits each of them.

## Nick input

None. Nothing a player sees changes.

## Scope

**In:**
- `GameTables` in a module of its own; `BattleState` and `BattleSetup` each
  hold one; the private `Tables` of `battle.rs` goes.
- `testing::unit` and `testing::battle_setup`, used in place of the 3 `Unit`
  and 9 `BattleSetup` literals listed in step 4.
- `Content::tables()` or the state's own tables in place of the seven-line
  blocks in tests.

**Out (do not do):**
- Changing the parameters of `Unit`'s methods (`&classes, &items, …`).
- `crates/core/tests/it/replay.rs`'s own unit and setup numbers: the golden
  saves of `save_format.rs` are made from them. Only the shape of its
  `tables` field changes.
- The full `Unit` literals in `unit.rs`: one is production code
  (`Unit::fresh`), two are tests that check every field on purpose.
- The small borrowed `Tables<'_>` of `prep.rs` and `ChangeTables`: they hold
  three or so references, not the shared tables.
- Small helpers repeated between battle test files (`hp`, `aid`, `sid`).
- Any claim of speed: nothing here was measured.

**Neighbors.** 1646 comes first: it moves code out of the same file. Either
order works with 1645 (it widens the random setups in the same tests) and
the beast table; if that table exists by then, it is one more field of
`GameTables`.

## Implementation steps

1. **The module.** Move `GameTables` from `campaign.rs` to a new
   `crates/core/src/tables.rs`; `lib.rs` re-exports it, so
   `trpg_core::GameTables` stays. Fix the `crate::campaign::GameTables`
   imports (`battle.rs`, `delve/tests.rs`).
2. **The state.** Delete `struct Tables` from `battle.rs`. `BattleState`
   has `#[serde(skip)] tables: GameTables`, and `restore_tables` becomes a
   clone of what it is given. Add `BattleState::tables(&self) ->
   &GameTables` beside the accessors of single tables, which stay.
3. **The setup.** `BattleSetup` gets `pub tables: GameTables` in place of
   its seven fields. `BattleState::new` moves it in whole, and
   `Campaign::battle_setup` clones the one it is given. Then follow the
   compiler: `prep.rs`, `crates/ui/src/screens/preparations.rs` and
   `preparations/shop.rs`, and `crates/bots/src/arrival.rs` read
   `setup.items` and the like, which become `setup.tables.items`.
4. **The fixtures**, in `crates/core/src/testing.rs`, documented like the
   others there:
   - `unit(id: u32, faction, pos) -> Unit`: a level-1 `fighter` with 10 HP,
     Mov 4 and every other stat 0, nothing carried, named `u<id>`. (An
     override of `stats` sets `hp` too: they are two fields.) Build it on
     `Unit::fresh` (make that `pub(crate)`) with `testing::class("fighter")`,
     so that a new field is written once, in production code. Use it in
     `ai/tests.rs`, `battle/tests.rs` and `movement/tests.rs`.
   - `battle_setup(map, units) -> BattleSetup`: default tables, no bonds,
     pack, gold, stock, reinforcements, triggers, notes or village; Rout with
     no turn limit, 0 rewind charges, seed 1, Classic. Use it in
     `ai/tests.rs` and `battle/tests.rs` (core); `ai_soak.rs`, `arts.rs`,
     `riders.rs`, `skills.rs` and `supports.rs` (`crates/content/tests/it/`);
     `crates/bots/src/testkit.rs`; and `setup` in the `testing` module of
     `crates/ui/src/screens/battle/mod.rs`.

   Each file keeps its local `unit` and `setup` function, now the fixture
   plus its overrides. Compare the old literal field by field: the files'
   numbers differ on purpose (10 HP and Mov 3 in `battle/tests.rs`, 20 HP and
   Mov 4 in `ai/tests.rs`; `class_records` empty and the map label `Un` in
   all three, where `Unit::fresh` records the class and labels by its name;
   seeds 7, 1 and 0).
   `crates/ui`'s dev-dependency on `trpg-core` needs the `testing` feature.
5. **The seven-line blocks.**
   - Tests on real content use `tables: content.tables()`.
   - Tests that reload a saved battle (`battle/tests.rs` and its `mount`,
     `shop`, `skill`, `spell`, `support`, `terrain`, `triggers` and `village`
     files; `history/tests.rs`; `save/tests.rs`) call
     `loaded.restore_tables(s.tables())`, or pass the setup's `tables` where
     no state is at hand. Keep the check in
     `state_round_trips_through_ron_and_needs_its_tables_back` that a state
     without its tables refuses every act.
   - A test that swaps one table writes it over the base's:
     ```rust
     let base = setup(units);
     BattleSetup {
         tables: GameTables { classes: Arc::new(classes), ..base.tables },
         ..base
     }
     ```
     About 18 places do so (`art.rs`, `mount.rs`, `progression.rs`,
     `prep/tests.rs`, …).
6. **Docs.** `BattleState`'s *Saving* section, and one dated line in
   ADR-0020 (the setup and the state hold one `GameTables`) and in ADR-0035
   (it has its own module).

Expected size: about 900 changed lines, nearly all tests, and fewer lines
at the end than at the start.

## Acceptance criteria

- [ ] `grep -rn "struct Tables" crates/core/src/battle.rs crates/core/src/battle/`
      finds nothing, and `BattleSetup` has one table field.
- [ ] `grep -rnE "^\s*supports: (Arc|std::sync::Arc)::" crates` finds only
      `GameTables` values: `Content::tables()`, and tests with tables of
      their own (`campaign/tests.rs`, `delve/tests.rs`, `replay.rs`,
      `save_format.rs` and the setups of core's `ai` and `battle` tests).
- [ ] A field added to `BattleSetup` as an experiment (not committed) needs an
      edit in `Campaign::battle_setup`, `testing::battle_setup` and
      `replay.rs`, and nowhere else. The PR says what the compiler listed.
- [ ] The golden saves (`save_format.rs`), the replay tests and every
      snapshot pass with no file of theirs changed.
- [ ] The PR gives `cargo xtask code-lines` before and after: production and
      test lines both fall.
- [ ] No game system changes: no GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: no new rule, so the existing tests are the check. `Campaign`'s test
  that a setup shares the tables it was given (`Arc::ptr_eq` in
  `campaign/tests.rs`) checks six of the seven: add `supports`.
- Property: the existing round trips (`save/tests.rs`) and random plays pass
  unchanged, their `proptest-regressions` seeds included.
- Integration: `crates/core/tests/it` (replay and save format) unchanged but
  for the `tables` field and `restore_tables` calls.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
