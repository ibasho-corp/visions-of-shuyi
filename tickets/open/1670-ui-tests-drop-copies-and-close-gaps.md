---
id: "1670"
title: "UI tests: delete the copies and duplicate snapshots, and make three checks catch what they claim"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1670 — UI tests: delete the copies and duplicate snapshots, and make three checks catch what they claim

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
tests and comparing snapshot files; nothing was run. 1232 and 1424 removed
other copies of engine tests and set the rule used here: **a test goes only
when another test checks the same case, and it reaches no game code that the
kept tests don't.**

One copy is about to cost something: `demo_panels_keep_margin_for_a_larger_palette`
(`crates/ui/src/debug.rs`) wants 4 colors of room under `PALETTE_HEADROOM`
(65). The palette has 61, so the next color added to the game fails a test
about a debug screen. The limit is out of date: by the engine's layout the
sampler holds 130 colors.

Three checks claim more than they test:

- `assert_declares` (`screens/actions.rs`) compares a screen with a constant,
  never with its row in `every_screen()`, which `check --target` reads. A row
  with the wrong list passes, and so does a screen with no row. All rows are
  right today.
- `skill_menu_left_handed_snapshot` and `arts_menu_left_handed_snapshot` have
  no help bar in their picture, so they equal the right-handed ones and check
  no key.
- `BattleView::texts` (`battle/view/texts.rs`) lists by hand what
  `battle_shows` searches, and leaves parts out. A "not shown" test can pass
  because the part was never searched: the language tests assert that
  "Iron Sword" is not shown, and the side panel's weapon is not in the list.

Amended 2026-12-30 (1770): the AI voices are cut, and 1771 deletes the voices question.
Either order; skip every step and check here that names it.

## Nick input

None.

## Scope

**In:** the deletions and the three checks below. Tests and snapshots only,
but for the unused `glyph_sampler` and one doc comment.

**Out (do not do):**
- Rewriting tests that pin tuned art, skill or shop numbers.
- `lesson_tests.rs`, and the 30 `..._declares_its_actions` tests: they stay.
- A macro for the actions table, or moving its constants (1416 edits the same
  `impl` blocks).
- The shops' "how many" box (1215). Either order.
- The special-weapon sales in town and Preparations: each is the only one
  through its own trader. Trimming them isn't worth a mutant.

Expected size: about 800 deleted test lines and 150 new ones, besides about
1,700 `.snap` lines, which `pr-size` doesn't count. If it grows past that,
the deletions (steps 1 to 4) and the checks (5 to 7) are two clean PRs.

## Implementation steps

For every deletion, open the covering test and compare the bodies. Move any
assertion it lacks first, and list each pair in the Completion notes.

1. **Copies of engine tests** (the engine at the pin, `crates/ui`):

   | Game | Delete | Covered by |
   | ---- | ------ | ---------- |
   | `src/debug.rs` | `PALETTE_HEADROOM` and its test, `sampler_shows_every_glyph_and_colour`, `sampler_screen_draws_the_sampler_and_closes_on_cancel` | `src/debug/tests.rs` |
   | `src/audio.rs` | `a_pool_pick_is_a_cue_of_the_pool`, `a_looped_track_has_a_clock`, `every_track_in_a_pool_can_be_picked`, `manifest()` | `src/audio.rs` |
   | `src/harness.rs` | `a_music_load_delay_starts_the_clock_late`, `without_music_the_clock_never_starts`, `the_clock_follows_a_switch_of_track_once_the_fade_ends` | `tests/it/audio.rs`; for the last also the game's `title/tests.rs` (the pool pick) and `content/src/audio.rs` (the fade) |
   | `src/snapshot.rs` | the file, its `mod` line and `.snap` | `src/frame/snapshot.rs` |
   | `src/widgets/menu.rs` | `snapshot_with_disabled_item`, `render` and the `.snap` | `src/widgets/menu/` |

   `sampler_snapshot` becomes a picture of only what `sample_panels` paints,
   on a buffer of its own. `glyph_sampler` then has no user: delete it. Keep
   `demo_panels_fit_below_the_embedded_palette`, `glyph_grid_fits_top_half`,
   `menu_sounds_are_their_cues` and `this_games_keys_drive_it_with_its_sounds`.
   `map_view/darkness.rs`'s doc comment gives `PALETTE_HEADROOM` as the reason
   it has no palette colors: take that reason out and leave the look as it is.
2. **`lead_select/tests.rs`**: delete
   `the_grid_wraps_along_rows_and_keeps_to_short_rows`, `grid_cells` and
   `names_have_rules`. Cut `typed_names_have_rules` to what is the game's: a
   digit and a letter outside A-Z refused (`latin_only`), and 12 letters at
   most. Cut `cancel_on_an_empty_name_puts_the_old_one_back` to its end: the
   grid closes, the old name is back and the screen stays (`close_name`).
3. **Shops.** First make `the_view_shows_the_shop_its_lines_and_the_gold`
   (`screens/shop/tests.rs`) assert the sword's whole line, not its start.
   An armor's and an accessory's numbers are checked by
   `stat_line_names_every_number_of_an_item` in the same file; the question
   on a special weapon by `a_special_weapon_asks_first_on_no_and_only_yes_sells_it`.
   Then delete:
   - `town/tests.rs`: `an_armory_buy_line_shows_every_number_of_its_item`,
     `cancel_on_a_sale_sells_nothing`;
   - `preparations/tests.rs`: `a_buy_line_shows_every_number_of_its_item`;
   - `battle/shop/tests.rs`: `an_armoury_buy_line_shows_every_number_of_its_item`,
     `cancel_in_the_confirmation_sells_nothing` and
     `selling_a_special_weapon_asks_first_on_no` with `ctx_help`
     (`yes_sells_a_special_weapon_for_half` still reads `selling_special`).
4. **Snapshots** that equal another file:
   - `quick_battle_in_every_theme`: drop both pictures (a snapshot names
     colors, so every theme gives the same one). Keep the check for colors
     with no name, and look for four of the theme's colors on screen instead
     of one: `grass_bg`, a panel's, a unit's and the text's.
   - `the_world_map_draws_its_keys_as_caps`: drop the picture, keep the
     key-span assertions.
   - Kept twice, by the screen's own test and by a flow test: Game Over
     (`game_over_last_frame`, `retry_after_a_defeat_restarts_the_battle`), To
     Be Continued (`new_game_plays_the_test_chapter_to_the_end`), the save
     prompt (`tests/it/save.rs`) and the voices question
     (`tests/it/voice.rs`). Keep the screen's own picture; the flow test
     asserts the screen on top and, where there is one, its choices.
5. **Left-handed lists.** Both tests lose their picture, get names without
   `snapshot`, and assert the whole help line (`s.help(&c)`) in both layouts,
   as `battle/tests.rs` does for the action menu.
6. **The actions table.**
   - `assert_declares` also finds the row named `screen.name()` in
     `every_screen()` and compares its actions.
   - A new test, `every_screen_type_has_a_row`, finds each `impl Screen<Shuyi>
     for X` in `crates/ui/src` and fails when `actions.rs` has no `X::NAME`
     row. Named exceptions: `TitleScreen` (its row is the literal `"title"`),
     `StoryPreview` and the test-only `Spy`. 1294 plans the same scan for its
     looks table: share the function, either order.
   - The pinned count of 40 then says nothing: drop it.
7. **`BattleView::texts`.** Take `BattleView` and each view it reads apart by
   naming every field, with no `..`, so a new field doesn't compile until it
   is listed or ignored on purpose. Add what is missing:
   - the side panel's weapon, `no_weapon`, stats, combat numbers and
     `preview`;
   - the banner's `lines`, `lessons_end`, `layer_guide`, `map_info`,
     and `debug_hint` (the popups hold only numbers: ignore them);
   - the whole combat stage (a `texts()` on `StageView`);
   - the info screen's supports and EXP name; the forecast's `hp_name`,
     `hit_name`, `crit_name`, `short` and `swap`.

   Do the same for the shop's `empty` and `debug_hint`. If a "not shown" test
   now fails, look at the screen: either the text is really there (fix it if
   small, else file a ticket), or the test meant one part (make it read that
   part).

## Acceptance criteria

- [ ] A 62nd color added to `assets/data/palette.ron` for a try leaves
      `debug.rs`'s tests green.
- [ ] No two public `.snap` files have the same body. Check once with a small
      script; no new gate.
- [ ] Giving one row of `every_screen()` another screen's list fails a test,
      and so does deleting a row (tried, and said in the notes).
- [ ] The left-handed list tests fail when their layout isn't set.
- [ ] `the_side_panels_weapon_is_searched`: `battle_shows` finds the weapon's
      name with only the side panel showing it.
- [ ] No `..` in the patterns that take the views apart in `view/texts.rs`.
- [ ] The notes name the covering test of each deleted one, and CI's
      `mutants (diff)` job shows no new survivor. That job reads only changed
      code, so the side-by-side reading is the real check.
- [ ] The ticket changes no game system, so no GDD part.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the ones named above.
- Snapshot: the sample panels' picture, new and small. No other picture
  changes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
