---
id: "1741"
title: "A PR that changes the bought art or its credits runs the bought-art tests"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1741 — A PR that changes the bought art or its credits runs the bought-art tests

## Context

The tests of `crates/content/tests/it/private_assets.rs` check that the
content loads with the bought art laid over it and that every bought file
has a credit. They need the art, so they compile only with the
`private-assets` feature
([ADR-0040](../../docs/adr/0040-private-assets.md) §5), and in CI only
`playtest-itch.yml` runs them, on a push to `main`. A PR that breaks them is
green, and after its merge Nick's web playtest page stops updating until
somebody finds out. That happened twice more in December 2026:

| Broken by | Fixed by | No new web build |
| --------- | -------- | ---------------- |
| 1536, merged 12-18 03:43 UTC | 1544 | about 39 h (7 red runs) |
| 1547, merged 12-20 04:35 UTC | 1551 | about 20 h (4 red runs) |

Both PRs added a pack to `assets/data/credits.ron` and not to the list of
titles in `every_bought_file_has_a_credit`: a two-line fix that cost a
ticket and a PR each time. 0177's Context has earlier episodes.

The run is cheap: on 2026-12-21 the playtest page's job took 12 s to check
out the files and Rust, and 59 s to build and run these tests with no cache.

Split out of 0177, which keeps the voice checks, the demo-edition job and
the type-check without the art. Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- An output `content` in `.github/workflows/changes.yml`.
- A `private-assets` job in `.github/workflows/ci.yml`, joined to
  `ci-result`, and its entry in `crates/xtask/src/gates.rs`.
- Tests of the new output in `crates/xtask/src/gates/tests.rs`.
- The texts that say only the playtest page runs these tests.

**Out (do not do):**
- The voice checks, the demo-edition job and the art-free type-check (0177).
- Turning the feature on in any other job or in the local gates.
- Removing the run in `playtest-itch.yml`: it guards the build it publishes.
- `same-tree.sh` ignoring `gdd/` (1482). Either order, but `content` must
  also be true when only the art moved: see step 2.

## Implementation steps

1. **The output.** In the `classify` step's `classify()` function, beside
   `code=false` and `workflows=false`, set `content=false` and
   `content_paths=""`, and add a `case "$path" in` block of its own whose
   one arm sets `content=true` and appends the path to `content_paths` for:

   ```text
   assets-private.rev|assets-private.d/*|THIRD_PARTY_ASSETS.md|assets/*|assets-test/*|crates/content/*|shuyi.ron|shuyi-engine.rev|Cargo.lock
   ```

   (`*` crosses `/` in a shell `case`.) Keep the literal words
   `content=false` and `content=true`: `gates.rs` reads the script as text
   and finds the outputs by them. The arm must not hold `echo "read by`,
   which another xtask test parses. Any line `<name>=false` in the script
   is read as an output, so helper variables hold `yes` and `no`, as
   `pins_only` does. Add `content` to the workflow's and the
   job's `outputs`, to the final `echo`s, and as `true` in `everything()`.
2. **Equal pins.** A `[pin] Land …` fold moves the pins and keeps the files,
   so it must give `content=false`, as it gives `code=false`. When every
   path in `content_paths` is `assets-private.rev` or under
   `assets-private.d/` and `same_tree` succeeds, set `content=false`. Call
   `same_tree` at most once a run and reuse its answer for `code` (it makes
   a repository in `$RUNNER_TEMP/pin`, so a second call fails). It now also
   runs when a PR changes the pins and code outside the content list. A
   failed comparison leaves `content=true`.

   Today the script compares the whole root tree, art included. 1482 makes
   it compare only `content/` and `story/`, which would skip this job on a
   change of the art alone. If 1482 is done, call `same-tree.sh` a second
   time for this output, with the folders `content game test` as its last
   arguments. The `git init` of `$RUNNER_TEMP/pin` then runs once, before
   both calls.
3. **An unpacked tileset.** A PR that changes the tileset's mapping can't
   carry the packed sheet: the land packs it after the merge
   ([ADR-0141](../../docs/adr/0141-the-packed-tileset-is-packed-by-the-land-never-on-a-branch.md)).
   Until then the tests that read the sheet may fail with nothing wrong in
   the PR. So a second new `case "$path" in` block sets `unpacked=yes`
   (reset to `no` in `classify()`) for the paths that make
   `private-land.yml` pack:

   ```text
   assets-src/tilesets/*|crates/tools/src/tileset_import.rs|crates/tools/src/tileset_import/*|crates/tools/src/tileset_ron.rs
   ```

   After step 2, `unpacked=yes` sets `content=false`, on a PR and on a push,
   with a `::notice` that says why. `playtest-itch.yml` still runs the tests
   after the land. Never loosen a test for this.
4. **The job**, in `ci.yml`:

   ```yaml
   private-assets:
     name: private-assets
     needs: changes
     # Not on a fork's pull request: it has no key.
     if: >-
       needs.changes.outputs.content == 'true' &&
       (github.event_name == 'push' ||
       github.event.pull_request.head.repo.full_name == github.repository)
   ```

   Steps: the checkout as in `clippy`; `./.github/actions/private-assets`
   with `key`, `content: "true"`, `voice: "false"` and `required: "true"`
   (`art` is `"true"` by default); `./.github/actions/rust-toolchain`; then

   ```bash
   cargo test -p trpg-content --locked --features private-assets --test it private_assets::
   ```

   No `rust-cache` step and no artifact: the build holds the bought art
   (ADR-0117 §4). It runs on drafts too.
5. **`ci-result`.** Add `private-assets` to its `needs`. A skipped job
   passes there already (`scripts/ci-result.sh`).
6. **The gate list.** In `gates.rs`'s `GATES`, beside the other CI-only
   entries: `gate("private-assets", "private-assets",
   Filter::Output("content")).ci_only("…")`, the reason being that the gates
   never read the bought art and that `run-gates` has the command to run by
   hand. Without it `every_ci_job_is_a_gate_with_its_filter` fails.
7. **Tests.** See below.
8. **Texts.** ADR-0040 §5 and §6 (a dated amendment: this one job turns the
   feature on; `ci.yml` was said never to fetch the art), ADR-0117 §3's job
   list, ADR-0014's gate table and its note on the classifier's outputs, the
   header comment of `changes.yml`, the "only place it runs" comment in
   `playtest-itch.yml`, the module comment of `private_assets.rs`, the
   bought-art paragraph of the `run-gates` skill, and in `content-change`
   and ADR-0141 the sentences that no pull request's CI reads the bought art
   or the packed sheet. Then run
   `pwsh -File scripts/sync-agent-skills.ps1`.

Expected size: about 200–250 changed lines.

## Acceptance criteria

- [ ] A throwaway commit on the PR that removes one title from the expected
      list in `every_bought_file_has_a_credit` turns `private-assets` and
      `ci-result` red. Link the run in the Completion notes, then revert it.
- [ ] `private-assets` passes on the PR's last commit.
- [ ] A change of one pin file alone, to a different private tree, gives
      `content=true`, and a fold that keeps the tree gives `content=false`
      (xtask tests).
- [ ] A change of `docs/` or `crates/core/` alone gives `content=false`, and
      so does a change that touches the tileset's mapping (xtask tests).
- [ ] `no_job_with_private_files_caches_or_uploads_a_build` passes, and
      `zizmor` (the `security` workflow) reports nothing new.
- [ ] The ticket changes no game system (no GDD part to update).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, in `gates/tests.rs`: `the_classifier_reads_each_output` gains
  `content` for each kind of path in step 1, for `crates/core/src/lib.rs`
  (false) and for `THIRD_PARTY_ASSETS.md` (`content` true, `code` false).
- Integration, in its `pin_fold` module, which runs the real script on
  scratch repositories: the `code` helper also returns `content`, and
  `a_fold_that_keeps_the_tree_is_docs_and_another_tree_is_code` checks it
  for the fold and for the other tree. Add a pin-file-only change to a new
  tree, a fold beside a `crates/core/` change (`code` true, `content`
  false), and a new tree beside a change of
  `assets-src/tilesets/tiny_tales.ron` (`content` false). The helper panics
  when no trees were compared: keep every case one that moves a pin.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
