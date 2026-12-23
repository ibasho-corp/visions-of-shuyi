---
id: "1170"
title: "The Playdate front end on the engine's backend with the game's config start and skins"
type: feature
milestone: "Engine: carve"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: setup
completed:
---

# 1170 — The Playdate front end on the engine's backend

## Context

The first friction sweep measured the Playdate front end at 1,735
production lines against 100 (`docs/engine/friction.md`, 1153,
ADR-0070), and the sweep of 2026-11-17
([report](../../docs/research/friction-2026-11-17.md), bucket B5) named
this the next Playdate ticket: every change to `crates/playdate` is one
more copy the cutover must carry. The platform loop, storage, audio,
stack, exporter and opt-in run report all exist in the engine at the
game's pin. The last gaps were closed by engine 2388 (the one-bit look's
missing patterns), 3096 (a package and features per export target) and
3097 (a load in steps), all at the pin. Speed tickets 1057, 1068 and 1078
land on code this ticket disconnects; whether they wait for it is a
ranking call (0182).

**It is too big for one PR** (the start and its stepped load, a Playdate
bake with one-bit pictures and private art, the audio adapter, the export
settings, the disclosure lists, the system menu, report parity, the device
run), so step 1 files two tickets that come first. Neither needs a device
or changes the backend; this one keeps the cutover.

What the cutover must carry:
- **The report.** The game's loading-card and first-frame times, slow
  bundle reads, minute frame/stack report and bench phases come from the
  engine's `RunReport` (3090). Do not delete or silently disable any to
  make this port fit.
- **The time spent in the system menu.** The game's shim
  (`crates/playdate/shim/shim.c`) handles only `kEventInit`, and
  `pd/entry.rs` takes a frame's time as everything since the last update,
  with no upper limit. If the SDK's timer runs on while the system menu is
  open or the console is locked (not checked on the device), a minute there
  is one 60-second frame, and a fight or a cinematic jumps ahead. (A button
  let go there is no problem today: `pads.rs` sees it released on the next
  update.) The cutover brings the engine's handling of the system's pause
  and resume, `Game::set_resumed` on `kEventResume` included (engine #260);
  check that a resume starts the frame time afresh.
- **The allocator has drifted.** The game's `pd/allocator.rs` `dealloc`
  lacks the engine's null check, and the engine wraps its `SdkAlloc` in
  `shuyi_alloc_count::CountingAlloc` in debug builds (heap counts).
- **The look.** `shuyi_platform::OneBitLook` takes a `PatternMap`, where
  the game draws with inks (`onebit::render`, `InkShades`, ADR-0074).
  Build that map over the Playdate palette, `Dots`, `BlackEdged` and
  `Invert` included; 2388's test spells it. No skin in `crates/ui`
  changes.
- **The export.** Name `trpg-playdate` as the `playdate` target's package
  in `shuyi.ron`'s `export` part, with the features its build still
  needs: `bench` by `--with` for the measuring build, and `private-assets`
  only if the library still embeds art instead of reading it from the pack.
- **The load.** The game's data alone took 15,351 ms on the device (1086)
  and the system ends an update after 10 seconds, so the start loads in
  steps (`Boot`, ADR-0111). Give those steps to the engine's
  `Start::in_steps` (each step answers a `Progress`).

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): finished
prerequisites (1182 included) removed, the bake and the system menu split
off (step 1), the 200-line target corrected in 1205, the system menu's
risk is time, not a held button.

What else the session checked, so the next one need not:
- **Storage:** `shuyi_playdate::storage::SdkStorage` keeps the game's
  format exactly (`<key>.ron`, `.ron.tmp`, `.ron.bak`, the same
  good-copy rule and the same move fallback), so an old save loads.
  Since engine #768 (3259, the pin move of 2026-12-01) it is
  `shuyi_ui::storage::KeyFiles` over the SDK's files with
  `RenameFallback::RemoveThenRename`: the protocol of
  `crates/playdate/src/storage.rs` (`good_backup`, `sweep`, the write
  order, `list`'s lone good `.bak`) written once in the engine for the
  desktop and Playdate storage, passing `conformance_suite` and
  `power_cut_suite`. The game's copy holds nothing the engine's lacks,
  so step 4 disconnects it whole and 1204 deletes it.
- **The pack:** the exporter always bakes one with the tool program's
  `GameTools::bake(Some("playdate"))` and moves it into the `.pdx` as
  `game.pack`. The game's `bake` (`crates/tools/src/game_tools.rs`,
  ADR-0120) serves the desktops and the web and **returns an error for the
  Playdate**, whose data `crates/content/build.rs` embeds. Ticket A (step
  1) replaces that error; the load here then reads
  `shuyi_playdate::pack()`.
- **The audio:** the exporter asks for `GameTools::audio("playdate")`
  through the same bake (engine #351); the game has none yet. Ticket A
  gives it `playdate_audio::jobs`'s selection. The baked-sound cache is the
  project's `target/shuyi/audio-v1`.
- **What the Playdate leaves out:** engine #350 (3304, pinned
  2026-11-10) lets the bake take an edition's content root, so a
  Playdate edition ships only its own files. If the Playdate's data
  comes from the baked pack after this cutover, leave out what
  `crates/content/playdate-bundle.txt` leaves out by a content root
  rather than a second list, or say in the completion notes why the
  list stays (ADR-0082).
- **The disclosure:** `shuyi.ron`'s lists name the desktop's and the web's
  pack entries (ADR-0120) and no Playdate files: ticket A adds their
  lines, by hand or by 0180's command if it is done.

The original ticket also promised deleting 754 lines of audio tooling
and 1,422 lines of exporter tooling, besides all platform modules/tests.
That cannot fit one PR. The concrete split is: 1203 independently adopts
audio baking first; this ticket makes the real backend/export cutover;
1204 removes retired SDK/storage sources, 1205 then removes retired
runtime audio/report helpers and verifies the small physical frontend (at
most about 350 production lines, reset from the count this ticket
records), and 1206 removes the retired exporter. They depend
on this cutover and remove only sources already disconnected here.

## Nick input

**Setup, only for the required device measurements:** connect Nick's
existing Playdate by USB, unlock it and leave it on its home screen;
use the installed SDK's console/device tools. If it cannot be connected,
keep the device acceptance pending. Simulator/link success is not a
startup measurement. No purchase, new account or gameplay sign-off.
Tests verify behavior; subjective startup/sound/save/menu feel goes to
1064 if this optional migration lands before that playtest.

## Scope

**In:**
- `shuyi_platform::Start`/`shuyi_playdate::main!`, the game's existing
  loading card/data setup, one-bit look, saved settings and stack size.
  Use the engine's SDK, allocator, panic path, driver, storage and audio.
- **From engine #501 (3316, the pin move of 2026-11-18):** the load in
  steps goes through the engine's `Start::in_steps`, so the game's own
  step loop (`pd/entry.rs`'s `Step::Load` and `Loading`) goes. A step
  that can report its units returns `Progress::Of { done, of }`, which
  draws a bar on the engine's card (the Playdate's display redraws it
  only when its filled part moves). The bar changes the card's look: ask
  Nick (`ask-nick`, the card with and without the bar) before reporting
  `Of`; without his yes, the steps report no count and the card looks as
  today. The loading report's card time (`report.rs`'s `card_shown`)
  stays.
- Wire the game's project settings, ticket A's bake and the library feature
  to `shuyi export playdate`; preserve selected Playdate music, 4x4 Bayer
  stretch/dither policy, data folder and menu/keymap semantics. A/B moved
  to East/West with 2410 in the pin move of 2026-11-01, with the target
  profile and the keymap's `playdate` table: keep them.
- Replace the public xtask build entry with a thin engine-export call
  where compatibility is needed. Disconnect the old plan/modules from
  compilation and execution here; no dead-code allow, no feature that
  still selects the obsolete runtime, no duplicate allocator/panic path.
- Delete the small obsolete heap/stack/pad/menu/picture/screen/text
  helpers and the old `pd/allocator.rs`, `pd/panic.rs` and
  `pd/game_stack.rs` as part of their cutover. Keep the game's card/start
  only where they still describe its actual loading look/configuration.
- Preserve reports/bench output through engine 3090's `RunReport` (on,
  with the game's `load-report.txt` file; phases on in the bench build)
  and compare real before/after startup and minute reports. The old
  bench's reference-render comparison and every-other-minute music pause
  (1055, 1047, both done) retire: the engine's one-bit speed tests prove
  the renderers equal. Retain Chapter 1 host/one-bit tests.
- The files, sounds and system menu that tickets A and B made, used by the
  engine's backend: it adds one item per `SystemMenuN` the keymap binds and
  presses that button when one is chosen. Delete
  `crates/ui/src/game/system_menu.rs` and `crates/playdate/src/menu.rs` if
  B left either in place for the old front end.

**Out (do not do):**
- Bulk deletion of disconnected files: 1204, 1205 and 1206 own the
  bounded cleanup. Record an exact file inventory for each; they must
  not later discover still-running code or remove unsupported behavior.
- Audio converter replacement (1203, done), voice clips (1048),
  sale packaging (1052), AI speed (1051), frame optimization (1057/1059),
  and changing the one-bit skins in `crates/ui`.

**After this ticket:** 1049 (one build per language, the `--lang`
option goes on `shuyi export playdate`, not the old exporter) and 1068
(heap measured through the engine's `SdkAlloc` and loading, not the old
`pd/allocator.rs`) wait on it.

**Either order with 1057 and 1059:** if they land first, verify the engine
keeps their measurements/behavior before disconnecting the old frontend;
otherwise update their ticket paths to the engine-backed frontend here.
The 1056 unwind-section fix is already in engine 3010's exporter.

**Either order with 1062** (which takes over 1060): if it is done, keep
its lesson ticks and placeholders for Danger Zone, Dialogue log and Options passing with the
new `SystemMenuN` bindings; if not, nothing to do here (1062 then reads
the bindings this ticket made).

**Either order with 1221:** if 1221 is done, the one-bit pictures
adapter starts from its `.meta` `convert` data and `ConvertSettings::make`
(engine#2245), or uses the engine's bake directly if it makes the same
files; if not, wire the adapter to `playdate_images` as now, and 1221
moves it.

**Either order with 1227:** if 1227 is done, `crates/playdate/src/start.rs`
already calls `PlatformFacts::builtin("playdate")` (engine#3091): keep
that call, or the engine backend's own facts; if not, keep whatever
`trpg_ui::platform::playdate_facts` call the new start still needs, and
1227 replaces it.

## Implementation steps

1. **Split first** (`write-ticket`): file these two, add their ids to this
   ticket's `blocked_by`, and stop here until both are done.
   - **A. "The Playdate's files and sounds from the game's bake"**:
     `GameTools::bake(Some("playdate"))` and `audio("playdate")` return what
     `cargo xtask playdate` embeds and converts today: `assets/` and the
     content without what `crates/content/playdate-bundle.txt` leaves out,
     the one-bit pictures (`trpg_content::playdate_images`, or 1221's bake),
     the bought art when asked for, and `playdate_audio::jobs`'s sounds and
     music. A host test compares the two sets, file by file; `shuyi.ron`'s
     disclosure gets their lines. The running build doesn't change.
   - **B. "The Playdate's system menu from the keymap"**: bind `DangerZone`,
     `DialogueLog` and `Options` (each `[]` today) to `SystemMenu0`,
     `SystemMenu1` and `SystemMenu2` in `assets/data/keymap.ron`'s
     `playdate` table; rename the text keys `system_menu.danger_zone`,
     `dialogue_log` and `options` to `system_menu.DangerZone`,
     `DialogueLog` and `Options` (what the engine's backend reads) in
     `assets/lang/en/ui.ron` and `assets-test/lang/test/ui.ron`; today's
     `crates/playdate/src/menu.rs` and `pd/entry.rs` take the entries and
     their order from the keymap and turn a choice into a press of that
     button; `Harness::system_menu` (`crates/ui/src/harness.rs`) presses it
     too, and the menu tests in `crates/ui/tests/it/playdate.rs` stay.
     `cargo shuyi check-keys` accepts the table, and help, tips and lessons
     that name these actions on the Playdate read as the system menu, not a
     raw button name (the `keyboard-input` skill). **If today's front end
     can't press those buttons without the engine's backend, don't file B:**
     its work and criteria stay in this ticket.
2. Capture the current device/Simulator package inventory, old save,
   button/chord/menu behavior, audio cues and startup/minute reports.
   Wire the engine-backed library/start
   (`shuyi_playdate::main!(start, stack_bytes = …, report = …)`), context,
   one-bit look and the pack ticket A bakes. Keep SDK ownership in the
   engine. Test after each step; never ship a silent temporary audio
   backend.
3. Switch actual device and Simulator builds to `shuyi export playdate`.
   Preserve private-art feature policy and the current music selection.
   The old `crates/tools/src/playdate.rs` becomes unreferenced for 1206,
   not a fallback.
4. Disconnect legacy SDK/storage/audio/report modules and obsolete Cargo
   dependencies/features. Route preserved reports through the engine.
   Delete what is left of the old system menu (Scope).
   Move only still-relevant game-specific host tests to the new path;
   engine-owned storage conformance and power-cut suites remain run at
   the pinned engine revision, retaining 1196's guarantees.
5. Load the saved pre-port file with the same bundle/data id. Measure
   real startup and minute behavior against step 2's baseline and ADR-0070. Record
   pending device evidence honestly; build-only evidence cannot check it.
6. Give 1204–1206 exact retired-source inventories and update build docs,
   friction/boundary ownership and downstream ticket paths. Record
   `crates/playdate`'s production lines after the cutover (`cargo xtask
   code-lines`), file by file, in the Completion notes and in 1205.

Expected size: about 250–350 added integration lines and small wiring
removals, planned under 1,700 changed lines including tests, docs and the
ticket move, once A (about 700) and B (about 400) are out. Bulk source
deletion is 1204–1206's.

## Acceptance criteria

- [ ] Actual device/Simulator packages use the engine backend/exporter;
      old SDK/allocator/panic/driver/audio/storage/report modules and old
      exporter are unreachable from Cargo and the public build command.
- [ ] A save made before the port loads afterward with the same data
      folder and format; engine storage conformance/power-cut tests run
      at the pin, including rename refusal and torn writes from 1196.
- [ ] A/B help, input/chords, crank notch, menu actions, cues/volumes,
      selected music and one-bit image policy agree with the baseline.
- [ ] Required loading/read/minute/stack/bench evidence remains available
      through engine 3090's report. Real device startup to
      title is no slower than baseline; before/after measurements are in the completion notes.
- [ ] The system menu lists Danger Zone, Dialogue Log and Options from
      the keymap's `SystemMenu0`–`2` through the engine's backend, and each
      does what it did; `crates/ui/src/game/system_menu.rs` and
      `crates/playdate/src/menu.rs` are gone, and the menu tests in
      `crates/ui/tests/it/playdate.rs` pass.
- [ ] A button held when the system menu opens and let go in it is not
      held after the game resumes (`Game::set_resumed` on
      `kEventResume`, engine #260).
- [ ] After 30 seconds in the system menu, opened during a fight and
      during the title cinematic, the first frame passes no more than an
      ordinary frame's time: the fight and the cinematic go on where they
      were.
- [ ] The exact retired-source lists are assigned to 1204–1206, and the
      measured production lines of what stays are in 1205, whose criterion
      starts from them.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Host: existing applicable Chapter 1/start/skin tests, old-save load,
  input/help/menu mappings (system menu through `SystemMenuN` presses)
  and audio schedule comparisons. With the engine's headless platform (its
  fake SDK is private to its own tests): send `SystemEvent::Suspend`, move
  the clock 30 seconds, send `SystemEvent::Resume`, and check that a fight
  and the title cinematic go on where they were.
- Integration: real device/Simulator export and runtime report, plus
  authoritative engine storage conformance/power-cut suite at the pin.

## Completion notes

*(Filled in by the session that completes the ticket: pin, baseline and
runtime evidence, retired-file inventories, deviations and follow-ups.)*
