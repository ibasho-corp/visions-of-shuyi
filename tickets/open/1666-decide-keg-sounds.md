---
id: "1666"
title: "Decide: what a powder keg sounds like"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1666 — Decide: what a powder keg sounds like

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Powder kegs (1443;
`docs/design/magic.md`, *Powder kegs*) came after the sounds were chosen
(`docs/design/audio.md`, *Sound effects*), and nobody has asked Nick what
one sounds like. A keg is silent when lit
(`crates/ui/src/screens/battle/event_sounds.rs`). Its blast is silent too,
unless 1653 is done: that borrows `crit_fire` until this ticket decides.

No Act 1 battle has a keg yet; 1444 places some only if a map has a place for
them.

**Not asked here:** the "can't do that" tone and the message whoosh (0031),
the title skip (0041), weapon hits, arts, footsteps and fliers' wings (1721),
unit falls and phase banners.

## Nick input

**Decision** (the `ask-nick` skill): the two questions in one message,
with a listening page.

### 1. What should a powder keg sound like?

A spell cast at its tile lights the fuse, and it goes off after 3 enemy
actions. A keg caught in a blast goes off next, so then only the blast plays.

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

### 2. Which clips?

He picks on the page: one blast and one fuse.

**Say in the message** (*the agent's starting rule*, he can veto): several
kegs going off at once play the blast once.

## Scope

**In:**
- A listening page with two to four candidates per sound, and the question
  round.
- The answers in `docs/design/audio.md`: a row per cue in the *Sound
  effects* table (cue, when it plays, title, author, source, license), the
  rules in plain words with an example, Nick's words in the appendix.
- The small build ticket.

**Out (do not do):**
- Importing the clips or playing them: the build ticket.
- Making 1444 wait: it is battle data and works without the sounds.
- 1721's sounds. Both ask whether bought clips may be used: whichever runs
  second reuses the answer.

## Implementation steps

1. Read `docs/design/audio.md` (the rules, *Sound effects*, *Starting
   values*) and `magic.md` (*Powder kegs*).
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
   the earlier ones), over a battle track, with a **volume slider per layer**
   (music, fuse, blast). Match the candidates' loudness. A bought
   clip is never committed to this repository.
4. Ask, record, and add the new cue ids to `RESERVED` in the tests of
   `crates/content/src/audio.rs` until the files are in. Otherwise
   `every_design_cue_is_in_the_manifest` fails.
5. File the build ticket (`write-ticket`): the files and credits
   (`assets/audio/audio.ron`, its private copy
   `assets-private/content/audio/audio.ron`, `THIRD_PARTY_ASSETS.md`), and
   cues in `event_cues` for `KegLit`, `KegFuse` and `KegBlew`, replacing
   1653's stand-in. No `blocks: ["1064"]`: a missing sound
   doesn't mislead the playtest.
6. Update Part 7 of the game design document (*Sound effects*) with the
   `content-change` skill.
7. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `audio.md` names a cue, a clip, its author, source and license for
      each sound Nick picked, and says when each plays, with his words.
- [ ] The build ticket is in `tickets/open/`.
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
