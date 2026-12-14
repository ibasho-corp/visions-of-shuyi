---
id: "1502"
title: Main's Playtest page compiles again, and xtask's tests skip crates/README.md
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1502 — Main's Playtest page compiles again, and xtask's tests skip crates/README.md

## Context

The retro of PRs #958–#1026
([`docs/research/retro-2026-12-14-prs-958-1026.md`](../../docs/research/retro-2026-12-14-prs-958-1026.md),
§3 and §6, *Playtest page fix*) found the Playtest page workflow
(`.github/workflows/playtest-itch.yml`, `name: Playtest page`) red on
`main` since the engine pin move of #1008:

- From 052b9076 (#1008, 12-12 02:52) to 9a9e1ce5 (12-14 00:32) it had 13
  failures, 6 cancellations and no success. The last success was
  1fa349ce (12-11 23:24). So no playtest build has been published for
  about two days.
- Every failure stops at the same compile error, before the build:
  `error[E0004]: non-exhaustive patterns: &_ not covered` at
  `crates/content/tests/it/private_assets.rs:214:63`. The engine's
  `trpg_content::Layer` (defined in the engine's
  `crates/assets/src/tileset.rs`) is non-exhaustive since the pin #1008
  moved to, and the `match` at lines 214–217 names only
  `Layer::Corners` and `Layer::Tiles`. The `match` six lines above (208–211)
  already ends in `_ => None`.
- No gate compiles this module. It exists only under the
  `private-assets` feature (`crates/content/tests/it/main.rs:11`), and
  `crates/content/build.rs:165–172` asserts that the bought art is in
  `assets-private/game/`, so CI's clippy step never builds it. Only the
  Playtest page's build runs it.

This ticket is the fix. The prevention, a check that compiles the
private-assets tests without the art and runs before a pin PR, is the
amendment to 0177 in the same retro (either order: this ticket doesn't
wait on it).

A second break on main came to light while the retro's PR ran its gates
(2026-12-14): #1025 (1492) added `crates/README.md`, and
`tests::every_markdown_file_the_code_reads_is_tested`
(`crates/xtask/src/main.rs`, `markdown_the_code_reads`) reads every
entry of `crates/` as a crate folder, so it panics on
`crates/README.md/Cargo.toml` (NotFound). #1025 changed only docs, so
its CI skipped the tests; the next PR that touches code goes red.

Sibling tickets of the retro's *Fix now* bucket: 0177 (amended).

## Nick input

None.

## Scope

**In:**
- A `_ => false` arm in the `match` at
  `crates/content/tests/it/private_assets.rs:214–217`.
- Any other non-exhaustive `match` on an engine type in that module that
  the same compile reports.
- `markdown_the_code_reads` skips entries of `crates/` that aren't
  folders with a `Cargo.toml`.
- Checking the Playtest page run on `main` after the merge (the workflow
  runs on every push to `main`, never on a PR).

**Out (do not do):**
- The art-free type-check of these tests and the engine-pin skill's line
  for it: 0177's amendment.
- Any change to what the test asserts.

## Implementation steps

1. Run `cargo shuyi private-assets` so `assets-private/game/` is there,
   then `cargo test -p trpg-content --features private-assets --test it
   private_assets::` and see the E0004.
2. Add the `_ => false` arm (a layer of a kind the test doesn't know
   doesn't join the road). Rerun the command until the module compiles
   and its tests pass.
3. In `crates/xtask/src/main.rs`, make `markdown_the_code_reads` skip
   an entry of `crates/` that isn't a directory with a `Cargo.toml`;
   `cargo test -p xtask --bin xtask` passes.
4. After the merge, check that the Playtest page run on the merge commit
   passes (`gh run list --workflow playtest-itch.yml --branch main -L 1`).
   If it fails on something else, file that as its own ticket.

## Acceptance criteria

- [ ] `cargo test -p trpg-content --features private-assets --test it
      private_assets::` compiles and passes with the private assets
      checked out.
- [ ] The first Playtest page run on `main` after the merge passes; its
      run id goes in a comment on the PR (the workflow runs only on
      `main` and by hand, so the PR can't hold it).
- [ ] `cargo test -p xtask --bin xtask every_markdown_file_the_code_reads_is_tested` passes with `crates/README.md` present.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none new; the module's existing tests are the check.
- Property: none.
- Snapshot / integration: the Playtest page workflow run.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
