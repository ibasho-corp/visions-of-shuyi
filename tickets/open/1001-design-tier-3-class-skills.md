---
id: "1001"
title: "Decide: what tier 1 and 2 classes give as they level, then the tier-3 class skills"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0005", "0311", "1064", "0184"]
nick_input: decision
completed:
---

# 1001 — Decide: what tier 1 and 2 classes give as they level, then the tier-3 class skills

## Context

`docs/design/progression.md` (ticket 0005) sets the skill system and
fills in placeholder skills for tiers 1–2: an active when a class is
unlocked, passives when it is mastered, and families with ranks that supersede. Tier-3 classes
(Blade Dancer … Oracle) and the elemental enemies have no skills yet,
because Chapter 1 can't reach tier 3. Nick's own example belongs here: an
Oracle learning **White Magic 2/3** ("+3 or +4") that replaces the lower
rank.

Tier 3 builds on the families of tiers 1 and 2, so those are settled
first. The tier 1–2 list is placeholder content (Nick: "exact skills we
can fine tune after playtesting"), which is why this waits for the Act 1
playtest (1064). It also waits for 0184, whose question 3 is whether Act 1
has promotion at all: today nothing in the campaign gives a seal.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): tiers 1 and
2 come first, with the measurements below.

**What each tier-1 mastery passive changes.** Expected damage over all the
foes of Chapter 4 (at level 9) and Chapter 5 (at level 12), by a model, not
by play; run it again with the numbers of the day (1698's matchup table, if
it is done):

| Passive | Change in expected damage |
| --- | --- |
| Light Feet 1 (Brawler, attack speed +2) | 0%; it crosses no strike threshold, and neither does Light Feet 2 |
| Bow Focus 1 (Archer, hit +5) | +1%; the archer already shows about 95 hit |
| Black Magic 1 (Mage, might +1) | +6%, no extra kills |
| Axe Focus 1 (Raider) | +11 to 13% |
| Sword Focus 1 (Swordsman) | +18% |
| Charge 1 (Rider) | +16 to 18% when it applies |

White Magic 1 and Steadfast 1 were not measured. Light Feet may still
matter against fast bosses or with heavier gauntlets.

**Class levels 2 to 9 are empty** in all but two of the classes a player
can be: the Mage learns Frost at 5 and the Mystic Mend at 5
(`classes.ron`). The rest get nothing between the unlock and mastery, about
six battles in tier 1, though the game stops to show each class level.

**Two facts to have right:** the Sorcerer gets no new active skill
(Overcast is the Mage's too) but it does get a new spell, Force. Hundred
Fists is Flurry with hit +10 at the same 5 durability, yet both stay
listed, because they are not one family in `skills.ron`.

## Nick input

**Decision** (`ask-nick`), two messages. The numbers above go with the
first.

### First message: tiers 1 and 2

**1. The Brawler's and the Archer's mastery passives do nothing a player
can notice. What should they do?**
- **A (recommended). Something you can see happen**, for these two only:
  for example the Brawler is harder to hit after attacking, and the Archer
  hits harder when the target can't strike back. Fire Emblem's Vantage
  (strike first when badly hurt) is that kind of skill. Downside: two more
  rules to learn. Cost: medium, one or two new skill effects.
- **B. The same ideas with bigger numbers**, until each is worth about
  +15%. Downside: still only a number in the forecast. Cost: small, data.
- **C. Leave them.** Cost: none, but two classes keep an empty reward.

**2. Should a class give something between its first level and mastery?**
- **A (recommended). Fewer, bigger class levels:** five instead of ten, so
  no level is as empty and each one shown matters more. Downside: still
  nothing new halfway. Cost: small, numbers and their tests.
- **B. Something halfway for every class**, as the Mage's Frost. Three
  Houses' skill ranks teach abilities along the way like this. Downside:
  it changes Nick's own rule, "the active can be unlocked at the start and
  passive at the end", and needs a new small skill for nearly every class: eight in
  tier 1, fifteen more in tier 2. Cost: large.
- **C. Leave it.** Cost: none.

**3. Does the Cleric learn Tide halfway, at class level 5: yes or no?** (recommended:
yes) `magic.md` lists it as a starting idea. A healer with nobody hurt would
have something useful to do: Tide hits a little, wets the target and puts
out fires. Downside: the healer becomes a bit of a mage; when 0080 offered
an attack spell for Maud among other fixes, he picked piercing instead.
Cost: one line of data. Say that he left who learns the new spells to the
writer: a yes settles only this one, and if the writer has already chosen,
don't ask. 1692's third question may already have given the healer's Water
another use: name its answer.

Or describe your own, for each.

**Told, not asked:** Hundred Fists becomes rank 2 of Flurry's family. It
follows the decided rule that a higher rank of a skill replaces the lower.

### Second message: tier 3

Nick reads the proposed list and approves it or vetoes entries.

## Scope

**In:**
- The three answers for tiers 1 and 2, his words verbatim, in
  `progression.md` (*Class levels, class points and mastery*, *Skill list:
  tiers 1–2*), and Tide's in `magic.md`.
- What those answers need in data only: numbers, the class level cap, the
  Cleric's Tide, Hundred Fists as Flurry's rank 2.
- 1–2 passives and 1 active for each of the 16 tier-3 classes in
  `progression.md` that don't have skills yet (the tier-3 Flier already has
  Swoop and Sky Dodge 1 from ticket 0017). This includes the lord's
  Sovereign and Grand Marshal (ticket 0016): their skills are the lord's
  signature abilities, so they should lean towards leading the army.
- Optional passives for Fire/Frost Elementals.
- The numbers in `skills.ron`.

**Out (do not do):**
- Tiers 4 and up (not designed).
- New effect kinds that 0311's skill rules don't support (answer 1A), and a
  class-level list for skills (answer 2B; only spells have one). Write a
  ticket for each instead.
- A screen where the player picks one of two passives, and points to spend
  on skills: neither is offered.
- Where seals come from (0184, 0606), and how a class's progress shows on
  unit info (1701).

## Implementation steps

1. Ask the first message (*Nick input*), record the answers and make the
   data changes, or write their tickets. Notes:
   - 2A lowers `class_level_cap` in `classes.ron` and changes the class
     points per level (`cp_per_class_level`). Keep the points to master as
     near as whole numbers allow to today's 90, 153 and 225 (five levels are
     four steps, so 22 or 23 a step in tier 1) unless he says otherwise, or
     promotion comes sooner too. Move Frost and Mend, learned
     at 5, and Tide, so they don't land on mastery. A saved unit at class
     level 5 to 9 would count as mastered without its passives
     (`class_change.rs` compares the saved level with the cap): work the
     level out again from its saved points on loading, with a test.
   - Hundred Fists gets `family: "flurry", rank: 2` in `skills.ron`; a unit
     that knew Flurry then lists only Hundred Fists (`crates/core/src/skill.rs`,
     *Families and ranks*).
   - Rerun the autobalance bands of the battles these change.
2. Draft the tier-3 list, using higher ranks of tier 1–2 families where they fit
   (Sword Focus 3, Light Feet 3, White Magic 3 …). Keep "+1 strike" skills
   rare, since 3x/4x must stay rare (`stats-and-combat.md`).
3. Ask Nick the second message with the `ask-nick` skill. Record the list in
   `progression.md`.
4. Add the skills to `skills.ron` and the class data, with tests like
   0311's.
5. Update GDD part 4 (class levels, class skills; `content-change` skill).

## Acceptance criteria

- [ ] The three answers for tiers 1 and 2 are in the design files with
      Nick's words; each is in the data or has an open ticket.
- [ ] A unit that knows Flurry and unlocks Striker lists Hundred Fists and
      not Flurry (unit test).
- [ ] Every tier-3 class has passives and an active in `progression.md` and the data.
- [ ] Nick approved the list (`ask-nick`).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one effect test per new skill, as in 0311; Flurry replaced by
  Hundred Fists; the class level cap (and an old save's class level) and the
  Cleric's Tide if they changed.

## Completion notes
