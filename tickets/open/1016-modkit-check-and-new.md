---
id: "1016"
title: "vos-modkit: check a mod and start a new one, outside the game"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1013", "1014"]
nick_input: none
completed:
---

# 1016 — `vos-modkit`: check a mod, start a new one

## Context

Modders need to know what's wrong with their mod without launching the
game and reading a log. The game already validates all content on load and
reports every error (`trpg_content::load_embedded`, ADR-0005). 1011's ADR
puts the modder's tools in a separate binary, `vos-modkit`, in a new
`crates/modkit` crate, shipped beside the game (never linked into it).

**The files it checks against.** The public `assets/` holds stand-ins; the
real battles, maps and tables are private content (ADR-0117). A modkit
built on the stand-ins would report false errors for any mod naming a real
id, and one that embeds the content would ship it a second time. So the
release modkit reads the game's own pack, `trpg-app.pack`, beside it, as
the game does (ADR-0120). The bought art is inside the game's program, not
in the pack (ADR-0040), so the modkit can't see it.

Amended 2026-12-22 (full audit): the tool reads the shipped pack, and
packaging follows `cargo shuyi export`.
Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- `crates/modkit` (package `trpg-modkit`, binary `vos-modkit`), depending
  on `trpg-content` and `trpg-core`, never on macroquad. `shuyi-app`
  brings macroquad in, so the modkit reads folders and the pack itself.
- A `packed` feature that turns on `trpg-content/packed`. The release
  modkit is built with it: it opens `bundle::PACK_FILE` beside its own
  program with `bundle::PACK_STAMP`, lays it in with `bundle::use_pack`,
  and refuses a missing pack or one of another version with a message
  saying so. A debug build embeds the files as every other build does.
- `vos-modkit check <mod folder> [more mods in load order]`: loads the game
  data with those mods layered on top (1012, 1013), prints every error with
  its file and line, exits non-zero on errors. Also checks the manifests
  and the order with the engine's `shuyi_assets::mods::resolve`
  (engine#2147, adopted by 1014).
- A mod naming a bought picture the modkit can't see gets a clear message
  (which path, and that the game's own art can't be checked here), not an
  error: it doesn't change the exit code.
- `vos-modkit new <id>`: makes a mod folder with a filled-in `mod.ron`, an
  empty `data/` and a README that links the modding guide (1023).
- Messages a non-programmer can act on: which file, which line, what was
  expected, and an example of a correct line where the loader has one.
- It prints only what 0054 allows. `check` and `new` give messages about the
  mod's own files and the ids they name, never the game's own entries or
  art. If 1011's ADR chose a `show <table> <id>` command (its step 2.11),
  build it here, within 0054's answer.
- The full game's Windows package ships `vos-modkit.exe` beside the game.

**Out (do not do):** a GUI; `playtest` (1021); Workshop upload (1024);
exporting any file of the game; the modkit in the demo, the web build or
the Linux and macOS packages.

## Implementation steps

1. Read 1011's ADR, 0054's answers, ADR-0120, `crates/content/src/lib.rs`,
   `bundle.rs` (`use_pack`, `PACK_STAMP`), `startup()` in
   `crates/app/src/main.rs`, and `crates/tools/src/check_script.rs` for the
   message style.
2. Add the crate to the workspace (`publish = false`, `license-file`, the
   workspace lints). Parse arguments by hand; add no dependency beyond what
   the ADR allows.
3. `check` lays in the pack (packed builds), reads the mod folders from
   disk, resolves the order, calls `install_mod_layers`, then
   `load_embedded`.
4. `new` writes the template files; refuse to overwrite.
5. Package it, for the full game on Windows only:
   - In `.github/workflows/release.yml`, on the Windows target before the
     export: build `-p trpg-modkit --release --features packed` **alone**
     (`packed` unifies across a workspace build, ADR-0120, *Consequences*)
     and copy the program to `dist/modkit/`. Keep the build machine's paths
     out of it, as the export does for the game's program.
   - `shuyi.ron`: list it in `export.beside` and in
     `disclosure.allowed_files`. `beside` has no per-target entry today.
     `optional: true` skips a missing file, which works if only the Windows
     job makes it. If that isn't enough, a per-target `beside` needs an
     engine change (Nick's OK first, the `engine-change` skill).
   - The demo's disclosure list must not gain it. The test in
     `crates/tools/src/game_tools/tests.rs` that holds the demo's list to
     the full game's needs this one exception.
   - `scripts/check-release-package.sh`: expect `vos-modkit.exe` in the
     Windows package (so a skipped file fails there), and run
     `no_assets_text` on it too.
   - After the export, run the packaged modkit's `check` on a test mod.

## Acceptance criteria

- [ ] `vos-modkit check` on a correct test mod exits 0 and prints "OK"
      (integration test running the binary with only std, or calling its
      `run(args)` function).
- [ ] On a broken test mod it exits non-zero and every message names the
      mod file and line (test).
- [ ] `check` passes on a mod that names an id only the real content has
      (in the packaged build, on a release dry run).
- [ ] A mod naming a bought picture gives the message and exits 0 (test).
- [ ] A pack of another version, or no pack, is refused with a message
      saying which (test).
- [ ] The packed binary embeds no content table: `no_assets_text` passes
      on it.
- [ ] `vos-modkit new demo` creates a mod that `check` accepts (test).
- [ ] The Windows package of the full game holds `vos-modkit.exe`; the
      demo, web, Linux and macOS packages don't (release dry run).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: argument parsing, the template, the pack's refusals.
- Integration: check and new on test mods under `crates/modkit/tests/`.

## Completion notes
