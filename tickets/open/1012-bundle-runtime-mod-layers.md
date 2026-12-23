---
id: "1012"
title: "Content reads mod files: runtime layers in the asset bundle"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1011"]
nick_input: none
completed:
---

# 1012 — Content reads mod files: runtime layers in the asset bundle

## Context

1011's ADR decides how mods are layered over the game's files. This ticket
builds the part inside `trpg-content`: the bundle takes extra layers at
runtime, from bytes `app` hands it, without `content` doing any file I/O
(ADR-0004). It does **not** read a mods folder (1014) or merge data tables
entry by entry (1013): a mod file here simply replaces the file at the same
path, like the bought art and the private content do today (ADR-0040,
ADR-0117).

**The layers are the engine's: engine#2207 is done and in the game's pin**
(`Layer::owned`, which `bundle.rs` already calls).
Since the carve (1103) the bundle's layering is Shuyi Engine's: a
`Bundle` of `Layer`s read in order, installed once, with `&'static`
reads. `crates/content/src/bundle.rs` gives it the game's layers
(`layers()`), installs them (`install()`) and keeps the functions every
loader calls (`file`, `bytes`, `files_in`, `files_under`, `display_path`).
`Layer::owned(name, files)` makes a layer of files handed in at run time:
kept for the program's life, its paths checked, shown under its own name.
This ticket is the game's half: putting mod layers in the game's bundle, in
order.

**The order, first one read first:** mods (the last enabled first), bought
art, private content, `assets/` or the pack (ADR-0120), test files. The demo
edition (`demo_layers`) and the Playdate (`playdate_layers`) have lists of
their own.

The defaults below are 1011's; if the ADR chose otherwise, follow it.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the engine's part is
done, the layer order is today's, and the packed build, the demo and the
Playdate have an answer.

## Nick input

None.

## Scope

**In:**
- `pub fn install_mod_layers(layers: Vec<ModLayer>) -> Result<(), ...>`
  in `trpg_content::bundle`: called at most once, before the first read;
  later calls are an error. Mod layers go in front of all the others in
  `layers()`, in the order above, so a packed build takes them too.
- **The demo edition and the Playdate take no mods**, unless 0054 or 1011
  says otherwise: `install_mod_layers` returns an error there.
- Each mod is an engine#2207 layer shown as `mods/<id>`, so a path read
  from a mod shows as `mods/<id>/<path>` in `display_path` and every load
  error already names the mod.
- Every existing function sees the mod layers.
- A helper that says whether a `LayerCopy` (`Bundle::versions`) comes from a
  mod, by its layer's name: 1013 merges only those.

**Out (do not do):** any engine change; reading files from
disk (1014); merging tables by entry (1013); the mods screen (1015);
scripts (1017).

## Implementation steps

1. Read ADR-0004, ADR-0005, ADR-0040, ADR-0117, ADR-0120, 1011's ADR and
   `bundle.rs` with its tests.
2. `ModLayer { id: String, files: BTreeMap<String, Vec<u8>> }` (paths
   relative to the mod root, `/`-separated) becomes the engine's run-time
   layer named `mods/<id>`. The engine refuses bad paths (absolute, `..`,
   backslashes); the game also refuses empty files under `data/`, with a
   clear error naming the mod and the path.
3. `install_mod_layers` keeps the mod layers in a `OnceLock` that `layers()`
   reads, as `DISK` and `read_from_disk` do in the same file. Unlike that
   one, which ignores a second call, it returns an error on a second call
   and once the bundle is installed (the engine's `bundle::installed()`).
4. `layers()` returns early when folders are read from disk (`DISK`): put
   the mods in front on that path too. `pack_layers()` (what a release
   bakes) never has them.
5. Tests can't install a global layer and then un-install it, so test
   the order on bundles built by hand (`Bundle::new` over hand-made
   run-time layers and an embedded one), and the once-only rule in a way
   that doesn't touch the global in other tests.

## Acceptance criteria

- [ ] A mod's file replaces an embedded file at the same path, and a
      mod-only file is added (unit tests on reads and listings).
- [ ] The last of two mods wins for a path both have (unit test).
- [ ] `display_path` shows `mods/<id>/...` for a file read from a mod
      (unit test).
- [ ] A mod's file wins over the pack's copy in a packed build (unit test,
      beside `a_packed_build_reads_the_pack_it_was_given`).
- [ ] The demo edition refuses mod layers with an error (test).
- [ ] The helper is true for a mod's copy and false for each of the game's
      own layers (unit test).
- [ ] A second `install_mod_layers` call, or one after the first read,
      returns an error (unit test in a separate test binary, or a
      documented `#[ignore]`-free approach that doesn't touch the global
      in other tests).
- [ ] Empty files under `data/` are refused with the mod id and path in
      the message (unit tests).
- [ ] Without mods, every existing test passes unchanged.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the game's layer order with mod layers, on separate layers and on a
  pack; the game's own path rule; the helper. (That a listing is sorted,
  once each and agrees with a read is the engine's own property test.)

## Completion notes
