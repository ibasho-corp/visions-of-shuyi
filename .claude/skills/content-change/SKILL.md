---
name: content-change
description: This game's rules on top of the engine pack's shuyi-private-files for its content and story documents in the private assets repository — its names (`assets-private/content/`, `story/`, the base pin `assets-private.rev`), the ticket in each name, the change's own pin file `assets-private.d/<branch>.rev` (`cargo xtask assets-pin --add`) that the game's merge lands (ADR-0135), `check-leaks`, editing a content RON file with `patch` then `check`, and the dialogue pause. Read shuyi-private-files first for the steps (checkout, `--no-track` branch, the private pull request, never in public), then this for the game's names and for where its pin differs from the template's §4 and §5. Use when a ticket edits, adds, renames or removes a file in `assets-private/content/`, `assets-private/story/`, `assets-private/gdd/` (the game design document, AGENTS.md rule 11) or the bought art, when a pin file or `assets-private.rev` conflicts or fails CI, or when a `private-land` issue is open. Not for the engine (engine-change).
metadata:
  version: "3.2"
---

# Change the private content

**Read [`shuyi-private-files`](../shuyi-private-files/SKILL.md) first.** It
holds the steps a Shuyi game with private files follows: the checkout,
a branch there made with `--no-track`, never pushing the private `main`,
pushing by the branch's full name, the private pull request, and what
never goes in public. Its pin steps (§4's `--pin`, what the pin carries,
§5) are **not** this game's: here a change adds its own pin file, and
the game's merge lands the private pull request (below, ADR-0135). This
skill holds only what is this game's (ADR-0117).

## This game's names

`cargo shuyi private-assets` reads them from `shuyi.ron`'s
`private_assets` (`checkout`, `pin_file`, `folders`), so the commands work
as written; the skill's text uses the template's names. Read them as:

| `shuyi-private-files` says | This game has |
| -------------------------- | ------------- |
| `private/` | `assets-private/` |
| `private.rev` | `assets-private.rev` |
| `private/files/`, laid over `crates/game/files/` | `assets-private/content/`, laid over `assets/` (but `content/tests/`, never embedded: ADR-0118 §3) |
| `private/docs/` | `assets-private/story/`: beats, bible, characters, outline, ledger, and `story/design/`; and `assets-private/gdd/`, the game design document (its `README.md` says when and how to update it; not mirrored to the writer) |
| the private repository | [`ibasho-corp/visions-of-shuyi-assets`](https://github.com/ibasho-corp/visions-of-shuyi-assets) |
| `the_private_files_are_the_checkouts`, `cargo clean -p <crate>` | `bundle.rs`'s test that every layer is its folder, `cargo clean -p trpg-content` |
| the game's gates (`shuyi-gates`) | the `run-gates` skill |

The checkout also holds `game/` and `test/`, the **bought art**. Its
files need a credit (ADR-0051) and the gates never read them (ADR-0040
§5), but a change to them lands the same way: a branch, its pull
request, a pin file. The run-gates test `every_bought_file_has_a_credit`
refuses a bought file without a credit (`--add` doesn't check it). Never put a content
file in `game/`, or bought art in `content/`. The tools that read
`assets/` from disk read the content over it too (`cargo xtask
check-script`, `voice`, `cargo shuyi check-keys`, `lint`).

## Edit a content RON file with `patch`, then `check` (ticket 1497)

Change a battle, world map, skirmish pool, the class table or the item
table with the MCP tool `patch` (`cargo shuyi patch`), never by
rewriting the file:

1. `patch` with the file and no ops answers its `hash` and the `kinds`
   that read it (`battle`, `world map`, `skirmish pool`, `class table`,
   `item table`). No kind means it is plain RON to the tools: check
   the path.
2. `patch` again with RFC 6902 ops (values as RON text) and that hash as
   `base`. The game's loader of that one file reads the new text: an
   op that breaks it (an enemy off its map, a class the file doesn't
   have) is refused with its line and nothing is written. Keep the
   answer's `inverse`: sent with the new `hash` as `base`, it restores
   the file's bytes.
3. Then `cargo shuyi check`: `patch` checks the file it edits against
   the others, never the others against it (a class renamed that a
   battle still names).

`.map` and `.dlg` files aren't patched (engine ticket 3783): edit them
by hand, then `check`.

## Art for the tileset: commit the sources, the land packs the sheet (ADR-0141)

The packed tileset, `game/tilesets/tiny_tales.png` and `.ron`, is made by
`cargo xtask tileset-import` from the mapping
(`assets-src/tilesets/tiny_tales.ron`, in the game) and the bought
pictures in `library/`. **No branch commits it**: two changes that each
packed it would conflict on the one image (ticket 1468). So:

1. Put the bought pictures in `library/` on the private branch, and
   commit only them (`git -C assets-private add library`).
2. Add the mapping rows in the game's branch.
3. To see the art, run `cargo xtask tileset-import` and `cargo run -p
   trpg-app --features private-assets`. Leave the two files it writes
   uncommitted: `cargo xtask assets-pin --add` ignores them and refuses a
   branch that commits them (put them back with `git -C assets-private
   checkout origin/main -- game/tilesets/tiny_tales.png
   game/tilesets/tiny_tales.ron`), and `--resolve` puts them back.
   `cargo xtask tileset-import --check` says whether the checkout's sheet
   is what the mapping packs.
4. After the game's merge, `private-land.yml` lands the private pull
   request, packs the sheet on the private `main` (`Pack the tileset for
   the game's …`) and folds `assets-private.rev` to it. Until then a
   fresh checkout's sheet lacks the new rows; no pull request's CI reads
   it (ADR-0040 §5).

A change to the importer, or a mapping row that uses art already in
`library/`, has no private branch at all: the merge packs it the same
way. If the pack fails, the `private-land` issue says so.

## The ticket in every name

- The private branch: `t<NNNN>-<slug>`, after the game ticket.
- Its commits: `[NNNN] <what changed>` (`git -C assets-private add
  content story gdd`).
- The private pull request's title starts with `[NNNN]`: it becomes the
  title of the merge commit `private-land.yml` makes on the private `main`.
- Its body names the game ticket, says the game's merge lands it (don't
  merge by hand), and links the game's pull request by full URL
  (`https://github.com/ibasho-corp/visions-of-shuyi/pull/<N>`). The game's
  names `ibasho-corp/visions-of-shuyi-assets#<N>` and its pin file.

## Its own pin file, and the merge lands it (ADR-0135)

This game differs from `shuyi-private-files` §4 and §5 here: **a change
never edits `assets-private.rev` and never runs `private-assets --pin`**.
Several asset tickets run at once, and that one line made each wait for
and conflict with the others (ticket 0195). Instead:

1. Commit on the private branch and push it by its full name (§3, §4 of
   `shuyi-private-files`).
2. Open its pull request in the private repository, as above. Its body
   also says: "Merged by the game's merge (`private-land.yml`): don't merge
   by hand."
3. Give the change its own pin file, then commit it with the game's change:

   ```bash
   cargo xtask assets-pin --add
   git add assets-private.d
   ```

   It writes `assets-private.d/<branch>.rev`, the pushed head of the
   private branch, and refuses one that isn't pushed. **Push the private
   branch again, then run `--add` again, after every new commit there**:
   CI builds the pinned commit, and the landing refuses a branch that
   moved past it. `--check` warns when they differ.
4. Push the game's branch. CI's private-assets action checks out the
   **effective pin**: `assets-private.rev` merged with every pin file
   (`.github/actions/private-assets/resolve.sh`). Locally, `cargo xtask
   assets-pin --resolve` puts `assets-private/` there (detached), when a
   worktree needs other changes' pins as well as its own. Switch back to
   your branch before you commit there again.
5. Nick merges the game's pull request whenever it is green, in any order
   with the others. `private-land.yml` then merges the private pull
   request with a merge commit at the pinned commit, and folds the pin
   into `assets-private.rev` in a commit of its own on `main`. Nothing
   waits for another ticket, and two pin files never conflict.

**When CI's merge of the pins conflicts** (two private branches edit the
same lines), the message names the fix: merge the private `origin/main`
into your branch (`git -C assets-private fetch origin`, `git -C
assets-private merge origin/main` on the branch), resolve, commit, push,
`--add` again.

**If a landing fails**, an issue labelled `private-land` says why (no
pull request from the branch, a head that moved, a conflict). `main` still
builds with the pin file. Fix what it says, in a game pull request when
the pin file must change, and run the workflow again (Actions → Private
land → Run workflow).

**`assets-private.rev` only moves forward** (0194), and only to the
private `main`: `cargo xtask assets-pin --check` (CI's `tickets` job)
fails on a pull request that points it at a branch commit or back. Only
the fold moves it. A conflict on it means a branch still uses the old
flow: drop the branch's change to it, and `--add` instead.

**An older ticket or doc that says "`cargo shuyi private-assets --pin`
and commit `assets-private.rev`"** means these steps now: `--add` and
commit the pin file. Don't wait for the private pull request to merge,
since nobody merges it by hand. One that says "re-import and push the
private repository" means commit the bought pictures only: the land packs
the sheet (above). "`--pin` accepts the file" in an
acceptance criterion means the run-gates test
`every_bought_file_has_a_credit` passes.

**A pull request from before 0195** that moved `assets-private.rev` to
its branch commit: undo that change (`git checkout origin/main --
assets-private.rev`) and `--add`. If one moved it to the private `main`
after its private pull request merged, it may finish that way.

## What this game adds to "never in public"

- `cargo xtask check-leaks` (ADR-0118 §4, in `run-gates`) finds a tracked
  file that quotes a script line or a map row. A tracked file may name a
  content id, never quote a line, draw a real map or tell the plot
  (ADR-0118 §2). A test that needs plot facts keeps them in
  `content/tests/`.
- No build that embeds the content is uploaded as a workflow artifact
  or kept in the Actions cache (ADR-0117 §4): a new job that checks out
  the content gives its `rust-cache` step `cache-targets: false`, or
  restores `ci.yml`'s `deps-cache` with `save-if: false` and never saves
  (ticket 0198), as the xtask test
  `no_job_with_private_files_caches_or_uploads_a_build` checks.
- **No bare `@word`** in either repository's titles, bodies, commits or
  comments: GitHub reads it as a mention. A dialogue directive goes in
  backticks (`` `@music` ``) or loses its `@`.

## Dialogue is paused

No agent writes or rewords a script line (Nick, 2026-11-08, until the
writer of ticket 0766): a `content/dialogue/` change follows the
`story-writing` skill for what is still allowed, and a writer's change
comes in through the `story-import` skill.
