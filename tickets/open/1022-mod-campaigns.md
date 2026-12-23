---
id: "1022"
title: "Mod campaigns: a mod can add its own campaign, started from the title menu"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1013", "1015", "0054"]
nick_input: none
completed:
---

# 1022 — Mod campaigns

## Context

A campaign today is the game's one chain of chapters: `assets/data/new_game.ron`
(the starting roster and the first chapter) and `assets/chapters/*.ron`
(each chapter's scenes and battle), run by the flow screen (ADR-0035,
0801). A mod can already change these files (1012), but that **replaces**
the game's story. A chapter may also play on a world map (1007, done:
`world_map` in `assets/chapters/README.md`). Total conversions are the biggest thing modding
communities make (Fire Emblem ROM hacks, Battle for Wesnoth campaigns).

Only if 0054 allows mods to add stories. If Nick said no, close this ticket
with a note instead.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): a
mod's chapters may use a world map, and the save gains a defaulted field
instead of a new version.

## Nick input

None. Verified by tests and `cargo shuyi frame-png` pictures in the PR.
What is left to judge by playing (Nick plays the example mod's campaign
through) is on 1023's list, *For the next playtest after 1064*.

## Scope

**In:**
- A mod's manifest may declare campaigns: `campaigns: [(id, name,
  new_game: "path to its new_game.ron")]`; its chapters, battles and
  scenes come from the mod's files, and its own characters and items from
  the mod's tables, merged by id (1013).
- A mod's chapter may use `world_map: Some("<map>")` with a map file of the
  mod's own (`worldmaps/` in the mod). Where the army is on it is saved as
  the main game's is (`Campaign::world`).
- `Campaigns` (or `Mod campaigns`) on the title menu when any enabled mod
  declares one; picking one starts New Game with that campaign's first
  chapter and roster, using the normal mode screen and lead select.
- The campaign id is stored in the save, in the `Campaign`: a defaulted
  field, left out of the file for the main campaign, so `SAVE_VERSION`
  doesn't move and there is no migration (a save of another version is
  refused, ADR-0039). Loading
  a save of a mod campaign whose mod is off refuses with a message.
- Save slots: shared with the main game but labelled with the campaign's
  name (or kept apart, if 0054 or 0050 decided on separate slots for extra
  modes; follow that).

**Out (do not do):** mod campaigns on the web build; a new `SAVE_VERSION`.

## Implementation steps

1. Read ADR-0035, 0039, `crates/content/src/chapter.rs` (`new_campaign`),
   `crates/core/src/campaign*`, the flow and title screens, and 1015.
2. Teach `content` to load more than one new-game definition, keyed by
   campaign id (the game's own is `"main"`).
3. Thread the campaign id through `Campaign` and the flow screen. In
   `Campaign`, give it `#[serde(default, skip_serializing_if = ...)]` as
   `tutorial`, `lessons_done` and `world` have, and add it to the
   *Versions* note at the top of `crates/core/src/save.rs`. Check the flow
   for places that take the main game's world map for granted.
4. The title entry and a small list screen.
5. A two-chapter test campaign in a test mod: the first chapter linear, the
   second on a small test world map.

## Acceptance criteria

- [ ] With the test mod on, its campaign appears and plays chapter 1 into
      chapter 2 (Harness test).
- [ ] The test campaign's second chapter opens on its small test world map,
      and a save made there loads back to the same place (Harness test).
- [ ] Saving and loading a mod campaign keeps its id. A version 2 save
      without the field loads as the main campaign, a main campaign's save
      doesn't write the field, and the golden saves of
      `crates/core/tests/it/save_format.rs` are unchanged.
- [ ] With the mod off, the save refuses to load with the message (test).
- [ ] No hard-coded keys or literal screen text.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: campaign id in `Campaign` and the save.
- Integration: the test campaign through the flow screen.

## Completion notes
