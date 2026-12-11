---
id: "1222"
title: "Portraits as the engine's picture set, with one list of the five expressions and one expression check"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 1222 — Portraits as the engine's picture set

## Context

The game/engine boundary audit of 2026-11-03 found
`crates/content/src/portrait.rs` (112 production lines) generic and
marked E in `docs/engine/boundary.md` (line 170) but never moved, and
its rule written three times:

- `REQUIRED_EXPRESSIONS` (`portrait.rs:27`) and `STANDARD_EXPRESSIONS`
  (`dialogue.rs:61`) are the same five words, kept equal only by a test
  (`dialogue/tests.rs:494`);
- "an expression is one of the portrait's, or a standard one without a
  portrait" is in `dialogue/rules.rs` (`expression_problem`, lines
  114–136) and `cinematic.rs` (`characters_problems`, lines 556–574).

[engine#2246](https://github.com/ibasho-corp/shuyi-engine/blob/main/tickets/open/2246-a-picture-set-named-pictures-per-id.md)
adds `shuyi_assets::picture_set` (`PictureSetDef`, `PictureSetRon`,
`PictureRules`, `PictureSet`, `NamedPicture`, `name_problem`). This
ticket puts the portraits on it (ADR-0043 stands: one sidecar per
character, its images by name).

## Nick input

None. Nothing a player sees changes.

## Scope

**In:**
- ~~The pin past engine#2246.~~ Done by the pin move of 2026-11-27 (`docs/engine/pins.md`).
- `portrait.rs` down to `PORTRAITS_DIR`, `FRAME_PX`, one `EXPRESSIONS`
  list, `RULES`, `pub type Portrait = PictureSet; pub type Expression =
  NamedPicture;`, `load_all` and one `expression_problem` worded for
  portraits; `STANDARD_EXPRESSIONS` goes (callers use `EXPRESSIONS`).
- `dialogue/rules.rs` and `cinematic.rs` call that one function; the
  cinematic's message takes the dialogue's wording, one per character.
- The sidecars' fields renamed to the engine's (`character` → `id`,
  `expressions` → `pictures`): `assets-test/portraits/*.ron`,
  `assets/portraits/*.ron` and its `README.md`, xtask's `sidecar_stub`
  (`crates/tools/src/portrait_import.rs`) and its tests, and the private
  repository's `game/portraits/*.ron` (11 files) with
  `cargo shuyi private-assets --pin` in this PR (`AGENTS.md`, *Bought
  art*).
- Field uses renamed (`.character` → `.id`, `.expressions` →
  `.pictures`; about 45 lines in `content`, `ui` and `xtask`).
- `docs/engine/boundary.md` line 170.
- **Either order with 1219:** if 1219 is done, drop `portrait.rs` from
  the line-170 row it left; if not, remove `portrait.rs` from that row
  here (1219 then removes `tileset/look.rs`).
- **Either order with 1233:** if 1233 is done, edit the portrait row as
  it left it; if not, edit line 170 as it stands (1233 keeps this
  ticket's wording).

**Out (do not do):**
- How a portrait is drawn (`crates/ui/src/portrait.rs`), the lead's two
  portraits (`PORTRAIT_MALE`, `PORTRAIT_FEMALE`), which expressions exist.

## Implementation steps

1. ~~**Pin** past engine#2246~~ (done by the pin move of 2026-11-27 (`docs/engine/pins.md`)); read its API.
2. `portrait.rs`: `RULES = PictureRules::new(&EXPRESSIONS, FRAME_PX)`;
   `load_all` is `bundle::load_each(PORTRAITS_DIR, "ron", |f|
   PictureSetDef::from_source(f.path, f.stem, f.text, &RULES)?.resolve(
   f.path, PORTRAITS_DIR, images, Some(bundle::install()), &RULES))`;
   `expression_problem(portraits: &[&Portrait], expression) ->
   Option<String>` words `name_problem(…, &EXPRESSIONS)` as
   `dialogue/rules.rs` does now. Delete `Sidecar`, `parse_portrait`,
   `check_image`; `tip.rs`'s test calls `from_source`/`resolve`.
3. `dialogue/rules.rs` and `cinematic.rs` on it; delete
   `STANDARD_EXPRESSIONS` and the equality test.
4. Register `PictureSetRon::new(RULES)` in `crates/content/src/formats.rs`.
5. Renames (above), private repository first.
6. `portrait/tests.rs`: delete what `engine#2246` tests (id, missing
   names, images, sizes, order); keep the embedded portraits loading,
   the five names, the 256 px frame, and one error coming back with the
   sidecar's file.
7. **Measure** with `cargo xtask code-lines`: estimate about 90
   production lines removed and 30 added; about 220 test lines removed.

## Acceptance criteria

- [x] `shuyi-engine.rev` is at or past the commit that closed engine#2246.
- [x] `grep -rn "STANDARD_EXPRESSIONS\|REQUIRED_EXPRESSIONS\|fn parse_portrait\|fn check_image" crates`
      finds nothing.
- [x] `grep -rn "character:\|expressions:" assets/portraits assets-test/portraits`
      finds nothing, and `assets-private.rev` is at the private repository's
      rename. *(By this change's pin file, ADR-0135: the merge folds it.)*
- [x] The dialogue tests of expressions pass with their messages
      unchanged; every portrait loads (the all-assets and private-assets
      tests).
- [ ] All gates in the `run-gates` skill pass, including
      `cargo xtask ticket-lint --check-engine`. *(All but two, neither this
      change's: `deny` fails on three new `serde_json` advisories,
      RUSTSEC-2026-0649, -0650 and -0659, with no lock file change here; and
      the private-assets README-shots test finds all nine shots stale, the
      title and key-bindings shots, which show no portrait, among them.)*

## Tests required

- Unit: the kept portrait tests; the dialogue and cinematic expression
  tests.
- Integration: the all-assets test and the private-assets tests.

## Completion notes

- `portrait.rs` is the engine's picture set: `EXPRESSIONS`, `FRAME_PX`,
  `RULES`, `Portrait = PictureSet`, `Expression = NamedPicture`,
  `load_all` (`from_source` then `resolve`) and one `expression_problem`
  over `name_problem`, worded as the dialogue check was. `Sidecar`,
  `parse_portrait`, `check_image`, `SIDECAR_EXTENSION`,
  `REQUIRED_EXPRESSIONS` and `dialogue::STANDARD_EXPRESSIONS` (with its
  equality test) are gone; the `engine-friction: engine#2246` markers
  went with them.
- The dialogue's `expression_problem` and the cinematic's characters
  shot call it. The cinematic's messages take the dialogue's wording and
  name one portrait per character (the lead's first that lacks the
  expression), as the ticket asked; its test expectations changed to
  match. The dialogue tests' messages are unchanged.
- `PictureSetRon::new(RULES)` is registered (`formats.rs`; the
  registry's listing test names it).
- Sidecar fields renamed to `id` / `pictures`: `assets/portraits`, its
  `README.md`, `assets-test/portraits`, xtask's `sidecar_stub` and its
  test, and the private repository's `game/portraits/*.ron` (15 files and the two test ones in `test/portraits`, 17 in all,
  not 11: more were added after the ticket was written).
- Field uses renamed across `content`, `ui`, `tools`, `playdate`;
  struct literals became `PictureSet::new` / `NamedPicture::new` (the
  engine's types are `#[non_exhaustive]`).
- `portrait/tests.rs` keeps the rules (five names, 256 px), the embedded
  portraits loading, and every error coming back with its sidecar's file.
- `docs/engine/boundary.md`: 1219 and 1233 were both done, so the
  `portrait.rs` row is the separate one 1233 left; it now says moved.

**Deviation:** the private rename lands by its own pin file
(`assets-private.d/t1222-portraits-picture-set.rev`, `cargo xtask
assets-pin --add`), not `private-assets --pin` and `assets-private.rev`:
ADR-0135 replaced that flow after this ticket was written. The game's
merge lands the private pull request and folds `assets-private.rev`.

Friction: estimate 30 added / 90 removed production lines; measured 57
added / 161 removed (1.9×, under 2×: 14 of the added are the `ui`
renames, the rest the wider check's wording).

Nothing for the playtest: no rule or look changes, only where the
portrait files are read and checked.
