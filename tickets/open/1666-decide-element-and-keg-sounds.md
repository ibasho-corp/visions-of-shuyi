---
id: "1666"
title: "Decide: the sounds of water, lightning, wind and oil, of element reactions, and of a keg"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1666 — Decide: the sounds of water, lightning, wind and oil, of element reactions, and of a keg

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The element system
(1091, 1439, 1443; `docs/design/magic.md`) came after the sounds were chosen
(`docs/design/audio.md`, *Sound effects*), and nobody has asked Nick what it
sounds like.

**What plays today** (`crates/ui/src/screens/battle/event_sounds.rs`):

- `cast_sound` has a sound for Fire and Ice only. Water, Lightning, Wind and
  Oil (the spells `tide`, `thunder`, `gust`, `slick`) go off in silence; in
  a fight they still play `hit_magic` when they land, and on a crit too. The
  comment there says ticket 1440 brings their sounds. 1440 is done and never
  mentioned sound.
- A **reaction** makes no sound: not one between two elements on a unit
  (nine named ones in `assets/data/elements.ron`, such as `melt` and
  `overload`), nor one on a tile (water freezing, oil blazing).
- A **keg** is silent when lit or kicked. Its blast is silent too, unless
  1653 is done: that borrows `crit_fire` until this ticket decides.
- A **thrown flask** isn't built yet; its ticket (1477) names no sound.

**When a player meets this:** reactions already happen in Chapter 1. Named
characters carry an element (1441), their Combat Arts leave its mark, and a
unit in water counts as marked with Water. The four newer elements' spells
and the kegs are in no Act 1 battle yet: no class or character learns those
spells. 1477's flasks and 1444 bring more in, a chapter at a time, and kegs
only if a map has a place for them.

**Not asked here:** the "can't do that" tone and the message whoosh (0031),
the title skip (0041), weapon hits, arts, footsteps and fliers' wings (1721;
an art with an element is an art there), unit falls and phase banners.

## Nick input

**Decision** (the `ask-nick` skill): the three questions in one message,
with a listening page.

### 1. What should an element reaction sound like?

Example: Rue's Fire hits a brigand marked with Ice, and it says `MELT -15`.

- **A. Nothing of its own.** Only the four missing cast sounds are added, so
  every spell sounds like its element, as in the GBA Fire Emblems. The least
  noise, but the moment a reaction fires is only seen. Cost: about 15 lines
  and 4 sounds.
- **B. One shared reaction sound**, over the hit, for every reaction on a
  unit or a tile. Like Octopath Traveler, where breaking any enemy gives the
  same shatter: you learn it once and it always means "that worked". It
  doesn't say which reaction it was. Cost: about 60 lines and 5 sounds.
- **C. A sound per reaction**: a hiss for melt, a boom for overload, a crack
  for brittle. Like Genshin Impact, where freezing and overloading don't
  sound alike. The richest, and the best in a short clip, but it is about
  nine more sounds to choose, and they may run together when one attack sets
  off several. Cost: about 90 lines and 13 or more sounds.
- **Or describe your own.**

**Recommendation:** B. One sound can become several later without redoing
anything. The pictures already tell the reactions apart.

### 2. What should a powder keg sound like?

A hit, a kick or a blast lights its fuse, and it goes off after 3 enemy
actions. Fire sets it off at once, so then only the blast plays.

- **A. Only the blast.** One explosion. Simple, but you must look at the
  fuse to know it is lit. Cost: about 10 lines and 1 sound.
- **B. A short fuse hiss when it is lit, then the blast.** You hear that you
  set it off. Not a loop: it plays once. Cost: about 15 lines and 2 sounds.
- **C. The hiss again each time the fuse burns down** (once per enemy
  action), then the blast. The most tension, but two more hisses per keg,
  often in one enemy phase, and several kegs can be lit at once. Cost: the
  same as B.
- **Or describe your own.**

**Recommendation:** B.

### 3. Which clips?

He picks on the page: one for each of water, lightning, wind and oil, one
for the shared reaction, one blast and one fuse. If he chooses 1C, a second
round has the reactions one by one.

**Say in the message** (*the agent's starting rules*, he can veto): a flask
plays its element's cast sound as it lands; a crit of the four newer
elements keeps `hit_magic`; a burning tile hurting a unit at the end of a
phase stays silent; many reactions at once play the sound once.

## Scope

**In:**
- A listening page with two to four candidates per sound, and the question
  round.
- The answers in `docs/design/audio.md`: a row per cue in the *Sound
  effects* table (cue, when it plays, title, author, source, license), the
  rules in plain words with an example, Nick's words in the appendix.
- The small build ticket, and one line in 1477 naming the flask's sound (in
  the build ticket instead, if 1477 is done).
- The stale comment on `cast_sound`: it names the build ticket, not 1440.

**Out (do not do):**
- Importing the clips or playing them: the build ticket.
- Making 1444 wait: it is battle data and works without the sounds.
- 1721's sounds. Both ask whether bought clips may be used: whichever runs
  second reuses the answer.

## Implementation steps

1. Read `docs/design/audio.md` (the rules, *Sound effects*, *Starting
   values*) and `magic.md` (*Element states on tiles*, *Powder kegs*).
2. Gather candidates:
   - free recordings under CC0 or CC-BY 4.0, credited even when CC0;
   - the sound folders of packs Nick already owns, in
     `D:\tactical-rpg\assets-private\library\` on his machine
     (`bytewright/sounds/`, `bytewright/effects/pixel-vfx-sfx-mega-pack/sounds/`,
     `elv-games/sounds/`; their terms are in `THIRD_PARTY_ASSETS.md`).
     `audio.md` rule 2 says effects are CC recordings or our own, so mark
     these on the page as "from a pack you own". If he picks one, update
     that rule and say in the build ticket that the file ships from the
     private repository.
   Never a clip pitched up or down. Listen for hum, and for other sounds
   inside a clip.
3. Build the page as a **private** claude.ai page (`assets-src/audio/` has
   the earlier ones). Each cast plays as in a fight: the cast, then
   `hit_magic`, over a battle track, with a **volume slider per layer**
   (music, cast, hit, reaction). Match the candidates' loudness. A bought
   clip is never committed to this repository.
4. Ask, record, and add the new cue ids to `RESERVED` in the tests of
   `crates/content/src/audio.rs` until the files are in. Otherwise
   `every_design_cue_is_in_the_manifest` fails.
5. File the build ticket (`write-ticket`): the files and credits
   (`assets/audio/audio.ron`, its private copy
   `assets-private/content/audio/audio.ron`, `THIRD_PARTY_ASSETS.md`), the
   arms in `cast_sound`, the reaction's cue at its strike's `Result` beat in
   `Playback::with_sounds`, and cues in `event_cues` for tile reactions and
   kegs (`KegLit`, `KegFuse`, `KegBlew`), replacing 1653's stand-in. With
   Combat animations off a fight's cues are skipped: that is 1721's question,
   so the ticket follows its answer. No `blocks: ["1064"]`: a missing sound
   doesn't mislead the playtest.
6. Update Part 7 of the game design document (*Sound effects*) with the
   `content-change` skill.
7. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `audio.md` names a cue, a clip, its author, source and license for
      each sound Nick picked, and says when each plays, with his words.
- [ ] The build ticket is in `tickets/open/`, and 1477 or the build ticket
      names the flask's sound.
- [ ] No text in the code says ticket 1440 brings these sounds.
- [ ] Part 7 of the game design document is updated (`assets-private/gdd/`,
      AGENTS.md rule 11).
- [ ] No bought sound file is in this repository.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- No new ones. `every_design_cue_is_in_the_manifest` must pass. The build
  ticket names its own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
