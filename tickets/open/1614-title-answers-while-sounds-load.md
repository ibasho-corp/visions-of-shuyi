---
id: "1614"
title: "The title keeps drawing and takes keys while the sounds load"
type: bug
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1614 — The title keeps drawing and takes keys while the sounds load

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code. Nobody has seen it in a browser yet, so step 1 reproduces it.

In the engine's main loop (`crates/app/src/lib.rs`), the first frame of
the title is drawn, and then `platform.start(...).await` runs
`Player::load` (`crates/platform/src/audio/player.rs`) before the loop
goes on. `Player::load` loads every sound of the manifest one after
another. On the web each file also waits for the browser's own decoder
(`web::vetted` in `crates/app/src/audio/in_house.rs`), which asks for the
answer once a browser frame, and is then decoded again by the game.

The game's `audio.ron` makes 40 such loads, of 38 different files
(`sfx/menu_move.wav` and `sfx/knife_stab.ogg` are each loaded twice). So
on the web:

- **Expected:** the title shows, stays, and answers the first key press.
- **Actual (from the code):** for at least 40 browser frames (0.67 s at 60
  a second) plus two decodes of every sound, the game doesn't run. Keys
  are ignored on a screen that asks for one, and the picture is probably
  black, because macroquad clears the screen at the start of each frame
  and nothing draws over it.

`docs/targets.md`, *The web's start*, doesn't show it: that timing used a
package without the game's content, which stopped at a content error
before any sound loaded. On a desktop the same wait delays the title's
first frame; how long was not measured.

## Nick input

None on design. **The engine change needs his OK first:** ask before any
engine ticket or pull request (`engine-change` skill).

## Scope

**In:**
- Reproducing and timing it on a web build that has the game's content.
- An engine change (Nick's OK first, the `engine-change` skill): the sound
  player loads its bank in the background while the app keeps stepping,
  drawing and reading input.
- The game's pin move, and the new timing in `docs/targets.md`.

**Out (do not do):**
- Loading the long looped sounds only when first played (1616). Either
  order works: this ticket removes the wait for every file, 1616 removes
  the long decodes.
- A smaller `.wasm` and the size budget (1617), the page's loading bar
  (1618). If 1617 is done, update its timing instead of adding a second.
- Changing any sound, volume or cue.

## Implementation steps

1. Reproduce: serve a web build with the game's content (`cargo shuyi
   private-assets` first, then `cargo shuyi web --release` with no
   `wasm-opt` on `PATH`: it stalls on Nick's machine). Keep the tab
   visible, since a hidden one pauses the game's loop. Record the time
   from the title's first frame to its second, take a screenshot between
   the two, and press a key in between. If the title doesn't stall,
   write what you measured in the Completion notes and stop there.
2. Ask Nick for his OK on the engine change, with the measured time. What
   the engine needs, in words that name no game:
   - Loading the sound bank returns at once, and the app's loop runs while
     the sounds finish.
   - On the web, all the browser's checks start together and are polled
     together, so 40 files cost a few frames, not 40.
   - Decoding is spread so that no frame waits for the whole bank (a
     worker thread on native, a limited amount a frame on the web). On the
     web one long file is itself decoded in parts over several frames: six
     of the game's loops are 40 seconds each.
   - Each different file is loaded once and shared by the cues that name
     it.
   - A stated rule for a cue asked for before its file is ready. Suggested:
     a one-shot sound is dropped, never played late; a looped sound starts
     as soon as it is ready if it is still wanted.
   - A file that fails still gives its one warning.
3. In the engine, write the failing test first: a fake sound backend whose
   loads take several frames. Then follow `engine-change` for the pull
   request; Nick merges it.
4. In the game: move the pin past it (`engine-change` §7), run step 1 again
   and write both timings in `docs/targets.md`, *The web's start*, saying
   which build and connection they are from.

## Acceptance criteria

- [ ] The PR gives the time between the title's first and second frame on
      the web with the game's content, before and after; after, no gap is
      longer than 100 ms on the same machine.
- [ ] A key pressed right after the title's first frame acts on the web
      build, and no black frame follows the title.
- [ ] Engine test: with a backend whose loads take N frames, frames are
      presented and input arrives during them.
- [ ] Engine test: a bank whose cues share a file loads that file once.
- [ ] Engine test: a one-shot and a looped cue asked for too early follow
      the stated rule.
- [ ] The game's sound tests pass unchanged.
- [ ] No game system changes, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Engine: the three tests above, with a fake backend.
- Game: the existing sound tests; the timed web run is by hand and is
  recorded in `docs/targets.md`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
