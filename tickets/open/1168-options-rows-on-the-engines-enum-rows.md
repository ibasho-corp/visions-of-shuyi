---
id: "1168"
title: "The options rows are one ordered list, on the engine's enum setting rows: the Row enum, its tables and the Named trait go"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["engine#2314"]
nick_input: none
completed:
---

# 1168 — The options rows as one list, on the engine's enum rows

## Context

The first engine-friction sweep (1153, `docs/engine/friction.md`)
measured the game's options screen at 519 production lines, its one-bit
skin included, against an estimate of 300 (1.7×). Today
`crates/ui/src/screens/options.rs` alone is 675 code lines, for two
reasons:

- **One row is written in up to seven places of that file:** the `Row`
  variant, `Row::ALL` (33 rows) and its length, `Row::key`, `Row::option`, a
  filter in `shown_rows`, `PC_ONLY` (11 rows) or `PLAYDATE_ONLY`, and for an
  enum setting an `impl Named`. The last three option tickets each added one
  more set (1380, 1550 and one since removed). The engine needs none of this:
  its `options::OptionRow` already carries its `key`, its value,
  `starts_group` and `unsaved`, and its screen names a row by the key.
  `Row::is_setting`, `Row::from_key` and `Question::RestoreDefaults` have no
  caller outside the tests; the engine has its own (`OptionRow::is_setting`,
  `OptionsScreen::focus`, `OptionRow::restore_defaults`).
- **The `Named` trait, its 11 impls and `choice()`** (about 155 lines)
  exist because the engine's `RowValue::choice` takes plain function
  pointers by index. Engine ticket 2314 (`ibasho-corp/shuyi-engine`) adds
  a `ChoiceSetting` trait (`ALL` and `key`) and
  `OptionRow::choice::<T>(key, get, set)`.

The first is **part A** and needs no engine change. The second is
**part B** and waits for engine#2314.

Amended 2026-12-22 (full audit): new numbers, and the work split into
part A and part B ([report](../../docs/research/2026-12-22-full-audit.md)).

**The hook chain** (2026-11-16, either order): if 1093 lands first, its Timed presses row moves to the list and the engine's enum rows with the others.

**1549 (tabs for Options):** the build ticket it files goes after part A
and adds the row's tab as a field of the list's entry, instead of one
more table. Name part A's ticket in its `blocked_by`.

## Nick input

None.

## Scope

**In, part A (no engine change):**
- One ordered list replaces `enum Row`, `Row::ALL`, `Row::key`,
  `Row::option`, `PC_ONLY`, `PLAYDATE_ONLY` and the filters of
  `shown_rows`. An entry holds the engine's `OptionRow` (or the function
  that builds it), when it shows, and whether it starts a group.
- `shown_rows` and `value(ctx, row)`, which only tests call, go with the
  enum, and so do `Row::is_setting`, `Row::from_key`,
  `Question::RestoreDefaults` and the `From<Row>` impl.
- Tests find a row by its text key: `rows(ctx)` gives the shown rows, each
  with its public `key`, and `OptionsScreen::value` what one shows.

**In, part B (after engine#2314):**
- Move the pin past 2314 (`engine-change` skill, step 7).
- The enum rows on `OptionRow::choice`; `Named`, its impls and
  `choice()` go.

**If one PR can't hold both, or 2314 isn't done when a session wants to
start:** part A becomes its own ticket (`write-ticket`), without a
blocker, and this ticket keeps part B with that ticket in `blocked_by`.

**Out (do not do):**
- Changing which rows show on which platform and campaign, or their
  order.
- Any other change the player sees.
- Tabs (1549).

## Implementation steps

Expected size: `options.rs` from 675 to about 530 to 570 code lines
(part A 60 to 90 fewer, part B 45 to 60 fewer). Don't aim lower: the 33
entries still need a key, a value and a condition each.

**Part A**
1. Write the list, top to bottom in `Row::ALL`'s order. `Language` and
   `Reset tips` start a group, as today.
2. Give each entry its condition, taken from `shown_rows`. A row can have
   two: `Map look` and `Cloud shade on units` show only on the PC **and**
   with pictures, `Window look` on the PC with the frames, `Map zoom` on
   the PC when the map zooms, `Open towns on arrival` on the PC with a
   world map. The others: a campaign (`Game mode`), its tutorial level
   (`Tutorial`), a keyboard (`Layout`), a window (`Fullscreen`), the PC
   only, the Playdate only (`Portrait style`), always. Move the reasons
   in `PC_ONLY`'s doc comment to the entries.
3. `rows(ctx)` is the list, filtered (`OptionsScreen::new(rows)` takes a
   plain function, so it keeps its signature). Delete the enum and its
   helpers.
4. Move the tests to text keys: `screens/options/tests.rs`,
   `screens/options/playdate/tests.rs`, `crates/ui/tests/it/`
   (`options.rs`, `auto_advance.rs`, `cloud_shade.rs`, `voice.rs`,
   `playdate.rs`) and `crates/tools/src/game_tools/tests.rs`. Which rows
   show, and in what order, stays checked against a list written in the
   test, not one read from the screen.

**Part B**
5. Move the pin; the enum types implement `ChoiceSetting` beside their
   definitions in `settings.rs`; the rows use `OptionRow::choice`.
   `Theme` is `trpg_content`'s, so `crates/ui` can't implement the
   engine's trait for it: give its row a plain `RowValue::choice`.
6. The four two-value enums (`LogVoice`, `AutoAdvance`, `CloudShade`,
   `TownsOpen`) stay on/off rows, as the player sees them now. Share one
   small helper if it is shorter than their four closures.

## Acceptance criteria

- [ ] Part A: `grep -nE "enum Row|PC_ONLY|PLAYDATE_ONLY|fn from_key|fn is_setting|RestoreDefaults" crates/ui/src/screens/options.rs`
      finds nothing, and a new option needs one entry in one list.
- [ ] Part B: `grep -n "trait Named" crates/ui/src/screens/options.rs`
      finds nothing, and no `engine-friction: engine#2314` marker is left
      in `crates/`.
- [ ] The same rows show in the same order on the PC and the Playdate,
      with and without a campaign, pictures, a world map, a keyboard and
      a window; the options snapshots pass unchanged.
- [ ] The completion notes give `options.rs`'s code lines before and
      after.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing tests, unchanged in what they check; only how they name a
  row changes. `every_setting_row_changes_its_own_setting` and
  `rows_show_their_values` still cover every row.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
