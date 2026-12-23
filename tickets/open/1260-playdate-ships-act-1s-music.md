---
id: "1260"
title: "Playdate: ship the music Chapters 2 to 8 ask for"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1260 — Playdate: ship the music Chapters 2 to 8 ask for

## Context

The Playdate build ships only the music listed in
`crates/content/playdate-music.txt` (ticket 1047, ADR-0084); a track not
listed plays as silence there, with a warning. The list has Chapter 1's
tracks, and since 1066 the world map's and its towns'. Chapters 2 to 8
(0848 on) added battles and scenes whose tracks aren't listed, so they
are silent on the Playdate (0848's Completion notes say so), and so are
the world map's other places' cues (`side_quest`, `dungeon_tense` is
already in). Nick plays Act 1 on his Playdate in 1064.

What the content asks for and the list lacks (2026-12-22):

| Cue or pool | Asked for by |
| --- | --- |
| `battle_desperate`, `battle_church_2`, `battle_rival`, `battle_night_siege` | the story battles of Chapters 2, 3, 4 and 5 |
| `scene_confide`, `scene_tragic`, `talk_calm` | scenes of Chapters 2 to 8; `talk_calm` is in most of them |
| `side_quest` | both side quests' battles, their places on the map, a Chapter 2 scene |
| pool `skirmish` (5 tracks) | every fixed and random skirmish |
| pool `camp` (3 tracks) | camp, from code (`POOL` in `crates/ui/src/screens/camp.rs`) |

0852-0854 may add battle cues for Chapters 6 to 8: the new test catches
them.

**Expected cost:** 16 tracks, about 34 minutes. At 1047's rate (12 min
39 s took 16.8 MB) that is about 45 MB more, a `.pdx` of about 65 MB
instead of 20. This is a projection, not a build. Music is streamed, so it
costs storage and sideload time, not heap.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the missing cues, the cost and the real paths added; it now blocks the
Act 1 playtest.

## Nick input

None.

## Scope

**In:**
- Every music cue or pool Act 1's chapters, battles, scenes and world
  map places ask for, in `playdate-music.txt`.
- A test that fails while a cue or pool Act 1 asks for is not listed, so a
  new chapter can't go silent unnoticed. It reads the cues from the loaded
  content; it doesn't play each chapter as `crates/playdate/src/chapter_1.rs`
  does.
- The `.pdx`'s size before and after in the Completion notes.

**Out (do not do):**
- Loading one chapter's assets at a time (1068).
- Any change to the PC's music.

## Implementation steps

1. Gather the cues Act 1 asks for in `assets-private/content/`: `@music`
   lines in `dialogue/`, `music` in `battles/`, `skirmishes/` and
   `worldmaps/`, plus the pools played by code (`camp`, `victory`) and
   `defeat`. Compare with the table above.
2. List them in `playdate-music.txt`, each group under a comment, and drop
   its line that says Chapters 2 to 8 are silent (ticket 1260). A pool's
   name ships all its tracks.
3. Write the test. It is a test of the real content (ADR-0118): it starts
   with `trpg_content::bundle::skip_without_the_game()` and takes the cues
   from the loaded `Content`. Its failure names the cue and who asks for it.
4. Measure the `.pdx` before and after (`cargo xtask playdate --release`).
   If the measured size is a problem, ship fewer tracks of the `skirmish`
   and `camp` pools on the Playdate (list the tracks, not the pool), at
   least one of each, and say so in the Completion notes. The test then
   asks for at least one track of a pool. Check that a pick from the pool
   can't land on a track that isn't shipped, or it still plays silence.

## Acceptance criteria

- [ ] No track Act 1 asks for plays as silence on the Playdate.
- [ ] The test fails if one is left out, and names it.
- [ ] The `.pdx`'s size before and after is in the Completion notes.
- [ ] All gates in the `run-gates` skill pass, and the CI `playdate` job.

## Tests required

- Unit: every cue Act 1 asks for is in the Playdate's music.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
