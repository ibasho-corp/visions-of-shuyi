---
id: "1444"
title: "Act 1's battles bring the elements in, a chapter at a time"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1091", "1439", "1440", "1441", "1442", "1477"]
blocks: ["1064"] # Nick (0085): the elements start in Chapter 1, so the Act 1 playtest plays them
nick_input: answer-first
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
comes from a boss's arts, a spell the battle file gives an enemy caster
(the new vows included) and the tiles the battle starts with. The party
gets a chapter's new element from the flasks the shop sells from that
chapter (1477) before a recruit brings it. This ticket puts
it into the battles that are already built: Chapters 1–5's story battles
(`assets-private/content/battles/ch01.ron` … `ch05.ron`), their fixed
skirmishes and Act 1's random-skirmish pool (`act1_random_*.ron`), and
rebalances them with the bots. Chapters 6–8's battles (0852, 0853,
0854): if they are built before this ticket runs, it does them too;
built after, they take the elements themselves (their tickets say so).

**2026-12-17 (1441):** a battle file now names its elements,
`elements: [Fire, Water, Oil]` (all six if left out): they are the
lead's choices, in Preparations and in the question a battle with no
Preparations asks (Chapter 1's). Every built battle leaves it out
today, so the lead is offered all six; this ticket fills it in with
the chapter's elements.

## Nick input

**Answer first:** ticket 1442. Nothing after merge: verified by the bots'
bands and `cargo shuyi frame-png` pictures. How each chapter's elements
play goes in the Completion notes, under `### For the Act 1 playtest
(1064)`.

## Scope

**In:**
- For each built Act 1 battle: the elements its chapter brings (1442's
  ramp and Chapter 4 tables), starting tile states from its battle file
  where the map has a reason (a flooded field, oil in a storehouse),
  bosses with the elements 1442 gives them, and enemy casters given a
  spell of the chapter's elements where the battle needs a source
  (Chapter 2's Wind comes from the enemy first).
- Powder kegs on a map or two if 1443 is done and the map has a place
  for them (Nick: "just some"); otherwise none.
- The bots' bands for every changed battle back where `playtest-bots.md`
  wants them (`cargo xtask autobalance`), and the winning playthroughs
  re-recorded (`crates/ui/tests/it/fixtures/*_winning.ron`).
- The content changes through the `content-change` skill (the private
  repository's pull request and this PR's pin file).

**Out (do not do):**
- Vix's lessons and tips about the elements (1478). Battle notes about
  reactions wait for the writer (0766). If a chapter needs one to be fair, say so in the
  Completion notes and file the writing ticket.
- New maps (a battle that needs new terrain for its element gets a
  ticket of its own).

## Implementation steps

Expected size: data and bot runs, about **1,500 changed lines** across
the battle files and fixtures (snapshots don't count). If it passes
about 2,000, split before going on: Chapters 1–2 here, Chapters 3–5 and
the skirmishes in a new ticket (`write-ticket`), stacked.

1. Read `magic.md` (*Element states on tiles*, and 1442's *Who carries
   which element*), `playtest-bots.md`, the `content-change` skill, and
   each battle file.
2. Balance upstream first (`work-ticket` §1): name the open balance
   tickets upstream of these chapters (0876 and its chain) in the PR.
3. Chapter by chapter: add the elements, run `cargo xtask playtest` and
   `autobalance`, keep the bands.
4. Re-record the winning playthroughs.
5. `frame-png` pictures of one state per chapter, cropped to the panel
   (ADR-0118).

## Acceptance criteria

- [ ] Every built Act 1 battle uses only the elements its chapter
      brings (1442's table), checked by a content test
      (`act_1_battles_use_only_their_chapters_elements`).
- [ ] The bots' bands in the PR, every changed battle within its band.
- [ ] The winning playthroughs re-recorded and passing.
- [ ] The private repository's pull request is linked and its pin file is
      in this PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Content: the chapter-elements test above.
- Bots: Act 1's bands.
- Integration: the winning playthroughs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
