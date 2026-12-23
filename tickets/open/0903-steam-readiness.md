---
id: "0903"
title: "Steam readiness: steamworks feature flag, depot build script, Deck check"
type: research
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0903 — Steam readiness

## Context

Steam is the end goal after Chapter 1 proves fun
([ADR-0009](../../docs/adr/0009-distribution.md)). Steam needs a Steamworks
partner account and a $100 app fee — Nick's decision and money.

**This can start now.** It waits for nothing: Valve's test App ID 480 is
enough for all the code, and the account, the store page and the real App
ID are 0943's. Whether the `steamworks` crate links with the toolchain that
releases use (step 0) is the one unknown of the Steam build, and it is
cheap to learn early.

**Machine-made content:** 0943 pastes 0907's text into the content survey.
Nothing to do here.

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
the real App ID. **Who uploads what:** this ticket only documents the flow
in `docs/steam.md` (either order with 0945: whichever comes first writes
it, the other builds on it). **0945** builds the upload job, with the app
and its depots as inputs, and uploads the demo with it: the game's side of
engine#3321. The full game goes up by running that same job, a step of
**0947**'s runbook with a ticket of its own. Submit the release build
about 6 weeks before launch: Valve's review can take two weeks (0947 too).

**Amended 2026-12-22 (full audit):** the blockers were removed, CI checks
the game against the engine's Steam Deck profile (step 3), Nick is asked
how the game opens the first time (below, step 5), and Steam Cloud became
a real piece of work (step 2b), with the achievements question (step 2c).
Found by the full audit of 2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md)).

- **The Deck isn't checked.** `shuyi.ron`'s `targets` lists desktop, web
  and playdate, so CI's `cargo shuyi check --target all` never reads the
  engine's `targets/steam-deck.ron`: 1280 × 800, text at least 9 px and
  12 recommended, everything reachable from the pad.
- **The number it would check is generous.** `text_px` is 16, the font's
  cell height, as the engine defines it (`TargetSetting`). The letters
  (Terminus, `assets-src/fonts/ter-u16n.bdf`) are 10 px tall for capitals
  and 7 for small letters without a tail. If the Deck's rule is about the
  letter's height, 16 passes a game Valve might not. Valve's own page
  wasn't read: do that first.
- **The first window doesn't fit a small screen.** With no record of the
  last window, the game opens at `Window::console(.., 1, 40)`
  (`crates/app/src/main.rs`): 1320 × 760 inside, about 1336 × 799 with a
  usual Windows title bar and borders. A 1366 × 768 laptop has about 720
  rows above the taskbar, so the bottom rows, the key help, are hidden;
  1320 is also wider than the Deck's desktop (1280 × 800). On a 4K
  monitor the same window is a third of the screen's width. (Computed,
  not seen on such a machine.) After that first time the game reopens as
  the player left it, so only the first launch is in question.

**Steam Cloud is more than a checkbox.** Steam's Auto-Cloud needs no code:
the developer lists folders and file patterns on Steamworks. But:

- **The folder differs by system** (ADR-0116): `Documents\My Games\Visions
  of Shuyi` on Windows, `$XDG_DATA_HOME/tactical-rpg` on Linux
  (`~/.local/share/tactical-rpg`). A save crosses between a PC and a Deck
  only with a *root override*.
- **The folder holds more than saves:** logs, crash reports and `exports\`,
  and a log may hold the player's account name (`docs/session-records.md`).
  Patterns only include files, so narrow ones keep these on the machine.
- **Each key is two files:** `<key>.ron` and its backup, `<key>.ron.bak`. A
  key whose `.ron` is gone is read from the `.bak` (the engine's
  `FileStorage`, `crates/app/src/storage/native.rs`). So the backups must
  sync with their files, or a save deleted on one machine comes back on the
  other, a used-up suspend save included.
- **Two machines can both make profile 1** (ADR-0069). The list of profiles
  is one file, `profiles`, and every first launch makes `p1`. Two machines
  that first played offline then hold two different players' files under the
  same names. What the game does with a mix of them isn't tested; this is
  read from the format.

**One Steam client** (the engine's redundancy sweep of 2026-11-28): engine#3037 (parked) plans the one
Steam client in `shuyi-app`: start-up that fails gracefully,
`RestartAppIfNecessary`, the callbacks each frame, the overlay check and
the GNU link check. Its scope already says the game's pin bump drops
step 1's start. While 3037 is parked, write step 1 as small as it can
be, behind the `steam` feature only, and don't grow it: whether to
unpark 3037 is Nick's (engine#3527 asks him). Step 2's upload flow is
engine#3321's job in `release.yml`: point the docs at it.

## Nick input

**Decision** (`ask-nick`, before step 5): the first time the game is
started on a computer, how does it open? The session names a real game
beside an option only after checking how that game opens.

- **A. A window that is never bigger than the screen**, and the largest
  whole step that fits (twice as big on a 4K monitor). Downside: small on
  a small laptop, and the engine can't read the screen's size yet.
- **B. Full screen from the start** (recommended for Steam). The picture
  fills 720p, 1080p, 1440p and 4K exactly. *Options* or the full screen
  key gives the window. Downside: some players dislike a game that takes
  the whole screen unasked.
- **C. Ask once**, "Window or full screen?", beside the first launch's
  keyboard layout question. Downside: one more question before the title,
  and the question itself still has to open somehow.
- **Or describe your own.**

If he picks B, ask in the same message whether the itch.io download does
the same (recommended: yes, one rule). The web build isn't part of this.
Cost: small on the game's side for A and B, a small screen more for C;
A and B each need an engine change (step 5).

**Setup:** the Steamworks account, the app fee and the App ID are
0943's. Here Nick only adds a build account for CI if 0945 hasn't (a
dedicated Steam account with 2FA via the `steamcmd` guard flow — the
session will explain exact steps then). Until 0943 gives the App ID,
this ticket can do everything with Valve's test App ID 480.

For Steam Cloud, once the real App ID exists: he types the paths, the root
override and the quotas of `docs/steam.md` into Steamworks' Cloud page,
then **checks on two machines** (his PC and the Deck): save on one, close
the game, open it on the other and go on, then back again; and delete a
save on one and see it stay deleted on the other. This needs 0943 (the App
ID) and a build on Steam. If they aren't there when the rest is done, don't
hold this ticket open: file a small ticket for the check
(`nick_input: setup`, blocked by 0943 and 0945).

## Scope

**In:** the `steam` feature; `docs/steam.md` (setup, upload, Steam Cloud,
the Deck); the tests of mixed saves; the Steam Deck in the target check;
how the game first opens.

**Out (do not do):**
- The Steamworks account, the real App ID and the store page (0943); the
  upload job and the demo (0945); the launch (0947).
- Achievements in code (engine#3036, engine#3037).
- The size of the letters (1714).
- How the web build opens, and the Playdate.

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
2. Research and write `docs/steam.md`:
   - **a. Setup and upload:** Steamworks setup, depot layout, redistributing
     `steam_api64.dll`, the `steamcmd` + `app_build.vdf` upload flow (0945's
     job, above). Decide whether the Deck gets the **native Linux depot or
     the Windows build through Proton**, with the reason: it settles which
     save folder the Deck uses, and which build step 4 checks.
   - **b. Steam Cloud, by Auto-Cloud.** A table of every storage key and file,
     each *sync* or *don't sync*:

     | Sync (each with its `.bak`) | Don't sync |
     | --------------------------- | ---------- |
     | `profiles`; in each profile `p*-slot_*`, `p*-suspend`, `p*-last_save`, `p*-tips_seen` | `logs/`, `crash-*`, `exports/`, and keys of the computer, such as `title_backdrop` and the window's place |

     Read the code for the keys this list misses (`p*-set_up` and `p*-layout`
     are two; `crates/ui/src/profiles.rs`, `keys_from_before_profiles`). Decide
     `p*-settings` and `p*-keybindings`, with a reason: a PC and a Deck may
     want different ones, and Valve advises against syncing settings that
     belong to one machine. Then write what Nick enters: the include patterns
     (narrow, never the whole folder), the root override, and quotas worked
     out from the largest real save times 30 slots a profile. ADR-0116's
     consequence line on Steam Cloud names only the Windows folder: correct
     it.

     **Tests** (`crates/ui`, on an in-memory `Storage`) of what the game does
     when the list and the slots come from different machines:
     - both machines made their own `p1` on first launch, then the list of one
       meets the slots of the other;
     - the list lacks a profile whose slots are there, and the reverse;
     - a slot written by a newer version;
     - `last_save` names a slot that isn't there.

     None may crash or overwrite a save unasked. Write in `docs/steam.md`
     what happens in each. If a clash can lose a save, file a ticket for the
     fix instead of growing this one.
   - **c. Achievements: an idea list, nothing built.** For each idea, what
     has to be counted, and whether the save already holds it. Then file one
     design ticket, "Decide: achievements at launch" (`write-ticket`): now,
     later or never; which kinds (story, feats, long-run counts); whether
     story ones are hidden; whether one playthrough can earn them all; and
     whether the game shows them itself, for itch.io players. It names the
     parked engine#3036 (achievements as data) and engine#3037 (Steam's
     side), and the open question on recruits earned by feats in
     `docs/design/battle-scenes-and-recruitment.md`, which stays there.
   - **Out:** Steam's cloud API in code and a screen to choose between two
     saves (engine#2607, parked).
3. **The Steam Deck, checked in CI.** Add to `shuyi.ron`'s `targets`:
   `"steam-deck": (frame: (1280, 720), scale: fit, text_px: 16)`, the
   profile being the engine's.
   - **Tests** (`crates/tools/src/game_tools/tests.rs`):
     `the_project_declares_the_targets_at_the_consoles_sizes` covers it
     (its size, its scale, the list of targets reached), and
     `each_target_has_its_graphics_tier` and
     `the_title_and_options_follow_the_targets_facts` gain its row (a
     Quit, and no Fullscreen row: its profile is always full screen).
   - **`docs/targets.md`:** its rows, saying that it is declared for the
     display and the controls only. `cargo shuyi bench` gates every
     target listed, so it will also compare the color scenarios with the
     profile's provisional numbers (the desktop's 20,000,000
     instructions, 1 GB of heap). Those measure nothing on a Deck: say
     there is no real budget until engine#3013 measures one.
   - **`text_px`:** the capitals' height, 10, on every target, if the
     engine agrees that this is what the number means. That needs an
     engine change (Nick's OK first, the `engine-change` skill): the
     target check's text size defined as the height of a capital letter,
     or a second field for it. With 10, the desktop, the web and the Deck
     warn ("below the 12 px the target recommends"), which is true today
     and doesn't fail CI (the Playdate recommends 10, so it doesn't). The
     console-size test then compares `text_px` with the capitals' height,
     not the cell's, and allows that one warning and no other. If Nick
     says no, or the engine keeps the cell's height, leave 16 and write the
     letters' real height beside it in `shuyi.ron`. 1714 (how big the
     words are) decides whether the letters grow; whichever lands second
     sets the number to what is drawn.
   - A control the check finds unreachable from the pad is fixed here if
     small, else ticketed.
4. **What a check can't see on the Deck:** controller support already
   exists (0219 input, 0220 button names, 0816 rebinding; decided in
   0032). Document in `docs/steam.md` what's still needed for Deck
   Verified and ticket each gap (1431, a hand cut off at the screen's left
   edge, first reported on the Deck, is a known one and has its ticket):
   controller prompts matching the Deck (0220's names or Steam Input glyphs); sleep and wake in the middle of
   a battle (sound, input, the save); an on-screen keyboard
   where the player types (renaming the lead,
   `docs/design/setting-and-tone.md`, and profile names, 0837):
   **Steam's own gamepad keyboard** (`ShowGamepadTextInput` or the
   floating keyboard), replacing our letter grid in the Steam build
   (Nick, 2026-10-14, `docs/design/options.md`; build it here or ticket
   it); and whether to ship a Steam Input configuration that passes the
   pad through as a gamepad (so 0219's gilrs input keeps working) or adopt
   the Steam Input API with action sets (Steam-only; would need an ADR).
5. **The first launch, as Nick answered.** Record the answer in
   `docs/design/options.md` (beside *A big screen*), then build it or, if
   the engine isn't ready, ticket it with its `engine#` blocker. What the
   engine lacks, each needing an engine change (Nick's OK first, the
   `engine-change` skill):
   - A: reading the monitor's size (its work area) and opening at the
     largest whole scale that fits. It is in engine#3328, parked.
   - B: a way for a game to say it opens full screen when there is no
     record of the window. `conf_from` (the engine's
     `crates/app/src/window.rs`) always opens windowed then. The player's
     `fullscreen` setting, off by default, must start in step with it, so
     Options shows the truth.
   - B and C on Linux: miniquad can't leave full screen there
     (engine#3328 too). Until that is fixed, Linux keeps the window, or a
     player couldn't get back to one.

   Check on Windows at 1366 × 768 (or that resolution set on a bigger
   monitor) and on the Deck in Desktop and Game Mode: how Game Mode sizes
   a 1320 × 760 window isn't known. **Either order with 0945:** the demo
   opens the same way once this is in.
6. Write a new ADR only if the integration approach departs from ADR-0009.

If this looks like more than about 2,000 changed lines (ADR-0101), split off
steps 3 and 5 (the Deck in CI, the first launch) with `write-ticket` before
coding.

## Acceptance criteria

- [ ] `cargo build -p trpg-app --features steam` works in CI on Windows; default build unchanged.
- [ ] With Steam running (App ID 480), the overlay opens in-game (manual check, screenshot).
- [ ] `docs/steam.md` complete: whether the release toolchain links `steamworks`, the upload flow, native Linux or Proton on the Deck and why; a ticket for each Deck Verified gap found.
- [ ] `docs/steam.md` lists every storage key and file as sync or don't sync, and the patterns, root override and quotas Nick enters. No pattern matches a log, a crash report or an export, and every synced key's `.bak` syncs too.
- [ ] The tests of step 2b pass, and a clash that can lose a save has a ticket.
- [ ] Nick's check on two machines passed, or it has its own ticket (blocked by 0943 and 0945).
- [ ] The "Decide: achievements at launch" ticket exists; no achievement is built.
- [ ] `cargo shuyi check --target all` in CI reports `steam-deck` with no
      error, and `docs/targets.md` has its rows.
- [ ] CI's `bench` job passes with `steam-deck` listed.
- [ ] `the_project_declares_the_targets_at_the_consoles_sizes` covers
      `steam-deck`; `text_px` is the capitals' height, or `shuyi.ron`
      says beside it why not.
- [ ] Nick's answer on the first launch is in `docs/design/options.md`,
      and it is built (a first launch on a 1366 × 768 screen shows the
      whole picture, the key help included) or has a ticket naming its
      engine blocker. A second launch still opens as the player left it.
- [ ] GDD part 8 (*Windows and big screens*, and the Fullscreen row's
      default if it changes) says how the game first opens
      (`assets-private/gdd/`, the `content-change` skill).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The mixed saves of step 2b.
- The three target tests of step 3, with the Deck's row.
- If the first launch is built here: with no record of the window the game
  opens as decided and the `fullscreen` setting agrees; with a record it
  opens as the player left it.
- CI: a build with the `steam` feature, and `cargo deny check licenses`
  with it on.

## Completion notes

