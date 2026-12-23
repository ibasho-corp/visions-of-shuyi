---
id: "0172"
title: A change to the private content plays the bots and checks the demo
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0172 — A change to the private content plays the bots and checks the demo

## Context

Since 0160 (ADR-0117) the battles, maps, chapters, skirmishes and data
tables live in the private repository's `content/`. Since 0195 (ADR-0135) a
content PR adds its own pin file, `assets-private.d/<branch>.rev`, and never
edits `assets-private.rev`: that file moves only on `main`, in the commit
`[pin] Land …` with which `private-land.yml` folds the landed pin files in.
What a build reads is the **effective pin**: `assets-private.rev` merged with
every pin file. CI's change detection for the bots and the demo never learned
any of this (retro T1,
[report](../../docs/research/retro-2026-11-17-prs-616-735.md)):

- `.github/playtest-levers.sh` has no case for a pin or for the private
  content, so a balance change made only there prints `play=false`. It still
  lists `assets/battles/*`, `assets/maps/*` and `assets/chapters/*`, which
  hold only a `README.md`, and the public stand-in tables, which the content
  replaces whole in every CI build (ADR-0121).
- #731 changed a stat in the private characters table. It played only
  because it also re-recorded the `*_winning.ron` fixtures.
- `demo.yml`'s `pull_request` paths have no pin path, so a pin-only change
  gets no demo disclosure check. `story-mirror.yml` already lists both.

`changes.yml` already compares two effective pins, with
`.github/actions/private-assets/same-tree.sh` (1464), which reads the pins
at two game commits and merges them with `resolve.sh`. It answers only
"equal or not"; this ticket needs the list of changed files.

Amended 2026-12-22 (full audit): rewritten for pin files
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None. Verified by the tests below and one scratch PR.

## Scope

**In:**
- The playtest's `detect` job turns a change of the pins into the content
  paths that differ between the two effective pins, and the lever script
  judges them.
- Dead public cases out of the lever script.
- `assets-private.rev` and `assets-private.d/**` in `demo.yml`'s
  `pull_request` paths.
- Tests of the lever script and of the comparison.

**Out (do not do):**
- Moving the playtest onto the engine's command (1207, 1747). Either order:
  if 1747 is done first, step 2 goes wherever its workflow builds the
  changed-path list.
- Encrypting the playtest's shared program (0178).
- Which folders `same-tree.sh` compares (1482), and the engine's own pin
  commands (1402). Either order: whichever lands second keeps the other's
  change to the script; if 1402 replaced `resolve.sh`, call its successor.

## Implementation steps

1. **One resolver.** In `.github/actions/private-assets/`, move
   `same-tree.sh`'s code that reads the pins at two game commits, fetches
   what is missing and resolves both effective commits into a file that
   other scripts source (for example `pins.sh`). `same-tree.sh` uses it and
   behaves as before. Add `changed-content.sh <game> <base> <head>
   <private>`: with the same function, it prints
   `git diff --name-only --no-renames <old> <new> -- content`, one path a
   line, to stdout (everything else to stderr), and exits non-zero when a
   side can't be resolved. Write no second resolver.
2. **`detect`** (`.github/workflows/playtest.yml`). In `Classify changed
   files`, once `$range` is known and before the levers run: when
   `git diff --quiet $range -- assets-private.rev assets-private.d` fails,
   - fetch the private repository into a folder of `$RUNNER_TEMP`, with the
     key and the host keys set up as the `same_tree` function of
     `changes.yml` does. Share that setup (a function in step 1's file that
     `changes.yml` calls too) and keep `PRIVATE_REPO_URL`, which its test
     uses. A change with no pin in it fetches nothing here;
   - run `changed-content.sh` on the range's two commits, put
     `assets-private/` before each path, and add them to the list piped into
     the lever script;
   - if there is no key (a fork) or either side can't be resolved, print why
     and write `play=true`.
   Equal trees add no path, so a land's fold plays nothing. The existing
   private-assets step after `Classify changed files` stays as it is.
3. **`.github/playtest-levers.sh`** (its `[BASE HEAD]` arguments stay: 0173):
   - delete the `assets/battles/*|assets/maps/*` arm, `assets/chapters/*`
     and the public tables that the content replaces (`ai`, `arts`,
     `basic_shop`, `characters`, `classes`, `items`, `new_game`, `skills`,
     `spells`, `supports`): no CI build reads them. `terrain.ron` stays: the
     content has none;
   - add `assets-private/content/battles/*`, `maps/*`, `chapters/*`,
     `skirmishes/*` (the bots read it: `crates/bots/src/skirmish.rs`), and
     the same ten tables under `assets-private/content/data/`;
   - `assets-private/content/tests/*` and `README.md`s stay out through the
     existing `*/tests/*` and `*.md` arms. A private path isn't in the
     game's history, so `only_comments_or_tests` answers "changed" and it
     plays: that is right. Update the header comment.
4. **`.github/workflows/demo.yml`**: add `'assets-private.rev'` and
   `'assets-private.d/**'` to the `pull_request` paths.
5. **Docs**: `playtest.yml`'s header, `docs/playtesting.md`'s paragraph on
   the **balance lever**, and ADR-0110's "A recording is a balance lever":
   the content's battles, maps, chapters, skirmishes and tables play through
   the pins.
6. **Tests** (below). Expected size: about 90 lines of workflow and
   scripts, about 130 of tests.
7. **The proof.** Push a scratch branch of the private repository that
   edits one number in `content/data/characters.ron`, with its PR, and open
   a scratch PR here whose only change is its pin file
   (`cargo xtask assets-pin --add`). Open it **ready for review**: `detect`
   skips a draft (0174). Branch it from this ticket's branch and give it
   that branch as its base, so the new workflow runs and the pin file is
   the whole diff. Read `detect` and the Demo run, cancel what is still
   playing, then close both PRs unmerged and delete both branches.

## Acceptance criteria

- [ ] `levers_follow_the_private_content` (unix only, like the other lever
      tests) gives `play=true` for
      `assets-private/content/data/characters.ron`, `.../battles/ch01.ron`
      and `assets/data/terrain.ron`; `play=false` for
      `assets/data/items.ron`, `.../dialogue/ch01.dlg`,
      `.../tests/knowledge.ron`, `assets-private.rev` and
      `assets-private.d/x.rev`, each alone.
- [ ] `every_lever_pattern_matches_a_file` parses the script's case
      patterns and finds a tracked file for each public one (`*` matches
      across `/`). When the content is checked out it also finds a file for
      each `assets-private/content/` one, and fails on a public table the
      content replaces.
- [ ] A pin file to a tree with one changed table lists that table. A
      `[pin] Land` push, whose fold keeps the tree, lists nothing and plays
      nothing. An unknown pin makes `changed-content.sh` fail, which plays
      (tests).
- [ ] The scratch PR of step 7 shows
      `plays: assets-private/content/data/characters.ron` in `detect` and
      starts `export (demo, web)`. Both runs are linked in the completion
      notes, and both PRs are closed.
- [ ] `zizmor` (`security.yml`) passes on the changed workflows.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two lever tests, beside
  `playtest_levers_skip_comments_tests_and_presentation` in
  `crates/xtask/src/main.rs`.
- Integration, in `mod pin_fold` of `crates/xtask/src/gates/tests.rs`, which
  runs the real scripts on scratch repositories: `changed-content.sh` for a
  pin file, a fold and an unknown pin. Its list of copied scripts gains the
  new files, and the existing fold test still passes.
- Integration: the scratch PR's `detect` and Demo runs, on a PR that is not
  a draft.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
