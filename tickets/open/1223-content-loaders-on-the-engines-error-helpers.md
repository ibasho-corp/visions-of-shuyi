---
id: "1223"
title: "Content loaders on the engine's error helpers: one call to fetch a file, to report at an entry, to refuse a duplicate id"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#2247"]
nick_input: none
completed:
---

# 1223 — Content loaders on the engine's error helpers

## Context

From the game/engine boundary audit of 2026-11-03. Amended 2026-12-22 (full
audit): the loader list is today's, and the file fetch no longer waits for
the engine ([report](../../docs/research/2026-12-22-full-audit.md)). The
content crate hand-writes three error patterns the engine has, or now gets,
in one call, and drops the engine's problem codes on the way:

- **The fetch.** 16 loaders in `crates/content/src` build "file not found in
  asset bundle" with `ContentError::new` (so no `SH2003`): `ambience.rs`,
  `camp.rs`, `chapter.rs` (`load_new_game`), `character.rs`, `class.rs`,
  `element.rs`, `frames.rs`, `guide_picture.rs`, `lesson.rs`,
  `lettering.rs`, `playdate_palette.rs`, `spell.rs`, `support.rs`,
  `terrain.rs`, `tip.rs`, `title.rs`, about 6 lines each. `battler.rs` (its
  backdrops) does the same with other words ("file is missing or not valid
  UTF-8"), and `formats::load` builds it from `NOT_FOUND`. Two wrote the
  shared helper privately: `fn file` in `playdate_palette.rs` and the
  `embedded` closure in `frames.rs::load`. New tables keep copying the
  pattern, so grep again before starting (step 1).
- **The entry's line.** 12 closures or `Validator::err` bodies of
  `match line_of(source, &format!("id: \"{id}\"")) { Some(l) => e.at(l,
  None), None => e }`: two each in `art.rs`, `character.rs` and `skill.rs`,
  three in `spell.rs`, one each in `camp.rs`, `class.rs` and `terrain.rs`
  (and `item.rs`'s `err_at_item`). `character.rs` tries `"<id>"` alone when
  the first search finds nothing; it keeps that.
- **The duplicate id.** 12 duplicate checks with no `SH2009`:
  - six that insert into the table's map and say "duplicate … id": `art.rs`,
    `character.rs` (the characters), `class.rs`, `item.rs` (`items`),
    `skill.rs` and `spell.rs`;
  - three that say the same from a set of the ids seen: `character.rs` (the
    generics and the speakers) and `terrain.rs` (the terrains);
  - three with words of their own: `element.rs` (the states only),
    `guide_picture.rs` (the topic is its entry's id) and `camp.rs` ("the id
    is listed twice").
- **The light.** `battle::light_of` re-implements
  `shuyi_assets::grid_map::header_position` inline, beside
  `map::light_error`, which calls it; both build "is not a light; the
  lights are …".

[engine#2247](https://github.com/ibasho-corp/shuyi-engine/blob/main/tickets/open/2247-loader-errors-in-one-call-each.md)
adds `Bundle::source`, `ContentError::near` and an `Entries` helper with
`insert_unique`; it is still open. `ContentError::not_found` (which carries
`SH2003`) and `header_position` are already at the pin, so the fetch needs
nothing from engine#2247.

## Nick input

None. Every message and line stays the same; errors gain their codes,
and, once engine#2247 is in, a data file that isn't UTF-8 says so
(`SH2002`) where it said "not found". The one message that changes is
`battler.rs`'s for a missing backdrops file: it takes the shared words.

## Scope

**In:**
- **The fetch (not blocked; may be done first, in a PR of its own that
  leaves this ticket open and blocked).** `crates/content/src/bundle.rs`:
  `pub fn source(path: &str) -> Result<(String, Cow<'static, str>),
  Vec<ContentError>>`, the display name and the text, over `display_path`,
  `file` and `ContentError::not_found`. Every loader the grep finds calls it,
  and `battler.rs`. `guide_picture::attach` returns `ContentErrors`, so it
  needs `.map_err(ContentErrors)`. `fn file` in `playdate_palette.rs` and the
  closure in `frames.rs` go. `formats::load` uses `ContentError::not_found`.
- **The rest waits for engine#2247:** move the pin past its merge
  (`engine-change` skill §7, the `engine-pin` skill), unless an open
  `engine-pin` PR already has. `bundle::source`'s body then becomes
  `install().source(path)`; its callers don't change (if the engine's
  signature differs, only this function adapts).
- The 12 id-line sites and `item.rs`'s `err_at_item` on `Entries::err`
  (or `ContentError::near` where the source is another file's).
  `character.rs`'s fallback stays: `near` with `"<id>"` first, then `near`
  with `id: "<id>"`, which wins when it is found.
- The 12 duplicate checks, their messages and lines unchanged: the six maps on
  `Entries::insert_unique`, the three sets on `Entries::duplicate` (the
  speakers have no `id:` field, so theirs keeps the fallback line), and the
  three with other words through `Entries::err` or `near` with the code
  `DUPLICATE`.
- `battle::light_of` on `grid_map::header_position(&grid_map::header_lines(source), …)`,
  and one `not_a_light(field, light, lighting)` message builder shared
  with `map::light_error` (each keeps its own field label: `light:`,
  `look: light`).
- **Either order with 1186:** if 1186 is done, `battle::load_lights` and
  the chapter, battler and world map loaders are on the engine's folder
  loaders: make this ticket's changes where that code now is; if not,
  nothing to do (1186 keeps this ticket's calls as it moves the folder
  loops, and leaves the light check and the fetch here).
- **Either order with 1409** (which deletes `map::light_error` once
  engine#2290 is in): if 1409 is done, `light_error` is gone: move only
  `light_of` onto `grid_map::header_position` and keep its message where it
  is. If not, share `not_a_light`, and 1409 deletes `light_error`'s use of
  it.
- The `lib.rs` row of `docs/engine/boundary.md` says "moves with 1223 and
  1236": write this ticket's part as moved.

**Out (do not do):**
- Empty-id checks (their messages differ; they stay one line each).
- `battle.rs`'s enemy `id` "is already used" check, `item.rs`'s weapon
  kinds "listed twice", and `element.rs`'s terrain, reaction, tile, slow
  and pair checks, and `terrain.rs`'s "duplicate movement type": their keys
  aren't an entry's id.
- `lesson.rs`'s "the id is used twice": its errors name no line today.
- The folder loaders (1186).

## Implementation steps

1. **The list.** Run `grep -rn "file not found in asset bundle"
   crates/content/src` and take its hits outside tests as the list, whatever
   the Context says; add `battler.rs`.
2. **The fetch:** `bundle::source`, the loaders, then `formats::load`.
   Content tests green after. If engine#2247 isn't in yet, stop here, open
   the PR, and leave the rest of this ticket as it is.
3. **Pin**, then read engine#2247's API and `map.rs` (`check_lights`,
   `light_error`): the body of `bundle::source`; the id-line sites; the
   duplicate checks; `light_of`. Content tests green after each.
4. Drop `terrain.rs`'s `line_of` re-export if nothing uses it any more,
   and update its row in `docs/engine/boundary.md`.
5. **Measure** with `cargo xtask code-lines`: estimate about 25
   production lines added and 130 removed in all, of which the fetch is
   about 10 and 80.

## Acceptance criteria

- [ ] `grep -rn "file not found in asset bundle" crates/content/src`
      finds only tests.
- [ ] No loader has a fetch helper of its own (`fn file` in
      `playdate_palette.rs`, `embedded` in `frames.rs`).
- [ ] A missing data file's error has code `SH2003` (a test of
      `bundle::source`).
- [ ] After engine#2247: `shuyi-engine.rev` is at or past the commit that
      closed it; `grep -rn 'line_of(.*"id: ' crates/content/src` finds
      nothing; the errors for a duplicate class id, terrain id and
      speaker id have code `SH2009` (tests).
- [ ] The content tests' expected messages are unchanged, but for a missing
      backdrops file's (`font.rs`, `formats/tests.rs`, `lang/data_tests.rs` included).
- [ ] `light_of` has no line or column search of its own.
- [ ] This changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass, including
      `cargo xtask ticket-lint --check-engine`.

## Tests required

- Unit: the existing content tests; the code tests above, and one that
  `bundle::source` gives a file's display name and text.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
