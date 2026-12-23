---
id: "1686"
title: "Picture look: Parchment text is readable, talking portraits face each other, and world map title plates cover nothing"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["1650"]
nick_input: none
completed:
---

# 1686 — Picture look: Parchment text, portraits' facing and the world map's plates

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), in pictures of the
game. Three faults of the picture look:

1. **War-table parchment can't be read.** Picture windows have their own
   dark fill (`assets/ui/frames.ron`), but their text keeps the color
   theme's ink, and Parchment's is dark: `text` is 1.2 to 1.3:1 on the
   fills, `text_highlight` 1.4 to 1.6, `white` 1.4 to 1.6, where 4.5:1 is
   the usual minimum. Options and its question box, needed to change the
   theme back, are close to invisible. The map's HP bar, dark green on a pale
   track, gets lost on the bought grass too. The other three themes give
   6.3:1 or more for those three text colors.
2. **Speakers look away from each other.** The dialogue screen mirrors the
   right-hand portrait, and `cinematic/faces.rs` mirrors faces that come
   from the right and go left, both because "the art looks right". Of the 15 imported
   sets 12 look left (`lead_m`, `lead_f`, `retainer`, `sergeant`, `keeper`,
   `heretic`, `rival`, `red_captain`, `messenger`, `soldier`,
   `hound_sergeant`, `greywater_prior`); `poacher`, `defector` and `guide`
   look right. `title-screen.md` says the title's faces look the way they
   move, and most don't.
3. **The world map's lists cut their title.** `paint_list`
   (`crates/ui/src/screens/world_map/glyph.rs`) prints the title one row
   above the menu, so in the picture look the menu's frame covers the bottom
   of the letters. The town list, Menu and Find share it, and the picture map
   (`picture.rs`) calls it too.

## Nick input

None. Whether Parchment should get pale paper windows, or go, is a look
question for later: say so in the PR and change neither here.

## Scope

**In:** the three fixes and their checks.

**Out (do not do):**
- `text_dim` and the item icons (1720), and the enemy's and other sides'
  name colors, below 4.5:1 in every theme today.
- The gap inside the portrait frames (1658), and the panel's act line, which
  1650 moves clear of the plate: this ticket only adds its check.
- The glyph look, the Playdate's skins and any theme file.

## Implementation steps

Expected size: about 160 production lines, 220 of tests, and a private pull
request with the flipped portraits. Write each failing test first.

1. **Window ink.** In a picture window, a theme whose `text` is below 4.5:1
   on the window's fill takes the **default theme's** colors for what is
   printed in the window. Decide it from the contrast, not from the theme's
   name.
   - Recommended: one function in `crates/ui/src/frames.rs` that, while
     `pictures(ctx)` holds, walks the painted cells and, where the background
     is a fill of `frames.ron` and the color is one of the theme's
     (`Palette::name_of`), puts the default theme's color of that name
     (`ctx.game.content.palette`). Work out the pairs of colors once a call,
     not once a cell. Print sites stay as they are.
   - Call it at the end of `Skins::paint` (`screens/mod.rs`), so that the
     engine's screens (Options, the question box, the text box, the key
     bindings) get it with no engine change. **Not every screen goes through
     it:** the world map, camp, Preparations, class change, results, the save
     screens, Game Over, Guides, the prompts and the tip screen call their
     painter from `draw` (`grep -rn "fn draw(&self" crates/ui/src/screens
     crates/ui/src/tips`). Give those one shared way to paint and then run
     the pass. The source check in `screens/title/tests.rs` looks for
     `glyph::paint` or `SKINS.paint` in each `draw`: teach it the new form.
   - A cell that a skin dims no longer has a theme's color, so in a window
     that fades in (`frames::paint_menu_fading`) run it before the dimming.
   - It does nothing for the other themes, so their snapshots don't change.
     The help bar and anything outside a window keep the theme's ink, since
     their background is the theme's. Check key caps, the focused row and a
     disabled row by eye.
   - If it can't work, the engine's screens would need an engine change
     (Nick's OK first, the `engine-change` skill): a text color per window
     look.
2. **HP bars on the bought tiles.** `map_view/sprite/units.rs` paints
   `hp_bar`'s two parts, the fill and its `Black` track, in the default
   theme's colors, as `player_outline` and the ranges are the same in every
   theme. The heal number over the same tiles
   (`popup_color`) follows if it is a line or two.
3. **Portraits look right, by rule.**
   - Add `--mirror` to `cargo xtask portrait-import`
     (`crates/tools/src/portrait_import.rs`), and let it take a folder of
     64×64 files already cut, so that a set can be flipped in place. Running
     it twice flips back: say so in its help.
   - Look at every expression of each set, then flip the left-looking ones
     in `assets-private/game/portraits/` (the `content-change` skill: a
     private pull request and its pin file).
   - The leads' two public placeholders (`assets/portraits/`) face the
     front: leave them.
   - Write "a portrait file looks right" in `assets/portraits/README.md`.
   - The drawing code stays. Check the places that draw a portrait
     unmirrored: lead select, unit info, the level-up page, the dialogue log,
     Preparations' rows, tips and lessons, and the Playdate's versions.
4. **World map lists.** When windows are framed (`frames::place`), start the
   menu one row lower than today, so that its frame clears the plate.
   `frames::guard_tests::problems` lets a window cover the lower part of its
   own plate; tighten it so that it may never cover the title's row of
   text, nor a plate cover printed text. Fix or name what else that finds.

## Acceptance criteria

- [ ] `window_text_is_readable_in_every_theme`: for every theme and every
      fill in `frames.ron`, the ink used for `text`, `text_highlight` and
      `white` is at least 4.5:1 (in or beside
      `map_view/range_contrast_tests.rs`).
- [ ] In Parchment, Options with its question box, the dialogue box, the
      battle's side panel, the world map's panel, Preparations and the save
      slots print no text in Parchment's `text` on a window
      fill (read from the painted cells).
- [ ] The HP bar on the bought tiles has the same colors in every theme.
- [ ] `--mirror` flips a set left to right, and twice gives the first files
      back; the dialogue's and the cinematic's mirror tests still pass.
- [ ] The world map's town list, Menu, Find, and panel with a long place
      name pass the tightened guard in both map skins.
- [ ] Before and after pictures (`cargo shuyi frame-png`) of Options in
      Parchment, a conversation, the title's faces and a town list, shown
      with the private pull request and never committed here (ADR-0146).
- [ ] *Colour themes* in `docs/design/look-and-feel.md` and the themes'
      paragraph in `assets-private/gdd/parts/07-look-sound-and-voice.md` say
      that a picture window keeps light text in every theme.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the ink rule, the importer's flag, the guard on a covered title.
- Integration: the painted-cell check for those screens in Parchment.
- Snapshot: the world map's lists in the picture look. None in the glyph
  look changes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
