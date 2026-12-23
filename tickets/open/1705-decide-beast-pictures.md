---
id: "1705"
title: "Decide: the beasts' pictures (drawn animation or a large still), how a broken part looks, and the moment of a break and a fall"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1280"] # it imports the picture and plays the moments chosen here
nick_input: decision
completed:
---

# 1705 — Decide: the beasts' pictures, and the moment of a break and a fall

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). `docs/design/beasts.md`
(0087) decides how you aim at a beast's part: the beast is one picture across
its tiles, dimmed but for the aimed part, which keeps its color and gets a gold
edge. Nick approved that over a still dragon. Three things were never asked:

- **Which kind of picture.** 1280 asked only which *Epic Monsters* picture is
  the frost wyrm. That pack has no beast-size animation, and an animated dragon
  he already owns is named in no beast ticket. 1097 would build one outline per
  part for a still, which is the wrong work for an animated picture.
- **How a broken part looks.** `beasts.md` says only that the picture "still
  shows it", so nothing marks it as broken.
- **The break and the fall.** 1098 shows a break as one message line and
  changed terrain. No ticket gives either moment an effect or a sound.

**What is owned** (`assets-private/library/`, checked out by `cargo shuyi
private-assets --library`; measured 2026-12-22):

| | Epic Monsters (`tiny-tales/characters/battler-classes/epic-monsters/`) | High Dragon (`electric-lemon/creatures/high-dragon/`) |
| --- | --- | --- |
| Drawn motion | None: one still `battler.png` each (25), and a small walking map sprite | 96 × 96 frames, all four facings together: idle 32 (8 each), walk 24, melee 24, fire breath 64, hover 24, fly 24, launch 32; death 9, one facing |
| Size in art pixels | Jotundrago 138 × 102, Onodoron (0087's mockups) 202 × 189, Levirak 231 × 166, Kothumus 244 × 177, Ulderria 279 × 224, Sarendas 308 × 267 | The body is about 45 × 45 (fire breath to 68 wide), about 3 × 3 tiles |
| Look | Detailed, imposing | Small, simple, green |

**The limits the mockups must show honestly:**

- A map tile is 16 art pixels, drawn at 4× (64 px on the 1280 × 720 screen) or
  2× (32 px). A 4 × 4 body is 256 px, then 128 px. Onodoron fits it only at one
  screen pixel per art pixel, a quarter of the size of the map's pixels. At 2×
  it must be shrunk, and on a 1080p screen its pixels aren't whole. Nick wants
  sprites pixel-sharp. A small still (Jotundrago at two screen pixels per art
  pixel, about 4 × 3 tiles) stays whole at 720p, 1080p and 4K when zoomed in.
- The fight draws pictures at 4×, and the loader refuses one over 240 × 144
  (`MAX_SCALED_PX`, `crates/content/src/battler.rs`). Onodoron at 4× is taller
  than the screen: in the fight a big still needs a crop, or finer pixels than
  the unit facing it.
- An animated beast needs its part outlines per frame, or per facing if a loose
  one will do. On the High Dragon a claw is only a few pixels.

The owned *Rogue Adventure* bosses (ELV Games) that the audit looked at (02, 04,
09) are humanoids about 40 px tall: they suit human bosses, not beasts with
parts, and aren't offered.

## Nick input

**Decision** (the `ask-nick` skill), in two rounds, with moving mockups in the
picture look **with sound**, on 0087's kind of lair (a river, ice, a party of
five) at both zooms. Everything stays on this machine, never committed or
published. A page with sound has a volume slider per layer (the river, the
roar, the crack, the landing). Never fake motion by bending or sliding a still.

### Round 1. What does a beast look like?

- **A. A large still, and drawn effects carry the motion.** The Epic Monsters
  picture stands on the map as in the mockup he liked; its breath, frost and
  shattering are ByteWright's drawn effects. The Final Fantasy games on the
  Super Nintendo showed huge, detailed bosses as stills with effects over them.
  The most imposing. The body never moves, and the pixel limits above apply:
  show Onodoron and the small, sharp still. *Cost:* what 1097 already plans, plus
  about 150 lines for the effects.
- **B. The animated High Dragon at the map's own pixel size, 3 × 3 tiles,** and
  the same dragon in the fight. It breathes, bites, takes off and dies in drawn
  frames, and its pixels match the map. But it is a plain, small dragon, its
  parts are tiny targets, it needs an ice recolor, and one owned animal can't
  be nine different beasts. *Cost:* about 150 lines more than A for frames, and
  an outline per facing or frame.
- **C. The High Dragon on the map, an Epic Monsters still in the fight.** Motion
  on the map, detail up close, as the Game Boy Advance Fire Emblems use a small
  map sprite and a big fight picture. **Say plainly that these two are visibly
  different creatures**, not two drawings of one. *Cost:* both of the above.
- **Or describe your own.**

**Recommendation:** A, unless the moving mockup looks dead beside B. In the same
message, for the option he leans to, show three or four pictures and ask **which
one is the frost wyrm** (this question moved here from 1280).

### Round 2. Once the picture is known

**2a. How does a broken part look?**

- **A. Darkened and cracked** inside its own outline, for the rest of the fight.
  Monster Hunter shows a broken horn on the monster itself. Clear at a glance,
  but it must read apart from the gray of aiming. *Cost:* about 60 lines.
- **B. A drawn effect stays on it** (frost, cracks, smoke). More alive; it can
  hide the art and compete with the glow of the next part. *Cost:* about 60.
- **C. Only its bar is gone.** The art stays clean; you must point at a part to
  know. *Cost:* about 10.

**Recommendation:** A.

**2b. The moment a part breaks**

- **A. On the map:** a short pause, the part shatters with a crack and a roar,
  its shards land tile by tile and become the terrain, the material's icon
  rises. Shows what matters next. *Cost:* about 200 lines.
- **B. In the fight,** on the breaking blow, then back to the map, already
  changed. Bigger, but you don't see the river freeze. *Cost:* about 150.
- **C. Both,** the first skippable. Longest: a beast has several parts.
  *Cost:* about 300.

**Recommendation:** A.

**2c. The moment the beast falls**

- **A. A long fall on the map:** its drawn death if the picture has one (the High
  Dragon does); for a still, shattering and rubble effects cover it with a
  rumble until it is gone. Then what it left is listed. *Cost:* about 100 lines.
- **B. The usual fade** of any unit, with a bigger sound. Cheap and quick, and
  flat for a beast you fight once in the game. *Cost:* about 20.

**Recommendation:** A. Each question also takes "or describe your own".

## Scope

**In:**
- The mockups and the two rounds; the answers in `docs/design/beasts.md`
  (*Aiming at a part*, *Breaks*, *Drops at the kill*), Nick's words quoted.
- **1097** changed to match: what an outline is per, how a broken part looks,
  the picture's size in the fight. It already says to split the one-picture body
  into a ticket of its own: file that ticket here if it isn't yet, `blocked_by`
  1096 and this one, and named in `blocked_by` of 1280 and 1707. It also
  imports the chosen picture with its credit, since 1707 plays with it before
  1280 starts.
- **1280** checked against the answers: its art step and credits (what the
  one-picture ticket imports, 1280 no longer does).
- A build ticket for the break, the fall and their sounds (`write-ticket`),
  `blocked_by` 1098 and the one-picture ticket, named in 1280's `blocked_by`. It
  follows ADR-0038 (the map scene says it, every map skin paints it), obeys the
  options for animation speed and flashes, and names its expected size.
- GDD Part 5 (*Legendary Beasts*), by the `content-change` skill.

**Out (do not do):**
- Any code or import that ships.
- The glow of the part that attacks next (1097's own mockups), and what the
  beast's phase does (1704).
- Music: 1280 takes it from `audio.md` (an epic track; `victory_grand` for the
  kill). An entrance scene or name card.
- Human bosses, and picking the other eight beasts' pictures.
- Buying or commissioning art.

## Implementation steps

1. Read `beasts.md`, 0087's Completion notes (how its mockups were made), 1097,
   1098 and 1280, `look-and-feel.md` (*Zoom*, *Hits in the fight*), the
   `ascii-art` skill (*Mockups for Nick*) and ADR-0146. Run `cargo shuyi
   private-assets --library`.
2. Stage the lair with a throwaway battle and `cargo shuyi frame-png`, then
   composite the beast and the effects over it frame by frame. Effects and sounds
   are in `library/bytewright/effects/pixel-vfx-sfx-mega-pack/` (`shatter`,
   `frostbreath`, `earthquake`; sounds `roar`, `growl`, `icecrack`, `rubble`,
   `quake`, `bossstinger`). Listen to each before using it; don't pitch-shift.
3. Look at every render at both zooms, and at 1080p, before sending it.
4. Run round 1, then round 2 on the chosen picture.
5. Record the answers and change or file the tickets under *Scope*. One picture
   over several tiles, dimmed and outlined, may need an engine change (Nick's OK
   first, the `engine-change` skill): a sprite over several grid tiles with a
   mask. Say so in the ticket; don't start it.
6. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `beasts.md` says what kind of picture a beast has on the map and in the
      fight, its pixel size at both zooms, how a broken part looks, and what is
      seen and heard at a break and at the fall, in Nick's words and as rules.
- [ ] The frost wyrm's picture is named in `beasts.md`, and a ticket that comes
      before 1707 imports it.
- [ ] 1097, 1280 and the one-picture ticket agree with the answers, and the
      ticket for the break and the fall is in `tickets/open/`.
- [ ] No picture or sound of the mockups is in either repository.
- [ ] GDD Part 5 is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the
      PR says why its text is still right.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build tickets name their own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
