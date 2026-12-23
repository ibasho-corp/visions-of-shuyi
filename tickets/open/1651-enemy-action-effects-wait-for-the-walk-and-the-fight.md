---
id: "1651"
title: "The map changes when the enemy gets there: hold an action's effects, burnt houses and heal numbers until its walk and fight are shown"
type: bug
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1651 — The map changes when the enemy gets there

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; not filmed.

In `crates/ui/src/screens/battle/mod.rs`, `apply_ai` applies the enemy's
command first and then shows it as an `AiAction` (`ai_phase.rs`): a 0.25 s
pan, a 0.2 s mark, then the walk. Only the **units** are held back
(`AiAction::before`). The rest of the map already shows the result, and
`apply` starts every effect's clock at once; `Effects::tick`
(`effects.rs`) ages them in every mode.

What the player sees:

- **A raider's house burns before he moves.** `raid`
  (`core/src/battle/village.rs`) burns it inside the same command. The house
  is burnt ground as the camera starts to pan, and at normal speed its
  0.4 s flash is over before his first step. Chapter 2 has raiders.
- **With Combat animations off, hit stars and reaction bursts play before
  the attacker walks up**, the counter's star on a tile it hasn't reached.
  `look-and-feel.md` (*Hits on the map*) wants each star "at the moment of
  each blow".
- **With Combat animations on (the default), what a fight did to the map is
  never seen.** The shortest fight lasts 1.5 s and its stage covers the map;
  a tile's flash lasts 0.4 s and a heal number 0.6 s. So the player's own
  draining attack never shows its `+N`. An enemy's flash plays during the
  pan instead.
- A keg or tile state the action changes shows its result early too.

Two more cases have the same cause but no shipped battle reaches them yet:
`shown_units` draws a unit that goes down twice during the walk (from
`before` and from `state.down()`), and `unit_tiles` (`critters.rs`) counts
the walker at its destination from the start.

## Nick input

None. It makes the map follow the order already decided.

## Scope

**In:**
- During an `AiAction` the map is the one from before the command: terrain,
  tile states, kegs, danger zone, units and downed units.
- The command's own popups, heal crosses, flashes, blows and reactions wait
  until its walk ends and, with Combat animations on, until its fight's
  stage closes. The player's own fights included.
- The command's sounds (`event_cues`) wait until its walk ends.
- A dated line in 1417's Context: its `MovePlayback` swap must keep the
  earlier map and the held effects, not only `before`'s units.

**Out (do not do):**
- Any timing (`PACING`, `TIMINGS`, `TERRAIN_FLASH_S`), or the order of
  banners, scenes and progress panels.
- A message when a house is lost. It would be new player text: note it for
  Nick in the Completion notes, don't add it.
- Houses shown on fire (0094), damage outside a fight that has no number
  today (1653), and the fight stage's own faults (1660).
- `core`: the state, the history and the AI's choices don't change.

**Expected size:** about 120 production lines, 250 of tests.

## Implementation steps

1. **Failing tests first** (*Tests required*, the first two).
2. **The map before.** Let `AiAction` keep the `BattleState` from before the
   command instead of `Vec<Unit>`: its tables are shared by `Arc`, so a
   clone copies one map and the units, once per enemy action. Add one method
   on `BattleScreen` that returns the state to **show**: that one in
   `Mode::AiAction`, else `self.state`. Read it in:
   - `scene_of_size` (`terrain_scene`, `keg::lay`, `states::lay`,
     `dark::lay`) and `sight`;
   - `shown_units`, for the units and the downed ones, so none is doubled;
   - `unit_tiles`, with the walker counted where the walk shows it;
   - `play_sounds`' state in `animate`, so a step's touch is the terrain
     walked on.

   Check `acting` and `panel_view` too: during the walk the side panel follows
   the walker and must not tell the result (its tile's terrain and state
   come from `acting`). Nothing that applies a command may read this method.
3. **The danger zone.** `apply` calls `threat.battle_changed`. For an action
   that is shown, call it when the walk ends.
4. **Hold the effects.** Split making a command's effects from starting
   them: `show_events`, `blows_landed` and `reactions_landed` fill a pending
   set, as does `event_cues`. Don't freeze `Effects::tick`: the walk adds
   its own step touches in the same mode, and critters and older effects
   must go on. Start the pending parts:
   - **no walk shown, no fight shown** (`EndPhase`, a player's cast, a
     player's fight with Combat animations off, an enemy unseen in the dark
     who fights no one): at once;
   - **sounds**: when the walk ends, so a fight's extra steps keep today's
     timing from its start;
   - **the rest**: when the walk ends, or when the playback ends if the fight
     is shown, a fight skipped with Cancel included.

   `apply` can't tell whether a walk follows: `apply_ai` makes the
   `AiAction` after it, and returns early for a unit unseen in the dark. So
   `apply` only fills the pending set, and what is due at once starts when
   `apply_ai`, or `apply`'s other callers, are done.

   Start the held ones in `animate`, in the same frame that `mode.tick` leaves
   `AiAction` or `Combat`. A frame between would draw the new map without its
   effects, and a mark that a reaction uses up (`mark_until_hit`) would
   blink.
5. Follow ADR-0038: this is all in the screen and its scene; no skin changes.
6. Add the line to 1417, and update the docs of `ai_phase.rs` and
   `effects.rs`, which say that only the units wait.

## Acceptance criteria

- [ ] An enemy raider's house is a house in the scene on every frame of his
      action, and burnt with its flash at full strength on the next.
- [ ] Combat animations off: no hit star, reaction or number shows until the
      attacker has arrived; then one star per landed blow, as today.
- [ ] Combat animations on: a draining attack's `+N`, and the flash of a tile
      an attack changed, start on the first frame after the stage closes.
- [ ] Holding Confirm through the walk, or Cancel in the fight, loses none.
- [ ] The step touches and sounds of a walk are unchanged, except that a unit
      that falls in its own attack now has them too (`play_sounds` looks the
      walker up in the battle after the command, where it is gone).
- [ ] The state hashes of a replayed enemy phase are unchanged.
- [ ] 1417 names what its swap must keep.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration, on the battle screen, reading the scene or `Effects`, never
  colors:
  - `test_village` with a raider about three tiles from a house: terrain and
    flash frame by frame;
  - animations off, an enemy walks five tiles and attacks: no `Hit` touch
    before its walk ends. The same for a fight that sets off a reaction;
  - animations on, a player's draining attack: no heal popup before the
    playback ends, one at age 0 after it; again with the fight skipped;
  - an enemy's action that changes a keg or a tile state;
  - a unit that goes down in its own attack is in the scene once per frame;
  - an enemy that acts unseen in the dark leaves nothing pending;
  - the danger zone, shown, changes only after the walk.
- Snapshot: existing ones may change only where an effect now starts later;
  explain each in the notes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
