---
id: "1444"
title: "Act 1's battles bring the elements in, a chapter at a time"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1091", "1439", "1440", "1441", "1442", "1477", "1749"]
blocks: ["1064"] # Nick (0085): the elements start in Chapter 1, so the Act 1 playtest plays them
nick_input: decision
completed:
---

# 1444 — Act 1's battles bring the elements in, a chapter at a time

## Context

0085 (2026-12-01, `docs/design/magic.md`, *Element states on tiles* →
*Where it starts*) put the element system into Act 1 **from Chapter 1**,
growing chapter by chapter (Nick):

> "can start at ch1 but slowly ramp up interactions... so ch1 is mostly
> fire + water and maybe oil / ch2 can have one new element and all
> interactions that come with it, / ch3 one more new one, / ch4 is open
> map so it can then have different ones per skirmish and such... / lets
> not get too attached to current act 1 "fully balanced" bc we've gotten
> ahead of the writing so its time to invest in gameplay"

1091, 1439, 1440, 1441 and 1477 build the system. 1442 (2026-12-11,
`magic.md`, *Who carries which element*) decided the rest: Chapter 1
has Fire, Water and Oil, Chapter 2 adds **Wind**, Chapter 3 **Ice**,
and **Lightning** comes in some of Chapter 4's battles, with a table of
Chapter 4's battles one by one (the agent's starting set: this ticket
may move one for balance, and says so). Named characters and bosses
carry an element (the cast and boss tables there); generic enemies
carry none. Enemies carry no consumables (0501), so an enemy's element
comes from a boss's arts, a caster's spells and the tiles the battle
starts with. The party gets a chapter's new element from the flasks the
shop sells from that chapter (1477) before a recruit brings it. This
ticket puts it into the battles that are already built: Chapters 1–5's story battles
(`assets-private/content/battles/ch01.ron` … `ch05.ron`), their fixed
skirmishes and Act 1's random-skirmish pool (`act1_random_*.ron`), and
rebalances them with the bots. It also covers Act 1's two built side
quests (`side_company_ledger.ron`, `side_letters_home.ron`). Chapters 6–8's
battles (0852, 0853, 0854) take their own elements, so this ticket skips
them, and so do the side quests that 1083 and 1084 build, their named
bosses' elements included.

**What the battles have today** (Amended 2026-12-22 (full audit): the
points below, the questions, and the order with 0876;
[report](../../docs/research/2026-12-22-full-audit.md)):

- **The lead's choices.** A battle file names its elements,
  `elements: [Fire, Water, Oil]` (1441; all six if left out). 1749 fills
  in all 14 built battles, with the content test that checks them (1681 may
  do `ch01` to `ch03` first).
- **Two named bosses have no element**, though `magic.md` (*Who carries
  which element*) gives every named boss one: `paymaster`
  (`side_company_ledger`) and `privateer` (`side_letters_home`) in the
  private `characters.ron`. The bosses without a name (`hound_officer`,
  `patrol_leader`) need none.
- **No unnamed enemy casts or heals.** Of the 146 enemies placed in the
  14 built battles, one casts: Chapter 3's boss. So Res, and armor that
  gives Res, do almost nothing in Act 1. The private `characters.ron` has
  no Hound, Red, Warden or privateer caster and no enemy healer, only the
  generator's `skirmish_*` casters. The Healer AI is built
  (`ai: Healer`), and no battle uses it.
- **A battle file can't give an enemy a spell**, though `magic.md` says it
  can. An enemy entry (`RawEnemy`, `crates/content/src/battle.rs`) has no
  such field. A named character has `personal_spells`; a generic template
  (`RawGeneric`, `crates/content/src/character.rs`) has none, so a
  nameless Mage knows only Fire (his class teaches Frost at **class**
  level 5, and every enemy starts at class level 1, whatever his level). Gust,
  Tide, Thunder and Slick exist in `spells.ron`, and no class teaches them.
- **Kegs and starting tile states** (1443, 1091; `kegs:` and `states:` in
  a battle file) are built, and no battle uses either. The screen doesn't
  show a lit keg's countdown yet: 1751 asks Nick how it should, and its
  build ticket comes before any keg on an Act 1 map.

**The starting point for the balance.** `main`'s Playtest run 50548287518
(2026-12-19, seeds 1–100), successes of Casual / Normal / Hardcore; ✗ is
out of band, ~ is "maybe":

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

The four in bold are out of band. `ch01` is 1693's to bring back. The pool
battles were measured with an army no player has; 1706 fixes that, so take
their numbers from its table. 0876 (Chapters 3 to 5 back in their bands)
has older numbers: `ch03`, `aldwater` and `salt_road` are back in band by
themselves, and tuning the rest before this ticket would be thrown away
here. **So this ticket changes the battles first, and 0876 follows:** it
brings `ch03`, `aldwater`, `ch04`, `salt_road` and `ch05` into their bands
afterwards. Here those five only have to stay winnable, with no battle
blocked by CI's rule (Casual under 20%).

Take **0534** first if it is ready (the bots' army repairs its worn
weapons): it changes the army every band is measured with. Don't wait for
1474 (barricades, doors and ledges on Chapters 3 to 5's maps): whichever
lands second measures those battles again.

**What this ticket waits for** besides `blocked_by`: tickets that name it
in their own `blocks` line, among them 1681, 1682 (reactions in the
forecast and the AI's score), 1692 (the gaps in the element
rules), 1638 (the bots weigh tile casts and kegs) and 1706 (the bots play
the real army). List them all with
`grep -l '^blocks:.*"1444"' tickets/open/*.md`. 1702 (the act's difficulty
curve) is best answered first, but this ticket doesn't wait for it.

## Nick input

**Decision, before building**: two short messages (the `ask-nick` skill):
question 1 with its follow-up on Wind and question 2, then question 3. Show a
picture of one battle with where the caster would stand and what he can reach.
Check the game examples and the numbers before sending.

**1. How many enemy casters?** Today one enemy in the whole act casts.
Example: in Chapter 2 a level 5 Mage with Gust does about 9 to the
armored retainer (Res 2), whom swordsmen can't hurt, and about 1 to the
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

Ask with it: **who casts Wind in Chapter 2?** `magic.md` plans Hounds with
a Wind spell, but the bible's rules on who may swear which vow don't give
soldiers that one (`assets-private/story/bible.md`; `magic.md`, *The new
vows*). Either the Chapter 2 caster uses **Fire** and Wind comes from the
boss's arts and the shop's flasks (recommended: both texts stay true), or he uses **Wind**
and the writer explains him later (0766). Read 1692's answer first: its
question on enemies who use the ground may already want a Wind caster.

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

**3. Can a weapon set off a powder keg?** Today a kick or a spell cast at
its tile lights the fuse, and fire or another blast sets it off at once; no
weapon can target it. That was Claude's reading of "first hit" (`magic.md`, *Powder kegs*); Nick was never asked. In
Chapter 1's party the archer can't shoot one.

- **A. Any weapon hit lights the fuse.** In Divinity: Original Sin 2 and
  Baldur's Gate 3 you can attack a barrel directly. Downside: kegs go off
  more often, so the kick matters less.
- **B. Only bows and thrown attacks light it.** It gives the archer a job,
  and melee still kicks. Downside: one more exception to learn.
- **C. Spells and kicks only, as now.** Downside: shooting the barrel is
  the first thing many players will try.
- **Or describe your own.**

*Recommendation:* A; no EXP for it, as for barricades (0097). *Cost:* about
80 lines once 0337's "attack a tile" command exists.

Nothing after merge: verified by the bots' bands and `cargo shuyi
frame-png` pictures. How each chapter's elements play goes in the
Completion notes, under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- The three answers, in Nick's words: 1 and 3 in `magic.md` (*Who carries
  which element*, *Powder kegs*), 2 in `weapons-and-items.md` beside the
  0501 rule. Correct `magic.md`'s "as it can give spells today". A line
  with the answers to 1 and 2 in 0852, 0853, 0854 and 1090.
- **The elements of each battle**, by 1442's ramp and Chapter 4 tables. The
  lists are 1749's; change one here only when a battle's elements move for
  balance, with 1749's test and `magic.md`'s table. The two side quests are
  covered too: *The Company Ledger* opens in Chapter 4, where Lightning
  arrives, and *Letters Home* after Chapter 5, so 1749 gives both all six.
- **An element for `paymaster` and `privateer`:** the agent's starting
  assignment, listed in the PR for Nick to veto, with a row each in
  `magic.md`'s boss table and in GDD part 5. Optional, and flagged in the PR
  as going past the rule: one for the named enemies who aren't bosses
  (`red_veteran`, `hound_sergeant`).
- **The casters and healers Nick's answers ask for.** A template per army
  that needs one, copied from `skirmish_mage`, with its own level and
  loadout; `personal_spells` on generic templates (`RawGeneric`,
  `GenericTemplate`) if a caster needs a spell his class doesn't teach.
  Each replaces an enemy of about the same level, so the count stays.
  Which soldiers may cast is checked against the bible's rules of magic
  (`assets-private/story/bible.md`).
- **Their art:** a map sprite and a combat picture from art we own, or a
  named wait in 0878's exception list. No new art is chosen without Nick.
- **Starting tile states and kegs**, where the map has a reason. At least
  one battle with kegs (2 to 4 on the map) and one with starting states,
  or a written reason in the Completion notes why not. *Candidates, only
  suggestions:* kegs at the foot of the track in `smugglers_cove`, or at a
  gate the enemy holds in Chapter 4 or 5; oil by the huts in
  `smugglers_cove`; wet ground beside the river in `aldwater`. **No keg
  before the keg build ticket that 1751 files is done** (the countdown on
  screen). If it isn't by then, leave the kegs out and file them as a ticket
  `blocked_by` it; the rest doesn't wait.
- If the answer to 3 is A or B: a build ticket (`write-ticket`),
  `blocked_by` 0337. This ticket doesn't wait for it; kegs work with
  spells and kicks meanwhile.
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
  their two guards (0876). A starting state added to Chapter 1 must leave its bands as 1693
  left them; if 1693 is still open, add none there.
- Tuning the two side quests (0538). Run both again after their bosses get
  an element or a template they share changes, and put the new numbers in
  0538.
- The bands, the success rules (`targets.ron`) and the bots' settings. A
  bot fault is fixed in the bots, with a test, never by moving a band.
- Vix's lessons and tips about the elements and kegs (1478). Battle notes
  about reactions wait for the writer (0766). If a chapter needs one to be
  fair, say so in the Completion notes and file the writing ticket.
- Enemies who use the ground on purpose (1692) and which enemies hold or
  come (1694).
- New maps (a battle that needs new terrain for its element gets a
  ticket of its own).

## Implementation steps

Expected size: about 40 production lines (the template field), then data
and bot runs. With casters, their templates and every recording it passes
2,000 changed lines, so **split before coding**: the questions, the
template field and Chapters 1–2 here; Chapters 3–5, the skirmishes and the
pool in a new ticket (`write-ticket`), `blocked_by` this one, with
`blocks: ["1064"]`. Move the matching scope and criteria there, and point
0525's `blocked_by` and 1706's `blocks` at it if they are still open; 1478
says itself what it does with a split.

1. Read `magic.md` (*Element states on tiles*, *Who carries which
   element*), `playtest-bots.md`, `docs/playtesting.md`, the
   `content-change` skill, the Completion notes of the tickets above, and
   each battle file.
2. Ask the three questions; record the answers.
3. The template field with its loader test. Then the templates and their
   art.
4. Measure again before changing a battle: `cargo xtask playtest <battle>
   --bot all`, seeds 1–100. The table above is only where it stood on
   2026-12-19.
5. For a battle that is out of its band, look for a bot fault first: read
   the tries that fail (`--bot normal`, `--bot hardcore`) for who falls, to
   what, on which turn, and which items were used. Write the cause down
   before changing a number.
6. Chapter by chapter, earliest first (a change moves the later armies):
   add the elements, the caster, states and kegs; run `cargo xtask
   playtest` and `cargo shuyi autobalance`; check seeds 1–100 and 101–200
   (`--seed 101`). Give the two side bosses their elements, and run the side
   quests again.
7. Record the wins again (`cargo xtask bot-wins`, and the playthroughs in
   `crates/ui/tests/it/fixtures/*_winning.ron`), and put the new numbers in
   `docs/playtesting.md`.
8. `frame-png` pictures of one state per chapter, cropped to the panel
   (ADR-0118); they are never committed (ADR-0146).

## Acceptance criteria

- [ ] The three answers are in the design files, and a build ticket exists
      if a weapon may hit a keg.
- [ ] Every built Act 1 battle names its elements and uses only those its
      chapter brings (1442's table): 1749's test
      `act_1_battles_use_only_their_chapters_elements` still passes on all
      14, the two side quests included.
- [ ] Every named `boss: true` character of a built battle has an element (a
      content test, `every_named_boss_has_an_element`, which lists the
      nameless ones by id), and `magic.md` and GDD part 5 have the two new
      rows.
- [ ] The casters and healers are placed as Nick answered, a table in the
      PR says which battle has which, and each has art or a named wait in
      0878's list.
- [ ] At least one battle has kegs and one has starting tile states, or
      the Completion notes give the reason.
- [ ] The PR has the bands before and after, the side quests' too. `ch02`,
      the optional skirmishes and the pool are in their bands on both seed
      ranges, or the Completion notes say which lever was tried and why it
      stops short.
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
- Content: the chapter-elements and named-boss tests above. No test fixes the number of
  casters: it is tuning.
- Bots: Act 1's bands.
- Integration: the winning playthroughs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
