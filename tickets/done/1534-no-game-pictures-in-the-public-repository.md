---
id: "1534"
title: "No game pictures in the public repository"
type: infra
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 1534 — No game pictures in the public repository

## Context

The repository is public (`ibasho-corp/visions-of-shuyi`). Its README
showed nine stills of the game (`shots/`, ticket 1389) and an intro GIF
(`docs/img/intro.gif`, ticket 1264), and about 310 more pictures of the
game sat in `docs/screenshots/` (design mockups), `docs/img/` (PR
pictures) and `docs/design/playdate/` (Playdate mockups). Anyone can
download them, and a model trained or prompted on them can clone the
game's look. Nick, 2026-12-16: scrub every game screenshot from the
repository to prevent AI cloning, and drop ticket 1525 (re-shooting the
README's stills for the 16:9 console) in its place. Only the files of
the current tree go: git history is not rewritten (Nick's choice).

This reverses AGENTS.md's *Bought art* allowance (Nick, 2026-10-05: "a
screenshot of the running game … may be committed"). The game's own
embedded files (`assets/`, `assets-test/`, `assets-src/`, the app icon)
are the build's inputs and stay.

## Nick input

None. He chose the scope (every game picture, current tree only) on
2026-12-16.

## Scope

**In:**
- Delete 1525 from `tickets/open/` (dropped, not done).
- Move every committed game picture out of the public tree into the
  private repository, at `pictures/<its old path>` (so
  `docs/screenshots/0011-theme-c.png` becomes
  `assets-private/pictures/docs/screenshots/0011-theme-c.png`), as a
  private pull request with its pin file (`content-change` skill): the
  design records keep their mockups where Nick can see them.
- The README without pictures; `docs/design/*.md` and the other live
  docs name the picture's private path in text instead of embedding it.
  `tickets/done/` and `docs/research/` are history and stay as they are.
- The tooling that made the README's pictures goes: `shuyi.ron`'s
  `shots`, the shots' test, `readme-pictures` (`crates/tools`) and its
  `xtask` entry, `docs/img/README.md`.
- AGENTS.md *Bought art*, the skills and the open tickets that tell an
  agent to commit a picture now say: pictures of the game go in the
  private repository's `pictures/`, or are shown to Nick outside git
  (artifact pages, the PR's chat), never committed here.
- A gate refuses a new `.png`, `.gif`, `.jpg` or `.webp` outside the
  game's file folders (`assets/`, `assets-test/`, `assets-src/`,
  `crates/app/icon/`).
- An ADR records the rule.
- Ticket 1403 (the intro GIF's clip joiner) is dropped: its GIF is gone.

**Out (do not do):**
- Rewriting git history or force-pushing.
- Store pages (Steam, itch.io) and their pictures: they are uploaded
  there, not committed.
- `frame-png` itself and the engine's `shots` feature (an engine tool,
  still used for pictures kept elsewhere).
- Editing `tickets/done/` or `docs/research/`.

## Implementation steps

1. Private repository: add `pictures/` with the moved files, a
   `README.md` saying what it is; pin file via `cargo xtask assets-pin
   --add`.
2. `git rm` the public pictures; rewrite the image embeds and paths in
   the live docs.
3. Remove `shots` from `shuyi.ron`, the test
   `the_readme_s_shots_are_what_the_game_draws`, `readme_pictures.rs`
   and its dispatch, help text and `xtask` list entries.
4. The gate: a check in `cargo xtask gates --fast` listing tracked
   pictures outside the allowed folders.
5. ADR, AGENTS.md, skills (sync with `scripts/sync-agent-skills.ps1`),
   open tickets.

## Acceptance criteria

- [x] `git ls-files '*.png' '*.gif' '*.jpg' '*.webp'` lists only files
  under `assets/`, `assets-test/`, `assets-src/` and `crates/app/icon/`.
- [x] Every moved picture is in the private repository's `pictures/`,
  pinned by this PR's pin file.
- [x] The new gate fails on a picture added elsewhere (its test).
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the new gate's check on a list of paths.

## Completion notes

- 319 pictures (14 MB) moved to the private repository's `pictures/`,
  at their old paths, with a `README.md`; private branch
  `t1534-pictures`, pin file `assets-private.d/t1534-pictures.rev`.
  `pictures/` stays out of `shuyi.ron`'s `private_assets.folders`, so CI
  and `cargo shuyi private-assets` don't download it.
- The README lost its intro GIF, its two tables of stills and the
  Playdate mockup. Design docs link each mockup at its private URL
  (`https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/…`),
  which resolves once the private PR lands.
- Removed: `shuyi.ron`'s `shots`, the test
  `the_readme_s_shots_are_what_the_game_draws`, `readme-pictures`
  (`crates/tools/src/readme_pictures.rs`, its dispatch, help, test,
  the `gif` dependency and xtask's list entry), `docs/img/README.md`.
- The gate is in `check-leaks` (`leaks::pictures`), run before the
  content is read, so it also runs without private access; test
  `a_picture_outside_the_games_files_is_found`.
- Dropped with this ticket, by Nick's request: 1525, and 1456 and 1403,
  which only served the README's stills and GIF.
- 0179's step about the 0495 pictures is dropped (they are private now).
- History is not rewritten (Nick's choice): old commits still hold the
  pictures.
- ADR-0146 records the rule; AGENTS.md *Bought art*, `ascii-art`,
  `run-gates` and `work-ticket` say where pictures go now.
- No game system changed: no GDD edit.
