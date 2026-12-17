---
id: "1478"
title: "Vix teaches the elements: tile states, marks and reactions, a unit's own element, flasks"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1440", "1441", "1477", "1537"]
blocks: ["1064"] # the elements start in Chapter 1, and a first-time player meets them with no lesson
nick_input: decision
completed:
---

# 1478 — Vix teaches the elements

## Context

0085 (2026-12-01) and 1442 (2026-12-11) put the elements into Act 1
from Chapter 1, a little at a time (`docs/design/magic.md`, *Element
states on tiles* and *Who carries which element*): tile states (wet,
burning, frozen, steam, charged, oily), marks on units and the
reactions between them, the forecast that always shows a reaction, a
unit's own element (its arts strike with it, and it resists it), the
lead's pick before each battle, and a thrown flask per element. The
ramp: Fire, Water and Oil in Chapter 1, Wind in Chapter 2, Ice in
Chapter 3, Lightning in some of Chapter 4's battles.

Nick, while 1442 was in review (2026-12-11): "we'll also need vix
tutorials for a new mechanic".

Vix is the guide (`docs/design/tutorial.md`, ticket 0731). She teaches
with checklist **lessons** (forced, shown the first time they matter,
only when they can be done that turn: `assets/data/lessons.ron`,
`crates/content/src/lesson.rs`, `crates/ui/src/screens/battle/guide.rs`;
whether one can be done this turn: `screens/battle/doable.rs`), one-time **tips**
(`assets/data/tips.ron`, `crates/ui/src/tips.rs`), each by the
player's tutorial level (Full, Short, None), and every topic is in
**Guides** with a picture (0469, `assets/data/guide_pictures.ron`,
`screens/battle/guides.rs`). Lesson and tip
text in plain instructional words is allowed during the writing pause
(the `story-writing` skill; the writer may redo Vix's wording later).
Battle notes about a battle's reactions are not this ticket's: they are
chapter text and wait for the writer (0766).

## Nick input

**Decision, before building** (`ask-nick`, with picture-look mockups
of Vix's box over a staged battle, `reference-staging-fights-for-mockups`
in the agent's memory and 1081's way): which topics are lessons and
which are tips; which battle and moment each first shows at, along the
ramp (the Chapter 1 basics, Wind and the first flask in Chapter 2's
Preparations and battle, Ice in Chapter 3, Lightning in Chapter 4);
which tutorial levels see each (are the elements *different here* for a
strategy-RPG player, so Short sees them?); and whether the lead's pick
gets a word of its own in Chapter 1. Options from real games
(Into the Breach's first-island tooltips, Divinity: Original Sin 2's
surface tips, Genshin Impact's reaction pop-ups), each shown as what
the player sees. Nothing after merge: snapshot tests and `frame-png`
pictures in the PR; what is left to judge goes under `### For the Act 1
playtest (1064)`.

## Scope

**In:**
- The lessons and tips Nick picks, their text in plain words, their
  triggers (the first time it matters, and only when it can be done that
  turn, as every lesson today), their tutorial levels.
- Their Guides entries and pictures (0469's way).
- The setting that shows characters' own elements on the map (off /
  enemies only / all units) and its key (1537): Nick, 2026-12-17,
  picking enemies only as the start, "with Vix tut".
- Words in `assets/lang/` (and their translations' keys, as every tip).

**Out (do not do):**
- Battle notes about a battle's reactions (the writer's, 0766, with the
  chapter).
- Changing a rule of the elements, or of how lessons work.
- Vix's story lines (0064).

## Implementation steps

Expected size (ADR-0092): about **250 production lines** beside the
data: new lesson checks and tip triggers ~180, Guides pictures ~70.
Comparable: 1304 (the zoom lesson) and 0483 (the wading tip). PR about
1,200 with the data, the tests and this file.

1. Read `tutorial.md`, `magic.md` (*Element states on tiles*, *Who
   carries which element*), and 1081 for how a Vix question is asked.
2. Ask Nick (above), with mockups.
3. The data and the triggers; each lesson's "can be done this turn"
   check (`tutorial.md`, *The lessons*).
4. The Guides entries and pictures.
5. Snapshot tests of each box; a scripted test per trigger.

## Acceptance criteria

- [ ] Each lesson and tip Nick picked opens at its moment and level,
      and only when it can be done that turn (a scripted test each).
- [ ] Each is in Guides with its picture.
- [ ] Snapshots of each box, and `frame-png` pictures in the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: each trigger, scripted.
- Snapshot: each box and Guides entry.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
