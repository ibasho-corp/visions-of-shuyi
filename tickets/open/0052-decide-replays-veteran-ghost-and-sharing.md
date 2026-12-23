---
id: "0052"
title: "Decide: replays, the veteran's ghost, and sharing a battle"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0046"]
nick_input: decision
completed:
---

# 0052 — Decide: replays, the veteran's ghost, sharing a battle

## Context

Nick, 2026-10-04
([`docs/design/replayability.md`](../../docs/design/replayability.md),
*Replays, the veteran's ghost and sharing*):

> "#5 is ok, if we have a seeded ghost or something that is proven to win"
> "#7 sure"

(#5: the Hardcore bot's turns shown as "the veteran's time" to beat, and a
stuck player watching it play. #7: shared seeds, replays and daily maps.
A daily run was "maybe, but later": the daily battle has its own decision,
1712.)

What is cheap: the core is deterministic and luck is part of the battle
state (ADR-0019, `death-and-difficulty.md`), so a whole battle is its
start plus the list of commands. What isn't there yet:

- **A proven win for every map.** Recorded wins exist for six battles
  (`crates/bots/wins/`: `ch01` to `ch04`, `aldwater`, `salt_road`), out of
  14. A win for each map is true only once the check that 0046 decides on
  (a bot win behind every star) is built. 0046 also decides whether turn
  targets come from the bot.
- **A win with the player's army.** The recorded wins are the bots' own
  armies playing. They can be watched as a battle of their own, but not
  carried on from the player's position.
- **Bots in the game.** `trpg-bots` is a dev tool that never ships, so
  anything that makes the bot think on the player's machine is large.
- **Replays that outlive an update.** A replay is only commands: after a
  change to a stat or a rule it plays out differently or is refused.

**How long a code is.** The bots' recorded wins, compressed and written as
text that a chat accepts, came to about 250 to 900 characters: 350 to 400
on average for the two small skirmishes (about 2 turns), about 760 for
`ch01` (about 8 turns). Those are rough: short wins, the player's commands
only, without the army or a header, and a person takes more turns. A
battle's *start* is only its id, the seed and the army choice, short
enough to type.

The game can't copy or paste text yet: nothing in the engine calls a
clipboard, and its open ticket 3232 plans it. A code too long to type
waits for that in the desktop game. A web link doesn't.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): what exists today, a cost for each
ghost, replays after an update, what a shared result carries, one code
format.

## Nick input

**Decision.** Run with the `ask-nick` skill, one question at a time, each
with options from real games and "describe your own". Costs are small,
medium or large, in words only: he takes no technical questions.

## Scope

**In:** the questions below; the answers in `replayability.md`; the
`docs/design/README.md` row; the implementation tickets.

**Out (do not do):** any game code; the daily battle (1712); leaderboards
(later, not ticketed); multiplayer (0053).

## Implementation steps

1. Read `replayability.md`, 0046's answers, `playtest-bots.md` and
   `death-and-difficulty.md` (*Rewind*).
2. **Ask Nick**, in this order:
   1. **What the ghost is.** Options:
      - **The veteran's time only**, a number on the stars or results
        screen. *Small:* the bots' run writes a number into the battle's
        data. It is a time to beat, but nothing to learn from.
      - **The bot's whole winning battle, to watch.** *Medium:* a playback
        screen, a win for every map, and new recordings whenever the rules
        or numbers change. It is played by the bot's army, not yours.
      - **A hint:** the bot plays one turn of your battle for you to watch,
        then you take over (an idea from puzzle games' hint buttons).
        *Large:* the bot has to ship in the game and think on the player's
        machine, the web build included.

      Recommendation: the number first, as the cheap first step. Say
      plainly that the watched win is what he described ("a seeded ghost
      or something that is proven to win"), and that it can follow.
   2. **When it's available.** Options: after a win only (no spoilers);
      after a defeat; any time from the map menu. And whether watching it
      costs anything (a star can't be earned in that attempt).
   3. **The player's own replays.** Options: none; the last win of each map
      kept and watchable; any battle saved as a replay file on request.
   4. **An old replay after an update.** Example: you keep a win, an update
      makes axes stronger, and you watch it again. Options:
      - it says it was made with an older version and doesn't play. Small
        and always honest, but every update ends the old ones;
      - it plays until it no longer matches, then stops and says so.
        Medium; you see part of it, and it may already have played out
        differently before it stops;
      - an update clears the kept replays, and the notes say so. Small, but
        it deletes something the player chose to keep.

      Recommendation: the first. It applies to the ghost and to shared
      results too. Skip it if he wants none of them.
   5. **Sharing a battle's start.** Options: a code or link that opens a
      battle at its start with the same luck (skirmishes and run-mode fights only, or
      story maps too: spoilers); a code that opens a position mid-battle
      ("can you win from here?"); none. The web build can open a link
      straight into the game. A start's code is short enough to type
      (small); a position's is long (medium).
   6. **What a shared result carries.** Options:
      - **a line of text** (the battle, turns, units left), the way
        Wordle's result is shared. Small; nothing proves it;
      - **a code the friend's game replays** and checks. Medium; it is a
        paragraph of letters (show him one at its real length, about 250
        to 900 characters for a short win), and in the desktop game it
        waits for copy and paste;
      - **a file** to send. Medium; no length limit, but clumsy in a
        browser and on a phone.

      Recommendation: the line of text first.
   7. **Leaderboards later** (Steam: fewest turns per map): wanted or not.
      Only recorded now; built after launch.
3. Record each answer verbatim and as a rule.
4. Write the implementation tickets (`write-ticket`): a replay file and
   player (core already replays commands; the screen is new), the ghost
   (after 0046's bot check), share codes (with the web build,
   0206). Leaderboards only as a note in 0903 or a post-launch ticket.
   Notes for them:
   - **One code format** for every code the game shares, reused by the
     randomizer's seed (0051) and play by link (0053), and by the daily
     battle (1712) if it needs one. It starts with a format version and the
     fingerprint of the build's content (`save_files::made`,
     `crates/ui/src/save_files.rs`); a code from another build gets a clear
     message, never a wrong battle.
   - **A code too long to type** needs an engine change (Nick's OK first,
     the `engine-change` skill): copy and paste of text, already planned as
     the engine's 3232. Codes short enough to type, a web link and a file
     don't wait for it.
   - **The same luck on every machine** (0142) comes before anything that
     checks a friend's result.

## Acceptance criteria

- [ ] Every question above has Nick's answer, verbatim, in `replayability.md`.
- [ ] The implementation tickets exist; `cargo xtask ticket-lint` passes.
- [ ] Part 6 of the game design document says what was decided
      (`assets-private/gdd/`, AGENTS.md rule 11).

## Tests required

None (docs only).

## Completion notes
