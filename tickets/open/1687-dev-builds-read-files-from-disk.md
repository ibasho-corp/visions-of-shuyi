---
id: "1687"
title: "Development builds read the game's files, and the bought art when asked, from disk instead of rebuilding"
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1687 — Development builds read the game's files, and the bought art when asked, from disk

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

**A data edit rebuilds the game.** `crates/content/build.rs` watches all of
`assets/`, `assets-test/` and `assets-private/content/` and embeds every
file in `trpg-content`. One changed number therefore recompiles
`trpg-content`, `trpg-ui`, `trpg-bots` and `trpg-tools`, and relinks,
before the next `cargo shuyi frame-png`, `run`, `scene` or MCP `start`.
`docs/engine/README.md` records 26 s for a warm `start` that had to
rebuild, and 3 s when nothing had changed. A one-line edit was not
timed. `references/live-tuning.md` (the `work-ticket` skill) says that
`run --watch` started again needs no rebuild; it does.

**The development tools show placeholder art.** The bought art is embedded
only with the `private-assets` feature. `cargo shuyi run --watch` and the
MCP session build without it, so live tuning with Nick and every session
picture show the public placeholders, not the look the game ships
(ADR-0038). Seeing the real art takes a second build of the same crates.

ADR-0124 already reads the folders from disk under `run --watch`, in place
of the embedded tables (`bundle::read_from_disk`, `Folder`, `embeds`).
This ticket builds on that.

## Nick input

None.

## Scope

**In:**
- A `disk-files` feature of `trpg-content`, passed on by `trpg-tools` and
  `trpg-app`. An unoptimized build with it embeds none of the game's
  files and reads the folders when it starts.
- It is on in the `shuyi` alias (`.cargo/config.toml`), in `shuyi.ron`'s
  `game` part, and in what a debug `cargo xtask` forwards to `trpg-tools`.
- An `--art` game option, and an environment variable for the window
  program, that lay the bought art from disk on top at run time.
- An ADR that amends ADR-0124, and the docs in step 7.

**Out (do not do):**
- A build with the `private-assets` or `packed` feature: it stays as it
  is today, whatever other features it has.
- `cargo test`, the exported programs, the web, the Playdate, the demo and
  the other editions, and the optimized builds (`--release`, the bench's
  profile): all stay embedded, and on placeholders unless they have
  `private-assets`.
- Making `run --watch` skip the rebuild. The engine starts that program
  without features. Engine 2270 (open) adds `disk-files` when the game's
  package has it; do nothing for it here beyond the feature in `trpg-app`.
- What reloads while the game runs (1691, blocked by this ticket).

**Either order:** 1270 (the engine's filtered folder reader replaces
`bundle::Folder`): keep one filter, `bundle::embeds`, whichever is first.
1637 (its part E narrows what `build.rs` watches): the embedded path keeps
its watch list.

**Expected size:** about 200 production lines, 200 of tests, plus docs.

## Implementation steps

1. **`crates/content/build.rs`.** Set a `disk_files` cfg (declare it with
   `rustc-check-cfg`) only when `CARGO_FEATURE_DISK_FILES` is set, the
   `OPT_LEVEL` variable is `0`, the target isn't `wasm32`,
   `SHUYI_CONTENT` is not set, and neither `CARGO_FEATURE_PRIVATE_ASSETS`
   nor `CARGO_FEATURE_PACKED` is. Those two keep today's build: else
   `--features private-assets` would lose the art, and the
   `--all-features` builds (`playtest-itch.yml`, the `engine-pin` skill)
   would mix the three. The engine also builds `shuyi.ron`'s `game`,
   with its features, for `cargo shuyi bench` (optimized, but with debug
   assertions on, so `debug_assertions` can't tell it apart) and for an
   edition's bake (`SHUYI_CONTENT`); both must stay embedded.
   With the cfg, write empty tables and print no `rerun-if-changed` for
   the game's folders. Keep the ones for the environment and the lists.
2. **`crates/content/src/bundle.rs`.** With the cfg, make the content,
   `assets/` and test layers from the folders, once per process (a
   `OnceLock`), filtered by `embeds`, in today's order and with today's
   private and test marks. The demo's table (`demo_layers`)
   can stay empty: only tests read it in these builds. The reader is a small `std::fs` walk
   into `Layer::owned`, compiled with `std` (steps 5 and 6 call it too);
   `shuyi-embed`'s walk is a build dependency, and `read_folder` is
   `shuyi-app`'s, which this crate can't use. Then:
   - the content layer is there when its folder is, as `build.rs` decides
     (today it is there when its table isn't empty);
   - `disk_folders` and `with_folders` still work under `run --watch`;
   - `pack_layers` gives the same files: `cargo shuyi export` bakes the
     pack in the running tool program;
   - a folder that can't be read stops the program with its path and the
     reason, never an empty game.
3. **The switches.** `disk-files = ["trpg-content/disk-files"]` in
   `trpg-tools` and `trpg-app`; the alias becomes
   `run -q -p trpg-tools --features disk-files -- shuyi`; `shuyi.ron`'s
   `game` gets `features: ["disk-files"]`; xtask's `forward_args` adds the
   feature to a build that is neither `--release` nor one with
   `private-assets`. All three must ask for the same features, or two
   builds replace each other.
4. **`cargo test -p trpg-content --all-features --no-run`** still builds,
   and its tables are full: the tests that compare them with the folders
   need no change.
5. **`--art`.** Add it to `OPTIONS` and `Start` in
   `crates/tools/src/game_tools.rs`. With it, the session reads a bundle
   of its own: `assets-private/game/` as the top layer, marked
   `private()`, and `assets-private/test/` just above the test files, as
   `story_layers` and `test_layers` place the embedded ones. Use
   `bundle::reading` for the start and for each picture, as
   `session_edited` does; `compare --art` lays its edit over that bundle.
   `--playdate --art` works the same way. With no checkout, say on stderr
   that placeholders are shown, and carry on.
6. **The window program.** In `crates/app/src/main.rs`'s
   `read_from_disk`, in a build with debug tools, a variable
   (`VISIONS_ART=1`) lays the same two layers before the first file is
   read, with `SHUYI_WATCH` set or not (today the function returns early
   without it). `with_folders` only replaces a layer the build has, so
   these two are added at their places. `run --watch` passes the
   environment on, so it works there today.
   The bought pictures are read once, not watched.
7. **The warning and the docs.** `cfg!(feature = "private-assets")` in
   `frame()` becomes a question to the bundle the picture was painted
   from. `BOUGHT_ART` and `NOTES` still say a screenshot may be committed;
   since ADR-0146 no picture of the game may, so say that. Update
   `live-tuning.md` (the wrong sentence, and the variable), AGENTS.md's
   *Bought art* line, `docs/engine/README.md`, and `work-ticket`'s and
   `ascii-art`'s picture commands; then run
   `pwsh -File scripts/sync-agent-skills.ps1`.
8. **Measure**, on the same machine, before and after: change one color in
   the palette file, then time `cargo shuyi frame-png`; and count the
   units (as 1495 did) the first `cargo shuyi` compiles after
   `cargo test --workspace --no-run`. If the second number grows by more
   than one edit saves, say so in the PR.

## Acceptance criteria

- [ ] After one file of `assets/` or the content is edited,
      `cargo shuyi frame-png` compiles nothing and shows the edit. The
      PR has the times before and after.
- [ ] After `cargo shuyi frame-png`, an MCP `start` and a debug
      `cargo xtask check-script` compile nothing.
- [ ] `cargo shuyi frame-png --battle ch01 --art out.png` shows the bought
      art without the `private-assets` feature, and warns about it.
- [ ] `cargo run -p trpg-tools --features private-assets -- frame-png …`
      still shows the bought art, with the `disk-files` feature or
      without it.
- [ ] `cargo shuyi bench`, `cargo shuyi web` and an edition's export embed
      their files as before; `cargo test --workspace` never turns the
      feature on.
- [ ] The ADR says which builds read from disk and why the content crate
      may read files in them, and amends ADR-0124.
- [ ] The ticket changes no game system (no GDD edit).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`trpg-content`): layers read from the folders hold exactly the
  embedded tables' files and bytes, in the same order and with the same
  marks, `pack_layers` included. Make the reader a function that every
  build compiles, so this runs in the normal test gate.
- Unit: a missing folder is an error naming it.
- Unit: a made-up folder laid as the art wins over the content and
  `assets/`, and its files are `is_private`.
- Unit (`trpg-tools`): `--art` is read as an option; the warning shows
  with an art layer and not without one.
- Unit (`xtask`): `forward_args` in debug, in release and with
  `private-assets`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
