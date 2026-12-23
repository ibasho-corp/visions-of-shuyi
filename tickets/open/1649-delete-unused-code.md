---
id: "1649"
title: "Delete code the game never calls, and the bots' finished migration tests"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1624", "1634"]
nick_input: none
completed:
---

# 1649 — Delete code the game never calls, and the bots' finished migration tests

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Four leftovers,
each checked by searching every caller:

1. **Tile frames.** Since 1357 the engine moves the map's tiles
   (`tile_motion` in `crates/ui/src/map_view/sprite/moving.rs`).
   `MovingTile::frame_at` and `TileFrames::{picture, moves_at, look_at}`
   (`crates/content/src/tileset/frames.rs`) are called only by tests, so
   those tests check a copy of the rule that never reaches the screen.
   `TreeKind::frame_at` and `cycle_ms` (`tileset/trees.rs`) are used, but
   they are the same loop again, which the engine's
   `shuyi_assets::anim::AnimationClip` already has.
2. **Unit pictures.** A tileset may write a unit as `(column, row)` from
   `units_origin_px`, or as `(image: "…", frame: (…))`. Only the generated
   `assets-test/tilesets/test.ron` uses the first form. It costs an enum
   with a hand-written serde visitor, a field and an error message.
3. **Combat numbers.** `CombatRules::{axe_min_damage, gauntlet_avoid,
   spear_effective, bow_effective}` are read only by
   `CombatRules::type_trait`, which only tests call. Fights take each
   weapon kind's trait from `items.ron` (`ItemTable::trait_of`), yet the
   struct's doc says that balance tickets change the numbers there.
   `Unit::known_arts` has no caller but its tests. The `debuffs` reader in
   `crates/core/src/art.rs` exists for an older way to write `on_first_hit`
   that two arts still use.
4. **Bots.** Tests that proved a past move changed nothing (1180, 0537), a
   200-battle measurement that no job runs, the unused trait `PlayerBot`,
   and public names that hide dead code from the compiler.

## Nick input

None. Nothing a player sees changes.

## Scope

**In:** the four deletions below, one commit each.

**Out (do not do):**
- `every_tile` in `crates/core/src/legal.rs` and
  `testing::legal_commands_every_tile`: 1645 removes them.
- The test `the_personas_keep_every_setting_and_weight`: `personas.ron`
  says it is fixed, and only this test notices an edit of it.
- `CombatRules::strike_steps` and the other fields, which fights read.
- `ArtEffect::axe_min_damage`, a field of the same name that arts use.
- `grow` in `crates/bots/src/army.rs`, and the search functions 0535 merges.
- The checks on frames, trees and unit pictures when a tileset loads.

**Neighbors**, either order: 1226 (the same test-tileset generator), 1407
(`motion.rs`), 1636 (`trees.rs`, where trees stand), 0535. 1624 and 1634
come first: both prove their own change with the recorded candidate order
that step 4 deletes. 1638's *Tests required* mentions `order.fixture.txt`:
if 1638 is still open, take that sentence out of it in this PR.

## Implementation steps

1. **Tile frames** (about 65 production and 100 test lines).
   - `MovingTile` and `TreeKind` hold a `clip: AnimationClip<ImageRect>` in
     place of `frames: Vec<(ImageRect, u32)>`. Delete the four functions of
     `frames.rs`, and `TreeKind::{frame_at, cycle_ms}`. `Trees::picture` and
     `phase_ms` use `anim::frame_at` and `clip.cycle_ms()`; with no clock a
     tree still shows its first frame. `tile_motion` clones the clip.
   - Delete `a_lesser_tier_and_a_still_cell_show_the_first_frame`,
     `a_cell_moves_only_on_its_tiers_and_off_its_first_frame` and
     `a_look_at_a_time_moves_every_row_that_draws_the_cell`. The engine's
     `together_every_kind_of_picture_plays_its_clip_on_the_scenes_clock`
     covers the last, and `sprite/moving.rs`'s tests the tiers. The first
     also reads a cell that moves on `Reduced`: keep that case as a test of
     `tile_motion` in `sprite/moving.rs`.
   - In `trees.rs`, delete `a_frame_is_the_one_for_the_time_into_the_loop`
     (the engine tests its clips) and edit the tests that read `.frames` or
     `cycle_ms`.
   - Edit `a_cell_shows_each_frame_for_its_time_and_loops` and
     `a_prop_moves_at_its_own_size` to read the clip, and the uses of
     `.frames` in `sprite/moving.rs`, `sprite/trees.rs` and
     `crates/ui/src/cinematic/clock_tests.rs`.
   - **Keep the checks on the real art.** Two tests in
     `crates/content/tests/it/private_assets.rs` call `frames.picture`: the
     river moves on `Full` and stands still on `Reduced`, and every look's
     burning wood shows 8 frames. Find the cell with
     `frames.iter().find(|m| m.still == …)`, read its clip with
     `anim::frame_at`, and its tiers with `tier.plays(m.motion.lowest)`.
     They run only with the bought art (the command is under *Acceptance
     criteria*).
2. **Unit pictures** (about 55 production lines).
   - `crates/tools/src/test_tileset.rs` writes each unit as
     `(image: "tilesets/test.png", frame: (x, rows + y))`, where `rows` is
     the number of terrain rows above the units. Run `cargo xtask
     test-tileset`: only `test.ron` changes. Its test
     `the_file_names_every_terrain_and_class` expects the old text.
   - In `crates/content/src/tileset.rs`, `UnitsFile` holds `FrameFile`s.
     Delete `UnitEntry`, its `Deserialize`, `units_origin_px` and the grid
     branch of `Checker::picture` with its message.
   - The unit tests' default file moves to the image form. Its origin was 16
     px down and a unit is 24 px tall, so the rectangles some tests expect
     change. Delete the grid cases, and keep the bad entries of
     `a_unit_entry_is_two_numbers_or_an_image_and_a_frame` under a new name:
     each still gives one error with a line number, `(0, 0)` now among them.
   - Update `assets/tilesets/README.md` (the example, *Units*, *A tileset
     with no terrain tiles*, and the line of *Checks* on a `(column, row)`
     picture), and add a dated note to ADR-0049 §1.
3. **Combat** (under 80 production lines).
   - Remove the four fields and `type_trait`. Add
     `testing::weapon_trait(kind)` with the design's traits
     (`docs/design/weapons-and-items.md`) for `combat/tests.rs` and
     `battle/tests/art.rs`. `rules_and_traits_match_the_design`
     (`crates/content/src/item/tests.rs`) compares `items.ron` with it. The
     docs of `CombatRules` and `WeaponTrait` say that the traits are in
     `items.ron`.
   - Delete `known_arts`, its test `known_arts_follow_recorded_ranks_only`
     and its line in `after_a_reclass_arts_are_known_but_unusable`; fix the
     link in `art.rs`'s module docs.
   - Write the two old `on_first_hit: Some((…))` entries as lists in
     `assets/data/arts.ron` and in the private `content/data/arts.ron` (the
     `content-change` skill: a private pull request and its pin file), and
     drop "still loads" from both files' format comments. Then delete
     `debuffs` and its `deserialize_with`.
     `old_and_new_debuff_data_both_load` becomes a test that the list loads
     and the old form is an error. Two tests in
     `crates/content/src/art/tests.rs` write the old form: use lists.
4. **Bots** (about 450 lines, nearly all tests).
   - Delete `persona/order.fixture.txt`, `recorded_orders` and
     `the_order_is_the_recorded_one`. First name, in the PR, the rule test
     that covers each of its six positions (`rout`, `seize`, `escape`,
     `cleared`, `door`, `wounded`), all in `persona/tests.rs`; write a short
     one for any that has none.
   - Delete `try_phase_eager` and `a_lazy_try_plays_as_the_eager_one_did`
     (`record/tests.rs`), `chapter_1_difficulty` (`tests/baseline.rs`;
     `cargo xtask playtest ch01 --bot baseline --runs 200` plays the same
     tries) and `PlayerBot`. `docs/engine/boundary.md` and 0507 name
     `PlayerBot`: write `Bot<BattleState>` there.
   - In `lib.rs`, stop exporting names that no other crate uses, and make
     them `pub(crate)` or private. To start from: `reference_army`,
     `tier_at`, `arrival_with`, `prepare`, `Counts`, `FEATURES`,
     `PersonaHooks`, `PersonaOrder`, `Scoring`, `Tally`, `Weights`, `order`,
     `scoring`, `weights_of`, `HOLD`, `SKIRMISH`, `CAN_HURT_AT_LEAST`,
     `EXP_SHARE_DIVISOR`, `LEVELS_BEHIND`, `enemies_hurt`. A type that
     stands in the signature of something public stays public. What the
     compiler then calls unused is deleted, or moved into the test module if
     only tests call it. Fix the crate docs' links to names now private.
   - Two comments are wrong: `personas.ron`'s header calls a persona the
     engine's rollout bot (it is the turn planner), and `BaselineBot`'s doc
     says that the personas play their copies on with it (they never play
     the enemy's turn). Change no value in `personas.ron`.

Expected size: about 1,100 changed lines, most of them deleted. If one
commit turns out to be more than a deletion, leave it out and file it.

## Acceptance criteria

- [ ] These find nothing in `crates/`: `UnitEntry`, `units_origin_px`,
      `look_at`, `moves_at`, `type_trait`, `known_arts`, `PlayerBot`,
      `try_phase_eager`, `recorded_orders`, `chapter_1_difficulty`.
- [ ] `test.png` and every snapshot are unchanged, and so are the times and
      rectangles that `sprite/moving.rs`'s tests expect.
- [ ] `cargo test -p trpg-content --features private-assets --test it
      private_assets::` passes on a checkout with the bought art, and the PR
      says so.
- [ ] The replay and golden-save tests of `crates/core/tests/it` pass
      unchanged.
- [ ] CI's mutants job reports no new `MISSED` mutant. If a deleted test was
      a rule's only one, a small test of that rule comes back.
- [ ] The PR gives `cargo xtask code-lines` before and after.
- [ ] No game system changes: no GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the edited tests above; `tile_motion` with a cell that also moves on
  `Reduced`; the old `on_first_hit` form refused.
- Property: none new.
- Snapshot / integration: `private_assets.rs`'s two checks on the clip; no
  snapshot changes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
