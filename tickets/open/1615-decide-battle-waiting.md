---
id: "1615"
title: "Decide: where the battle stops making the player wait"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1615 — Decide: where the battle stops making the player wait

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), which filmed the
first enemy phase of three battles at the default settings:

| Wait | Seconds now |
| ---- | ---- |
| `ch01`: 9 enemies that stay put and do nothing | 4.05 of 15.2 |
| `ch03`: 12 such enemies | about 5.4 of 9 |
| `ch04`: 6 enemies that only walk, one by one | about 7 of 16 |
| Each phase banner | 1.0 |
| The EXP bar after a fight | 1.1 (fills 0.6, stays 0.5) |
| A fight of two strikes, three strikes | about 2.55, 3.6 |

How it works today (`crates/ui/src/screens/battle/`):

- Every enemy's action moves the camera (0.25 s) and marks the unit
  (0.2 s), also when it only waits on its own tile (`apply_ai` in `mod.rs`,
  `PACING` in `ai_phase.rs`). Units acting wholly unseen in the dark are
  already passed over.
- In the enemy phase, holding Confirm plays faster (×4, the walk 12 tiles
  a second) and Cancel skips one fight. Nothing skips the rest of the
  phase; that was the agent's starting rule in 0502.
- Phase banners (`PHASE_BANNER_S` in `banner.rs`) ignore the speed
  settings and held Confirm. While one is up, `update_frame` (`mod.rs`)
  drops every key but Confirm. The EXP bar drops all but Confirm and
  Cancel; your own unit's walk, all but Confirm. (The zoom key and
  the one for whose elements show work at any time.)
- Combat animations is On or Off, for every fight.

## Nick input

**Decision** (`ask-nick`), in two short rounds. Film a real enemy phase
with `cargo shuyi frame-png` (`--every`, `--count`, `--sheet`) and show it
as an animated picture beside each option; the pictures stay local. Check
each claim about a real game before showing it.

**Round 1**

1. **Enemies that stay put and do nothing.**
   - A. The camera passes over them; one that attacks, heals, uses
     something or sets off a scene is still shown. Saves about 4 s in
     `ch01`'s first enemy phase and 5 s in `ch03`'s. Downside: you no
     longer see each one choose to stay.
   - B. As today: every enemy gets its turn on camera. Downside: the wait
     in the table stays, and grows with every guard on a map.
   - C. Mark them briefly without moving the camera. Downside: it still
     takes time, and marks off screen are missed.
   - *Recommended:* A. *Build:* about 100 lines with tests.
2. **Skipping the rest of the phase.**
   - A. No skip: hold Confirm to speed up, as today. Downside: a long
     phase still has to be sat through.
   - B. One key skips to the result, as Start does in Fire Emblem
     Awakening. Downside: you may miss why a unit is hurt.
   - C. As B, but it stops for what matters: one of your units falling, a
     level-up, a scene, the battle's end. Downside: a hit that kills
     nobody still goes by unseen.
   - Then, for B or C: a tap or a held key (Cancel already skips a fight,
     so one tap too many could skip a phase), and is there a short summary
     of who was hit?
   - Tell him: with timed presses (0086, 1093) a skipped blow would count
     as Good, and a skip gives up Steal the Turn (1094) for that phase.
   - *Recommended:* C. *Build:* about 400 lines; the enemies' thinking must
     be spread over frames so that a slow machine doesn't freeze.
3. **Keys pressed while you wait.** A yes or no for each:
   - PLAYER PHASE banner: a cursor or map key closes it and acts at once;
     Confirm only closes it, so nobody is selected by accident.
   - EXP bar: once it is full, a map key closes it and acts.
   - Your unit's walk: Cancel ends it and goes back to choosing the path.
   - Phase banners follow the speed settings and held Confirm (1.0 s
     becomes 0.5 or 0.25).
   - Only a new press counts, never a held arrow. Downside: a player who
     presses early may miss a banner.
   - *Recommended:* yes to all four. *Build:* about 200 lines.

**Round 2**

4. **Enemies that only walk.** They already act after all that attack.
   - A. One at a time, as today. Downside: the longest wait.
   - B. Staggered: the next sets off a moment after the last, when both
     are in view.
   - C. All that fit in one view walk together, like an XCOM 2 pod
     scattering when it sees you.
   - D. One at a time, but the mark shows during the camera's move: saves
     0.2 s for each acting enemy. Downside: the smallest saving, and the
     mark is easier to miss while the map slides.
   - B and C save an estimated 4 to 5 s in `ch04`'s first phase. Downside:
     it is harder to follow who went where. Attacks, heals and scenes
     always play alone.
   - *Recommended:* B. *Build:* D is small. B and C need an engine change
     (Nick's OK first, the `engine-change` skill): the grid kit's move
     playback shows several units' walks at once.
5. **Combat animations for some fights only.**
   - A. On or Off, as today. Downside: whoever tires of the small fights
     loses the big ones too.
   - B. Adds "Your turn only": the enemy's fights play on the map.
     Downside: a boss's attack on you isn't seen up close.
   - C. Adds "Bosses and named characters only". Downside: fights with
     your named party count too, so it may skip few.
   - D. Both B and C. Downside: four values to read in Options.
   - The Game Boy Advance Fire Emblems let you set it for each unit
     (Solo), which is more to manage. Then: does a killing blow or a
     critical always play in full? The default stays On.
   - Tell him: a fight that isn't shown can't have timed presses.
   - *Recommended:* D. *Build:* about 200 lines; an old save's On or Off is
     kept.

Every question ends with "or describe your own".

## Scope

**In:**
- Asking, and recording Nick's words and the rules: the enemy phase in
  `docs/design/turn-structure.md` (a new section on how it is shown), the
  speeds and the animation setting in `options.md` (*Speeds*), the keys in
  `controls.md`; the rows of `docs/design/README.md`.
- Filing the build tickets with `write-ticket`: only for answers that
  change something, small ones together, each with its tests (a skipped or
  shortened phase leaves the same state and history as a watched one).
- If round 2 picks B or C, a note in 1417, which rebuilds the playback for
  one walking unit. Best answered before 1417 starts; if 1417 is done, the
  build ticket changes its result.
- If 0086 is still open, a line there on what a skip does to a press.

**Out (do not do):**
- Building anything.
- How long the EXP bar takes and whether play goes on under it (1388).
  Question 3 is only about the keys; if 1388 lets play go on under the
  bar, drop that part.
- Showing the enemy's turn ahead of time (Nick has refused it).

## Implementation steps

1. Read the three design files, 0086, 1388, 1417 and the `keyboard-input`
   skill (keys are named through the player's keymap).
2. Film one enemy phase, then run round 1 and round 2.
3. Record, update the tickets named above, file the build tickets.

## Acceptance criteria

- [ ] All five questions have Nick's answer, quoted, in the design files,
      with numbers the agent chose marked *tunable*.
- [ ] Each answer that changes the game has a build ticket; 1417 and 0086
      match the answers.
- [ ] The GDD parts `03-battle-rules.md` and
      `08-controls-interface-options-and-platforms.md` are updated if
      their text would now be wrong (`content-change` skill).
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision). The build tickets carry the tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
