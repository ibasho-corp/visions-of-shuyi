---
id: "1665"
title: "World map: Find goes to the next battle, not one already won"
type: bug
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1665 — World map: Find goes to the next battle, not one already won

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; nothing was run.

On the world map, **Find** lists kinds of place (Your army, Towns, Story
battles, Side quests, Fixed skirmishes, Random skirmishes). Highlighting a
row moves the cursor to that kind's place nearest the army, and Previous /
Next unit then go through that kind (`docs/design/controls.md`).

*Steps:* win a story battle on the world map, so that the army stands on
it. Open Find and highlight **Story battles**.
*Expected:* the cursor goes to the next story battle.
*Actual:* it stays on the army. The won battle still counts as a story
battle and is at distance 0.

The code is in `crates/ui/src/screens/world_map.rs`. `cycle` builds the
list for Find and for Previous / Next. It keeps a place by
`FindKind::holds`, which looks only at the node's kind, never at
`WorldMap::is_cleared`. `find` then takes the nearest with `min_by_key`.
Fixed skirmishes and side quests do the same after a win. The Find tests in
`world_map/tests.rs` jump only to towns and to a battle not yet won.
(`skirmish_marks_levels_find_rows_and_hover_work_in_both_skins` reads
`cycle` with a random skirmish on a won place; that stays right.)

A second case in the same line: the list also holds places that are shown
but **not open yet**, drawn gray. If a locked battle is nearer than the open
one, Find goes to the locked one.

## Nick input

None. *The agent's starting rules* (no design document says either):
won battles are not in Find's lists, and Find prefers an open place to a
nearer locked one.

## Scope

**In:**
- Find's rows Story battles, Side quests and Fixed skirmishes leave out
  battles already won, for the jump and for Previous / Next while Find is
  open.
- The jump goes to the nearest **open** place of the kind; only if none is
  open, to the nearest locked one. Previous / Next still visit the locked
  ones.
- The two rules in `docs/design/controls.md` (*Find*) and
  `docs/design/world-structure.md` (*Find's nearest place*), marked as the
  agent's starting rules.

**Out (do not do):**
- Previous / Next with Find **closed**: they go through every shown place in
  the map's order, won ones too, as `controls.md` says.
- A random skirmish on a won place: it is a battle to fight, and stays under
  Random skirmishes only.
- A kind with nothing left: highlighting its row leaves the cursor where it
  is, silently, as today. A Denied sound there would play just from passing
  the row. Previous / Next already play Denied.
- Delve and beast-hunt places (1281, 1279).
- The world map's Cancel, panel text and music (1650). Either order works.

## Implementation steps

Expected size: about 10 production lines, 80 of tests.

1. Write the failing tests below first.
2. In `cycle`, when a `kind` is given and the place has no random skirmish,
   also require that it isn't a won battle:
   `!(n.kind.is_battle() && def.map.is_cleared(&n.id, &self.campaign))`.
   Leave the `kind == None` path alone.
3. In `find`, use the key `(!open, distance)`, with
   `def.map.is_open(id, &self.campaign)`. `false` sorts before `true`.
4. Optional, only if it stays small: `panel` and `places` work out a
   place's state (random group, won, kind) again. One shared function beside
   `PlaceMark` in `world_map/view.rs` may serve all three. The panel must
   keep the kind's own label on a won battle.
5. Update the two design documents.

## Acceptance criteria

- [ ] With the army on a won story battle, Find > Story battles puts the
      cursor on the next open story battle.
- [ ] Won side quests and fixed skirmishes are skipped the same way.
- [ ] With a locked story battle nearer than the open one, Find picks the
      open one.
- [ ] With Find closed, Next unit still stops at won battles.
- [ ] Highlighting a kind with none left leaves the cursor and plays only the
      list's own move sound, no Denied.
- [ ] The Completion notes list the two starting rules under `### For the
      Act 1 playtest (1064)`.
- [ ] All gates in the `run-gates` skill pass. No game system changes, so
      the game design document stays as it is.

## Tests required

- Unit, in `crates/ui/src/screens/world_map/tests.rs`, on `test_world`:
  - won: `clear_node(&map, "ford", Some("test_wm2"), None)` on the campaign,
    as `the_cursors_keys_undo_each_other_and_reach_every_place` does, and
    the army `at` "ford": Find > Story battles gives "bridge";
  - locked: turn "farm" into `StoryBattle("test_wm2")`, as
    `find_picks_the_nearest_and_cycles_both_ways` turns it into a town. From
    "home", Find gives "ford" (open), not "farm" (nearer, locked);
  - Next unit with Find closed reaches the won "ford";
  - won, the other kinds: with "ford" and then "pass" cleared (`None` as the
    chapter for "pass"), Side quests has none left: same cursor, and the
    file's `sounds` helper has no Denied cue. With the `test_skirmishes` flag
    set and "guard" cleared, Fixed skirmishes holds only "training";
  - the random skirmish on a won place is still under Random skirmishes only
    (the existing test named in Context passes unchanged).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
