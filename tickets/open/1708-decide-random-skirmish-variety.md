---
id: "1708"
title: "Decide: random skirmishes: how often they come, what makes each one different, and who you bring"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1064"]
blocks: ["0047", "0522"]
nick_input: decision
completed:
---

# 1708 — Decide: random skirmishes: how often they come, what makes each one different, and who you bring

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Random skirmishes
are the training fights on cleared world-map places
([`world-structure.md`](../../docs/design/world-structure.md), *Random
skirmishes*; ticket 1008). That document and GDD part 6 leave their numbers
open until the world map has been played, so this waits for the Act 1
playtest (1064). It comes before 0047 (Visions), whose cards must fit
whatever fights exist, and before 0522 (the generator's layouts).

**What the game does today** (2026-12-22; 1633, 1706 and 1444 come before
this ticket and change the pool, so step 1 checks the list again):

- **How many.** Only a newly won story battle brings groups, 0 to 2 at a
  time, at most 3 standing (`spawn_skirmishes` in
  `crates/core/src/worldmap/skirmish.rs`;
  `assets-private/content/skirmishes/act1.ron`). Act 1 as planned has
  four such wins on its map (Chapters 4 to 7; only 4 and 5 are built). In 200,000 simulated runs, a player who
  clears every group meets 4.0 in the whole act, and one win in three
  brings none. A player who ignores them never sees more than 3.
- **Old groups.** A group's level can be lowered by a later win, never
  raised. One left from Chapter 4 keeps its old level in Chapter 7 and
  holds one of the three places.
- **Which fight.** One of 3 battle files, drawn with repeats and without
  looking at the place. `random_skirmish` (`crates/content/src/battle.rs`)
  keeps the file's first 4, 5 or 6 foes in file order: 9 possible fights.
  All 18 foes are one faction in five classes, with no caster.
- **The goal.** `pool_fits` (same file) refuses anything but Rout.
- **Who fights.** Everyone with a slot is placed
  (`Campaign::battle_setup`). No screen lets the player choose. GDD part 4
  lists the choice and its limits as open. Delves already decided it for
  themselves: 3 to 6 units, the lord always in
  ([`delves.md`](../../docs/design/delves.md)); 1281 builds that picker.

## Nick input

**Decision** (the `ask-nick` skill), two messages of three questions. Show
the numbers above in plain words, and what 1064 said: did he want a
training fight and find none? The level cap stays in every option.

### First message: how often

**1. How many groups appear?**
- **A. As now:** 0 to 2 after a story win. Rare, so each is noticed, but
  an army that is behind may have nothing to fight. Cost: none.
- **B. At least one after every story win,** and winning a fixed skirmish
  or side quest may bring one too. More to do between story battles, and
  more EXP and gold in the act. Cost: small (about 40 lines).

**2. Can the player call a fight?**
- **A. No.** The map decides. Cost: none.
- **B. A town sells a way to bring a group to a cleared place,** like the
  Reeking Box in Fire Emblem Awakening. Training is there when wanted and
  gold has one more use, but a rich army can train as long as it can pay,
  up to the level cap. Cost: medium (about 200 lines). What else gold buys
  is 1700's question: check its answer first if it has one.

**3. What happens to a group the player left standing?**
- **A. It keeps its old level** (now). Easy later, and in the way.
- **B. It rises to the new cap** after each story win. Always worth
  fighting; it can't be saved up as an easy one.
- **C. It leaves** at the next story win, and new ones come. The map stays
  fresh, but a fight can be missed.

Cost of B or C: small.

**Recommendation:** 1B, 2B, 3B.

### Second message: what kind of fight, and who goes

Pictures: the three maps, and one mockup of a place with its own foes.

**4. Do the foes and the field belong to the place?**
- **A. No** (now): any fight anywhere.
- **B. Each place has its own fields and foes.** Who roams there is drawn
  from a list instead of always the same first few. The player learns what
  to expect where. It is still three fields until more are made; two or
  three more per act would help. Cost: medium (about 200 lines, plus maps).
- **C. The place's own small battlefield, from another side,** as Fire
  Emblem Awakening's skirmishes return to a chapter's map. No new maps and
  a familiar field, but only the small ones suit 4 to 6 foes. Cost: medium.

**5. Must every one be "beat everyone"?**
- **A. Yes,** as in Fire Emblem's own skirmishes; Visions (0047) bring the
  conditions. Cost: none.
- **B. Some are "beat the leader, the rest run",** which the story battles
  already teach. Faster and more pointed, but whoever runs pays no EXP.
  Cost: medium (about 150 lines, plus new balance runs).

**6. Who picks the team, in the whole game?**
- **A. Nobody** (now): everyone always fights. Nobody falls behind, but 7
  to 9 units against 4 to 6 weaker foes is probably a walkover (say
  what 1706 measured), and later armies may outgrow the maps.
- **B. Side fights take a small team you pick,** 4 to 6 with the lead
  always in; story battles field everyone. Reuses the delve's picker. Who
  stays home earns no EXP or support points, so with few fights a small
  team trains the weakest units slowly. Cost: medium (about 250 lines).
- **C. Every battle with Preparations has a number of places to fill,** as
  most Fire Emblem games do. The most familiar, but every story battle has
  to be balanced again. Cost: large.

**Recommendation:** 4B (with 4C where a place's field is small), 5B, and 6B
now, with 6C asked again when an army no longer fits its map.

**Or describe your own**, for each.

**Told to him, not asked:** the same field isn't drawn again until all the
others that fit have been used; a drawn group always mixes roles (never all
archers); if he picks 6B, the picker remembers the last team.

## Scope

**In:**
- The two messages, and Nick's answers, his words verbatim, in
  `docs/design/world-structure.md` (*Random skirmishes*); question 6 also in
  `docs/design/weapons-and-items.md`'s Preparations rules. The table in
  `docs/design/README.md` names the ticket.
- Which foes roam which part of Act 1, if he picks 4B: that is story, so it
  is recorded in the private repository's `story/design/`, never here.
- GDD part 6 (*Random skirmishes*, open questions) and part 4 (the
  deployment open question).
- The build tickets (`write-ticket`), and these open tickets updated: 0522
  (its layouts serve the answers, or it is proposed for closing if 4C wins),
  0047 (which goals its cards must fit), 1279 if still open (its tracks
  come from won skirmishes).

**Out (do not do):**
- Building any of it.
- Fights that start on the road, fields built while the game runs, foes that
  scale with the team's size, and a thief to chase.
- Visions' cards (0047) and rewards (0048); fixed skirmishes and side
  quests (1711).
- What the map's panel says about a group: 1710.
- The missing slots of two army members: 1633.

## Implementation steps

1. Read 1064's answers, `world-structure.md`, `delves.md` and
   `playtest-bots.md` (*Skirmishes have their own bands*). Check every line
   of *What the game does today* against the code and the pool files, and
   correct it before it goes in a message. Question 6's "walkover" is
   settled by 1706's runs of the real army against the pool
   (`docs/playtesting.md`).
2. Render the pictures (`cargo shuyi frame-png`, `--battle act1_random_ash`
   and the other two); the mockup goes in `assets-private/pictures/`.
3. Ask, first message then second. Record and update the documents.
4. Write the build tickets. Tell them: the drawn foes and team are saved in
   `RandomSkirmish` and `WorldState` with a serde default, so old saves
   load; `pool_fits` must hold for every possible draw, not only for the
   file's first foes, and ADR-0104 is updated if it says otherwise; the
   team picker is `blocked_by` 1281.

## Acceptance criteria

- [ ] All six answers, with Nick's words, are in the design files named above.
- [ ] Each answer that changes the game has an open build ticket with its
      `blocked_by`; 0522 and 0047 say what they now build on.
- [ ] `cargo xtask ticket-lint` passes.
- [ ] GDD parts 4 and 6 are updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
