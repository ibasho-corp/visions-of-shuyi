---
id: "0945"
title: "The demo on Steam, in time for Next Fest (and a Steam Playtest if chosen)"
type: infra
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0939", "0943"]
nick_input: setup
completed:
---

# 0945 — The demo on Steam, in time for Next Fest

## Context

A demo was part of 9 of the 17 successful launches in the research of
2026-12-20
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md)),
released 2 weeks to about 10 months before launch, and Next Fest is
confirmed for 4 of them (Survival Log, FrostBound, Cheap Car Repair,
WindStop). The report recommends the public demo about 2 months before
the chosen Next Fest, patched in public every week (Slotbound, Survival
Log's "Improvement Plan" posts). A game takes part in Next Fest once,
before release, and needs a public demo for it.

The game already has a Chapter 1 demo (0914, `docs/design/demo.md`; on a
password-protected itch.io page, 0915). Which slice the Steam demo is,
which Next Fest, and whether a Steam Playtest runs first are 0939's
answers. The Steam page (0943) gives the App ID; a Steam demo is a
separate app attached to it.

**Uploads.** A Steam build goes up with `steamcmd` and an
`app_build.vdf`. 0903 documents that flow and engine#3321 puts it in
`release.yml`. Either order: if 0903's `docs/steam.md` exists, reuse it;
if not, write the demo's upload steps in `docs/steam.md` here and add a
line to 0903 to build on them. The demo doesn't need the Steamworks SDK
in the build (0903's `steam` feature); if 0903 is done, the demo may use
it.

## Nick input

**Setup** (his account and acceptance; the agent clicks nothing that
agrees or submits):

1. In Steamworks, create the demo app under the game's app (and the
   Playtest app if 0939 said yes); tell the session their App IDs.
2. Register for the Next Fest 0939 chose before its deadline (the
   session gives the date and the link).
3. Add a build account for CI if 0903 hasn't (`steamcmd`'s guard flow).
4. Review and press the buttons that release the demo.

## Scope

**In:**
- The demo build's depot and its upload (by hand first, then in
  `release.yml` beside `demo.yml`'s itch push).
- The demo's store page fields in `docs/release/steam-page.md` (0943's
  file): short text, its own capsule from 0941's set.
- The calendar: demo out about 2 months before the Next Fest, a weekly
  patch-notes post as a Steam event (Nick posts it), in
  `docs/release/next-fest.md`, with the Next Fest's dates and deadlines
  read from Steamworks.
- The Playtest app's build, if 0939 chose one.

**Out (do not do):**
- Changing what the demo holds (`docs/design/demo.md` is decided; a new
  slice is a ticket after 0939).
- Press and creator outreach (0946).
- The full game's depots and the Deck (0903).

## Implementation steps

1. Read `docs/design/launch.md`, `docs/design/demo.md`, and Steamworks'
   documentation on demos, Playtest and Next Fest.
2. Write the upload steps and the depot layout; upload the demo once by
   hand with Nick's build account.
3. Add the Steam push to the demo workflow, skipped and green without
   its secret (as the butler steps are).
4. Write `docs/release/next-fest.md`: dates, deadlines, the patch cadence
   and Nick's to-do list.

## Acceptance criteria

- [ ] The demo uploads to its Steam app from CI (a run's log shows the build ID), and is skipped, green, without the secret.
- [ ] `docs/release/next-fest.md` has the chosen Next Fest's dates and deadlines with their source, and the weekly cadence.
- [ ] The demo's page fields are in `docs/release/steam-page.md`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- CI: the demo workflow's dry run passes with the Steam step skipped (0175).

## Completion notes
