---
id: "0082"
title: "Decide: Chapter 2's houses within reach"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0082 — Decide: Chapter 2's houses within reach

## Context

Nick played the Act 1 build (Chapters 1–4) on 2026-11-08:

> "ch2 houses are hard to get to for all 5. We should have more houses.
> Or introduce an early, weak flying unit"

He said this **before 0864** (2026-11-17), which moved one raider back and
removed two, so that no house burns on the first turn. The race he played
was harder than today's; whether today's is still a problem is question 1.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)): the race table is today's, with a
deep river; new are how the bots save all five, the bare ground and the
boss who can't answer (questions 3 to 5).

**The rule** (Nick's, `assets-private/story/design/turn-structure.md`,
*Save the village*): villages appear only when the story is about them, as
"a real race not an optional one". A house is saved by a unit's `Evacuate`
on its tile, or by still standing when the battle is won (asked which, he
said "Both"); a raider that ends its turn on or next to it burns it.
Kell's Ford asks for **at least 3 of 5** and the defeat of its boss
(`hound_lieutenant`; `assets-private/content/battles/ch02.ron`, `village`,
`objective`); the 4th house saved gives the Fordwarden's Spear, the 5th an
Elixir. The design's own example ends with four standing. So "all 5 is
hard" is partly by design; how hard is Nick's call. Treat his answer as a
nudge.

**The map** (`assets-private/content/maps/ch02.map`, 24×16). The party
starts at the south end by the road (x 7–10, y 13–15). The river is rows
7–8, crossed by the ford road at x 9 and the bridge at x 19. The boss
stands on plain road at (9, 5), a guard at (8, 6) and at (10, 6), an
archer at (11, 5): while they stand, the ford is shut. 0099 decided that
the river is deep except at the ford and the bridge, so nobody wades it
(0336 builds that; today a foot unit still can, at a whole turn a tile).
Mov: lead, Aske, Maud, Rue 5, Hollis 4, Tamsin 7.

**The race.** The three raiders start at (1, 15), (22, 10) and (23, 4).
Since 0864 no house burns on the Hounds' first turn (Nick). Turns to
**stand on** each house, with a deep river:

| House | Burns at the earliest on the Hounds' turn | Turns to reach it |
|---|---|---|
| (4, 11) west | 2 | Aske, Tamsin 1; lead, Maud, Rue 2; Hollis 3 |
| (11, 10) by the ford | 3 | lead, Tamsin 1; the others 2 |
| (17, 13) south-east | 2 | everyone 2 |
| (12, 6) big house, north bank | 3 | ford open: lead, Tamsin 2, others 3. Ford shut, by the bridge: Tamsin 4, lead, Rue 5, others 6 |
| (3, 2) north-west | after (12, 6) | ford open: Tamsin 3, lead, Aske, Maud, Rue 4, Hollis 5. By the bridge: Tamsin 6, others 8, Hollis 10 |

(Shortest walks with nobody else in the way; the Hounds move, so the
session checks them on the real map.) The deep river
makes the north bank farther while the ford is shut: from the start tile nearest by movement, the big
house costs a foot unit 18 movement on today's shallow river and 24 on the
deep one, the north-west house 23 and 37. The west raider can walk on to the
house by the ford, which no raider starts near. The three south houses are
the "save 3" the battle is built around. The big house is saved only by
opening the ford early, by killing its raider, or by felling the boss
first.

**How the bots save all five** (24 recorded wins,
`crates/bots/wins/ch02.ron`):

| Houses saved | Wins | Won on turn |
|---|---|---|
| 5 | 4 | 2, 3, 3, 3 |
| 4 | 16 | 3 to 7 |
| 3 | 4 | 7, 8, 9, 9 |

All five are saved only when the boss falls by turn 3, because every house
still standing then counts. That is cheap: in 20 of 24 wins he takes a
single attack. The two north houses are never evacuated; the west and ford
houses always are, on turn 1, and the south-east one in 21 of 24. Not every
fast win gets five: one win on turn 3 saved four. These are bot lines
picked by a search: they show what pays, not how people play, and are no
proof that all five is easy. To tell Nick how many houses the persona bots
save per try, count them with a throwaway script: they tally houses
(`crates/bots/src/persona.rs`), but the playtest report doesn't print it. More
or nearer houses don't make a race while one spell on turn 3 pays in full.

**The ground is bare.** The south-bank fighting ground (x 6–19, y 9–15)
has no forest, mountain or fort; 235 of the map's 384 tiles are plain
grass. The picture shows single huts on empty green. Only `ch01.map` uses
`props` (things drawn on a tile with no rule).

**The boss can't answer from two tiles.** He never moves, and his axe
reaches only the next tile. In 11 of 24 wins every attack on him came from
two tiles away. 1442 gives him Wind arts, which 1444 brings in.

**Fliers.** Nick decided fliers are late-game (0017, `docs/design/
progression.md` ~:766): "No flying class below tier 3. Nobody starts as
a flier". The only flying class is the tier-3 Flier (`classes.ron`
~:345). Bows are ×3 against Flying (`items.ron`, `kinds`); Chapter 2 has two
Hound archers (Lv 5, Iron Bow: Str 6 + 18 = 24 power against a flier).
An early flier changes 0017's rule, so say so plainly.

Nick paused AI story writing on 2026-11-08 until a human writer is hired
(ticket 0766). Any option that needs new dialogue or a new named
character says so: its words wait for the writer.

## Nick input

**Decision** (`ask-nick`), in one sitting and two messages: questions 1
and 2, then 3 to 5. 0094 (how the village shows its raiders and its
houses) is asked in the same sitting with the same pictures, so that he
sees Kell's Ford once. Make `frame-png` pictures of each map option in the
picture look (private; the game's pictures are never committed here),
with the raiders and each house's turn count marked. Check every game
claim before showing it.

**1. First, is it still a problem since 0864, and how hard should "all 5"
be?** Show today's race on the deep river.

- **Still too hard: a good plan should reach all five.**
- **Still too hard: it should be easy.**
- **A stretch is right, but by another way than today's** (question 2 or 3
  changes how).
- **It is fine now, change nothing.** Then question 2 is skipped, and unless
  questions 3 to 5 change something, 0867 is left with only the deep river
  (0099): say so there.
- **Or describe your own.**

**2. Which change?** Every option is shown and counted on the deep river.

- **A. More houses, the same "save 3" (Nick's own idea).** For example
  7 houses, the two new ones on the south bank within two turns. The
  minimum is easier to pass; saving all is still a race. Ask what the
  6th and 7th give, if anything (today the 4th gives the Fordwarden's
  Spear and the 5th an Elixir). Like the GBA Fire Emblems' village maps, where brigands head
  for villages and a destroyed village's gift is lost.
- **B. Bring the north-bank houses into reach**: move the big house to
  the ford's south end or the north-west house to the south bank, so the
  route doesn't run past the boss.
- **C. Fewer houses**: 4, still "save 3" (drop the north-west house).
- **D. A second crossing** at about x 14, a bridge or a road over the water
  like the ford (horses and armor can't enter shallow water). With the ford
  still shut, the big house is then 3 turns for Tamsin, the lead and Rue,
  just in time, and 4 for the others; at x 13, 2 for Tamsin and 3 for
  everyone else. The north-west house stays far (Tamsin 5, foot units 6,
  Hollis 7). Downside: a second way round the boss's guard. The
  battle's first scene already gives Tamsin the houses to save.
- **E. Slower raiders**: the north-east raider waits a turn before
  walking (one notch), so the big house burns on turn 4. With the ford shut
  that is just in time for Tamsin by the bridge (4 turns, if the archer on
  the bridge road doesn't stop her) and still too late for anyone on foot (5
  or 6). With the ford opened early, foot units can make it too.
- **F. An early, weak flying recruit (Nick's other idea)**, like
  Vanessa, the pegasus knight who joins in Chapter 2 of Fire Emblem: The
  Sacred Stones. It needs: Nick to change 0017's rule (a tier-1 flying
  class), a new named character (a **story decision**; her scenes wait
  for the writer, 0766), and a look at the archers (two of them stand by the
  ford and the bridge road, the ways she would fly; one Chapter 2 arrow
  at ×3 does about 20 to a weak flier).
- **G. Combinations, or describe your own** (for example A with D).

0083 decided (2026-11-17) that a rider on foot moves as a foot unit (Mov 5
for Tamsin). With a deep river that doesn't get her across either: it
matters only until 0336 is in.

**3. What should a fast boss kill do to the houses?**

- **A. Keep it.** Every standing house counts, and a daring rush is paid in
  full. Downside: the best reward goes to the plan that ends the race.
  Cost: none.
- **B. Keep the rule, and make him harder to finish early:** he stands a
  little farther back up the village road, about a turn more, past the
  north houses; or he stands longer once you reach him (1697's question 1:
  if it is answered, use that). Downside: a longer battle. Cost: data only.
- **C. He comes later,** with his guards, on a set turn, so the first turns
  are only about the houses. Fire Emblem maps often bring enemies in on a
  set turn. Downside: his place in the scene of the first enemy turn must
  still work. Cost: data and triggers.
- **D. The 4th and 5th rewards need an `Evacuate`;** standing houses still
  count towards the 3. In the GBA Fire Emblems a village you never visit
  gives nothing. Downside: it **changes his recorded answer** ("Both") and
  makes all five harder, the opposite of his complaint. Cost: about 100 to
  200 lines and the Bonus line's text.
- **Or describe your own.**

**Recommendation:** B: it changes no rule he chose.

**4. Something to fight over and look at?**

- **A. A few forest tiles** by the way to the ford and by the south-east
  house, so archers and the mage have a place to stand. The GBA Fire
  Emblem maps scatter woods along the approach. Downside: too many slow
  the race, so keep it to four to six. Cost: data only.
- **B. Village things with no rule:** wells, fences, carts as `props`.
  Cost: data and a few cut-outs, if the packs already bought have fitting
  ones (check first).
- **C. Barricades** on the bridge road or by a north house, which raiders
  must break first. Only once 0337 exists: 0867 then waits for it.
- **D. Leave it open,** or describe your own. Mixing is fine.

**Recommendation:** A with B now, C later.

**5. Does this boss answer a shot from two tiles away?** (Chapter 1's boss
stays as he is.)

- **A. A weaker throwing axe** in his second slot, reach 1 to 2, like Fire
  Emblem's Hand Axe. Downside: a new item, and the archer and the mage lose
  their free hits. Cost: an item row, an icon, a balance run.
- **B. His Wind art** from 1444 is the answer. Downside: only if that art
  reaches two tiles and he may use it to strike back; check first.
- **C. Keep it:** the lesson is that range beats axes.
- **Or describe your own.**

**Recommendation:** A. If 1697 was asked first, take its question 4's
answer for him and don't ask again; if not, write this answer into 1697.

## Scope

**In:** the turn table checked on the real map, the pictures, the
questions, Nick's answers and words in
`assets-private/story/design/turn-structure.md` (*Save the village*) and
the Chapter 2 beat sheet's battle section
(`assets-private/story/chapters/ch02.md`, *3. The battle*) if the map's
story changes, through the `content-change` skill; the
`docs/design/README.md` row; 0867's text updated with **all** of what to
build, so that the chapter is recorded again once.

**Out (do not do):**
- Building it (the map, the battle file, the bots): ticket **0867**.
- Chapter 1's boss, a new crop terrain, a second health bar.
- How long bosses stand in general, and what they do at half HP (1697).
- New dialogue or a new named character: waits for the writer (0766).
- The dismount rule (0083, decided: above).
- The house tile's look (picked in 0471, imported by 0460).

## Implementation steps

1. Read `assets-private/story/design/turn-structure.md` (*Save the village*), `progression.md`
   (*Fliers are late-game*), `terrain.md`, `ch02.map`, `ch02.ron`, the
   beat sheet `ch02.md`.
2. Check the table: walk each unit to each house on the real map
   (pathfinding with the Hounds' first moves, or the bots' turn log), with
   the river deep except at the ford and the bridge. Count the houses table
   again if `crates/bots/wins/ch02.ron` has been recorded since.
3. Make the pictures: throwaway copies of `ch02.map`/`ch02.ron` per
   option (never committed), `cargo shuyi frame-png` in the picture look.
   For the deep river, name today's `sea` terrain (0336 renames it
   `deep_water`) for `~` in the copy's legend.
4. Ask Nick; iterate; record his words and the rule set.
5. Update 0867's text.

## Acceptance criteria

- [ ] Nick's answers to all five questions are recorded (`turn-structure.md`, and
      `ch02.md` if the map's story changes); `docs/design/README.md` row.
- [ ] 0867's text says exactly what to build, for all five.
- [ ] 1697 has the boss's answer, or its own answer was used.
- [ ] The GDD's part 3 (*Save the village*) is updated if a rule changed
      (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] No throwaway map or battle file is committed.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (a decision); `cargo xtask ticket-lint`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
