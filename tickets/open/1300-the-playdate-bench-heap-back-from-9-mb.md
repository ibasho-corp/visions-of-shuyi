---
id: "1300"
title: "The Playdate bench stops converting pictures the Playdate leaves out: its peak heap is 9.6 MB of 10"
type: infra
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1300 — The Playdate bench stops converting pictures the Playdate leaves out: its peak heap is 9.6 MB of 10

## Context

Found by 1285 while reading the `bench` numbers since the pin move of
2026-11-17 (PR #732). The Playdate's peak heap in every `cargo shuyi
bench` scenario went from 5.7 MB to 9.3 MB (`battle-*`; 5.4 to 9.0 for
`dialogue-portrait` and `options-menu`) between PR #742 (0445, still
5.7 MB) and PR #746 (0812, the chapter title card, 9.3 MB). The
color targets didn't move (5.0 and 4.7 MB). On 2026-12-20 it was 9.6 MB in
every battle scenario (run 50688796552). The Playdate's budget is 10 MB
(`docs/targets.md`), so 0.4 MB is left. **Do this one soon:** heap isn't on
the bench's list of known overruns (`KNOWN_OVER`), so the next picture under
`assets/title/` may turn the `bench` job red for a file the Playdate never
ships.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the cause,
from reading the code. It is very likely, not proven. Only the bench's
session carries the extra heap; the device doesn't:

- `session_on` in `crates/tools/src/game_tools.rs` calls
  `Pictures::of_the_bundle` (`crates/tools/src/playdate_images.rs`), which
  decodes and converts every picture of the **PC's** bundle inside the
  measured program. That includes `title/chapter_name.png` (912 × 294),
  `title/chapter_line.png` (448 × 144) and `title/campfire.png`.
- The Playdate's build converts at compile time and reads the results in
  place, and `crates/content/playdate-bundle.txt` leaves those three out.
- `chapter_name.png` is converted as a full-screen backdrop, enlarged to
  about 1086 × 350: about 6.6 MB of buffers at once by a tally of the code,
  against about 2.1 MB for a normal backdrop.
- The bench reports the most heap since the program started, so a peak at
  the start hides what the battle itself holds.

The two lettering sheets are only 1.33 MB decoded, which doesn't alone
explain 3.6 MB, so one check confirms the cause before the fix is trusted.

## Nick input

None.

## Scope

**In:**
- `Pictures::of_the_bundle` skips the pictures that `playdate-bundle.txt`
  leaves out. `frame-png --playdate` calls it too and gets the same.
- One check that this was the cause: the peak heap with and without the two
  lettering sheets, or a heap reading by tag.
- The conversion's own peak kept out of the battles' number, if it still
  hides it after that (step 4).
- `docs/targets.md`'s table from the PR's `bench` summary, and its sentence
  that says 1300 finds what holds the heap.

**Out (do not do):**
- The Playdate's frame instructions (1248, 1299), and what the bench draws
  each frame (1622, which edits `session_on` too; either order works).
- Turning on `trpg-content`'s `playdate-bundle` feature for the tools: it
  embeds a second, one-bit copy of the pictures, and the session would still
  read the PC's bundle.
- Changing the chapter card's look (0812, Nick's pick).

## Implementation steps

Expected size: about 15 production lines.

1. Read the peak heap of the Playdate's `battle-idle` (`cargo shuyi bench
   --scenario battle-idle --no-instructions`), then again with
   `title/chapter_name.png` and `title/chapter_line.png` skipped by hand in
   `of_the_bundle`. If it doesn't fall by about 3 MB, take a heap snapshot
   by tag (the `shuyi-perf` skill), say in the Completion notes what holds
   the rest, and fix that instead.
2. Give `trpg_content::bundle` a function that says whether the
   **Playdate** leaves a path out. `bundle::left_out` can't be used as it
   is: it asks the installed bundle, here the PC's, which leaves out
   nothing. The list is already generated for every build
   (`PLAYDATE_LEFT_OUT`), but compiled only without `std`, with the
   `playdate-bundle` feature or in tests; the list alone is small, so widen
   its `cfg`, not the tables' of files.
3. In `of_the_bundle`, skip those paths before anything is decoded. Look at
   `cargo shuyi frame-png --playdate` of the title and of a chapter's card
   before and after: a Playdate skin that asked for a skipped picture would
   now show nothing, as on the device.
4. If the peak is still at frame 1 and over 6 MB, the conversion of the
   kept pictures sets it. Convert before the heap's high-water mark is
   reset, so that the bench measures the battle. Nothing resets the mark
   today: `CountingAlloc::reset_peak` exists, but the tool program's counter
   (`shuyi_alloc_count::global`) doesn't offer it. That needs an engine
   change (Nick's OK first, the engine-change skill): a way for a tool
   program to start its heap peak again once a session is ready.
5. Add the test, read the PR's `bench` summary, update `docs/targets.md`.
   A test that counts the heap reads its own thread's count
   (`shuyi_alloc_count::global::thread_reading()`, engine 3929, PR #877),
   never the process's: libtest's main thread allocates during a test.

## Acceptance criteria

- [ ] The PR's `bench` job shows the Playdate's peak heap at or under
      6 MB in every scenario, or the Completion notes name, with a reading,
      what holds the rest and why it isn't the lettering.
- [ ] The Completion notes give the peak with and without the two lettering
      sheets.
- [ ] A test fails if the Playdate session converts or loads the lettering
      sheets.
- [ ] `docs/targets.md` has the new numbers.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration (`crates/tools`): `Pictures::of_the_bundle` holds no picture
  that `playdate-bundle.txt` leaves out (`title/chapter_name.png`,
  `title/chapter_line.png`, `title/campfire.png`), and still holds a
  portrait and a backdrop.

## Completion notes

*(Filled in by the session that completes the ticket.)*
