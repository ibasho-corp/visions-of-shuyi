---
id: "0142"
title: Check game replay golden values on x64 ARM64 and wasm32
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0142 — Game replay golden values across architectures

## Context

The 2026-11-01 audit found that engine PR #169 (2116), passed by game
#482, runs engine replay/asset golden tables across x64, ARM64 and wasm32.
Its fixtures do not execute `trpg-core`. This game's CI tests on host OSes
and builds its web and Playdate targets, but it has no shared game-state
golden table executed on the 32-bit wasm target. PR #497 removed floats
from AI scoring; that is useful but is not a cross-architecture replay
check. No existing desync is asserted here.

`crates/core/tests/it/replay.rs` already defines a small battle with
combat RNG, EXP, spells, terrain effects, triggers and a replay/save
script. Build on that fixture and the engine's stable `state_hash`, not
a new simulation or hash algorithm (ADR-0004, ADR-0007). The fixture has
no arts and an empty reaction table today (`setup` and `terrain` there),
so neither rule runs in it.

The engine has the table type to use: `shuyi_assets::golden::Golden` and
the `golden!` macro, behind the `golden` feature. A failed check names the
rows that moved and prints the new table. Its module doc says what belongs
in a table.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): use the
engine's golden table, cover arts and element reactions, and copy the
engine's `determinism` job. Engine 2116 is done and at the pin.

## Nick input

None. Automated checks only; no device, account, secret or check after
merge. This is validation infrastructure, independent of Act 1 content.

## Scope

**In:**
- A committed golden table of one representative game-rules replay: initial
  state and each command's resulting state hash, event hash and final
  outcome (including an explicit nonterminal outcome if that is the
  existing script's result).
- The same fixture and table executed natively on x64 and ARM64, and under
  Wasmtime using `wasm32-wasip1`, with no device backend linked.
- The shared script gains one attack with an art and one element reaction,
  and the test asserts that `Event::ArtUsed` and `Event::ElementReacted`
  both occurred, beside the paths it already covers.
- A deliberate wrong expected value demonstrating failure, and an explicit
  reviewed update procedure for intentional rules changes.

**Out (do not do):**
- Promising that this one fixture proves every game rule or AI choice.
- A golden table type or hash of the game's own.
- Content importing, baked packs, new public hashing APIs or benchmarks.
- Renderer/browser checks (0141), UI scenes (1202), bot record stamps
  (1195) and changes to gameplay. Each can land independently: this test
  constructs its existing rules fixture and does not read `PlayRecord`.

## Implementation steps

1. Read, at the pinned engine: `crates/assets/src/golden.rs`'s module doc,
   `examples/hello-grid/tests/golden.rs` and `ci.yml`'s `determinism` job.
   Then extend `replay.rs`: an `ArtDef` in `setup`'s `arts`
   (`trpg_core::testing::art` makes one) that a unit knows, and the
   smallest `ElementRules` with a row one of the script's fire or ice
   hits meets. `save_format.rs` uses the same fixture and must still pass.
2. Add `crates/core/tests/it/golden.rs` and its module in `it/main.rs`,
   following this repository's single integration-test program rule.
   Reuse `replay::setup(seed)` and `replay::script()` (make only necessary
   helpers `pub(super)`). Fix the seed in the fixture. Use the existing
   `shuyi_core::state_hash` for the serializable `BattleState` and events.
   Add `shuyi-assets` with the `golden` feature as a dev-dependency of
   `trpg-core` and read the table with `golden!`, from a file under
   `crates/core/tests/golden/` that starts as `{}`. Row names are
   zero-padded (`command 007 state`). The test has `golden` in its name.
   No runtime asset path, clock or device crate is added.
3. Check initial and per-command values with a command index in every
   failure. Keep the ordinary same-run replay/save tests too: a golden
   expectation tests stability across builds, not a replacement for them.
   An intentional hash change prints expected/actual and is reviewed as a
   rules or fixture change. The update is local: run the test, copy the
   table it prints between its markers into the file, and review the diff
   (or a small `xtask` command that does it). CI never writes the table.
4. Natively, the test runs in the existing `test` matrix: x64 on Windows
   and Linux, ARM64 on the macOS leg. A draft PR runs only the Linux leg,
   so ARM64 is checked once the PR is ready for review; say so where the
   test is documented. For wasm32, copy the engine's `determinism` job
   (`wasm32-wasip1`, its pinned `wasmtime` and its
   `CARGO_TARGET_WASM32_WASIP1_RUNNER`) and add it to `ci-result`.
   Print the actual target triple/architecture; a missing runner or skipped target cannot count as a pass. Only this pure-core test
   target runs under WASI, not the window/xtask workspace.
   First compile the entire `it` test program for WASI: a name filter
   selects tests to run, not modules or dev-dependencies to compile.
   Audit `proptest`'s current fork/timeout defaults and the integration
   harness against engine 2116's feature setup. Make scoped dev-feature
   or target-specific test-harness fixes where required; preserve native
   property-test coverage and do not skip the golden on a compile failure.
5. Change one expected hash in a disposable working copy, run the named
   test natively and under Wasmtime, record both nonzero results, then
   restore it. Document the local command and reviewed update procedure
   in the existing testing guide and `run-gates`.

Expected size: about 80–150 test lines, a small golden table and 40–80
workflow lines; under 900 changed lines including docs and ticket move.

## Acceptance criteria

- [ ] One checked-in fixture/table is used unchanged on x64, ARM64 and
      wasm32; initial state, every accepted command's state and events,
      and final outcome match. CI records the actual architecture.
- [ ] The fixture includes combat RNG, EXP, spells/terrain effects,
      triggers, one art attack and one element reaction; the test asserts
      those paths were exercised so an empty replay cannot pass.
- [ ] A wrong expected hash fails with the command index and values on
      native and Wasmtime runs; normal CI cannot regenerate expectations.
- [ ] Existing replay/save tests and the Playdate no-std build still
      pass. No device backend is linked into the WASI test target.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the same named golden test on all three architectures.
- Negative integration: the deliberate wrong-value check above; reuse
  the engine's hash function rather than testing a second hasher.
- Existing replay/save integration tests remain the behavioral reference.

## Completion notes

*(Filled in by the session that completes the ticket: fixture coverage,
actual target triples, failure proof and reviewed update instructions.)*
