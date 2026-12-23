---
id: "0942"
title: "A 30–60 second gameplay trailer for the store page"
type: content
milestone: M8 Release
model: fable-5.2 / gpt-6-astra
effort: high
status: todo
blocked_by: ["0939", "1064", "1745"]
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

**How the footage is made** is settled by 1745, which proves the capture
route on one 5-second shot with sound and writes it in
`docs/release/trailer.md`, *How footage is captured*. Use that route.
Don't choose another here; if it falls short on a longer shot, say how
in the PR and ask Nick as 1745 does. 1760 takes a shot from a recorded
win, named by its battle and action number, with no debug hint
(`--clean`).

**0939's question 2 may remove 1064 from `blocked_by`** (the page goes
up before the Act 1 playtest). This ticket then names the chapters it
may show, and 0878 and 0881, reached only through 1064 today, join
`blocked_by`.

Amended 2026-12-22 (full audit): the capture route moved to 1745, a shot
list was added, and a shot is checked by its digest instead of
`cargo shuyi verify` ([report](../../docs/research/2026-12-22-full-audit.md)).

The music is free to use in a trailer only if its licence allows it:
check each track in `THIRD_PARTY_ASSETS.md` and `docs/design/audio.md`.

**No video enters this repository** (ADR-0146 covers pictures; a video
is the same): the cuts go in the private repository's `pictures/`, and
the reveal kit (`cargo shuyi reveal prepare`; the game's `reveal` part
is 1268's) seals them before anything goes public.

**What the trailer opens on** is 1757's question. If Nick hasn't answered
it when this ticket starts, ask it before the storyboard. If the moment he
picked isn't built, the trailer opens on the strongest shot of the list
below, and a recut is a new ticket once the moment lands.

## Shot list

Ranked by the audit of 2026-12-22 from still pictures, not from moving
video: judge each again in motion.

**Ready today**

| # | Shot | Where |
| - | ---- | ----- |
| 1 | A critical kill on the combat stage: lean back, dash, white star, fall | `ch01` |
| 2 | The armored rider against an axe brigand, the biggest and best-drawn pair | `ch01` |
| 3 | The map in motion: trees, river, lamps, the stone keep | `ch01` |
| 4 | A selected unit's range spreading over the map, with the threat arrows bowing in | `ch01` |
| 5 | The night opening, three threat arrows meeting on one unit (the map only, see the rules) | `ch05` |

**Missing, and what each waits for**

| # | Shot | Waits for |
| - | ---- | --------- |
| 6 | A chain of element reactions on the map | 1444; 1653 (damage numbers and falls outside a fight) |
| 7 | A powder keg going off | the rules are built (1443), but no blast is drawn: 1653 |
| 8 | A parry that freezes the enemy turn | 0086, 1092, 1093, 1094 |
| 9 | A beast's part breaking off | 1096, 1097, 1098 |
| 10 | A named unit's fall, with weight | 1715 (how a hit, a critical and a fall look), 1721 (their sound) |

**Rules**

- **Film Chapter 1 only, or check every shot** for the gray stand-in
  fighter and for empty portrait frames, until 0878, 0881, 0862 and 0866
  are done. A fighter whose class has no battle picture is drawn as a gray
  figure. About a quarter of the enemies placed in Act 1's battles have
  none; Chapter 1 has no such enemy, and every other battle has at least
  one. Two enemies who speak, in `ch02` and `ch05`, have an empty frame.
- 0878 may close with a class still on its exception list, waiting for
  Nick's pick. While that list isn't empty, go on checking each shot.
- **No fight indoors** while it is drawn in front of an open field (0878
  says which battles).
- Name no plot in a public file: battle ids and action numbers are enough.

0941 (screenshots) and 0944 (clips) start from this list too.

## Nick input

**Decision**: Nick picks from two or three cuts (each 30–60 seconds),
first as a storyboard of stills with timings, then as videos. Iterate as
he asks.

## Scope

**In:**
- One command line per shot (seed, starting battle or scene, steps,
  frames), kept with the footage in the private
  `pictures/trailer/shots.md`, with the game's commit and the SHA-256 of
  the captured frames. **Not `play.ron`:** it is public, and it runs in
  every gate.
- Storyboard, cuts, and the chosen trailer in the private
  `pictures/trailer/` (`content-change`): captured at 1280×720 times a whole
  number, then fitted to the sizes Steam takes, as
  `docs/release/trailer.md` says.
- A music licence check for each track used.

**Out (do not do):**
- AI-generated footage, voice-over or music.
- Uploading it anywhere (0943, 0944).
- Choosing or building the capture route (1745), or 1760's options.
- The short social clips (0944), though they may reuse these shots.
- Text-heavy title cards: one line of words at most before gameplay.

## Implementation steps

1. Read `assets-private/launch/plan.md` (0939) for the page's date and
   languages, `docs/release/trailer.md` (1745) for the route, and the
   engine's reveal-kit page (`cargo shuyi docs reveal`).
2. Go through the *Shot list*: what is ready now, and what each missing
   shot still waits for. Take a still of each candidate and check it
   against the rules.
3. Storyboard three cuts; show Nick the stills.
4. Capture the shots of the cut he picks, write each command line in
   `shots.md`, and join them; iterate.
5. Render each kept shot a second time on the same commit and compare the
   digests.
6. Add the music and its licence check to `docs/release/trailer.md`.

## Acceptance criteria

- [ ] `docs/release/trailer.md` says how the trailer is joined from its shots, with which music and its licence.
- [ ] Each shot has its command line in the private `shots.md`. Rendering it twice on the same commit gives the same SHA-256, recorded with the commit. A render that differs after the content changed is a recut, not a failure.
- [ ] No shot shows a debug hint, the stand-in fighter, an empty portrait frame, or an indoor fight in front of an open field.
- [ ] `play.ron` is unchanged.
- [ ] The chosen trailer is in the private `pictures/trailer/`, with the pin file in this PR.
- [ ] Nick picked the cut (his words in the PR).
- [ ] `cargo xtask check-leaks` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None in the gates. By hand, in the PR body: each shot's two digests, equal
on one commit. If Nick records the shots himself (1745's route B), a
recording is never the same twice: compare a `frame-png` picture of the
shot's last frame instead.

## Completion notes
