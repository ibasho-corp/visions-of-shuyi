# ADR-0141: The packed tileset is packed by the land, never on a branch

- **Status:** Accepted
- **Date:** 2026-12-04
- **Related tickets:** 1468 (retro of PRs #846–#956, CHURN-2). Amends
  ADR-0135 §4 (the land gains a step) and ADR-0052's output (the packed
  files are no longer committed by the change that packs them).

## Context

`cargo xtask tileset-import` packs every bought tile the mapping
(`assets-src/tilesets/tiny_tales.ron`, public) names into one image,
`game/tilesets/tiny_tales.png`, and writes `tiny_tales.ron` beside it,
in the private repository (ADR-0052). Adding a row moves cells around
the whole image, so two art changes made from one base each rewrote both
files. ADR-0135 merges the changes' pin files and lands their private
pull requests with git merges, and a binary image can't merge: the second
change had to merge the private `main`, pack again and pin again. #879
(0460) did it after #875 (1378): 21 hours open, 7 merges of `main`.
Chapters 2–8's map tickets (1371–1377) will add art in parallel.

The mapping itself is text and merges cleanly. Only the packed output
conflicts, and it is made entirely from the mapping, the bought pictures
in `library/`, the importer's code and the terrain table.

No CI job of a pull request reads the bought art (ADR-0040 §5): only the
release, the itch playtest build and a demo run by hand embed `game/`,
and they build the game's `main` at its pin.

## Decision

1. **A branch commits the sources only.** A change commits its mapping
   rows in the game's branch and the bought pictures in its private
   branch. Neither commits the packed image or its tileset file.
   `cargo xtask assets-pin --add` refuses a private branch whose commits
   change them (against the private `origin/main`), and says how to put
   them back.
2. **The land packs it.** `private-land.yml`, after it lands the pull
   requests (ADR-0135 §4) and before it folds, checks out the private
   `main` (`game/`, `library/`, `content/`) under the game's `main`,
   runs `cargo xtask tileset-import --check`, and when the files are
   stale packs them and commits them (`Pack the tileset for the game's
   <commit>`). The private `main` takes pull requests only (ADR-0117),
   so the commit goes on a branch of its own, `land/pack-tileset-<run>`,
   whose pull request the run opens and squash-merges, as it merges the
   landings, then deletes (ticket 1475: a direct push was refused). The fold then moves
   `assets-private.rev` to that commit (`[pin] Land …`, or `[pin] Pack the
   tileset` when nothing else landed). The workflow also runs when a push
   to `main` changes the mapping or the importer without a pin file.
3. **The check.** `tileset-import --check` packs in memory and compares
   with the files in the checkout, naming each that differs. What every
   build reads at the base pin is what the land packed from the same
   command, so it is what a local `tileset-import` makes.
4. **Locally**, a session still runs `cargo xtask tileset-import` to see
   its art (`cargo run -p trpg-app --features private-assets`). The
   files it writes stay uncommitted: `--add` ignores them, and
   `resolve.sh` puts them back before it switches the checkout.
5. **A failed pack** (the mapping names a picture that didn't land) is
   reported in the `private-land` issue with the landing's failures; the
   fold still lands what landed.

## Consequences

- Two art changes never conflict on the sheet: their pin files merge and
  their private pull requests land in any order. A real conflict is still
  one on a text file both edited, as before.
- Between a game merge and its land (a few minutes), and on a pull
  request, the checkout's sheet doesn't have the new rows. No pull
  request's CI reads it; a session sees its own rows by packing locally.
- The land job builds the game's tool program (several minutes, no
  cache of `target/`: it embeds the private content, ADR-0117 §4) when
  it runs, which is only on art, mapping or importer changes.
- The private `main` gets bot commits that change only the sheet.
- A change to what the sheet is made from that the workflow's paths don't
  list (the terrain table, a palette's tint) is packed on the next run:
  run the workflow by hand (Actions → Private land → Run workflow).

## Alternatives considered

- **Pack at build time from the mapping.** Every build that shows the art
  (local, the release, the web) would need `library/` (65 MB) and the
  importer's code, and the engine's `private-assets` would leave a
  checkout that can't show the art without a second command. More code,
  and an engine change.
- **Keep committing the sheet, and let the merges re-pack it** (a merge
  driver in `resolve.sh`, a local merge in the land). Every CI job that
  merges pins would need the importer and the bought packs, and GitHub's
  own merge of the private pull request can't use a merge driver.
- **A merge queue of art changes.** It orders them, but still re-packs
  each one after the last: the waiting the ticket removes.
