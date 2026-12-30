---
id: "1444"
title: "Act 1's battles get enemy casters, healers and powder kegs, and are balanced again"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1064"] # the Act 1 playtest plays these battles, their casters and their balance
nick_input: decision
completed:
---

# 1444 — Act 1's battles get enemy casters, healers and powder kegs, and are balanced again

## Context

This ticket changes the battles that are already built: Chapters 1–5's story
battles (`assets-private/content/battles/ch01.ron` … `ch05.ron`), their fixed
skirmishes, Act 1's random-skirmish pool (`act1_random_*.ron`) and Act 1's
two built side quests (`side_company_ledger.ron`, `side_letters_home.ron`).
Chapters 6–8's battles (0852, 0853, 0854) take their own casters, so this
ticket skips them, and so do the side quests that 1083 and 1084 build.

The element system is gone (1768, 1769), so spells are plain magic damage and
nothing here gives a unit, a tile or a battle an element.

**What the battles have today** (Amended 2026-12-22 (full audit),
[report](../../docs/research/2026-12-22-full-audit.md)):

- **No unnamed enemy casts or heals.** Of the 146 enemies placed in the
  14 built battles, one casts: Chapter 3's boss. So Res, and armor that
  gives Res, do almost nothing in Act 1. The private `characters.ron` has
  no Hound, Red, Warden or privateer caster and no enemy healer, only the
  generator's `skirmish_*` casters. The Healer AI is built
  (`ai: Healer`), and no battle uses it.
- **A battle file can't give an enemy a spell.** An enemy entry
  (`RawEnemy`, `crates/content/src/battle.rs`) has no such field. A named
  character has `personal_spells`; a generic template (`RawGeneric`,
  `crates/content/src/character.rs`) has none, so a nameless Mage knows only
  Fire (his class teaches Frost at **class** level 5, and every enemy starts
  at class level 1, whatever his level).
- **Kegs** (1443; `kegs:` in a battle file) are built, and no battle uses
  one. The screen doesn't show a lit keg's countdown yet: 1751 asks Nick how
  it should, and its build ticket comes before any keg on an Act 1 map.

**The starting point for the balance** was `main`'s Playtest run 50548287518
(2026-12-19, seeds 1–100), successes of Casual / Normal / Hardcore; ✗ is
out of band, ~ is "maybe". It was played **with** the element system that 1769
removed, so it is only a record: step 3 measures again.

| Battle | Result | Bands |
| --- | --- | --- |
| **ch01** | 43 / 38 ✗ / 41 ~ | 30–55 / 50–75 / 50–75 |
| ch02 | 43 / 45 ~ / 75 | the same |
| ch03 | 50 / 61 / 65 | the same |
| ch04 | 56 ~ / 48 ~ / 51 | the same |
| **ch05** (a hold) | 42 / 40 ✗ / 33 ✗ | 40–70 / 50–75 / 50–75 |
| aldwater | 98 / 84 / 91 | 70–100 / 70–95 / 70–95 |
| salt_road | 99 / 78 / 90 | the same |
| millhaven_road | 98 / 52 ~ / 72 | 70–100 / 55–80 / 55–80 |
| **smugglers_cove** | 96 / 49 ~ / 43 ✗ | the same |
| **act1_random_ford** | 90 / 48 ✗ / 56 ✗ | 70–100 / 70–95 / 70–95 |
| act1_random_road | 92 / 67 ~ / 88 | the same |
| act1_random_ash | 95 / 93 / 97 ~ | the same |

`ch01` is 1693's. The pool battles were measured with an army no player has;
1706 fixes that, so take their numbers from its table. **This ticket changes
the battles first, and 0876 follows:** it brings `ch03`, `aldwater`,
`ch04`, `salt_road` and `ch05` into their bands afterwards. Here those five
only have to stay winnable, with no battle blocked by CI's rule (Casual under
20%).

Take **0534** first if it is ready (the bots' army repairs its worn
weapons): it changes the army every band is measured with. Don't wait for
1474 (barricades, doors and ledges on Chapters 3 to 5's maps): whichever
lands second measures those battles again.

**What this ticket waits for:** tickets that name it in their own `blocks`
line, among them 1681, 1638 (the bots weigh kegs) and 1706 (the bots play
the real army). List them all with
`grep -l '^blocks:.*"1444"' tickets/open/*.md`. 1702 (the act's difficulty
curve) is best answered first, but this ticket doesn't wait for it.

## Nick input

**Decision, before building**: two short messages (the `ask-nick` skill):
questions 1 and 2, then question 3. Show a picture of one battle with where
the caster would stand and what he can reach. Check the game examples and the
numbers before sending.

**1. How many enemy casters?** Today one enemy in the whole act casts.
Example: in Chapter 2 a level 5 Mage with Fire does about 11 to the
armored retainer (Res 2), whom swordsmen can't hurt, and about 3 to the
party's own mage (Res 10).

- **A. One per story battle from Chapter 2, two at most from Chapter 4,
  none in Chapter 1.** He stands where he threatens whoever holds the choke
  point. Like Fire Emblem's GBA games, where a mage among soldiers is the
  one your armored knight must fear. Downside: each battle gets harder, so
  other enemies get weaker to pay for it.
- **B. Two or three per story battle.** Res matters everywhere. Downside:
  the bible keeps casters rare, and a squad of them says otherwise.
- **C. Bosses only**, about as now. Downside: Res and robes stay nearly
  useless in Act 1.
- **Or describe your own.**

*Recommendation:* A. *Cost:* about 40 lines, then data and bot runs.

**2. Are there enemy healers in Act 1?** Nick allowed "only dedicated
healers for the enemies" (0501); none is placed.

- **A. In church battles only**: one in Chapter 3 now, and later in
  Chapter 7's battles (0853, 1090). It fits the bible's rules on who may heal,
  and that enemy fights differently from the soldiers. Downside: rare.
- **B. One specialist per battle from Chapter 2**, a caster or a healer.
  Fire Emblem's enemy clerics work this way: you choose whom to reach
  first. Downside: healing drags a fight out, and soldiers with healers
  need a story reason.
- **C. None.** Downside: the healer rule and its AI stay unused.
- **Or describe your own.**

*Recommendation:* A. *Cost:* data and bot runs.

**3. Can a weapon light a powder keg?** Today only an attack spell cast at
its tile lights the fuse, and another keg's blast sets it off next; no
weapon can target it, and there is no kick (Nick, 1768). So a party
without a caster can't use a keg at all.

- **A. Any weapon hit lights the fuse.** In Divinity: Original Sin 2 and
  Baldur's Gate 3 you can attack a barrel directly. Downside: kegs go off
  more often, so they are less special.
- **B. Only bows and thrown attacks light it.** It gives the archer a job.
  Downside: one more exception to learn.
- **C. Spells only, as now.** Downside: shooting the barrel is
  the first thing many players will try.
- **Or describe your own.**

*Recommendation:* A; no EXP for it, as for barricades (0097). *Cost:* about
80 lines once 0337's "attack a tile" command exists.

Nothing after merge: verified by the bots' bands and `cargo shuyi
frame-png` pictures. What is left to judge goes in the Completion notes,
under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- The three answers, in Nick's words: 1 and 3 in `magic.md` (3 in *Powder
  kegs*), 2 in `weapons-and-items.md` beside the 0501 rule. A line
  with the answers to 1 and 2 in 0852, 0853, 0854 and 1090.
- **The casters and healers Nick's answers ask for.** A template per army
  that needs one, copied from `skirmish_mage`, with its own level and
  loadout; `personal_spells` on generic templates (`RawGeneric`,
  `GenericTemplate`) if a caster needs a spell his class doesn't teach.
  Each replaces an enemy of about the same level, so the count stays.
  Which soldiers may cast is checked against the bible's rules of magic
  (`assets-private/story/bible.md`).
- **Their art:** a map sprite and a combat picture from art we own, or a
  named wait in 0878's exception list. No new art is chosen without Nick.
- **Kegs**, where the map has a reason. At least one battle with kegs (2 to 4
  on the map), or a written reason in the Completion notes why not.
  *Candidates, only suggestions:* at the foot of the track in
  `smugglers_cove`, or at a gate the enemy holds in Chapter 4 or 5. **No keg
  before the keg build ticket that 1751 files is done** (the countdown on
  screen). If it isn't by then, leave the kegs out and file them as a ticket
  `blocked_by` it; the rest doesn't wait.
- If the answer to 3 is A or B: a build ticket (`write-ticket`),
  `blocked_by` 0337. This ticket doesn't wait for it.
- **The balance:** `ch02`, the optional skirmishes (`millhaven_road`,
  `smugglers_cove`) and the random pool in their bands (1702's targets if it
  changed them). `ch03`, `aldwater`, `ch04`, `salt_road` and `ch05` winnable
  and not blocked, their numbers in the PR for 0876. The recordings made
  again.
- The content changes through the `content-change` skill (the private
  repository's pull request and this PR's pin file), and GDD Part 3 or 5
  where its text would now be wrong.

**Out (do not do):**
- Bringing Chapter 1 back into its bands (1693), and Chapters 3 to 5 and
  their two guards (0876).
- Tuning the two side quests (0538). Run both again if a template they
  share changes, and put the new numbers in 0538.
- The bands, the success rules (`targets.ron`) and the bots' settings. A
  bot fault is fixed in the bots, with a test, never by moving a band.
- Vix's lessons and tips about kegs (1478). Battle notes wait for the writer
  (0766). If a chapter needs one to be fair, say so in the Completion notes
  and file the writing ticket.
- Which enemies hold or come (1694).
- New maps.

## Implementation steps

Expected size: about 40 production lines (the template field), then data
and bot runs. With casters, their templates and every recording it may pass
2,000 changed lines; then **split before coding**: the questions, the
template field and Chapters 1–2 here; Chapters 3–5, the skirmishes and the
pool in a new ticket (`write-ticket`), `blocked_by` this one, with
`blocks: ["1064"]`. Move the matching scope and criteria there, and point
0525's `blocked_by` and 1706's `blocks` at it if they are still open; 1478
says itself what it does with a split.

1. Read `magic.md`, `playtest-bots.md`, `docs/playtesting.md`, the
   `content-change` skill, the Completion notes of the tickets above, and
   each battle file. Ask the three questions; record the answers.
2. The template field with its loader test. Then the templates and their
   art.
3. Measure again before changing a battle: `cargo xtask playtest <battle>
   --bot all`, seeds 1–100.
4. For a battle that is out of its band, look for a bot fault first: read
   the tries that fail (`--bot normal`, `--bot hardcore`) for who falls, to
   what, on which turn, and which items were used. Write the cause down
   before changing a number.
5. Chapter by chapter, earliest first (a change moves the later armies):
   add the caster and kegs; run `cargo xtask playtest` and `cargo shuyi
   autobalance`; check seeds 1–100 and 101–200 (`--seed 101`).
6. Record the wins again (`cargo xtask bot-wins`, and the playthroughs in
   `crates/ui/tests/it/fixtures/*_winning.ron`), and put the new numbers in
   `docs/playtesting.md`.
7. `frame-png` pictures of a caster and of the kegs, cropped to the panel
   (ADR-0118); they are never committed (ADR-0146).

## Acceptance criteria

- [ ] The three answers are in the design files, and a build ticket exists
      if a weapon may light a keg.
- [ ] The casters and healers are placed as Nick answered, a table in the
      PR says which battle has which, and each has art or a named wait in
      0878's list.
- [ ] At least one battle has kegs, or the Completion notes give the reason.
- [ ] The PR has the bands before and after. `ch02`, the optional
      skirmishes and the pool are in their bands on both seed ranges, or the
      Completion notes say which lever was tried and why it stops short.
- [ ] `ch03`, `aldwater`, `ch04`, `salt_road` and `ch05` can still be won and
      none is blocked, and their new numbers are in 0876. `ch01` is where
      1693 left it.
- [ ] The winning playthroughs re-recorded and passing.
- [ ] The private repository's pull request is linked and its pin file is
      in this PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a generic template's `personal_spells` load, reach the unit in
  battle, and an unknown spell is refused.
- Content: no test fixes the number of casters: it is tuning.
- Bots: Act 1's bands.
- Integration: the winning playthroughs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
