---
id: "1497"
title: "The game's content kinds as importers, so shuyi import and shuyi patch read its battles, world maps and tables"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1497 — The game's content kinds as importers, so shuyi import and shuyi patch read its battles, world maps and tables

## Context

Found by the engine pin move of 2026-12-13 (`670e4f93` → `c9b95f1a`, issue #1012), reading engine PR #919 (engine ticket 3773).

The engine added `shuyi patch` and the MCP tool `patch`: RFC 6902 ops on
a data file, refused when the file's hash moved (`SH3021`) or when a kind
that read the file stops reading it, and answered with the inverse ops.
The kinds come from `Importers`: the engine's standard formats plus
`GameTools::importers`. The game's `GameTools`
(`crates/tools/src/game_tools.rs`, `impl GameTools for Trpg`) adds none,
so `patch` and `import` see the game's battle, world map, pool, class
and item files as plain RON: a patch that breaks a battle's enemy list
is accepted as long as it parses.

## Nick input

None.

## Scope

**In:**
- Override `importers` to register the game's content kinds, reading
  each through `trpg-content`'s per-file loaders and mapping their
  `ContentError` with its line; a one-line summary per kind for
  `import`'s answer.
- The `content-change` skill: an agent editing a content RON file uses
  MCP `patch` with `base`, then `cargo shuyi check` for the rules across
  files.

**Out (do not do):**
- Rules across files inside `patch`.
- `.map` and `.dlg` files (`patch` refuses them; engine follow-up 3783).

## Implementation steps

1. Read `cargo shuyi docs patch` and `cargo shuyi docs importers`.
2. Register the kinds (in `game_tools.rs` or a `game_tools/importers.rs`);
   expected size about 150 lines with tests.
3. Update `content-change`.

## Acceptance criteria

- [ ] `cargo shuyi import` on a battle file answers the game's battle kind.
- [ ] A `patch` that makes a battle unreadable (a bad enemy `pos`) is
  refused with its line and writes nothing.
- [ ] A good patch's `inverse` restores the file's bytes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the three criteria above as tests of the tool program
  (`crates/tools/src/game_tools/tests.rs`).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
