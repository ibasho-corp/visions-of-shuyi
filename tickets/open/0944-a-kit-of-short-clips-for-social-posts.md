---
id: "0944"
title: "A kit of short clips for social posts, each a moment that reads without context"
type: content
milestone: M8 Release
model: fable-5.2 / gpt-6-astra
effort: medium
status: todo
blocked_by: ["0939", "1064", "1745"]
nick_input: decision
completed:
---

# 0944 — A kit of short clips for social posts

## Context

Between the Steam page going up (0943) and Next Fest (0945), the
research of 2026-12-20
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md))
recommends 1–2 short clips a week on X, Bluesky, TikTok and YouTube
Shorts, each asking viewers a question (Galaxy Unwritten's video diaries
and Zombies Aren't Real's TikToks did this). The clips that travel are
moments a stranger understands in 5–15 seconds without knowing the
game: a combat close-up, a critical hit, a unit's death, the map
reacting to a spell. Slotbound's solo developer found his own posts did
little until creators found his demo, so this is a steady drip, not the
main channel.

TikTok and Shorts need a vertical video with sound. 1745 proves how the
game's footage is captured (`docs/release/trailer.md`, *How footage is
captured*), and **every format here, silent or with sound, comes from that
route**. `cargo shuyi clip` can't make them: it writes a GIF only, of at
most 256 colors a frame and with no sound, and the picture look has more.

**Where the candidates come from.** Start from 0942's *Shot list* and its
rules: Chapter 1 only, or each shot checked for the gray stand-in fighter
and empty portrait frames, until 0878, 0881, 0862 and 0866 are done; and
no indoor fight in front of an open field. For the rest, 1760's `cargo
xtask win-moments <battle>` lists the critical hits, kills and narrow escapes
of the recorded wins by action number, and `frame-png --win <battle> --to
<n> --clean` shows one.

**The plan is private.** Captions and a dated calendar are unannounced
marketing, and this repository is public: they go in the private
repository's `launch/clips.md`. **0939's question 2 may remove 1064 from
`blocked_by`**; this ticket then names the chapters the clips may show.

Amended 2026-12-22 (full audit): the capture route moved to 1745, the
candidates start from 0942's list, and the clip list moved to the private
repository ([report](../../docs/research/2026-12-22-full-audit.md)).

Clips may be made before the page is up, but none goes public before
0943's reveal kit seals it. Where the clips go and who posts them is
0939's answer; the agent never posts.

## Nick input

**Decision**: Nick picks which clips go in the kit from about 20
candidates and approves each caption. Iterate as he asks.

## Scope

**In:**
- About 20 candidate moments from Act 1, each one command line (seed,
  starting battle or scene, steps, frames), never a `play.ron` scenario:
  that file is public and runs in every gate.
- For each kept clip: a 5–15 s silent version, and a vertical 9:16 video
  with sound; a one-line caption that asks the viewer something; suggested
  alt text.
- Where a site takes only a GIF, a video tool (FFmpeg, on Nick's machine,
  never shipped) makes it from the captured frames with its colors reduced
  to 256; look at the result before it goes in the kit.
- The clips in the private `pictures/clips/`, and
  `assets-private/launch/clips.md`: each clip's command line, commit,
  digest, formats, caption and week (both through `content-change`).
- A posting calendar in the same `launch/clips.md`: which clip in which
  week after the page goes up, by 0939's channels.

**Out (do not do):**
- Posting, scheduling posts, or creating any account.
- Committing a clip here (ADR-0146).
- AI-generated footage, captions read by an AI voice, or AI music.
- The trailer (0942), the capture route (1745) and 1760's options.

## Implementation steps

1. Read `assets-private/launch/plan.md` (0939), `docs/release/trailer.md`
   (1745) and 0942's *Shot list*.
2. Pick the candidates and capture each roughly (`frame-png --apng`, at
   most 64 frames, will do); check them against the rules; publish a
   private page with them for Nick.
3. Render the clips he keeps in each format by 1745's route; render each
   twice and compare the digests.
4. Write the captions and the calendar.
5. Add them to the reveal kit's captures when 0943 seals it (either
   order: if 0943 is done, prepare a new kit for them).

## Acceptance criteria

- [ ] `assets-private/launch/clips.md` lists each kept clip, its command line, formats, caption and week; no public file holds a caption or the calendar.
- [ ] Rendering a kept clip's frames twice on the same commit gives the same SHA-256, recorded with the commit. A render that differs after the content changed is a recut, not a failure.
- [ ] No kept clip shows a debug hint, the stand-in fighter or an empty portrait frame.
- [ ] The clips are in the private `pictures/clips/`, with the pin file in this PR; `play.ron` is unchanged.
- [ ] `cargo xtask check-leaks` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None in the gates. By hand, in the PR body: each kept clip's two digests,
equal on one commit (on 1745's route B, a recording, as 0942 says).

## Completion notes
