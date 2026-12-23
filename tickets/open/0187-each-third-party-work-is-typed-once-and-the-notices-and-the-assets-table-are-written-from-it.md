---
id: "0187"
title: Each third-party work is typed once, and the notices and the assets table are written from it
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0187 — Each third-party work is typed once, and the notices and the assets table are written from it

## Context

From the friction sweep of 2026-11-17
([report](../../docs/research/friction-2026-11-17.md), bucket B3
"derive hand-kept copies", with 0258 and the 1237 amendment).

A third-party work (a music track, a sound, a font, a bought art pack)
is typed three or four times, then cross-checked by tests:

- `THIRD_PARTY_ASSETS.md`, the registry ADR-0013 requires: about 86 rows
  under *Shipped items*, columns Item, Source URL, Version, License,
  License file, Used for, Added by ticket.
- `assets/audio/audio.ron` (55 `source:` credits, each with `title`,
  `author`, `source`, `license` and a `note` that is the version) and
  `assets/data/credits.ron` (29 `source:` credits, 17 of them with
  `private` file lists for bought art, ADR-0051).
- `assets/NOTICES-game.txt` (370 lines, each work
  `Title / Author / Source / Version / License`), which `shuyi.ron`'s
  `notices.texts` puts in the web build's `NOTICES.txt` whole.
- Tests that keep them equal: `every_third_party_asset_has_a_credit`
  (`crates/content/src/credits.rs`, by source link) and
  `the_notices_name_the_games_works_and_license_texts`
  (`crates/tools/src/game_tools/tests.rs`).
- Tests that list the bought packs by name, so a new pack edits them:
  `the_embedded_file_loads_and_merges_with_the_audio_manifest`
  (`credits.rs`: 17 literal ids, then `covers` asserts by index) and the
  list of art titles in `crates/content/tests/it/private_assets.rs`.

(Counted 2026-12-22; count again when starting.)

#588 (0851, two music tracks) edited `THIRD_PARTY_ASSETS.md`,
`audio.ron`, `NOTICES-game.txt`, `import.py` and `shuyi.ron`. #718 and
#730 (one bought pack each) edited `THIRD_PARTY_ASSETS.md`,
`credits.ron`, `credits.rs` and `private_assets.rs`. Due again in the
open art, music and sound tickets (0862, 0866, 0028, 0742) and 1756, which
corrects the artists' names (either order: done first, this ticket saves
them the edits; done after, their rows are moved here with the rest).

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the command belongs
in `trpg-tools`, step 6's rule allows the shared tileset, the counts are
today's, and step 9 files the follow-up about what a package ships.

The engine already merges audio and file credits into one list
(`shuyi_assets::credits::merge`), and `shuyi web` writes `NOTICES.txt`
by copying the game's texts. The engine's ticket 2223 (open) will put the
credits in every build's `NOTICES.txt` and check that every third-party
file has a credit. It isn't waited on: this ticket generates the game's
files with a game-side command. 2223 adds a `files` list to each file
credit, so no field added here may be named `files`.

Not 0180's job, and 0180 not this one's: 0180 writes `shuyi.ron`'s
disclosure lists (`allowed_files`, `allowed_pack_entries`); this ticket
leaves `shuyi.ron` alone (`notices.texts` keeps naming
`assets/NOTICES-game.txt`). Either order with 0180: if it is done, reuse
its marker splice (`crates/tools/src/disclosure.rs`; in `trpg-tools`, since
`xtask` may not depend on a `trpg-*` crate, ADR-0129) for
the table; if not, write a small one here and 0180 may share it.

## Nick input

None. The credits screen, the notices and the registry say the same
things as before; only where they are typed changes.

## Scope

**In:**
- The fields the table and the notices need, added to the credit
  entries of `credits.ron` and `audio.ron` (and to the game's credit
  types in `trpg_content::credits` and `trpg_content::audio`).
- `cargo xtask notices` (writes) and `cargo xtask notices --check`
  (fails on a stale file): the whole of `assets/NOTICES-game.txt`, and
  the *Shipped items* table of `THIRD_PARTY_ASSETS.md` between marker
  comments.
- The two cross-check tests replaced by one test that runs the check.
- The id-list and title-list asserts replaced by generic checks.
- ADR-0013's registry clause amended (`write-adr`): the table is
  written from the credits.

**Out (do not do):**
- The prose of `THIRD_PARTY_ASSETS.md` (the policy, the bought art's
  purchase record): it stays hand-written, outside the markers.
- `assets-src/audio/import.py` (download links and checksums, not
  credits) and `shuyi.ron` (0180).
- The engine's `shuyi notices` or `shuyi_assets::credits` (engine 2223).
- Listing the bought and free art in the notices, and what a package ships
  (step 9's follow-up).
- Any license decision, a new work, or what the credits screen shows.
- `LICENSE` (Nick's call, AGENTS.md rule 6).

## Implementation steps

Expected size: about 200 production lines (the command and the
renderers), about 100 test lines, and the credit data moved from the table
into RON. That last part was 350 lines when the table had 60 rows; with
about 86 it is nearer 550, a guess. Measure it on ten rows first. Plan about
1,200 changed lines; past 2,000, split with `write-ticket`: the fields and
the moved rows first, the command and the tests second.

1. **Fields.** One table row is one *use* of a credited work: Terminus
   has two rows (the font and the test tileset's glyphs) and one credit.
   Add to each credit an optional `uses: [(item, version, license_file,
   used_for, tickets)]` list holding the table's columns as written
   today; Source URL and License come from the credit itself. A bought
   pack's `license_file` is the plain-text private path the table uses
   now (`private: library/...`). `audio.ron`'s `note` stays the notices'
   Version line. Keep `hidden: true` as it is.
2. **Move the rows.** Copy each of the table's rows into its credit's
   `uses`, matching by source link as `asset_sources()`
   (`credits.rs`) does. Several rows can share one link (ByteWright's *Pixel
   VFX* pack has three): each is one `uses` entry. A row with no credit today is a bug: stop
   and report it rather than inventing a credit.
3. **Command.** New module `crates/tools/src/notices.rs`, a `trpg-tools`
   command. Add `"notices"` to `FORWARDED` in `crates/xtask/src/lib.rs`, so
   that `cargo xtask notices` runs it (ADR-0129; a test in `trpg-tools`
   keeps that list and its commands equal). It loads both files through
   `trpg_content` (the merged list the credits screen reads) and
   renders: `assets/NOTICES-game.txt` whole, in today's layout and order
   (header, then one block per shipped work); the table between
   `<!-- generated by cargo xtask notices -->` and `<!-- end generated -->`
   in `THIRD_PARTY_ASSETS.md`, in today's row order (keep an explicit
   order field if the data's order differs). `--check` renders to memory
   and fails with the first differing line and the command to run.
4. **First run is a no-op.** The first write must leave both files byte
   for byte as they are, but for the two marker lines. Fix the data,
   not the renderer, where they differ.
5. **Tests.** Replace `every_third_party_asset_has_a_credit` and
   `the_notices_name_the_games_works_and_license_texts` with
   `the_notices_and_the_assets_table_are_what_xtask_notices_writes`
   (it runs `--check`, and lives in `trpg-tools`, which can read the
   content), keeping their license-text checks (every
   shipped row's text is in `notices.texts`).
6. **Generic bought-art checks.** In `credits.rs`, replace the `ids`
   list and the per-artist `covers` asserts with:
   - every credit with a `private` list is in `CreditGroup::Art`;
   - no two credits' `private` entries overlap (neither is a prefix of the
     other), which is what the `!covers` asserts were guarding;
   - except a file packed from several artists' work. Name those once, in a
     constant beside the check: `tilesets/tiny_tales.png` and
     `tilesets/tiny_tales.ron`, which seven credits list on purpose (1318).
     Each must be listed by at least two credits.

   In `crates/content/tests/it/private_assets.rs`, replace the title list
   with: every credit with `private` covers at least one bought file in
   the build, and `credits::uncredited` is empty (already there).
7. **Docs.** Rewrite the paragraphs of `THIRD_PARTY_ASSETS.md` before its
   first heading and the header comments of `credits.ron` and
   `NOTICES-game.txt` that say to edit three files: a new work is one
   credit entry, then `cargo xtask notices`. Amend ADR-0013's registry
   clause (*Enforcement*) and ADR-0051, which describes the 0808 check this
   replaces.
8. **Friction.** This is the third copy of one list, so run the
   `engine-friction` skill and add its row to `docs/engine/friction.md`
   (expected outcome: game-side structure now, engine 2223 as the
   follow-up). Measure with `cargo xtask code-lines` and `cargo xtask
   pr-size`.
9. **File one follow-up** (`write-ticket`), *the notices list the bought and
   free art, and packages stop shipping the internal registry*. Its facts:
   - `assets-src/package/README.txt` tells players that `NOTICES.txt` lists
     every third-party work, but it lists no bought or private art. The
     generator can add a section with title, author, source and license
     name: names only, no private path and no character's name.
   - Every package, the demo's and the web's included, ships
     `THIRD_PARTY_ASSETS.md` whole (`export.beside` in `shuyi.ron` and its
     editions), an internal record of about 63 KB.
   - The order matters. Shironejiya's terms want the site's name, its
     address and the no-reuse line in a text bundled with the game, and
     today that file is what carries them. The generated notices must hold
     them before the file leaves the package.
   - 0901's and 0881's lines about that file change with it.

## Acceptance criteria

- [ ] `cargo xtask notices` on the tree as merged changes nothing.
- [ ] Adding one music credit to `audio.ron` with a `uses` row and
      running the command updates both files with no hand edit;
      `the_notices_and_the_assets_table_are_what_xtask_notices_writes`
      fails until then.
- [ ] The literal id list in `credits.rs` and the list of art titles in
      `private_assets.rs` are gone.
- [ ] `cargo xtask notices` runs from `trpg-tools`, and xtask's test that it
      depends on no `trpg-*` content crate still passes.
- [ ] A new bought pack's credit needs no test edit.
- [ ] The follow-up of step 9 is filed.
- [ ] ADR-0013 is amended and `docs/engine/friction.md` has the row.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the renderers on a two-credit fixture (one with two uses, one
  hidden); the marker splice keeps the prose; the overlap check fails on
  `battlers/` against `battlers/guard.`, passes on a shared packed file that
  two credits list, and fails when only one lists it.
- Integration: the check test on the real files; the private test in
  `crates/content/tests/it/private_assets.rs` (runs with the checkout).

## Amended by the 2026-12-04 retro

From the [retro of PRs #846–#956](../../docs/research/retro-2026-12-04-prs-846-956.md).

More evidence for step 6 (T4): in the window, 5 art PRs edited the literal id list in `crates/content/src/credits.rs` (15 ids then) beside `credits.ron`: #847, #862, #879, #887 and #912. It is a sure conflict line for parallel art PRs, and an id inserted before position 4 breaks unrelated asserts.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
