---
id: "1694"
title: "Decide: which enemies hold and which come, what wakes them, and whether each army fights in its own way"
type: design-decision
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1694 — Decide: which enemies hold and which come, what wakes them, and whether each army fights in its own way

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). After his Act 1
play Nick said that many enemies "like to stand still even when it doesn't
make sense" and that "overall they should advance toward the player more
often" (0084). 0528 answered with a rule. What the game does today
(`crates/core/src/ai.rs`):

- **Orders.** Each enemy has one: `Aggressive` (comes at you), `Guard`,
  `Hold` (a bodyguard, holds anywhere), `Stationary` (never moves) or
  `Healer`; a raider goes for the houses. A `Guard` on a forest, fort or
  gate holds it. On open ground he **wakes** once his walk to someone is at
  most twice his Mov (`wakes`), then comes. A boss never wakes.
- **Hidden.** Most Act 1 enemies start out waiting: 11 of 14 in Chapter 1, 9
  of 13 in Chapter 2, all 14 in Chapter 3, all 13 in Chapter 4. Nothing on
  the map, the side panel or unit info says so, though the GDD says of unit
  info that "nothing is hidden". The danger zone shows this turn's reach. A
  swordsman (Mov 5) hits 6 tiles away but wakes at a walk of 10, so stepping
  just outside the red can rouse him with no warning.
- **One at a time, with no memory.** Each guard checks only himself, afresh
  each turn: he sits down again when you step back, and nobody reacts to a
  comrade being attacked beside him.
- **One mind.** Every enemy scores attacks with the same `AiWeights`
  (`ai.ron`), whatever army or class he is.
- **A wasteful healer.** `Healer` is built, but no battle uses it. Such an
  enemy spends one of 8 uses on an ally missing 1 HP rather than attack
  (`Planner::heal`). Whether Act 1 gets one is 1444's question 2, not asked
  here.
- **One range at a time.** Confirm on an enemy shows his attack tiles, but
  the next enemy replaces them and selecting your own unit drops them
  (`Mode::Idle { threat }`, `crates/ui/src/screens/battle/mode.rs`). The map
  menu's Units list has only your own units (`unit_list`, `map_menu.rs`).

**Already decided, keep:** the threat arrows count everyone who *could*
attack a tile, guards included, "It doesn't matter whether the enemy's AI
would choose to" (`turn-structure.md`, *Threat arrows*). An enemy that can
attack always does, even at a bad trade (GDD Part 3). The enemy's turn is
never shown ahead: a standing order is what he is doing now, not whom he
will attack. Say that when asking.

Not needed for the Act 1 playtest: it runs on today's rules, and Nick's play
there is good evidence for question 2.

## Nick input

**Decision** (the `ask-nick` skill), with mockups in the picture look for
question 1, drawn over a `cargo shuyi frame-png` picture (private pictures,
never committed here). Questions 1 and 2 in the first message, 3 in the
second.

### 1. How does a waiting enemy show his order?

- **A. A word in the side panel and in unit info, and picking him also
  outlines the tiles that rouse him.** For example "Holds his ground",
  "Waits until you come near", "Never moves", "Advances" (words to settle).
  Like Invisible, Inc., which openly shows what each guard is doing and
  watching. The map stays clean. Downside: you must look at him to know.
  Cost: about 200 lines.
- **B. A, and a small mark on the map over each waiting enemy**, gone when
  he wakes. Like XCOM 2, where groups that haven't noticed you look
  different from alerted ones. Seen at a glance. Downside: 9 to 14 more
  marks on a map that already has HP bars, element marks and arrows, and the
  mark must come from a bought or free pack. Cost: about 300 lines.
- **C. As now.** You learn by playing, as in the GBA Fire Emblems.
  Downside: the wake distance stays a surprise. Cost: none.
- **Or describe your own.**

**Recommendation:** A. Ask with it, as two yes-or-no extras:
- a short "!" over an enemy at the moment he wakes, like Metal Gear Solid
  (needs a drawn sprite);
- picking a second enemy **adds** his range instead of replacing it, and the
  marked ranges stay while you plan a move, as recent Fire Emblems do; and
  the Units list gets a page of enemies, boss first, that jumps the cursor
  to one (about 120 and 200 lines).

### 2. What wakes guards?

A rough model of the start of each map (one unit alone, nobody moving in its
way; not how people play) says how often a spot that draws anybody draws
only one or two enemies: 52% in Chapter 1, 65% in Chapter 2, 24% in
Chapter 3, 47% in Chapter 4.

- **A. One by one, as now.** Luring one enemy out is a classic Fire Emblem
  skill, and careful players like it. Downside: the safest play is also the
  slowest, and a guard who sits down again looks silly. Cost: none.
- **B. One by one, but once roused he stays awake.** A small step that fits
  "they should advance more often". Downside: you can no longer calm one by
  stepping back. Cost: about 100 lines and a new save version.
- **C. Named posts.** The battle file groups guards ("yard", "gate"); rouse
  or attack one and the whole post comes and stays awake. Like XCOM 2, where
  a group activates together. Setting one off becomes a moment you choose.
  Downside: much harder if you do it by accident, so it is fair only with
  question 1's A or B. Cost: about 200 lines, plus data and balancing.
- **Or describe your own.**

**Recommendation:** B, with C kept for a few named posts in later battles.
Chapter 1 is left out, or gets only "stays awake". Tell him the risk: when
0528 let Chapter 1's one rider wake early, the bots' wins fell from
48 / 53 / 66 to 38 / 26 / 24 of 100 until he was set to hold. In every
option bosses, bodyguards and enemies who never move keep their orders.

### 3. Does each army fight in its own way?

They would still always attack when they can; what changes is whom, and from
where. Each rule must fit in one line of unit info.

- **A. By army.** Red Company is reckless: it ignores the counter and goes
  for the biggest hit. The Hounds gang up: they prefer someone another Hound
  already stands beside. Like Pac-Man's four ghosts, each with one simple
  rule. Downsides: ganging up makes losing someone for good more likely, and
  most battles have one army. Cost: about 250 lines.
- **B. By class.** Archers pick the lowest Def, riders go for the back line.
  Like Into the Breach, where each enemy type has its own attack to learn.
  Varies within every battle. Downside: more rules to learn at once. Cost:
  about 300 lines.
- **C. Named enemies only.** Like the captains of Shadow of Mordor, with
  their own strengths and fears. Downside: rarely seen. Cost: about 150
  lines.
- **D. One mind for all, as now.** Cost: none.
- **Or describe your own.**

**Recommendation:** A, only those two armies as a first step. The wardens
appear in one of the 14 battles and the privateers in two side battles, so
theirs can wait. If he wants enemies who **refuse** a bad trade, say that it
reverses the rule "an enemy that can attack always does" and makes them
stand still more.

## Scope

**In:**
- Asking the questions and recording the answers in a new
  `docs/design/enemies.md` (orders, waking, temperaments; Nick's words
  quoted), with its row in `docs/design/README.md`; 1's marked ranges
  and enemy page also in `turn-structure.md`.
- GDD Part 3 (*Enemy behavior*) and Part 8 (side panel, unit info, map
  menu), through the `content-change` skill.
- Build tickets (`write-ticket`) for what he picks, one per question.
- One more ticket, for a fix that needs no question (*the agent's starting
  rule*): a `Healer` heals only when at least half of what the spell would
  restore is used, or when the heal lets the ally survive the strongest
  single attack that could reach him next phase; else he plays on as if
  nobody were hurt. `blocks: ["1444"]` unless 1444 is done, since it may
  place the first healer.

**Out (do not do):**
- Any code or battle data.
- Enemy casters and healers, how many and where: 1444. Enemies who use
  the ground on purpose: 1692. How bosses fight: 1697.
- Showing the enemy's turn ahead, or whom an enemy will attack.
- How the danger zone and HP bars look (1716).

## Implementation steps

1. Read `ai.rs`'s module docs, 0528's Completion notes, *Threat arrows* and
   the GDD parts. Correct "today" if 1444, 0868 or 1051 changed it.
2. Make question 1's mockups, one battle in all options.
3. Ask, record, update the GDD.
4. File the build tickets. They must say:
   - Question 1: `core` has one function that tells a unit's order now and
     the tiles that rouse it, shared with `wakes`, so the words can't drift
     from the rule; map marks go through the map scene and every skin
     (ADR-0038); no key is named in a text; the Playdate's panel is covered.
     Marked ranges on dark floors count only enemies the player sees. If
     1420 is done, use its queries.
   - Question 2, B or C: a saved "roused" flag (`SAVE_VERSION`, golden
     saves) and an event for the screen.
   - Question 3: a row of `AiWeights` per temperament in `ai.ron`; 1051's
     cache, if done, keys on it.
   - Questions 2 and 3 move the bots' bands and break recorded wins. Time
     them with 1444's rebalance so that is done once; if they come later,
     they re-run it. Chapter 1 must stay in its bands (1693).
5. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `docs/design/enemies.md` holds the three answers in Nick's words, each
      with its rule and a worked example, numbers marked *tunable*, and is
      in the design README's table.
- [ ] A build ticket exists for each answer that changes the game, with the
      points of step 4 that apply, and one ticket has the healer fix.
- [ ] No answer is recorded that breaks "always attacks" or the threat
      arrows' rule without Nick having been told so.
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11).
- [ ] No picture of the game is committed here.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build tickets name their own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
