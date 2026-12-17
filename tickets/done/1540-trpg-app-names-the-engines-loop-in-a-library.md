---
id: "1540"
title: "`trpg-app` names the engine's loop in a library, so a debug rebuild after a change to `crates/app/src/` is faster"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-17
---

# 1540 — `trpg-app` names the engine's loop in a library, so a debug rebuild after a change to `crates/app/src/` is faster

## Context

Found by the pin move of 2026-12-17 (issue #1065), from engine ticket
4221 (engine PR #1035). The engine's `run_app<G: GameData>` and
everything under it (`App<G>`, the frame loop) is generic. Rust compiles
a generic function in the crate that first names it with concrete types,
so a binary that calls `run_app` compiles the whole loop again every time
that binary compiles. A new game made from the engine's template now has
`pub fn run()` in its `lib.rs`, and its binary calls that. In an
unoptimized build, rustc lets the binary reuse the library's copy. The
engine measured a rebuild after touching `main.rs` dropping from 2.15 s
to 1.33 s.

The game was not made from that template. `trpg-app` is a binary only:
`crates/app/src/main.rs` calls `shuyi_app::run_app(config(), start)`, so
every compile of `visions-of-shuyi` compiles the loop for `Shuyi`.
`crates/story-preview/src/main.rs` does the same for the writer's
preview. Nothing is broken; this ticket only adopts the faster layout.

The gain is narrow. A change in a library crate (`trpg-ui`, `trpg-core`,
`trpg-content`) also recompiles `trpg-app`'s new library, which then
compiles the loop just as the binary does today. The gain applies only
to edits of `crates/app/src/` itself (`main.rs`, `args.rs`,
`app_info.rs`). That folder had 28 commits since 2026-10-01, against 283
in `crates/ui/src/`. So the ticket measures first and keeps the change
only if it pays.

## Nick input

None.

## Scope

**In:**
- `crates/app/Cargo.toml` gains a `[lib]` (`path = "src/lib.rs"`,
  `name = "trpg_app"`) beside the `[[bin]]`. `src/lib.rs` holds a
  non-generic `pub fn run(config: shuyi_app::AppConfig, start: …)`, where
  `start` is the `Start<Shuyi>` that `trpg_ui::start::start` gives (look
  up the exact path with `cargo shuyi docs Start`). It calls
  `shuyi_app::run_app` and carries a comment citing engine 4221.
  `main.rs` keeps `config()`, `startup()` and the rest, and calls
  `trpg_app::run(config(), start)`.
- `trpg-story-preview`'s `main.rs` calls the same `trpg_app::run`, if its
  start is a `Start<Shuyi>` and depending on `trpg-app`'s library brings
  in no feature it must not have. Otherwise leave it as it is and say why
  in the Completion notes.
- Check that `cargo shuyi export` still builds the package's one program
  (ticket 1269) now that the package also has a library target, for
  Windows and the web. The Playdate front end (`crates/playdate`) is not
  touched.
- Measure (below). If touching `main.rs` gains under about 0.3 s on
  Nick's machine, revert the change and close the ticket with the
  numbers.

**Out (do not do):**
- Moving `config()` or `startup()` into the library: then `main.rs` has
  almost nothing left to edit and nothing is gained.
- Release builds: rustc doesn't share generics between crates in
  optimized builds, so they gain nothing.
- A compile-time budget in CI like the engine's.

## Implementation steps

1. Measure first: a debug build of `-p trpg-app`, then three timed
   rebuilds after touching `crates/app/src/main.rs`, and three after
   touching one file of `crates/ui/src/`. One cargo command at a time in
   the worktree.
2. Add `[lib]` and `src/lib.rs` with `run` (about 20 lines, comment
   included); switch `main.rs` to call it.
3. Switch `crates/story-preview/src/main.rs` if the conditions under
   **In** hold.
4. Run the same timings again. Keep the change or revert it by the
   0.3 s rule.
5. Build the release package with `cargo shuyi export` for Windows and
   check that it still holds the one program.

Expected size: about 20 production lines added, none removed.

## Acceptance criteria

- [x] `crates/app` has a `trpg_app` library whose `run` is the only place
  in the package that names `shuyi_app::run_app`, or the change is
  reverted and the Completion notes give the numbers that justified it.
- [x] The Completion notes list the six timings before and the six
  after (three after touching `main.rs`, three after touching a
  `crates/ui/src/` file).
- [x] `cargo shuyi export` for Windows still produces one program,
  `visions-of-shuyi`.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none new; the existing `crates/app/src/tests.rs` still pass.
- Property: none.
- Snapshot / integration: the build and `cargo shuyi verify` show the
  game starts as before.

## Completion notes

Kept: the change pays. `crates/app` has a `trpg_app` library
(`src/lib.rs`) whose `run(config, start: Start<Shuyi>)` is the only place
the game names `shuyi_app::run_app`; `visions-of-shuyi` and
`trpg-story-preview` both call it. The preview's start is a
`Start<Shuyi>` too and `trpg-app` has no default features, so depending
on its library brings the preview nothing new.

Deviation: `crates/app/build.rs` gained `cargo:rerun-if-changed=build.rs`.
Without it cargo reran the build script after any change in the package
(it had no `rerun-if-changed`) and then compiled the library as well as
the binary after an edit of `main.rs`, which made the first "after" runs
slower than before (7.2 to 8.0 s). The script only reads the target's
architecture, so running it once per target is all it needs.

Timings, debug `cargo build -p trpg-app`, one cargo at a time. The
machine was busy (another session's build held the CPU at 80 to 100 %
for the first measurements), so wall times are noisy; each run also
records the CPU seconds of the rustc and linker processes this cargo
spawned, which load disturbs less. The six asked for are runs 1 to 3;
eight were taken on each side for steadier medians.

| Touched | Before: wall (s) | Before: CPU (s) | After: wall (s) | After: CPU (s) |
| ------- | ---------------- | --------------- | --------------- | -------------- |
| `crates/app/src/main.rs` | 8.05, 5.63, 5.24, 6.80, 5.57, 5.11, 6.18, 8.81 | 1.94, 1.88, 1.94, 2.23, 1.97, 1.91, 1.84, 2.11 | 4.93, 3.88, 3.83, 4.67, 4.33, 3.86, 4.07, 4.24 | 1.47, 1.08, 0.97, 0.98, 1.08, 0.92, 0.86, 1.05 |
| `crates/ui/src/start.rs` | 7.96, 9.70, 7.29, 9.06, 11.22, 7.37, 7.22, 7.89 | 4.45, 4.86, 3.97, 4.88, 5.03, 3.98, 4.36, 3.70 | 7.91, 8.17, 8.45, 8.50, 6.51, 6.52, 6.02, 5.89 | 3.28, 4.25, 4.31, 4.64, 3.30, 3.41, 3.11, 2.89 |

Medians: touching `main.rs`, 5.9 s → 4.2 s wall and 1.94 s → 1.02 s
CPU (the binary's rustc went from about 0.8 s to 0.2 s); well past the
0.3 s bar. Touching `crates/ui/src/`: 7.9 s → 7.2 s wall, within the
noise, as the ticket expected. Most of each rebuild's wall time is
cargo, the disk and the linker (`ld` about 0.8 to 1.1 s), not rustc.

`cargo shuyi export windows --release` still packs one program,
`visions-of-shuyi`.

GDD: no system change.

Nothing for the playtest: build layout only, the game is unchanged.
