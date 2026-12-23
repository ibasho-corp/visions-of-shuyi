---
id: "0098"
title: "Decide: a mode easier than Casual for players new to games"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"] # 0880 and 0536 build the mode, and both block the playtest
nick_input: decision
completed:
---

# 0098 — Decide: a mode easier than Casual for players new to games

## Context

Nick (2026-11-22), after watching a new player play Chapter 1:

> "Probably should have a difficulty even below Casual since [the new player] who
> is barely a gamer struggled w it. This would need a new bot profile to
> pair I suppose."

What exists (`docs/design/death-and-difficulty.md`, "One difficulty,
tuned well", around line 234):

- **Game mode** (`GameMode`, `crates/core/src/campaign.rs`): Classic (a
  fallen unit dies) and Casual (a fallen unit retreats and is back next
  battle at full HP). The lead falling is a game over in both. The only
  switch is Classic → Casual at Preparations. Ironman is decided as a
  third mode, still open (0049).
- **Map tier** (`Difficulty`: Easy, Normal, Hard, Finale) sets only the
  rewind charges (2, 3, 5, 8); Chapter 1 is Normal.
- There is no difficulty picker; harder modes may come later.
- Bot personas (`crates/bots/personas.ron`, `docs/design/playtest-bots.md`):
  casual (Casual mode, only needs to win), normal, hardcore; bands per
  tier in `crates/bots/targets.ron` (Normal tier: casual wins 30–55%).
  So the casual bot, by design, loses about half its Chapter 1 runs.
- Each rewind charge left unused pays each unit that fought 7% of a level
  (`UNUSED_CHARGE_PERCENT`, `campaign.rs`), so more rewinds are also more
  EXP.
- Game Over offers Rewind (while a charge is left), `Retry Battle` and
  `Title` (`crates/ui/src/screens/game_over.rs`). It never says that an
  easier mode exists.

**What beats the casual bot in Chapter 1** (`main`'s Playtest run
50548287518, 2026-12-19, 100 tries): 43 wins, 47 defeats and 10 tries still
going at the 60-turn cap. **All 47 defeats are the lead's fall.** 73 tries
lose three or more units, and in 52 somebody has fallen by turn 2. So
bringing back the other units alone would not fix a lost run: the lead's
fall is what ends it.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the numbers above, a measurement before asking, the questions about the
shape, Game Over and the rewinds, Chapter 1's missing switch, and delves.

Related:
- 0927: a Classic player of the Chapter 1 demo can't reach Preparations to
  switch to Casual. Question 4 is asked with it.
- 0860: the New Game menu shows the same mode picker; either order. A new
  mode is one more entry there.
- 0049 (Ironman): its rule for switching modes must fit the same ladder.

## Nick input

**Decision** (`ask-nick`, worded as player situations with an example),
in three messages. Check each game before citing it.

**Before them, the table.** Play throwaway variants with the Casual bot, 100
tries each on Chapters 1, 2 and 5, beside today's numbers:

| Variant | What changes |
| --- | --- |
| The lead retreats | At 0 HP the lead leaves the map like anyone else in Casual; the battle goes on |
| The lead returns | At 0 HP the lead is back the next turn |
| Weaker enemies | Every enemy's Str and Mag 2 lower, and again 3 lower |
| Fewer enemies | Two fewer at the start |
| Tougher party | The party's max HP 20% higher |

Show wins, units fallen (median) and turns (median) in one table. Tell Nick
that bots never rewind, so option C can't be measured this way, and that the
Casual bot isn't a newcomer: the numbers rank the options, they don't say
how a person will do.

### Message 1

**1. What is the shape?**

- **A. One ladder of modes**: the new mode, Casual, Classic, and Ironman
  later (0049). One question at New Game. Downside: a player who wants
  weaker enemies but real deaths has no step for it, and harder enemies
  later need more steps.
- **B. Two settings**: what a fall does, and how strong enemies are. Fire
  Emblem Awakening and Three Houses ask these separately. Downside: two
  questions before a new player has seen a battle. New Game's menu (0860)
  could hold both.
- **Or describe your own.**

*Recommendation:* B, with the plainest pair already picked for someone who
says they are new.

**2. What does the easier setting change?** Options to combine, with the
table:

- **A. Fallen units come back next turn** (Fire Emblem Fates' Phoenix
  mode), the lead too, so no game over except the objective failing.
  Without the lead it helps little (above). Downside: a fall means nothing.
- **B. Weaker enemies**: lower enemy stats or fewer enemies (Fire Emblem
  Awakening's Normal against Hard; XCOM 2's Rookie). Downside: another set
  of numbers to keep right in every battle.
- **C. More rewinds**, or rewinds without limit. Downside: it doesn't help
  a player who doesn't see which move was the mistake. The bots never
  rewind, so its effect is judged by playing, not by question 7's band.
- **D. Help in battle**: units heal a little each turn, or the forecast
  marks risky moves (an enemy that can kill this unit). Downside: the most
  to build.
- **E. Your own.**

*Recommendation:* from the table, whichever lifts Chapter 1 most for the
least change; say which and why.

**3. Its name, and where it is picked** (New Game, Preparations, Options),
and whether a player can switch up or down during the game. Today the only
switch is Classic to Casual, at Preparations, never in the middle of a
battle.

If fallen units still come back only after the battle, ask with it: does a
unit that falls in a **delve** wait for the next Way Out floor, as in Casual
(`docs/design/delves.md`, *Falling in Classic and Casual*), or come back
sooner?

### Message 2

**4. Can a player step down where there is no Preparations screen,** such as
Chapter 1 and the demo? The new player this ticket is about was playing
Chapter 1. Ask it together with 0927, whose options (say up front that
the mode is final, or allow the switch before the first action) hold for the
easier mode too, and write the answer into both tickets.

**5. Does Game Over offer it** to a player who keeps losing the same battle?

- **A. Never**: it is in the menus. Like Celeste's Assist Mode, a setting
  the player turns on themself. Downside: a struggling player may never
  learn of it.
- **B. Once per battle, after two defeats**: one neutral line and a choice.
  Yes restarts the battle with it, so nothing changes in the middle of a
  battle. Super Mario 3D Land offers help after repeated losses in a level.
  Downside: some players take the offer as an insult.
- **C. Always listed** beside `Retry Battle`. Downside: it tempts players
  who only wanted another try.
- **Or describe your own.**

*Recommendation:* B.

**6. Rewinds in the easier setting:** how many charges on each map tier
(2, 3, 5, 8 today, so an *Easy* map gives the fewest), and whether unused
ones still pay EXP. If they do, more charges also mean faster levels; if
they don't, a player who never rewinds levels a little slower than in
Casual. *Recommendation:* at least 5 on every tier, with the bonus paid for
no more charges than Casual gives.

### Message 3

**7. The band the new bot should hit** (for example "a bot that plays like a
newcomer wins Chapter 1 at least 80% of the time"). It measures only what
the bots can see: if the answer is more rewinds alone, there is no band to
set.

Answers go to `docs/design/death-and-difficulty.md`,
`docs/design/playtest-bots.md` and, for a fall in a delve,
`docs/design/delves.md`.

## Scope

**In:** the variants' table, the questions, the answers recorded, the GDD's
lines that call the mode an open question, 0880, 0536 and 0927 adjusted.

**Out (do not do):** code that is committed (the variants are thrown away);
Chapter 1's own bands (1693) and the act's difficulty curve (1702). Either
order with both: measure on the day you ask, and say in the message if
1702 has changed Chapter 1's tier. New Game's menu is 0860's.

## Implementation steps

1. Read the design docs above, Chapter 1's numbers in `docs/playtesting.md`
   (*After 0528*: Casual won 46 and 40 of 100), and the last Playtest run on
   `main` (the summary of its `playtest` job) for today's.
2. Make the variants in a throwaway branch. Change the battle after the
   bots' army is made (`stage`, `crates/tools/src/playtest.rs`), not the
   data files: Chapters 2 and 5 bring the army of recorded wins, and a
   changed enemy can break those recordings. The lead's two variants are in
   `judge` (`crates/core/src/battle.rs`) and where a fallen unit is removed.
   Run `cargo xtask playtest <battle> --bot casual`.
3. Ask with `ask-nick`, the three messages; record; throw the branch away.
   In the GDD (`assets-private/gdd/parts/01-vision.md` and
   `03-battle-rules.md`, through the `content-change` skill), replace "under
   consideration" and the open question with what was decided, marked as not
   built yet; 0880 describes the mode once it is built.
4. Adjust 0880 (a mode or a second setting, Game Over's offer if any, the
   rewinds, a fallen unit in a delve) and 0536 (the band), and write question
   4's answer into 0927.

## Acceptance criteria

- [ ] The table (wins, units fallen, turns; each variant on Chapters 1, 2
      and 5) was shown to Nick with the two warnings about bots, and is in
      the Completion notes.
- [ ] The design docs say the shape (one ladder or two settings), what the
      easier setting changes, its name, where it's picked and switched,
      including where there is no Preparations screen, when a unit that
      fell in a delve is back, what Game Over offers, its rewind charges and
      the unused-rewind EXP, and the new bot's band.
- [ ] The GDD no longer calls the mode an open question
      (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] 0880, 0536 and 0927 match; no variant is committed.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a design document).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
