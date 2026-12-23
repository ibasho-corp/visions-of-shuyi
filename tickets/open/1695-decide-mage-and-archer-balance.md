---
id: "1695"
title: "Decide: what holds an attack spell back, what the archer's hits are worth, and what a cast at nobody pays"
type: design-decision
milestone: M2 Core rules
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0333", "1698"]
nick_input: decision
completed:
---

# 1695 — Decide: what holds an attack spell back, what the archer's hits are worth, and what a cast at nobody pays

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). After his Act 1
play (2026-11-08, quoted in 0333) Nick said mages are "too necessary" and
the mage "gets too much combat and thus snowballs", and that the archer is
"too weak to even get XP". Two answers came after that build: 0610 (less EXP
for beating weaker enemies, done) and 0333 (every bow hit does at least 2,
every spear hit at least 3). This ticket asks about what is left, so it
waits for 0333 and for 1698, whose matchup table measures it.

**The mage (Rue, `heretic`).**
- Spells weigh 0. `docs/design/magic.md` (*Attack speed*) marks that as
  Claude's starting rule: Nick never chose it. Weapons weigh 1 to 8
  (`items.ron`), so she strikes twice where others strike once.
- Two rough models of the audit agree on the shape and not on the numbers.
  Average chance to fell a fresh enemy in one attack:

  | | Ch 1 | Ch 2 | Ch 3 | Ch 4 | Ch 5 |
  | --- | --- | --- | --- | --- | --- |
  | Today, first model | | 58% | 50% | 60% | |
  | Today, second model | 77% | 54% | 45% | 79% | 72% |
  | Weight 3, first | | 50% | 42% | 34% | |
  | Weight 3, second | 63% | 47% | 35% | 44% | 72% |

  The lead is second (30% in Chapter 4 in the first model); most others are
  under 8%. Weight 4 is a cliff: Chapter 1 falls to 8%, because she then no
  longer strikes twice.
- She doesn't out-kill everybody. In the bots' tables (`docs/playtesting.md`,
  *Units that fall behind*) the lead deals more in Chapters 3 and 4. In the
  bots' newer armies the two leave Chapter 4 at about the same level (13 on
  average) and the others arrive at Chapter 5 at 4 to 10, so the lead pulls
  ahead as much as she does. Tell Nick that too.
- Mages beating armor is Nick's own design (0080). It stays.

**The archer (Aske, `poacher`: Str 5, Iron Bow).** Average damage a round,
0333 included, from a rerun of the second model:

| | Ch 1 | Ch 2 | Ch 3 | Ch 4 | Ch 5 |
| --- | --- | --- | --- | --- | --- |
| Str 5 (today) | 11.5 | 5.5 | 6.9 | 5.3 | 6.7 |
| Str 6 | 12.8 | 6.2 | 7.6 | 6.1 | 7.6 |
| Str 7 | 14.2 | 7.0 | 8.5 | 6.9 | 8.4 |

In Chapter 2 the next-lowest unit that fights does about 8.5. The bow's own
bonus (×3 against fliers) never comes up in Act 1: no enemy there flies.

**A cast at nobody.** A spell cast on a tile pays 24 EXP and an active that
isn't an attack (Brace, Shove) pays 20, whatever they achieve
(`award_tile_cast`, `award_skill` in `crates/core/src/battle.rs`). Hitting an
enemy of your level also pays 20, so burning an empty tree pays more than a
hit. Rue's 13 fire casts could earn 312 in a battle; a typical battle pays
200. That is a ceiling, reached only by stalling. In the bots' recorded wins
she casts on a tile about 3 times a battle in Chapters 1 and 3, 7 at most.
The 24 is a starting rule too, and Nick already gave barricades no EXP
("nobody farms a barricade", `terrain.md`).

Not needed for the Act 1 playtest: it can run on today's numbers, and "judge
it there" is one of the options.

## Nick input

**Decision** (the `ask-nick` skill), three questions in one message, with
**one** table for the mage and one for the archer made by 1698's command with
0333 in. Never show him the two models above side by side. Say first that his
complaint came before 0610 and 0333, and what those changed.

### 1. What holds an attack spell back?

- **A. Spells have a weight, 3.** The tomes of the GBA Fire Emblems have
  weight too. She still strikes slow enemies twice, guards above all, and
  quick ones once. One notch. Downsides: one more number to read on a spell,
  and enemy casters slow down as well, Chapter 3's boss included. Cost: about
  60 lines, then a balance run.
- **B. Fewer uses:** Fire and Frost 10 → 6 a battle. You choose when to spend
  the mage. Three Houses gives its strongest spells few uses, though its
  basic Fire has many. Downside: she is as strong as today until she runs
  dry, and recorded wins rarely use up 10. Cost: data and a balance run.
- **C. Leave it, and judge it in the Act 1 playtest.** 0610 and 0333 may be
  enough. Downside: if they aren't, Act 1 is balanced twice. Cost: none.
- **D. One strike for each cast, never two**, as in Final Fantasy Tactics. A
  big swing: about half her damage, so spells would need more might. It also
  changes "extra strikes work the same as with weapons" in `magic.md`, which
  isn't marked as a starting rule. Cost: about 40 lines, then all of Act 1's
  balance.
- **Or describe your own.**

**Recommendation:** A, at 3 and no higher.

### 2. What are the archer's hits worth?

- **A. Str +1.** The smallest step, as 0864 did for Tamsin. Downside: under 1
  more damage a round after Chapter 1; he may not notice it.
- **B. Str +2.** A bit over 1.5 more a round. She stays among the lowest, but
  finishes wounded enemies more often. Downside: Chapter 1 gets easier.
- **C. A Steel Bow as a reward before Chapter 5**, when the shop starts to
  sell it. Fire Emblem often hands out a better weapon in a chest or a
  village. Downsides: hit 70 instead of 85, so in Chapter 3 it is no better
  than her Iron Bow; and a side quest already gives her a bow of her own.
- **D. Leave her:** 0333 already gives her something against armor.
- **Or describe your own.** All four are data and a balance run.

**Recommendation:** B, unless the new table shows 0333 already closed the gap;
then A.

### 3. What does a tile cast or a buff pay when it touches nobody?

- **A. A small flat award, 5.** Today's award when it hurts, heals, moves or
  marks someone. Easy to explain. Downside: a fire lit only to block a path
  pays 5, though it was good play. Cost: about 50 lines.
- **B. Falling pay:** full the first time in a battle, half the second, then
  2. Good early uses pay in full. Downsides: it is noticed only after the
  fact, and it punishes the element play Act 1 is about to teach. Cost: about
  60 lines and a saved counter.
- **C. As today.** Fire Emblem's staves and dances pay every time, and
  stalling for levels is the player's own choice. Cost: none.
- **Or describe your own.**

**Recommendation:** A. A buff always touches its user, so if he picks A or B,
ask next, on its own, when Brace counts as real. Suggested: when a buffed unit stands where an enemy
could attack it next turn, the tiles the danger zone shows in red. Class
points stay as they are unless he brings them up.

## Scope

**In:**
- The tables, the questions, and the answers with Nick's words and a worked
  example: `magic.md` (1), `progression.md` (3); the archer's in
  `progression.md` or `weapons-and-items.md`, by what he picks.
- GDD Part 5 (a spell's weight or strikes) and Part 4 (the EXP rule), through
  the `content-change` skill. A number alone needs no GDD change.
- **One** build ticket for everything picked, so that Act 1's recordings and
  bands are redone once, timed with 1444 (or 0876) if that is still open. If 1 is A it
  names the parts: a weight on attack spells in `spells.ron`, its loader and
  `SpellDef::weapon_stats`, the text of `magic.md`'s formula, the spell's
  numbers on screen (with 1723's readouts, in either order), and Chapter 3's
  boss, who gets slower.

**Out (do not do):**
- Any code or data.
- Longer bow range (it changes every map and makes enemy archers more
  dangerous); enemy casters or more Res on enemies (1444).
- What a reaction pays when it fells bystanders (1631). Either order: this
  one covers only casts that touch nobody.
- Player-side changes proposed by the bots (0533).

## Implementation steps

1. Read 0333's and 0610's Completion notes, `magic.md` (*Attack spells in
   combat*), `progression.md` (*EXP formulas*) and 1698's command.
2. Make the tables for Chapters 1 to 5, today against each option: `cargo xtask
   matchups chNN --unit poacher --set poacher.str=+1` for the archer. For what
   `--set` can't change (a spell's weight or strikes), try the change locally
   and never commit it. Check question 3's counts in `crates/bots/wins/`.
3. If the mage no longer strikes most enemies twice, or the archer is no
   longer at the bottom, drop that question and say so in the notes.
4. Ask, record, update the GDD, file the build ticket (`write-ticket`).
5. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] The three answers are recorded with Nick's words, numbers marked
      *tunable*, and the "starting rule" marks they replace are gone.
- [ ] The Completion notes hold the tables he saw, made after 0333.
- [ ] One build ticket covers what he picked, or the notes say he picked no
      change.
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the notes say only numbers changed.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build ticket names its own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
