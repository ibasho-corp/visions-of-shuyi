---
id: "1770"
title: "The AI voices are cut: the decision, the design documents and the tickets"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: decision
completed: 2026-12-30
---

# 1770 — The AI voices are cut: the decision, the design documents and the tickets

## Context

Chapter 1 and Vix speak with AI-generated voices, which the player can turn
off (0043, 0722, 0826). Nick, 2026-12-30:

> do research on if AI generated voices, with option to turn off, is even
> worth pursuing, or if we should cut them now. [...] I am wondering if any
> player would even like them or if just the presence of them becomes more of
> a dealbreaker than not having voices at all

The research recommended cutting them. This ticket is the decision and the
paper: the design documents, the roadmap and the tickets. 1771 is the game
itself.

## Nick input

Asked on 2026-12-30: cut the AI voices, record it in 0940, park the tickets
that make more voices, and write one ticket that takes today's clips out of
the builds, with 0940's Japanese half left open? **"Cut the voices"**

## What stays

- The part of the game that plays a clip for a line, so voices recorded by
  people can be added later with no change to the game.
- Directions on script lines: they tell an actor, too, how a line is said.
- The split between Vix's line and the objectives, and auto-advance.

## Scope

**In:** the decision with its evidence in
`docs/design/voices-languages-and-script.md`, the other design documents, the
roadmap, the GDD, and every open ticket that planned AI voices or counted on
them.

**Out:** the clips, code, builds, credits, README and ADRs (1771).

## Acceptance criteria

- [x] Nick's words and the evidence are in
      `docs/design/voices-languages-and-script.md`, *Voices*.
- [x] No open ticket asks a session to make an AI voice, unless it is parked.
- [x] 0940 asks only about the Japanese.
- [x] A ticket takes the clips out of the builds (1771).

## Tests required

- None (documents and tickets).

## Completion notes

- **Parked**, until Nick asks for AI voices again: 0077, 0755, 0756, 0757,
  1048 and 1640. 1048 also held a fix that has nothing to do with voices (the
  Playdate's row for opening towns): it is now 1772.
- **Narrowed:** 0940 (the Japanese is left), 0184 (its question 2 is
  answered), 0177 (no voice checks), 0907 (no voices to disclose or credit)
  and 1258 (its first item is 1771's).
- **1685 now waits for 1771:** it rewords a tip, and until the clips are gone
  a test refuses a tip that has none.
- **The agent's starting rules**, which Nick can veto: New Game stops asking
  about voices, and Options shows its voice rows only when the game has clips.
- Steam's AI label may stay for other reasons: machine translation, an
  AI-written script, AI-assisted art (0907).
- GDD: Part 1 (*Machine-made now*, status), Part 2 (*Voiced lines*), Part 6
  (the guide), Part 7 (*Voices*) and Part 8 (New Game, Options, the Playdate)
  updated.

Nothing for the playtest: no code.
