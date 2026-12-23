---
id: "1702"
title: "Decide: Act 1's difficulty curve, and what helps an army that lost units or left some behind"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1702 — Decide: Act 1's difficulty curve, and what helps an army that lost units or left some behind

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). 1444 is about to
retune every built Act 1 battle. Three things about what it should aim at
were never asked.

**1. The act has no curve.** All five built story battles are
`difficulty: Normal`, so all aim at the same bands
(`crates/bots/targets.ron`). `main`'s Playtest run of 2026-12-19
(50548287518, seeds 1–100):

| Battle | Successes, Casual / Normal / Hardcore | Normal bot: tries with nobody lost |
| --- | --- | --- |
| ch01 | 43 / 38 / 41 | 38 |
| ch02 | 43 / 45 / 75 | 64 |
| ch03 | 50 / 61 / 65 | 74 |
| ch04 | 56 / 48 / 51 | 48 |
| ch05 (a hold) | 42 / 40 / 33 | 40 |

The first battle is as hard as the fifth. In ch01 the Casual bot loses a unit
by turn 2 in 52 of 100 tries and three or more units in 73; its wins take 17
turns (median). Nick watched a new player struggle there (0098). The tier
also sets the rewinds (`Difficulty::rewind_charges`: Easy 2, Normal 3, Hard 5,
Finale 8), so an Easy Chapter 1 would give a beginner *fewer*.

**2. Every number assumes nobody ever died.** The armies the bots bring to
Chapters 2–5 come from recorded wins that lose nobody
(`crates/bots/src/record.rs`, `record`) with every rewind unused
(`docs/playtesting.md`, *The army*). In the same run the Normal bot lost
someone in 49 of its 87 ch01 wins, 15 of 66 in ch02, 16 of 77 in ch03 and 33
of 81 in ch04. Multiplied together with the two guard skirmishes, about 1 such
player in 9 reaches Chapter 5 with everyone. In Classic a dead unit leaves only its gear
(`Campaign::lose`); no document says what a thinned army gets. Nobody knows
whether Chapter 4 can be won two units short.

**3. Units that fall behind stay behind.** 0081 made EXP steeper partly so
that others catch up (`progression.md`). Median arrival levels in that run:

| | Lead | Rue | Tamsin | Hollis | Aske | Joss | Maud |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ch03 | 6 | 6 | 6 | 5 | 3 | 3 | 2 |
| ch04 | 11 | 11 | 8 | 7 | 5 | 3 | 3 |

A heal pays a flat 24 EXP whatever the levels (`HEAL_EXP`).

**How far to trust this.** The bots never rewind, their armies lean on the
lead, and nothing has been compared with real players yet (0508). They stand
in for people only roughly. Say so to Nick. Balance work lands often, so
measure again on the day you ask.

1444 doesn't wait for this: it goes ahead on today's rules, and follows the
answer if that comes first.

## Nick input

**Decision** (the `ask-nick` skill), two messages. Show the tables as small
charts, with that day's numbers. Check every game example before sending. 0098
(a mode easier than Casual) also asks about rewinds: if it is answered, read it
first; if not, say in question 3 that such a mode may change the count again.

### Message 1

**Question 1. What shape is the act?**

- **A. Flat**, as now: every story battle equally tight; new rules are the
  only ramp. No cost. The first battle stays as hard as the later ones.
- **B. A ramp:** Chapter 1 Easy (Casual 45–70%, Normal and Hardcore 65–90%),
  2–5 Normal, 6–7 Normal or Hard, 8 Finale. Like Fire Emblem: The Blazing
  Blade, whose opening chapters are gentle. Players learn first; veterans may
  find Chapter 1 slow.
- **C. A sawtooth:** harder at the battles that end a stretch, easier right
  after and when a new idea arrives (for example Easy, Normal, Hard, Normal,
  Hard…). The best rhythm, but the most tuning, and a chapter easier than
  the one before can feel like a mistake.
- **Or describe your own.**

*Recommendation:* B. *Cost:* tier values in the battle files, then 1444's
tuning, which happens anyway.

**Question 2. Does Chapter 1 get softer first turns?** (Fits any shape.)

- **A. No:** the whole battle moves together.
- **B. Yes:** fewer or later enemies near the start in turns 1–2, the end as
  hard as its tier says. The learning turns are safe and the fight still
  peaks. Hardcore players get two quiet turns.
- **Or describe your own.**

*Recommendation:* B. *Cost:* data only, with bot runs in 1444.

**Question 3. Do rewinds stay tied to the tier?**

- **A. Yes:** an easier map gives fewer. An Easy Chapter 1 gives 2, not 3.
- **B. The tier, but a battle may set its own number**, so Chapter 1 keeps 3.
  *Cost:* about 20 lines (an optional field in the battle file).
- **C. The count follows the campaign, not the map**, growing as you go, like
  Three Houses' Divine Pulse. Replaces his table of 2 / 3 / 5 / 8.
- **Or describe your own.**

*Recommendation:* B.

### Message 2, with the short-army report (step 2)

**Question 4. What does a Classic army that lost units get?** Example: two
units died in Chapter 2, so two places on Chapter 4's map stand empty.

- **A. Nothing.** Losses hurt; Preparations already lets you switch to
  Casual. No cost. A bad battle can make every later one worse.
- **B. Plain replacements:** a generic soldier, a little under the army's
  level, fills an empty place at Preparations; no story, no supports. Like
  Fire Emblem: Shadow Dragon (DS), which gives a shrunken army generic units.
  Softens death a little. *Cost:* about 250 lines.
- **C. Hires:** pay gold for a generic in a town, like Final Fantasy
  Tactics. Your choice and a use for gold, but one more screen, and full
  armies would hire too unless it is limited. *Cost:* about 400 lines.
- **D. A pointer to optional recruits:** the world map marks where one is when
  the army is short. No faceless units, but Act 1 has few of them. *Cost:*
  about 60 lines, then content.
- **Or describe your own.**

*Recommendation:* B if the report shows a clear drop two units short, else A.

**Question 5. Do units far behind earn EXP faster?**

- **A. No:** random skirmishes are the way to catch up, as in The Sacred
  Stones. No cost; it takes time the player may not want to spend.
- **B. A bonus for being behind:** a unit 3 or more levels under the army's
  median earns half as much again until it closes the gap. Later Pokémon
  games also pay under-leveled Pokémon more. Needs no screen, but must be
  shown on the EXP bar or nobody will know. *Cost:* about 50 lines.
- **C. Training between story battles:** one unit below the army's average
  gains up to a level. Like Fire Emblem Engage's Arena. A choice to make, but
  a new screen and a chore. *Cost:* about 250 lines.
- **Or describe your own.**

*Recommendation:* B, for heals too. All numbers are *tunable*.

## Scope

**In:**
- Fresh numbers, the short-army report, the questions.
- The answers, in Nick's words and as rules: targets and tiers per chapter in
  `docs/design/playtest-bots.md`; rewinds and lost units in
  `death-and-difficulty.md`; catching up in `progression.md`.
- 1444 updated with the tier of each chapter. It leaves Chapter 1's bands to
  1693 today: if Chapter 1's tier or opening changes, put that work in 1444's
  scope and take the line out of its *Out* list. 0852, 0853 and 0854 get their
  tiers. 0512 and 1744 play campaigns that already carry their dead: tell them
  what an answer adds to such a run (replacements, a catch-up rule).
- Build tickets (`write-ticket`) for whatever needs code.
- GDD Parts 3 (rewinds, map tiers, lost units), 4 (EXP) and 6 (targets), and
  Part 1, which repeats the rewind counts, where their text would now be
  wrong, by the `content-change` skill.

**Out (do not do):**
- Game code, or changing any battle or tier (1444 and the build tickets).
- A mode easier than Casual (0098); Ironman and a Hard mode (0049).
- How bosses fight (1697), which enemies come at you (1694).
- 1693 (Chapter 1 back in today's bands): either order. If it is still open
  and Chapter 1's tier changes, put the new target in it.

## Implementation steps

1. Run `cargo xtask playtest <battle> --bot all` for ch01–ch05 (or read the
   latest full Playtest run on `main`) and rebuild the tables.
2. **The short-army report:** an option of the playtest (`--missing N`) that
   takes N units, never a lord, out of every army line `stage`
   (`crates/tools/src/playtest.rs`) builds, turning through the units from line
   to line. Filter `BattleSetup::units` (players without `Unit::is_lord`) of
   the Classic and the Casual army alike; the report's army lines then show
   who is missing. Leave `stage`'s other callers (autobalance) as they are.
   Expected size: about 60 production lines, 150 with tests. 1706 changes
   `stage` too (either order). If 1747 has deleted `cargo xtask playtest`,
   offer it through `Trpg::playtest_plan` instead (for example a stage named
   `ch04-missing-2`) and read the commands here that way. Run ch03–ch05 with 1 and 2
   missing and set the results beside the full army's. The option stays, with
   a paragraph in `docs/playtesting.md`.
3. Ask message 1, then message 2.
4. Record, update the tickets named above, file the build tickets. A build
   that changes EXP moves every army, so it goes before 1444 if that is still
   open. If question 4 needs more rounds, move it alone to a new decision
   ticket and record the rest.
5. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `playtest-bots.md` gives each Act 1 chapter its tier and says the act's
      shape; `death-and-difficulty.md` and `progression.md` hold the other
      answers, Nick's words quoted and numbers marked *tunable*.
- [ ] `cargo xtask playtest ch04 --missing 2` (or 1747's form of it) works, and
      the results for ch03–ch05 with 1 and 2 missing are in the PR.
- [ ] 1444, 0852, 0853, 0854 and 0512 match the answers, and every "yes" that
      needs code has a build ticket.
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the PR says why their text is still right.
- [ ] `cargo xtask ticket-lint` and all gates in the `run-gates` skill pass.

## Tests required

- Unit: `--missing N` removes N units, never a lord, from every line's
  Classic and Casual army alike, and `--missing 0` changes nothing.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
