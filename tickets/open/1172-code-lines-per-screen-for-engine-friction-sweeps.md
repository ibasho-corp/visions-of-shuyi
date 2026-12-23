---
id: "1172"
title: "cargo xtask code-lines --tree: production lines per file and per screen of the whole game, for engine-friction sweeps"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1172 — Production lines per screen, for sweeps

## Context

`cargo xtask code-lines` (1151, ADR-0092) counts production lines per
crate in a diff. The first engine-friction sweep (1153) needed them per
file and per screen for the whole tree; `--base` with git's empty tree
gives only per-crate totals, so 1153 re-wrote the counting rules in a
throwaway script. Every later sweep (the `engine-friction` skill,
*Sweep*) needs the same numbers, counted the same way, to compare with
the rows in `docs/engine/friction.md`.

The counting rule has one gap. `is_production_file`
(`crates/xtask/src/code_lines.rs`) knows a test file only by its name
(`tests/`, `tests.rs`, `*_tests.rs`), and five files that their parent
declares under `#[cfg(test)]` have other names, so 1,601 test lines count
as production, in the diff mode too:

| File | Code lines |
| ---- | ---------- |
| `crates/xtask/src/ci_rules.rs` | 644 |
| `crates/xtask/src/workflow_guard.rs` | 500 |
| `crates/xtask/src/mutants_rules.rs` | 119 |
| `crates/playdate/src/chapter_1.rs` | 184 |
| `crates/bots/src/testkit.rs` | 154 |

That is about a fifth of what `crates/xtask` counts today, and a change
to a CI rule's test counts toward the 3× rule (AGENTS.md rule 9).
Amended 2026-12-22 (full audit): the five files added ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- `cargo xtask code-lines --tree`: the production lines of every Rust
  file in the working tree (the same rules as today: no `tests/`,
  `tests.rs`, `*_tests.rs`, `#[cfg(test)]` items, blank or comment
  lines), grouped per **screen**: a file `x.rs` together with the
  folder `x/` beside it and everything in it (so `screens/save.rs`,
  `screens/save/view.rs` and `screens/save/glyph.rs` are one row), and
  per crate. The outermost such file or folder under a crate's `src/` is
  the row, except that `crates/ui/src/screens/` is opened: each file or
  folder in it is a row (`screens/battle/` with its `mod.rs` is one, and
  `screens/mod.rs` is its own). A file outside `src/` is its own row. Sorted largest first, with `--top N`; `--files` lists
  files instead of screens.
- The `engine-friction` skill's *Sweep* section names the command.
- The five test-only files above count as tests. **Rename them** to
  `*_tests.rs` (`ci_rules_tests.rs`, `workflow_guard_tests.rs`,
  `mutants_rules_tests.rs`, `chapter_1_tests.rs`, `testkit_tests.rs`),
  which the rule already handles. Don't teach the scanner to read parent
  modules: 1423 may replace it with the engine's. Only if a rename turns
  out not to work, read the parent for that file and say why in the
  completion notes.

**Out (do not do):**
- Changing how the diff mode counts, or its numbers, except that the
  five renamed files stop counting.
- A gate on any number (ADR-0092: there is none).

## Implementation steps

1. In `crates/xtask/src/code_lines.rs`, reuse `test_ranges` and the
   production-file rule on whole files; walk `crates/`.
2. Group by screen as above; print a table like the diff mode's.
3. Tests with a small tree in a temporary folder.
4. Rename the five files with `git mv`, their `mod` lines and every
   `crate::testkit` use, then the places that name them by path
   (`git grep -nE "ci_rules|workflow_guard|mutants_rules|chapter_1\.rs|testkit"`):
   `scripts/install-rust.sh`, `.github/playtest-levers.sh` (its
   `*/testkit.rs` pattern goes, since `*_tests.rs` covers it),
   `crates/playdate`'s comments, the ADRs, `docs/engine/friction.md`'s
   note on `chapter_1.rs` and the open tickets. Leave `tickets/done/`
   and `docs/research/` as they are.

## Acceptance criteria

- [ ] On the tree of commit `eb93fc89` (a scratch `git worktree` of it,
      whose root a throwaway test hands to the counting function, since
      that commit has no `--tree`), it counts
      the file `crates/ui/src/screens/battle/mod.rs` as 2009 and the
      `screens/save` screen plus `crates/ui/src/save.rs` as 675 (the
      1153 rows in `docs/engine/friction.md`), within a few lines.
- [ ] `--files` lists every file instead of screens, so a sweep can
      sum the files of a candidate that isn't one folder (the battle's
      panels, for example).
- [ ] Unit tests: a file with a `#[cfg(test)] mod tests { … }` counts
      only the lines above it; `x.rs` and `x/y/z.rs` are one row; two
      files of `crates/ui/src/screens/` are two rows, not one `screens`.
- [ ] `cargo xtask code-lines --tree --files` lists none of the five
      test-only files, under their old names or their new ones.
- [ ] The renamed files' tests still run: `cargo test -p xtask -p
      trpg-playdate -p trpg-bots -- --list`, run before and after the
      rename alone, lists as many tests.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, as above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
