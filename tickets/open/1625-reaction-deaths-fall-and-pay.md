---
id: "1625"
title: A unit felled by a hit's own reaction falls properly, and the target counts as a kill
type: bug
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1625 — A unit felled by a hit's own reaction falls properly, and the target counts as a kill

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; nothing was run.

Every combat goes through `BattleState::clash`
(`crates/core/src/battle.rs`). It resolves the strikes, builds a `Tally`
from them, then calls `react_to_hits` (`battle/elements.rs`), where the
element reactions of the hits (1091, 1439) can hurt units too: the blaze of
oily ground, a push into something, a chain of lightning. Two things are
wrong after that step:

1. **A fighter at 0 HP can stay on the map.** `react_to_hits` leaves the
   two fighters for its caller to remove. `attack()` removes the attacker,
   the target and the units an art struck, but `overwatch()`
   (`battle/arts.rs`) removes only the unit that moved, never the shooter.
   An Oil archer at 5 HP or less who shoots from oily ground at a
   Fire-marked enemy on connected oily ground is burned by her own shot's
   blaze: 0 HP, no `UnitFell`, still blocking her tile, ready again next
   phase. If she is the lead, the battle isn't lost (`judge` reads
   `fallen`). `attack()` has the same hole for a Chain Strike ally (the
   strike's `by`); it opens once weapons carry an element (1099).
2. **The kill isn't paid.** `Tally::of` sets `killed` from the strikes
   alone. A target left at 1 to 5 HP and then felled by the blaze pays the
   "dealt damage" award: at equal levels 20 EXP and not 60, for a boss 20
   and not 100, and no class points for a kill. `progression.md` gives the
   lower row only when "the target survived", and Nick gave a Shove
   collision the kill award, so this is a bug and no question. Chapter 1's
   own party can cause it (oil, then fire).

Four smaller slips on the same path are fixed here too:

- When an Overwatch shot fells the unit that moved, `act()` returns before
  `after_action`, so a keg the shot's fire set to fuse 0 waits for a later
  action.
- `visit_shop` overwrites the live unit with a copy made before the walk
  and restores only its HP, so a mark, an effect, a push, the mount lock or
  a mount change from the walk is undone.
- `chain_strikes` is worked out before the user has moved, so an ally's
  aura (Leadership) counts from the user's old tile.
- A Chain Strike ally still strikes a target that the user's own hit has
  pushed away from it.

## Nick input

`None.` The written rules cover the target.

## Scope

**In:** the removals, the kill award for the clash's own two units, and the
four slips above.

**Out (do not do):**
- What a unit does when an Overwatch shot pushed it, or felled its target,
  before it acted; and any EXP for bystanders, tile casts and kegs. Both
  are questions for Nick: 1631.
- The forecast (1626), the AI (1627), showing this damage on the map
  (1653): any order works. Wider random-play tests (1645), which wait for
  this ticket.

## Implementation steps

Expected size: about 60 production lines in `core`, 250 of tests. Write
each failing test first.

1. **Removal.** In `overwatch()`, remove the moved unit, then the watcher,
   after each shot: `remove_fallen(&[id, watcher], …)`. `award_combat`
   already skips a side that left the map. In `attack()`, build the removal
   order from the target, then each strike's `at` and `by`, then the
   attacker; correct the comment above it, which says only struck units can
   fall. `remove_fallen` ignores ids that are gone, so repeats are safe.
2. **Whose kill.** `react_to_hits` handles the attacker's hit, then the
   defender's. Have it return `[bool; 2]`: for each side, whether its
   opponent stood (HP above 0) before that side's `mark_hit` and `react`
   and is at 0 HP after them. `clash` ORs that into `tally.killed`. Compare
   around each side's reaction and not once at the end: a unit burned by
   its **own** hit's blaze must not pay its opponent.
   Leave `tally.dealt` and weapon EXP alone: they count the strikes' HP.
3. **Kegs.** `walk()` judges the battle itself when the moved unit falls.
   On that path call `blow_kegs` first, then judge. Don't call
   `after_action`: a unit shot down took no action, so no fuse burns.
4. **Shop.** `Till` changes only the unit's `loadout`. Write back that
   field alone in `visit_shop` and drop the HP workaround.
5. **Chain Strike.** Give `chain_strikes` the user's `dest` and use it for
   the user's position in `bonuses` (`skills.rs`) and `partners_near`
   (`supports.rs`). `fighters` calls both and takes a `Fight`, so an optional
   `(UnitId, Pos)` field there (like `preview_reaction`'s `moved`) reaches
   them without a new argument; the other `Fight`s leave it `None`. In `fight()`, skip a strike whose `by`
   isn't the attacker if it is no longer next to `at`.
6. In `docs/design/progression.md`, under the EXP table, add one line: a
   target felled by the reaction of the hit counts as killed by whoever
   made the hit.
7. EXP changes move level-ups and the RNG after them. Run the replay tests
   and `cargo xtask playtest`; re-record the wins that no longer win
   (`cargo xtask bot-wins <battle>`, ADR-0130) and give the changes in the PR.

## Acceptance criteria

- [ ] A watcher felled by its own shot's reaction gives `UnitFell`, frees
      its tile and gets no EXP; if it is the lead, the outcome is `Defeat`.
- [ ] At equal levels a target finished by the hit's reaction pays 60 EXP
      before the pace (100 for a boss) and the kill's class points.
- [ ] No keg is left at fuse 0 when a command ends.
- [ ] A shopper keeps its wounds and a mark put on during its walk.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md
      rule 11), or the ticket changes no game system (expected: none).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, in `crates/core/src/battle/tests/` (`reactions.rs` has `on_watch`,
  `strikes.rs` the Chain Strike cases, `marks.rs` the element maps):
  - an Oil watcher on connected oily ground; a Lightning watcher on
    connected wet ground; the lead as the watcher;
  - an enemy that planned to attack the fallen watcher: no panic;
  - a Chain Strike ally whose test weapon has an element falls to its own
    overload;
  - the kill award by blaze, by Wind's push into a wall and by melted ice;
    by a counter's reaction; for a boss; and an attacker felled by its own
    blaze that pays the defender nothing;
  - a keg set off by a shot that fells the mover blows in the same command
    and other lit fuses don't burn;
  - a marked shopper; a Leadership holder who walks out of range before
    Chain Strike; a push that breaks contact, with no ally strike after it.
- Property: the replay test over `random_hits` in `marks.rs` asserts HP
  above 0 for every unit on the map, not only for marked ones.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
