---
id: "1704"
title: "Decide: the beast's phase: how many blows, what breaking the glowing part does, and what changes when it is badly hurt"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1096", "1097", "1098"] # they build how the beast acts, readies a part and pays for a break
nick_input: decision
completed:
---

# 1704 — Decide: the beast's phase

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The legendary
beasts' rules are decided in `docs/design/beasts.md` (0087): a third army with
its own Beast Phase, parts with their own HP and attack, a total HP, a glow on
the part that attacks next. Three things about its phase were never asked, and
the build tickets would settle them by default or wait for them here:

- **One blow a phase.** 1096 (*Acting once*): one part acts, then the whole
  body is done. A delve party is 3 to 6 units, each acting once a turn.
- **Breaking the glowing part.** 1097 has the beast commit to the part that
  glows, and leaves open what a break before it acts does: it waits for this
  ticket. If the next part simply takes over, a break costs the beast nothing
  that turn, and the best answer to the glow is to walk out of its reach.
- **Nothing changes as it weakens**, except that broken parts take their
  attacks with them.

**What it can already do, so the case isn't overstated:** the part you hit
strikes back if its attack reaches you, so a beast fought up close lands far
more than one blow a round; the whole body moves before it strikes, so
standing back isn't safe; and it may use arts (1095's starting rule), whose
areas exist (`ArtArea` in `crates/core/src/art.rs`: Cleave, Line, Burst), so a
part's attack can already hit several units.

A fourth, smaller gap: in the three-way lair fight, 1098 gives the player the
rare material of every broken part whoever broke it, and the win asks only
whether the beast fell (`BattleState::is_defeated`), not who felled it.
`beasts.md` says nothing about either.

No beast on several tiles exists yet, so none of this is measured. The
numbers below are starting values for the bots and the first playtest.

## Nick input

**Decision** (the `ask-nick` skill), one sitting: questions 1–3 in one
message, since each answer shapes the next, then question 4. Walk each option
through the same two turns of a frost wyrm fight against six units, with
numbers; one picture-look mockup of the glow helps. Check every game example
before sending. Remind him that he ruled out showing the whole phase ahead:
only the *next* blow ever shows.

### Question 1. How much does the beast do in its own phase?

- **A. One blow.** As the tickets have it, with big numbers. Easiest to read;
  against six units the phase is over in a moment. No extra cost.
- **B. One blow for each unbroken part, up to a limit (2 or 3).** It moves,
  then strikes; the glow passes to the next part before each blow. Breaking
  parts visibly shortens its phase. The phase lasts longer, and a small party
  takes more. *Cost:* about 150 more lines in 1096 and 1097.
- **C. One blow with a shape:** the readied part strikes every unit on a set
  of tiles, and those tiles are lit while it glows, as Into the Breach shows
  what an enemy will hit. Where you stand matters most. Lighting the tiles
  goes a step past "only the next part glows", and nearer to showing the
  enemy's turn ahead, which he turned down; a milder version shows the shape
  only when you look at that part's info. *Cost:* about 200 lines.
- **Or describe your own.**

**Recommendation:** B with a limit of 2. Some parts can still have a sweeping
attack, with nothing new to build.

### Question 2. You break the glowing part before it strikes. What happens?

- **A. The next part takes over at once.** Simple; the break still gives the
  material and removes the attack for good, but this turn is no safer.
- **B. An opening:** the beast can't strike back until your phase ends, so
  everyone can pile on. Three Houses' monsters are stunned when their barrier
  is broken. It then acts as usual. Rewards a break early in your turn; one
  made with your last unit gains nothing. *Cost:* about 50 lines and a mark.
- **C. That blow is lost.** With one blow a phase, it loses the phase; with
  several, only the broken part's. Never two phases running. In Monster
  Hunter, enough damage to a part makes the monster flinch or topple. The
  strongest goal for a turn, but **say plainly** that it is close to the
  "cancel the attack the arrow shows" idea he turned down, and that Steal the
  Turn (1094) already takes the enemy's turn away. What differs: only beasts,
  a full break each time, once per part. *Cost:* about 80 lines.
- **Or describe your own.**

**Recommendation:** B.

### Question 3. What changes when it is badly hurt (half its total HP)?

- **A. Nothing.** It only loses attacks as parts break, so the end of the
  fight is its easiest stretch. No cost.
- **B. It speeds up:** one more blow in each phase from then on. The end is
  tense, and no beast needs anything of its own; but a party that is losing
  gets hit harder. *Cost:* about 40 lines and a banner.
- **C. A second stage of its own:** a new attack, and the lair changes once in
  its element. Three Houses' monsters fight through several HP bars. The most
  memorable, but designed, drawn and balanced for each of nine beasts.
  *Cost:* about 150 lines, then content for each beast.
- **Or describe your own.**

**Recommendation:** B now; C could be added to one special beast later.

### Question 4 (small). In a three-way lair, the enemy column breaks a part or fells the beast. Is it yours?

- **A. Yes, if you win the fight.** One rule to remember, and he wanted the
  beast "generous". Standing back while they fight pays, though the beast
  and the soldiers both come for you too. No cost.
- **B. A part they break isn't yours;** the trade shop still sells it later at
  the usual 15. A reason to hurry, but arriving late then costs you twice.
  *Cost:* about 30 lines (who broke it).
- **Or describe your own.**

**Recommendation:** A. In both, the beast falling wins the fight as today.

## Scope

**In:**
- The questions; the answers in `docs/design/beasts.md` (*A third army*,
  *The Beast Phase on screen*, *Breaks*, *When the column gets there first*),
  Nick's words quoted, with a two-turn worked example.
- 1096 (*Acting once* and its tests), 1097 (`Body::readied`, its starting
  rules and property test) and 1098 (the spoils) changed to match; one line in
  1279 for question 4 and in 1280 for the numbers each beast must set. If the
  answers push 1096 or 1097 past about 2,000 changed lines, split them as they
  already say.
- GDD Part 5 (*Legendary Beasts*), by the `content-change` skill.

**Out (do not do):**
- Any code.
- What 0087 decided: the Beast Phase after the Enemy phase, no turn limit, no
  preview of a whole phase, a part's strike back.
- A beast that acts during the player's phase; soldiers who carry off a
  broken part.
- The glow's look (1097's own mockups); the beasts' pictures and the moment
  of a break (1705); the tuned trial fight (1707); parry and Steal the Turn
  (1092–1094).

## Implementation steps

1. Read `beasts.md`, 1096, 1097, 1098, 1279, 1280 and `delves.md` (*The place
   and the party*).
2. Ask questions 1–3, then 4. If two answers clash (a lost blow when there is
   only one, for example), say so and ask at once.
3. Record the answers and change the tickets named under *Scope*.
4. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `beasts.md` says how many blows a Beast Phase has, what a break of the
      readied part does, what half HP changes, and who gets what the column
      breaks or fells, each in Nick's words and as a rule; numbers marked
      *tunable*.
- [ ] 1096, 1097 and 1098 state those rules in their steps, acceptance
      criteria and tests, with no "starting rule" left that contradicts them;
      1279 and 1280 agree.
- [ ] GDD Part 5 is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the
      PR says why its text is still right.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). 1096, 1097 and 1098 name the tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
