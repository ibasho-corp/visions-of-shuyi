---
id: "1234"
title: "Tidy the screens' repeated shapes: one lookup per word, shared stage geometry, one helper for windows, HP bars, help lines and end cards"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1234 — Tidy the screens' repeated shapes

## Context

From the game/engine boundary audit of 2026-11-03. Amended 2026-12-22 (full
audit): items 6 to 8 added, the choice screen left to 1418
([report](../../docs/research/2026-12-22-full-audit.md)). None of this is the
engine's (no game-neutral piece is missing); it is game code written two
or more times (ADR-0092, *game-side structure*). Paths are under
`crates/ui/src/screens/` unless they start with `crates/`:

1. **Three pick-one screens** (mode select, familiarity, the save prompt)
   repeat each other. Not this ticket's: see *No `ChoiceScreen`* below.
2. **`Words` repeats the English fallback.** 24 methods in
   `crates/ui/src/words.rs` are `match self.pack { Some((lang, code)) =>
   lang.x(code, ..), None => english }`.
3. **The fight's blink and shown strike, twice.** `battle/playback.rs`
   `box_view` and `battle/stage.rs` `view_for` both compute the flash phase
   and both match `Beat::Result | Beat::Gap` to the strike shown.
   The last match in `result_text` (`playback.rs`) repeats `stage::blow`'s
   four cases.
   1667 removes the fight box and `box_view` with it.
4. **Two stage skins, one geometry.** `playdate/stage.rs`
   `fighter_sprite`, `reach_px`, `result_row` and `int` copy
   `stage/glyph.rs`'s; only the sizes, the middles, the feet row and the
   flash colour differ. Both skins build the plate's numbers from text
   keys themselves (`plate`, `numbers`), against ADR-0054. The HP bar
   that shades lost HP is written in `glyph/forecast.rs` (`paint_bar`),
   `playdate/forecast.rs` (`paint_bar`) and `playdate.rs` (`hp_bar`).
5. **`overlap()`** in `playdate/forecast.rs` is the engine's
   `Rect::intersect(..).is_some()`.
6. **Windows, bars and portraits by hand** (`battle/`, and other PC skins).
   - `PanelLook::new(BoxStyle::..)` is built about 25 times in 17 files and
     `frames::framed(ctx, frames::PANEL, ..)` called about 27 times: nearly every
     box repeats the same 3 to 5 lines (text, background, border, frame).
   - `if !gauge::hp_gauge(..) { paint_hp_bar(..) }` is in `glyph.rs`,
     `glyph/fight_box.rs`, `glyph/info.rs` and `stage/glyph.rs`.
   - The boxed portrait with its centered placeholder label is in
     `glyph/info.rs` and `glyph/progress.rs`.
   - The Playdate's rule joined to its frame (`╟───╢`) is in `playdate.rs`,
     `playdate/forecast.rs` and `playdate/shop.rs` (`rule`, which also puts
     a mark at its right end).
   - Only tests use `menu_origin`, `centred_top`, `box_top`, `lesson_rect`
     and `lesson_box` in `glyph.rs`; `TAB_ROW`, `ROW_W` and `SELL_BOX` in
     `glyph/shop.rs`; `AFFINITY_ROW` in `glyph/forecast.rs`.
7. **The menu screens' small repeats.**
   - The bottom help line's 7-line block is in the glyph painters of camp,
     credits, lead select, mode select, preparations, save (twice) and save
     import; `results/glyph.rs` has a one-line form. `game_over/glyph.rs`
     has it as a private `paint_help`, with a private `clear`.
   - `DemoEndScreen` (`game_over.rs`) is `ToBeContinuedScreen` with another
     heading and help key: it calls the other's `update` and shares its
     view, painter and actions.
   - A game mode's name has three key pairs with the same English
     (`mode_select.*`, `save.mode.*`, `options.mode.*`) and two lookups
     (`mode_name` in `save.rs`, `mode_key` in `options.rs`).
8. **Copied arithmetic and color lookups.**
   - The engine's `mix64` (`trpg_core::rng`) is written out again in `mix`
     (`crates/content/src/effect.rs`), `Rng::next` (`battle/critters.rs`)
     and `Rng::next_u64` (`crates/tools/src/sfx.rs`).
   - "The palette's color of this name, else that UI color" is written in
     eleven places: `crates/ui/src/map_view/` `darkness.rs` (`ink`), `glyph.rs`
     (`keg_inks`), `playdate.rs` (`Inks::of`), `glyph/touches.rs` and
     `glyph/critters.rs`; in `screens/`, `battle/playdate/stage.rs`
     (`named_ink`), `battle/glyph.rs` (the reactions' names), `playdate.rs`
     (`window_text_off`), `dialogue/playdate.rs` (`darken`), and
     `world_map/glyph.rs` and `world_map/picture.rs` (`named`). `rg -n "\.lookup\(" crates/ui/src`
     lists them.

## Nick input

None. No snapshot should change.

## Scope

**In:**
- `Words`: one private helper (`self.pack.map_or(english, |(l, c)| ..)`),
  each method one call.
- `result_text` matches on `stage::blow` for its last match only: its
  deflected and reacted cases stay ahead of it. **If 1667 is done**, that is all
  of item 3: only `stage::view_for` computes the blink and the shown strike.
  If it isn't, add `Playback::flash_on(local) -> bool` and
  `Playback::shown_strike() -> Option<(&Strike, Option<&Reacted>)>` (both
  callers also read its reaction), used by `box_view` and `view_for`; 1667
  then removes what only the stage calls.
- A small stage geometry (sizes, middles, feet row) per look, with one
  `fighter_sprite`, `reach_px`, `result_row`; the plate's numbers parts
  and the HP name built into `FighterView` by the stage's view code; one
  `hp_loss_bar` in `battle/units.rs` for both skins. It takes the filled
  lengths and the three cells (kept, lost, empty), as the callers differ
  there: the forecasts use `lit_fill` and blink the lost part, the Playdate's
  `hp_bar` uses `hp_fill`. The PC forecast still tries `gauge::hp_change`
  first.
- `overlap()` replaced by `Rect::intersect`.
- **Item 6:** `frames::window(ctx, style, border) -> PanelLook` (text, panel
  background and frame applied) for the game's own `PANEL` boxes that repeat
  those lines; a box with another background or title color keeps what
  differs, and one that wouldn't get shorter stays as it is. One HP bar
  function that tries the gauge and falls back to `paint_hp_bar`. One
  `portrait_box` for the info and level-up pages. One `pd::rule` in
  `crates/ui/src/screens/playdate.rs` (the kit) with an optional end mark.
  Delete the test-only functions and constants: their tests call the `_in`
  versions with the map area, and one of `lesson_rect` and `lesson_box` stays.
- **Item 7:** `clear` and `help_line` for the PC skins in `mod.rs`, used by
  the painters named above, results and game over included. One end-card
  screen built with a name, a heading and a help key, for both endings; both
  names stay in `actions.rs`. One `mode_name(ctx, mode)` on `save.mode.*`,
  used by mode select, the slot list and Options; the other two pairs leave
  `assets/lang/en/ui.ron` and `assets-test/lang/test/ui.ron` (the
  `mode_select.*_line` keys stay).
- **Item 8:** `effect.rs` calls `mix64`; the two `Rng`s stay as small
  wrappers whose step is `mix64(state)` followed by adding the golden gamma,
  which gives the same numbers. `ink(palette, name, fallback)` in
  `crates/ui/src/color.rs` replaces the eleven copies.

**Out (do not do):**
- Placing boxes over the map (`menu_origin_in`, `box_top_in`, the corner,
  message and forecast edge choices): look decisions, they stay
  game-side as they are.
- `sound_for_strike` (it classifies by damage, weapon and element).
- The battle notes' wrapping and `unwrap_notes` (1410, which moves the
  wrapping onto the engine).
- `neighbours` in `critters.rs` (the engine's order differs, so a critter
  would run another way) and `hash` in `sprite/states.rs` (its snapshot
  would change).
- A helper for the slots' two-digit numbers (it saves nothing), and the
  engine's own boxes (1450).
- An engine choice screen (only if a second game wants one).

**No `ChoiceScreen`** (the engine's redundancy sweep of 2026-11-28): mode select, familiarity and the save
prompt move onto engine#3257's question screen through 1418, so a game
`ChoiceScreen<T>` would be written here and deleted there. Leave the
three screens to 1418 (and 0860, which moves mode and familiarity onto
its menu; where 0860 speaks of this ticket's `ChoiceScreen`, there is none).
**Either order with 0860, 1211 and 1418:** they delete some of item 7's
painters (mode select; credits; the save prompt). Use the helpers in
whatever is left when this starts; if this is done first, they delete the
calls with the painters.
**Either order with 1078** (the Playdate's fight at 30 frames a second):
if 1078 is done, the shared `fighter_sprite` keeps what it changed in
`playdate/stage.rs`; if not, 1078 works on the shared function.

## Implementation steps

1. Read the files above and `shuyi-screen` (screens, views, skins).
2. `Words`, then item 3 (check whether 1667 is in `tickets/done/`), then the
   stage geometry and plate, the HP bars, `overlap`.
3. Items 6, 7 and 8, each its own commit.
4. Run the PC and Playdate snapshot tests after each step; none may change.
5. Measure with `cargo xtask code-lines`.

Expected size (estimates): about 420 production lines removed and 130 added.
Items 2 to 5 are about 90 lines fewer, item 6 60 to 80, item 7 70 to 90 and
item 8 25 to 50. Still one PR, well under the size limit (`cargo xtask
pr-size`).

## Acceptance criteria

- [ ] `grep -c "match self.pack" crates/ui/src/words.rs` is at most 1.
- [ ] `grep -rn "phase.is_multiple_of(2)" crates/ui/src/screens/battle`
      finds at most one place: one function turns the playback's `blink`
      into a phase (`Playback::flash_on`, or `view_for` once 1667 is done).
      The forecast's HP blink and the stage's shake also call
      `is_multiple_of(2)`; they are other effects and stay.
- [ ] One `fighter_sprite` and one `hp_loss_bar`; `fn overlap` is gone.
- [ ] `hp_gauge(` is called from one place outside its own module and tests,
      and the test-only functions and constants of item 6 are gone, but for
      the one lesson box function that stays.
- [ ] `grep -rn "options.mode.classic\|mode_select.classic\"" assets assets-test crates`
      finds nothing, and the two endings share one `impl Screen`.
- [ ] `grep -rnil "BF58_476D" crates` finds nothing outside tests, and the
      effect, critter and sound tests pass with the same numbers (`cargo
      xtask sfx --check` too).
- [ ] No snapshot changes.
- [ ] This changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `flash_on` at each half-period, if it is added; `mode_name` in both
  modes; `ink` with and without the name in the palette.
- Snapshot: both stage skins, the menu screens and the battle's boxes
  (unchanged).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
