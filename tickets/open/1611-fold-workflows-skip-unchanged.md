---
id: "1611"
title: Private land and the Playtest page skip the pushes that change nothing they build
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1611 — Private land and the Playtest page skip the pushes that change nothing they build

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

A game change with private files merges with a pin file. `private-land.yml`
then lands the private side and pushes a **fold** to `main`, `[pin] Land …`
(ADR-0135). Two workflows do much more than that needs.

**Private land** (`.github/workflows/private-land.yml`; 44 runs from 12-11
to 12-20, 187 job-minutes):

- The fold deletes files of `assets-private.d/`, which is one of the
  workflow's own `paths`. So every fold starts a second run with nothing to
  land: 22 of the 44, of 3.5 to 5 minutes each.
- Its *Pack the tileset* step fetches the bought packs and builds the tool
  program every time, only to run `tileset-import --check`. In run
  50688796411 the landing was done after half a minute and the check five
  minutes later. The tileset really changed once in those runs.
  ADR-0141 says the build runs "only on art, mapping or importer changes".

**The Playtest page** (`playtest-itch.yml`) builds and uploads the whole
web game on every push to `main`, and each push cancels the build before
it. Of 114 pushes from 12-11 to 12-21, 43 were docs-only by CI's
classifier (20 of them folds) and used 201 of its 434 job-minutes. A fold
also cancels its own merge's build 4 to 5 minutes in and starts it again,
so the page is up about 13 minutes after a merge instead of about 8.

## Nick input

None.

## Scope

**In:**
- `private-land.yml`: skip the pack when none of its inputs changed.
- `playtest-itch.yml`: a `plan` job that decides whether to publish, and
  `concurrency` on the `publish` job only.
- `same-tree.sh`: an optional list of folders to compare.
- Tests in xtask, ADR-0141 (§2 and Consequences) and both workflows'
  header comments.

**Out (do not do):**
- How a pull request lands or folds, and what the page's build holds.
- What `changes.yml` counts as docs. 1482 makes `same-tree.sh` compare
  `content/` and `story/` for it, in place of the root trees. Either order
  works: the second one makes 1482's two folders the default when no folder
  is named.
- `ci.yml` (1612).
- 0175 and 0177 plan other changes to `playtest-itch.yml` (a dry run on a
  PR, the art test on PRs). Either order works: a pull request's run never
  publishes and needs no plan.

## Implementation steps

1. **The pack's key** (`private-land.yml`). After *Land the pull requests*,
   a step makes a key of what the sheet is made from and looks it up with
   `actions/cache/restore` (`lookup-only`). Put the key in a small script
   under `scripts/` so a test can run it. It hashes git ids, so it needs no
   private file:
   - in the game, at the checked-out commit: `assets-src/tilesets`,
     `crates/tools/src/tileset_import.rs` and `tileset_import/`,
     `tileset_ron.rs`, `map_sprite_import.rs`, `assets/data/terrain.ron`,
     `assets/data/palette.ron`, `assets/data/palettes`, and `Cargo.lock`
     (the engine's revision and the PNG encoder). Add the content crate's
     code the importer calls: `crates/content/src/` `tileset.rs`,
     `tileset/`, `map.rs`, `terrain.rs`, `palette.rs` and `image.rs`. Check
     the list against what `pack()` in `tileset_import.rs` reads and uses;
   - in the private repository, at a commit the script is given: `library`
     and `game/tilesets`, and `content/data`'s terrain and palette files if
     they ever exist there. For the lookup that commit is `origin/main` in
     `private.git`, after a fresh fetch.
2. On a hit, skip the whole pack step (fetch, apt, build). When the pack
   step succeeds, make the key again from `HEAD` of its own checkout,
   `assets-private/`: that is what was checked or packed, even if the
   private `main` moved meanwhile (a pack changes `game/tilesets`). Save an
   **empty marker file** under it with `actions/cache/save`. Never save content: a public repository's caches
   can be read by a fork's pull request (ADR-0117 §4). A failed pack saves
   nothing, so the next run tries again. A run by hand ignores the marker
   (saving a key that exists already only warns).
   So a fold's own run lands nothing, hits the key and ends green. Its
   push still starts the workflow: `assets-private.d/**` stays in `paths`.
3. The key now sees the terrain table and the palettes. Add those files to
   the workflow's `paths` (not `Cargo.lock` or `crates/content/src/`, which
   change often: the next fold's run catches them, as today), and correct
   ADR-0141's last Consequence, which says to run it by hand for the terrain
   table and the palettes.
4. **Folders in `same-tree.sh`.** Folder names after its four arguments
   compare only those entries of the two root trees (`git rev-parse
   <commit>:<folder>`; one missing from either commit counts as different). With none it
   behaves as today. A commit fetched with `--filter=tree:0` has no root
   tree: fetch what is missing.
5. **The `plan` job** (`playtest-itch.yml`; `contents: read`,
   `actions: read`). It outputs `publish`, and its logic is a script a test
   can run with a stub `gh`, as the 1505 tests in
   `crates/xtask/src/gates/tests.rs` do:
   - Run by hand: publish.
   - Find the newest earlier run of this workflow on `main` whose
     **`publish` job** succeeded, is running or is queued. Read the job,
     not the run: a run that skipped publishing is green too, and a build
     that then failed must not count as published. None found, or its
     commit can't be fetched: publish. A run whose `publish` job isn't
     listed yet is passed over too.
   - Diff that commit with HEAD (fetch it: the checkout is one commit
     deep). Publish when any path changed outside `docs/`, `tickets/`, `.claude/`, `LICENSE`, `*.md`,
     `assets-private.rev` and `assets-private.d/`. Two exceptions count as
     a change: `THIRD_PARTY_ASSETS.md`, which this workflow's
     `private_assets::` test checks the credits against, and any `*.md`
     under `assets/`.
   - If a pin changed, also run `same-tree.sh` with `content game test
     voice`, the folders the build reads (`story/` is in no build). It
     needs the secret `PRIVATE_ASSETS_KEY` and the ssh setup of
     `same_tree` in `changes.yml`: move that setup into a script both use,
     called only when `PRIVATE_REPO_URL` (the tests' local copy) isn't set.
     Trees that differ or can't be compared: publish.
   - Say in a notice why it publishes or not, and against which run.
6. `publish` gets `needs: plan`, its `if:`, and the `concurrency` block from
   the top of the workflow. Make sure a skipped `publish` can't cancel a
   running one: give it a group of its own, by naming the group from
   `needs.plan.outputs.publish` and `github.run_id`. `plan` gets a
   `concurrency` group of its own per ref, with `cancel-in-progress:
   false`, so plans run one after another: otherwise an older push whose
   plan ends late would cancel a newer push's build. (A plan GitHub drops
   from that queue is covered by the newer one, which compares with the
   last published commit.)
7. Update ADR-0141 and the workflows' comments ("Pushes in a row cancel the
   build before them").

## Acceptance criteria

- [ ] After the merge, a run by hand of Private land packs or checks and
      saves the marker; the next fold's run has the pack step skipped and
      ends in under a minute (run ids and times in the PR or the notes).
- [ ] A change to the mapping, the importer, the terrain table, a palette,
      `Cargo.lock` or the private `library/` changes the key; a change to
      `gdd/` or `pictures/` doesn't (test).
- [ ] The saved cache holds one empty file.
- [ ] The plan's tests pass (below), and a docs push to `main` shows
      `publish` skipped.
- [ ] `same-tree.sh` with no folders gives the same answers as before
      (`pin_fold`'s tests pass unchanged).
- [ ] ADR-0141 says when the pack runs now.
- [ ] The GDD needs no change: no game system changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

In `crates/xtask/src/gates/tests.rs`, or a module beside it, on scratch
repositories as `pin_fold` makes them:

- The key script: each input above changes it, and other files don't. A
  second test fails if the workflow's `paths` lack one of the key's game
  files (`Cargo.lock` and `crates/content/src/` apart).
- The plan: a docs push after a published commit doesn't publish; a docs
  push after a code push whose build was canceled or failed does; a fold
  with the same tree while its merge's build runs doesn't; a fold with a
  new tileset pack does; no earlier run, or an unknown commit, does.
- `same-tree.sh` with folders: a change only in `gdd/` is equal, one in
  `game/` isn't.

## Completion notes

*(Filled in by the session that completes the ticket.)*
