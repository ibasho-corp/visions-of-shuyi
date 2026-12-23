---
id: "1658"
title: "The dialogue screen: portrait frames with no gap, and auto-advance and sound beds that behave under a question or a scene"
type: bug
milestone: M6 Story & dialogue
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1658 — The dialogue screen: portrait frames with no gap, and auto-advance and sound beds that behave under a question or a scene

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Files are under
`crates/ui/src/`.

1. **The place shows inside the portrait frames** at window scale 1, the
   size the game opens at (seen: `cargo shuyi frame-png --scene
   ch01_prebattle --wait 8 --scale 1`). `assets/ui/frames.ron` puts the
   portrait's frame 43 px outside its box, for a border drawn at 1.5x. At
   scale 1 the border is drawn at 1x, so 9 px at the sides and top and about
   1 px below stay unpainted. Scale 2 is clean, and the only one tested.
2. **The face is off center in its frame**, at every scale: the box starts
   8 px from the screen's side (`LEFT_X`, `screens/dialogue/glyph.rs`), the
   frame needs 43, so the engine squeezes the frame's outer side. The face
   sits about 16 px off the frame's middle.
3. **The log's help line can't be read** in the picture look: its words are
   printed on the window's gold border (`screens/dialogue/log/glyph.rs`).
4. **Auto-advance drops voiced lines** (`auto_advance` and `Clip`,
   `screens/dialogue.rs`). `Clip` counts silence all the time, so a line is
   gone at once when "Skip scene?" is answered No after its clip ended, and
   0.5 s after the log closes if moving in the log cut its clip off.
5. **A clip that never sounds** (late or missing) counts as ended after
   0.5 s, so a long line leaves as soon as it is typed.
6. **A battle's sound bed stops fading when a scene covers it.** Its level
   moves only when a screen calls `ambience::play`, and a scene with no place
   of its own doesn't. A scene at the start of a fight keeps the bed at
   about 97%, though `docs/design/audio.md` says it stops in a fight. Today
   only `ch01` has a bed; later chapters get theirs (1336 onward).
7. **The script preview leaves the ambience playing** on Cancel. 1309 stops
   only the music (`StoryPreview::update`, `story_preview.rs`).

## Nick input

None. Fix 5 changes on purpose what 0863 chose (its test
`a_clip_that_never_sounds_counts_as_ended`): a line nobody heard now waits
its reading time, as `docs/design/options.md` (*Auto-advance*) has for a
line with no clip. Say so in the PR. Verified by the tests below and
before/after `frame-png` pictures.

## Scope

**In:**
- The seven fixes, and one sentence in `options.md` for fix 5.
- The debug portrait viewer (`debug/portrait_viewer.rs`) draws its two faces
  with the conversation's `draw_face`, so new art is checked in the real
  frame; its own `FRAME` and `LISTENER_DIM` go.
- The save list and the import list print their slot range on the same kind
  of border (`screens/save/glyph.rs`, `screens/save_import/glyph.rs`): look,
  and if it can't be read, put it on a plate (`frames::title_at`).
- The title's characters shot (`cinematic/faces.rs`) uses `draw_face`, so it
  gets the fill of fix 1; its places and speed stay.

**Out (do not do):**
- Script text, and the auto-advance times.
- Frames squeezed as they slide past the screen's edge in the title (0885).
- The frame's picture and size, the glyph look's layout, and the Playdate's
  skin, which has its own frames.
- The rest of the title and the cinematic's map shots: no portrait frame.

**With other tickets:** 1413 and 1414 move auto-advance and the sound bed to
the engine and "change nothing heard". They wait for the engine; in this PR
add a line to each that these tests must stay green, and to 1414 that the
engine's `SoundBed` must go on fading on frames when no screen plays it (if
it can't, that is an engine change: Nick's OK first, `engine-change` skill).
1616 changes how the beds' files load, not `ambience.rs`; either order
works.

## Implementation steps

Expected size: about 110 production lines, less about 25 in the viewer.

1. **Fill** (`draw_face`, only when `look.frame` is some): before the panel,
   fill the cells 2 columns left and right of the box and 1 row above and
   below with the frame's fill (`look.bg`). That stays under the 43 px frame
   at every scale. Do it inside the `paint_lifted` closure and grow the
   rectangle given to it, as only that rectangle is copied back. The name
   plate is painted after, on the row below.
2. **Center**: in the picture look put the left box at column 6 (48 − 43 =
   5 px from the side) and mirror the right one. The frame's outer edge stays
   about where it is; it gets its full width.
3. **Log**: in the picture look end the panel higher and print the help on
   the free last row, as other screens do; `frames::place`'s doc has the
   rule for a window above a bar.
4. **Auto-advance**:
   - a clip's silence counts only while the page could move on: it starts
     over while text types or a question is open;
   - when the log cut the scene's own clip, on closing drop `clip` and reset
     `waited_s`, so the page waits its reading time from there;
   - a clip not heard within `VOICE_WAIT_S` leaves the line under the
     reading-time rule; if it does start late, the voiced rule applies again;
   - `voice()` doesn't start a line while "Skip scene?" is open: today
     Cancel during an opening starts the first line under the question.
5. **Sound bed** (`ambience.rs`): keep the target (full or silent) in `Bed`;
   split the level's step out of `play` into `tick(ctx, dt)`; call `tick`
   where `DialogueScreen::ambience` returns early for a scene with no place
   or ambience of its own.
6. **Preview**: where `StoryPreview::update` stops the music as a scene
   leaves the screen, also call
   `crate::ambience::leave(ctx, DialogueScreen::NAME)`.
7. **Viewer**: two `draw_face` calls. Each frame needs about 45 columns and
   3 rows above its box, so move the listener right and both down.

Write each behavior's test first and see it fail.

## Acceptance criteria

- [ ] At scales 1, 2 and 3 no pixel of the place shows between a portrait's
      frame and its box, on all four sides of both portraits.
- [ ] Both frames are whole, with the face in the middle.
- [ ] No frame picture covers the log's help words.
- [ ] After "No" to "Skip scene?", a voiced line whose clip has ended stays
      its 0.5 s pause; after the log cut its clip, its reading time.
- [ ] A line whose clip never sounds waits as long as a silent line.
- [ ] A scene at the start of a fight has no bed under it after 0.6 s.
- [ ] The glyph look's snapshots don't move, but for the debug viewer's.
- [ ] 1413 and 1414 have their new lines. No GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- `screens/dialogue/glyph/tests.rs`: two speakers over a bright place, drawn
  to pixels at scales 1, 2 and 3; the frames' whole rectangles on screen.
- `screens/dialogue/log/glyph.rs`: no frame sprite over the help's cells.
- `crates/ui/tests/it/auto_advance.rs`: a question held past the clip's end;
  the log opened, moved and closed; a long line whose clip never sounds
  (replaces 0863's test); Cancel in an opening asks for no voice.
- `crates/ui/tests/it/ambience.rs`: a scene at the start of a fight: the
  bed's last volume is 0 with the scene still open; a scene opened 0.1 s
  into a battle: the bed reaches full under it.
- `crates/ui/tests/it/story_preview.rs`: a scene with a bed: Cancel stops it
  once, Cancel again brings it back, the scene's end stops it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
