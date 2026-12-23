---
id: "0867"
title: "Chapter 2's houses within reach, as 0082 decided"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: blocked
blocked_by: ["0082", "0336", "1634"]
blocks: ["1064"]
nick_input: answer-first
completed:
---

# 0867 — Chapter 2's houses within reach

## Context

Nick played the Act 1 build (Chapters 1 to 4) on 2026-11-08:

> "ch2 houses are hard to get to for all 5. We should have more houses.
> Or introduce an early, weak flying unit"

Chapter 2, Kell's Ford (built by 0848). Its files are private:
`assets-private/content/maps/ch02.map`,
`assets-private/content/battles/ch02.ron`; beat sheet
`assets-private/story/chapters/ch02.md`:

- **Five houses:** (3, 2) and (12, 6) on the north bank; (11, 10),
  (4, 11) and (17, 13) on the south bank. The river is rows 7–8; the
  crossings are the ford road at x 9 and the bridge at x 19. Water costs
  a foot unit 5 and stops mounted and armoured units.
- **The rule:** save at least 3 (Evacuate on the house's tile, or keep
  the raiders off until the boss falls) **and** defeat the boss (`objective`
  and `village: (minimum: 3, rewards: [...])` in `ch02.ron`: the 4th
  house saved gives the Fordwarden's Spear, the 5th an Elixir).
- **The raiders' race** (the battle file's header; 0082 has the turns
  each unit needs): no house burns on the Hounds'
  first turn. On their second, the raider in the south-west corner
  reaches the west house and the one on the bridge road the south-east
  house; on their third, the one from the north-east reaches the big
  house by the water, then goes on to the north-west one.
- **The party** starts at the south end by the ford road (x 7–10, y
  13–15): the lead (Mov 5), Hollis (4), Tamsin (7), Aske (5), Maud (5),
  Rue (5). There are no fliers in Act 1: the Flier class is tier 3
  (`classes.ron`, `flier`; `docs/design/progression.md`, *Fliers
  are late-game*).
- Scenes tied to a house: `ch02_house_keeper`, Maud at the house by the
  ford (`UnitEntersArea` at (11, 10), in `ch02.ron`).

**0082** asks Nick how to put the houses within reach, what a fast boss
kill does to them, whether the ground gets cover and village things, and
whether this boss answers at two tiles; this ticket builds the answers.
What the battle *shows* (raiders, burning and saved houses) is 0094's.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)): the race above is today's, and the scope
takes in all of 0082's answers and Chapter 2's half of 0336 (the deep
river), so the chapter is recorded and balanced once. It waits for
1634, which fixes the bots this ticket is judged with. Today a persona rarely weighs Evacuate while
another unit can attack, and may wait on a house's tile instead, which
saves nothing; and Normal doesn't know its limit of 3 items, so its
Chapter 2 success rate reads low. Judge the houses and the bands only
with the fixed bots, starting from 1634's table in `docs/playtesting.md`.

## Nick input

**Answer first:** ticket 0082. Nothing else is asked here. Verified by
the bots, the Chapter 2 winnable test and `cargo shuyi frame-png`
pictures of the map, linked from the PR; what is left to judge by playing goes on
the Act 1 playtest's checklist (1064).

## Scope

**In:** what 0082 decided, and the deep river. If 0082's answer is to leave
the battle as it is, there is nothing to build but the river. Where each
likely shape goes:

- **More houses, or houses moved nearer:** `H` tiles in `ch02.map` (the
  map's picture look draws a `house` tile from the tileset with no other
  work; check the glyph and sprite pictures), the `village` minimum and
  `rewards` in `ch02.ron` (a reward per house past the minimum, as 0082
  says), and the raiders: their starting tiles or count so the race still
  reads as the file's header says (rewrite the header for the new race).
  The raider rule (`crates/core/src/ai.rs`, rule 5 in the module doc)
  finds every standing house, so it needs no change.
- **A lower minimum** (e.g. 3 → 2): the `village` minimum alone.
- **Raiders later or slower:** their tiles or the number of raiders.
- **The river deep** except the ford (x 9) and the bridge (x 19), as 0099
  decided, in the same change as the houses: 0336's `deep_water` for the
  water and its `ford` tile for the road over it (0336 leaves this map to
  this ticket). Run the reach test below on the deep river:
  the two north houses are farther than on today's map.
- **The boss and the houses:** his tile and his guards', the turn he
  arrives (`reinforcements`; then a test that the battle isn't won before he
  is on the map), or, if 0082 changes the rule, the rewards
  only for evacuated houses (`reward_village` in
  `crates/core/src/battle/village.rs`, the objective's Bonus line, tests).
- **Cover and village things,** if picked: forest tiles in `ch02.map`, and
  `props` as `ch01.map` has them. Barricades only if 0337 is done: if 0082
  picks them, add it to `blocked_by`.
- **The boss's answer at two tiles,** if picked: a throwing axe (an item row
  and its icon) in his second slot, with a test that he strikes back from
  two tiles; or his Wind art, which is 1444's to add.
- **An early, weak flier.** A new playable flier is a story and class
  decision (0082's): a new tier-1 flying class (`classes.ron`, `tags:
  [Flying]`, bows ×3 against it) and a new named character, or a green
  ally. If 0082 picks it, this ticket does **the battle side only**: the
  class data and the unit's slot in Chapter 2. The character's join
  scene, sheet, face and map sprite are their own tickets
  (story-writing, art), listed in the Completion notes and in
  `blocked_by` if the battle needs the scene first; `progression.md`'s
  *Fliers are late-game* is rewritten with Nick's words.
- In every case:
  - `ch02_house_keeper`'s area still on the house by the ford, or moved
    with it; every trigger in `ch02.ron` still fires in the recorded
    playthrough.
  - The beat sheet (`assets-private/story/chapters/ch02.md`, *The battle*) and the
    script don't name a count of houses today; keep it so.
  - Content goes through the `content-change` skill (a private pull request
    and its pin file).
  - **Re-balance, once, with everything above in:** record Chapter 2 and
    every later battle again. The armies come from the bots' lines (`cargo
    xtask bot-wins ch02` does Chapter 2 and all after it); the replay
    fixtures are recorded by the winnable tests, whose headers say how
    (`crates/ui/tests/it/ch02_winnable.rs` to `ch05_winnable.rs`), where
    the change breaks them. Then the bots on Chapter 2, both seed ranges,
    inside their bands (`cargo xtask playtest ch02 --bot all`; `cargo shuyi
    autobalance --stage ch02` if it leaves them), and on every later battle
    with its new army. Tables in `docs/playtesting.md`, with the
    houses-saved spread before and after (how many of the 24 wins save 3,
    4 and 5, and on which turn).

**Out (do not do):**
- **0481** (the objective shown when a battle starts): done. Its lines
  (`Lose: 3 of 5 houses burn`, `Bonus: Save 4 or 5 houses for
  rewards`) are built from the battle file's minimum and rewards, so a
  new minimum shows by itself; its snapshots use lines of their own, so
  nothing needs refreshing.
- **0528** (enemies close in): done. Keep its `Hold` units (the boss's
  guards and archer, the rider), unless 0082 moves the boss.
- The elements on this map (1444, which also puts Chapter 2 in its bands).
  Either order: whichever lands second records and measures it again.
- The terrains themselves, their look and every other map (0336).
- The tileset this map is drawn with (1726). Either order: whichever comes
  second keeps the other's change.
- The marks for raiders and saved houses, and the fire (0094).
- Bringing a later chapter back into its bands, if its new army moves it:
  Chapters 3 to 5 are 0876's. Put the numbers in the PR.
- The house's look in the picture look (picked in 0471, imported by 0460).

## Implementation steps

1. Read 0082's answer, 0848's done ticket, `ch02.ron`, `ch02.map`, the
   village rules (`assets-private/story/design/turn-structure.md`, *Save
   the village*), and the Chapter 2 winnable test.
2. Change the map (houses and river together) and the battle file as 0082
   decided; rewrite both files' headers to say the new race and river. Run
   the reach and river tests before recording anything.
3. Record Chapter 2 and every later battle again, run the bots (with
   1634's fixes in), autobalance if needed, record the tables beside
   1634's.
4. `frame-png` pictures of the new map in the picture look, for the
   private repository's `pictures/` (never committed here).

## Acceptance criteria

- [ ] The map and battle file are what 0082 decided, on the deep river.
- [ ] A test: from the party's start, the houses 0082 asked to be
      reachable are (e.g. the turns a unit of the party needs to stand on
      each house, by `movement::reachable`, under the number 0082 gave).
- [ ] The river can't be waded: a test that a foot unit crosses only by the
      ford or the bridge.
- [ ] The winnable tests of Chapters 2 to 5 pass; the bots are in their
      bands on Chapter 2, and the PR has every later battle's numbers
      before and after.
- [ ] `docs/playtesting.md` has the houses-saved spread before and after.
- [ ] `frame-png` pictures of the new map are in the private repository's
      `pictures/`, and the PR says where.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the reach and river tests above; the winnable tests of
  Chapters 2 to 5; the content tests (the map loads, the village has its houses).
- The bots' playtest runs (reported in the PR).

## Completion notes

*(Filled in by the session that completes the ticket.)*
