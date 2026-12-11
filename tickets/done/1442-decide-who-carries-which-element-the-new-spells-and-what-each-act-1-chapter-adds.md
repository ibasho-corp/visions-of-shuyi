---
id: "1442"
title: "Decide: who carries which element, the new elements' spells, and the element each Act 1 chapter adds"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: decision
completed: 2026-12-11
---

# 1442 — Decide: who carries which element, the new spells, and each chapter's element

## Context

0085 (2026-12-01, `docs/design/magic.md`, *Element states on tiles*)
decided six elements (Fire, Ice, Water, Lightning, Wind, Oil), marks on
units like Genshin's, and that elements come from **both** an innate
element per class or named character (its Combat Arts strike with it)
and from spells. It also decided that the system starts in **Chapter 1**
and grows (Nick):

> "can start at ch1 but slowly ramp up interactions... so ch1 is mostly
> fire + water and maybe oil / ch2 can have one new element and all
> interactions that come with it, / ch3 one more new one, / ch4 is open
> map so it can then have different ones per skirmish and such..."

It left three things open, which this ticket asks:

1. **Who carries which element**: each class's innate element (or
   none), and each named character's where it differs. Act 1's cast is
   in `assets-private/content/data/characters.ron` and
   `assets-private/story/characters/`; today only Rue (Fire, with Cinder
   Oath) and the Mage line (Fire, then Frost) have one.
2. **The new elements' spells** (Water, Lightning, Wind, Oil): names,
   numbers in today's starter-spell format, which classes learn them at
   which level. Oil might be an item instead (a flask) and Water a
   bucket or rain; ask, don't assume.
3. **Which element Chapters 2 and 3 add**, whether Chapter 1 has Oil,
   and how Chapter 4's skirmishes vary them.

**A story question sits inside 1 and 2.** In the story bible, magic is
vows sworn to the memory of dead gods, one god per kind of spell
(`assets-private/story/bible.md`, *Rules of magic*). Where Water,
Lightning, Wind and Oil come from in that world (new gods, the old ones'
vows reaching further, or no vow at all, such as oil in a flask) is
Nick's to decide, and its answer goes in the private repository's
`story/design/` (the `content-change` skill). Nothing here writes
dialogue (writing waits for the writer, 0766).

## Nick input

**Decision** (`ask-nick`, with the question pop-up): options from real
games plus "describe your own", each shown as a player situation with
numbers. Check every game claim before showing it. Show the cast as a
table (who, class, chapter they join, element proposed), and the
chapter ramp as a table (chapter, elements in play, the battle's
terrain that uses them). Several rounds are likely.

## Scope

**In:**
- The three questions above, recorded in `docs/design/magic.md` under
  *Element states on tiles* (a new part, *Who carries which element*),
  Nick's words verbatim, numbers marked *tunable*; the story part in the
  private `story/design/` with its pin file (`content-change`).
- The `docs/design/README.md` row.
- Updating 1441's and 1444's text if an answer changes them.

**Out (do not do):**
- Building anything (1441, 1444).
- The look of an element (1440).
- Writing lines, tips or battle notes (0766).

## Implementation steps

1. Read `magic.md` (*Element states on tiles*, *Starter spells*,
   *Personal signature spells*), `progression.md` (the class tree), the
   bible's *Rules of magic* and the Act 1 cast's sheets, and the battles
   of Chapters 1–4 (`assets-private/content/battles/`), for what terrain
   each already has (rivers, forests, a burned village).
2. Ask in rounds with `ask-nick`.
3. Write the part, the README row, the story part and the follow-up
   changes, and move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `docs/design/magic.md` has *Who carries which element* with Nick's
      words verbatim and a table of classes, characters, spells and
      chapters.
- [ ] The story part is in the private repository, its pin file in this
      PR (`cargo xtask assets-pin --add`).
- [ ] 1441's and 1444's text match the answers.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision).

## Completion notes

Decided with Nick over three rounds of the question pop-up (2026-12-05
to 2026-12-11), with a page of options
(<https://claude.ai/artifact/YJ4aZFdrt23EhZXudQBEWL>): the chapter ramp
as a grid switchable between the three ramps, the cast and bosses as
tables, each option with a real game and the numbers in play. Recorded
in `docs/design/magic.md`, *Who carries which element*, with Nick's
words verbatim; the story part is in the private
`story/design/elements.md` (ibasho-corp/visions-of-shuyi-assets, branch
`t1442-element-carriers`, its pin file in this PR).

**What Nick decided:**
- **Named characters carry an element, classes none** ("if we can make
  A work it might be the best way"). Chapter 1's overlaps are fine for
  Act 1; Tamsin, Maud and Aske gain a second element at a story beat
  **after Act 1** ("probably at max supp lv or some act 2 main story
  beat").
- **The lead picks one before each battle** ("like eevee"; "probably B,
  but add capability for C … lets not be rigid": a switch during battle
  is a setting, off for now).
- **What it does:** a unit's **arts strike with it** (0085's rule) and
  it **resists its own element**: half damage, no mark (picked from six
  approaches researched at his request).
- **Every element is also a thrown flask** ("prob we can have all
  elements as consumables in some way"; flasks, not coatings, which
  would clash with innate elements), and every element keeps a vow.
- **The new vows are lost gods' vows, come back**; who learns them and
  why fighters carry elements are left to the writer ("mark it for the
  writer to figure out later").
- **A UI mark for a unit's element** on the map, the info panel or both
  ("we will need some UI mark …"): asked in 1440, the line built by 1441.
- The ramp between Wind-then-Ice and Lightning-then-Ice he left to the
  agent ("whichever is most flavorful"): **Wind in Chapter 2, Ice in
  Chapter 3, Lightning in some of Chapter 4's battles**.

**Deviations from the ticket:**
- Q1's answer changed 0085's starting rule (a class or a character):
  classes carry none.
- "Oil might be an item": Nick made every element both an item and a
  vow, so a sixth flask and a fourth vow (Slick, Oil) were added.
- The class lists for the new vows aren't decided: Nick left them to
  the writer, so no class gets them for now (the agent's starting rule,
  the null choice), and the lists shown to him are kept for the writer.
- Enemies throw no flasks: 0501 ("enemies carry no consumables") already
  says so; the proposal shown in round 2 didn't, and was corrected
  before recording.
- One game claim was narrowed after checking: Persona's mid-fight
  Persona switch was confirmed for Persona 5 Strikers, so the record
  says that.

**Follow-up tickets:** **1477** a thrown flask for every element (split
from 1441 to keep each one PR; blocks 1064 through 1444). **1478** Vix
teaches the elements (Nick, in review: "we'll also need vix tutorials
for a new mechanic"; lessons and tips picked with him before building,
blocks 1064). 1441 rewritten
(characters only, the defense, the lead's pick and its setting, the four
vows in no class list, the info lines; title changed to match), 1444
(the ramp, enemy sources, blocked by 1477), 1440 (a unit's element on
screen, asked with Nick). `docs/ROADMAP.md` Lane M and the hook's row 1.

### For the Act 1 playtest (1064)

The agent's starting rules in *Who carries which element*, for Nick to
veto when he plays:
- Wind in Chapter 2 and Ice in Chapter 3 (his pick delegated), and the
  Chapter 4 battle-by-battle table.
- The cast's and bosses' elements (Hollis and Maud Water, Tamsin and Rue
  Fire, Aske Oil, Joss Wind, Gil Lightning, Hedda Ice, Oriel Fire; Harl
  Fire, Hendry Wind, the Greywater prior Ice, Dace Lightning).
- The own-element defense: the tile still reacts; with a class affinity
  the stronger one applies, never both.
- The lead's pick: Chapter 1 asks before the first Player Phase; the
  last pick stays.
- Flasks: an action that ends the unit's action, 1–3 tiles, a tile cast
  of the element plus a mark, no damage, 200 gold, sold from the chapter
  the element arrives.
- The four vows' numbers (Tide, Thunder, Gust, Slick).
