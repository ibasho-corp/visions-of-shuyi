---
id: "1526"
title: "`shuyi patch` edits the game's `.map` files by their value, and checks its `.dlg` files by the game's rules"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] `cargo shuyi patch` on a game `.map` edits one value and keeps the
  file's comments, seen in a test.
- [ ] `patch` on a game `.dlg` either refuses or holds to the game's
  `.dlg` rules, seen in a test.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `crates/tools/src/game_tools/tests.rs`, a `.map` patch and a
  `.dlg` patch.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
