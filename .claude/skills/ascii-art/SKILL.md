---
name: ascii-art
description: Author visual content — mockups of the picture look, UI mockups, title screen art, the glyph look's map terrain glyphs, and the small edits allowed on bought portraits and battle art — following the project's visual style (ADR-0018, ADR-0032, docs/design/look-and-feel.md). Use for map files, portrait edits, and any mockup shown to Nick. Not for new character art, which is bought and never drawn, or for a screen's input (keyboard-input).
metadata:
  version: "1.1"
---

# ASCII art

Read `docs/design/look-and-feel.md` (Nick's decisions) and
`docs/adr/0018-visual-style-v2.md`. The game's look is the **picture
look**: bought tiles, walking map sprites, close-up combat pictures and
portraits, each a sprite item from an asset file (ADR-0038). The colored
**glyph look** it began with is an option in Options (*Which look the game
is*); its own facts are in *The glyph look* below.

## Mockups for Nick

Nick judges **rendered images**, not ASCII in chat, and they show **the
picture look** (the bought art, so built with `--features
private-assets`): the glyph look is an option, rendered only when the
question is about it (`docs/design/look-and-feel.md`, *Which look the
game is*). Render mockups with
`cargo shuyi frame-png <out.png> [--keys "…"] [--scale 2]` (ticket 0232;
`--help` lists the steps): it starts the game in the Harness, presses the
scripted keys and writes the frame exactly as `app` draws it, sprites
included. Don't write a throwaway renderer. For a screen that doesn't
exist yet, build its `GlyphBuffer` in a scratch test in `crates/tools` (the game's
tool program; `crates/xtask` builds without the game) and paint it as
`painted` in `crates/tools/src/game_tools.rs` does, with `shuyi_cli`'s
`Painter` (don't commit the scratch test). It paints the buffer's sprite
items too, so the picture look shows: draw them with the game's own
picture-look helpers (`trpg_ui::frames`, such as `cursor::focus_row`), not
cells. Built with `--features private-assets` the picture shows bought
art: show it to Nick. Only a screenshot of the running game may be
committed, never a mockup or a picture that hands the art out
(`AGENTS.md`, *Bought art*).
Look at every render yourself before sending it, and fix overlaps, cut-off
text and invented details (no stats or rules that aren't in
`docs/design/`). Offer genuinely different options, then iterate on his
comments. He often asks for more options or a combination.

## Portraits and battle art: bought, not drawn

Nick doesn't want agent-drawn character art (ticket 0021). Dialogue faces
and combat-screen battle images are **bought**: Mega Tiles' Tiny Tales
packs (`docs/design/look-and-feel.md`, *Portraits and battle art*;
ADR-0032). The agent **never draws** a portrait, a face or a battle image.

- **Allowed edits** on a bought image, and nothing more: recolour hair,
  clothes or eyes (swap a few exact colours), and small pixel edits (a scar,
  spectacles, a missing expression such as `surprised` made from an
  existing face). New hairstyles, removing beards, new clothes or bodies are
  redrawing: not allowed.
- **Characters no bought face fits:** Mega Tiles' Character Generator (if
  bought and its licence allows it), then small edits (0706). Anything else
  goes to Nick.
- **Bought files never go in this repo** (ADR-0040): they are in the
  git-ignored `assets-private/` (`cargo shuyi private-assets --library`).
  Mockups made from them or from store previews stay in the scratchpad.
- Required expressions stay `neutral`, `happy`, `angry`, `sad`,
  `surprised`, mapped from the pack's 8 per character.
- **No mini-portraits.** Portraits appear only in conversations (Nick dropped
  the battle-panel mini portrait: at 16×16 it looked like a meme face).
- After any edit, render it in the dialogue screen and **look at it**.
  Don't commit art you haven't seen rendered.

A portrait is a sidecar (`assets/portraits/<id>.ron`) naming PNG files,
drawn as one sprite at the largest whole scale that fits the 256×256 px
frame (ADR-0043, `assets/portraits/README.md`). Bought busts come in with
`cargo xtask portrait-import <hero-folder> <id> [--shift-x N]`, which cuts
each 80×80 bust to 64×64 into `assets-private/game/portraits/`; use
`--shift-x` when a head sits off-centre. The 32×32 PNGs in
`assets/portraits/` are public placeholders only: never edit them into
"real" art.

## The glyph look

The glyph look's facts (screenshots in `docs/screenshots/0011-*.png`):
cells are 8×16 px (twice as tall as wide), map tiles are 2 cells wide,
every cell has fg + bg colour from named palette entries, and the palette
is mood D "Earthy painterly".

### Cell aspect ratio

Because cells are tall, a shape that looks square in a text editor looks
**tall** in game. For glyph art (title screens, UI), make shapes about twice as
many columns as rows. Bought portraits and battle images are PNGs with
square pixels, drawn as sprite items (0231, 0711; ADR-0038), so the problem
doesn't apply to them.

### Map terrain

These are the rules of the **glyph skin**, the glyph look that Options'
*Map look* offers beside the picture look, which is the default
(`docs/design/look-and-feel.md`, *Which look the game is*; ADR-0038). The
picture skin (a tileset of sprites, 0433) has its own data and doesn't
change these files.

- Two glyphs per tile. Terrain must be readable **without** colour (different
  glyph shapes), and distinct **with** colour: glyph in `<terrain>`,
  background in `<terrain>_bg`.
- Busy textures (`♣♣`, `≈≈`, `^^`) for costly terrain, calm ones (`..`) for
  open ground, so the eye reads the map's flow.
- Units (two-letter name labels in faction colour, thin HP bar under the tile)
  must stand out over terrain: units use bright fg; terrain uses mid/dark fg.
