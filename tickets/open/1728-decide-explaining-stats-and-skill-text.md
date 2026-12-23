---
id: "1728"
title: "Decide: where a player looks up a stat or short word, and how skills and arts describe themselves"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1728 — Decide: where a player looks up a stat or short word, and how skills and arts describe themselves

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

**Short words are explained nowhere.** The battle screens use about 20: Str,
Mag, Dex, Spd, Def, Res, Mov, Atk, Hit, Crit, Avo, AS, Mt, Rng, Wt, EXP, CL,
the weapon ranks' letters, and the marks `E` (equipped), `A` (active) and `P`
(passive) on Unit info. No tip or lesson
(`assets-private/content/data/tips.ron`, `lessons.ron`) defines one; most
never appear there. Two matter most: Dex, not Spd, drives hit and crit; and AS
(Spd less the gear weight that Str doesn't carry), not Spd alone, decides extra strikes. An `E`
before a weapon can also be read as a rank, since ranks are letters too. New
Game offers "not familiar" with this kind of game, so these players are
expected.

**Skill texts are right but hard to read.** They are built from the data by
`mods_text`, `timed_text`, `passive_text` and `active_text`
(`crates/ui/src/screens/battle/skills.rs`) and `art_effect_text`
(`art_list.rs`), with words from `assets/lang/en/ui.ron`:

| Text today | The rule |
| ---------- | -------- |
| `self: Def +5 Res +5` (Brace), `pins: Mov −3` (Pinning Shot) | Buffs and stances end when the user's next phase starts, an art's debuff when the target's next phase ends. 5 skills and 13 arts don't say so |
| `ally r2: +10 hit +10 avo` (Inspire) | Every ally within 2 tiles |
| `Spell: drains` (Siphon) | Heals half the HP its strikes removed |
| `follow-up ×3/2` (Flowing Cut) | Strikes after the first deal 150%; nothing if there is only one |
| `+n pierce` on a skill, `pierces` in the forecast of Line Pierce | Ignores n Def; hits the unit behind |
| `at half HP` (Fury) | At half HP **or less** |
| `after 4+ moves` (Charge) | After moving 4 or more tiles |
| `double crit` (Deadly Blow) | Doubles the chance, not the damage |
| `×2 vs Mounted` | Doubles the weapon's might, not the damage |
| `+10 crit` on a skill, `crit +30` on an art | The same thing, written two ways |

The row that shows them, in white under a menu and built from the game's own
numbers, is Nick's decision (0429; `docs/design/look-and-feel.md`,
*Descriptions in lists*). This asks only about the words in it.

## Nick input

**Decision**: one message with the `ask-nick` skill, with picture-look mockups
of each option on real frames.

**1. Where does a player look up what a stat or a short word means?**

- **A. On Unit info itself.** The cursor keys move a highlight
  over the stats, numbers, skills and marks; a small box says what the
  highlighted one is, with this unit's own sum (`Avo 14 = Spd 7 × 2`).
  Like the help on the Game Boy Advance Fire Emblems' status screen.
  Downsides: up and down show the next unit there today, which would be left
  to the Previous and Next unit keys; and the side panel shows the same words
  with no such help. Cost: about 250 lines.
- **B. A page in Guides:** every short word, its full name and one line. Like
  Civilization's Civilopedia. Cheap, but you leave what you were looking at.
  Cost: about 80 lines.
- **C. Full names where they fit** (Strength, Dexterity on Unit info), short
  ones elsewhere, nothing explained. Like Dragon Quest XI's status screen. A
  name alone doesn't say what Dexterity does. Cost: about 60 lines.
- **D. As now.**

**2. How do skills and arts describe themselves?** Show the same six in every
style: Inspire, Brace, Siphon, Flowing Cut, Pinning Shot, Charge.

- **A. Short phrases from one fixed list of words,** always who, what, how
  long: `Allies within 2: Hit +10, Avo +10, until your next phase`. Like Slay
  the Spire's cards, where one word always means one thing. Fits every box;
  still reads like notes.
- **B. Full sentences built from the data:** `Allies within 2 tiles gain 10
  Hit and 10 Avoid until your next phase.` Easiest to read for a new player.
  Downside: about twice as long, so menus get wider or take two rows. A and
  B: about 200 lines and 50 texts each.
- **C. A sentence written by hand for each,** as the GBA Fire Emblems' one-line
  help. Reads best. Downside: it goes out of step when a number changes,
  against 0429's rule, and adds about 80 texts to every language.
- **D. As now.**

**3. What marks the equipped weapon and the kind of skill?**

- **A. A small picture or shape** for each, that can't be read as a rank.
- **B. The words:** `equipped`, `active`, `passive`. Clear, but they take room.
- **C. Keep `E`, `A`, `P`,** explained by question 1's answer.

**Recommendation:** 1A plus 1B, both reading one list so each word is written
once; 2B where there is room (Unit info, the row under a menu) and 2A's
phrases where there isn't; 3A.

**Or describe your own**, for each.

**Told to him, not asked:** whichever style wins, every effect that ends says
when, different rules get different words, one rule is written one way, and
every row of the table above is fixed. The Playdate has no free button on
Unit info (left and right turn its pages, up and down change the unit), so it
gets the Guides page and never the highlight.

## Scope

**In:**
- The mockups (under `target/`, never committed: ADR-0146), the questions,
  and his answers in his words: question 1 in `docs/design/tutorial.md` or
  `look-and-feel.md`, wherever the picked screen is described, with
  `controls.md` for the highlight's keys; question 2 in `look-and-feel.md`
  (*Descriptions in lists*, its examples rewritten); question 3 in
  `look-and-feel.md`. The design index rows.
- GDD part 8 (*Descriptions*) and part 7 (*Descriptions, key caps and the objective*),
  through the `content-change` skill.
- The build tickets.

**Out (do not do):**
- Any game code or text.
- The forecast's reasons and numbers (1724); new lessons or tips and the first
  hour (1725); `spd` for attack speed in a skill's text, and texts cut on
  Unit info (1685); text size (1714); stat icons (1387); class progress on Unit
  info (1701); each spell's numbers and marks (1723); cut or missing lines
  on Unit info (1662).
- Vix's or any character's lines: the help is plain instruction, not script.

## Implementation steps

1. Read `step_info` (`screens/battle/mode.rs`) and `turn_page` (`info.rs`):
   what each key does on Unit info today. Check the table against `skills.ron`,
   `arts.ron` and
   `docs/design/combat-arts.md` (rule 7 for how long effects last).
2. Mock up question 1 on Unit info and Guides, and question 2's six texts in
   the `Skill` and `Arts` menus and on Unit info, at the real box widths. If a
   sentence doesn't fit, show how it wraps.
3. Ask; record.
4. File the build tickets with `write-ticket`: one for looking words up (with
   the marks), one for the descriptions. The second must have:
   - a test over every skill and art in the real tables that a timed effect's
     text says when it ends;
   - a test that ignoring Def and striking the unit behind use different
     words, and that no skill or art has an empty text;
   - the widths checked in the picture look, the glyph look and on the
     Playdate.
5. Add both build tickets to `blocked_by` of 0719 and 0726, so that these
   texts are translated once.

## Acceptance criteria

- [ ] `docs/design/` has an answer to each question with Nick's words quoted,
      and the six example texts in the picked style.
- [ ] The build tickets exist, list every row of the table above with its new
      wording, and carry the tests of step 4.
- [ ] 0719 and 0726 wait for them.
- [ ] The GDD matches, its Brace example included.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
