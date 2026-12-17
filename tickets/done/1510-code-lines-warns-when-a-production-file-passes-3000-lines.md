---
id: "1510"
title: code-lines warns when a production file passes 3,000 lines, and battle.rs's rules prose moves to its mechanics
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 1510 — code-lines warns when a production file passes 3,000 lines, and battle.rs's rules prose moves to its mechanics

## Context

The 2026-12-14 retro
([`docs/research/retro-2026-12-14-prs-958-1026.md`](../../docs/research/retro-2026-12-14-prs-958-1026.md),
*Code structure*) found the battle files growing with no signal:

- `crates/core/src/battle.rs` is 4,617 lines, 664 of them `//!` prose
  at its head (4,429 at 687b14b1, before the window).
- `crates/ui/src/screens/battle/mod.rs` is 3,272 lines and
  `crates/ui/src/screens/battle/mode.rs` 3,107.
- The newer mechanics (kegs, marks, mount) have 3, 3 and 4 lines of
  doc each, while older ones are explained in `battle.rs`'s head, far
  from their code.

The retro proposed this as an amendment of 0857, but 0857 is a 30-line
refactor of `flow.rs` (one writer of the Casual switch), so it is a
ticket of its own. The skeptic refuted the claim that file size caused
#962's conflicts; what is left is the cost of reading: a session working
one mechanic loads 664 lines of prose about all of them.

Sibling tickets of the *Code structure* bucket: 1503 (a `Command::Act`
constructor) and 1504 (the `strike_area` slowdown).

## Nick input

None.

## Scope

**In:**
- `cargo xtask code-lines` prints a warning (never a failure,
  ADR-0101's rule for process checks) naming each production file the
  diff grows past 3,000 lines, with its size before and after.
- Move each mechanic's rules prose out of `battle.rs`'s `//!` head into
  the `//!` doc of the submodule that implements it, leaving the head
  as a short overview with links. Text moves word for word; no rule is
  reworded.

**Out (do not do):**
- Splitting any file's code.
- 0857's `flow.rs` refactor.
- A failing gate on file size.

## Implementation steps

1. In the `code-lines` command (`crates/xtask`), list production files
   whose line count on HEAD is over 3,000 and larger than on the base;
   print one warning line each. Unit-test the pure selection function.
2. For each section of `battle.rs`'s head, find the module that
   implements it (`grep` the types it names) and move the section there.
3. `cargo doc` links still resolve (`cargo xtask gates` runs it).

Expected size: about 60 production lines in xtask plus its test; the
prose move counts about 1,300 changed lines (664 out, 664 in), so
`pr-size` will report a move (1509 makes it count once).

## Acceptance criteria

- [x] A test of the selection function covers: a file crossing 3,000,
      a file already over that grows, one that shrinks, and a test file
      (ignored).
- [x] `battle.rs`'s head is under 100 lines of `//!`, and every moved
      section sits in the module named in it.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (No game system.)
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the selection function in xtask.

## Completion notes

- `cargo xtask code-lines` now ends with one `warning:` line per
  production file the change grows past 3,000 lines (`code_lines::big_files`,
  `BIG_FILE`), with its lines before (or `new`) and after. It reads the
  working tree, as the rest of the command does, not HEAD; renames are
  followed (`git diff --name-status -M`), so a moved file is compared with
  its old self. Tests: `big_files_are_production_files_growing_past_the_limit`
  (crossing, already over and growing, shrinking, test files, a new file,
  exactly 3,000) and `changed_files_follow_renames_and_skip_deletions`.
- `battle.rs`'s `//!` head went from 664 lines to 40: the overview, the
  sources, *Errors change nothing* and an index naming where each section
  now is.
- Deviation: the ticket said each section goes to "the submodule that
  implements it". Nine have one and moved there under a `# Rules`
  heading (elements, marks, kegs, village, skills, arts, mount, triggers,
  supports). The rest (phases, acting, attacks, spells, items, shops,
  chests, EXP, falling, outcomes, reinforcements, extending, saving) are
  carried out by code in `battle.rs` itself, and splitting code was out of
  scope, so they moved to the doc of the type each names: `Phase`,
  `Burning`, `Command`, `UnitAction`, `Outcome`, `Reinforcement`, `Event`,
  `BattleState`. `battle.rs` is still 4,307 lines; a session reading one
  submodule no longer loads the prose of the others.
- Text moved word for word (checked by comparing the words removed and
  added). Changed: a section moved alone into a submodule lost its bullet
  dash; pointers that said "below", "above" or "the parent module's docs"
  now name the new home; doc links that no longer resolve from a
  submodule got an explicit target (and redundant ones lost theirs), so
  `cargo doc --document-private-items` reports nothing new. Two unresolved
  links it reports on `mount.rs`'s code docs (`Command::SetMount`) were
  there before and are left alone.
- Pointers elsewhere of the form "[`crate::battle`], *Marks*" still land on
  `battle`'s docs, whose index names where *Marks* now is.
- GDD: no system change.

Nothing for the playtest: tooling and docs only.
