---
id: "0047"
title: "Decide: Visions (pick one of three, or skip) and heat for random skirmishes"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1064", "1706"]
nick_input: decision
completed:
---

# 0047 — Decide: Visions and heat for random skirmishes

## Context

Nick, 2026-10-04 and 2026-10-05
([`docs/design/replayability.md`](../../docs/design/replayability.md),
*Visions*). Already decided, not asked again:

- **Random skirmishes have Visions instead of stars**: an **opt-in** choice
  of three cards, or skip. A card brings a drawback or condition and an
  extra reward (Nick: "take a card from a selection of 3 or skip it ... it
  gives a drawback or condition but an extra reward").
- **Story battles and fixed skirmishes never have Visions**; they have
  stars (0046).
- The rewards are more meaningful than the unused-rewind EXP bonus, never
  needed to finish the game, and paid slightly differently from stars. What
  they are is 0048.
- The name and the lore are open: "don't necessarily need to be in lore but
  it could be doable".
- **Heat** (Hades' Pact of Punishment: turn the difficulty up for better
  loot) was also a yes ("1. sure").

Random skirmishes themselves (`world-structure.md`, ticket 1008): they
appear on cleared world-map nodes, are small (4–6 enemies, 3–6 turns) and
are Easy tier. They are three battle files, and the bots have played those
only at the files' own levels, not at the levels and size a player meets.
1706 measures them as players meet them, with **no** card taken, and 1444
retunes them; question 8 needs those numbers. 1708 decides, before this
ticket, how often skirmishes come and whether some have another goal than
beating everyone. The lore words a name could use are in the private story
bible (`assets-private/story/bible.md`) and
`assets-private/story/design/title.md`.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
waits for 1706, and the card list starts from the rules added since this was written.

**After the Act 1 playtest** (re-gated 2026-10-21, 0129): this waited
for the Chapter 1 playtest (0804), which was folded into the Act 1
playtest; it now waits for 1064.

## Nick input

**Decision.** Run with the `ask-nick` skill, one question at a time, each
with options from real games and "describe your own". Show a rendered
mockup of the three-card choice on a random-skirmish node (no bought art,
ADR-0040).

## Scope

**In:** the questions below; the answers written into
`docs/design/replayability.md` (*Visions*); a starter list of cards
(drawbacks only; rewards come from 0048); the `docs/design/README.md` row;
GDD part 6 (*Replayability*, *Open questions*); the implementation tickets the answers call for.

**Out (do not do):** any game code; what the cards pay (0048); stars
(0046); the run mode's own use of Visions (0050 decides that, reusing these
answers).

## Implementation steps

1. Read `replayability.md`, `world-structure.md` (*Random skirmishes*),
   `playtest-bots.md`, 1708's answers, 1706's table in `docs/playtesting.md`,
   and `assets-private/story/bible.md` (*Rules of magic: vows*, *Glossary*).
2. Draft a list of about 20 drawback cards that use only rules the game has
   (turn limits, reinforcements, rewind charges, the battle pack, healing,
   deployment size), checked against the code of the day. Draw on what was
   added since this ticket was written: dark maps (`dark` in a battle file,
   1278), tiles that start in an element state (`states`, 1091), the elements
   the lead may pick (`elements`, 1441), a small party and its own rewind count
   (delves, 1277).
   - **A card changes how you play.** No flat stat bumps (enemies 3 levels up,
     all Steel weapons): they only make the same fight longer.
   - Examples to start from, not decisions: the fight is at night; the field
     starts oiled or wet; foes on both sides of you; a second wave on turn 3;
     beat them in 5 turns; no rewinds; bring only four.
   - Mark each "uses existing rules" or "needs a new rule", and say where it
     hooks in. Most can change the battle that `random_skirmish`
     (`crates/content/src/battle.rs`) builds. The pool's files themselves
     can't hold reinforcements, notes or another goal than Rout (`pool_fits`,
     same file), so a card adds them when the fight is built. Rewinds come from the map tier
     (`Campaign::battle_setup`), and a small team needs a picker (1281, 1708).
3. Render the mockup (`assets-private/pictures/docs/screenshots/0047-*.png`).
4. **Ask Nick**, in this order, in the same sitting as 1708's questions if you
   can, right after them:
   1. **The name, and the lore.** Options: "Visions", tied to the title and
      to Shuyi (the story pipeline would then give them a source); a
      plain name with no lore ("Challenges", "Pacts"); a lore word
      from the bible (a vow sworn before the battle).
   2. **When the choice appears.** Options: on entering the node, before
      Preparations; on the Preparations screen; before the node is chosen,
      so the cards help pick which skirmish to fight.
   3. **How many cards may be taken.** Options: one or none (what Nick
      described); several, stacking (Hades' Pact, Slay the Spire's
      Ascension); one, plus heat as a separate dial.
   4. **Heat.** Options: none beyond the cards; a heat dial on every random
      skirmish (each step adds a fixed drawback and a bigger reward);
      heat that rises the more skirmishes are won in a row.
   5. **What a card looks like.** Options: a fixed drawback with a fixed
      reward (Slay the Spire's Neow bonuses); a drawback whose reward grows
      with how hard it is; a condition to meet ("win in 4 turns") rather
      than a handicap.
   6. **The starter drawbacks.** Show the list from step 2; Nick keeps,
      drops or changes each.
   7. **Losing, retrying and rewinding with a card.** Options: retry keeps
      the same card; retry draws again (lets players fish for an easy
      card); a lost battle loses the card's reward only. And whether a card
      takes rewind charges away.
   8. **How hard a card is, shown to the player.** Options: nothing; a
      difficulty mark measured by the bots (each card is played many times
      and its win rate shown as one to three skulls); the reward size only.
   9. **Ironman** (0049): are Visions allowed?
   10. **Does a card count when the skirmish's goal isn't beating everyone?**
       Skip this if 1708 kept them all "beat everyone". Options: every card
       works with every goal (a card that can't is never drawn there); cards
       come only on "beat everyone" fights; a card may bring the goal itself
       ("hold 5 turns instead").
5. Record each answer verbatim and as a rule.
6. Write the implementation tickets (`write-ticket`): cards in core (data,
   effects, the draw from the battle's seed so a rewind or a suspend can't
   redraw), the choice screen, and the bots playing each card to measure
   it, at the levels 1706 plays them.

## Acceptance criteria

- [ ] Every question above has Nick's answer, verbatim, in `replayability.md`.
- [ ] The starter card list is in `replayability.md`, each card marked
      "uses existing rules" or "needs a new rule".
- [ ] The mockup is in `assets-private/pictures/docs/screenshots/` (the private repository, ADR-0146), never in this one.
- [ ] GDD part 6 is updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] The implementation tickets exist; `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
