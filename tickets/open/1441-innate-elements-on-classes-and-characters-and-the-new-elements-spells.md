---
id: "1441"
title: "Innate elements on characters, arts that strike with them, the lead's pick, and the new vows"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1091", "1442"]
nick_input: answer-first
completed:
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

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
