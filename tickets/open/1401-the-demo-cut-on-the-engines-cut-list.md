---
id: "1401"
title: "The editions' cut on the engine's cut list: demo_bundle.rs keeps only the language-pack and scene rules"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3444"]
nick_input: none
completed:
---

# 1401 — The editions' cut on the engine's cut list

## Context

The third engine-friction sweep (1397, row C2) found that
`crates/content/src/demo_bundle.rs` (about 470 production lines, ticket
0914, ADR-0119) is mostly a generic cut list. It leaves out files and
folders, keeps some back with `+`, keeps named entries of a RON file,
swaps a text and strips RON comments. Only its language-pack and
dialogue-scene rules (ticket 0934) and its `art` lines (0858) are the
game's. Engine ticket 3444 adds that cut list to `shuyi_embed`, with a
hook for a game's own rules. The file is marked
`// engine-friction: engine#3444, moves (game 1401 deletes it)`.

`demo_bundle::Plan` is the one parser for every edition since 1288, the
Playdate's `playdate-bundle.txt` included.

**What the cut needs from engine#3444.** Its Scope today gives the game's
rule only `left_out(path, &Plan)` and `rewrite(path, text, &Plan)`. The
language-pack cut needs more:

- **(a) A public filter of a RON file's entries** that takes a predicate
  and the name of the key field. `Plan::cut_pack` keeps entries by a
  closure, and by the struct field `key`, not `id` (`keep_by`).
- **(b) Read access on a plan**: to a file's kept keys, and to whether the
  list alone leaves a path out, before any game rule. `holds_data_key`
  reads the first (`self.keeps`), and it, `hold` and `leaves_out` the
  second (`listed_out`).
- **(c) A way to pass over a game's own kinds of line** (`art ...`) with
  the right line numbers in errors.
- **(d) Whether a plan cuts anything**, for `Plan::only_leaves_out`: it
  refuses a `keep` or `swap` line in the lists that only leave files out
  (the Playdate's, the preview's, the trial's).

(c) and (d) can stay in the game: `build.rs` blanks the `art` lines
instead of removing them, so the numbers hold, and looks at the lists'
lines itself. **Without (a) and (b) this ticket isn't worth doing.** The
game would keep `keep_by`, `runs`, `Shape`, `block_end`, `quoted_end` and
`string_at`, about 250 lines of RON scanning, beside the engine's own copy,
and the acceptance below couldn't pass.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
added (a) to (d), from reading `demo_bundle.rs` against engine#3444's text.

## Nick input

None for the move. Adding (a) and (b) to engine#3444, still open, is an
engine step: it waits for Nick's OK (the `engine-change` skill). Both are
generic: an edition's own rule for trimming a data file.

## Scope

**In:**
- Check that engine#3444, as built, has (a) and (b). If either is
  missing, stop: say so in the ticket and leave it blocked.
- Move the pin past engine 3444 if it is behind (`engine-change` §7).
- `crates/content/build.rs` cuts each edition with
  `shuyi_embed::cut::Plan`, through the engine's hook.
- The game keeps, as its hook, only:
  - the language-pack rules (`Plan::hold`, the `data.ron` keys by the
    demo's files);
  - `dialogue/<file>.ron` going with its `.dlg`;
  - the scenes a dialogue file keeps;
  - the `art` lines, and the check that a list only leaves files out,
    where the engine doesn't take (c) and (d).
- The list files (`crates/content/demo/bundle.txt`, the preview's, the
  trial's and the Playdate's) keep their syntax. Where the engine's
  syntax differs, rewrite the lists, and note it in the completion
  notes.
- Every embedded table stays byte for byte the same: the edition tests
  (`demo_bundle/tests.rs`, and the `build.rs` table tests) pass
  unchanged.

**Out (do not do):**
- Changing what any edition ships.

## Implementation steps

1. Write the engine-friction estimate: about 80 lines kept (the hook),
   plus about 30 for the `art` lines and the leave-out check if they stay;
   the rest removed.
2. Move the pin, if needed.
3. Write the hook. Point `build.rs` at the engine's plan. Delete the
   generic parts of `demo_bundle.rs` and their tests (the engine has
   them).
4. Check the tables: dump each edition's table of paths and hashes
   before and after, and compare.

## Acceptance criteria

- [ ] Each edition's embedded files (path and hash) are the same before
      and after (the comparison is in the completion notes).
- [ ] `demo_bundle.rs` has no RON comment stripper, no scanner of RON
      entries (`keep_by`, `runs`, `Shape`), no `keep` or `swap` parser,
      and no folder matcher.
- [ ] A wrong line below an `art` line of a list is reported by its own
      line number (a test).
- [ ] A `keep` or `swap` line in the Playdate's, the preview's or the
      trial's list still stops the build.
- [ ] All gates in the `run-gates` skill pass, the WASM and Playdate
      builds included.

## Tests required

- Unit: the hook's language-pack and scene rules (moved from today's
  tests).
- The existing edition tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
