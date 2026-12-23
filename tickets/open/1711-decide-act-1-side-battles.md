---
id: "1711"
title: "Decide: one idea of its own for Act 1's side battles: a three-way fight, loot on the map, people to help"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1711 — Decide: one idea of its own for Act 1's side battles: a three-way fight, loot on the map, people to help

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Act 1's fixed
skirmishes (1071) are short fights on small maps that differ mostly in
where the road runs. Most of what would give each one an idea of its own
is already built and unused:

- **Millhaven Road** (`millhaven_road`). Its intro scene sets up a
  three-way fight: the optional sub-boss (`prizefighter`) against the
  patrol in a ring around him, and against the party. In the battle he and
  the patrol are one side and never fight each other: 1071 was built when
  the rules had no three-sided fights. They do now. `Faction::Beast` (1095, `crates/core/src/unit.rs`) is hostile to
  everyone and has its own phase, and a battle file can give a unit that
  faction (`faction` in `crates/content/src/battle.rs`). The bots' tuning
  took the ring down to level 1.
- **Smugglers' Cove and the Salt Road** (`smugglers_cove`, `salt_road`).
  Both are `Rout()` against 7 and 5 plain enemies, with no reinforcement,
  trigger, battle note or chest. The cove is the battle "with loot", but
  the loot (800 gold, an Elixir, two Potions) is paid after the win by
  `clear_gold` and `clear_items`. Chests are built (map `features`, the
  `Open` action); only Chapter 3's map has any. The Salt Road guards a
  path, so every player must win it; the cove is optional.
- **Green units.** Their phase, AI, arts, carried items (0513) and EXP
  pool are built, and no real battle has one; only the test battle
  `test_green` does. `turn-structure.md` (*Open sub-questions*) leaves
  "whether losing one can lose a map" until such a map is designed.
  1090's Pilgrims' Road, with pilgrims at the post, and 0852's Chapter 6
  battle, which ends at a friendly army's lines, are the first two.

**Aldwater** isn't asked about: its river and ice are its idea
(`magic.md`'s Chapter 4 table, built by 1444).

1090 doesn't wait for this: it goes ahead on today's rules, and follows the
answer if that comes first.

## Nick input

**Decision** (the `ask-nick` skill, at most three questions a message):
questions 1 to 3 in the first message, with a picture of each battle's map
(`cargo shuyi frame-png --battle <id>`); 4 and 5 in the second, whose maps
don't exist yet.

### 1. Millhaven Road: does the fighter in the ring fight everyone?

- **A. A real three-way fight.** He is a side of his own, with his own
  phase, and he and the patrol fight each other too. Fire Emblem: Three
  Houses' Battle of the Eagle and Lion also has three armies on one field.
  The player chooses who gets worn down first. Downside: less in the
  player's hands, and he can take a fall, or a kill, the player wanted.
  Cost: about 300–600 lines, with a new recorded win.
- **B. A, with his wager counted.** If the party beats more men than he
  does, he counts as beaten. Downside: a rule and a counter for one
  battle. Cost: about 200 lines more.
- **C. As it is.** He and the patrol fight only the party. Cost: none.
- **Or describe your own.**

**Recommendation:** A.

Say these *starting rules* of A in the message, so he can change them:

- The recruit rule stays: he must be beaten before the patrol's leader
  falls. It counts **whoever struck the blow** (the rule doesn't look at
  who did it; today only the party can).
- Beating the leader still wins, even if it is he who does it, and he is
  then missed, as today.
- The third side needs a name and a color fit for a person, not
  `BEAST PHASE`. Offer two or three.
- When the battle is won he leaves the map with the patrol. (Today only
  `Enemy` units flee, `flee` in `crates/core/src/battle.rs`; a beast
  stays.)

Don't offer a fighter who starts as a friend and turns on the party: nobody
changes sides during a battle (`battle-scenes-and-recruitment.md`).

### 2. Smugglers' Cove: what else is there to do?

- **A. The loot is chests on the map**, by the huts and the boats: the
  same gold and items, but someone has to go and open them. Downside: with
  no clock, a player can leave one smuggler alive and collect everything,
  so it asks for a detour more than a risk. Cost: small, data only.
- **B. A cask race.** Smugglers carry casks to the boats; each one stopped
  is loot. Fire Emblem's thieves make off with treasure in the same way.
  The liveliest, and loot can really be lost. Cost: about 300–500 lines
  (carrying, the AI, a picture).
- **C. Plain,** as today.
- **Or describe your own.**

**Recommendation:** A.

### 3. The Salt Road: what else is there to do?

- **A. A runner.** The man at the march stone runs for the hut to raise
  the alarm. Stop him and the rest stay at their posts; let him through
  and they all come at once. Downside: every player must win this fight,
  and it gets harder for those who miss him. Cost: a new enemy order and
  a way to wake others, about 200–400 lines; less if 1694's question 2
  (what wakes guards) brings named posts.
- **B. Plain,** as today. The Act 1 playtest (1064) already asks whether
  the guards on the road feel like a chore.
- **Or describe your own.**

**Recommendation:** B until he has played it.

### 4. Pilgrims' Road (1090): do the pilgrims count?

Ask first whether the wardens there would strike a pilgrim. If not, the
pilgrims are in no danger and stay scenery.

- **A. A bonus.** Each pilgrim standing at the end adds to the reward;
  losing them never loses the battle. Gentle, but close to what he turned
  down for Chapter 2's village: "it should be a real race not an optional
  one".
- **B. A minimum, and a bonus past it.** Too few left and the battle is
  lost: Chapter 2's houses, with people. XCOM 2's attacks on havens also
  ask for a minimum of civilians saved. Downside: one more way to lose a
  fight every player must win.
- **C. Scenery.** Drawn, not in the battle.
- **Or describe your own.**

A or B costs about 500–700 lines. In both, the pilgrims **stay where they
are**: helpers who walk into danger are what players most dislike about
protecting people.

**Recommendation:** B with a low minimum, since that is the rule he chose
for the village.

### 5. Chapter 6's battle (0852): allied soldiers near the exit?

- **A. Yes, and losing them never loses the battle.** They hold the
  friendly line, moved by the computer in the Other Phase, so that reaching
  them changes the fight, as Fire Emblem's green armies do. Downside: one
  more phase to watch each turn. Cost: small, map data on top of 0852.
- **B. Yes, and the battle is lost if they all fall.** A reason to hurry.
  Downside: a loss the player can't fully control. Cost: the losing rule
  of question 4's B, shared with it.
- **C. None.**
- **Or describe your own.**

**Recommendation:** A.

## Scope

**In:**
- The five questions; Nick's words and the rules in
  `docs/design/turn-structure.md` (sides, goals, the open sub-question on
  green units), `battle-scenes-and-recruitment.md` (the recruit rule) and
  `world-structure.md` (fixed skirmishes); `docs/design/README.md`. What
  tells the story goes in the private `story/design/`, not here.
- The GDD's part 3 (sides, objectives) and part 6 if a system changes
  (AGENTS.md rule 11, the `content-change` skill).
- **1090**: a goal chosen on purpose for each of its four battles (below),
  and a `blocked_by` on any rule it now needs.
- **0852**: the allied soldiers, or a line saying there are none. It is
  ready to be worked and doesn't wait: if it is already done, a build
  ticket adds them.
- **1444**: a line naming the battles that change, so that the elements
  and the new ideas are balanced once if both are still open. Either
  order works.
- Build tickets for what he picks, one per rule.

**Out (do not do):**
- Game code and content.
- A shop on a battle map, enemies who drop an item, escorts who walk, and
  units the player borrows.
- Any new or reworded script line (0766).
- Stars (0046), random skirmishes (1708), which enemies hold or come
  and what wakes them (1694), side quests (1083).

## Implementation steps

1. Read the battle files named above, 1071's Completion notes and the
   scenes around these battles (`assets-private/content/dialogue/`). A pick
   must fit the scenes as written. Check these, and where one doesn't fit
   say so in the question, or list the line for the writer:
   - the cask race (2B) against `ch05_cove_victory`: it can't end with
     every cask gone;
   - the pilgrims (4A, 4B) against `ch07_pilgrims_road_victory`;
   - the three-way fight (1A) against `ch04_prizefighter_fell` and
     `ch04_millhaven_road_victory`, which take for granted that the party
     beat him; and `ch04_prizefighter_engage`, whose `CombatStart` trigger
     plays on his first combat with anyone, a patrolman included (its
     `against` names one character, not a side).
2. Ask. Record. Then, in a third short message, show him one table with a
   proposed goal for each of 1090's four battles, using the objectives the
   game has (`Rout`, `DefeatUnit`, `Seize`, `Survive`, `Escape`) and what
   he just picked, so that they don't all end up as "defeat everyone".
3. Write the build tickets. Each says that its battle's bot bands and
   recorded win (`crates/ui/tests/it/fixtures/*_winning.ron`) are redone.
   Notes for them:
   - *Three-way:* `Faction::Beast` also decides the banner
     (`battle.banner.beast_phase`), the panel's name, the color and
     `flee`; whether to add a faction or give this one a per-battle name
     is technical. Check EXP, arts and the bots' judgment of a target
     that others also attack.
   - *Chests:* the bots may walk past them (1706).
   - *Pilgrims:* `judge` in `crates/core/src/battle.rs` knows the lead,
     the party and the village; a battle file refuses `Neutral` units;
     green `noncombatant` ones exist.

## Acceptance criteria

- [ ] Each question has Nick's answer, verbatim, and a rule in the design
      docs concrete enough to build.
- [ ] 1090 names a goal for each of its four battles, and 0852 and 1444
      carry the picks that touch them.
- [ ] A build ticket exists for each battle or rule that changes, or the Completion notes say
      that none is needed.
- [ ] The GDD part this changes is updated, or the ticket changes no game
      system.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs and tickets only).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
