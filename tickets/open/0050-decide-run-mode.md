---
id: "0050"
title: "Decide: the roguelike run mode (title menu, own save slots)"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0047", "1064"]
nick_input: decision
completed:
---

# 0050 — Decide: the run mode

## Context

Nick, 2026-10-04 and 2026-10-05
([`docs/design/replayability.md`](../../docs/design/replayability.md),
*The run mode*). The agent pitched the skirmish generator (0510, a dev tool) as
a post-game mode: a chain of generated, bot-balanced fights, drafting
recruits and Visions from three, with permadeath, ending when the lord
falls, and things to unlock between runs (Into the Breach, Slay the Spire).
Already decided, not asked again:

- **Yes**, "as an extra option on main menu, with its own save slots".

What the mode can build on:

- **Fights.** The bots balance skirmishes while we author them (0509,
  0510, done; `playtest-bots.md`), but they never ship. So a fight made
  while the game runs is kept fair by a budget the bots checked beforehand
  over many seeds, or is picked from a pool of fights the bots checked.
- **Delves** (`docs/design/delves.md`; rules built by 1277, screens 1281)
  are already a chain of generated floors with HP carried over and loot
  brought home. ADR-0139 says the run mode can reuse their floor generator
  (`plan_floor`). They also have, in `core` already, a run saved with the
  campaign (`Campaign::delve`), a party of 3 to 6, a rest stop with swaps
  every third floor, and retry points. Question 1 asks how a run differs.
- **Visions** (0047, which comes first so this ticket reuses its answers).
- The whole class tree, arts and spells (`progression.md`,
  `combat-arts.md`, `magic.md`).
- The bible's Ashfields are full of echoes (elementals,
  `assets-private/story/bible.md`), which is one possible setting.

**After the Act 1 playtest** (re-gated 2026-10-21, 0129): this waited
for the Chapter 1 playtest (0804), which was folded into the Act 1
playtest; it now waits for 1064.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the bots don't ship, so how fights stay fair is asked; delves added, with a
descent as one shape of a run (questions 5, 11 and 12).

## Nick input

**Decision.** Run with the `ask-nick` skill, one question at a time, each
with options from real games and "describe your own". Show a mockup of a
run's map and a draft screen (no bought art, ADR-0040).

## Scope

**In:** the questions below; the answers in `replayability.md` (*The run
mode*); the `docs/design/README.md` row; GDD part 6 (*Further directions*,
*Open questions*); the implementation tickets.

**Out (do not do):** any game code; changing the campaign; a daily run
(1712 decides it, after this ticket).

## Implementation steps

1. Read `replayability.md`, 0047's answers, `playtest-bots.md`,
   `delves.md`, ADR-0139, `world-structure.md` and the bible
   (`assets-private/story/bible.md`).
2. Render the mockups (`assets-private/pictures/docs/screenshots/0050-*.png`).
3. **Ask Nick**, in this order:
   1. **How is a run different from a delve?** Options: the delve's floors
      with drafting added (the cheapest to build, but it plays the most
      like a delve); open-field fights from a pool (feels like the
      campaign's battles, but the pool has to be made and checked).
   2. **Name and setting.** Options: a place from the bible (the Ashfields);
      a dream, a vision or a trial with no place in the story; no setting,
      just a mode name.
   3. **When it unlocks.** Options: from the start; after Chapter 3 (when
      the world map opens); after finishing the campaign.
   4. **Who fights.** Options: the story cast (spoilers if open from the
      start); generic recruits drafted during the run (Into the Breach's
      pilots); a mix: a small fixed squad plus drafted recruits.
   5. **A run's shape.** His yes was to chained skirmishes, so say which
      options are that. Options, each with a rough cost:
      - **A branching path** of fights, shops and rests (Slay the Spire).
        Chained skirmishes. Cost: large (a run map, and many more fields than
        the three random-skirmish maps that exist).
      - **A few islands** of a few fights each and a finale (Into the
        Breach). Chained skirmishes. Cost: large, for the same reason.
      - **One fight after another** until defeat. The plainest, with no choice
        of way. Cost: medium, plus the fields.
      - **A descent:** a drafted party goes down generated floors that get
        harder, with a pick from three at each rest stop. It goes with
        question 1's delve floors. Cost: medium, since delves have the floors,
        the rests and the saved run. Downside: it may feel like the campaign's
        delves again, small dark rooms and all, and it isn't the chained
        skirmishes he said yes to.
      And how long a run takes (about 1 hour, 2 hours, open-ended).
   6. **What is drafted between fights.** Recruits, Visions, items, level-ups,
      class changes: which of them, always from three.
   7. **Death and undo.** Permadeath always (and is the run lost with the
      lord, or with the whole squad?); rewind charges or none.
   8. **Between runs.** Options: nothing carries over (pure roguelike); new
      content unlocks (classes, starting units, cards: Into the Breach's
      squads); permanent upgrades (Hades' mirror). And whether anything
      carries into the campaign (0048 may answer that).
   9. **Difficulty.** Options: rising with each fight; chosen at the start
      (Into the Breach's Easy/Normal/Hard); heat from 0047. And how fights
      stay fair: picked from a large pool of fights tested beforehand
      (even difficulty, but they repeat in the end), or made new each run
      (never the same twice, but some come out easier or harder than
      meant).
   10. **Story.** None; short scenes the first time something happens; a
       small arc that ends after enough runs (Hades).
   11. **The dark and the cave-in count** (only if a run uses delve floors).
       Do they keep the delves' rules: each unit sees 2 tiles, and the hole
       caves in after 7 turns? Options: both, as in delves (one set of rules
       to learn); lit floors with the count (reads more like a skirmish);
       neither (the calmest, with nothing to push the player on).
   12. **Is there a last floor, or a last fight?** Options: a fixed end with a
       finale (a run can be won); endless, and the score is how far you got;
       a fixed end, then endless for those who go on.
4. Record each answer verbatim and as a rule.
5. Write the implementation tickets (`write-ticket`): runs in core (state,
   drafts, saved runs in their own slots), the title menu entry and screens,
   and where each fight comes from, by the answers to questions 1 and 9:
   1277's floor generator at play time, or a pool made beforehand with
   0510's tool (authoring-time only). Say in each which open tickets they
   need: 1281 goes in the `blocked_by` of those that reuse the delve's
   screens, 0047's tickets in those that draft cards.
6. In `replayability.md`'s *The run mode*, replace "generated, bot-balanced
   skirmishes" with what was decided, since the bots never ship.

## Acceptance criteria

- [ ] Every question above has Nick's answer, verbatim, in `replayability.md`.
- [ ] The mockups are in `assets-private/pictures/docs/screenshots/` (the private repository, ADR-0146), never in this one.
- [ ] GDD part 6 is updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] The implementation tickets exist; `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
