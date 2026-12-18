---
id: "1441"
title: "Innate elements on characters, arts that strike with them, the lead's pick, and the new vows"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["1091", "1442"]
nick_input: answer-first
completed: 2026-12-17
---

# 1441 — Innate elements on characters, the lead's pick, and the new vows

## Context

0085 (2026-12-01, `docs/design/magic.md`, *Element states on tiles* →
*The elements*) decided that elements come from **both** an innate
element and from spells (Nick: "Both"). 1091 adds the elements Water,
Lightning, Wind and Oil to the rules.

1442 (2026-12-11, `magic.md`, *Who carries which element*) answered who
carries which, and changed this ticket:

- **Named characters carry one; classes carry none** (Nick picked
  characters over class lines). Generic units have none.
- **What it does** (Nick: "A" with "F"): a unit's **Combat Arts strike
  with its element**, plain attacks stay neutral; and a hit of the
  unit's **own element does half** (rounded down, as `Resist`) and
  **leaves no mark**. The tile under it still reacts. With a class
  affinity for the same element, the stronger applies (`Absorb` over
  `Resist`), never both.
- **The lead picks one before each battle** (Nick: "like eevee"), in
  Preparations, from the elements that battle has (the chapter ramp);
  Chapter 1's battle, with no Preparations, asks before its first Player
  Phase; the last pick stays. **A switch during battle must be possible
  to turn on later** (Nick: "add capability for C if we decide to swap to
  that model later, lets not be rigid"): when the lead may change is one
  setting in the data, today "before battle".
- **The cast's and bosses' elements**: the two tables in *Who carries
  which element*, *The cast*.
- **Four new vows** as spell data: Tide (Water), Thunder (Lightning),
  Gust (Wind), Slick (Oil), with the numbers in *The new vows*. **No
  class list gets them** until the writer decides who learns them
  (Nick: "mark it for the writer to figure out later"); a battle file may
  give one to an enemy caster.
- **It must show** (Nick: "we will need some UI mark either on battle
  map or on hover in unit info panel or both to show element if we're
  doing defenses"). This ticket adds the element's line to the unit info
  screen and the side panel; a mark on the map, and the line's picture,
  are 1440's, picked with Nick.

Today: `ClassDef` (`crates/core/src/class.rs`) has `affinities`;
characters (`assets-private/content/data/characters.ron`) have no
element; arts (`assets-private/content/data/arts.ron`,
`crates/core/src/art.rs`) have none; a strike's element comes from the
spell or the weapon (`WeaponStats::element`, `crates/core/src/combat.rs`);
Preparations is `crates/ui/src/screens/preparations/`.

## Nick input

**Answer first:** ticket 1442 (answered 2026-12-11). Nothing after
merge: verified by tests and the bots. What is left to judge by playing
(how often arts make reactions, the own-element defense, the lead's
pick) goes in the Completion notes under `### For the Act 1 playtest
(1064)`.

## Scope

**In:**
- `element: Option<Element>` on named characters (playable and named
  enemies), and the lead's picked element in the save; the content check
  refuses an unknown element.
- Combat Arts strike with the unit's element (so they mark and react
  through 1091 and 1439); plain attacks stay neutral.
- The own-element defense, in the combat preview and the result alike.
- The lead's pick: a line in Preparations, a question before Chapter 1's
  first Player Phase, choices limited to the battle's elements (1444's
  table; until 1444 is done, every element the battle file names, or all
  six), and the setting for when the lead may change.
- The four new vows in `spells.ron`, in no class list.
- The cast's and bosses' elements from 1442's tables.
- The element's line on the unit info screen
  (`crates/ui/src/screens/battle/info.rs`) and the side panel, words in
  `assets/lang/`.

**Out (do not do):**
- A class-level element (Nick chose characters).
- Second elements after Act 1 (decided with Act 2).
- Flasks (1477).
- A class list for the new vows (the writer's).
- Putting elements into Act 1's battles and rebalancing them (1444).
- Forged weapons' traits (1434).
- The element's mark on the battle map and beside this line (1537; the
  pictures 1440 picked, drawn by 1536).

## Implementation steps

Expected size (ADR-0092): about **450 production lines** plus data: the
element and arts ~120, the defense ~60, the lead's pick and its setting
~180, the info lines ~90. Comparable: `affinities` on classes (0304,
0410) and a Preparations line (0443). PR about 1,500.

1. Read `magic.md` (*Element states on tiles*, *Who carries which
   element*).
2. The character field and its loader; the save field for the lead's
   pick.
3. `Unit::combat_input` (`crates/core/src/item.rs`): an art's strikes
   take the unit's element; a plain attack keeps the weapon's.
4. The own-element defense beside the affinity step.
5. The lead's pick in Preparations and before Chapter 1's battle, with
   its setting.
6. The vows and the cast and boss data.
7. The info lines; snapshot them.
8. `cargo xtask playtest` on Act 1. Arts now mark and react, so bands
   may move; report them in the PR. 1444 rebalances.

## Acceptance criteria

- [ ] `an_art_strikes_with_the_units_element`,
      `a_plain_attack_stays_neutral`,
      `a_units_own_element_does_half_and_leaves_no_mark`,
      `absorb_beats_the_own_element_resist`,
      `the_lead_picks_from_the_battles_elements`.
- [ ] The content check refuses an unknown element on a character.
- [ ] Snapshots of the info screen and the side panel with a unit's
      element, and of the lead's pick in Preparations.
- [ ] The bots' Act 1 bands in the PR, with any that moved.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the element a strike takes; the defense; the lead's choices.
- Snapshot: the info screen, the side panel, the Preparations line.
- Bots: Act 1's bands reported.

## Completion notes

**What was done.**
- `Unit::element` and `CharacterDef::element` (`characters.ron`'s
  `element: Some(Fire)`); the content check refuses an unknown element
  (the RON loader names it) and `Some(None)`. The cast and the four
  bosses carry 1442's elements (Hedda as `shieldbearer`; Oriel isn't in
  the data yet). The lead has none in the data: it picks.
- A Combat Art's strikes take the striker's element (the combat, Line
  Pierce's, an area art's and the Overwatch shot); Chain Strike's allies
  strike with their own weapons; plain attacks keep the weapon's
  element. `clash` now takes the elements each side strikes with
  instead of reading the equipped weapon again.
- The own-element defense in the combat maths
  (`CombatantInput::affinity_to`), so the forecast and the result agree:
  `Resist`, unless the class absorbs it; no mark and no pair reaction;
  the tile still reacts.
- The lead's pick: `Command::PickElement` (free), allowed by
  `elements.ron`'s `lead_switch` (`BeforeBattle`: before anything has
  happened in turn 1; `DuringBattle`: any Player Phase before the lead
  acts, the setting for Nick's "C"). A battle file's `elements: [...]`
  are the choices (all six if left out, as every built battle today:
  1444 fills them in). `Campaign::battle_setup` fields a lead without
  one of the battle's elements with the first; Preparations' Fight! tab
  has the line (Down, then Left/Right); a battle with no Preparations
  whose army's lead has none of its elements asks first
  (`ElementQuestionScreen`, no Cancel), once per battle, restarts
  included. The pick carries back to the roster, so the save keeps it.
- The four vows in `spells.ron`, in no class list.
- The element's line: the unit info screen (under the tags; the
  Playdate's third page) and the side panel (after the side's name).

**Deviations.**
- Step 3 named `Unit::combat_input`; the art's element is set where the
  battle knows the art (`fighters`), not in `combat_input`.
- The question before Chapter 1's battle comes before the battle starts
  (after the chapter's scene), not inside the battle: the same path
  Preparations uses. `Command::PickElement` stays for a future switch
  during battle.
- The question's title has no name in it ("Choose your element for this
  battle."), so engine#3257's question screen covers it (1418 has a
  dated line).
- 1444 has a dated line about the battle files' `elements`.

**Act 1's bands** (`cargo xtask playtest <battle> --bot all`, 100 tries;
main's from its last full Playtest run, 50189548895; success rates
casual / normal / hardcore). The replay fixtures and the bots' lines
were re-recorded: the lead now fights with an element and arts mark.

| Battle | main | this branch | Moved |
| ------ | ---- | ----------- | ----- |
| ch01 | 47 / 45 / 57 | 43 / 38 / 41 | normal below 50–75, hardcore now maybe below |
| ch02 | 42 / 48 / 82 | 43 / 45 / 75 | hardcore back inside 50–75 |
| ch03 | 46 / 58 / 46 | 50 / 61 / 65 | hardcore now inside |
| aldwater | 98 / 93 / 90 | 98 / 84 / 91 | inside |
| ch04 | 47 / 40 / 35 | 56 / 48 / 51 | hardcore now inside, casual maybe above |
| salt_road | 99 / 75 / 86 | 99 / 78 / 90 | inside |
| ch05 | 52 / 42 / 41 | 42 / 40 / 33 | hardcore further below 50–75 |

(main's ch03 played 50 tries: 23, 29, 23 of 50.) 1444 rebalances Act 1
around the elements.

GDD: Part 5, *Who carries which element* and the elements' Status
updated (the private pull request).

### For the Act 1 playtest (1064)

- *The agent's starting rule*: the own-element halving holds for an
  art's **physical** strike too (Tamsin's Fire Unhorse on Red Harl does
  half), while class affinities still meet only spells (the design's
  "Physical attacks ignore affinities").
- *The agent's starting rule*: an own-element hit, like an absorbed
  one, never reacts with a mark already there (a Fire unit on wet
  ground hit by Fire: no vaporize; the tile still steams).
- *The agent's starting rule*: own element `Resist` beats a class's
  `Weak` to it (the stronger defense applies).
- *The agent's starting rule*: a lead whose element the battle doesn't
  offer starts on the battle's first one (Fire while every battle offers
  all six), in Preparations and in the question; the question starts
  on it too.
- *The agent's starting rule*: the bots never pick; they field the lead
  with that first element.
- The Preparations line (Fight! tab, Down then Left/Right) and the
  question's wording are the agent's; how often arts now mark and react,
  and how the own-element defense feels, are to judge by playing.
