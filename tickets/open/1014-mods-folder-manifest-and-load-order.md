---
id: "1014"
title: "The mods folder: find mods, read their manifests and load order, hand them to content"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1012", "engine#2147"]
nick_input: none
completed:
---

# 1014 — The mods folder, manifests and load order

## Context

1012 lets `trpg-content` take mod layers. Only `app` may touch files
(ADR-0004), so `app` finds the mods and hands them over before content
loads. 1011's ADR sets the manifest's fields, the folders and the order
file; where it differs from this ticket, follow the ADR.

**Finding, reading and ordering mods is the engine's: engine#2147** (in
[Shuyi Engine's tickets](https://github.com/ibasho-corp/shuyi-engine/tree/main/tickets)),
written under 1011's ADR. It plans two modules, whose final names are in
its completion notes:

- `shuyi_assets::mods` (pure): `ModManifest` read from a mod's `mod.ron`,
  `ModRules::new(game)` with a `compatible` hook, `resolve` (load order,
  requirements, conflicts) and `ModProblem`.
- `shuyi_app::mods` (native only): `ModFolders`, `find`,
  `enabled(storage, key)` and `load`, which gives the layers in load order
  (each named `mods/<id>`), the problems and the overlaps.

This ticket adopts it. The game writes no manifest type, parser, folder
scan or load order of its own.

**The player's folder.** On Windows the game's saves are in
`Documents\My Games\Visions of Shuyi` (ADR-0116, `DESKTOP_FOLDER` in
`crates/app/src/main.rs`). engine#2147's `ModFolders::standard` uses
`storage::data_dir`, which on Windows is the old `%APPDATA%\tactical-rpg`
folder the saves moved out of, so the game names its own folders.

Amended 2026-12-22 (full audit): rewritten as adopting engine#2147, with
the folder of ADR-0116.
Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- `crates/app/src/mods.rs` (native only): calls `shuyi_app::mods` with
  - the folders `mods/` beside the executable, then `mods/` in
    `storage::desktop_dir(STORAGE_NAME, DESKTOP_FOLDER)` (which is the
    system's data folder on macOS and Linux);
  - the enabled list from storage key `mods` (none enabled when missing);
  - `ModRules::new(<the game's version>)`, with the `compatible` rule
    1011's ADR sets;
  - the size limit per file 1011's ADR sets.
- The layers go to 1012's setter (`bundle::install_mod_layers`) in
  `startup()`, after the pack is laid in (`bundle::use_pack`, ADR-0120)
  and before anything reads a file. If 1012's setter takes paths and
  bytes, let it take the engine's ready `Layer`s, keeping its own checks.
  The demo edition takes no mods (1012 refuses them there), so it doesn't
  look for any.
- The problems go to `ui`, which keeps them for the Mods screen (1015),
  and to the log.

**Out (do not do):** the engine's half (engine#2147); merging tables by id
(1013); the mods screen (1015); zips; the web build, which starts unmodded
(`#[cfg(not(target_arch = "wasm32"))]`); Workshop (1024).

## Implementation steps

1. If the pin is older than engine#2147, move it with the `engine-pin`
   skill. Read 1011's ADR, engine#2147's completion notes, 1012's setter
   and `startup()` in `crates/app/src/main.rs`.
2. Write `crates/app/src/mods.rs`, the only file in `app` that knows the
   mods' folders and storage key.
3. Call it from `startup()` in the order above. A problem never stops the
   start: that mod is off for this launch.
4. Pass the problems to `ui` with what `app` already gives
   `trpg_ui::start::start`, into a field the title can read.
5. Add test mods under `crates/app/tests/mods/`: one that changes an
   item's name and one with a bad manifest. The order's own cases
   (requirements, conflicts, unknown ids) are the engine's tests.

Expected size: about 300 changed lines.

## Acceptance criteria

- [ ] A bad manifest disables only that mod, with a problem naming it, and
      the other test mod still loads (test).
- [ ] With the test mod enabled that changes an item's name, the game's
      loaded content shows the new name (integration test).
- [ ] The player's mods folder is beside the saves: a test compares it with
      `desktop_dir(STORAGE_NAME, DESKTOP_FOLDER)`.
- [ ] With no `mods` key in storage, the game loads exactly as before.
- [ ] The web build compiles and runs unmodded.
- [ ] No manifest type, manifest parser or load order in this repository.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the folders the game names; no `mods` key gives no layers.
- Integration: the test mods folder end to end. The bundle is installed
  once per process, so give it a test binary of its own.

## Completion notes
