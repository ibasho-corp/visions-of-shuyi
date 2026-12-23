---
id: "1052"
title: "Playdate: package the builds and sell them on itch.io (one purchase, every language)"
type: infra
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0901", "0062", "1064", "1170"]
nick_input: setup
completed:
---

# 1052 — Package the Playdate builds and sell them on itch.io

## Context

Nick: sell the Playdate version on **itch.io first**, beside the Windows
build (players sideload it), then apply to Panic's Catalog (1053). One
purchase gets all the language builds: "On itch.io that is one page with
a download per language" (`docs/design/playdate.md`, *Selling it*, Q6).

0901 publishes the PC releases to itch.io with butler. A Playdate game
also needs launcher pictures (a card and an icon, shown in the device's
game list); 0062 decided how they look. The Playdate SDK licence lets us
sell the game anywhere but forbids "Playdate" or "Panic" in the game's
name without permission (ADR-0070, *Context*).

**The package is the engine's.** `cargo shuyi export playdate` writes
`pdxinfo` from `shuyi.ron`'s `app` part, the launcher's card and icon,
`NOTICES.txt`, the `.pdx` and its zip. 1170 moves the game onto it, so this
ticket waits for 1170 and writes no packaging code of its own.

**Nothing may leave through GitHub.** The `.pdx` holds the private content
and the bought art, and this repository is public: anyone can download its
releases and its runs' artifacts
([ADR-0117](../../docs/adr/0117-the-games-content-from-the-private-repository-in-every-build-that-has-it.md) §4,
[ADR-0127](../../docs/adr/0127-no-github-pages-and-no-github-releases.md)).
The package goes to itch.io from the job that builds it, as 0901's do.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): no
GitHub release or artifact, the build on sale has the bought art, and the
engine's export does the packaging.

**After the Act 1 playtest** (re-gated 2026-10-21, 0129): this waited
for Nick to play Chapter 1 on his Playdate (1050), which was folded
into the Act 1 playtest; it now waits for 1064.

## Nick input

**Setup:** Nick decides with the agent whether the Playdate build goes on
the same itch.io page as the PC game (another download on the same
purchase) or a page of its own, and the price if separate (a store
choice, not a design rule; ask with the question pop-up). If the page is
new, Nick creates it on itch.io (exact clicks written in the PR) and adds
its name to the release secrets as 0901 did.

## Scope

**In:**
- **Launcher assets:** `card.png` (350 × 155), `icon.png` (32 × 32) and
  the launch image as 0062 decided (`playdate.md`, *One-bit pictures*:
  the card is the Bayer-dithered title backdrop Fields B at dusk with the
  logo in white; the icon the block S of `SHUYI`,
  the private repository's `pictures/docs/design/playdate/0062-icon.png`; the launch image the card's look
  at 400 × 240; no animation, no wrapping paper), in the `.pdx`'s `launcher/` folder
  (`pdxinfo`'s `imagePath`). `shuyi.ron`'s `app` part names the first two
  (`playdate_card`, `playdate_icon`). The export writes no launch image
  yet: that needs an engine change (Nick's OK first, the `engine-change`
  skill): a launch image beside the card and the icon. Ship without it if
  it isn't there, and say so in the Completion notes. No picture of the
  game is committed here (ADR-0146): one made from the game's or bought art
  is kept in the private repository.
- **`pdxinfo`:** nothing to write; check that what the export takes from
  `shuyi.ron`'s `app` part is right for a sale (name without "Playdate" or
  "Panic", author, bundle ID, version, build number). The bundle ID never
  changes once a build is out.
- **A Playdate job in `.github/workflows/release.yml`**, shaped like
  0901's package jobs:
  1. check out the private content **and** the art
     (`./.github/actions/private-assets`, `required` on a real release);
  2. install the SDK and the ARM compiler as `ci.yml`'s `playdate` job
     does (1755 has the SDK's download checked);
  3. `cargo shuyi export playdate --release` with the `private-assets`
     feature, as 1170 set it up for this target (`ci.yml`'s job builds
     without the art, so its command isn't the one to copy);
  4. check the package: `scripts/check-release-package.sh` learns the
     `playdate` target, and fails when the bought portraits are missing;
  5. push the zip to its butler channel with `./.github/actions/butler`,
     from the same job. A dry run builds and checks, and pushes nothing.

  It is a job of its own because `cargo shuyi export --plan` marks the
  Playdate "checked only": the engine's reason is that the SDK's license
  doesn't let CI download it, yet `ci.yml` downloads it from Panic and
  caches it. Read the license (ADR-0070) before adding the job. If it
  doesn't allow this, the export and the push run by hand on a machine with
  the SDK, and `docs/releasing.md` gets the exact commands.
- **Channels:** `playdate-en`, then `playdate-ja` and `playdate-zh` on the
  page Nick chose. Languages whose build doesn't exist yet (1049 not done)
  are left out; 1049 adds them (add a line to 1049 if this lands first).
- **No `.pdx` or zip** goes to a GitHub release or an artifact. The run
  keeps only the export's report and the package's line of `SHA256SUMS`, as
  for the other packages.
- **Store text:** a Playdate section on the itch.io page: how to sideload
  (Panic's sideload page at `play.date/account/sideload/`), which
  device revisions it was tested on (Rev B), and screenshots of the
  running game, uploaded to the page and never committed here (ADR-0146).
- Checks that the `.pdx` zips are what Panic's sideload page accepts
  (upload one to Nick's own account as a test: Nick does this).

**Out (do not do):**
- Catalog (1053).
- Changing the PC release.

**Carve:** none.

## Implementation steps

1. Read 0901's workflow, ADR-0070, 0062's launcher answer.
2. Ask Nick where it sells (pop-up); write the setup steps if needed.
3. Launcher assets, the `app` part, the release job and its package check.
4. A dry run (`workflow_dispatch`): it builds and checks, pushes nothing and
   leaves no `.pdx` in its artifacts.
5. A test release (a pre-release tag) to check the channels while the page
   is Draft or Restricted; Nick sideloads the zip downloaded from itch.io.

## Acceptance criteria

- [ ] A release pushes the Playdate zip of each language that exists to its
      butler channel, and a dry run pushes nothing.
- [ ] The run's artifacts hold no `.pdx` and no zip of one, and no GitHub
      release is made.
- [ ] The packaged build has the bought portraits, and the job fails if the
      private art is missing (shown once by running the package check on an
      export made without the art).
- [ ] The downloaded zip sideloads and runs on Nick's Playdate.
- [ ] The itch.io page has the Playdate downloads and text.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The package check on an export with the art and one without.
- Manual: the dry run's artifacts; test release; Nick's sideload.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
