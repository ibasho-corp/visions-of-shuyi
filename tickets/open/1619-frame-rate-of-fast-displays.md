---
id: "1619"
title: "Fast displays run at their own frame rate, with a Frame rate row in Options"
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1619 — Fast displays run at their own frame rate, with a Frame rate row in Options

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

The game never says how many frames a second it wants, so the engine's
default applies: at most 60 (`GameSettings::DEFAULT_FRAME_CAP`). On a
144 Hz display each frame then stays for 2 or 3 refreshes in turn, so
walks and pans judder, and a key press takes about 25 ms to reach the
screen instead of about 10 (worked out from the engine's
`crates/app/src/pacing.rs`, not measured). On a 60 Hz display nothing
would change.

The engine has everything needed: a saved `Settings::frame_cap`, a
ready-made row (`OptionRow::frame_cap()`: 30, 60, 120, 144, 165 and
240 FPS, Unlimited), and a pacer that waits nothing when vsync already
keeps the frames a period apart. So a cap of **240** lets 60, 75, 120,
144, 165 and 240 Hz displays each run at their own rate, and only holds
back a machine whose driver ignores vsync. The game lists no such row
(`crates/ui/src/screens/options.rs`) and its saved form has no such
field (`SettingsFile`, `crates/ui/src/settings.rs`).

More frames cost power, and most of a battle is a player thinking. The
engine's open ticket 3345 slows a game down while its picture holds
still, but the battle map's picture hardly ever does: drifting effects
change 12 times a second and cloud shadows 8. Hence the second question
below.

## Nick input

**Decision** (`ask-nick`, one message, before building):

1. **The new Options row.** Show a `cargo shuyi frame-png` picture of
   the Options screen with the row in place.
   - **A. `Frame rate`, right under `Fullscreen`** (recommended): the
     engine's own name for it, beside the other display setting. The
     downside: one more row in a long list, until 1549 decides tabs.
   - **B. Another name or place.**
   - **C. No row:** the game picks. The downside: a laptop player can't
     go down to 30 or 60 to save battery.

   Tell him what it shows: the most frames allowed (`240 FPS` by
   default), not the display's own rate; and that the browser version has
   the row too (the cap works there), where it starts at `60 FPS`.
2. **OK to change engine ticket 3345?** In plain words: "while you're
   thinking and pressing nothing, the game would draw fewer frames a
   second, even with leaves and clouds drifting, so a laptop runs cooler.
   Any key brings full speed back at once." The generic feature: `Rest`
   gets a second, optional rate for a game with no input whose picture
   still animates (off by default, ended by any input or `keep_awake`).
   The downside: slow motion the game computes from the clock could look
   a little less smooth while resting.

The default rate is technical: the agent settles it (step 4).

## Scope

**In:**
- `DEFAULT_FRAME_CAP` in `ShuyiSettings`' `GameSettings` impl: 240 on
  native, unless step 4 says otherwise. The web keeps 60 in this ticket
  unless its cost is measured too.
- The cap saved with the settings, so that every older save still loads
  and starts at the new default.
- The row (answers A or B), its texts, and a section in
  `docs/design/options.md` with Nick's answer.
- If he says yes to question 2: engine 3345's text amended, through the
  `engine-change` skill. If not, write that in the completion notes.

**Out (do not do):**
- Building the rest rate, in the engine or here (engine 3345, then a
  game ticket once the pin has it).
- The Playdate: its backend ignores the cap, so the row is in `PC_ONLY`
  (which means "not on the Playdate": the browser shows it). If Nick
  doesn't want it in the browser, leave it out there with a condition of
  its own in `shown_rows`.
- Tabs for the Options screen (1549), making a frame cheaper (1620), taps
  during slow frames (1623).

**Either order:** with 1668 (the settings as one nested record), put the
field where the saved form then is; with 1549, if its tabs are built, the
row goes with the display settings; with 1168 nothing changes, since this
row is the engine's.

## Implementation steps

Expected size: about 40 production lines, 100 of tests, 25 of docs.

1. `crates/ui/src/settings.rs`: `const DEFAULT_FRAME_CAP: FrameCap`
   (`shuyi_ui::frame_cap::FrameCap`) beside `DEFAULT_SCALE`, with
   `cfg!(target_arch = "wasm32")` choosing the web's value, and a doc
   comment saying why 240 ("vsync keeps each display's own rate").
2. `SettingsFile` gets `frame_cap: Option<FrameCap>` with
   `skip_serializing_if = "Option::is_none"`, `Some` only when it isn't
   the default (as `threat_arrows` does); `file` writes it and `from_ron`
   reads it with `unwrap_or(ShuyiSettings::DEFAULT_FRAME_CAP)`. The
   version stays 5: a missing field is the default.
3. `crates/ui/src/screens/options.rs`: `Row::FrameRate` in `Row::ALL`
   (its length goes up by one), its key `options.row.frame_cap` (the
   engine's `FRAME_CAP_ROW`), `Row::option` returning
   `OptionRow::frame_cap()`, and the row in `PC_ONLY`. Texts in
   `assets/lang/en/ui.ron`: `options.row.frame_cap`,
   `options.value.fps` (`"{n} FPS"`), `options.value.unlimited`.
4. **Measure before settling the default.** In a build with the debug
   tools, open `side_company_ledger` in the picture look and leave it
   alone for a minute, once at 60 and once at the display's own rate.
   Record the frames a second (`SHUYI_PERF`), the CPU share and the GPU
   share (Task Manager), with the display's refresh rate. If no display
   over 60 Hz is there, say so and compare 60 with 30 for the cost of a
   frame. Keep 240 unless the display's rate takes more than about a
   third of the GPU or of one CPU core on that machine; then keep 60 as
   the default, with the row offering more, and say so in the notes.
5. Check that nothing counts frames instead of time: play a walk, a fight
   and the text box at 30 and at 240 in the Harness. They must end at the
   same time, give or take a frame.

## Acceptance criteria

- [ ] A new profile's cap is the default chosen in step 4, and a saved
      cap survives a restart.
- [ ] Settings saved before this ticket (versions 1 to 5) load with the
      new default and every other option as it was.
- [ ] The row is where Nick put it, steps through the seven choices,
      follows Keep and Discard and `Restore defaults` like the others,
      and never shows on the Playdate.
- [ ] `docs/design/options.md` has the row's rules and Nick's answer.
- [ ] The measurements of step 4 are in the completion notes.
- [ ] This ticket changes no game system: no GDD part.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`settings.rs`): the default is left out of the saved text; `30`
  and `Off` round-trip; an old save reads the default.
- Unit (`screens/options/tests.rs`): the row's place, its choices, its
  absence on the Playdate, Discard puts the old cap back.
- Integration: step 5's walk, fight and text at 30 and at 240.
- Snapshot: the Options screen's snapshots gain the row.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
