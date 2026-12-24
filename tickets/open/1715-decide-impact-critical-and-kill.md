---
id: "1715"
title: "Decide: how a hit lands, a critical announces itself, and a fighter falls, in picture and sound"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1715 — Decide: the hit, the critical and the fall

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). All of it is in
the combat stage, `crates/ui/src/screens/battle/` (`playback.rs` lays out
the beats, `stage/motion.rs` moves the pictures, `stage/bursts.rs` starts
the bursts of `assets/data/bursts.ron`). The rules so far are in
`docs/design/look-and-feel.md`, *Combat screen* and *Hits in the fight*.

- **The flash hides the burst.** A hit target is a solid white shape for
  0.1 s (`FLASH_S`). The burst starts at the same instant, and its first
  frames are white too: white on white. By the time it shows, the striker,
  held for only 0.08 s (`HOLD_S`), is already sliding home. A critical
  flashes for 0.2 s with a white veil over the whole stage for its first
  0.07 s, so its star is mostly spent by then.
- **Nothing stops or gives way.** The target shakes 2.5 art pixels to each
  side and never recoils. An exchange of one hit each lasts 2.55 s
  (`TIMINGS`), about half of it with no picture moving, so a short freeze
  can be paid for without longer fights.
- **A critical** differs by a lean back, the veil, the star and a harder
  shake. Portraits with several expressions are in the game, but only
  conversations use them.
- **The killing blow is any other hit.** `motion::struck` knows only miss,
  heal, critical and hit. The fighter stands unhurt for the result, then
  turns see-through over 0.5 s (`TIMINGS.fall`).
- **A fall is silent.** `Playback::with_sounds` has no cue for
  `Beat::Fall`, and `docs/design/audio.md` has no row for it (0424 left
  death out on purpose, for a question like this one). A named ally's last
  words play under the battle's track (`audio.md`: battle scenes "don't
  change the music").

## Nick input

**Decision** (`ask-nick`), two rounds on a private page. Clips of the same
real fights at normal speed, with sound and a volume slider per layer
(music, hits, falls): a plain hit, a critical, a spell, an enemy's fall, a
player unit's fall.

**Round 1**

1. **The moment of contact.**
   - A. Order only: a flash of about 2 frames, the burst right after it,
     the striker holding until the burst peaks (about 0.15 s).
   - B. A, and both pictures freeze on contact (about 0.07 s for a hit,
     0.15 s for a critical), as Street Fighter II does; then the target is
     knocked back about 10 art pixels and slides home.
   - C. B, and the whole stage jolts on critical hits and killing blows.
     Downside: more shaking, which some players dislike.
   - D. As now.
   - Recommended: B, with the jolt on critical hits. About 80 to 120 lines.
2. **A critical's announcement.**
   - A. A band slides across with the striker's portrait for about 0.5 s,
     as Fire Emblem Awakening does.
   - B. Only the eyes, in a thin strip, as Persona 5 does. Shorter; bust
     art cropped that far may read poorly.
   - C. No portrait: the stage darkens and a charge gathers on the
     striker. Works for every fighter, but is less personal.
   - D. As now.
   - Recommended: A for named characters and bosses with a portrait, C for
     the rest. About 120 lines. Ask with it: every critical, or a unit's
     first in a battle? Enemies' too? It must not give the result away
     sooner than today's lean back does.
3. **The killing blow and the fall.**
   - A. Sound only: a body fall as the fighter sinks. About 30 lines.
   - B. A longer freeze and a heavier burst, then the body breaks up in a
     drawn puff with the fall's sound, as Final Fantasy VI's enemies
     dissolve. About 70 to 100 lines.
   - C. B, and for a boss or the battle's last enemy a moment of slow
     motion, as Super Smash Bros. Ultimate does on a deciding hit. About
     120 lines more, and it stays rare.
   - D. As now.
   - Recommended: C. In every option show a quieter fall for the player's
     own units (no puff, a softer sound), and a lighter one for a Casual
     retreat, where the unit isn't dead.

**Round 2**, with round 1's picks in the clips

4. **The music while a named ally's last words are read:** A. carries on,
   as now; B. dips low, then comes back; C. stops, then resumes where it
   was; D. a short sad piece plays, then the battle track. Recommended: C,
   which keeps `audio.md`'s one track per battle. Its cost depends on the
   engine (below).

"Or describe your own" on each.

## Scope

**In:**
- The clips and both rounds. Drawn frames and sounds already bought first:
  ByteWright's *Pixel VFX & SFX Mega Pack* (`heavyhit`, `poof`; sounds
  `bodyfall`, `heavyhit`, `sting_sad`; its `death` is described as a
  cartoon death, so leave it out). If no sound fits, `audio.md`'s process
  for free ones. Never pitch a sound to make a variant.
- The answers with Nick's words in `look-and-feel.md` (*Combat screen*,
  *Hits in the fight*) and `audio.md`.
- **One named impact time.** The design says: the instant the blow lands is
  one moment, before any freeze; the burst, the sound, the freeze and
  0086's press window are all measured from it. Add that line to 0086 and
  1093 (if 0086 is done, to `timing.md`), with how a freeze and a press
  prompt share a killing blow.
- The build tickets. Each says that Cancel still skips, held Confirm still
  hurries, fast animations shorten it, what is heard with combat
  animations off, and what the Playdate's stage does.
- GDD part 7 (*Motions*, *Particles*, the sound table).

**Out (do not do):**
- A switch for flashes and shaking (0093, its question 2). Tell it which
  effects picked here such a switch must calm.
- Timed presses and Steal the Turn (0086); swings, spells and Combat Arts
  (1717); fresher hit sounds and steps (1721); how a boss's half-HP moment
  looks (1697); the plates and the number's size (1714).
- New or commissioned art, and new script lines (AGENTS.md rule 3).
- Merging the trial code.

## Implementation steps

1. Read the design sections above, 0086, 1093, 0944, 0093 and the
   `ask-nick` skill.
2. On a throwaway branch, build each option as changed constants or a
   small patch, and render with `cargo shuyi clip`. It has no sound: the
   page plays each sound at its cue's time (`Playback::cues`). If 1691 is
   done, the feel numbers are in a data file and reload live. For option C's
   jolt, the engine at the pin has `Ctx::shake(Shake)` (engine 4153): it
   moves the whole frame, plates and help bar included, dies away by itself
   and follows the player's shake strength and Reduced motion (0093). Show
   it beside a jolt of the stage's pictures alone, which the game would draw
   itself. `Ctx::flash(Flash)` is the same for a flash over the whole frame.
3. Ask round 1, then 2. Record, file the builds, update 0086 and 1093.
4. For question 4, check the pinned engine first. Its `AudioRequest` has
   play and stop for music, but no pause or resume and no dip without a
   voice, so B, C and D likely need an engine change (Nick's OK first, the
   `engine-change` skill): pause a music track and resume it from the same
   place, or lower the music for a while.

## Acceptance criteria

- [ ] `look-and-feel.md` has the contact, critical, killing blow and fall,
      each with its times marked tunable and Nick's words.
- [ ] `audio.md`'s sound table has the fall's rows (enemy, player's unit,
      Casual retreat) and the music rule during last words.
- [ ] The impact time is defined once, and 0086 and 1093 point to it.
- [ ] 0093, if still open, lists the flashes, freeze and jolts picked here;
      if it is done, the build tickets follow its answer.
- [ ] Build tickets exist for everything that changes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
