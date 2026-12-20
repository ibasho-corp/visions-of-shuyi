---
id: "1521"
title: "Decide: moving cloud shadows on the battle map"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["0096", "1316"]
nick_input: decision
completed: 2026-12-19
---

# 1521 — Decide: moving cloud shadows on the battle map

## Context

Nick asked (2026-12-15) whether any ambience ticket adds moving cloud
shadows: soft shadows of passing clouds sliding over the battle map.
None does. 0096 settled which drifting effects the battle map can have
(`docs/design/look-and-feel.md`, *Moving tiles and effects*): petals,
leaves (green and autumn), snow, ash and fireflies. 1316 built them: a
battle file names one effect in one line (`effect: "leaves_autumn"`,
`assets/battles/README.md`), drawn from ByteWright's *Weather Overlays*
(bought 2026-11-24, `THIRD_PARTY_ASSETS.md`; the effects are listed in
`assets/effects/README.md`). The chapters' decisions (1362 done;
1363–1369 open) choose from that list, so cloud shadows can't be picked
for any map until this ticket adds them, or rules them out.

Two parts of 0096's answer shape the question:

- **Motion is drawn by an artist, not made by the game.** Nick turned
  down the game faking motion in code (rows shifted a pixel, colors
  cycled, stand-in specks): "pref an animated tileset". So a cloud
  shadow should be a drawn loop, like the leaves. A still shape the game
  slides across the map may be the kind of faked motion he rejected:
  show it only if no drawn loop is found, and say plainly that it's
  made that way.
- **The battle map only**, and the Playdate (and any weaker target,
  1314) shows the map still.

The `00xx` block is full (0099), and so are `10xx`, `13xx` and `14xx`,
so this decision takes the next free number (`tickets/README.md`).

## Nick input

**Decision** (`ask-nick`; expect two rounds: visual picks take several).
Show moving loops of the real battle map (`frame-png` frames in the
picture look, cropped per ADR-0118; never committed, they show bought
art) with each candidate laid over Chapter 1's battle, plus the map as
it is today. The questions:

1. **Cloud shadows at all?** Yes (they join 0096's list, and a chapter
   or a map can name them like the leaves) or no. Plus "describe your
   own".
2. **If yes, which art?** Each candidate loop found in step 1 below,
   at its own speed. A slid still shape only if no drawn loop exists,
   labelled as made by the game.
3. **If yes, how they sit:** how dark and how big (only the versions
   the art has; a fainter one is a new effect file, 1316); whether they
   pass over the units and the cursor's marks or only over the ground
   (shadows that dim the move and attack marks may make the map harder
   to read: show both). These are questions, not starting rules.
4. **If yes, together with another effect?** A battle file names one
   effect today (1316). Ask whether a map may have shadows *and*
   leaves; if yes, that is a build change, recorded for the build
   ticket, not decided here.
5. **If yes, Chapter 1?** Its battle was decided in 1362 (autumn leaves).
   Ask whether `ch01` gets shadows too, or stays as decided.

Every comparison to another game is checked before it is shown: find
real games that have cloud shadows on a map and name only those.

## Scope

**In:**
- Checking the bought packs for a cloud-shadow loop (step 1), then a
  search for others if none fits.
- The throwaway loops (kept in the session, never committed).
- Nick's answer in `docs/design/look-and-feel.md`, *Moving tiles and
  effects* (the list of drifting effects), with his words quoted.
- On a yes: a line in each still-open chapter decision, 1363–1369,
  adding cloud shadows to the starting list it shows; 1370 adjusted if
  Chapter 1 gets them; a build ticket filed with `write-ticket` (a new
  effect file of 1316's system if the art is a loop like the leaves,
  plus a purchase step for Nick if the art isn't bought yet).
- On a yes, if `assets-private/gdd/` lists the drifting effects, its
  line updated through `content-change` (AGENTS.md rule 11); otherwise
  nothing there.

**Out (do not do):**
- Building the effect or editing any battle file (the build ticket).
- Picking shadows for a chapter's maps: 1363–1369 do that, each for
  its own chapter.
- Talk scenes and the world map (battle map only, 0096); the Playdate
  and the glyph look (still map, 1314).
- Weather as a game rule (fog, rain changing hit rates): not part of
  this question.
- Drawing the shadows, commissioning art (Nick ruled commissions out),
  or buying anything: a purchase is Nick's.

## Implementation steps

1. Check out the bought library (`cargo shuyi private-assets --library`)
   and look through ByteWright's *Weather Overlays* (`library/bytewright/`,
   the `overlays/` folder 1316 cut its loops from) and the rest of the
   *Everything So Far* bundle for a cloud or cloud-shadow loop. Note the
   file, frame size, frame count and whether it tiles seamlessly.
2. If nothing fits, search for packs that do (hand-drawn pixel art; Japanese
   free asset sites early), each with a licence that allows a
   sold game (ADR-0013: nothing non-commercial or copyleft) and drawn by
   hand. Record each candidate's link, price and licence.
3. Stage Chapter 1's battle with each candidate laid over it (a
   throwaway battle file and a mock skin, never committed) and render the moving loops.
4. Ask with `ask-nick` (an artifact page with the loops, at the real
   speed); second round as needed.
5. Record the answer; on a yes, do the follow-ups under **In**.

## Acceptance criteria

- [x] `look-and-feel.md`'s list of drifting effects says whether cloud
      shadows are on it, with Nick's words quoted and this ticket named.
- [x] On a yes: the art picked (file or pack, licence), how dark, over
      or under units, and whether `ch01` gets them are recorded; a build
      ticket exists; 1363–1369 each show cloud shadows in their starting
      list.
- [x] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or it doesn't list the drifting effects.
- [x] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

Asked 2026-12-19 over four rounds of moving loops on artifact pages: the
battle's own `frame-png` frames (picture look, 1×, cropped to the map
panel) from throwaway `zz_1521_*` battle files copied from `ch01`
without its triggers, with throwaway effect files and an environment
switch in the sprite skin for "ground only" and a second effect. None
of it is committed (bought art, ADR-0040, ADR-0146).

- **Round 1** (ByteWright's `cloud_shadows`, the only drawn loop in the
  bought packs; over everything or ground only; with Chapter 1's
  leaves): yes to cloud shadows (1A), a map may have two effects (4A),
  Chapter 1 gets them (5A). Nick asked to compare more art (2) and left
  over or under open (3).
- **Search** (step 2): three workflow rounds, about 40 agents (itch.io
  page by page, other stores, Japanese, Chinese and Korean sites, RPG
  Maker communities, shoot 'em up and strategy packs, game jams, VTT
  makers). The only other drawn loops were AI-assisted or made by code.
  The drawn cloud shadows were stills the game would slide. Nick saw
  WinLu's *Fantasy Tileset – Overworld*, AlexPixels' world map and two
  free MIT sets, and turned them down for the battle map. He asked to
  **bookmark WinLu's pack for the overworld** (Act 1 or Act 2). It is
  noted in `look-and-feel.md`, *The world map*.
- **Round 2** (ByteWright's loop calmed: its 32 px file, one shade, half
  speed, fainter): "these all still don't hit right". Nick then made the
  exception: code-made clouds.
- **Rounds 3–4** (my generator: clusters of puffs drifting with the
  wind; cumulus, soft edge, big, streaks, then three in-betweens of
  cumulus and streaks): "lets just go with 1", the cumulus style. Over
  the units, with an Options switch to keep the shade off them, no key.

Deviation: `tools/effects/cloud_shadows.py`, the generator, is committed
here although building the effect is 1550's. Its numbers and seed are
the look Nick picked (the script reproduces the sheet he saw byte for
byte), so it is the decision's record, like a pack's file name would be.

Follow-ups: **1550** builds it (the sheet, two effects in a battle file,
the Options switch). **1370** now names cloud shadows for `ch01` and
waits on 1550. **1549** decides tabs for the Options screen (Nick:
"options menu should ideally have a rework to split into tabs like
Graphics, Accessibility, Sound, etc.").

The bigger ByteWright file is 6144 px wide, over the engine's 4096 px
picture limit. It needed repacking into a 10 × 10 grid. That no longer
matters, since it wasn't picked.

GDD: Part 7, *Motion, drifting effects and creatures* updated (private
pull request on branch `t1521-cloud-shadows`, pin file
`assets-private.d/t1521-cloud-shadows.rev`).

### For the Act 1 playtest (1064)

- Whether the cloud shade over the units makes the map harder to read
  over a whole battle (Nick judged 16-second loops), and whether the
  Options switch is wanted.
- *Claude's starting rule:* the generator's numbers (11 clouds a frame,
  about a third of the ground in shade, half a tile a second, darkness
  62 of 255) are the ones Nick saw, and all of them can be tuned.
