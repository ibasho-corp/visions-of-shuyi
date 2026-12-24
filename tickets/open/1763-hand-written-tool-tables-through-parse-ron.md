---
id: "1763"
title: "A key written twice in the bots' and tools' hand-written tables is an error, as in the game's data"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1763 — A key written twice in the bots' and tools' hand-written tables is an error

## Context

Since the pin move to `d71b3ed3` (engine PR #1136, engine ticket 3857),
`shuyi_assets::ron::parse_ron` refuses a RON map that holds one key twice,
with the file, the line and the column of the second one (`SH2009`).
Before, the last value won and the first was lost without a word.

Everything in `crates/content` reads through `parse_ron`, so the game's
data has the check already. Four files that people edit by hand hold maps
and are read with `ron::from_str` instead, so there a repeat is still lost
silently:

| File | Read by | What a repeat would lose |
| --- | --- | --- |
| `crates/bots/personas.ron` | `personas_from_ron` (`crates/bots/src/persona.rs`) | a persona, or one of its weights |
| `crates/bots/targets.ron` | `Targets::from_ron` (`crates/bots/src/playtest.rs`) | a tier's or a persona's band, so a balance check that quietly isn't made |
| `assets-src/tilesets/tiny_tales.ron` | `read_mapping` (`crates/tools/src/tileset_import.rs`) | a terrain's, layer's, look's, moving tile's or recolor's entry |
| `voice/<language>/say.ron` (private) | `files::say` (`crates/tools/src/voice/files.rs`) | a word's spelling for the voice tool |

None of the four repeats a key today (searched on 2026-12-24), so this
only guards later edits. Their syntax errors also get the `file:line:col:`
form the game's data errors have.

Both crates already depend on `shuyi-assets`. Related tickets, either
order: 1207 (the engine's playtest command; it keeps the two bot files),
1021 (embeds them in the modkit), 1640 (the voice tool's checks) and 1649
(keeps the test `the_personas_keep_every_setting_and_weight`).

## Nick input

None. Nothing a player sees changes.

## Scope

**In:**
- The four readers above call `shuyi_assets::ron::parse_ron` with the
  file's name, and turn its `ContentError` into their `String` error.
- A test for each that a repeated key is refused.

**Out (do not do):**
- Files a program writes: `voice/<language>/sent.ron` and `voice.ron`,
  `crates/bots/wins/*.ron`, the play records, and the player's saves and
  settings (`crates/ui/src/save.rs`, `crates/ui/src/settings.rs`). They
  hold no repeat, and a save must keep loading as it does now.
- Hand-written files with no map: `crates/tools/src/act1_coverage/deferred.ron`
  and `assets-src/ui/pictures.ron`. A struct field written twice is
  already an error.
- Files the content reads through `parse_ron` too (the skirmish pools, the
  packed tileset, the battle backdrops).
- `shuyi.ron`: the engine's tools read it (engine ticket 3883).

## Implementation steps

Expected size: about 10 production lines changed and 45 test lines.

1. `personas_from_ron` and `Targets::from_ron`: read with
   `parse_ron("crates/bots/personas.ron", text)` and
   `parse_ron("crates/bots/targets.ron", text)`, with
   `.map_err(|e| e.to_string())`. Their own later checks keep the
   `personas: ` and `targets: ` prefixes.
2. `read_mapping`: `parse_ron(MAPPING_PATH, &text)`. Its error now has the
   line and column after the path, so the assertion in
   `crates/tools/src/tileset_import/tests.rs` that the error starts with
   `"assets-src/tilesets/tiny_tales.ron: "` becomes one on
   `"assets-src/tilesets/tiny_tales.ron:"`.
3. `files::say`: `parse_ron(SAY_FILE, source)`.
4. `ron` stays a dependency of both crates: other readers use it.

## Acceptance criteria

- [ ] `personas_from_ron`, `Targets::from_ron`, `read_mapping` and
      `files::say` call `parse_ron`, and none of them calls
      `ron::from_str`.
- [ ] For each of the four, a test writes one key twice, on two lines, and
      the error names the file, the second key's line and `written twice`.
      For the personas, one test repeats a persona and one a weight inside
      a persona.
- [ ] The committed `personas.ron`, `targets.ron` and
      `assets-src/tilesets/tiny_tales.ron` still load (the tests that read
      them pass).
- [ ] The ticket changes no game system, so no GDD part changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the repeated-key tests above, in `crates/bots/src/persona/tests.rs`,
  `crates/bots/src/playtest/tests.rs`,
  `crates/tools/src/tileset_import/tests.rs` and
  `crates/tools/src/voice/tests.rs`.
- Property, snapshot: none.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
