---
id: "1013"
title: "Mods add and replace data entries by id instead of replacing whole tables"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1012"]
nick_input: none
completed:
---

# 1013 — Mods add and replace data entries by id

## Context

After 1012, a mod's `data/items.ron` replaces the game's whole items
table. Two mods that each add one sword would then cancel each other out,
and every mod would carry a copy of the whole table, which `LICENSE`
section 4b discourages ("the minimum excerpts of data files needed for the
Mod to work"). 1011's ADR decides that a mod's data tables **add and
replace entries by id**, and may remove ids.

The tables are `assets/data/*.ron` with `assets-private/content/data/*.ron`
laid over them, 25 file names in all, loaded from `load_embedded`
(`crates/content/src/lib.rs`): classes, items, skills, spells, arts,
characters, names, supports, tips, ai, terrain, palette, credits and the
rest. Some hold lists keyed by an `id` field (`items.ron` holds several,
beside a `rules` record), some are maps, some are one record
(`new_game.ron`, `keymap.ron`). Five load through `formats::table` and the
`DataTable` trait (`crates/content/src/formats.rs`: ai, arts, basic_shop,
items, skills); the others have a `load` of their own.

**The trap: one path has several copies that aren't mods.**

- 16 tables are in both `assets/data/` and the private content. The public
  one is a **stand-in** that the private one replaces whole (ADR-0117,
  ADR-0121).
- Five are also in `assets-test/data/` (camp, characters, lessons, names,
  supports). Their loaders add those entries through `bundle::test_part`
  (ADR-0057).
- A release bakes the content and `assets/` into one pack layer (ADR-0120).

Merging every copy would bring back an entry deleted from the private table
in a development build but not in the shipped one. So only a mod's copy is
ever merged.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the fold rule merges mods
only, and the code pointers are today's.

## Nick input

None.

## Scope

**In:**
- For each table in `assets/data/`, what its key is, written in the ADR's
  table (or a new section of `assets/data/README.md` if there is one; else
  create it) and used by the loader.
- Reading a table. **The base** is the one copy the game reads today: the
  first copy of `bundle.versions(path)` that isn't a mod's, plus `test_part`
  where the loader already adds it. **Over it**, only the mods' copies,
  lowest priority first, merged by key. The public stand-in is never merged
  under the private table. A mod file may hold a `remove: [...]`
  list of keys. A one-record file (`new_game.ron`, `keymap.ron`) is
  replaced whole.
- Errors name the mod and file (via `bundle::display_path`).

**Out (do not do):** merging `.map`, `.dlg`, images or sounds (they replace
whole files, per the ADR); id clashes between mods beyond what the ADR
says; the mods folder (1014).

## Implementation steps

1. Read 1011's ADR, ADR-0057, ADR-0117, ADR-0121, `formats.rs` and each
   table's `load` function. Estimate the change (AGENTS.md rule 10): past
   2,000 lines, split it with `write-ticket` first: the merge helper with
   the `DataTable` tables, then the other loaders.
2. Read every layer's copy of a path with the engine's
   `Bundle::versions(path)` (`LayerCopy`: layer, shown name, bytes,
   `text()`), and split them with 1012's helper: the mods' copies, and the
   first copy that isn't a mod's (the base). Ignore the rest. Don't use
   `Formats::load_versions`: it decodes every copy, the stand-in and the
   test files too. The copies come in the bundle's read order, so the
   mods' are walked in reverse (the lowest priority first).
   `bundle::file(path)` gives a mod's copy when a mod has the file, so a
   loader must not read its base with it, nor look up an error's line with
   it: look in the copy the entry came from. A layer over a pack read file
   by file can have a copy it can't read: `versions` is then empty; report
   it as a missing file, never merge without it.
3. In `formats.rs`, beside `DataTable` and `table`, add `load_merged<T, K>(path, key_of: fn(&T) -> K)`
   for list-shaped tables and a map version for map-shaped ones. A mod
   file is the same shape as the game's, plus an optional `remove` field;
   decide with the ADR whether a mod file wraps its entries
   (`(entries: [...], remove: [...])`) or uses the plain shape; document it.
4. Switch each table's `load` to the merged loader, one commit per few
   tables so a failure is easy to find. The cross-checks that already run
   after loading (`check_seals`, `check_spell_references`, ...) run on the
   merged tables unchanged, through `lib.rs`'s
   `checked(result, dep, check)`.
5. A test mod under `crates/content/tests/mods/` (not in `assets/`): one
   that adds an item, one that changes an existing item's might, one that
   removes a tip. Tests build `Layer`s from it with 1012's test helpers.

## Acceptance criteria

- [ ] Each table's merge key is documented.
- [ ] A mod that adds an entry, replaces an entry and removes an entry
      gives the expected merged table (integration tests per shape: list,
      map, single record).
- [ ] An id that is only in the `assets/` copy doesn't appear when a content
      layer has the same file, with and without a mod (test with hand-made
      layers).
- [ ] The same mod gives the same table on separate layers and on a packed
      single layer (test).
- [ ] The test files' entries are still added by `test_part` alone, and are
      absent inside `story_only` (test).
- [ ] Two mods changing the same entry: the later one wins (test).
- [ ] An error inside a mod's table names `mods/<id>/data/<file>.ron`
      (test).
- [ ] With no mods, every table loads exactly as before (the existing
      all-assets test passes unchanged).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `load_merged` on small hand-written RON.
- Integration: the test mods over the game's own tables, using only ids that
  the public stand-ins have too, so they pass on a fork.
- Property: merging the game's table with an empty mod gives the game's
  table.

## Completion notes
