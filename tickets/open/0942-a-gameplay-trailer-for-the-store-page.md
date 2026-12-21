---
id: "0942"
title: "A 30–60 second gameplay trailer for the store page"
type: content
milestone: M8 Release
model: fable-5.2 / gpt-6-astra
effort: high
status: todo
blocked_by: ["0939", "1064"]
nick_input: decision
completed:
---

# 0942 — A 30–60 second gameplay trailer for the store page

## Context

The research of 2026-12-20
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md))
found that about 12 of 17 successful games had a hook a stranger could
see in a 5–30 second clip, and that the page's launch day, with a
trailer, is the first post that counts: Defilade's trailer and Reddit
posts brought 12,000 wishlists in 17 hours. Steam autoplays the first
trailer when someone hovers over a capsule, so its first seconds are the
pitch: gameplay, not a logo.

**How the footage is made.** `cargo shuyi clip` writes the frames of a
headless run as an APNG or a GIF (the engine's *Tools for agents* page);
it records no sound and no video file. The trailer needs a video with
the game's music and sounds. The likely route: render the frames
headlessly at a fixed frame rate from scripted scenarios, render the
audio of the same run (or lay the music track under it), and join them
with a video tool such as FFmpeg, run on Nick's machine as a tool, never
shipped. If the engine can't give the frames or the sound of a run at a
steady rate, follow `engine-friction` (an engine feature, asked of Nick
first: `engine-change`), or ask Nick to screen-record scripted runs.
The music is free to use in a trailer only if its licence allows it:
check each track in `THIRD_PARTY_ASSETS.md` and `docs/design/audio.md`.

**No video enters this repository** (ADR-0146 covers pictures; a video
is the same): the cuts go in the private repository's `pictures/`, and
the reveal kit (`cargo shuyi reveal prepare`; the game's `reveal` part
is 1268's) seals them before anything goes public.

The hook decisions (0086 and the others) are either order: if one is
decided and built, the trailer opens on it; if not, it opens on the most
striking moment Act 1 has (a combat close-up, a crit, a death), and a
recut is a new ticket once the hook lands.

## Nick input

**Decision**: Nick picks from two or three cuts (each 30–60 seconds),
first as a storyboard of stills with timings, then as videos. Iterate as
he asks.

## Scope

**In:**
- Choosing the capture route above, with the reasons, in
  `docs/release/trailer.md`.
- Scripted scenarios (`play.ron` or recorded runs) that play each shot
  the same way every time, so a recut is a re-render.
- Storyboard, cuts, and the chosen trailer at 1920×1080, in the private
  `pictures/trailer/` (`content-change`).
- A music licence check for each track used.

**Out (do not do):**
- AI-generated footage, voice-over or music.
- Uploading it anywhere (0943, 0944).
- The short social clips (0944), though they may reuse these scenarios.
- Text-heavy title cards: one line of words at most before gameplay.

## Implementation steps

1. Read `docs/design/launch.md` (0939) for the page's date and
   languages; read the engine's clip and reveal-kit pages
   (`cargo shuyi docs clip`, `cargo shuyi docs reveal`).
2. Prove the capture route on one 5-second shot, sound included.
3. Storyboard three cuts; show Nick the stills.
4. Render the cut he picks; iterate.
5. Record the route, the scenarios and the licence check in
   `docs/release/trailer.md`.

## Acceptance criteria

- [ ] `docs/release/trailer.md` says how the trailer is rendered, from which scenarios, with which music and its licence.
- [ ] The chosen trailer is in the private `pictures/trailer/`, with the pin file in this PR.
- [ ] Nick picked the cut (his words in the PR).
- [ ] `cargo xtask check-leaks` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the trailer's scenarios replay to the same frames (`cargo shuyi verify`), so a recut is reproducible.

## Completion notes
