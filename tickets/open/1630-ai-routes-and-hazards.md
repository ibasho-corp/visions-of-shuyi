---
id: "1630"
title: Enemies route around kegs and downed units and don't step into a lit keg's blast
type: bug
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1444"]
nick_input: none
completed:
---

# 1630 — Enemies route around kegs and downed units and don't step into a lit keg's blast

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The enemy AI
(`crates/core/src/ai.rs`, whose module docs are its rules) misreads three
things about the map. No shipped battle has a keg or a downed unit yet, so
this is due before 1444 places kegs in Act 1's battles.

1. **It plans through kegs and downed units.** The flow distance
   (`Planner::walk`, `raid_flow`) counts terrain costs only. The real move
   (`search` in `movement.rs`) closes keg and downed-unit tiles
   (`BattleMap::blocks`) and adds a tile state's cost
   (`BattleMap::move_cost`: oil is +1). *Steps:* a keg in a one-tile
   corridor on the short way to the target, and an open detour longer than
   one move. *Expected:* the enemy takes the detour. *Actual:* it walks up
   to the keg and waits there every turn, since every detour tile it can
   reach counts as farther, and the AI never kicks. Raiders freeze the same
   way, and a `Guard` can wake for a way that isn't open. Two copies of
   that cost are in the bots: `Goals::distance` in
   `crates/bots/src/persona.rs` and `seize_walk` in
   `crates/bots/src/record.rs`.
2. **It steps into hazards.** The move after an attack (`move_after` in
   `ai.rs`; Vault, Swoop) picks the tile farthest from its foes and never
   looks at `BattleState::blast_area`, though the normal move does
   (`out_of_blasts`, 1443). And a unit with 3 HP or less walks onto a
   charged tile to attack, and its shock fells it before it acts.
3. **Fliers value ground that gives them nothing.** Fliers get no terrain
   Def or Avoid ([`terrain.md`](../../docs/design/terrain.md), Nick's Q6),
   and combat follows that. `terrain_tenths` and `wakes` don't: a flier
   prefers attacking from a mountain, and a flying `Guard` on a forest
   holds it as good ground.

## Nick input

None. These make the AI follow rules that are written already.

## Scope

**In:**
- One step cost that reads what a real step reads, for the AI and the bots'
  two copies.
- A way that is fully plugged: the unit still comes up to the plug.
- The move after an attack stays out of a lit keg's blast.
- No unit walks onto a charged tile that would fell it.
- Fliers: no terrain points and no "good ground".

**Out (do not do):**
- Whether a `Guard`, `Hold` or `Stationary` unit leaves its post beside a
  lit keg: 1631 asks Nick. Until then it holds, as today.
- The AI kicking or lighting kegs on purpose, or casting on tiles.
- The AI's odds (1627), and the bots weighing kegs and tile casts (1638).
- Scoring the 3 HP a charged tile costs a unit that survives it.

## Implementation steps

About 90 production lines. Write each failing test first.

1. `crates/core/src/element.rs`, beside `BattleMap::move_cost`: add a
   method that gives the cost of a step onto a tile as `Option<u32>`:
   `None` if `self.blocks(pos)`, else `move_cost`. Units are still ignored,
   as the AI's docs say.
2. Use it in `Planner::walk` (its closure also feeds `walk_of` and
   `explore_targets`) and in `raid_flow`; no goal of `raid_flow` or of the
   exit is a blocked tile. Use it in the bots' two copies too.
3. The bots' `Memo::goals` (`crates/bots/src/persona/memo.rs`) keeps a walk
   by its goals and terrain tiles. The cost now also depends on the kegs,
   the downed units and the tile states, so **they must be part of the key**,
   or a persona reuses a walk from before a keg blew up.
4. The plugged way: if a unit has no walk from its own tile with the blocks
   counted, use the field that ignores them for its whole decision (its
   order and `approach`), as today. `walks` and `raids` in `Planner` then
   need the two kinds apart. A `Guard`'s wake test reads only the real walk:
   no way, no waking. The bots' two copies fall back the same way, by the
   unit's (the lord's) own tile: with no distance at all, a persona behind a
   plug would stop walking to its goals. The memo then keeps two
   `GoalDistance`s for a walk, with and without the blocks.
5. `move_after`: choose among its own tile and `move_after_tiles()`, leaving
   out those in the blast and those whose shock would fell it, unless every
   one is. Its own tile no longer wins by default when it is in the blast.
   The shock of this move comes with 1628; the filter is right in either
   order.
6. `decide`: before `out_of_blasts`, drop from the tiles each one other than
   the unit's own whose state's `shock` (`BattleMap::state_def`) is at least
   its HP (after it, a unit whose only tile out of the blast is a deadly one
   would have none left). Share the test with step 5.
7. `terrain_tenths` and `wakes`: take the unit's tags (`Unit::tags(class)`,
   as `combat_input` does). A flying unit gets 0, and its tile is never
   good ground. The healer's tile choice calls `terrain_tenths` too.
8. Update the module docs of `ai.rs`: *Flow distance*, the move after an
   attack, the tiles a unit can stop on, the `Guard`'s open ground, and the
   score's terrain term. Correct `kegs.rs`'s line that the AI "keeps out of
   a lit keg's blast": a unit holding its tile doesn't.
9. Run `cargo xtask playtest ch01 --bot all` before and after (runs with the
   same seeds). Fights without kegs, downed units, tile states or fliers
   must play the same; oil may change a route. Put both results in the PR.

## Acceptance criteria

- [ ] With a keg in a corridor and an open detour, an `Aggressive` enemy
      takes the detour and reaches its target; the same with a downed unit.
- [ ] With the only way plugged, it comes up to the keg instead of standing
      still where it started.
- [ ] A raider walks around a keg to a house; a `Guard` doesn't wake for a
      target only reachable through a keg.
- [ ] A unit with a move after its attack never ends it in a lit keg's blast
      when a safe tile is open to it, its own included.
- [ ] A unit with 3 HP doesn't walk onto a charged tile; one with 4 may.
- [ ] A flier picks a plain tile where it takes no counter over a mountain
      where it takes one; a flying `Guard` on a forest wakes within two
      moves; units on foot choose as before.
- [ ] `cargo xtask playtest` before and after is in the PR, and the winning
      playthroughs pass unchanged.
- [ ] The ticket changes no game system (no GDD part).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one per criterion in `crates/core/src/ai/tests.rs`; for kegs and
  tile states see the helpers of `battle/tests/kegs.rs`
  (`the_ai_keeps_out_of_a_lit_kegs_blast`). In `crates/bots`: a persona's
  walk goes around a keg, changes once the keg is gone (the memo), and
  still leads up to a keg that plugs the only way.
- Property: the memo's tests against working it out again, with kegs and
  tile states on the map.
- Integration: the AI soak test
  (`crates/content/tests/it/ai_soak.rs`) and the winning playthroughs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
