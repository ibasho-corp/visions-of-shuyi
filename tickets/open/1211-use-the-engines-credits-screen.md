---
id: "1211"
title: "Use the engine's credits screen"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3201"]
nick_input: none
completed:
---

# 1211 — Use the engine's credits screen

## Context

The game's credits screen (`crates/ui/src/screens/credits.rs`, with
`credits/view.rs` and `credits/glyph.rs`, about 300 lines of code, and
650 of unit tests) is a rolling list of the works the game uses. It reads the
engine's `shuyi_assets::credits::Credits` and names almost nothing of
this game, so
[engine#3201](https://github.com/ibasho-corp/shuyi-engine/blob/main/tickets/open/3201-a-credits-screen-the-rolling-list-of-a-games-credits.md)
ports it to `shuyi_ui::screens::credits`, with the same text keys and the
same rolling (Nick, PR 148: it auto-scrolls, and manual scrolling can be
toggled on). This ticket deletes the game's copy (`engine-change` skill
§7; ADR-0092).

What is still the game's:

- **The voices' credits (0722).** After the Art group, only when the game
  has voice clips (`ctx.has_voices()`), `rows()` adds a Voices section:
  its heading (`credits.group.voices`), the line saying the voices are
  AI-generated (`credits.voices.ai`), a second plain line
  (`credits.voices.cast`), then an entry per tool of
  `trpg_content::credits::voice_tools()`. The game must keep saying this,
  and it carries the tools' license credits. Only one test checks it,
  `the_voices_are_credited_only_when_there_are_clips` in
  `credits/tests.rs`, a file this ticket deletes.
- **The music:** `TITLE_MUSIC`.
- **The panel's frame.** In the picture look the panel wears the game's
  `panel` frame with its title on the plate (1381).

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the Voices
section, which neither this ticket nor engine#3201 had, and today's
sizes.

**Needs an engine change (Nick's OK first, the `engine-change` skill).**
engine#3201 as written builds its rows from `CreditGroup::ALL` alone. It
needs:
1. an extra section given by the caller: a heading, plain lines, entries,
   and the group it follows. It shows there even when that group has no
   entries;
2. wrapping by the context's widths (`ctx.widths()`), so Chinese wraps at
   two cells a character (the game's list still uses
   `CellWidths::NARROW`);
3. a `PanelKind` for the credits, asked through `ctx.panel_look`
   (engine#3280, done), so the picture frame stays.

**Until engine#3201 has the first, this ticket can't start.**

Amended 2026-12-30 (1770): the AI voices are cut, and 1771 deletes the
credits' Voices section and its test.
Either order; skip every step and check here that names them.

## Nick input

None. The screen must look and behave as it does now. The glyph
snapshots in `crates/ui/tests/it/snapshots/it__credits__*.snap` show
this and must not change.

## Scope

**In:**
- Move the pin past engine#3201's merge (`engine-change` §7, the
  `engine-pin` skill's review and ledger), unless an open `engine-pin`
  PR has done so.
- `crates/ui/src/screens/credits.rs` becomes an opener of about 40
  lines: `pub fn screen(ctx: &Ctx) -> shuyi_ui::screens::credits::CreditsScreen<Shuyi>`,
  that is `CreditsScreen::new(ctx, &ctx.game.content.credits)` with
  `TITLE_MUSIC` and, when `ctx.has_voices()`, the Voices section after
  `CreditGroup::Art`.
  Delete `credits/view.rs`, `credits/glyph.rs`, `credits/tests.rs` and
  `credits/glyph/tests.rs`.
- Callers: `Item::Credits` in `title.rs` pushes `credits::screen(ctx)`;
  `screens/mod.rs` re-exports the engine's `CreditsScreen`;
  `title/tests.rs` uses `credits::screen(&c)`.
- `screens/actions.rs`: drop `CREDITS` and its row of the game's own
  table in `every_screen` (33 rows become 32). Add
  `ScreenActions::declared(CreditsScreen::NAME, …)` with the engine's
  declared actions beside `OptionsScreen`'s. The total stays 40.
- `crates/ui/tests/it/credits.rs`: keep the game's tests
  (`the_title_menu_opens_the_credits`, `a_scrolled_page`,
  `cancel_returns_to_the_title`, `every_credit_can_be_scrolled_to`,
  `every_glyph_drawn_is_in_the_font`, `sounds_and_music`). **Move**
  `the_voices_are_credited_only_when_there_are_clips` here, through the
  harness, with a voice manifest set as `tests/it/voice.rs` sets one
  (`test_voices` is private to the crate). Move
  `the_games_credits_show_title_author_license_and_link` here from the
  unit tests. Delete the tests of the engine's rolling and scrolling
  (`the_list_rolls_by_itself`, `confirm_stops_and_restarts_the_rolling`,
  `after_the_last_row_the_list_starts_again_from_the_top`,
  `scrolling_stops_at_both_ends`). engine#3201 tests those.
- `docs/engine/boundary.md`: the `screens/credits` row says it moved to
  `shuyi_ui::screens::credits` (engine#3201, this ticket); the Voices
  section stays the game's.

**Either order with 1046:** if 1046 is done, its Playdate credits
painter becomes the engine screen's `painted_by` painter, with a
`CreditsLayout` for 50 × 15 (or it is deleted if engine#2371 gave the
screen a one-bit painter); if not, nothing to do here (1046 paints the
engine's `CreditsView`, or uses engine#2371's painter).

**Either order with 1225:** if 1225 is done, the hand-kept list in
`screens/title/tests.rs` is gone and the engine's lint checks the
screens: nothing to do; if not, take `credits.rs` off the list in
`the_logic_modules_name_no_cells_or_colours`, since its draw is gone.

**Either order with 1214:** if 1214 is done, `tests/it/credits.rs`'s
font check and snapshot split read through the engine's readers: keep
them so as you trim the file; if not, trim it as listed, and 1214
converts what is left.

**Out (do not do):**
- The credits file, its loading and the license lists
  (`crates/content/src/credits.rs`, engine 2223).
- Changing `credits.*` English in `assets/lang/en/ui.ron`: the engine
  uses the same keys, and the game's words stay.
- The words or the place of the Voices section.

## Implementation steps

1. Move the pin past engine#3201 (`cargo xtask engine-pin <commit>`).
   Check that its screen takes the extra section; if it doesn't, stop.
2. Move the voices test to `tests/it/credits.rs` first and see it pass on
   the old screen. Then replace `credits.rs` with the opener, delete the
   four files and fix the callers and `actions.rs`.
3. Trim `crates/ui/tests/it/credits.rs` as listed above. Run it: both
   snapshots must be unchanged. A change to a color only (the engine
   paints with `EngineColor` roles) is fixed in the game's palette
   names, never by accepting the snapshot.
4. Update `boundary.md`. Measure with `cargo xtask code-lines`.
   Expected: about 290 production lines and about 700 test lines removed,
   about 45 added.

## Acceptance criteria

- [ ] `crates/ui/src/screens/credits/` is gone and `credits.rs` is
      under 50 lines.
- [ ] With a voice manifest set, the screen shows the Voices section
      after the Art group's place and before Fonts, with both plain lines
      and every tool of `voice_tools()`; without one it shows none of it
      (`the_voices_are_credited_only_when_there_are_clips`).
- [ ] The list wraps at 151, 149 and 147 cells (heading, entry, detail)
      on the 160 × 45 console, as now.
- [ ] In the picture look the panel keeps the game's frame.
- [ ] `it__credits__the_title_menu_opens_the_credits.snap` and
      `it__credits__a_scrolled_page.snap` are unchanged.
- [ ] `sounds_and_music` still asks for `"title"` music once.
- [ ] `every_screen_lists_each_screen_once_with_its_actions` passes
      with 40 screens.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the kept `tests/it/credits.rs` tests through the
  harness, on the game's real credits, and the moved voices test.
- Unit: `actions.rs`'s listing test.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
