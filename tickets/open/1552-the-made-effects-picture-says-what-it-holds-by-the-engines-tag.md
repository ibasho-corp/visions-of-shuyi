---
id: "1552"
title: "The made effect's picture says what it holds by the engine's tag, not a row of pixels"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1552 — The made effect's picture says what it holds by the engine's tag

## Context

Ticket 1550 (ADR-0147) made the cloud shadows' frames while the game
runs. The sprite skin paints a frame into one engine `Painted` picture
(`crates/ui/src/map_view/sprite/drift/made.rs`) and makes it again only
when what it shows changes: another frame, another light, another
drift.

The engine's picture table keeps a picture between frames and says
nothing about it but its size, its kind and a count of its changes. So
`made.rs` keeps the answer in the picture itself. The picture is one
row taller than the frame, and the start of that row is a 16-byte label
(`label`, `label_of`): the frame's number, the shade's colour and
darkness, and the drift's seed. A frame narrower than 4 pixels can't
hold the label and is made at every frame. About 30 lines, and the
workaround 1550's engine-friction review named (the row of 2026-12-20
in `docs/engine/friction.md`: estimate 400, measured 360, outcome 2,
ship and follow up).

Engine ticket 4151 gives a painted picture a **tag**: bytes the caller
sets when it makes the picture and reads back from the table, kept
beside the pixels and copied with the picture (`Painted::tag`,
`Painted::tagged`, and `PaintedTable::tagged_or_insert_with`, which
makes the picture only when the table's has another tag). Nick OK'd the
engine request on 2026-12-20.

The two places that go are marked
`// engine-friction: engine#4151, moves (game 1552 deletes it)`.

## Nick input

None. Nothing the player sees changes. It is verified by the tests
below, and nothing is left to judge by playing.

## Scope

**In:**
- ~~Move the pin past engine 4151~~ (done by the pin move of 2026-12-24).
- `made.rs`: the picture is exactly the frame's size, with no row under
  it. `picture` asks the table with the engine's
  `tagged_or_insert_with`. The tag is the label's bytes and the
  picture's size (the label is 16 bytes today; the size was checked
  apart).
- Delete `label_of`, the row's write, and the special case for a narrow
  frame. `label` stays as what builds the tag, or folds into `picture`.
- A frame of the tallest size a picture holds (65,535 rows) is now a
  picture: the row no longer takes one.
- The module doc of `made.rs`, and ADR-0147's decision 3 and its
  consequence "The label row is a workaround", say what the code does
  now, changed as the `write-adr` skill says an accepted ADR is
  changed.
- Remove both markers.

**Out (do not do):**
- Any change to how a frame is worked out (`Clouds::shade`,
  `crates/content/src/effect/clouds.rs`) or to what the player sees.
- The second picture name for a game staged inside another's frame
  (`STAGED`): that is the game's own staging (1550's review: accept).
- A shader for the shade. Engine ticket 4152 asks the engine what a
  shader may fill and what is drawn without one; no game ticket waits
  for it.

## Implementation steps

1. Write the engine-friction estimate first: about 15 lines added and
   about 35 removed in `made.rs`, a net below zero.
2. ~~Check the blocker~~ (in the pin since 2026-12-24). The names landed as
   above: `Painted::tag`, `set_tag` and `tagged`, and
   `PaintedTable::tagged_or_insert_with(id, tag, make)`, which tags what
   `make` returns itself. An empty tag matches nothing, so `make` would run
   at every frame.
3. Rewrite `picture` on the engine's tag. Delete what the Scope lists.
4. Update the tests in `crates/ui/src/map_view/sprite/drift/made/tests.rs`:
   - `the_picture_is_the_frames_shade_in_the_clouds_colour` and
     `the_made_frame_tiles_the_whole_map` expect a picture of the
     frame's own size;
   - `a_picture_of_something_else_is_made_again` keeps its cases (it
     reads the revision, not the label) and expects sizes without the
     row: (32, 32), (32, 16) and (16, 34);
   - `a_frame_too_narrow_or_too_big_for_a_picture` loses its narrow
     case (a narrow frame is kept like any other) and its tallest
     picture is 65,535 rows.
5. Update the docs the Scope names. Remove the markers.
6. Measure with `cargo xtask code-lines` and add the row to
   `docs/engine/friction.md`.

## Acceptance criteria

- [ ] `grep -n "label_of\|checked_add(1)" crates/ui/src/map_view/sprite/drift/made.rs`
      finds nothing.
- [ ] `grep -rn "engine#4151" crates` finds nothing.
- [ ] The picture in the frame's table is the frame's size
      (`the_picture_is_the_frames_shade_in_the_clouds_colour`).
- [ ] A frame 2 pixels wide is made once and kept
      (a test reads the picture's revision over two frames).
- [ ] Stepping a quick battle with cloud shadows shows the same frames
      as before: the snapshots under `crates/ui/tests/it/snapshots/`
      that show them change only in the picture's size and hash, or
      not at all.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `made/tests.rs` as step 4 says; a new test for the narrow frame
  kept.
- Property: none.
- Snapshot / integration: `crates/ui/tests/it/cloud_shade.rs` and the
  map skin's snapshots pass, re-recorded only where the picture's size
  shows.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
