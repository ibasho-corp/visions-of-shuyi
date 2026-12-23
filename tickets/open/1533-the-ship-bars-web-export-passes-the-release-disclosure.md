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

No game-side way exists: `fn web` takes nothing from the game but its
project. Ticket 1532 needs a second small field in the same engine file, so
both are asked for in **one** engine request: one OK from Nick, one engine
PR, one pin move.

What the bar costs today (dry run 50153407831, 2026-12-17): `ship-bar` took
4 min 35 s with the web part failing early; the web package job, which does
the release web export, took 9 min 22 s. The packages start beside
`ship-bar` today. Once they wait on it, every release takes longer by the
bar's whole time, with a second release web export in it.

Amended 2026-12-22 (full audit): the engine route only, the wait as its own
step, the times ([report](../../docs/research/2026-12-22-full-audit.md)). *Proposal for Nick:* merge 1532
into this ticket.

## Nick input

No design question. The engine change waits for his OK (below).

## Scope

**In:**
- **The engine's half:** the part builds what a release ships. Needs an
  engine change (Nick's OK first, the `engine-change` skill): the bar's web
  export can be a release export, by a `ship:` field or by default. Ask for
  it in one request with 1532's field. Once the engine ticket exists, its
  `engine#NNNN` goes in this ticket's `blocked_by` and `status` becomes
  `blocked`.
- **The game's half**, once the pin has it: the line in `play.ron`'s
  `ship:`, if it is a field.
- If the part then runs `wasm-opt`, the release workflow's `ship-bar` job
  sets up Binaryen (`./.github/actions/binaryen`) as the package job
  does. Locally, `wasm-opt` stalls on Nick's machine: say in
  `docs/releasing.md` how to run the bar without it (or that CI runs it).
- **The release waits on the bar.** Whichever of 1529, 1531, 1532 and 1533
  lands last makes the `package` job wait on `ship-bar` (`needs`, in
  `.github/workflows/release.yml`), and `docs/releasing.md` step 4 says so
  in place of "No package waits on it". If this ticket isn't the last, move
  this bullet to one that is still open.
- `docs/releasing.md` step 4's count and ticket list, which are old (it
  says six of thirteen and 1529–1533): seven of thirteen held on
  2026-12-17, with 1529, 1531, 1532 and 1533 open. Write what holds when
  this ticket lands.

**Out (do not do):**
- Any change to `disclosure`'s lists: never drop a canary or a forbidden
  path to pass (AGENTS.md rule 5).
- The bar's other failing parts (1529, 1531, 1532).

## Implementation steps

1. Read the engine's `fn web`, `struct Ship` and `ExportInput` at the pin.
   If the bar can already do a release export, go to step 3.
2. Ask Nick for the engine change, together with 1532's; stop here until
   the pin has it.
3. Make the game's half and the workflow's. Run the release workflow by
   hand (`workflow_dispatch`, a dry run) and read the `ship-bar` job's `web` line. Record the job's new time and the
   whole run's in the Completion notes.

## Acceptance criteria

- [ ] The release workflow's dry run reports `pass  web` in its
  `ship-bar` summary.
- [ ] `shuyi.ron`'s `disclosure` is unchanged.
- [ ] `package` waits on `ship-bar`, or the bullet that says so is in a
  ticket of the four that is still open.
- [ ] `docs/releasing.md` step 4 gives the parts that hold now and only
  open tickets.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the dry run's `ship-bar` job.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
