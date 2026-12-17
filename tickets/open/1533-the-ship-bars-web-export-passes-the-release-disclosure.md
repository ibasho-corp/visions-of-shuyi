---
id: "1533"
title: "The ship bar's web export passes the release's disclosure check"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1527"]
nick_input: none
completed:
---

# 1533 — The ship bar's web export passes the release's disclosure check

## Context

Ticket 1527 wrote `play.ron`'s ship bar. With
`dist/licenses/THIRD_PARTY_LICENSES.html` made first (as the release
workflow's `licenses` job makes it), its `web` part failed:

```
FAIL  web [SH2213]
      export web failed: [SH3012] the package breaks shuyi.ron's `disclosure`, and was removed (exposure-report.json lists all it held):
  visions-of-shuyi.wasm (the built program) is or names a path of disclosure.forbidden_paths
  visions-of-shuyi.wasm (the built program) holds disclosure.canaries[0]
  visions-of-shuyi.wasm (the built program) holds disclosure.canaries[1]
```

The engine's bar (`crates/cli/src/contract/verify/ship.rs`, `fn web`, at
the pin) exports the web build with `ExportInput::default()`: a debug
build, not `--release`. A debug build of this game embeds the test files
(`assets-test/`, ADR-0057), which `shuyi.ron`'s `disclosure` refuses in a
package, so the part fails though the release's own web package
(`cargo shuyi export web --release`) passes. Without the licenses page
first, the part fails earlier (`SH1002`, `export.beside`).

## Nick input

None.

## Scope

**In:**
- Make the part build what a release ships, by one of:
  1. an engine change: the bar's web export is a release export (or
     takes the game's export flags from `shuyi.ron` or a `ship:` field);
     or
  2. game-side, if one exists that doesn't weaken `disclosure` (never
     drop a canary or a forbidden path to pass it: AGENTS.md rule 5).
  The engine route follows `engine-change` and waits for Nick's OK.
- If the part then runs `wasm-opt`, the release workflow's `ship-bar` job
  sets up Binaryen (`./.github/actions/binaryen`) as the package job
  does. When every part of the bar passes, the `package` job waits on
  `ship-bar` too (`needs`), and `docs/releasing.md` step 4 says so.
  Locally, `wasm-opt` stalls on Nick's machine: say in
  `docs/releasing.md` how to run the bar without it (or that CI runs it).

**Out (do not do):**
- Any change to `disclosure`'s lists.
- The bar's other failing parts (1529–1532).

## Implementation steps

1. Read the engine's `fn web` and `ExportInput` at the pin.
2. Pick the route with the estimate (ADR-0092).
3. Run the release workflow by hand (`workflow_dispatch`, a dry run) and
   read the `ship-bar` job's `web` line.

## Acceptance criteria

- [ ] The release workflow's dry run reports `pass  web` in its
  `ship-bar` summary.
- [ ] `shuyi.ron`'s `disclosure` is unchanged.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the dry run's `ship-bar` job.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
