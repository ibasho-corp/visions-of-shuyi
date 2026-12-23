---
id: "1239"
title: "The pin check flags an engine-friction marker whose ticket is done and that no open ticket deletes"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1239 — The pin check flags stale engine-friction markers

## Context

A workaround for an engine gap is marked `// engine-friction: engine#NNNN`
(`engine-change` §2, step 2). The engine watcher (ADR-0096, ticket 1190)
reads the markers (`fetch::friction_markers` in
`crates/engine-watch/src/fetch.rs`) and lists, in the pin report, each one
whose engine ticket **this** pin move passes. The pin PR should remove it or
name the ticket that does, but nothing checks that, and once the pin has
moved nothing looks at the marker again. The boundary audit of 2026-11-03
(finding records#4) found two such markers by hand.

Amended 2026-12-22 (full audit): two more gaps, counted that day
([report](../../docs/research/2026-12-22-full-audit.md)).

- **The pattern misses markers.** It matches only `// engine-friction:
  engine#` in the `.rs` files of `crates/`: 282 of 292 marker lines. The
  other 10:
  - `crates/core/src/delve/floor.rs` writes `//! engine-friction:
    engine#2119`, so that ticket landing would never be reported;
  - `.github/actions/private-assets/resolve.sh` has one after a `#`;
  - six name a bare game ticket: 1270 in `crates/content/src/bundle.rs` and
    `crates/ui/src/hot.rs`; 1316 twice in `crates/ui/src/map_view/scene.rs`
    and once in `sprite/drift.rs`; 1356 in `sprite/trees.rs`;
  - two in `crates/ui/src/frames.rs` say `no engine ticket (accepted)`.
- **Four markers name a finished game ticket.** 1316 and 1356 are done, and
  nothing says so.

This ticket adds the check to `cargo xtask engine-pin --check` (its online
half, `check_with_gains` in `crates/xtask/src/engine.rs`):

1. a marker whose engine ticket is done at the pin fails unless an open game
   ticket names `engine#NNNN`. On 2026-12-22, 28 markers name six engine
   tickets that are done (2291, 2532, 3049, 3097, 3287, 3443), and an open
   ticket names each of the six, so this rule passes;
2. a marker naming a bare game ticket fails when that ticket is in
   `tickets/done/`. `no engine ticket (accepted)` passes.

It trips in the PR that moves the pin past the ticket, adds such a marker,
or finishes the ticket a marker names: the PR that should deal with it.

**Either order with 0181** (friction sweep of 2026-11-17,
[report](../../docs/research/friction-2026-11-17.md)): its one PR-checks CI
job runs `engine-pin --check` (not `--offline`) and picks this check up
there.

**Markers for code waiting to move** (0193, done): `engine-friction:
engine#NNNN, moves (game MMMM deletes it)` passes while MMMM is open, since
MMMM names `engine#NNNN`. A test shows it.

## Nick input

None.

## Scope

**In:**
- Markers are found after `//`, `//!`, `///` or `#`, in `crates/`,
  `.github/` and `scripts/`.
- A pure `stale_markers` in `crates/engine-watch/src/lib.rs` with the two
  rules, and the engine's done tickets at the pin.
- The check in `engine-pin --check` (not `--offline`), and one line in the
  `engine-pin` skill.
- `floor.rs`'s marker becomes a `//` line, and the four markers naming 1316
  and 1356 are put right, in the same PR.

**Out (do not do):**
- Deleting the workarounds behind today's markers: the open tickets that
  name them do.
- Markers in this crate's own tests (`fetch::friction_markers` already
  skips `crates/engine-watch`).
- `marker_spans`, which `pr-size` uses: it keeps its pattern.
- Filing an engine ticket for 1316's or 1356's gap (Nick's OK first, the
  `engine-change` skill).
- A pin move.

## Implementation steps

Expected size: about 100 production lines and 80 test lines.

1. `crates/engine-watch/src/lib.rs`. `Marker` (path, line, engine id) and
   `marker_lines` (the lines) already exist; keep them.
   - Widen the match in `friction_markers(source)` to the four comment
     forms. `added_markers`, which reads an open PR's diff, uses it too and
     gets the same folders.
   - Add the lines that name a bare game id (four digits right after
     `engine-friction: `).
   - Add `stale_markers`: from the markers, the engine's done ids, the ids in
     `tickets/done/` and the open tickets' texts, one message per stale
     marker with its file and line, what is done, and the two ways out:
     delete the workaround here, or write the game ticket that does
     (`engine-change` §2). For a game id: name an open ticket, or say `no
     engine ticket (accepted)` with the reason.
2. `crates/engine-watch/src/fetch.rs`. `friction_markers(root)` also walks
   `.github/` and `scripts/` (there, every text file, not only `.rs`). Add
   `done_at(pin)`, the engine's done ids, from the Git Trees API:
   `gh api repos/{ENGINE_REPO}/git/trees/{pin}:tickets/done --jq
   '.tree[].path'`. It listed all 778 on 2026-12-22. Don't use the Contents
   API: it stops at 1,000 files. Fail if the answer says `truncated`. Add a
   reader of `tickets/open/`'s texts (from the existing `markdown_files`).
3. `crates/xtask/src/engine.rs`: `fn marker_problems(root)` joins those
   (`#[mutants::skip]`, like `watch_report`: it only calls `gh` and the
   tested pure function), and `check_with_gains` adds its problems to
   `gain_problems`'s.
4. The markers: in `floor.rs`, take the two marker lines out of the `//!`
   block and write them as `//` lines under it. For each of the four naming
   1316 or 1356, name the open ticket that will delete the code if there is
   one, else write `no engine ticket (accepted): <today's reason>`.
5. `.claude/skills/engine-pin/SKILL.md`, step 7: one clause on what the new
   problem means and the two ways out. The issue's checklist already has its
   line (*Workarounds the pin ends*).

## Acceptance criteria

- [ ] `stale_markers` returns a message for a done engine id no open ticket
      names, and nothing for an open id or a done id an open ticket names
      (unit tests).
- [ ] It returns a message for a bare game id in `tickets/done/`, and
      nothing for an open one or for `no engine ticket (accepted)` (unit
      tests).
- [ ] Markers after `//`, `//!`, `///` and `#` are found with their file and
      line (unit test over a fixture string).
- [ ] `cargo xtask engine-pin --check` passes on `main` once the four markers
      naming 1316 and 1356 name an open ticket or say accepted.
- [ ] The watcher's marker list includes `floor.rs` and
      `.github/actions/private-assets/resolve.sh`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `stale_markers` (each case above, and a `moves (game MMMM deletes
  it)` marker whose MMMM is open), the four comment forms.
- Integration: `the_real_repository_reads` also finds the two markers the
  old pattern missed; no test reaches the network.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
