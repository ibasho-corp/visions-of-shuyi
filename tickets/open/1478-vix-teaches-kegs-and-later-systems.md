---
id: "1478"
title: "Vix teaches powder kegs and the systems that start after the first battle"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1444"]
blocks: ["1064"] # a first-time player meets these systems in Act 1 with no lesson
nick_input: decision
completed:
---

# 1478 — Vix teaches powder kegs and the systems that start after the first battle

## Context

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

**After Chapter 1 the act has no teaching.** The lessons and tips cover
what Chapter 1 has, plus wading, weapon kinds and exporting a save (full
audit, 2026-12-22, [report](../../docs/research/2026-12-22-full-audit.md)).
None names powder kegs or a system that starts later. 1725 asks about Chapter
1's order, and Preparations and burning houses in Chapter 2: use its answers,
don't ask them again.

**1444 goes first.** It places the kegs, if a map has a reason for them. Read
its Completion notes. If 1444 is split by chapter, this ticket waits for the
part that places the first keg.

## Nick input

**Decision, before building**, in one message: the table below (`ask-nick`,
with picture-look mockups of Vix's box over a staged battle,
`reference-staging-fights-for-mockups` in the agent's memory and 1081's way).
For each system he picks a **lesson** (a checklist, forced), a **tip** (one
box, once) or **only a Guides entry**, and which tutorial levels see it. His
rule so far: what differs from traditional strategy RPGs is taught by force
(`tutorial.md`).

| System | Where it first matters | Claude's suggestion |
| --- | --- | --- |
| Preparations, the pack and the shop | Chapter 2 | 1725's answer |
| Houses, raiders and Evacuate | Chapter 2 | 1725's answer |
| Chests | Chapter 3 | Tip |
| Getting off a horse and back on (a menu line; it has no default key) | Chapter 1, whose party has a rider | Lesson, after Chapter 1's own |
| Weapons wear out, break and are repaired | the first weapon nearly worn out | Lesson |
| New arts by weapon rank and class, and class mastery | the first one learned | Tip |
| Powder kegs: a spell cast at one lights its fuse, and the fuse counts enemy actions | the first battle with kegs (1444 picks it) | Lesson |

Before asking, open Preparations and the shop in a debug build and note what
their own help lines already say (the audit didn't), and check each row
against the content. Say the downside plainly: a lesson holds the turn until
it is done, so several in one battle tire the player. *Claude's suggestion:*
at most one of these lessons in a battle.

Nothing after merge: snapshot tests and `frame-png`
pictures in the PR; what is left to judge goes under `### For the Act 1
playtest (1064)`.

## Scope

**In:**
- The lessons and tips Nick picks, their text in plain words, their
  triggers (the first time it matters, and only when it can be done that
  turn, as every lesson today), and their tutorial levels.
- **If that passes about 2,000 changed lines**, split it by system
  (`write-ticket`, `blocks: ["1064"]`) before coding, with Nick's answers in
  the new ticket.
- Nick's answers in `docs/design/tutorial.md` (*The lessons*, *Tips*).
- **Where the rows go:** the game's own rows are in
  `assets-private/content/data/lessons.ron` and `tips.ron`, changed with
  the `content-change` skill (a private pull request and its pin file),
  with public stand-ins in `assets/data/lessons.ron` and `tips.ron`.
- Their Guides entries and pictures (`guide_pictures.ron`, 0469's way: a
  short loop played in a staged battle). What turn 1 of a story battle can't
  show, a keg among them, is staged in 1427's `guide_stage` battle, extended
  with what it lacks. If 1427 isn't done, create `guide_stage`
  here by 1427's rules (it never shows in play, and it stays out of the
  battles the bots balance), and note it in 1427.
- Words in `assets/lang/` (and their translations' keys, as every tip).

**Out (do not do):**
- Changing a rule of kegs, or of how lessons work.
- Vix's story lines (0064): every box here is plain instruction.
- The world map's lesson (1081), and what 1725's build tickets do.
- Placing kegs (1444), or what may light one.

## Implementation steps

Expected size (ADR-0092): about **250 production lines** beside the data:
new lesson checks and tip triggers ~190, Guides pictures ~60.
Comparable: 1304 (the zoom lesson) and 0483 (the wading tip). PR about
1,200 with the data, the tests and this file.

1. Read `tutorial.md`, `magic.md` (*Powder kegs*), 1444's Completion notes,
   1427, and 1081 for how a Vix question is asked.
2. Ask Nick (above), with staged mockups.
3. Estimate the lines for what he picked, and split if needed (*Scope*).
4. The data and the triggers; each lesson's "can be done this turn"
   check (`tutorial.md`, *The lessons*). The keg lesson opens only if a unit
   can cast an attack spell at a keg that turn; tell 1444 if its first keg
   battle can't do that. No Act 1 map has a keg before the keg build ticket
   that 1751 files (the countdown on screen) is done. If 1444 has placed none
   yet, move the keg lesson to a ticket of its own, `blocked_by` the one that
   places them, with Nick's answer in it.
5. `guide_stage` (from 1427, or made here), then the Guides entries and
   pictures.
6. Snapshot tests of each box; a scripted test per trigger.

## Acceptance criteria

- [ ] Each lesson and tip Nick picked opens at its moment and level,
      and only when it can be done that turn (a scripted test each).
- [ ] Each is in Guides with its picture, and `guide_stage` is not listed
      where players pick battles nor among the battles the bots balance.
- [ ] The private repository's pull request is linked and its pin file is
      in this PR.
- [ ] Every row of the table has Nick's answer in `tutorial.md`, and is
      built here or in the ticket split off.
- [ ] No box names a key that isn't bound: getting off a horse is taught by
      its menu line (`keyboard-input` skill).
- [ ] GDD Part 6 (*The tutorial*) matches, updated if its text would now be
      wrong (AGENTS.md rule 11).
- [ ] Snapshots of each box, and `frame-png` pictures in the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: each trigger, scripted.
- Snapshot: each box and Guides entry.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
