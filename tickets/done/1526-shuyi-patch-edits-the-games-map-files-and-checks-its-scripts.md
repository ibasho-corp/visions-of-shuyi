---
id: "1526"
title: "`shuyi patch` edits the game's `.map` files by their value, and checks its `.dlg` files by the game's rules"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 1526 — `shuyi patch` edits the game's `.map` files by their value, and checks its `.dlg` files by the game's rules

## Context

The engine pin move of 2026-12-15 (`docs/engine/pins.md`) brought engine
3783 (engine PR #961): `shuyi patch` edits a file whose text isn't RON
(a `.map`, a `.dlg`) through the value its kind reads, writes it back
and keeps its comments. `Importers::map_kind` registers a grid map's
kind with its format, its terrain parser and a summary;
`Importers::kind_written_back` does the same for any other text format.

The game's importers (`crates/tools/src/game_tools/importers.rs`, ticket
1497) register only its RON kinds, so `patch` on a `.map` is still
refused as not RON (`SH3004`), and an agent changing one tile or a
legend entry rewrites the whole file by hand. The map editor tickets
(1019, 1020) and every map change an agent makes would use it.

`Importers::standard()` now carries the engine's dialogue kind written
back (`DialogueFile<NoDirective>`), so `patch` may now write a game
`.dlg` it parses, through the engine's checks only, not the game's
(ADR-0045's ASCII rule, `AsciiDlg`). Dialogue writing is paused
(AGENTS.md rule 3): no tool may become a way round that.

## Nick input

None.

## Scope

**In:**
- Register the game's `.map` kind with `importers.map_kind` (the game's
  map format, its terrain from `trpg_content::map`, a one-line summary
  such as `20×15, 6 features`), if the game's `look` header and tile
  features fit `MapFormat`; if they don't, `kind_written_back` with the
  game's own parse and write.
- What `patch` does on a game `.dlg` now: try it on a test script. If it
  writes one, register the game's dialogue kind so the write goes
  through the game's checks (`AsciiDlg`), or refuses; say which in the
  PR.
- The `content-change` skill names `patch` for a `.map` edit.

**Out (do not do):**
- The map editors (1019, 1020).
- Any change to a script line.

Estimate: about 60 production lines, 40 test lines.

## Implementation steps

1. `cargo shuyi docs map_kind` and the engine's own `.map` kind in its
   tests, for the shape.
2. Register the kind; a test patches `assets-test/maps/test_small.map`
   and checks a comment and the edited value survive.
3. The `.dlg` check above, with its test.

## Acceptance criteria

- [x] `cargo shuyi patch` on a game `.map` edits one value and keeps the
  file's comments, seen in a test.
- [x] `patch` on a game `.dlg` either refuses or holds to the game's
  `.dlg` rules, seen in a test.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `crates/tools/src/game_tools/tests.rs`, a `.map` patch and a
  `.dlg` patch.

## Completion notes

- **`.map`:** the game's tools register its map kind with
  `Importers::kind_written_back`, not `map_kind`: the game's formats
  (`trpg_content::formats::register`) already register the map format, and
  `map_kind` then falls back to a kind that only reads. The writer is the
  game's own map format, so the kind reads and writes with the same
  terrains. `trpg_content::map` now makes `GameMap`, `FeatureDef`,
  `LootDef` and `text_format` public for it. Summary: `14×8, 5 features`.
- **`.dlg`: refused.** Before this ticket `patch` wrote a game script through
  the engine's `dialogue` kind (`DialogueFile<NoDirective>`), checked by the
  engine's rules only (tried on `assets-test/dialogue/test.dlg`: it read
  it and answered its value). The game's tools now replace that kind's
  format with one that reads no file, and register the game's
  `DialogueFile<Stage>` read-only: `import` reads a script as `dialogue`
  through the game's format, and `patch` refuses it as not RON. Refusing
  rather than writing through the game's checks keeps the dialogue-writing
  pause (AGENTS.md rule 3) out of reach of a tool.
- The `content-change` skill says how to patch a `.map` and that a `.dlg`
  is refused.

GDD: no system change.

Nothing for the playtest: tooling only, no change to the game.
