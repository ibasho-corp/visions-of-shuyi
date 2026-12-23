---
id: "1703"
title: "Decide: what a delve asks of the player: finding the hole, enemies in the dark, using what you find, and why go deeper"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1281"] # its corner line, stop and flow show the hole and the finds
nick_input: decision
completed:
---

# 1703 — Decide: what a delve asks of the player

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Delves' rules are
decided (`docs/design/delves.md`, 0088) and half built (1277, 1278); 1281
builds the screens next. Playing the rules through on paper shows five gaps
that the code filled by itself. Nick never saw them as questions; some are
listed as Claude's starting rules in 1277's and 1278's Completion notes.

**What the game does today:**

- **The hole is marked from turn 1.** `delves.md` puts it "somewhere on each
  floor, in the dark", but `BattleScreen::add_ranges`
  (`crates/ui/src/screens/battle/mod.rs`) always tints it, and the tint is
  drawn over the dark (`crates/ui/src/map_view/darkness.rs`). Nick's 0088
  mockups had the hole painted in, so this is a gap, not a broken rule. The
  audit simulated 4,000 empty 14 × 10 floors, the party walking as one group
  (Mov 5) with no enemies in the way. A marked hole is reached within 4 turns
  on 94% of them and within 5 on nearly all, so the 7-turn cave-in hardly
  matters. A hole that must be found: 74% within 4 turns, 98% within 6 and
  nearly all within 7.
- **Enemies who see nobody stand still** (`crates/core/src/ai.rs`, module
  doc). Sight is 2 tiles and shared by the side, so a floor is either all
  statues or all charging. The eyes and the red glow warn of a danger that
  never comes.
- **Finds vanish between floors.** `Campaign::take_haul`
  (`crates/core/src/delve.rs`) moves every chest item into the haul after a
  won floor. A Potion found on floor 1 can be drunk there; on floor 2 it is
  gone from the pack until the party is home, though HP carries down.
- **Every floor is the same.** `DelveDef` has one level, enemy list, enemy
  count and loot list for all 6 or 9 floors, and the generator places only
  bare floor, walls and closed doors. No tile is better to stand on than
  another, and nothing burns, floods or freezes until a unit brings it.
- **Going on costs almost nothing.** Reaching a Way Out floor saves the haul
  in the retry point, so `Go on` risks only a Classic death, never what was
  found before the stop.
- **Chests come back.** A delve can be entered any time with new floors, so
  its chests (and the generic material 1098 adds to each floor) never run out. 1276's balance check
  assumes the total is finite.

## Nick input

**Decision** (the `ask-nick` skill). Message 1 now, before 1281. 1457 (moving
into or near an enemy you can't see) asks about the same dark floors: if it is
open, ask it in the next message of the same sitting; it stays its own ticket
and PR. Show questions 1 and 2 as picture-look mockups of one dark floor over
a few turns.

### Message 1

**Question 1. Do you see the hole from the start?**

- **A. Marked from turn 1**, as built, like the exit of a Fire Emblem escape
  map. No cost. The floor is a short walk to a known tile.
- **B. Hidden until one of your units sees it**, then marked for good, like
  the stairs in Pokémon Mystery Dungeon. Exploring becomes the point, and the
  7 turns matter. More floors will cave in, which he worried could be "too
  unfair"; the bots check it. *Cost:* about 60 lines.
- **C. Hidden, with a vague hint of its direction** at the edge of your
  light, never a tile. Kinder than B, but a second hint beside the eyes.
  *Cost:* B plus about 60 lines and a round of mockups.
- **Or describe your own.**

*Recommendation:* B, with C kept back in case playtests show aimless wandering.

**Question 2. What do enemies do while they can't see you?**

- **A. They wait**, as built. Fair and simple; the dark is only a curtain.
- **B. They drift toward you**, knowing only what you know of them: a rough
  direction, from at most 10 tiles, never your tile. Lingering gets
  dangerous. On a floor this small, most of them may drift at once. *Cost:*
  about 20 lines.
- **C. Some sleep, some hunt.** Sleepers wait until they see you or are hit;
  hunters act as in B. Mystery Dungeon games mix sleeping and wandering
  monsters. Floors have safe and dangerous corners, but the player can't tell
  which kind is near. *Cost:* about 80 lines.
- **Or describe your own.**

*Recommendation:* B first; C if the bots or a playtest find it too much. Say
plainly that in B and C an enemy's first visible act may be an attack out of
the dark, with only the eyes or glow as warning, and ask whether "they act
only on what their own units see" still holds for him.

**Question 3. Can you use what you find on the way down?**

- **A. Locked until home**, as built, but shown as put away. The haul stays
  one clear prize; a Potion you can't drink feels bad.
- **B. Potions and other consumables are yours at once;** weapons, gold and
  materials wait in the haul. Mystery Dungeon games let you use what you pick
  up. It makes long delves a little easier. *Cost:* about 30 lines.
- **Or describe your own.**

*Recommendation:* B. A retry still gives back everything as it was.

### Message 2 (now if Nick likes, else after he has played a plain delve)

**Question 4. Are deeper floors harder and richer?**

- **A. The same all the way**, as built: a place to train. No reason to go on
  but more of the same.
- **B. Each stretch of three floors has its own level, enemies and chests**,
  the better finds deep, as in many dungeon crawlers. The number of enemies
  stays the same on every floor (his rule). The map's `Lv 8` becomes a range
  (`Lv 8–10`). *Cost:* about 80 lines.
- **Or describe your own.**

*Recommendation:* B.

**Question 5. What is the ground like?** (Two or three mockups.)

- **A. Bare stone everywhere.** No cost; six to nine floors look and play
  alike.
- **B. A kind of floor for each stretch**, made only from ground and element
  states the game already has: flooded (ice makes paths, lightning is
  dangerous), overgrown (forest burns and gives light), an old mine (oily
  ground, 2–4 kegs). More to learn and to balance. *Cost:* about 200 lines.
- **Or describe your own.**

*Recommendation:* B, in the same table as question 4.

**Question 6. What waits at the bottom, and do chests refill?** For a delve
with no beast (`delves.md` leaves the bottom open).

- **A. Nothing special, and chests always refill.** Simple, but it can be
  farmed, and he doesn't want "a total grinder game".
- **B. One named prize the first time;** ordinary chests refill on every
  visit. A goal, but still farmable.
- **C. One named prize the first time, and a chest's find comes only from
  floors you clear for the first time;** later visits give EXP and gold only.
  Nothing to farm; returning is less exciting. *Cost:* about 80 lines.
- **Or describe your own.**

*Recommendation:* C, which keeps 1276's total finite.

## Scope

**In:**
- The questions; the answers in `docs/design/delves.md` (*The hole down*, *The
  dark*, *Hints*, *Loot*, *Floors*, *Coming back*, *Open sub-questions*),
  Nick's words quoted.
- Build tickets, and 1281 brought in line. For message 1's build:
  - *The hole:* besides the tint, the AI's exit walk (`escape_area` and
    `walk_of` in `ai.rs`) and the personas
    (`crates/bots/src/persona.rs`, which read `Objective::WayDown`) know the
    hole's tile; they must explore until their side has seen it. The bots
    then check the 7 turns.
  - *The enemies:* `explore_targets` in `ai.rs` already does this walk for the
    bots. For enemies it must run only when there is a hint: with none it
    heads for the farthest dark tile. It takes one direction from the side's
    center, so check how spread-out enemies move. A property test: no enemy
    acts on the exact tile of a unit its side can't see.
  - *The finds:* `take_haul`; items found in battle already ignore the pack's
    cap (`BattlePack::gain`), so say what a full pack does at a stop.
- GDD Part 6 (*Dungeon delves*), by the `content-change` skill.

**Out (do not do):**
- Any code.
- The pure retry, the equal enemy count, the 7 turns, the two hints: decided.
- Noise cues, streak bonuses, special rooms, a choice of two holes, equipping
  found weapons on the way down.
- Moving into a hidden enemy, peeking (1457); braziers and light (1445); a
  beast's lair (1280).

## Implementation steps

1. Read `delves.md`, 1277's and 1278's Completion notes and the code above.
2. Make the mockups and ask message 1. Offer message 2; if he would rather
   play first, file questions 4–6 as a new decision ticket, `blocked_by`
   1281, with `blocks: ["1276"]`, and this ticket is complete without them.
3. Record the answers; file the build tickets and put them in 1281's
   `blocked_by` where its screens show their result.
4. If question 6 is answered, make 1276's "the haul is finite" and 1098's
   amount of generic material per won floor match it (if 1098 is done, put the
   change in the build ticket).
5. If question 5 is answered, make 1445 match: its Context says a generated
   floor is bare stone, where nothing burns until oil is put there.
6. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `delves.md` holds the answers to questions 1–3 in Nick's words and as
      rules with an example, numbers marked *tunable*.
- [ ] Questions 4–6 are answered there too, or are in a decision ticket that
      waits on 1281 and blocks 1276.
- [ ] Each answer that changes the game has a build ticket with its tests,
      and 1281 and 1445 match.
- [ ] GDD Part 6 is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the
      PR says why its text is still right.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build tickets name their own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
