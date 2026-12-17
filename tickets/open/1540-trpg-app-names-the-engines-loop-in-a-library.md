---
id: "1540"
title: "`trpg-app` names the engine's loop in a library, so a debug rebuild after a change to `crates/app/src/` is faster"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] `crates/app` has a `trpg_app` library whose `run` is the only place
  in the package that names `shuyi_app::run_app`, or the change is
  reverted and the Completion notes give the numbers that justified it.
- [ ] The Completion notes list the six timings before and the six
  after (three after touching `main.rs`, three after touching a
  `crates/ui/src/` file).
- [ ] `cargo shuyi export` for Windows still produces one program,
  `visions-of-shuyi`.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none new; the existing `crates/app/src/tests.rs` still pass.
- Property: none.
- Snapshot / integration: the build and `cargo shuyi verify` show the
  game starts as before.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
