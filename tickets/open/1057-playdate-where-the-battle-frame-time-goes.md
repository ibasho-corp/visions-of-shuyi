---
id: "1057"
title: "Playdate: find and cut where the battle's Game::frame time goes (18 ms a frame at least on the device)"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: setup
completed:
---

# 1057 — Where the battle's `Game::frame` time goes on the Playdate

## Context

1055 made the one-bit render fast (ADR-0077). Its bench run on Nick's
Playdate (Rev B, release build, 2026-10-16, PR for 1055) also logged the
game's own frame:

| A minute on | Frames a second | `Game::frame` min / avg / max | Render and copy avg / max (frames drawn) |
| ----------- | --------------- | ----------------------------- | ---------------------------------------- |
| Dialogue | 19.0 | 2.3 / 14.3 / 53.5 ms | 16.9 / 40.6 ms (53) |
| Battle | 27.3 | **18.2** / 25.5 / **432.3** ms | 17.6 / 25.7 ms (9) |

In the battle the game itself costs at least 18 ms every frame, even on
frames whose picture doesn't change (only 9 of about 1,640 frames were
drawn), so it alone uses most of a 30 fps frame (33 ms); and one frame
took 432 ms. 1033's minute in a battle had a minimum of 4.1 ms, so what
the battle does each frame depends on its state (whose phase, the
cursor, idle motion, the guide). Nobody knows yet where the time goes.
The normal build the same day: battle `Game::frame` 18.1 / 27.5 / 484.6
ms at 29.2 frames a second; a dialogue scene 2.4 / 18.0 / 57.4 ms (1033:
8.8 ms on average), so a scene's frames are worth timing too.

**Measured again on 2026-10-23** (1041's device run, release build with
the bought art, Chapter 1's first battle, the player's phase with a few
fights): three minutes on the battle at 24.3, 14.5 and 17.7 frames a
second, `Game::frame` 3.0 / 19.8 / 477.5, then **27.9 / 54.3 / 253.1**
and 28.3 / 48.1 / 250.1 ms. Nick: "moving the cursor after selecting a
unit, the unit moving after confirming, and in-battle fight scene is
the choppiest. It drops a lot of frames and causes audio hitching."
The fight's render is **1078**'s (engine#3056); the cursor over the move
range and the walk are this ticket's.

The enemy AI's per-command replanning is **1051**'s (a pause before each
enemy acts). This ticket is the rest: the steady cost of a battle frame
in the player's phase, and spikes that aren't the AI.

**These numbers are old.** Since October, 1247, 1251 and 1259 removed most
of the path searches behind the unit menu and the threat arrows, and the
drawing got faster (1261, engine#3056). So a fresh baseline on the current
pin comes first. 1620 removes more repeats and names this ticket in its
`blocks`, so Nick sideloads once, after it.

**Suspects, not causes** (from reading the code):
- Path searches in `Mode::cursor_moved` (`battle/mode.rs`), with a unit
  selected and the cursor stepping onto another unit (1620 removes them).
- The lessons' check of what a unit left can still do
  (`battle/doable.rs`), only while a lesson is open (1620 too).
- `shown_units` (`battle/mod.rs`) copying every unit twice a frame during
  a walk, a fight or an enemy action (1620 too).

They could explain some spikes. None explains the steady 18 ms on frames
that change nothing, so the profile still leads.

**A cost the timers miss:** after every call into the game,
`pd/game_stack.rs`'s `run` walks the whole unused stack byte by byte
(about 34,000 to 42,000 bytes) to learn whether its lowest 256 bytes were
touched. That is outside `Game::frame`'s timer. An unmeasured estimate is
0.5 to 1.5 ms a frame.

Amended 2026-12-22 (full audit): suspects, the stack check, one shared
device run, and a goal for frames that change
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

**Setup** (a measurement, not a check): sideload the bench build as in
1033/1055 and paste the Simulator console after a few minutes in Chapter
1's first battle: move the cursor over a selected unit's range, walk units,
open menus, play a few fights and let the enemy take two turns. One run
serves 1051, 1057 and 1078. Ask for it in the same sitting as 1078's, if
1078 is still open: one sideload and one console paste, with at least a
minute of moving the cursor (this ticket's numbers) and a minute of
fights (1078's).

## Scope

**In:**
- **Measure first, on the device.** Extend the Playdate bench build
  (`cargo xtask playdate --release --bench`, `crates/playdate/src/pd/bench.rs`,
  ADR-0077 §4) to time the parts of `Game::frame` in a battle: input,
  the screen's `update`, building the map scene, the skins painting the
  buffer, anything else the numbers point at. Use the engine's frame
  times and spans (`shuyi_ui::perf`, engine#3063, in the pin since
  2026-10-25), not marks of the game's own: the bench build gives the
  game's context the device's microsecond clock
  (`ctx_mut().set_perf_clock(Some(PerfClock::Real(..)))`) and brackets
  each frame with `begin_perf_frame` / `end_perf_frame`, so
  `Game::frame` times the update and the drawing apart; the parts
  inside them are `Ctx::span("name", ..)` in `trpg-ui`, which reads no
  clock of its own (ADR-0004 holds: the clock is the front end's). The
  report logs the `FrameRecord`s. Record the numbers in the completion
  notes.
- **Spans** around `cursor_moved`, `settle_lessons` (`battle/guide.rs`)
  and `shown_units`, besides the parts above.
- **One shared bench run, on the current pin.** The report keeps frames
  that changed the picture apart from idle ones, and splits the changed
  ones by what was going on: cursor over a move range, walk, fight, menu,
  enemy turn. For each: `Game::frame`, render and copy, and their sum (min
  / avg / max and how many). It also logs what 1051 needs (each enemy
  phase's thinking time in all, and its slowest decision) and 1078 (the
  fight's render phases).
- **The stack check:** `stack::overflowed` (`crates/playdate/src/stack.rs`)
  takes the stack's bytes and checks only the lowest `RED_ZONE` ones, as
  the engine's `shuyi-playdate` copy does; `game_stack::run` calls that.
  `high_water()` stays for the load report and the once-a-minute line. Drop
  this step if 1170 lands first: it brings the engine's version.
- Log the whole update callback's time beside `Game::frame`, so that work
  outside the game's own timers shows.
- Cut the biggest costs where the numbers point, without changing what
  any screen shows or what the game decides (snapshots and play records
  unchanged).
- Find what the 432 ms spike was (log the slowest frame's parts) and fix
  it, or name the ticket that owns it.
- **Goal:** a frame that changes the picture takes at most 33 ms on
  average on the device (`Game::frame`, render and copy together), in each
  of the kinds above but the fight (1078's) and the enemy turn (1051's).
  Idle frames are reported apart and count for nothing here: only 9 of
  about 1,640 frames changed in October's minute, so an average over all
  frames can pass while each cursor step stays slow. If the goal can't be
  reached, record the best reached and what is left in a follow-up ticket.

**Out (do not do):**
- The enemy AI's planning (1051), the fight's drawing (1078), and the
  repeats 1620 removes.
- The render (1055, done) and the loading time (1036).
- Changing the refresh rate (1059 takes the battle map to 50 after
  this), any skin or what a screen shows.

## Implementation steps

**Either order with 1170:** if its engine-backed frontend has landed,
use engine 3090's run report and its draw-phase switch and the engine export route in
place of the old `pd/entry.rs`/`pd/bench.rs` paths below. If this ticket
lands first, 1170 must preserve these spans, measurements and resulting
behavior before disconnecting the legacy frontend. This ticket does not
wait for the optional migration or recreate a game SDK/driver afterward.

1. Read ADR-0004, ADR-0070, ADR-0077 and 1055's completion notes;
   `crates/playdate/src/pd/entry.rs` (`Running::frame`) and
   `src/pd/bench.rs`; `trpg_ui::Game::frame` and the battle screen
   (`crates/ui/src/screens/battle*`).
2. Time a battle frame's parts on the PC first (a release-mode timing
   test like 1055's probe, through the Harness on `ConsoleSpec::PLAYDATE`
   in the first battle, with a real clock by `Harness::set_clock` and
   the records from `Harness::perf`) to know where to put the spans.
3. Add the spans, the split report, the stack check and the bench build's
   clock, build it, ask Nick to sideload and paste the console (one Nick
   turn: also hand him the normal build).
4. Cut the biggest parts; keep every test and snapshot as it is.
5. Measure on the device again; put before / after in the completion
   notes and the PR.

## Acceptance criteria

- [ ] The device numbers per part of a battle frame, before and after,
      are in the completion notes and the PR.
- [ ] Changed frames are reported apart from idle ones, by kind, and
      average at most 33 ms on Nick's Playdate for the cursor, a walk and a
      menu, or the notes say what was reached and name the follow-up ticket.
- [ ] The stack check reads `RED_ZONE` bytes a frame (or 1170 landed
      first), and the whole callback's time is in the report.
- [ ] The run's enemy-phase and fight numbers are in the notes, for 1051
      and 1078.
- [ ] No snapshot, play record or bot result changes.
- [ ] All gates in the `run-gates` skill pass, and the CI `playdate` job.

## Tests required

- Unit: any new timing report lines (`crates/playdate/src/report.rs`),
  changed and idle frames kept apart.
- Unit: `the_red_zone_is_the_bottom_of_the_stack` (`stack.rs`) checks byte
  counts today; replace its body with the engine's: a byte used just above
  the zone is no overflow, one inside it is.
- Property / integration: whatever replaces work done each frame (a
  cache, work done once) gives the same result as before, over the
  Harness's battle frames.
- Manual: Nick's device run.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
