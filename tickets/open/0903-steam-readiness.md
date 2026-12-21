---
id: "0903"
title: "Steam readiness: steamworks feature flag, depot build script, Deck check"
type: research
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0816", "0902", "0906", "0908", "0922", "1064"]
nick_input: setup
completed:
---

# 0903 — Steam readiness

## Context

Steam is the end goal after Chapter 1 proves fun
([ADR-0009](../../docs/adr/0009-distribution.md)). Steam needs a Steamworks
partner account and a $100 app fee — Nick's decision and money.

**Blockers added 2026-10-01:** 0906 (the title's trademark check must be
done before the Steam page is created) and 0816 (step 3 assumes controller
input, button names and button rebinding all exist; 0816 is the last of
them and waits for 0220 and 0815).

**Blocker added 2026-10-16:** 0908, the polish of the title's sparks and
the threat arrows that Nick wants "before release" (Chapter 1 playtest
round 3). The sparks moved to 0922 (2026-11-17: a campfire, its
crackle and embers in their place), so 0922 blocks this too.

**Machine-made content (added 2026-10-03, either order with 0907):** if the
build has AI-generated voices, a machine-translated language or both
(`docs/design/voices-languages-and-script.md`), Steam's content survey must
describe them (pre-generated AI content) and the store page's language
boxes must match what ships. If 0907 is done, paste its
`docs/release/store-disclosure.md`; if not, write that paragraph here from
ADR-0045 and ADR-0046 and add a line to 0907.

**After the Act 1 playtest** (re-gated 2026-10-21, 0129): this waited
for the Chapter 1 playtest (0804), which was folded into the Act 1
playtest; it now waits for 1064.

**Added 2026-11-14 (the engine pin move, engine PR #411):** before the
store page or any of its footage goes public, run 1268's reveal kit
(`cargo shuyi reveal prepare`) on the approved captures, with the store
URL in `shuyi.ron`'s `reveal` part.

**Added 2026-12-16 (ticket 1527):** what a finished game has (a title,
menus into play, a pause, settings that rebind the keys, the HUD, a win,
a loss and a restart, the levels, audio cues, credits, no placeholder
text, a web build) is `play.ron`'s ship bar, which `cargo shuyi verify
--complete` checks and the release workflow's `ship-bar` job runs; don't
check those by hand here. Read the job's summary of the build that goes
to Steam: a FAIL there is a ticket (1529–1533 hold today's), not a step
of this one.

**Added 2026-12-21 (the launch research, [`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md)):** the store page
no longer waits for this ticket. It goes up much earlier, as Coming Soon,
so wishlists can start: **0943** owns the Steamworks account setup and
the real App ID, and the demo's upload is **0945**'s (either order with
step 2 here: whichever comes first writes `docs/steam.md`'s upload flow,
the other builds on it). Submit the release build about 6 weeks before
launch: Valve's review can take two weeks (**0947**'s runbook).

## Nick input

**Setup:** the Steamworks account, the app fee and the App ID are
0943's. Here Nick only adds a build account for CI if 0945 hasn't (a
dedicated Steam account with 2FA via the `steamcmd` guard flow — the
session will explain exact steps then). Until 0943 gives the App ID,
this ticket can do everything with Valve's test App ID 480.

**One Steam client** (the engine's redundancy sweep of 2026-11-28): engine#3037 (parked) plans the one
Steam client in `shuyi-app`: start-up that fails gracefully,
`RestartAppIfNecessary`, the callbacks each frame, the overlay check and
the GNU link check. Its scope already says the game's pin bump drops
step 1's start. While 3037 is parked, write step 1 as small as it can
be, behind the `steam` feature only, and ask the engine to unpark 3037
(engine#3527 asks Nick) rather than growing it. Step 2's upload flow is
engine#3321's job in `release.yml`: point the docs at it.

## Implementation steps

0. **The release toolchain is GNU** ([ADR-0108](../../docs/adr/0108-windows-release-builds-with-the-gnu-toolchain.md),
   from 0910): check that the `steamworks` crate and its `steam_api64`
   import library link with `x86_64-pc-windows-gnu` before the steps
   below. If they don't, the ticket says what changes (a separate MSVC
   build for the Steam depot only, or an import library made with
   `dlltool`) and asks Nick if it costs anything. #521 noted this and no
   ticket held it (the retro of 2026-11-08).

1. Add optional Cargo feature `steam` to `trpg-app` using the `steamworks`
   crate: init on startup (fail gracefully → run without Steam), run callbacks
   each frame, show overlay-compatibility check. App ID 480 for development.
   The default build must not require Steam or its SDK. The Steamworks SDK
   redistributable (`steam_api64.dll`) is allowed under Valve's free SDK
   agreement per ADR-0013: record it in `THIRD_PARTY_ASSETS.md` and confirm
   `cargo deny check licenses` passes with the feature enabled.
2. Research and write `docs/steam.md`: Steamworks setup, depot layout, redistributing
   `steam_api64.dll`, `steamcmd` + `app_build.vdf` upload flow, Steam Cloud for
   saves (maps to our storage keys), achievements idea list (don't implement).
3. **Steam Deck:** controller support already exists (0219 input, 0220
   button names, 0816 rebinding; decided in 0032). Document what's still
   needed for Deck Verified and ticket each gap: readable text at
   1280×800; controller prompts matching the Deck (0220's names or Steam
   Input glyphs); an on-screen keyboard where the player types (renaming
   the lead, `docs/design/setting-and-tone.md`, and profile names,
   0837): **Steam's own gamepad keyboard** (`ShowGamepadTextInput` or the
   floating keyboard), replacing our letter grid in the Steam build
   (Nick, 2026-10-14, `docs/design/options.md`; build it here or ticket
   it); and whether to ship a Steam Input configuration that passes the
   pad through as a gamepad (so 0219's gilrs input keeps working) or adopt
   the Steam Input API with action sets (Steam-only; would need an ADR).
4. Write a new ADR only if the integration approach departs from ADR-0009.

## Acceptance criteria

- [ ] `cargo build -p trpg-app --features steam` works in CI on Windows; default build unchanged.
- [ ] With Steam running (App ID 480), the overlay opens in-game (manual check, screenshot).
- [ ] `docs/steam.md` complete; a ticket for each Deck Verified gap found.

## Completion notes

