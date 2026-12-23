---
id: "0049"
title: "Decide: the harder modes: Ironman (what a defeat does, saving, switching mode) and a Hard mode"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1064", "0092", "0098"]
nick_input: decision
completed:
---

# 0049 — Decide: the harder modes, Ironman and Hard

## Context

Nick, 2026-10-05
([`docs/design/replayability.md`](../../docs/design/replayability.md),
*Ironman*). Already decided, not asked again:

- **A mode at New Game**, called **Ironman**, beside Classic, Casual and
  the mode easier than Casual that 0098 decides (built by 0880). Nick: "we
  don't need ironvow naming ironman is universal".
- **Ironman hides everything that undoes a result, rewind included**: "I
  guess we need to be consistent... ironman hides everything even rewind".

Today the modes are Classic and Casual (`death-and-difficulty.md`, ticket
0006): picked on a screen after `New Game`, stored in the campaign, and
switched **one way only** (Classic → Casual), from the Options menu (0805).
What a player can undo today: rewind (charges per map tier), Restart battle
(map menu), Retry Battle (Game Over), the one-time Suspend (deleted on load),
loading any of 30 save slots, and soon Replay after a win (0046). In a
dungeon delve (`delves.md`) a defeat also offers a retry from the last Way
Out floor, and the 3 rewinds refill every three floors.

*the agent's reading of "hides everything", to confirm in question 1:* in
Ironman there is no rewind, no Replay, no Restart battle, no Retry Battle and
no delve retry, and fallen units die as in Classic.

**Closing the window is an undo too.** Closing the game or reloading the page
in the middle of a battle saves nothing today, so the player loads the save
from before it. 0092 decides that for every mode, which is why it comes first.
Whatever it says for Classic, Ironman needs the battle kept when the game
closes, or its rule means nothing.

**A Hard mode has no other ticket.** `death-and-difficulty.md` (*Difficulty*)
says "One difficulty, tuned well", and that Hard or Merciless may be added
later with a new decision ticket. This is that ticket. It is asked after 0098,
the easier end of the scale. Facts for it:

- The **map tier called Hard** is a different thing: it marks a harder battle
  in the one difficulty, with 5 rewinds and lower bands for the bots
  (`crates/bots/targets.ron`). Say so when asking.
- **Higher enemy levels also pay more EXP** (`exp_for_combat`: a level-10 unit
  gets 60 for felling a level-10 enemy and 100 for a level-15 one), so raising
  levels alone may partly cancel itself out.
- The bots' Hardcore persona stands in for veterans and can measure it.

Where it is kept (0058, `docs/design/options.md`, *Where options are
kept*): like the game mode, Ironman belongs to the campaign (its saves),
not to the player profile.

**After the Act 1 playtest** (re-gated 2026-10-21, 0129): this waited
for the Chapter 1 playtest (0804), which was folded into the Act 1
playtest; it now waits for 1064.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
added the easier mode, delves, 0092 and the Hard mode; dropped steps for
finished tickets.

## Nick input

**Decision.** Run with the `ask-nick` skill, one question at a time, each
with options from real games and "describe your own". Ironman first, then
the Hard mode.

## Scope

**In:** the questions below; the answers in `replayability.md` (*Ironman*)
and a short pointer in `death-and-difficulty.md` (*Falling units*, the mode
table); the Hard mode's answers in `death-and-difficulty.md` (*Difficulty*,
and its *Open sub-questions* line); the `docs/design/README.md` row; GDD parts
1, 3 and 6 where their text would now be wrong; the implementation tickets.

**Out (do not do):** any game code; the mode easier than Casual (0098);
Visions in Ironman, and heat on random skirmishes (both 0047); what a closed
window does in the other modes (0092).

## Implementation steps

1. Read `replayability.md`, `death-and-difficulty.md`, `delves.md`, and
   what 0092 and 0098 decided.
2. **Ask Nick**, in this order:
   1. **Confirm the list** of what Ironman hides (the agent's reading above),
      the delve's retry from the last Way Out floor and its refilled rewinds
      included: a defeat in a delve is then a defeat like any other
      (question 2).
   2. **What a defeat does.** Options: the campaign is over and its save is
      deleted (roguelikes; XCOM's Ironman when the campaign is lost);
      Game Over, then the player may load their last chapter save (softer:
      a retry in disguise); Game Over sends the player back to the start
      of the chapter.
   3. **Saving.** Options: one save the game writes for the player after
      every battle and on quitting, with no slot picker (XCOM's Ironman);
      the normal 30 slots (then loading an older save undoes a battle, which
      question 1 may forbid); one slot per Ironman campaign, plus Suspend.
   4. **Suspend.** Keep the one-time Suspend (it's deleted on load, so it
      undoes nothing) or replace it with the automatic save of question 3.
      Either way the battle is kept when the window closes; start from 0092's
      answer.
   5. **Switching mode.** Ask the order across all the modes. Options: one
      way down, each to an easier one (Ironman → Classic → Casual → the
      easier mode, by what 0098 decided); Ironman never switches, the
      others as they do today.
   6. **The unused-rewind bonus**, since Ironman has no charges. Options: no
      bonus; the bonus as if every charge went unused; a different reward
      for Ironman.
   7. **How Ironman shows.** A mark on the save slot; a mark next to stars
      earned in Ironman (0046); a line on the credits or the ending.
   8. **What a Hard mode is.** Options to combine, each with its cost:
      - **None:** one difficulty, tuned well, as today. Cost: none.
      - **A. The same maps, tougher enemies:** higher levels and better gear,
        as Fire Emblem Awakening's Hard. Downside: the EXP fact above, and it
        can feel like the same fight, only longer. Cost: small to build, then
        a bot run of every battle.
      - **B. Fewer safety nets:** fewer rewinds, a smaller battle pack.
        Downside: it is close to a mild Ironman. Cost: small.
      - **C. Battles changed by hand:** more enemies, new positions and
        reinforcements, as Hector's Hard Mode in Fire Emblem: The Blazing
        Blade. The most interesting to replay. Cost: large, since every
        battle is made and balanced twice.
      - **D. A dial of drawbacks the player builds** for the whole campaign,
        as Hades' Pact of Punishment. It would share its list with 0047's
        cards and heat. Downside: many mixes, and the bots can't check each.
        Cost: medium.
      Suggest A, with C for a few battles if he wants more; say that how A
      plays hasn't been measured.
   9. **When it can be picked.** Options: from the start (veterans get their
      game at once, and some newcomers will pick it and bounce off); after
      finishing the campaign once (a reason to play again, and veterans wait).
      Leaving it works one way only, as `death-and-difficulty.md` already says.
   10. **How the modes combine.** Is Hard a choice beside Classic, Casual and
       Ironman (so Hard and Casual can go together), or one more entry in the
       same list? And may Ironman be combined with 0098's mode? Options: any
       mix; Ironman only with Hard or the normal difficulty; one list, one
       choice.
3. Record each answer verbatim and as a rule.
4. Write the implementation tickets (`write-ticket`). For Ironman: the mode
   in core and the save, the New Game screen, hiding rewind, Restart, Retry
   and Replay (and what question 1 says of delves), the Options switch (the
   mode's row is already in `crates/ui/src/screens/options.rs`), and keeping the battle when the window closes, with 0092's build. For
   Hard, if he wants it: its data and the menu, and a separate ticket for the
   bots' runs, which measures the EXP question before anything is tuned.
5. Check the tickets that deal with the modes (0508, 0536, 0857, 0880,
   0927), if still open, and add the new modes where they change them.

## Acceptance criteria

- [ ] Every question above has Nick's answer, verbatim: Ironman's in
      `replayability.md`, the Hard mode's in `death-and-difficulty.md`.
- [ ] `death-and-difficulty.md` points to the Ironman rules, and *Difficulty* and
      its open sub-question say what was decided about a Hard mode.
- [ ] GDD parts 1, 3 and 6 are updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] The implementation tickets exist; `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
