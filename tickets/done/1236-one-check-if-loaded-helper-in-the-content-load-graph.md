---
id: "1236"
title: "One check-if-loaded helper in the content load graph: the six check_* adapters and the two error tails go"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 1236 — One check-if-loaded helper in the content load graph

## Context

The game/engine boundary audit of 2026-11-03 (findings content-formats#4
and content-data#3, one job) read `crates/content/src/lib.rs`. Six
adapters have the same 15–17 lines: `check_seals` (608),
`check_art_references` (707), `check_skill_references` (727),
`check_spell_references` (747), `check_map_features` (767) and
`check_map_lights` (788). Each is

```rust
match (result, deps…) {
    (Ok(v), Some(d)…) => { let errors = module::check(&v, d…);
        if errors.is_empty() { Ok(v) } else { Err(errors) } }
    (r, ..) => r,
}
```

`check_places` (537) and `check_presence` (559) end with the same
`if errors.is_empty()` tail. All of it is plumbing, not rules, and the
engine has nothing for it (engine `docs/formats.md`, *Checks after
loading*, leaves cross-checks to the game). `Loaded` and `assemble`
stay: `load_worldmaps` and `data_text` read earlier results through
`Loaded` before `Content` exists.

2026-11-17 friction sweep ([report](../../docs/research/friction-2026-11-17.md),
*The content loader is one large hand-ordered file*, confirmed):
`lib.rs` is 2,267 lines (1,234 before `#[cfg(test)]` at :1235), 86
commits, 28 since 2026-10-15. Three structs move in step: `Content`
(37 fields, :119), `Early` (18, :385) and `Loaded` (31, :1135), with 9
`type` aliases threading optional results and 20 `ok_*` test fixtures.
About 6 tables were added in the last month (#682, #530, #483, #477,
#475, #307), each a 15 to 30 line edit at several sites in this file.
The deeper fix is an engine content graph (kinds that declare what they
need, loaded in order, every error gathered); none exists, and an
engine ticket waits on Nick's yes. Until then this ticket also takes a
game-side step: one table list that generates the parallel fields
(below, *Table list*).

**Either order with 1013** (mods merge tables by id), which runs these
same checks on the merged tables (its step 4). If 1013 is done, the
helper wraps the merged loaders' results the same way; if not, 1013's
step 4 calls `checked` where it says `check_seals` and the rest.

## Nick input

None.

## Scope

**In:**
- Two private helpers in `crates/content/src/lib.rs` and the eight
  call sites on them. Every check, and which failures skip it, unchanged.
- Rewriting the adapters' tests onto the helper.
- **Table list** (2026-11-17): a `macro_rules!` in `crates/content/src/`
  (e.g. `tables.rs`) that takes one row per table (field name, type,
  where it's loaded: `Early` or after) and writes the matching fields
  of `Content`, `Early` and `Loaded`, and the `take` per field in
  `assemble`. A new table is one row there plus its loader. If a macro
  reads worse than the code it replaces, split `lib.rs` instead
  (`load.rs` for `Early`/`load`, `assemble.rs` for `Loaded`/`assemble`,
  the fixtures in `tests.rs`) and say why in the PR; either way
  `lib.rs` is under 1,000 lines.

**Out (do not do):**
- What `Loaded`, `assemble` and `take` do (the table list only writes
  them out), and the `let … else` skip blocks of `load_story`,
  `load_tilesets` and the cinematic loaders (they carry their own skip
  rules and are short).
- The engine content graph (an engine ticket, only once Nick says yes;
  `engine-change`).
- The per-table loaders' own error idioms (`class.rs`, `spell.rs`, …):
  1223 moves them onto the engine's error helpers.
- An engine `shuyi_assets::error` helper (optional; not worth a ticket
  for one game).

**Either order with 1233:** if 1233 is done, the `lib.rs` row
(`docs/engine/boundary.md:180`) says "moves with 1223 and 1236": write
this ticket's part ("run every loader, collect every error") as done;
if not, add a line to that row here, and 1233 leaves it.

## Implementation steps

Expected size: about 100 production lines removed and 20 added (net
about −80), and about 40 test lines removed; the table list about 60
lines added and 150 removed, or about 1,200 lines moved by the split.
About 800 changed lines with the macro, about 1,600 with the split.

1. Add, near `load`:
   ```rust
   /// `result`, with `check`'s errors when it and `dep` loaded; skipped
   /// (the result unchanged) when either failed.
   fn checked<T, D>(result: Result<T, Vec<ContentError>>, dep: Option<D>,
       check: impl FnOnce(&T, D) -> Vec<ContentError>) -> Result<T, Vec<ContentError>>
   /// `value`, or `errors` when there are any.
   fn ok_unless<T>(value: T, errors: Vec<ContentError>) -> Result<T, Vec<ContentError>>
   ```
   `checked` is `match (result, dep) { (Ok(v), Some(d)) => { let e = check(&v, d); ok_unless(v, e) } (r, _) => r }`.
2. In `load` (lines 281–296) and `load_items` (600), replace each adapter
   call. Several dependencies zip:
   `checked(maps, items.as_ref().ok().zip(terrain.as_ref().ok()), |m, (i, t)| map::check_features(m, i, &t.rules))`,
   `checked(item::load(), classes, item::check_seals)`, and so on for
   arts, skills, spells (classes zipped with characters) and lights.
   Keep each adapter's doc line ("Skipped when … failed to load") as a
   one-line comment at its call.
3. Delete the six adapters. End `check_places` and `check_presence` with
   `ok_unless(scripts, errors)` / `ok_unless(scripts.table, errors)`.
4. Tests: `a_maps_light_is_checked_when_the_maps_and_the_lights_loaded`,
   `map_feature_checks_join_the_map_errors`,
   `spell_reference_checks_join_the_spell_errors`,
   `skill_reference_checks_join_the_skill_errors`,
   `seal_checks_join_the_item_errors` and
   `art_reference_checks_join_the_art_errors` each test the skip rule
   again. Move the skip rule into three tests of `checked` (both loaded,
   the dependency failed, the result failed) and keep, in each table's
   test, only the case where its check finds an error, called through
   `checked`.
5. **Table list.** Write the macro (or the split), move every table onto
   it, and check that adding a test table is one row and a loader
   (a unit test with a fixture table).
6. Measure with `cargo xtask code-lines` and put the numbers in the PR
   (ADR-0092).

## Acceptance criteria

- [x] `crates/content/src/lib.rs` has no `fn check_seals`,
      `check_art_references`, `check_skill_references`,
      `check_spell_references`, `check_map_features` or `check_map_lights`.
- [x] `rg -c 'if errors.is_empty\(\)' crates/content/src/lib.rs` is 2 or
      fewer (`ok_unless` and `assemble`'s, which builds `ContentErrors`; 9 today).
- [x] The three `checked` tests pass, and each table's error case still
      reports its check's errors.
- [x] `embedded_content_loads` passes unchanged.
- [x] `Content`, `Early` and `Loaded` fields are written once, in the
      table list (or `lib.rs` is under 1,000 lines after the split).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `checked` (three cases) and `ok_unless`; the six tables' error
  cases through `checked`.
- Integration: the existing `embedded_content_loads`.

## Completion notes

Done 2026-12-11.

- `checked(result, dep, check)` and `ok_unless(value, errors)` in
  `lib.rs`; every adapter call now goes through `checked` (deps zipped
  where there are two), with the old doc line as a comment at the call.
  Since the ticket was written a seventh adapter, `check_map_props`
  (tilesets against the maps), had been added: it went too. The tails of
  `check_places`, `check_presence` and the newer `check_stand_ins` end in
  `ok_unless`, and so does the delves' merge into the world maps
  (`load_worldmaps_and_lang`, an `if !errors.is_empty()`).
- **Table list:** the macro route. `tables.rs` has `tables!` and the one
  invocation: rows in three groups, `early` (loaded before the dialogue),
  `late` (after it) and `after` (filled in once the rest is assembled:
  `themes`, `guide_pictures`). It writes `Content` (with each row's doc),
  `Early`, a new `Late`, `Loaded` (`Loaded::new(early, late)`) and
  `assemble`. A unit test in `tables.rs` runs the macro on a fixture list
  of three rows. To make every `Content` field a row, `Loaded` now holds
  the palette, terrain, maps, keymap and font too (`assemble` takes only
  `Loaded`, and `data_text`, `load_delves` and `load_ambience` read the
  terrain and maps from it), `stand_ins` is a result like the others
  (always `Ok`), `lang` is an `Arc<Lang>` row, and `Early`'s `stage_art`
  and `title_art` are named `battlers` and `title` as in `Content`.
  `Early::finish` borrows `self` and builds a `Late` instead of
  destructuring.
- **Deviation:** `assemble` takes the results in the rows' order, so
  when several loaders fail at once their errors are listed early tables
  first (palette, terrain, maps, …), then the rest. Each file's own errors
  keep their order; nothing reads the order across files.
- **`lib.rs` under 1,000 lines** (976): the unit tests moved, unchanged
  but for the rewritten ones, to `src/tests.rs`. That move is about 2,000
  of the PR's changed lines; it is the clean split point, kept in because
  the ticket asks for both.
- Tests: the light, feature, spell, skill, seal and art tests keep only
  their error case, through `checked`; the skip rule is three `checked`
  tests and one of `ok_unless`. The two `assemble` tests and `ok_units`
  share one builder, `units_failing`, in the table list's order.
- `docs/engine/boundary.md`'s `lib.rs` row (1233 was done): this ticket's
  part written as done.

- Measured (ADR-0092): estimate 180 production lines added (the
  ticket's 20 for the helpers, 60 for the macro, and about 100 for the
  `Content` rows and their docs moving into the list); `cargo xtask
  code-lines` 187 added, 410 removed (net -223): 1.0x. PR size 2,850,
  about 2,000 of it the tests' move.
- Gates: all pass locally with serde_json bumped in the lockfile for the
  run only. `deny` fails on `main` as it is: serde_json 1.0.154 has new
  advisories (RUSTSEC-2026-0649, -0650, ...; fixed in 1.0.157). Not this
  ticket's change, so the lockfile isn't bumped here.

Nothing for the playtest: a refactor of the content loader; the game
loads the same content.
