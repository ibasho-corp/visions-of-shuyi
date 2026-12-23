---
id: "1718"
title: "Decide: how the battle shows arrivals, chests and saved houses, buffs, a new party member, and the turns left"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1718 — Decide: how the battle shows arrivals, chests and saved houses, buffs, a new party member, and the turns left

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The rules report
these moments as events, and the screen gives them little or nothing.
`event_cues` (`crates/ui/src/screens/battle/event_sounds.rs`) has sounds
only for a step, a cast and a heal.

- **Reinforcements** (`Event::UnitsArrived`): nothing in `crates/ui` reads
  it. In `ch05` a pair arrives in the map's two top corners on turn 3,
  usually off screen. `turn-structure.md` already says the "camera pans to
  them", and 1684 builds that pan: **the pan is not asked here**, only the
  sound and an entrance.
- **Rewards on the map** (`ChestOpened`, `HouseSaved`): one line of text
  for 1.5 s (`loot.rs`), no sound, nothing on the tile. A house burning
  (`HouseBurned`) and a weapon breaking (`ItemBroke`) have no sound. A
  purchase, a sale and a repair play the plain menu sound.
- **A buff or a rally:** `EffectApplied` is read nowhere in `crates/ui`. A
  rally that can be used once a battle (+3 Str and Def to allies within 2
  tiles) ends in a small arrow on each unit. No sound, no sign of whom it
  reached.
- **A new party member:** `FlowScreen::play` (`flow.rs`) calls
  `joins_in_scene` and shows nothing; `BattleRewards.joined` (`campaign.rs`)
  has no reader. The player finds the unit in the next Preparations.
- **The turn and the objective:** `look-and-feel.md` (*Screen layout*)
  describes a status line with the chapter, objective, turn and rewinds
  that the screen doesn't have. `turn-structure.md` places the turn in the
  map menu's Objective page and the phase banner, which is gone after a
  second. On `ch05` (hold for 10 turns) the turns left are two presses
  away, and on `ch02` so are the houses lost. Nick asked for a corner count for
  delves; 1281 builds it for delve floors only.
- **A fallen unit with a rewind left:** in Classic nothing reminds the
  player that Rewind can undo it, and it can't be opened until the enemy
  phase ends (`can_open_rewind`, `battle/mod.rs`). Only the "badly hurt"
  tip names Rewind, once.

**Candidates are bought:** ByteWright's *Pixel Game Sound Effects* (`horn`,
`sting_danger`, `quest`, `chest`, `itemget`, `coin`, `coinbag`,
`purchase`, `equip`, `sting_win`, `heartup`, `shatter`, `buff`, `debuff`)
and the *Pixel VFX & SFX Mega Pack*'s drawn effects (`chestburst`,
`coinfountain`, `itempop`, `buff`, `bless`, `ringburst`), both under
`assets-private/library/bytewright/`.

## Nick input

**Decision** (`ask-nick`), on moving pictures of real battles in the
picture look, with a listening page whose layers (music, place sounds,
effect) each have a slider. Three rounds, each question with "or describe
your own".

**Round 1: arrivals and rewards.**

1. **Reinforcements, once the camera is on them** (`ch05`, turn 3).
   A. No sound. B. *(recommended)* One short warning for enemies and a
   brighter one for friends. C. B, and the arrivals fade in. Downside of
   C: longer on every wave. B is about 20 lines on top of 1684, C about 60
   more.
2. **A chest, its gold, a saved house.** A. A sound each. B.
   *(recommended)* A sound and one drawn burst on the tile, as a heal has.
   C. As now. Downside of B: two more sheets to choose. About 80 lines.
3. **Which of these get a sound too:** a house burning, a weapon breaking,
   buying, selling and repairing. Recommended: all, each short. Downside:
   more sounds in a phase where several houses burn. About 30 lines.

**Round 2: buffs and a new member.** Wanted before 1083 and 1009 add more
recruits, in either order.

4. **A buff or a rally.** A. A drawn burst on each unit reached and one
   sound for the use, as Final Fantasy Tactics plays an effect on each unit
   a spell reaches. B. *(recommended)* A, and the skill's name over the
   user. C. As now. About 100 lines for B.
5. **Someone joins,** shown at the end of the scene, or after the results
   for someone won in battle, never in the middle of a scene. A.
   *(recommended)* One line naming them, with a short jingle, as the
   Shining Force games do, and a "New" mark in Preparations and camp until
   they are looked at. About 120 lines. B. A card: portrait, name, class,
   level, talent, weapon and skill. Richer, but a page of numbers right
   after an emotional scene can break its mood. About 200 lines. C. Leave
   it to the scene. Show A and B after a real recruit scene.

**Round 3: what stays in view.**

6. **The turn and the objective.** A. A small corner line in every battle
   (Into the Breach keeps its turns left on screen). B. The same in the
   side panel's empty space. C. *(recommended)* The corner line only when a
   number matters: a hold, a turn limit, houses, an escape. D. As now, and
   the design's status line is dropped. Ask with it whether the rewinds
   left belong there. Downside of A to C: something over the map. About 250
   to 400 lines, shared with 1281's delve line.
7. **A unit falls in Classic with a rewind left.** A. As now. B.
   *(recommended)* When control returns, the Rewind hint lights up and the
   panel names who fell and the charges left, until the player acts. C. A
   small box asks: rewind, or go on. Downside: B can be missed, C interrupts
   those who had decided. Nothing shows with no charge left or in a mode
   without rewinds. Ask whether Casual gets it too. About 60 to 80 lines.

## Scope

**In:**
- The rounds, and the answers in `docs/design/`: `audio.md` (cues, with
  their file and credit), `look-and-feel.md` (bursts, corner line, hint),
  `turn-structure.md` and *Screen layout* made to agree on where the turn
  shows, and `battle-scenes-and-recruitment.md` (the welcome).
- The build tickets, `blocked_by` this one. Those that play an effect or a
  sound of an enemy's action are also `blocked_by` 1651, which holds it
  until the walk and fight are over; the arrivals' one by 1684.
- A line in 1083, 1009 and 1281 naming the build ticket they share with.
- The GDD's parts 3, 7 and 8 where their text becomes wrong
  (`content-change` skill).

**Out (do not do):**
- The arrivals' camera pan (1684); the results screen's rows, recruits
  included (1683). Say in the answer how the welcome and that row fit
  together, so that nobody is announced twice in full.
- The phase banner's sound (0031) and a promotion's (0606).
- How a unit falls, a companion's death included (1715).
- The sounds of elements, reactions and kegs: 1666.
- Whether a raided village shows fire (0094); shop music (0028).
- Any script line or tip wording: paused until 0766 finds a writer. "Name
  joined the party" is interface text.
- Code.

## Implementation steps

1. Read `audio.md` (*Sound effects*), `look-and-feel.md` (*Particles and
   small touches*, *Screen layout*) and the state of 1651, 1683 and 1684.
2. Render the base frames with `cargo shuyi frame-png`: `ch05` at turn 3,
   a chest in `ch03`, a house in `ch02`, a buff, a recruit scene's end. For
   the buff use the lead's Inspire in `ch01`: Rally belongs to the
   Commander, a tier 2 class no battle file starts with.
3. Build the listening page as 0020 and 0031 describe. Check each file for
   hum or buzz first. Quiet, short takes first: they repeat. Bought sounds
   may never be in this repository: where they can ship from is step 1 of
   1721; reuse its answer, or 1666's, or find it out as written there.
4. Ask round by round; record after each, so a later session can go on.
5. Write into the build tickets: Confirm skips the wait; a wave gets one
   sound per group; **a dark delve floor never shows or hints at an
   arrival the party can't see**; a skipped scene still shows the welcome;
   the script preview shows none; what the glyph look and the Playdate
   show (its console is 50×15).
6. The corner line is one widget with 1281's: whichever is built first
   makes it, the other uses it. Its texts exist (`turn_text` in
   `map_menu.rs`, `village_count` in `objective.rs`).

## Acceptance criteria

- [ ] `docs/design/` holds an answer for each of the seven questions, with
      an example, and no longer describes a status line that won't exist.
- [ ] Every chosen sound and effect is named with its file and credit row.
- [ ] Build tickets are filed with the blockers above; 1083, 1009 and 1281
      name the ones they share.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None of its own. `every_design_cue_is_in_the_manifest`
  (`crates/content/src/audio.rs`) must still pass: a new cue in `audio.md`
  goes in that test's `RESERVED` list until its build ticket adds it to
  the manifest.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
