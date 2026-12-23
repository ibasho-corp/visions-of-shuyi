---
id: "1482"
title: A pin move that changes no folder CI reads counts as docs
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1481"]
nick_input: none
completed:
---

# 1482 — A pin move that changes no folder CI reads counts as docs

## Context

Ticket 1481 (ADR-0142) put the game design document in the private
repository's `gdd/` folder. Every ticket that adds, removes or reshapes a
game system now edits it through a private pull request and a pin file
(AGENTS.md rule 11). That includes design-decision tickets
(`ask-nick`), which used to be docs-only.

CI's change classifier (`.github/workflows/changes.yml`, called by
`ci.yml`, `codeql.yml`, `mutants.yml` and `security.yml`) counts a diff of
pin files alone as docs only when the effective private **root tree** is
unchanged (`.github/actions/private-assets/same-tree.sh`, ticket 1464). A
GDD edit changes that tree, so such a PR runs the full CI for a folder no
job reads. 1481's review found this, and ADR-0142's Consequences name this
ticket.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
leaving out `gdd/` alone isn't enough. Of the four callers, only `ci.yml`
and `mutants.yml` check the private repository out, always with
`art: "false"`, and the action then takes only `content/` and `story/`. A
change in `gdd/`, `library/`, `originals/`, `pictures/`, `game/`, `test/`,
`voice/` or `tools/` can't reach those jobs, yet it makes the classifier
say "code".
Two of the last 22 `[pin] Land` folds ran everything for that reason:

| Fold | What it cost | `content/` and `story/` before and after |
| --- | --- | --- |
| `012e4c81` (12-20) | 94.5 job-minutes of CI, 11.5 of CodeQL | the same trees |
| `1fa349ce` (12-11) | 88.1 and 10.6 | the same trees |

The first brought in bought packs merged on their own; the second, two
files of a tileset. Comparing only the two folders makes both docs.

## Nick input

None.

## Scope

**In:**
- `same-tree.sh` compares the `content` and `story` trees of the two
  effective commits, in place of their root trees. A folder missing from
  either commit counts as code. The folders are optional last arguments of
  the script, `content story` when none is given (for 1741, below).
- Tests of the classifier (`mod pin_fold` in
  `crates/xtask/src/gates/tests.rs`) for the cases below.
- A test in xtask that every private-assets step of the workflows that
  call `changes.yml` passes `art: "false"`, so the shortcut fails loudly
  when a job starts to read more folders.
- The comments in `same-tree.sh` and `changes.yml` (both speak of the root
  tree), ADR-0014's *pin change* paragraph and ADR-0142's Consequences.

**Out (do not do):**
- No change to which folders CI checks out.
- No change to how a PR that changes code is classified.
- `playtest.yml` and `playtest-itch.yml`: they don't use this classifier.
- The jobs of 1741 and 0177 themselves. **Either order with both**, but
  whichever comes second must keep the comparison right:
  - **1741** adds a CI job that reads `game/` and `test/`, run on a new
    `content` output that reuses `same_tree`'s one answer. With the two
    folders alone, a pin move of the art would skip that job. So `content`
    must ask the script a second time with `content game test` (the
    `git init` of `$RUNNER_TEMP/pin` then runs once, before both). If 1741
    is done, do that here, with a test, and name its step as an exception
    in the `art: "false"` test; if not, 1741's step 2 already says to.
  - **0177** makes the Linux `test` leg read `voice/`. That leg runs on
    `code`, so `voice` then joins the default folders. If 0177 is done, do
    that here; if not, 0177 already says to.

## Implementation steps

1. In `same-tree.sh`, replace the comparison of `<commit>^{tree}` at the
   end, which both paths (one pin, or pins merged by `resolve.sh`) reach,
   with a loop over `content` and `story` that compares
   `git rev-parse --verify <commit>:<folder>` of the two commits. A failed
   lookup prints which folder is missing and exits 1. Keep a log line that
   starts with `Effective pin ` and names both commits: the tests read it.
   Print it before the first lookup that can fail.
2. The path without pin files fetches with `--filter=tree:0`, which leaves
   the root tree out. Use `--filter=tree:1`: the root tree alone, which
   holds both folders' ids. Don't fetch the folders themselves.
3. Tests, through the `code` helper of `mod pin_fold`. Its private
   repository has only `content/`: give it a `story/` file too, or every
   comparison is "missing".
   - Docs: a pin move that changes only `gdd/`, only `library/`, only
     `pictures/`, only `game/`; one case with a pin file and one without.
   - Code: a change in `content/`; one in `story/` beside `gdd/`; a commit
     without `story/`.
4. The `art: "false"` test: parse the workflows (`serde_norway`) as the
   other tests of `gates/tests.rs` do, find those with a job that `uses`
   `changes.yml`, and name the job in the failure's message.
5. Replay the two folds by hand: `bash
   .github/actions/private-assets/same-tree.sh . <fold>^ <fold> <a clone of
   the private repository>` exits 0 for `012e4c81` and `1fa349ce`. Use a
   scratch clone, not `assets-private/`: the script changes the
   repository's sparse checkout.
6. Read the `tickets` job in `ci.yml`, the one that asks for the private
   history (for `cargo xtask assets-pin --check`). It is never gated on
   `code`, so a docs-only pin move still has its pin checked; confirm that
   is still so.
7. Update the comments and the two ADRs (in ADR-0142, "Ticket 1482 makes
   …" becomes what it does now).

## Acceptance criteria

- [ ] A pin-only change that leaves `content/` and `story/` as they were
      is classified as docs, whatever else moved.
- [ ] One that changes `content/` or `story/`, or whose commit lacks one of
      them, is still code.
- [ ] Turning one private-assets step of `ci.yml` to `art: "true"` fails
      the new xtask test (tried by hand).
- [ ] Both folds above come out as docs in the replay.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (xtask): the classifier's cases of step 3 and the test of step 4.

## Completion notes

*(Filled in by the session that completes the ticket.)*
