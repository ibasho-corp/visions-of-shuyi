---
id: "0901"
title: Publish releases to itch.io with butler
type: infra
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0906", "0936", "0939"]
nick_input: setup
completed:
---

# 0901 — itch.io publishing

## Context

[ADR-0009](../../docs/adr/0009-distribution.md), as amended by
[ADR-0108](../../docs/adr/0108-windows-release-builds-with-the-gnu-toolchain.md)
(Windows builds with GNU) and
[ADR-0127](../../docs/adr/0127-no-github-pages-and-no-github-releases.md)
(no GitHub Pages, no GitHub Releases): itch.io gets the Windows, Linux and
macOS downloads, pushed automatically on release.

**The full game is never pushed for the browser.** ADR-0009 also planned a
browser build there, but itch.io can't charge for browser play: an HTML
project takes money only as donations, and a paid game must be a
**Downloadable** project (<https://itch.io/docs/creators/html5>). A `web`
channel would give the whole game away. In the browser there is only the
Chapter 1 demo. Its page today (0915) is password-protected and made for the
writer applicants, so a public browser demo needs a project of its own, or
Nick's OK to open that one.

**What it waits for:** 0936 (until it lands, a release run fails on its
macOS package, and the `sums` job with it), 0939 (the price and the launch
plan) and 0906 (the title it may carry in public), and 1758 (the support contact
the page names).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
downloads only, today's release workflow, the upload key in an environment
of its own.

**Machine-made content (added 2026-10-03, either order with 0907):** if the
published build has a machine-translated language or a script written by an
AI model (`docs/design/voices-languages-and-script.md`), the itch page says
so. The AI voices are cut (1770), and 1771 takes them out first. If
0907 is done, use its `docs/release/store-disclosure.md`; if not, leave a
line in 0907 to add the paragraph to the page.

**Added 2026-10-11 (ticket 0413).** Shironejiya's terms (the bandits'
combat pictures, `THIRD_PARTY_ASSETS.md`) ask for a text shipped with the
game that has the site's name (白螺子屋), its address
(http://hi79.web.fc2.com/) and the line that the materials in the game may
not be reused. The credits screen has it in Latin letters (the font has no
kanji); the text file bundled with a release must carry it too, with the
name in kanji.

**Today's `release.yml`** (0158, ADR-0127): a pushed `v*` tag, or a dry run
by hand. Its `package` jobs build and check each package and upload no
package; the run keeps the reports and `SHA256SUMS`, and the debug files go
to the private assets repository. This ticket adds the push to the store's
channels in each package job. If 0948 (each desktop package started once with
no window) is done, the push goes after its step.

**From 0915 (done):** reuse `BUTLER_API_KEY` and
`.github/actions/butler` (butler pinned and checked by its SHA-256, Linux
or Windows), and push from the job that builds the package, as
`.github/workflows/demo.yml` does. The demo's two projects stay separate
from the full game's.

**Added 2026-11-14 (the engine pin move, engine PR #411):** before the
itch.io page leaves Draft or Restricted, run 1268's reveal kit (`cargo
shuyi reveal prepare`) on the captures it shows.

**Added 2026-11-27 (ticket 0460).** Minifantasy's licence (Krishna
Palacio, *Raided Village*: the burning wood's flames, `THIRD_PARTY_ASSETS.md`)
requires the credits to name Krishna Palacio (done in `credits.ron`) and
asks that he be **sent a link to the game on completion**. 0947's launch
runbook owns that step, for whichever store ships first; it isn't done here.

**Added 2026-12-21 (the launch tickets):** the Steam page goes up as
Coming Soon in 0943, well before release. If this ticket is done by
then, the itch.io page's text matches 0943's and goes public the same
day; if not, use 0943's `docs/release/steam-page.md` for the text here.

**The security contact:** if 0938 is done, the page's text carries the
contact it records (`docs/release/eu-cra.md`).

**The upload key.** `BUTLER_API_KEY` is a repository-wide secret, which any
workflow run on a branch of this repository could name. Once the page has
players, only `main` and a release tag should be able to publish to it, so
the key moves into a GitHub environment named `itch`, limited to `main` and
`v*` tags. It has no required reviewer, so nothing waits. `ci.yml`
(`engine-status`) and `private-land.yml` already keep their tokens this way.
The debug-files and story-mirror tokens aren't part of this ticket.

## Nick input

**Setup (≈15 minutes):**
1. Create an itch.io account (if needed) → **Dashboard → Create new project**.
2. Title: the one 0906 cleared; **Kind of project: Downloadable**;
   visibility: **Draft** until the launch plan (0939) says otherwise; the
   price from 0939, as the minimum price.
3. Tell the session the project URL (e.g. `https://<user>.itch.io/<game>`).
4. **Before this ticket's PR is merged:** on GitHub, **Settings →
   Environments → New environment**, name `itch`; under *Deployment branches
   and tags* pick *Selected* and add the branch `main` and the tag pattern
   `v*`; no required reviewers. Add the itch.io upload key there as the
   secret `BUTLER_API_KEY`. (A job that names an environment that doesn't
   exist creates it with no limits, so this comes first.)
5. **After one good run of each workflow that publishes** (step 3 below
   lists them; the release workflow's is the first real release): delete the
   repository-wide `BUTLER_API_KEY` under **Settings → Secrets and variables
   → Actions**.

**One question** (`ask-nick`), unless 0939's answers settle it: is there a
public demo to play in the browser, and is it a page of its own
(recommended: the applicants' page and its password stay as they are) or
the 0915 page opened up? If yes, the store page links to it, and that work
is a ticket of its own (`write-ticket`). It says how the page opens the game
(itch.io's settings, <https://itch.io/docs/creators/html5>):

- **"Click to launch in fullscreen"** (recommended): the picture is as large
  as the browser window allows, and nothing beside it can be clicked by
  accident, which would pause the game (0928). One more click to start.
- **Embedded at 1280×720** with the Fullscreen button, as the applicants' page
  is: a 1920 × 1080 laptop at 150% scaling has 1280 × 720 browser pixels for
  the whole screen, and a 1366 × 768 one has little more, so the help bar at
  the bottom is off the screen there.

Its page is checked at both sizes, *Mobile Friendly* stays unticked (0883
decides what a phone visitor is told), and 0931's and 0932's findings apply.

## Scope

**In:** the three pushes in `release.yml`; the `itch` environment on every
job that uses the upload key; `docs/releasing.md`; ADR-0009's web row.

**Out (do not do):**
- A browser build of the full game on any page that isn't Nick's private
  playtest page (`playtest-itch.yml`, unchanged but for the environment).
- Opening the 0915 demo page, or making a public demo page.
- The other tokens; creating accounts, prices or pages; making the page
  public.

## Implementation steps

1. In `release.yml`'s package jobs for Windows, Linux and macOS (the package
   never leaves its job, ADR-0117 §4): `./.github/actions/butler`, then
   `butler push <folder> <user>/<game>:<channel> --userversion <version>`
   for channels `windows`, `linux` and `mac`. The action knows Linux and
   Windows; add macOS's build (its `darwin-amd64` zip and SHA-256) for the
   `mac` job, and the Linux job runs in the sniper container (check `unzip`
   and `curl` are there). The `web` package is still built and checked as
   today, and pushed nowhere.
2. The push steps read the key and the project (a repository variable, as in
   `demo.yml`) from env; without either they say so and are skipped, green.
   They also have `if: needs.check-version.outputs.dry_run == 'false'`, so a
   dry run (by hand, or a PR that changes `release.yml`, 0175) pushes
   nothing.
3. **The environment.** Give `environment: itch` to each job that uses the
   key: `release.yml`'s `package`, `demo.yml`'s `export`,
   `playtest-itch.yml`'s `publish`, and `story-kit.yml`'s `preview`, which
   uses it too on a by-hand run (0775 moves that push to `demo.yml`; if it is
   done, skip it). Look for others with `grep -rn BUTLER_API_KEY .github`.
   - A job that also runs on pull requests, as a dry run or without
     publishing chooses it by expression, so that those runs name none and
     aren't refused on their branch: `release.yml` only when `dry_run` is
     `'false'` and the target isn't `web`; `demo.yml` only for a by-hand run
     with `publish`; `story-kit.yml` only for a by-hand run;
     `playtest-itch.yml` never for a pull request, once 0175 gives it one.
     Check on a pull request's run that the empty name really means none.
   - Never split the upload into a second job by handing the package over as
     an artifact: artifacts here are public (ADR-0117 §4).
4. `docs/releasing.md`, beside "The demo's itch.io pages": the project's
   settings above, the three channels, the `itch` environment, and that a
   by-hand run that publishes starts from `main` (another branch is
   refused).
5. In the same PR, amend ADR-0009: its web row now means the Chapter 1 demo,
   because itch.io can't charge for browser play; its status line says that
   this ticket, ADR-0108 and ADR-0127 amended it (1754 does that for every
   ADR; either order).

## Acceptance criteria

- [ ] A real release (a pushed `v*` tag) pushes the three channels
      `windows`, `linux` and `mac`, and itch.io shows them; a dry run pushes
      none.
- [ ] A visitor who hasn't paid can't start the full game: the page is
      Downloadable, has no browser build, and a logged-out window can't
      download a package (checked while it is Draft from its settings, and
      again when it goes public).
- [ ] Every job that uses `BUTLER_API_KEY` names the `itch` environment when
      it publishes, and pull-request and dry runs of those workflows still
      pass and name none.
- [ ] The Completion notes say whether the repository-wide key is deleted; if
      it waits for the first release, 0947 has a line for it.
- [ ] `docs/releasing.md` has the project's settings and the by-hand rule, and
      ADR-0009 is amended.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None in the game. `cargo xtask gates` and CI's workflow lint cover the
workflows; a dry run of `release.yml` and a pull request's run of `demo.yml`
show that nothing is pushed.

## Completion notes
