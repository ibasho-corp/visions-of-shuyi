---
id: "1078"
title: "Playdate: the fight at 30 frames a second, cut further only if 1057's device run shows it is still slower"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1057"]
nick_input: setup
completed:
---

# 1078 — The Playdate's fight at 30 frames a second

## Context

1041 put the one-bit combat picture on the Playdate
(`crates/ui/src/screens/battle/playdate/stage.rs`). On Nick's Playdate
(Rev B, release build with the bought art, Chapter 1's first battle,
2026-10-23) the fights stutter. Nick: "in-battle fight scene is the
choppiest. It drops a lot of frames and causes audio hitching."

| A minute on the battle, with fights | Frames a second | Render and copy min / avg / max (frames drawn) |
| ----------------------------------- | --------------- | ---------------------------------------------- |
| 1 | 24.3 | 6.9 / 136.4 / 409.3 ms (21) |
| 2 | 14.5 | 6.1 / 169.3 / 637.9 ms (57) |
| 3 | 17.7 | 6.1 / 136.9 / 600.2 ms (29) |

A frame at 30 a second has 33 ms. While a fight plays every frame
changes, and the render was most of its cost: the one-bit renderer drew
a sprite a pixel at a time, with two 64-bit multiply-divides for each
pixel (`shuyi_ui::frame::onebit::draw_sprite`, `Image::sample`), and the
stage has a backdrop 400 × 110 pixels and two fighters up to 160 × 192
each. Engine ticket **engine#3056** (done) gives sprites a fast path: whole
bytes for a picture shown pixel for pixel, as the stage's are, and no
division per pixel otherwise. The game has it since the pin move of
2026-10-29. Row in `docs/engine/friction.md` (1041).

The one later measurement (1044's completion notes, 2026-11-03, a release
build with the fast path): render and copy 7.5 / **44.4** / 84.3 ms (min
/ avg / max, 1,086 frames drawn) over a minute of the title and its
cinematic. That minute mixes the title, map shots and fights, so it is
not a fight's number, but it is far below the table's. Whether a fight is
still over 33 ms is not known.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the measurement comes from 1057's device run instead of a sideload of
this ticket's own, and the ticket closes with the numbers if fights are
already fast enough.

`Game::frame`'s own cost in a battle (27.9–54.3 ms on average in the
same minutes) is **1057**'s, not this ticket's.

**1093** (timed presses) doesn't wait for this ticket: the Playdate build
keeps Timed presses off until this ticket has shown fights at 30 frames a
second.

## Nick input

**Setup** (a measurement, not a check), only if a cut is made: sideload
the bench build once more (Simulator: Device → Upload Game to Device),
play a few fights in Chapter 1's first battle (Tamsin reaches a brigand
on turn 1; the crank rewinds a fight to play it again), and paste the
Simulator console's minute reports. The first numbers come from 1057's
sitting, so nothing is asked before that: one sideload and one console
paste, covering a minute of moving the cursor and a minute of fights.

## Scope

**In:**
- **Read the fight's numbers from 1057's device run** (its completion
  notes): render and copy per drawn frame during fights, with the bought
  art, and the render's phases (`under items` is the sprites). If that
  run didn't tell fights apart, ask Nick for one run of the bench build
  (`cargo xtask playdate --release --bench --private-assets`,
  `crates/playdate/src/pd/bench.rs`) and say why.
- **If a fight averages 33 ms a frame or less, change no code:** put the
  numbers in the completion notes and close the ticket.
- If the fight is still over 33 ms a frame, cut on the game's side
  without changing what the PC shows or what the fight does, in this
  order of preference, each measured: draw the fighters' backdrop band
  once and the fighters over it only where they moved (if the renderer's
  changed rows allow it); a narrower backdrop band (the horizon is
  *tunable*); and, last, a lower refresh rate during a fight only. What
  is cut and what it bought go in the completion notes.

**Out (do not do):**
- The renderer itself (engine#3056; a further engine change gets its
  own engine ticket).
- `Game::frame`'s cost (1057), the enemy AI's planning (1051), the
  refresh rate of the map (1059).
- Changing the look 0062 and 1041 decided (`docs/design/playdate.md`,
  *The combat picture*), except the tunables named above.

**Either order with 1248:** 1248 owns the Playdate frames that stay over
the bench's budget in CI (an attack's first move among them); this ticket
owns the fight's numbers on the device and the game's own cuts to the
stage.

**0184's question 9** asks Nick whether the Playdate's speed work waits
for 1170. If he says 1170 first, add it to `blocked_by`; otherwise:

**Either order with 1170:** if its engine-backed frontend has landed,
measure through engine 3090's `RunReport` phases and the engine export's
bench build, not the retired `pd/bench.rs` and `cargo xtask playdate
--bench`. If this ticket lands first, 1170 keeps its measurements and
any cut it made.

**Either order with 1234:** if 1234 is done, `playdate/stage.rs`'s
`fighter_sprite`, `reach_px`, `result_row` and `int` are one geometry
shared with `stage/glyph.rs`: make this ticket's sprite changes there;
if not, change `playdate/stage.rs`, and 1234 keeps what changed.

## Implementation steps

1. Read 1041's completion notes, engine#3056's, ADR-0077 and
   `crates/playdate/README.md` (*What it measures*).
2. Take the fight's numbers from 1057's completion notes and compare them
   with 33 ms a frame. At or under it: write the notes and stop here.
3. Over it: find which render phase costs the most.
4. Make the cuts in the Scope's order, each measured on the PC
   first (a release-mode timing test of a fight frame through the
   Harness on `ConsoleSpec::PLAYDATE`), then on the device (one Nick turn
   for the bench build and the normal one); run the gates.

## Acceptance criteria

- [ ] The device numbers of fights, before (the table above), from 1057's
      run, and after any cut, are in the completion notes and the PR.
- [ ] A fight renders in 33 ms a frame or less on average on Nick's
      Playdate, or the notes say what was reached and name the
      follow-up ticket.
- [ ] No PC snapshot changes; the Playdate's stage look tests pass
      unchanged unless a tunable changed (then say which).
- [ ] The ticket changes no game system (no GDD edit).
- [ ] All gates in the `run-gates` skill pass, and the CI `playdate` job.

## Tests required

- Unit: a game-side cut keeps the stage's look tests
  (`battle/playdate/stage/tests.rs`) passing, or changes only what the
  tunable changed.
- Manual: Nick's device run, only after a cut.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
