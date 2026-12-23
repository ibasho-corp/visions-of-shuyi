---
id: "1712"
title: "Decide: the daily battle: one small fight a day, the same for everyone, with no server"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1064", "0050"]
nick_input: decision
completed:
---

# 1712 — Decide: the daily battle: one small fight a day, the same for everyone, with no server

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Nick has reacted
to this idea twice, and no ticket holds it:

- October 2026, on "a daily seeded run"
  ([`replayability.md`](../../docs/design/replayability.md)): "maybe, but
  later. im less excited about this one".
- November 2026, in the notes of his search for the game's hook: the daily
  battle is listed as "fun, revisit".

The idea: a fight of 5 to 10 minutes that is the same for everyone that
day, and one result to compare with a friend, with no account and no
server.

**What exists:** `cargo xtask skirmish new` makes a small battle from a
seed (a dev tool); `plan_floor` (`crates/core/src/delve/floor.rs`) makes a
dark dungeon floor from a seed while the game runs;
`FlowScreen::quick_battle` (`crates/ui/src/flow.rs`) starts a battle outside
a campaign.

**What it waits for:** 1064, since it is an extra after Act 1 works; 0050
(the run mode), which decides how fights are generated for a mode of its
own, and whose answer may cover this one. 0052 (replays and sharing)
touches it, and either order works: if 0052 is done, use its answer on
sharing; if not, add the daily's result to its sharing question.

## Nick input

**Decision** (the `ask-nick` skill). Ask question 1 alone, with both
reactions above (only the first is his own words; the second is a note's).
Go on only if he wants it: 2 and 3 in the next message, 4 and 5 after.

### 1. Do you want a daily battle, and when?

- **A. After launch,** as a free update: something to talk about later,
  and nothing that holds up the launch.
- **B. For the launch.** Downside: about three more tickets before it.
- **C. No,** or not as a mode of its own.

**Recommendation:** A.

### 2. Where does the day's battle come from?

- **A. A calendar shipped with the game.** We make some months of battles
  ahead, the bots check each one for fairness, and the date picks one. The
  original Wordle shipped its list of words in the page the same way.
  Works offline. Downside: it repeats unless an update adds more, and a
  curious player can look ahead.
- **B. Made on the player's machine from the date,** as Shattered Pixel
  Dungeon's daily run is. Never runs out. Downside: nobody has checked
  that today's is fair, and today only dark dungeon floors can be made
  while the game runs.
- **C. The run mode with the day's seed,** like Slay the Spire's Daily
  Climb. The cheapest once the run mode exists. Downside: as long as a
  run, not a 5-minute fight.
- **Or describe your own.**

**Recommendation:** A, unless 0050's answer makes C nearly free.

### 3. Whose army?

- **A. The same lent soldiers for everyone,** as everyone starts the same
  in Spelunky's daily. Fair, needs no save, and generic soldiers give no
  story away.
- **B. Pick a few from a larger lent group,** so that two players' answers
  differ. Downside: one more screen (1281's party picker may serve).
- **C. The player's own campaign army.** Personal, but results can't be
  compared.
- **Or describe your own.**

**Recommendation:** B if 1281's picker can be reused, else A.

### 4. How many tries?

- **A. One that counts, then free practice.** Spelunky's daily gives one
  try. Tense; one slip and the day is spent.
- **B. As many as you like, the best one counts.** Relaxed; the result
  says less.
- **C. One that counts, with the usual rewinds,** and the number used
  shown in the result.

**Recommendation:** C, with practice afterward.

### 5. What does the result show, and does it pay anything?

- **A. Only a mark on a calendar:** turns taken, units left, rewinds used,
  as a short text to copy, the way Wordle's result is shared. Past days
  stay playable, so a missed day costs nothing.
- **B. A small gift in the campaign.** Downside: it makes a chore of it,
  and it feeds the campaign's balance.
- **C. Something to show off** (a color, a title), which has to be made.

**Recommendation:** A.

Where it sits (a line on the title menu, or a notice on the world map) is
asked last, with a picture-look mockup of each.

## Scope

**In:** the questions; Nick's words and the rules in `replayability.md` (a
section *The daily battle*, in place of the "Not ticketed" line); 0052's
"a daily run ... not ticketed", if it is still open, pointed here;
`docs/design/README.md`; the GDD's part 6 (its open-questions line, and
the mode if he wants it); the build tickets.

**Out (do not do):**
- Game code, and any prototype.
- Leaderboards, accounts, a server or a hosted file.
- The Chapter 1 demo's version.
- Showing the bots' own result for the day: that is the veteran's ghost
  (0052).

## Implementation steps

1. Read `replayability.md`, 0050's answers, `docs/playtesting.md`
   (*Generating skirmishes*) and 0522's result, which says whether
   generated fights are good enough.
2. Ask in the order above and record each answer verbatim and as a rule.
3. Write the build tickets. Notes for them:
   - **A suspend key of its own.** A profile has one suspended battle
     (`SUSPEND_KEY` in `crates/ui/src/save.rs`); a daily saved there would
     overwrite the campaign's.
   - **A result belongs to a game version.** A patch can change the fight,
     so the stored and the copied result name the version.
   - **The date needs an engine change** (Nick's OK first, the
     `engine-change` skill): the platform's calendar date, readable by a
     screen, settable in the headless harness, absent on a device that has
     none. A screen has only a performance clock today. The date reaches
     `core` as a plain number, never as a clock.
   - **The same luck everywhere.** 0142 (the rules replay the same on x64,
     ARM64 and web) comes before anything that compares results between
     machines.
   - **The generator is a dev tool.** It and the bots live in `trpg-bots`
     and `trpg-tools`, which never ship.

## Acceptance criteria

- [ ] Question 1 is answered; if he wants it, every other one too,
      verbatim, in `replayability.md`.
- [ ] If yes, the build tickets exist and carry the notes above; if no,
      `replayability.md` says so and nothing else is filed.
- [ ] The GDD's part 6 says what was decided.
- [ ] Any mockup is in the private repository's `pictures/`, not here.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
