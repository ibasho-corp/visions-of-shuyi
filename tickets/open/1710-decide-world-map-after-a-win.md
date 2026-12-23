---
id: "1710"
title: "Decide: the world map shows what changed, says what a skirmish holds, walks the army, and lets you turn back"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1710 — Decide: the world map shows what changed, says what a skirmish holds, walks the army, and lets you turn back

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code. The world map (1007, 1008) works, but four things on it happen
without a word or can't be undone. Its rules are in
[`world-structure.md`](../../docs/design/world-structure.md) (*The world map
screen*) and its look in
[`look-and-feel.md`](../../docs/design/look-and-feel.md) (*The world map*).

- **A win opens things silently.** `Campaign::clear_node`
  (`crates/core/src/worldmap.rs`) returns each new place (`Opened`) and
  each new group (`SkirmishSpawned`), and the one caller in the game,
  `world_won` in `crates/ui/src/flow.rs`, drops the answer. The map comes
  back with new roads, side quests and groups already there. A town whose
  stock grew (`ShopGrowth`) looks the same as before, and the map menu's
  `Camp` row doesn't show the `NEW` that Camp has inside.
- **A random skirmish says almost nothing.** The panel gives its kind and
  level (`WorldMapScreen::panel`, `crates/ui/src/screens/world_map.rs`).
  Its size, foes and reward are already rolled and saved but not shown.
  Half of Act 1's groups pay nothing beyond EXP, and arriving starts the
  fight.
- **The army jumps.** Each road, short or long, is one jump after 0.2 s
  (`walk_on`, `STEP_S`). The picture look always draws the walking sheet's
  first frame, which is in mid-stride and faces down (`paint_army` in
  `world_map/picture.rs`), though the sheets hold drawn walking frames in
  four directions.
- **There is no way back.** Nick's rule is "battles forced": arriving at an
  unwon battle starts it. Then Preparations can't be left (`can_leave` is
  true only in the debug Quick Battle). That part is Claude's starting rule,
  made when there was "nowhere to go back to until the world map"
  (`weapons-and-items.md`). Game Over offers Rewind, Retry
  Battle and Title. A player who arrives too weak can only retry or load an
  older save, with the towns and side fights one road behind them.

## Nick input

**Decision** (the `ask-nick` skill), two messages with picture-look
mockups. None of it blocks the Act 1 playtest.

### First message: what the map tells you

**1. A battle is won and the map comes back. How do you learn what is new?**
Example: a win opens two places and brings one group.
- **A. `NEW` marks** on them until the cursor has been there. Quiet, and
  never in the way, but a mark at the map's far end is easy to miss.
- **B. One line in the panel** saying what appeared. Clear, but you still
  have to find it.
- **C. A short reveal:** the road draws itself to each new place, about a
  second in all, and Confirm skips it. Fire Emblem: The Sacred Stones and
  Super Mario World open their maps like this. The most rewarding, and the
  only one that makes you wait.

Cost: A and B small, C medium. They combine.

**2. Do lasting changes get a mark too?** `NEW` beside `Camp` in the menu
while something there is unwatched, and a mark on a town whose stock grew
since your last visit.
- **A. Both. B. Camp only. C. Neither.**

Cost: small. The price is more marks on the map.

**3. What does the panel say about a random skirmish before you go?**
- **A. Its level only** (now). Every fight is a surprise, but there is no
  reason to pick one over another.
- **B. Level, number of foes and reward.** Into the Breach shows each
  mission's reward before you choose. You will skip the ones that pay
  nothing.
- **C. B and the kinds of foe,** so you can plan who and what to bring.

Cost: small.

**Recommendation:** 1C with the panel's line, 2A, 3C.

### Second message: moving, and turning back (short animated renders for 4)

**4. How does the army travel?**
- **A. It jumps as now,** but stands properly in between. Cost: tiny.
- **B. The lead walks the dotted road,** turning where it turns, with the
  drawn frames; a trip never takes more than about 1.2 seconds (tunable)
  and Confirm still ends it. The Sacred Stones moves its lord along the
  roads. Cost: small (about 100 lines).
- **C. B with two or three companions behind.** Livelier, more crowded on
  short roads. Cost: a little more.

**5. You arrive at a battle and see you aren't ready. Can Preparations lead
back to the map?** This softens his own "battles forced", so say so first.
- **A. No: battles stay forced.** Arriving means something. Final Fantasy
  Tactics is remembered for players who saved between two linked fights and
  could not go back to train.
- **B. Yes, after a question:** the army goes back to the place it came
  from and the battle stays unwon. Arriving becomes less final, and a
  player can look at a battle and leave. Cost: small to medium.

**6. And after a defeat?**
- **A. As now:** Rewind, Retry Battle or Title.
- **B. Also "Back to the map":** the army is as it was before the battle and
  nothing from the lost try is kept. No run gets stuck. Cost: small, if 5B
  is built.
- **C. B, but the EXP from the lost try is kept,** as in Triangle Strategy.
  Losing still helps, but losing on purpose becomes training and the levels
  the battles are balanced for drift. Cost: medium.

**Recommendation:** 4B, 5B and 6B. If he picks 5B or 6B, ask next whether an
act's final battle allows it too.

**Or describe your own**, for each.

## Scope

**In:**
- The two messages, and Nick's answers, his words verbatim: the rules in
  `world-structure.md` (*The world map screen*: "Battles are forced", the
  0.2 s walk, what a win announces, the panel), the look in
  `look-and-feel.md` (*The world map*, which now says "its first frame,
  facing down"); Game Over's choices in `death-and-difficulty.md`; whether
  Preparations can be left in `weapons-and-items.md`. The table in
  `docs/design/README.md` names the ticket.
- GDD part 6 (*Moving the army*, *Random skirmishes*), part 7 (*The world
  map*, *Game Over screen*) and part 8 (*The world map, towns and shops*,
  *Preparations*).
- The build tickets, about three: what changed and the panel; the walk; the
  way back.

**Out (do not do):**
- Building any of it.
- Icons for the places (1082; either order: the marks used today are
  enough), what covers the title plates (1686), and how much of the view a
  map fills (1523).
- What a closed window does to a battle, and saving by itself (0092).
- How many random groups come, their goals and who deploys (1708). If it is
  done and gave them other goals, question 3's panel names the goal too.
- Vision cards on the panel (0047); leaving a delve (decided, `delves.md`).

## Implementation steps

1. Read the two documents' world-map sections, `flow.rs` (`arrived`,
   `world_won`, `restart`) and `world_map.rs`.
2. Make the mockups from real renders of the world map (`cargo shuyi
   frame-png`; `--sheet` for motion). It has no option that opens the world
   map: steer to `Test world map` in the title's debug tools
   (`crates/ui/src/debug.rs`), which shows a test map; for Act 1's own, point
   that tool at it in a throwaway edit, as 1070 did, and revert it. First look at how much room the panel
   has under the longest place name, so that question 3 offers only what
   fits. Pictures of Act 1's map go in `assets-private/pictures/`, never here.
3. Ask, record, update the documents.
4. Write the build tickets. Tell them:
   - `world_won` keeps `clear_node`'s events and hands them to
     `WorldMapScreen`, which plays them as a queue in its view, painted by
     all three skins (ADR-0054). After a story win the next chapter's card
     and opening scenes come first, so the events wait for the map. 1279's
     hunt marks can use the same queue: add a line there if it is open;
   - places and stock already seen are kept in `WorldState` with a serde
     default, left out of the save while empty;
   - the walk is the skin's: core already has the army at its goal
     (`WorldCommand::TravelTo`), and `def.roads` has the turns;
   - going back restores the campaign as it was before arriving, opening
     scenes' effects included (a scene can add or remove a unit:
     `play` in `flow.rs`), and puts the army on the place before the battle
     on its route, which nothing saves today. The scenes play again on the
     next arrival. The question before leaving reuses Preparations'
     `can_leave`.

## Acceptance criteria

- [ ] All six answers, with Nick's words, are in the design files named
      above, and "Battles are forced" says what is now true.
- [ ] Each answer that changes the game has an open build ticket.
- [ ] `cargo xtask ticket-lint` passes.
- [ ] GDD parts 6, 7 and 8 are updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
