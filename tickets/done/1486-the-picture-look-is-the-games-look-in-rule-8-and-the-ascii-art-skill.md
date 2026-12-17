---
id: "1486"
title: The picture look is the game's look in rule 8 and the ascii-art skill
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 1486 — The picture look is the game's look in rule 8 and the ascii-art skill

## Context

Ticket 1480 made the picture look the game's look
(`docs/design/look-and-feel.md`, *Which look the game is*: the picture
look is the default, the glyph look an option in Options), and
`AGENTS.md`'s opening paragraph says so. The harness audit of
2026-12-13 (findings R1 and R2 of its merged report) found two places
that still say the opposite or no longer work:

- `AGENTS.md:95-96`, rule 8: "glyphs today, sprites from image files
  later". Every session reads it.
- `.claude/skills/ascii-art/SKILL.md:60-62`: "the **glyph skin**, the
  game's default map look". The skill also opens on glyph facts (cells,
  palette, cell aspect) before it reaches mockups, which are picture-look
  first (`:73-79`).
- `ascii-art/SKILL.md:82-84`: "build its `GlyphBuffer` in a scratch test
  in `crates/xtask` and render it with `frame_png::Painter`". Since
  ADR-0129, `crates/xtask` depends on no crate of the game or the engine
  (`crates/xtask/Cargo.toml:10-14`), so that test can't compile. The
  painter the game uses is in the game's tool program:
  `crates/tools/src/game_tools.rs` (`painted`, `:600`, with `Painter` and
  `GlyphBuffer` imported at `:28` and `:46`).

## Nick input

None. A fact update: the constraint of rule 8 (graphics are a skin, and
swapping them stays a small job) is unchanged.

## Scope

**In:**
- `AGENTS.md` rule 8, first sentence. Proposed text (audit hunk R1a):
  "**Graphics are a skin** (ADR-0038): the picture look (sprites from
  image files) and the glyph look are both skins, and swapping them must
  stay a small job." The rest of the rule stays word for word.
- `ascii-art`: lead with the picture look. Move *Mockups for Nick* (and
  its picture-look rule) up, before the glyph-only sections, and label
  the glyph sections (*Cell aspect ratio*, *Map terrain*, the cell facts
  in the opening) as the glyph look's. *Map terrain*'s first sentence,
  proposed text (audit hunk R1b): "These are the rules of the **glyph
  skin**, the glyph look that Options' *Map look* offers beside the
  picture look, which is the default (`docs/design/look-and-feel.md`,
  *Which look the game is*; ADR-0038). The picture skin (a tileset of
  sprites, 0433) has its own data and doesn't change these files."
- `ascii-art`'s scratch-mockup recipe points at a crate that can build
  it. Proposed text (audit hunk R2): "build its `GlyphBuffer` in a
  scratch test in `crates/tools` (the game's tool program; `crates/xtask`
  builds without the game) and paint it as `painted` in
  `crates/tools/src/game_tools.rs` does, with `shuyi_cli`'s `Painter`
  (don't commit the scratch test)." First check that a buffer painted
  this way shows the picture look (sprite items included), since mockups
  for Nick are picture look only; if it paints glyph cells only, the
  sentence says so and names what does show the picture look
  (`cargo shuyi frame-png` on a staged screen).
- The skill's `description:` may name the picture look first; keep its
  trigger clauses ("Use for …", "Not for …"). Then
  `pwsh -File scripts/sync-agent-skills.ps1` and `-Check`.

**Out (do not do):**
- Renaming the `ascii-art` skill (links and the loaders name it; a
  rename is its own ticket if wanted).
- Any change to ADR-0038 or `docs/design/look-and-feel.md`.
- The portrait rules (bought, never drawn): unchanged.

## Implementation steps

1. Edit rule 8.
2. Try the recipe: a scratch test in `crates/tools` that builds a small
   `GlyphBuffer` and paints it the way `painted` does. Note whether
   sprite items appear. Don't commit it.
3. Reorder and edit `ascii-art` as in *Scope*; run the sync script.

## Acceptance criteria

- [x] `grep -n "glyphs today" AGENTS.md` and `grep -n "default map look"
      .claude/skills/ascii-art/SKILL.md` find nothing.
- [x] `ascii-art` names no scratch test in `crates/xtask`; the recipe it
      gives was run once and the Completion notes say what it showed.
- [x] `ascii-art`'s first section after the reading list is about the
      picture look (mockups for Nick).
- [x] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None committed (docs only); the scratch run of the recipe is recorded
  in the Completion notes.

## Completion notes

- `AGENTS.md` rule 8's first sentence is the audit's R1a text: the picture
  look and the glyph look are both skins. The rest of the rule is unchanged.
- `ascii-art` now opens on the picture look: the reading list says the
  game's look is the picture look, *Mockups for Nick* comes first, then
  *Portraits and battle art*, then a new *The glyph look* section holding
  the cell facts (moved out of the opening), *Cell aspect ratio* and *Map
  terrain* (its first sentence is the audit's R1b text). The
  `description:` names picture-look mockups first and keeps its "Use for"
  and "Not for" clauses. Loaders synced; `-Check` passes.
- The scratch-mockup recipe is the audit's R2 text, plus one sentence on
  what it showed. The recipe was run once: a scratch unit test in
  `crates/tools/src/game_tools/tests.rs` (not committed) built a blank
  `GlyphBuffer` on the Harness's console, drew the picture look's cursor
  with `trpg_ui::frames::cursor::focus_row` (10 sprite items) and painted
  it with `painted`, built with `--features private-assets`. The picture
  showed the hand and the framed focus bar, painted from their image
  files (18,831 bytes differed from the same buffer without the sprites).
  So the recipe shows the picture look, sprite items included, and the
  skill says so and points at the game's own picture-look helpers.
- No follow-up tickets.

GDD: no system change (agent docs only).

Nothing for the playtest: docs only, no game change.
