---
id: "1628"
title: Rooted, charged, burnt and disarmed hold in every case the rules name
type: bug
milestone: M2 Core rules
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1628 — Rooted, charged, burnt and disarmed hold in every case the rules name

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Four lasting
states have a case where `core` doesn't do what the rules say. They come
from [`magic.md`](../../docs/design/magic.md) (*Element states on tiles*,
1091; *An element left on a unit*, 1439), the village rule (0313) and
[`combat-arts.md`](../../docs/design/combat-arts.md) (Disarm, 0328).

1. **A root or brittle put on a unit in its own phase never lands.**
   `magic.md`: Ice on a wet tile roots the unit "next phase", counters
   included; brittle is Def −3 "until the end of the target's next phase".
   `BattleState::root` (`battle/elements.rs`) and `mark_debuff`
   (`battle/marks.rs`) both skip a unit of the phase being played, because
   a `TimedEffect` stores only the phase it ends at and would end too soon.
   But the forecast promises it (`Counter: Frozen`, `· rooted`).
   *Steps:* a swordsman stands in a river and attacks an Ice caster, who
   counters with Frost and hits. *Expected:* rooted in his next phase.
   *Actual:* he walks away. An Overwatch shot with an Ice or Lightning
   element at a moving unit has the same gap.
2. **The move after an attack ignores both states.** `move_after_paths`
   (`battle/skills.rs`; Vault, Swoop) never reads the root, and
   `move_after` never calls `shock_on_arrival`, which only `walk`
   (`battle.rs`) does. *Expected:* a rooted archer who uses Vault is
   offered no move, and ending the move on a charged tile costs 3 HP, as
   walking there does. *Actual:* she steps off freely and takes 0.
3. **A burned house comes back.** A house tile is open ground, so Oil then
   Fire sets it burning, with `then: house` in `BattleState::burning`. If
   a raider ends its action beside it, `raid` (`battle/village.rs`) makes
   the tile `burnt` but leaves that entry. When the fire ends, `burn_out`
   burns whoever stands there and sets the tile back to `house`: the map
   shows a standing house with its avoid bonus while the village counts it
   lost. (The count and the outcome stay right.)
4. **Disarm on a unit that counters with a spell depends on one point of
   hit.** `sure_disarm` (`battle/arts.rs`) drops the counter at hit 100
   whatever the defender fights with; at 99, a landed Disarm leaves the
   spell counter, since `fighters` takes away only a weapon.

## Nick input

None. Every rule here is written already; for Disarm the documents disagree
and this ticket picks one reading as *the agent's starting rule* (the
*Exact rules* of `combat-arts.md` are starting rules).

## Scope

**In:**
- **Own-phase effects:** a root or brittle put on a unit during its own
  phase lasts through that unit's **next** phase. The root doesn't stop
  what the unit is doing now: its action after an Overwatch shot, a move
  after its attack, or acting again (Unbroken Stride). Brittle's Def −3
  counts at once.
- **The move after an attack:** none for a rooted unit; a charged tile's
  shock at its end, which can fell the unit.
- **The burned house** stays `burnt`, with no fire damage there later.
- **Disarm:** it takes away weapon attacks and weapon counters. A spell
  counter stays, at any hit (0328: "Spells still work").
- The texts that say otherwise (step 7), the GDD's Disarm line included.

**Out (do not do):**
- Overwatch on the move after an attack: it fires on the move before the
  action only (`combat-arts.md`).
- Whether the player's own fire destroys a house. Today it doesn't.
- The reaction's other gaps: 1625 (deaths and pay), 1626 and 1627 (forecast
  and AI odds). Either order works.
- How damage outside a fight is played (1653) and how rooted units look on
  the map (1643).
- The AI avoiding a charged tile (1630).

## Implementation steps

About 120 production lines in `crates/core`, and as many of tests again.
Write each failing test first.

1. `TimedEffect` (`skill.rs`): add a count of ends to skip, for example
   `skip: u8`, with `#[serde(default, skip_serializing_if = …)]` so that 0
   is left out: old saves load, state hashes don't move, and
   `SAVE_VERSION` stays. `Mark::phases_left` (`set_mark` in `marks.rs`)
   already solves this for marks. `Unit::expire_effects(phase)` lowers a
   `skip` above 0 instead of ending the effect. One skip is enough: a
   debuff's `until` is the slot right after the unit's own phase.
2. `root` and `mark_debuff`: drop the filter on the current phase and set
   `skip: 1` for a unit of that phase. Keep "no second root from the same
   hit" (`u.effects.contains`) and the `hp > 0` check of `mark_debuff`.
   `add_effect` replaces an effect of the same source, so on a unit that is
   rooted **now**, a new root with a `skip` would free it for the rest of
   its phase (Unbroken Stride): there, push the new one beside the old,
   which ends with this phase.
3. Add `Unit::is_rooted()`: an effect with `rooted` and **`skip == 0`**.
   Use it in `Unit::move_points` and in `move_after_paths` (return no
   paths). `act()` and `offer_move_after` then end the action, and a rooted
   raider still burns its houses there. In `fighters`, give a rooted
   attacker a `post_move` of 0, so the AI doesn't score a move it won't get.
4. `move_after`: after `UnitMoved`, call `shock_on_arrival`. If the unit is
   at 0 HP: `remove_fallen`, no raid, no `UnitActed`, then `judge`. `walk`
   has the same few lines: share them in one helper. Clear `pending_move`
   on both ways out.
5. `raid`: when a house burns, remove its entry in `self.burning`, if there
   is one, and the stored state on that tile with it (oil that keeps a fire
   going), before the tile becomes `burnt`. Send `TileStateChanged` when
   `tile_state` changed. A house that is oily but not on fire keeps its oil.
6. `sure_disarm`: drop the counter only if the defender counters with a
   weapon (its `CombatantInput`'s weapon has a `kind`; the caller has it).
7. Texts: the module docs of `elements.rs` and `marks.rs` (the "not on a
   unit of the phase being played" lines), `TimedEffect` and
   `debuff_until`, `village.rs`, `ArtStatus::Disarmed`. In
   `combat-arts.md`, *Exact rules*, Disarm: "can't counter any combat"
   becomes "can't attack or counter with a weapon", as its table row says.
   The GDD's Disarm line (`assets-private/gdd/parts/05-…`, *The trickier
   ones*) says the same wrong thing: change it with the `content-change`
   skill (a private pull request and its pin file).
8. Unit info shows when an effect ends (`until_text`,
   `crates/ui/src/screens/battle/skills.rs`). With a `skip`, "until Other
   phase" is a turn early: add texts in `assets/lang/en/ui.ron` that say it
   is next turn's phase, within `EFFECT_W` (18 columns).

These tests pin today's behavior and must change:
`a_counter_that_freezes_the_attackers_tile_doesnt_root_it`
(`battle/tests/elements.rs`), `a_counters_brittle_isnt_put_on_the_attacker`
(`battle/tests/marks.rs`), and the property in `battle/tests.rs` that every
effect with `until == phase` is gone once that phase starts (allow one that
had a `skip` before the start).

## Acceptance criteria

- [ ] A unit frozen by a counter has 0 move points in its next phase and
      full ones in the phase after; one made brittle has Def −3 until the
      end of its next phase.
- [ ] A unit frozen by a counter in its own attack still gets that attack's
      Vault move; one frozen in an earlier phase gets none, also when a
      counter freezes it again in this attack.
- [ ] A Vault onto a charged tile costs 3 HP; at 3 HP or less the unit
      falls, with `UnitFell` and no `UnitActed`, and a fallen lead loses
      the battle.
- [ ] A house oiled, set on fire, then burned by a raider is still `burnt`
      after the next Player phase starts, with no `BurnDamage` there.
- [ ] Disarm on a unit with a spell equipped: the counter is in the
      forecast and comes at hit 100 and at hit 99. On a unit with a weapon
      equipped nothing changes.
- [ ] A save made before this ticket loads, and `SAVE_VERSION` is the same.
- [ ] `magic.md`, `combat-arts.md`, the code's docs and the GDD's Disarm
      line agree; the private pull request is linked.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one test per criterion above, in `battle/tests/` (`elements.rs`,
  `marks.rs`, `skill.rs`, `village.rs`, `rule_arts.rs`); an Overwatch shot
  that roots a mover, who still acts; a rooted raider that burns a house; a
  save and load of an effect with a `skip`.
- Integration: a counter that would freeze, where the reactions in
  `preview_attack` match the effects then applied.
- Property: the timed-effect property above, still run on random play.
- Snapshot: Unit info with an effect that lasts into next turn.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
