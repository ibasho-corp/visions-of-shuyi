---
id: "0084"
title: "Decide: Chapter 3's throne and the enemies around it"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0084 — Decide: Chapter 3's throne and the enemies around it

## Context

Nick played the Act 1 build (Chapters 1–4) on 2026-11-08:

> "ch3 seize throne is too similar to just asking the player to kill
> everybody due to the placement of the throne"

> "Too many AI placements and behaviors don't make much sense like the
> random far away archer in ch3 and a lot like to stand still even when
> it doesn't make sense. I can give a pass for when they want to stand in
> advantageous terrain but overall they should advance toward the player
> more often"

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)): this section says how the map plays
since 0528 (2026-12-03), which woke the guards on open ground, and gives
the pace of the recorded wins. Nick's words are from 2026-11-08, before
that change, so step 1 looks at the battle again before he is asked.

**The map** (`assets-private/content/maps/ch03.map`, 28×16, Greywater
Abbey). The party starts on the west shore (x 1–3, y 6–8). A causeway two
tiles wide (y 7–8) crosses the lake, with a landing halfway (x 9–10), to
the gate at (15, 7)–(15, 8) between two towers, (15, 6) and (15, 9).
Inside is the courtyard; along its north wall the scriptorium (x 16–21,
y 2–4), reached by a one-tile stair at (18, 5). The boss's seat, the Seize
point, is at its west end, (16, 3). The reliquary beside it (x 23–26) has
three chests and a door at (24, 5). Shallows under the south tower lead a
wader to a breach at (15, 11). The lake is deep: only fliers cross it.
`assets-private/content/battles/ch03.ron`: `Seize(pos: (16, 3), by_lord:
true)`, and no turn limit.

**What the 14 enemies do today:**

| Who | Order | What happens |
|---|---|---|
| The two on the landing, the four in the courtyard, the archer in the reliquary | `Guard` on open ground | They **wake** once someone is within two of their moves, then come |
| The two in the gate | `Guard` on a gate | They hold |
| The two tower archers | `Stationary` | They never move |
| The swordsman and guard by the seat | `Hold` | They stay by the boss |
| The boss | `Stationary`, on the seat | He has to fall before the lead can sit |

So the courtyard's far archer at (22, 12), Nick's "random far away
archer", does come out now, once someone is just inside the gate: he is
attacked in 23 of 24 recorded wins. The reliquary archer also leaves the chests he was guarding (attacked in 20 of
24), once someone is at the foot of the stair.

**The courtyard doesn't wait for the gate.** Counted on the map's move costs,
with nobody in the way: the landing pair wakes on turn 1; the courtyard's
guard and rider wake for someone at about (9, 7), on the landing, and its
raider at about (11, 7). So three of its four come out while the party is
still on the causeway. The Hounds' real turns come from step 1.

**Why it still plays as "kill everybody".** The seat is the farthest point
from the start (5 turns with nobody in the way), behind every group. The
24 recorded wins (`crates/bots/wins/ch03.ron`, recorded after 0528; bot
lines picked by a search, so people will differ):

| Pace | Today |
|---|---|
| Turns | median 8, from 6 to 30 |
| Enemies attacked | median 10 of 14 |
| Unit actions that are a plain Wait | 48% |
| Player turns with no attack or attack spell | 17% |
| Wins with a turn of walking after the last blow | 6 of 24 (only the lead can take the seat) |
| The lead reaches the gate | turn 4 (median) |

(The audit's first count had 21% and 10 wins; it depends on which spells
count as attacks. Count before and after in the same way.)

**The way round is slow.** From the causeway before the gate (14, 8), Mov
5, nobody in the way: through the gate, the stair is reached on turn 2. By
the shallows, the breach is reached on turn 4 and the stair on turn 5:
three tiles of water cost a whole move each, beside the south tower's
archer. (Once he is down, a wader can go in over his tile instead: the
stair on turn 3.) No recorded win uses it. Chapter 3's planned element is Ice
(`magic.md`), which freezes deep water into ground for good, so 1444 may
open a flank with no change to the map. 1474 plans a barricade on the
breach, which makes this way slower still.

**Story limits.** The beat sheet (`assets-private/story/chapters/ch03.md`)
stages the boss's scenes at his desk, by the seat. Moving him or his seat is
a staging change to check against that; new or changed dialogue waits for
the writer (Nick paused AI story writing on 2026-11-08 until one is
hired, ticket 0766).

**Not this ticket:** how the AI decides to advance in general was 0528's
(Nick's "overall they should advance toward the player more often"), and
what wakes guards is 1694's.
This ticket decides Chapter 3's own map: where the seat is, who stands
where, and which units here hold or come.

## Nick input

**Decision** (`ask-nick`), with `frame-png` pictures of Greywater for each
option in the picture look (private; the game's pictures are never
committed here), each enemy's order marked, and the seat's distance in
turns. Show the pace table, and say of each option which figure it should
move. Check every game claim before showing it; claim only
what the game really does.

**1. The seat and the route.**

- **A. A seat reachable without clearing the map.** Move the Seize point
  nearer the gate (for example the scriptorium over the gate, as the beat
  sheet first describes it, with its stair inside the gate passage), so
  a fast push can take it while the courtyard is still held. *Should
  move:* fewer enemies attacked, and no walk at the end.
- **B. A second way up.** Open the scriptorium to the reliquary (a door
  in the wall at x 22) or a back stair by the breach, so there are two
  routes and the player picks one. Fire Emblem's castle maps often have a
  guarded front gate and a weaker wall to break. The breach costs three
  turns more than the gate today, so make it pay:
  - *a sandbar:* some of the shallows become plain ground, so the breach is
    about 2 turns from the causeway, with a back stair to the long room.
    Risky and fast, against the gate, safe and slow;
  - *keep the wade, and let it pay:* it comes out behind the gate pair,
    with no archer covering it;
  - *let Ice open it:* change nothing here, and judge it once 1444 has
    brought Ice in.

  Tell 1474 what this means for its barricade on the breach. *Should move:*
  fewer Waits in the queue on the causeway.
- **C. The prior off the seat.** He stands at the hearth or by the stair
  and comes at the party; the seat is empty, so killing him isn't the
  only way. Downside: the beat sheet stages his scenes at the desk; check with
  Nick, and changed scenes wait for the writer. *Should move:* fewer
  enemies attacked.
- **D. Pressure, so a slow sweep costs something.** Reinforcements (more
  Hounds over the causeway behind the party from a set turn, as many Fire
  Emblem chapters send on set turns; the game's rule is `turn-structure.md`,
  *Reinforcements*), or a turn limit (`Seize within N turns`, also
  already a rule there). Into the Breach puts every mission on a turn
  count, for the feel. *Should move:* fewer turns with no attack, fewer
  Waits.
- **E. Combinations, or describe your own.**

**2. Who comes, and who holds** (this map's units only):

- Most of the courtyard already comes at you once you reach the landing:
  is that right, too much, or too little? (Too much: some hold until the gate
  falls, or stay inside. Too little: they come from turn 1.)
- The corner archer at (22, 12) joins once you are inside the gate. Should
  his starting tile move to a place that matters, or stay?
- The three chests are free once the map is clear, and nobody guards them
  after the reliquary archer walks out. Keep him leaving, or make him hold
  (`Hold`)? Or a strong guard who never leaves the room (data only)? (An enemy
  who comes to steal them is a later idea, only if he asks for thieves.)
- The tower archers (forts beside the gate): stay put (Nick's pass for
  "advantageous terrain")?

## Scope

**In:** the pictures, the question, Nick's answer and words in the
Chapter 3 beat sheet's battle section (`ch03.md`, *3. The battle*, through
the `content-change` skill) and, if a rule changes (a Seize rule,
reinforcements), `turn-structure.md`; the `docs/design/README.md` row; the
answer copied into 0868, with what to build, and with these two lines for
its scope and criteria:

- the pace table's figures before and after, on lines recorded again, with
  the change he was promised (for example clearly fewer than 10 enemies
  attacked);
- a look at the 30-turn recording (line 23 of
  `crates/bots/wins/ch03.ron`: its last attack on an enemy is on turn 8). It is one of the 24 armies every later chapter is judged
  with; if the recorder only wandered, record it again.

**Out (do not do):**
- Building it (map, battle file, bots): ticket **0868**.
- The general rule for advancing (0528, done; this ticket may still give
  any unit here another order) and what wakes guards (1694).
  If 1694 is answered first, show its rule here; if not, this ticket's choices per unit stand and 1694 must not undo them.
- How long the boss stands, and what he does at half HP (1697).
- The throne's picture (0460) and the seize objective's name (0331):
  both done.
- New or changed dialogue: waits for the writer (0766).

## Implementation steps

1. Look at the battle as it is now: play a few turns headlessly (`cargo
   shuyi run`), or replay the recorded win
   (`crates/ui/tests/it/fixtures/ch03_winning.ron`) in a throwaway test that
   prints the events, and write down which enemy moves on which turn.
   Correct the Context and question 2 if they differ, and say whether it still feels like a rout.
2. Read `ch03.md` (beat sheet), `ch03.map`, `ch03.ron`, `turn-structure.md`
   (*Reinforcements*, *Turn limits and objectives*), `terrain.md`
   (gate, throne and Seize), `ai.rs` (module doc, `AiBehavior`).
3. Make the pictures: throwaway copies of `ch03.map`/`ch03.ron` per
   option (never committed), `cargo shuyi frame-png` in the picture look;
   optionally a bots run per option to show turns and win rates.
4. Ask Nick; iterate; record his words and the result.
5. Update 0868's text, and 1474's breach row if B was picked.

## Acceptance criteria

- [ ] The Completion notes say which enemy moves on which turn today, checked
      before Nick was asked.
- [ ] Nick's answer and words are recorded (`ch03.md`, and
      `turn-structure.md` if a rule changes); `docs/design/README.md` row.
- [ ] 0868's text says exactly what to build, and asks for the pace figures
      before and after and the look at the 30-turn recording.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the answer changes no game system.
- [ ] No throwaway map or battle file is committed.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (a decision); `cargo xtask ticket-lint`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
