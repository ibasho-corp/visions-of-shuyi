---
id: "1745"
title: "Prove how the game's footage is captured: one 5-second shot with sound, before the trailer and the clips"
type: research
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1745 — Prove how the game's footage is captured

## Context

The store trailer (0942, 30–60 s) and the social clips (0944, about 20
of 5–15 s) both need video of the game with its sound, and no tool makes
one today. Both wait for this ticket, which settles the route once on
one short shot. Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

**What the tools do at the pin** (checked on 2026-12-22):

- `cargo shuyi clip` can't do it. It writes a GIF only, and refuses a
  frame of more than 256 colors: Chapter 1's battle map stopped it with
  `SH3004`, "406 colours". (The message says `--apng`; `clip` has no
  such option, `frame-png` does.) It also holds every frame in memory, at
  most 512 MiB: about 145 frames at 1280×720, 4.8 s at 30 fps.
- `cargo shuyi frame-png --count N --every S --apng` writes exact
  full-color frames, but at most 64 in one file: 2.1 s at 30 fps. A
  64-frame piece of the Chapter 1 map at `--scale 1` was 2.7 MB, took
  about 40 s, and FFmpeg read it.
- Neither records sound. `cargo shuyi run --json` does list the run's
  sounds in `result.sounds`, each with its `frame` (60 a second) and its
  `cue`.
- A headless run is exact: the same steps give the same frames, so
  pieces of one run join with no seam.

**The size.** The picture is 1280×720 times a whole number (ADR-0145;
`--scale`, 2 by default). 1920×1080 is 1.5 times, so it is not a native
size.

**The routes:**

| Route | How | Needs |
| ----- | --- | ----- |
| Pieces | Several `frame-png --apng` runs with the same steps and a longer last `--wait`, joined by FFmpeg; the sound mixed by a script from `run --json`'s cues and the audio files | Nothing new. A later piece replays the run from its start |
| A: engine | A headless run streams its frames as numbered PNGs or a raw stream, one at a time so that memory stays flat, and writes its mixed sound as a WAV | An engine change |
| B: recording | Nick records scripted runs of the real game with a screen recorder | Nick's time on every recut; not exact twice |

## Nick input

None if the first route holds. If its sound isn't good enough, stop and
ask him one question: may the engine get route A's feature, or does he
prefer to record (B)? Route A needs an engine change (Nick's OK first,
the `engine-change` skill): a headless run writes its frames as a stream
with flat memory, and its mixed sound as a WAV.

## Scope

**In:**
- One 5-second shot of the picture look with sound, made by the first
  route that holds, tried in the order: pieces, then A or B by Nick's
  answer.
- For the pieces route, one small script (about 150 lines) under
  `tools/footage/`, with a short `README.md`: steps in, one video out.
- `docs/release/trailer.md` (a new folder), its first section *How
  footage is captured*: the three routes, the one chosen and why, the
  exact commands, the sizes, how pixels stay sharp, how long a second of
  footage takes to make, and what each route can't do.
- `check-leaks` refuses a tracked video as it refuses a picture: add
  `mp4`, `webm`, `mov`, `mkv` and `apng` to `PICTURE_EXTENSIONS`
  (`crates/xtask/src/leaks.rs`; if 1400 is done, wherever its `pictures`
  check now lives, since that check stays the game's).

**Out (do not do):**
- The storyboard, the cuts, the music choice and its license check
  (0942), and the clips, their captions and vertical versions (0944).
- Store pictures (0941, 1760).
- Filing an engine ticket or pull request without Nick's yes.
- Shipping FFmpeg or adding it to a gate. It is a tool on the machine
  that makes the footage (MSYS2's `mingw-w64-x86_64-ffmpeg`, already used
  for the audio import, ADR-0027).
- Any footage, still or sound file in this repository (ADR-0146).

## Implementation steps

1. Run `cargo shuyi private-assets`. Read `cargo shuyi frame-png --help`
   and `cargo shuyi docs clip`.
2. Pick a 5-second moment with a sound effect tied to something seen (a
   hit in a combat close-up), music or a bed under it. Start it with
   `--battle <id>` and `--act`/`--wait` steps, never keys by name.
3. Pictures: capture the pieces at 30 fps with the same steps, each
   piece's extra `--wait` one piece longer (64 captures 2 frames apart are
   128 frames). `--wait` rounds up to a whole frame of 1/60 s and one wait
   is at most 33.3 s, so give a wait a hair under the frames you mean and
   read the frame count from `run --json`. Check that the last frame of a
   piece and the first of the next are neighbors, not doubled or skipped.
   Try 60 fps too and note whether the motion gains from it.
4. Sound: take the cues and frames from `run --json` for the same steps,
   find each cue's file in the audio manifest, and mix them at those
   times. Check what the list leaves out (when music starts, loops,
   volumes, music that drops under a voice) and write it down. Set
   each level from the manifest and the game's audio code. If what the
   shot plays can't be placed and leveled as the game does it, this route
   fails for sound: no one can judge it for you by ear.
5. If it fails, ask Nick the question above. On a yes to A, record the
   choice, add the `engine#NNNN` to `blocked_by`, set `status: blocked`
   and stop; the shot is proven after the pin moves. On B, script the run
   and give him the exact steps to record.
6. Join picture and sound. Compare native 2560×1440 and 3840×2160 with a
   fit to 1920×1080 made from the largest whole scale. Read Steam's
   current trailer requirements on its own partner documentation, link
   them, and write which size to upload and how it is scaled.
7. Put the shot in the private repository's `pictures/trailer/` with its
   pin file (the `content-change` skill), and write the document.
8. If the facts in 0942 or 0944 no longer match the route, correct those
   sentences in the same PR.

## Acceptance criteria

- [ ] A 5-second video with sound is in the private `pictures/trailer/`, its pin file in this PR; the sound effect starts within two frames (at 60 a second) of what it belongs to.
- [ ] `docs/release/trailer.md` has *How footage is captured*, and its commands make the same shot again on a clean checkout.
- [ ] On the pieces route, making the shot twice gives the same decoded frames (FFmpeg's `framemd5` of both).
- [ ] The document says the native sizes, the upload size and how the pixels stay sharp.
- [ ] `cargo xtask check-leaks` refuses a tracked `.mp4` and passes on this PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `a_picture_outside_the_games_files_is_found` in
  `crates/xtask/src/leaks.rs` also covers a video file.
- Manual, in the PR body: the `framemd5` comparison and the seam check of
  step 3.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
