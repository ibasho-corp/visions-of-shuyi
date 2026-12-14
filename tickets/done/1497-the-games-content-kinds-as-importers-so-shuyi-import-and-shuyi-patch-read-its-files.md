---
id: "1497"
title: "The game's content kinds as importers, so shuyi import and shuyi patch read its battles, world maps and tables"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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

- [x] `cargo shuyi import` on a battle file answers the game's battle kind.
- [x] A `patch` that makes a battle unreadable (a bad enemy `pos`) is
  refused with its line and writes nothing.
- [x] A good patch's `inverse` restores the file's bytes.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the three criteria above as tests of the tool program
  (`crates/tools/src/game_tools/tests.rs`).

## Completion notes

- `crates/tools/src/game_tools/importers.rs`: `Trpg::importers` is the
  engine's standard kinds with the game's formats registered over them
  (`trpg_content::formats::register`), plus five kinds: `battle`,
  `world map`, `skirmish pool`, `class table` and `item table` (the
  last already a format of the game's). Each is read by
  `trpg-content`'s loader of one file (`battle::from_source`,
  `worldmap::from_source`, a new `skirmish::from_source`,
  `class::from_source`, the item table's) against the game's other
  files, loaded once per run. A kind reads only a file of its folder
  (`battles/`, `worldmaps/`, `skirmishes/`; `data/classes.ron`), since
  a battle's id is its file's stem. Each answers a one-line summary
  (`battle: ch01 on Harrowby Ford, 6 player slots, 14 enemies, 0
  reinforcements`).
- Lines: many of the battle loader's problems carry no line (an enemy
  off its map is checked after the file is read). The importer places a
  problem with no line at the first line holding a piece its message
  quotes (`"brigand"`, `(99, 99)`), so `patch` answers it at its line.
- `content-change` 3.2: an agent edits a content RON file with MCP
  `patch` and `base`, keeps the `inverse`, then runs `cargo shuyi check`.
- Tests (`game_tools/tests.rs`): `import` reads the test battle as the
  battle kind and only that; a patch putting an enemy at `(99, 99)` is
  refused with lines and writes nothing; a good patch's `inverse`
  restores the bytes; the quoted-piece finder.
- Checked by hand on the real content: `cargo shuyi import` on
  `ch01.ron`, `act1` world map and pool, `classes.ron`, `items.ron`; a
  dry-run patch of `ch01.ron`'s first enemy to `(99, 99)` answers
  `ch01.ron:24: enemy 1: (99, 99) is outside the 24×16 map`.
- Deviation: the ticket said "pool"; the kind is called `skirmish pool`,
  the file's own word (`skirmishes/`).
- GDD: no system change (tooling).

### For the Act 1 playtest (1064)

Nothing for the playtest: tooling for agents, no change to the game.
