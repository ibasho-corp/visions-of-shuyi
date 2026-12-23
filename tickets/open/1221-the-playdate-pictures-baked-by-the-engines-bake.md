---
id: "1221"
title: "The Playdate's one-bit pictures made by the engine's convert settings, the same files byte for byte"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#2245"]
nick_input: none
completed:
---

# 1221 — The Playdate's pictures made by the engine's convert settings

## Context

From the game/engine boundary audit of 2026-11-03. ADR-0085 made the
Playdate's one-bit pictures at build time with the engine's
`bitmap::convert`, by a game table: `crates/content/src/playdate_images.rs`
(`KINDS`, the style methods, `Lift`, `with_rim`, `make`, `jobs`), called
by `crates/content/build.rs` (`convert_pictures`) and by `cargo xtask playdate-images`. The engine's
3007 bake couldn't express it (pin ledger row #190: no scale, styles,
lift or rim; other ditherers), so the machinery stayed here.
[engine#2245](https://github.com/ibasho-corp/shuyi-engine/blob/main/tickets/open/2245-the-one-bit-bake-takes-styles-scale-a-lift-and-a-rim.md)
adds a `convert` import-settings section (scale, named styles, lift,
rim, integers), `ConvertSettings::make`, `bitmap::convert::{lift,
with_rim}` and `import_settings::nearest`. Which pictures, at what size
and in which styles stays the game's (ADR-0085 §2–3,
`docs/design/playdate.md`), now as `.meta` data.

**Either order with 1170** (the Playdate front end on the engine's
backend, which wires a one-bit pictures adapter to `shuyi export
playdate`): if 1170 is done, its adapter calls this module; move it onto
`ConvertSettings` too, or drop it if the engine's bake now makes the
same files from the `.meta` data. If not, nothing more to do here:
1170's adapter starts from the `.meta` data this ticket writes.

Two kinds are outside `KINDS`:

- **`LETTERING`** (1044): `title/logo.png`, `title/game_over.png` and a
  language's copy of either (`lang/<tag>/files/title/game_over.png`,
  0831). The game's own `lettering()` makes them: solid blocks, white
  letters, a black shadow and rim, not dithered. engine#2245 has nothing
  that makes a lettering, so **letterings stay the game's**. With
  conversion turned off instead, a PNG stays a PNG and the Playdate draws
  a gray box where the logo or the Game Over words were.
- **`MARK`** (0470): `images/kill_mark.png`, at its own size in style A.
  This is plain settings and becomes `.meta` data.

A language's copy of any picture is made as its picture is (`copy_of`).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
letterings stay on the game's path and the kill mark gets its settings.

## Nick input

None. The pictures must not change: every converted file comes out
byte for byte the same (below), so nothing on screen can.

## Scope

**In:**
- Move the pin past engine#2245 (`engine-change` skill §7, with its
  `engine-pin` ledger row), unless an open `engine-pin` PR has.
- `KINDS` and `MARK` as `.meta` data: `_folder.meta` in
  `assets/portraits`, `battlers`, `battlebacks` and `title`, and
  `assets/images/kill_mark.png.meta`. The letterings get none.
- `playdate_images.rs` keeps what reads game data (the battler sidecars'
  scale, doubled; `jobs`; `touched_up`/`touch_ups`) and the letterings:
  `lettering`, `LETTERINGS`, `LETTER_BLOCK`, `SHADOW_BELOW` and
  `copy_of`.
- A `Job` holds either a `ConvertSettings` or a lettering. Whether a path
  is a lettering is asked **before** the `.meta` lookup, because
  `title/_folder.meta` would match those files too. A language's copy is
  looked up at its picture's path (`copy_of`), so it needs no `.meta`.
- `build.rs`, the xtask tool, `bundle.rs`'s and the battle stage's tests
  on the engine's types.

**Out (do not do):**
- Changing a picture, a style, a size or the 4 × 4 Bayer look.
- Baking a pack or using target layers (1170 decides the export path).
- 1042's faces and touch-ups, and the private-art layout (ADR-0040):
  they stay as they are, and `cargo xtask playdate-images`, the tool
  1042 converts with, keeps its command and its output.

When done, change the words of the `bundle.rs`, `build.rs` row of
`docs/engine/boundary.md`: the one-bit pictures have moved, the
letterings stay.

## Implementation steps

1. **Pin** past engine#2245.
2. **Baseline:** build `trpg-content` (and with `private-assets` where
   `assets-private/` is checked out), run `cargo xtask playdate-images`,
   and save a SHA-256 list of every file under `OUT_DIR/onebit*/` and
   `target/playdate/images/` to the scratchpad.
3. **Data:** portraits `scale: (2, 1)`, styles `a`, `a-lines` (`curve:
   800`, `lines: Some((contrast: 300, dark: 150))`), `f-lines` (as
   `a-lines`, `levels: 5`), `g` (`levels: 4`); battlers style `a`, `rim:
   2`; battlebacks `scale: (25, 21)`, `lift: Some((scale: 600, floor:
   120))`, style `a` with `stretch: 0`; title `scale: (25, 21)`, style
   `a` with `curve: 800`; the kill mark `scale: (1, 1)`, style `a`.
4. **Code:** delete `Kind`, `Style`, `style`, `Scale`, `KINDS`, `MARK`,
   `MARKS`, `LETTERING` (the `Kind`), the `STYLE_*`, `LINES`, `LIGHTER`,
   `BACKDROP`, `BATTLE_BACKDROP`, `BATTLE_LIFT`, `SCREEN_WIDE`,
   `FIGHTER_RIM`, `kind_of`, `Lift`, `make`, `with_rim`. A `Job`'s
   settings are read by `import_settings::nearest` (the private folder
   first, then `assets/`), its `scale` set from the sidecar for
   `battlers/`. `build.rs` calls `settings.make` or `lettering`; the
   `playdate-images` tool names style files by `ConvertStyle::name` (a
   lettering's is `a`, as now); `bundle.rs`'s test asks whether a path's
   settings are on **or it is a lettering**; the stage tests use the
   engine's `with_rim` and the battlers' `rim`.
5. **Compare** the SHA-256 lists: identical. Add a dated note to
   ADR-0085 that the machinery is the engine's (engine#2245).
6. **Measure** with `cargo xtask code-lines`.

Expected size: about 140 production lines removed (the lettering code
stays), about 40 added, and about 50 lines of `.meta` data; about 100
test lines removed.

## Acceptance criteria

- [ ] `shuyi-engine.rev` is at or past the commit that closed engine#2245.
- [ ] The before and after SHA-256 lists of step 2 are identical (public
      pictures always; the bought ones when checked out); the
      Completion notes give the file count and the list's own hash. The
      list has the logo, the Game Over words and the kill mark.
- [ ] `grep -rn "fn with_rim\|struct Lift\|KINDS" crates/content/src`
      finds nothing.
- [ ] `crates/content/src/formats/tests.rs` lists the `convert` section.
- [ ] All gates in the `run-gates` skill pass, including the CI
      `playdate` job.

## Tests required

- Unit: `jobs` (a battler's scale from its sidecar, a portrait's four
  styles in order, the kill mark at its own size; the logo and a
  language's Game Over copy are letterings), touch-ups as now.
- Integration: the Playdate table test in `bundle.rs`; the stage tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
