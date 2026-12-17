---
id: "1520"
title: "The opening's picture-look snapshots show 0884's flowing water"
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 1520 — The opening's picture-look snapshots show 0884's flowing water

## Context

`main` is red since ticket 1516 (PR #1048): the test
`title_cinematic::the_storyboard_in_the_picture_look` (`crates/ui/tests/it/title_cinematic.rs`)
fails on all three operating systems in `ci.yml`. The pin's own commit
(`[pin] Land t1516-picture-openings-snapshots`) passed only because its
change set skipped the tests.

1516 recorded the private snapshots of the opening's sprites in the
picture look without ticket 0884's flowing water (PR #1050, merged just
before it): there the map's clock is the cinematic's time, so the test
tileset's water (`tilesets/test_auto.png`, its own tile at `128,0` for
600 ms, then `0,96` 200 ms, `16,96` 400 ms, `32,96` 200 ms: a 1,400 ms
loop) moves in the map shots. The snapshots still show the water's own
tile.

Found while working ticket 1506 (PR #1054, its `Harness problems:` line).

## Nick input

None.

## Scope

**In:**
- Re-record the stale private snapshots of
  `the_storyboard_in_the_picture_look`
  (`assets-private/content/tests/snapshots/`): a private pull request
  and its pin file (the `content-change` skill).

**Out (do not do):**
- Any code change: the frames the test now draws are 0884's, correct.
- The glyph look's opening snapshots (`title_cinematic_<n>_…`, private
  PR 67 of ticket 0266).

## Implementation steps

1. On a private branch `t1520-…`, run the test with
   `INSTA_UPDATE=always INSTA_FORCE_PASS=1` so every snapshot of it is
   written, not only the first that fails.
2. Check each changed water tile against the loop above at the shot's
   time (the cinematic's time in milliseconds, modulo 1,400).
3. Private pull request, `cargo xtask assets-pin --add`, game pull
   request.

## Acceptance criteria

- [x] `cargo test -p trpg-ui --test it title_cinematic::the_storyboard_in_the_picture_look` passes with the pinned private content.
- [x] Every changed tile is the water loop's frame at that shot's time.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: the re-recorded private snapshots.

## Completion notes

Re-recorded two private snapshots; no code changed.

- `title_cinematic_pictures_5_turn_one` (60.0 s): 60,000 mod 1,400 =
  1,200, the loop's last frame, `32,96`, on its 17 water tiles.
- `title_cinematic_pictures_1_party` (8.0 s on the second loop): 8,000
  mod 1,400 = 1,000, the frame `16,96`. Shot 5's failure hid it: insta
  stops the test at the first snapshot that differs.
- The others are unchanged and right: `1_party_later` (14.0 s) is 0 in
  the loop, the water's own tile; the shots before 5 show no water.

No GDD change: no game system changed.

Process note: the pin's landing commit on `main` skipped the tests (its
change set was only the pin), so its green run hid 1516's red one.
