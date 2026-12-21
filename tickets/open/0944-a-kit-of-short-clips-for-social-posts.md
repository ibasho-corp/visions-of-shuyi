---
id: "0944"
title: "A kit of short clips for social posts, each a moment that reads without context"
type: content
milestone: M8 Release
model: fable-5.2 / gpt-6-astra
effort: medium
status: todo
blocked_by: ["0939", "1064"]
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

`cargo shuyi clip` writes a headless run's frames as APNG or GIF
(`--gif`), with no sound; TikTok and Shorts need a vertical video with
sound. 0942 works out how to render video with sound; this ticket reuses
its route if 0942 is done, and makes the silent GIF/APNG versions either
way.

Clips may be made before the page is up, but none goes public before
0943's reveal kit seals it. Where the clips go and who posts them is
0939's answer; the agent never posts.

## Nick input

**Decision**: Nick picks which clips go in the kit from about 20
candidates and approves each caption. Iterate as he asks.

## Scope

**In:**
- About 20 candidate moments from Act 1, each a scripted scenario that
  plays the same every time.
- For each kept clip: a 5–15 s GIF or APNG (forums, X), and a vertical
  9:16 video with sound if 0942's route exists; a one-line caption that
  asks the viewer something; suggested alt text.
- The clips in the private `pictures/clips/` (`content-change`); their
  list, scenarios and captions in `docs/release/clips.md`.
- A posting calendar in `docs/release/clips.md`: which clip in which
  week after the page goes up, by 0939's channels.

**Out (do not do):**
- Posting, scheduling posts, or creating any account.
- Committing a clip here (ADR-0146).
- AI-generated footage, captions read by an AI voice, or AI music.
- The trailer (0942).

## Implementation steps

1. Read `docs/design/launch.md` (0939) and the engine's clip page
   (`cargo shuyi docs clip`).
2. Script and render the candidates; publish a private page with them
   for Nick.
3. Render the kept clips in each format; write captions and the
   calendar.
4. Add them to the reveal kit's captures when 0943 seals it (either
   order: if 0943 is done, prepare a new kit for them).

## Acceptance criteria

- [ ] `docs/release/clips.md` lists each kept clip, its scenario, formats, caption and week.
- [ ] Each clip's scenario replays to the same frames (`cargo shuyi verify`).
- [ ] The clips are in the private `pictures/clips/`, with the pin file in this PR.
- [ ] `cargo xtask check-leaks` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the clip scenarios replay to the same frames.

## Completion notes
