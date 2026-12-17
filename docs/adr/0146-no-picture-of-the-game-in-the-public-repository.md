# ADR-0146: No picture of the game in the public repository

- **Status:** Accepted
- **Date:** 2026-12-16
- **Related tickets:** 1534; 1389 and 1264 (the README's stills and
  intro GIF, removed); 1525, 1456 and 1403 (dropped)
- **Amends:** ADR-0040 (AGENTS.md *Bought art*: "a screenshot of the
  running game … may be committed", Nick 2026-10-05)

## Context

The game's repository is public. Its README showed nine stills and an
intro GIF of the game, and about 310 more pictures of it sat in
`docs/screenshots/` (design mockups), `docs/img/` (pull requests'
pictures) and `docs/design/playdate/`. Pictures in a public repository
are easy to scrape, and a model trained or prompted on them can clone
the game's look. Nick, 2026-12-16: scrub every game screenshot from the
repository to prevent AI cloning.

## Decision

1. **No picture of the game is tracked in the public repository**: no
   screenshot, mockup, PR picture or GIF. A tracked `.png`, `.gif`,
   `.jpg`, `.jpeg`, `.webp` or `.bmp` may only be a file the game is
   built from, under `assets/`, `assets-test/`, `assets-src/` or
   `crates/app/icon/`.
2. **They live in the private repository's `pictures/`**, each at the
   path it had here (`pictures/docs/screenshots/0011-theme-c.png`), so
   a done ticket that names the old path still finds it. A pull
   request's pictures go in `pictures/pr/<ticket>/` on the ticket's
   private branch, and the PR body links them there: only accounts with
   access to the private repository can open them. `pictures/` is not
   in `shuyi.ron`'s `private_assets.folders`, so CI and
   `cargo shuyi private-assets` don't download it.
3. **`cargo xtask check-leaks` refuses a picture outside those
   folders** (`leaks::pictures`), in the tickets' checks of
   `cargo xtask gates` and in CI. It runs without the private content,
   so a fork or a session without access is checked too.
4. **The README has no pictures**, and the tools that made them are gone:
   `shuyi.ron`'s `shots`, their test, `readme-pictures`. Store pages
   (Steam, itch.io) get pictures uploaded there, never from here.
5. **History is kept**: the pictures stay in old commits. Rewriting the
   public history would break every branch, open PR and worktree, and
   GitHub's caches would keep copies anyway (Nick chose not to).

## Consequences

- Design docs link a mockup at its private URL; only Nick and those with
  access see it. The text around each says what it shows.
- A reviewer of a PR without access to the private repository sees no
  pictures; the game's reviews are its tests (ADR-0007) and Nick.
- The engine's `frame-png --shot`/`--shots` stay (an engine feature); this
  game names no shots.
