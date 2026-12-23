---
id: "0870"
title: "Joss a little weaker"
type: tuning
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0333"]
blocks: ["1064"] # Nick found him too strong in his last play; the playtest should judge the answer
nick_input: decision
completed:
---

# 0870 — Joss a little weaker

## Context

Nick played the Act 1 build (Chapters 1 to 4) on 2026-11-08:

> "Joss is tuned to be a bit too strong"

Joss Pellam (`defector`, `assets-private/content/data/characters.ron`, set by
0848): Swordsman, level 3, talent Dex, base `(21, 6, 0, 9, 9, 4, 2)` (HP,
Str, Mag, Dex, Spd, Def, Res), Sword D, Iron Sword (Mt 5, Hit 90, Wt 2)
and Leather Vest (+2 Def, +2 Res, Wt 1). He joins in the scene after
Chapter 2 and first fights in Chapter 3.

Swordsman class (`classes.ron`): Mov 5, base `(18, 5, 0, 7, 8, 3, 1)`,
growths `(70, 40, 10, 55, 60, 25, 20)`, active Keen Edge (+30 hit, +10
crit on a sword attack, costs 3 durability, `skills.ron`). Its passive,
Sword Focus 1 (+10 crit), comes only from **mastering** the class, so he
joins without it: his plain crit is about 3%. Swords' follow-ups deal ×6/5.
His growths are the class's plus 20 on Dex (his talent): a unit has no
growths of its own (`progression::growth`), so "his Spd growth 60 → 55"
isn't a data change today; only his base, level, talent or kit are.

Since 1441 he carries **Wind**: his Combat Arts strike with it and a Wind
hit on him does half. His plain attacks stay neutral (`magic.md`, *Who
carries one*), so the tables below don't change with it.

**The enemies have changed since Nick played.** Chapter 4's unnamed
Hounds went from level 7 to 9 two days later (0529). Chapter 3's did not
change. By hand from today's data, before 0333 (step 2 redoes this), Joss
at his joining level 3, attack speed 7, plain attacks, no terrain:

| Enemy (level) | Its attack speed | He doubles it | His damage a hit | It doubles him |
| --- | --- | --- | --- | --- |
| Guards (Ch 3: 6 / Ch 4: 9) | −3 / −2 | yes | 0 / 0 | no |
| Raiders | 0 / 2 | yes | 6 / 5 | no |
| Riders | 4 / 5 | no | 5 / 4 | no |
| Archers | 5 / 6 | no | 7 / 6 | no |
| Swordsmen | 10 / 11 | no | 7 / 6 | no / yes |

He doubles 5 of Chapter 3's 14 enemies and 5 of Chapter 4's 16 (the
guards and the raiders), and can't hurt the 3 guards of either with a
plain attack.

The bots deal a median of 2 HP a try with him in both chapters
(`docs/playtesting.md`), but they barely use him, so that says nothing
about how strong he is in a person's hands. It does **not** prove him
weak; only Nick has played him.

His role (`assets-private/story/characters/defector.md`): "a level behind
where the party will be" (`characters.ron`'s comment).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): Sword Focus and the enemy
levels corrected, the table, his element and option G added, runs after
0333, no bot runs before the answer, the chapters' bands left to 0876.

**0876 first is best, but not required.** It brings Chapters 3 to 5 into
their bands. This ticket only checks that Joss's change pushes no battle
out of a band it was in.

**Either order with 0079:** one of 0079's options gives Joss the axe
as a Raider. If 0079 is done and picked that, tune him in his new class
and keep the same one notch; if not, tune the Swordsman as below and
0332 re-checks him if he changes class.

## Nick input

**Decision (tuning)**, with the `ask-nick` skill, as 0864 is asked. Tell
him first, in plain words, that Chapter 4's enemies have gone up two
levels since he played (Chapter 3's haven't) and that spears and bows now
get through armor (0333). Then show one table for today and one per
option, worked out from the rules: against each Chapter 3 and 4 enemy
(named ones too), whether he doubles it and it doubles him, and his hit,
crit and damage. Don't run the bots for this: they barely use him, so
their win rates can't tell the options apart. Ask whether he still feels Joss is too strong. A and G are offered
on equal terms:

- A. **Spd 9 → 8** (the class's own base): attack speed down 1, so he
  has 2 less Avoid. The one-notch pick if Nick still feels it. At level 3
  he doubles the same enemies, but Chapter 3's swordsmen now double him;
  by level 9 it shows more (he would double 9 of Chapter 4's 15 Hounds
  instead of 13).
- B. **Str 6 → 5**: every hit 1 less (his hits are 4 to 7 today, so
  about a fifth), doubling unchanged.
- C. **Dex 9 → 8**: hit −2 (crit is Dex / 2, so 4 either way). **No
  visible effect at his joining level**; a little later on.
- D. **His talent Dex → another stat** (HP or Def): the same at first,
  less as he levels (his Dex growth 75 → 55).
- E. **One level lower** (3 → 2), with his base kept: smaller numbers in
  Chapter 3, but more EXP per fight (the gap, `progression.md`); probably
  a swing, not a notch, say so.
- F. Combinations, or describe your own.
- G. **Leave him, and judge again in the Act 1 playtest** (1064): the
  enemies may already have caught up. Downside: if he is still too
  strong, Nick meets it once more in the playtest. If he picks this, no
  data changes: the ticket closes with a line on 1064's checklist ("Joss:
  still a bit too strong?").

Keep "a bit" in mind: one notch (Nick, *nudges, not swings*), not a
return to an ordinary swordsman.

## Scope

**In:**
- The tables, the question, the answer, recorded in his sheet
  (`assets-private/story/characters/defector.md`, *Role and class*:
  "Level, stats and talent: 0848" gains the answer and why) and in
  `docs/playtesting.md` with the picked option's bot numbers.
- Under A to F: the data change in `characters.ron` (or `classes.ron` /
  `items.ron` only if Nick picks a change for every Swordsman or every
  Iron Sword), through the `content-change` skill.
- The bots **once, on the picked option**, on the battles from Chapter 3
  on (`cargo xtask playtest <battle> --bot all` for `ch03`, `aldwater`,
  `ch04`, `salt_road` and `ch05`; seeds 1–100), against `main`'s latest
  Playtest run in CI, which has the same seeds. Then the
  recorded playthroughs recorded again on purpose if they move (each
  winnable test's header, `crates/ui/tests/it/ch03_winnable.rs`,
  `ch04_winnable.rs`; the bots' lines with `cargo xtask bot-wins`).
- Under G: the line on 1064's checklist, and nothing else.

**Out (do not do):**
- Per-unit growths (a new rule; only if Nick asks for one, then its own
  ticket).
- Bringing Chapters 3 to 5 into their bands: **0876**'s. Report how far
  this change moved them. If it pushes a battle out of a band it was in,
  the retune goes to 0876 if that is still open (add the numbers to it);
  if not, file a ticket (`write-ticket`).
- The EXP rules (0610, done: the bots' numbers already include it).
- Tamsin (0864) and the lead (0846).

## Implementation steps

1. Read 0848's and 0864's tickets, `combat.rs` (*Attack speed and number
   of strikes*: `burden`, `AS`, `strikes`), `stats-and-combat.md`, and
   the Chapter 3 and 4 battle files for the enemies he meets.
2. Work out the tables with 0333's minimums in (today, and after each
   option); if 1698 is done, its matchup table does this. No bot runs
   before the answer.
3. Ask Nick; record the answer.
4. Make the data change, if any; run the bots once on it; re-record the
   playthroughs that moved.

## Acceptance criteria

- [ ] Nick's pick is recorded in Joss's sheet and `docs/playtesting.md`
      with the tables.
- [ ] Joss's data is what he picked (the content tests pass); under G it is
      unchanged and 1064's checklist has the line.
- [ ] Under A to F, the PR has the five battles' bot numbers beside
      `main`'s, and no battle leaves a band it was in before the change, or
      its retune is handed to 0876 (or a new ticket). None is retuned here.
- [ ] No game system changes, so no GDD part does (AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the winnable tests of Chapters 3 and 4.
- The bots' playtest run on the picked option (reported in the PR).

## Completion notes

*(Filled in by the session that completes the ticket.)*
