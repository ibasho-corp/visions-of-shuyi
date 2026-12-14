---
id: "1502"
title: pr-size counts a moved block once
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1502 — pr-size counts a moved block once

## Context

Filed by the retro of PRs #958–#1026
([`docs/research/retro-2026-12-14-prs-958-1026.md`](../../docs/research/retro-2026-12-14-prs-958-1026.md),
§3, *pr-size moved lines*, verdict weakened), bucket *Tooling*, the only
ticket in that bucket. The other buckets' tickets are 1494–1501.

`cargo xtask pr-size` (`crates/xtask/src/pr_size.rs`, ADR-0101) sums
`git diff --numstat -M` per file (`changed_files`, about line 209, and
`numstat`, lines 77–98). A block cut from one file and pasted into
another counts twice: once removed, once added. A rename is already
counted once by `-M`; a block moved between files, or within one, is
not.

- #1003 (ticket 1236) counted 2,850 lines for about 1,000 of real change
  (GitHub shows 1,324 added and 1,550 removed).
- #1023 (ticket 1491) counted 906 for a 422-line move of a skill's text
  into a reference file (473 added, 433 removed).

Both PR bodies explained the gap, so it has cost nothing yet. It matters
once more moves are planned: splitting big files (0857), moving skill
text into reference files (as 1490 and 1491 did), and the same retro's
`Command::Act` test builder. Past 2,000 the warning asks a session to
plan a split it doesn't need. Either order works with those tickets.

## Nick input

None.

## Scope

**In:**
- `pr-size` finds moved lines with git's own detection
  (`--color-moved=blocks`, with `--color-moved-ws=allow-indentation-change`
  so a re-indented block still counts as moved) and counts each moved
  line once: the removed side of a moved block is left out of the total.
- The report says so beside the total: `pr-size: 1,912 changed lines
  (… ), 938 moved lines counted once, …`. The five largest files show
  their counted lines.
- The verdict (`Verdict::of`) and the hook's and CI's warnings use that
  total.
- `USAGE` and ADR-0101's description of what is counted say one sentence
  more.

**Out (do not do):**
- No change to `PLAN` or `LIMIT`, or to which files are left out
  (generated, binary, `linguist-generated`).
- Untracked files still count in full: a block moved into a file not yet
  added is not detected. Say so in `USAGE`; no `git add -N`.
- No change to `moved_markers` and the engine "moves" markers (a
  different meaning of "moved": code that moves to the engine).
- No change to `code-lines`, whose added/removed per crate is the
  engine-friction measure.

## Implementation steps

1. Next to the `--numstat` call in `changed_files`, run a second diff of
   the same paths: `git -c color.diff.oldMoved=<a fixed SGR> -c
   color.diff.oldMovedAlternative=<the same> diff --color=always
   --color-moved=blocks --color-moved-ws=allow-indentation-change -M
   --no-ext-diff <from> -- . <NOT_GENERATED>`. Fixing the colors with
   `-c` makes the parse independent of the user's git config.
2. A pure function, `moved_removed(diff: &str) -> Vec<(String, usize)>`,
   reads that output: the current file from each `diff --git` header
   (the new path), and counts the removed lines painted in the
   old-moved color. Keep it beside `numstat`, with no I/O, so it is
   unit-tested on a literal string.
3. Subtract each file's moved-removed count from its numstat count (never
   below zero) before `report`; pass the moved total to `report` for the
   new phrase.
4. Update `USAGE`, the module comment and ADR-0101's sentence on what is
   counted.

Expected size: about 60–90 production lines and 60–100 test lines.

## Acceptance criteria

- [ ] A unit test reads a colored diff in which a block moves from one
      file to another and counts the move once.
- [ ] A unit test reads a plain change (no move) and counts it as today.
- [ ] A test in a temporary git repository (as the existing `pr_size`
      tests build them, if they do; otherwise the unit tests above are
      enough) moves a 30-line block between two files and gets about 30,
      not 60.
- [ ] `cargo xtask pr-size` on this ticket's own branch prints the moved
      count beside the total (0 when nothing moved).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (It changes none.)
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `moved_removed` on literal colored diffs (a move between files, a
  move within a file, a re-indented move, no move); the report's new
  phrase.
- Integration: the temporary-repository case above, if the module's
  tests already build repositories.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
