---
id: "1528"
title: "`trpg-content`'s tests build with the `private-assets` feature alone"
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 1528 — `trpg-content`'s tests build with the `private-assets` feature alone

## Context

Found by the engine pin move of 2026-12-15, whose `engine-pin` skill
builds `cargo build -p trpg-content --features private-assets --tests`
before the pin PR opens: it fails, on `main` as well, with

```text
error[E0425]: cannot find value `DEMO_PRIVATE` in this scope
   --> crates\content\src\bundle.rs:362:44
```

`demo_layers` is compiled under `cfg(any(demo_edition, feature =
"demo-bundle", test))` and names `DEMO_PRIVATE` under `private-assets`,
but `DEMO_PRIVATE` is compiled only under `cfg(all(feature =
"private-assets", any(demo_edition, feature = "demo-bundle")))`: a test
build with `private-assets` and without `demo-bundle` has the function
and not the table (since 2026-11-12, ticket 0914). `--all-features`
does not build either, on another such mismatch:

```text
error[E0425]: cannot find function `content_layer` in this scope
   --> crates\content\src\bundle.rs:437:19
```

CI builds neither combination, which is why it is green.

## Nick input

None.

## Scope

**In:**
- Make the `cfg`s agree, so that every combination of `private-assets`
  and `demo-bundle` builds `trpg-content`'s tests, and so does
  `--all-features` (`content_layer` beside the Playdate's layer).
- A CI check or a gate that builds that combination, if a cheap one
  fits (else say why not in the PR).

**Out (do not do):**
- Any change to what the demo's bundle holds.

Estimate: about 5 production lines.

## Implementation steps

1. Fix the `cfg` of `DEMO_PRIVATE` (or of its use in `demo_layers`).
2. `cargo test -p trpg-content --features private-assets --no-run` and
   the same with `demo-bundle`.

## Acceptance criteria

- [x] `cargo build -p trpg-content --features private-assets --tests`
  and `cargo test -p trpg-content --all-features --no-run` build.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The build above; no new test.

## Completion notes

The `cfg`s in `crates/content/src/bundle.rs` now cover their users:

- `DEMO_PRIVATE` is also compiled under `test` (as `demo_layers` is).
- `content_layer` is also compiled under `playdate-bundle` and `test`
  (for `playdate_layers`), not only without `packed`.
- With `--all-features` (`packed` on) two tests named items a packed
  build lacks: `CONTENT` is now compiled under `test` (as `ASSETS` is),
  and `the_pack_layers_are_the_shipped_files_of_assets` is left out of a
  packed build, which has no `pack_layers` (it reads the pack).

Built: `cargo test -p trpg-content --no-run` with no features,
`private-assets`, `demo-bundle`, both, `packed` (clippy) and
`--all-features`, and `cargo build -p trpg-content --features
private-assets --tests`.

CI: the `private-assets` feature needs the bought art, which no PR gate
checks out (ADR-0040 §5); an empty `assets-private/game/` doesn't do
(the demo's cut list names art files and `build.rs` refuses it). The
`playtest-itch` workflow, on every push to `main`, has the art but built
only `--test it`; it now also builds the crate's tests with
`private-assets` alone and with `--all-features` (`--no-run`). A break
shows on `main` after the merge, not on the PR.

GDD: no system change.

Nothing for the playtest: a build fix, nothing a player sees.
