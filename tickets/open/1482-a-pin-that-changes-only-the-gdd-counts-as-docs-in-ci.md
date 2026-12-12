---
id: "1482"
title: A pin that changes only the GDD counts as docs in CI
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1481"]
nick_input: none
completed:
---

# 1482 — A pin that changes only the GDD counts as docs in CI

## Context

Ticket 1481 (ADR-0142) put the game design document in the private
repository's `gdd/` folder. Every ticket that adds, removes or reshapes a
game system now edits it through a private pull request and a pin file
(AGENTS.md rule 11). That includes design-decision tickets
(`ask-nick`), which used to be docs-only.

CI's change classifier (`.github/workflows/changes.yml`) counts a diff of
pin files alone as docs only when the effective private tree is unchanged
(`.github/actions/private-assets/same-tree.sh`, ticket 1464). A GDD edit
changes that tree, so such a PR runs the full CI (builds, tests,
playtests, mutants) for a folder no job reads: CI's private-assets action
never checks `gdd/` out. 1481's review found this, and ADR-0142's
Consequences name this ticket.

## Nick input

None.

## Scope

**In:**
- `same-tree.sh` compares the two effective trees without their `gdd`
  entry: two trees that differ only under `gdd/` count as the same.
- Its tests in `crates/xtask/src/gates/tests.rs` (or wherever
  `same-tree.sh` is tested): a pin move that changes only `gdd/` counts as
  docs; one that also changes `content/` or `story/` still counts as code.
- The comments in `same-tree.sh` and `changes.yml`, and ADR-0142's
  Consequences, saying so.

**Out (do not do):**
- No change to which folders CI checks out.
- No change to how a PR that changes code is classified.
- No other folder treated the way `gdd/` is.

## Implementation steps

1. In `same-tree.sh`, where it compares `old_tree` and `new_tree` (the
   `^{tree}` ids of the effective commits), compare the root trees'
   entries without `gdd` instead: `git ls-tree <commit>` for each, drop
   the line whose path is `gdd`, and compare what's left. Keep the
   fetch with `--filter=tree:0`; the root tree's listing needs the root
   tree object only, so fetch it if missing (`--filter=tree:1` or a
   `git cat-file` after a fetch of that tree).
2. Do the same on the branch that merges pin files (the resolve path), if
   it compares trees separately.
3. Tests: build two private commits in a temporary repository that differ
   only in `gdd/README.md`, and two that differ in `gdd/` and `story/`;
   check the script's exit codes (0 and 1).
4. Update the comments and ADR-0142's Consequences bullet ("Ticket 1482
   makes …" → what it does now).

## Acceptance criteria

- [ ] A pin-only PR whose private change touches only `gdd/` is
      classified as docs by `changes.yml`.
- [ ] One that also touches `content/` or `story/` is still code.
- [ ] Tests cover both.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The `same-tree.sh` tests in the xtask gates tests: both cases above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
