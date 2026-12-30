---
id: "1474"
title: "Act 1's battles get barricades, doors and ledges"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0337", "0338"]
blocks: ["1064"] # Nick (0097): Act 1's battles use them, so the Act 1 playtest plays them
nick_input: decision
completed:
---

# 1474 — Act 1's battles get barricades, doors and ledges

## Context

0097 (2026-12-05, `docs/design/terrain.md`, *Barricades, doors and
ledges*) decided the rules, and Nick took every spot offered on Act 1's
maps: "all are fine to add and we can continue to add more to act 1 and
beyond". Each door's kind (through, one-way or locked) is whichever suits
the spot (Nick: "wherever is flavorful"). 0337 builds barricades, 0338
doors and ledges. The spots, from each map's own notes
(`assets-private/content/maps/ch0N.map`):

| Battle | Spot | Gets |
| ------ | ---- | ---- |
| Chapter 3, Greywater Abbey | The breach in the west wall at (15, 11) | A barricade |
| Chapter 3, Greywater Abbey | The reliquary door at (24, 5) | A door |
| Chapter 4, Veyne Hall | The gate (13, 12) Dace shut behind him | A barricade or a door |
| Chapter 4, Veyne Hall | The laundry door (21, 10) that "only looks locked" | A door |
| Chapter 5, The Envoy's House | The barred back door | A barricade |
| Chapter 5, The Envoy's House | The flat roofs above the quay | Ledges down to the quay |

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
two of these spots change which way the party goes, two name no tile, and
the bands are another ticket's.

- **Chapter 4's side door is a detour today.** From the lead's start to a
  tile beside the boss costs 18 move points through the gate and 36 by the
  laundry door: about 4 turns against 8 at Mov 5. The side way also meets
  two sentries in the meadow and one enemy in the kitchen, three riders
  arrive behind the party on turn 7, and nothing on the map pays for going.
  In the recorded win nobody goes through, so the scene that waits in the
  side passage never plays. A gate that opens at once leaves it that way.
- **Chapter 3's breach is already the slow way in**: the shallows before it
  cost 5 a tile. A barricade there makes it slower still, and 0084 is asking
  Nick about that map's seat and its routes.
- **Chapter 4's other door.** (13, 5), the hall's front door, stays 0491's
  plain `doorway` (a look with the floor's rules) unless Nick picks a door
  kind for it too: show it in the same question. At (21, 10) this ticket
  replaces 0491's doorway with the kind he picks, and moves the content
  test for that tile; if this ticket is done first, 0491 leaves (21, 10)
  alone.
- **Chapter 5's two spots name no tile yet.** The house has no back door on
  the map today: every edge is wall but the street door (13, 8) and the
  roof hatch (14, 2), and the battle's note counts those two ways in. The
  roofs (y 0–7) meet the quay (from y 9) through a row of wall at y 8,
  open only at the two stairs, (1, 8) and (26, 8), and the street door. So
  a barricade would add a third way in, and each ledge replaces a wall tile
  the enemies coming over the roofs can then drop from.

## Nick input

**Decision**, before placing (`ask-nick`, with `frame-png` pictures of
each spot, and of each option for Chapter 5):

1. **The doors:** each door's kind, and whether (13, 5) gets one too. The
   Chapter 4 gate (barricade or door) is asked in the second message.
2. **Chapter 5's back door:** which wall tile of the ground-floor room (y
   6–7) becomes a barricade, or leave it as scenery (the impassable
   `door`), which keeps the battle at two ways in. Say that enemies break
   barricades too, so this is a third way in for them. Recommended: scenery,
   as the bots already find this battle too hard.
3. **Chapter 5's ledges:** how many and where along y 8, for example one
   near each stair, or one above each stack of casks at (5, 10) and
   (22, 10). Say that enemies use them too, and that nobody but a flier
   climbs back.

Only if a spot gets a locked door, ask next, on its own, who opens one in Act 1 (a
thief class, a door key item, or a unit Nick names), as Act 1 has no
door keys today. A locked door the party needs to win must have an
opener in the party. Nothing to check after merge: verified by tests,
`frame-png` pictures and the bots; what's left to judge in play goes on
1064's checklist.

Send it as two messages, at most three questions each: the doors and
Chapter 5 (1 to 3 above), then Chapter 4's gate with the two questions below.

**With the gate question**, show both routes on a picture of Veyne Hall with
their turns (4 and 8), and ask:

- **Should the front cost several turns?** A barricade that takes the party
  two or three turns to break (the usual 20 HP goes in one turn, so this map
  gives it more: try the number with the bots and say it), or a gate
  nobody can open from outside, under the two archers behind it, makes the side door the quick and quiet way for
  part of the army. Downside: a player who misses the side door has a slow
  start. A door that opens in one action keeps the gate the best way in.
- **Should the side way also pay?** One or two chests in the stable, the
  kitchen or the passage, as Fire Emblem's castle maps keep treasure off the
  main path. Downside: more gold and items in the act's economy.
- Or describe your own.

*Recommendation:* a front that costs turns, plus one chest.

**Chapter 3's breach waits for 0084's answer.** If 0084 is still open when
this ticket starts, place the other spots and move the breach to 0084's
build ticket.

## Scope

**In:** the spots Nick confirms, in the maps and battles (a private content
change, `content-change` skill), with `ch05.map`'s header comment, which
says the house has no other way in, corrected in the same change if that
is no longer so; a table in `terrain.md` with every spot's coordinates and
kind; GDD Part 3 (*Barricades, doors and ledges*) where its table would now
be wrong; each chapter measured with the bots before and after; the bots'
winning playthroughs re-recorded where the maps change them; Chapter 4's
chests if Nick wants them.

**If Chapter 5's back door becomes breakable**, the battle's note about its
two ways in is false. Agents don't write script lines: list the note for the
writer (0766), and don't place that barricade until the note is changed.

**Out (do not do):** bringing Chapters 3 to 5 back inside their bands: that is
0876's, which waits for this ticket and for 1444 (enemy casters, healers and
kegs). 1444 and this one come in either order; whichever is second measures
these battles again. Put what moved in the PR and in 0876. Also out: a lever,
or moving Chapter 4's side door; Chapter 3's seat and enemies (0084); the
rules (0337, 0338); new spots beyond the table (a later ticket, or the
chapter's own); dialogue (paused, AGENTS.md rule 3); door keys as items unless
Nick's answer asks for them (then a ticket).

## Implementation steps

1. Ask Nick the decision above; record it in `docs/design/terrain.md`, with
   each spot's coordinates.
2. Place the tiles in `ch03.map`, `ch04.map`, `ch05.map` (private).
3. Run the bots on each chapter before and after (`cargo shuyi playtest`),
   seeds 1–100. Each changed battle can still be won, and no persona is
   blocked by CI's rule; the numbers go in the PR. Report `ch05` on its own:
   it starts out of its bands (42 / 40 / 33 for Casual / Normal / Hardcore,
   2026-12-19). If a spot blocks a persona, move or drop the spot and tell
   Nick; don't tune the battle here.
4. `frame-png` pictures of each spot, cropped (ADR-0118).

## Acceptance criteria

- [ ] Each spot Nick confirmed holds its tile (a content test on the loaded
      maps), and `docs/design/terrain.md`'s table gives every spot's
      coordinates and each door's kind.
- [ ] No map comment or battle note says something the map no longer does.
- [ ] Each changed battle can still be won and no persona is blocked by CI's
      rule; the bands before and after are in the PR, `ch05`'s on its own.
- [ ] Chapter 3's breach follows 0084's answer, or is named in 0084's build
      ticket.
- [ ] Chapter 4 can be won with part of the army going in by the side door: a
      recorded playthrough does it, and its turn count and the gate's are in
      the PR. If Nick picks a front that costs turns, the two are about equal.
- [ ] GDD Part 3 matches, updated if its text would now be wrong (AGENTS.md
      rule 11), and the private pull request is linked with its pin file.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Content tests (maps load and validate); the bots' playthroughs, with one
  through Chapter 4's side door.

## Lesser targets

Playdate: the same maps, with 0337's and 0338's one-bit tiles. GBA: no
target.

## Completion notes
