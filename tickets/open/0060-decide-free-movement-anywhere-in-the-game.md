---
id: "0060"
title: "Decide: does the army ever walk around freely (towns, the world, dungeons)?"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1064"]
nick_input: decision
completed:
---

# 0060 — Decide: does the army ever walk around freely?

## Context

Nick, 2026-10-14, asking for the engine split (ticket 1101,
`docs/engine/feasibility.md`): the engine should support a top-down
**free-movement** mode as well as the grid, "and transitions between the
game types as dev wants (i.e. we ourselves might transition between 1 and
2 for open world section)".

What is decided so far points the other way, so this needs Nick's answer
before anything is built for the game:

- [`world-structure.md`](../../docs/design/world-structure.md) (0008):
  "This is an SRPG/TRPG not a traditional open world RPG so we need to
  keep the pace in mind." After Chapter 3 the army moves between **nodes**
  on a world map (FE Sacred Stones). On Q3 Nick said recruitable
  wanderers "might be inside towns?", which is the one place walking
  around was hinted at.
- The world map and its towns (1007) and the camp (1003) are built, as
  nodes, menus and screens.
- Nick, later, on 1007's PR (`world-structure.md`, *Not in this system*):
  "probably eventually we will literally allow movement inside a town
  (special towns)". So he already leans toward walking in some towns, one
  day; start the question from there.
- Nick, 2026-11-16 (the hook research that filed 0085–0088): exploration
  "like Legend of Zelda", with secrets opened by fire, ice or a push,
  belongs to "overworld free roam stuff… not part of any specific
  battle". He also wants dungeon delves as world-map nodes (0088). Delves
  stay grid floors whatever this ticket decides. Show this as part of
  option C or D below.

Why it matters beyond the game: free movement is engine work (engine
ADR-0003, engine tickets 1119–1125 in [Shuyi
Engine](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/ROADMAP.md)),
and the game pays for it only if the game uses it. At the pin `702605f1`
none of it is built:

- 1119 (movement in fixed steps), 1120 (a camera that follows) and 1122
  (collision) are **parked by Nick**, on 2026-12-16, until Shuyi Crew and
  Shuyi Studio are fully ready (engine `docs/decisions.md`, D-2026-12-16.6).
- 1121, 1124 and 1125 (analog input, Tiled and LDtk maps, the walkable town
  example) are to do, and wait for those. 1123 (Aseprite sheets) is to do.

Read their state again on the day.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): 1007 and 1003 are done, so an answer
becomes new tickets, and the engine tickets' state is today's.

## Nick input

**Decision**, with the `ask-nick` skill. Ask after the Act 1 playtest
(1064). It said "after the Chapter 1 playtest" (0804), because round 3's
feel work was his top priority (2026-10-14); 0804 was folded into 1064
on 2026-10-21.

## Scope

**In:**
- The questions below, and the answer recorded in `world-structure.md` (a
  *Walking around* part) and its `docs/design/README.md` row. That file's
  "Walking inside a town" bullet points to this ticket and its answer.
- If the answer is B–D: a new game ticket for the first walked-through
  place, building on the shipped town and camp screens; and, with Nick's
  OK, the engine pull request of step 5.

**Out (do not do):** building any of it; changing the world map's node
design (that is 0008's answer and stays unless Nick changes it here).

## Implementation steps

1. Read `world-structure.md`, `supports.md` (camp), `chapter-1.md` and
   `docs/engine/feasibility.md` (*Game styles*).
2. Ask, as player situations with an example (feedback: plain starting
   rules), at most three questions per message:
   1. **Is there anywhere the player walks a character around freely?**
      - **A. Nowhere: menus and nodes only** — FE Sacred Stones, Tactics
        Ogre Reborn, Wargroove. Between battles everything is a menu or a
        node on the map. Keeps the pace tight, which 0008 asked for.
      - **B. Towns and camp only** — FE Three Houses' monastery, Triangle
        Strategy's exploration before a battle: walk the lead around a
        small place, talk to people, find items, then back to nodes and
        battles.
        **A variant: only some special towns**, as Nick put it on 1007's
        PR; every other town and the camp stay menus. The least to build
        of B–D, and each walked-through town needs its own map and people.
      - **C. Towns, camp and some dungeons or fields** — FE Echoes'
        dungeons: walk through a place, touching an enemy starts a grid
        battle on that ground.
      - **D. An open world map walked freely** — Unicorn Overlord: the army
        walks the overworld; battles start where it meets enemies.
      - **E. Describe your own.**
      Recommendation: **A or B**: A keeps 0008's pace; B is the smallest
      step that uses the engine's free-movement mode, in places where pace
      matters least.
   2. Only if B–D: **what does walking look like?** The lead alone, or the
      army following in a line (Three Houses: the lead alone; Octopath: the
      lead alone; Unicorn Overlord: one marker for the army). Glyphs or the
      bought map sprites (the sprites already walk, 0440).
   3. Only if B–D: **which act first?** Never in Chapters 1–3 (they are
      linear, 0008), so the earliest is the first world map (after
      Chapter 3).
3. Record Nick's words verbatim and the rules in `world-structure.md`.
4. Update the *Game styles* table and the lines about 0060 in
   `docs/engine/feasibility.md` (whether the game uses free movement).
5. If the answer is B–D:
   - write new game tickets for the first walked-through place
     (`write-ticket`), building on the shipped town and camp screens, and
     name the engine tickets it needs in `blocked_by` (`engine#1119` and so
     on);
   - tell Nick that the engine tickets it needs are paused by his own
     decision of 2026-12-16, and ask whether this lifts it. Only with his
     OK: an engine pull request (the `engine-change` skill) that records
     it, unparks the needed ones of 1119, 1120 and 1122 (their status,
     their "Parked:" titles) and raises the needed ones' tier, as the
     engine's `tickets/README.md` says. Without it, the game tickets wait.

## Acceptance criteria

- [ ] Nick's answer, verbatim, is in `world-structure.md`.
- [ ] `docs/engine/feasibility.md` matches the answer, and
      `world-structure.md`'s "Walking inside a town" bullet names 0060.
- [ ] If B–D: the new game ticket exists and names its engine blockers, and
      Nick's answer on the paused engine tickets is recorded.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes

*(Filled in by the session that completes the ticket.)*
