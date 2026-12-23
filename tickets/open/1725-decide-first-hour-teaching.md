---
id: "1725"
title: "Decide: the first hour: the element question, the first attack, and how a battle and Preparations introduce themselves"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1478"] # Vix's element lessons are planned around whether Chapter 1 asks for an element, and turn 1's order
nick_input: decision
completed:
---

# 1725 — Decide: the first hour: the element question, the first attack, and how a battle and Preparations introduce themselves

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Four moments in
Chapters 1 and 2 leave a new player guessing or waiting:

- **The element question.** Chapter 1 has no Preparations, so just before the
  battle a black screen asks for the lead's element
  (`crates/ui/src/screens/element_question.rs`). It explains nothing, isn't
  meant to be backed out of (1650 fixes Cancel there), and starts on Fire: the boss's own element, whose hits do
  half to him (`magic.md`, *Who carries which element*). It lists six
  elements, though `magic.md` gives Chapter 1 only Fire, Water and Oil. That
  is a one-line content fix, made by 1681; it needn't wait for all of 1444.
- **The first attack.** At the Full level, turn 1's lessons are cursor, keys
  (a trip to Options), next unit, moving, then attacking
  (`assets/data/lessons.ron`). By the audit's count that is at least 17
  presses before the first attack, 11 of them nothing to do with fighting. On
  turn 1 only the rider can reach an enemy, and the next-unit key comes to the
  rider last.
- **The target.** Chapter 1's objective names a boss who is off the screen, and
  the opening view shows 2 of the 14 enemies. In Chapter 2 the boss and
  some of the five houses are out of view too.
- **Preparations and houses.** Chapter 2 is the first battle with either. No
  lesson or tip (`tips.ron`, `lessons.ron`) mentions them. Nothing says that a
  raider burns a house from the tile next to it, or that a unit saves a house
  by ending its move there and choosing Evacuate.

## Nick input

**Decision** (the `ask-nick` skill), **two short messages**, each with
picture-look storyboards made from real `frame-png` pictures.

### Message 1: Chapter 1

**1. How does Chapter 1 ask for the lead's element?**
- **A. It doesn't.** The lead starts with a set element, and the pick first
  appears in Chapter 2's Preparations, where there is room to explain it.
  Downside: Chapter 1 loses its one choice of element. About 30 lines, and he
  names the element.
- **B. Over the darkened battle map**, a line per element saying what it does
  to a tile and what it meets on this map. Like Into the Breach, which shows
  what a weapon will do before you commit. Downside: still a question before
  the first fight. About 120 lines.
- **C. Vix asks on turn 1**, the first time the lead opens Arts. Downside: it
  interrupts a turn, and a player may never open Arts. About 120 lines.
- **D. The same screen with a line per element**, never starting on the boss's
  element. Downside: still a black screen before the first fight. About 60 lines.

**Recommendation:** A.

**2. Does the first attack come sooner (Full level)?**
- **A. Fight first.** Turn 1 teaches the cursor, moving and attacking, starting
  on a unit that can reach an enemy. Keys, next unit and zoom come after the
  first fight. Downside: the hint for hiding Vix's box (1545) comes a little
  later. About 80 lines.
- **B. The same order with the Options trip taken out** at Full (Short keeps
  it, Guides has it). Downside: next unit still comes before the fight. About
  30 lines: that lesson's level is Short, which shows at Full too, so "only at
  Short" needs a new field.
- **C. Vix names the unit to pick and marks it on the map**, like Advance
  Wars' Field Training. Downside: more hand-holding. It can be added to A.
  About 60 lines.
- **D. As now.**

**Recommendation:** A with C. It keeps his 1304 answers: the cursor lesson
first, moving before attacking, ending the turn only on turn 1.

### Message 2: how a battle and Preparations open

**3. Does a battle open by showing its target?** Show short moving loops of
Chapters 1 and 2.
- **A. A camera pass:** while the objective panel is up, the view glides to
  the target, rests about a second, and returns to the lead. In a village race
  it stops at the houses too. Confirm closes the panel, as today, and ends the
  pass. The panel sits in the middle of the map, so the storyboard must show
  the target beside it, or the pass after it. Many Fire Emblem chapters
  move the view to the enemy commander as they open. Downside: a few seconds
  more before the first move. About 150 lines.
- **B. The whole map first**, at the 2× zoom, then in to 4×. Into the Breach
  keeps the whole board in view at all times. Downside: units are small, and a
  big map still doesn't fit. About 100 lines.
- **C. No motion:** a gold marker over the target and an arrow at the edge of
  the view pointing to it. Downside: one more mark on the map (1716 asks about
  those). About 120 lines.
- **D. A and C's marker**, or **E. as now**.

**Recommendation:** A, once per battle, not on Restart.

**4. What does Vix explain in Chapter 2, and to whom?** The two topics are
Preparations (the pack, the shop, which row starts the battle) and the houses
(what burns one, how to save one).
- **A. One tip each the first time, at Full and Short.** Fire Emblem: Three
  Houses also explains its between-battle screens as each first opens.
  Downside: a box to read. About 150 lines.
- **B. A checklist for Preparations** (open the shop, open a unit's items) and
  a tip for houses. Downside: it holds the player on a menu. About 200 lines.
- **C. No box:** the objective panel and the side panel over a house say the
  rule, at every level. Downside: easy to miss. About 40 lines.

**Recommendation:** A and C together.

**Or describe your own**, for each.

## Scope

**In:**
- The storyboards, the two messages and his answers.
- Recording them: 1 in `magic.md` (*The lead picks one*), 2 and 4 in
  `tutorial.md` (*Basic controls*, *Tips*), 3 in `look-and-feel.md` (beside
  the objective panel); the table in `docs/design/README.md`; GDD parts 5, 6
  and 8 where their text changes.
- Updating the open tickets the answers change: **1478** (its question about a
  word for the lead's pick in Chapter 1 is answered here, and its lessons join
  the new order), **1444** (what Chapter 1 offers the lead) and, with 1A,
  **1418** (the question screen may no longer be needed).
- Filing the build tickets with `write-ticket`, with `blocks: ["1064"]` for the
  ones that change Chapter 1 or 2's first hour.

**Out (do not do):**
- Building anything.
- The New Game menu (0860), the elements' own lessons (1478), the first
  hour's plain fixes (1685), what the Preparations screen itself shows (1727).
- Story lines. Vix's box text is plain instruction, which the writing pause
  allows (`story-writing` skill); a build ticket writes it.

## Implementation steps

1. Read `tutorial.md` (*The lessons*, with 1304 and 1306's rounds), `magic.md`
   (*The lead picks one*, the chapter ramp) and 0481 in `tickets/done/`.
2. Open Preparations in a debug build first and note what its own help text
   already says: the audit didn't.
3. Count the presses to the first attack for each option of question 2, and
   show the number on its storyboard.
4. If he picks 1A, ask which element. Have the bots play Chapter 1 with each
   (`cargo xtask playtest ch01`, or `cargo shuyi playtest` once 1747 is done),
   so he sees what it does to the win rate.
5. Ask, record, update the tickets above, file the build tickets.

## Acceptance criteria

- [ ] Nick's words and the rules from them are in the design files named.
- [ ] 1478, 1444 and 1418 agree with the answers.
- [ ] A build ticket exists for each thing he picked, and none for what he
      left as it is.
- [ ] The GDD's parts are updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] `cargo xtask ticket-lint` and the gates in the `run-gates` skill pass.

## Tests required

- None: no code. The build tickets name theirs (a scripted test per trigger,
  the re-recorded Chapter 1 lesson tests).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
