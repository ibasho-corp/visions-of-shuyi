---
id: "0093"
title: "Decide: the player's switches for motion and flashing"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0093 — Decide: the player's switches for motion and flashing

## Context

The test audit before the writer trial (ticket 0766) found that the
design notes promise a setting that doesn't exist. `docs/design/look-and-feel.md`
(*Title screen*, the fire) says:

> With idle motion off (Options) it stands still on its first frame and
> no embers rise *(Claude's starting rule)*.

Ticket 0922's completion notes say the same thing. But the Options screen has no such row.
`crates/ui/src/screens/options.rs`, `Row::ALL` (33 rows on 2026-12-22), has
no motion row, and `docs/design/options.md` has no motion setting either.
0830's completion notes already said: "`options.md` has no
"Reduce motion" or animation-speed setting". The nearest are *Range look*,
whose `Still` stops the ranges' motion, and *Combat animations*.

What exists is a technical switch. The engine's `Ctx::idle_motion`
(`IdleMotion::On`/`Off`) defaults to `Off`, and the engine's platform runner
always sets it to `On` (shuyi-engine `crates/platform/src/app.rs`). The
Playdate does too (`crates/playdate/src/start.rs`). `Off` is only used so
that test pictures hold still (`crates/ui/src/screen.rs`, `loop_clock_s`,
ticket 1290). With it off, all of this holds still today:

- the title's campfire (on its first frame) and its embers, and the intro
  cinematic's embers (`screens/title.rs`, `cinematic.rs`);
- the battle units' idle motion and the map scene's clock
  (`screens/battle/mod.rs`, `clock_ms`, `notes_t`);
- the battle cursor's pulse (held at full brightness);
- the forecast's blinking lost-HP bar (`battle/glyph/forecast.rs`,
  `lost_shaded`; decided 2026-11-16);
- the world map's motion after a move (`screens/world_map.rs`);
- the map's moving tiles and drifting effects: flowing water, swaying trees,
  petals and cloud shadows (1315, 1316, 1550; cloud shadows also have a row
  of their own, `Row::CloudShade`);
- the creatures, the step dust and the hit bursts (1547, 1334, 1333).

With it off, a selected unit's ranges also show at once instead of after
the delay 0923 added.

**Motion that is not in that list** (the fight's plays once per blow, so
it is not idle motion):

- a critical turns the whole stage white: `VEIL_OPACITY` 150 of 255 for
  `VEIL_S` 0.07 s (`screens/battle/stage/glyph.rs`, `stage/motion.rs`);
- a unit that is hit turns solid white for 0.1 s, 0.2 s on a critical
  (`FLASH_S`, `CRITICAL_FLASH_S`), and shakes from side to side every 0.04 s
  for 0.3 s, twice as hard on a critical (`SHAKE_S`, `CRITICAL_SHAKE`);
- the striker's name blinks before each strike, 0.075 s on and 0.075 s off
  (`playback.rs`, `TIMINGS.blink`): about 6.7 times a second. Holding
  Confirm plays the fight four times faster, blink included: about 27 times
  a second. That is a defect whatever is decided below;
- a band of light sweeps across a selected unit's ranges every 2.4 s in the
  default *Range look* (`RangeStyle::Slab`).

Today the only way to avoid the first three is *Combat animations: Off*,
which removes the whole fight scene. (Rates are worked out from the
constants, not measured with a photosensitivity tool.)

**The engine now has the settings.** Its PR #1101 (engine 2340, in the
game's pin since the move to d71b3ed3) adds three player settings, each with a
ready-made Options row: motion (`Settings::motion`: Full or Reduced, read
with `Ctx::shows_idle_motion()`), shake strength (0 to 100) and flashing (on
or off). Its PR #1107 (engine 4153, in the pin too) makes them rule what the
engine itself plays: `Ctx::shake` and `Ctx::flash`, a shake or a flash of the
whole frame. With flashing off such a flash is not gone but faint (at most 64
of 255), and at most three start in any second. On Reduced nothing shakes,
and a wipe or a dissolve between screens plays as a fade.

The settings don't reach the game's own drawing by themselves. The fight's
shake, white shape and white sheet are the game's, so the build reads
`shake_strength` and `flashing` there; the places that read
`ctx.idle_motion` change to `Ctx::shows_idle_motion()`; and `SettingsFile`
(`crates/ui/src/settings.rs`) must save the new fields, which it doesn't
today.

Amended 2026-12-22 (full audit): the fight's flashes and shaking and a
second question were added; Steal the Turn's reduced flash (0086, 1094) is
decided here; one list of what moves, and the engine's ready settings
([report](../../docs/research/2026-12-22-full-audit.md)).

So in the shipped game and the writer demo, a player can't stop the
looping motion (but for the cloud shadows), and can stop a fight's flashes
only by losing the fight scenes. The design note's starting rule assumed a player switch, and
whether one exists is a look and feel choice, so it is Nick's. Not a
blocker for the writer trial (0766): the writers shouldn't look for the
option.

## Nick input

**Decision** (`ask-nick`, asked before anything is built): two questions,
in one message.

**Question 1, the looping decoration:**
*Should a player be able to stop the game's looping decoration (the
title's campfire and embers, units stepping in place on the map, the
cursor's pulse, the forecast's blinking HP bar)?*

- **A. No switch; it always moves.** This is how it works today. Like the
  Fire Emblem games on the Game Boy Advance, where map units always move
  in place and the Options have no way to stop it. The design note is
  corrected to say so.
- **B. An Options row, "Motion: Full / Reduced"** (the engine's row and its
  two values; Nick may pick other words), starting on Full. Like the
  "Reduce Motion" setting on iPhone, iPad and Mac, or Celeste's "Screen Shake" On/Off. On Reduced, everything in
  the first list above holds still. Follow-up question: should the blinking HP
  bar and the cursor pulse stop too, or only the decoration (fire, embers,
  unit steps)? They carry information, so a still version may be needed.
- **C. Option B now, plus, later, starting on Reduced when the computer or
  browser is set to reduce motion** (the web's "reduced motion" preference,
  Windows' "Animation effects" off). The engine doesn't read that yet: its
  open ticket 2377 plans it for the web, Windows, macOS and GNOME. So C
  means B now and the system's default once 2377 is done.
- **D. Describe your own.**

**Question 2, the fights:** *Should there be a switch for flashes and
shaking?*

- **A. As now.** *Combat animations: Off* already removes them, with the
  whole fight scene. Downside: a player whom flashes hurt can't watch the
  fights at all.
- **B. One switch, "Flashes and shake"** (recommended), that drops both but
  keeps the fight, its hit star and its numbers. Downside: someone who only
  dislikes the shake loses the flash too.
- **C. Two switches, one for flashes and one for shake.** Celeste has a row
  for screen shake apart from its photosensitive mode, and the engine's two
  rows are ready-made. Downside: two more rows in a long list (1549 may
  split it into tabs).
- **D. Describe your own**, for example one row for this and question 1's
  motion together, as phones have. Then a calm fight also stops the campfire
  and the units' steps.

With flashes and shake off, *Claude's proposal to show him:* a hit still
shows by its number, its burst and a small step back; the striker's name
lights up steadily; no white sheet or white shape. The ranges' sweeping band
goes with the idle motion (they look as *Still* does).

Rough cost: about 120 production lines plus the Options rows, which are the
engine's. No further engine change is needed, and the pin has the engine's
half.

Show it with `cargo shuyi frame-png` pictures of the title and a battle
frame at two moments with motion on, plus the still frame with it off.
For question 2, a critical hit at its white frame. Stage the battle frame in
a throwaway `zz_` battle file, take `frame-png` at two clock times, and
revert the file before the PR. The pictures are for Nick: none is committed
here (ADR-0146). Never a check after merge: whatever is built
from his answer is verified by tests and pictures.

**Timed presses and Steal the Turn follow the same answer:** the timing ring
(1093), and the white flash and the world draining to grey of a perfect parry
(0086, 1094). 0086 plans to ask about a reduced-flash option of its own:
whichever of the two is worked first asks it once, for both, and the other
points here.

## Scope

**In:**
- The two questions above with their pictures (throwaway, never committed).
- Nick's words and picks recorded in `docs/design/options.md` (a new
  section on motion) and in `docs/design/look-and-feel.md` (*Title screen*):
  the "(Options)" claim is replaced by what he decided.
- The `docs/design/README.md` rows for the Options screen and the title
  screen naming this ticket and its result.
- **Whatever he picks:** a ticket so that the striker's name no longer blinks
  faster while Confirm is held (`Playback`'s flash beat in `playback.rs` and
  the same sum in `stage.rs` divide sped-up time by `blink`). Part of the
  build ticket below if there is one, else a small bug of its own.
- 0086 and 1094 say that their reduced flash follows this ticket's setting
  (or that there is none), and 1093 that its ring does.
- If he picks a player-facing switch in either question: a build ticket in the
  `08xx` block (Options), `blocked_by` this ticket. It names the row, its
  text key, its default, which motions it stops (from the two lists above), its place in
  `Row::ALL` and the Playdate's row list (`PC_ONLY`/`PLAYDATE_ONLY` in
  `options.rs`), and that it uses the engine's settings and rows (or why
  not), saved with the player's profile (`options.md`). Its tab follows
  1549's answer, if that comes first. Only if the Act 1 playtest needs it
  does it say `blocks: ["1064"]`, in its own file.

**Out (do not do):**
- Building the row or changing any code.
- Changing how tests use `IdleMotion::Off` (1290).
- Editing done tickets (0922's notes stay as written).
- Any change to the engine. If the build ticket turns out to need one, that
  ticket says so under `engine-change`, not this one.
- The writer packet (0766).

## Implementation steps

1. Read `docs/design/options.md`, `look-and-feel.md` (*Title screen*,
   the fire and the embers; the forecast's blinking bar), 0922's and
   0830's completion notes, `crates/ui/src/screen.rs` (`loop_clock_s`)
   and the uses of `ctx.idle_motion` (`git grep idle_motion crates`).
2. Read engine ticket 2377 for option C (the pin has held engine PR #1101
   since the move to d71b3ed3). Say in the question when each could ship;
   don't build anything.
3. Render the pictures (a throwaway `zz_` battle file and a `frame-png`
   at two clock times with idle motion On, one with it Off; a critical hit at
   its white frame and just after), then revert.
4. Ask Nick with `ask-nick` (both questions above, and question 1's follow-up
   if he picks B or C there). Expect a second round if he names a different set of
   motions.
5. Record his words and the rule in `options.md` and `look-and-feel.md`,
   update `docs/design/README.md`, and write the build ticket if one is
   needed.

## Acceptance criteria

- [ ] `docs/design/look-and-feel.md` no longer says "With idle motion off
      (Options)" unless Nick decided that such a row exists. It states
      what he decided, in his words or marked as Claude's starting rule.
- [ ] `docs/design/options.md` has a section on motion and flashes with
      Nick's answers to both questions quoted.
- [ ] A ticket covers the name's blink at held speed.
- [ ] 0086, 1093 and 1094 point to this answer.
- [ ] The `docs/design/README.md` rows for the Options screen and the title
      screen name this ticket.
- [ ] If Nick picked a player switch, a build ticket exists in
      `tickets/open/` (`08xx`) with this ticket in its `blocked_by`.
- [ ] `cargo xtask ticket-lint` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (a decision); `cargo xtask ticket-lint`. The build ticket, if any,
names its own tests: a unit test that the game's drawing reads
`Ctx::shows_idle_motion()`, a test that the title's view has no embers and frame 0
with it Off, a test that a critical has no veil, white shape or shake with
flashes off, a test that the name's blink keeps its pace at held speed, and
snapshots of the Options list with the new row on PC and
Playdate.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
