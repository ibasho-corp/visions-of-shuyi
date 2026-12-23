---
id: "1629"
title: Each new campaign gets its own seed for random skirmishes and delve floors
type: bug
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1629 — Each new campaign gets its own seed for random skirmishes and delve floors

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

[`world-structure.md`](../../docs/design/world-structure.md) (*Random
skirmishes*) says 0–2 random groups **may** appear after a story battle.
In the game they are the same for every player. `Campaign::rng` is `None`
in a new campaign, and both users fall back to seed 0 with
`self.rng.get_or_insert_with(|| SimRng::new(0))`:

- `spawn_skirmishes` (`crates/core/src/worldmap/skirmish.rs`): which groups
  appear, where, how many enemies, the reward, the battle's seed;
- `start_delve` (`crates/core/src/delve.rs`): the seed of the visit's
  floors.

*Steps:* start two new campaigns, clear the same places and win the same
story battles in the same order. *Expected:* different groups can appear.
*Actual:* always the same ones, so the Act 1 playtest (1064) would judge
one fixed sequence.

Seed 0 was *the agent's starting rule* of 1008, not Nick's decision. This
ticket replaces it. `core` can't make a seed itself (ADR-0004: no clock).

## Nick input

None. The rolls' odds, numbers and rewards stay as they are.

## Scope

**In:**
- The game's New Game gives the campaign a seed that differs from one
  campaign to the next, also for two started in the same launch.
- The seed is saved, so save, load and retry go on with the same sequence.
- Seed 0 stays the fallback for a campaign without one: old saves, tests,
  bots, headless runs and throwaway campaigns (`battle_campaign`).

**Out (do not do):**
- How many groups appear, the pool, the levels and the rewards.
- The seeds of authored battles, which come from their files.
- Showing or typing a seed.
- The delve's and skirmishes' other bugs (1632, 1633).

## Implementation steps

About 25 production lines in `crates/ui`, plus doc comments.

1. The source: `Ctx::music_seed`. The engine's platform sets it from the
   clock at every launch, and the Playdate's `start::with_content` sets it
   too; a headless run keeps `DEFAULT_MUSIC_SEED`
   (`crates/ui/src/screen.rs` re-exports it).
2. In `crates/ui/src/flow.rs` add a small function that gives the campaign's
   seed: `None` when `ctx.music_seed` is `DEFAULT_MUSIC_SEED`, else
   `splitmix64(ctx.music_seed ^ ctx.clock_ms())` (`splitmix64` is in
   `crate::audio`). The clock is how long the game has run, so a second New
   Game in one launch gets another seed.
3. Where the flow makes the campaign (the `Stage::Lead` arm, beside
   `campaign.tutorial = level`), set
   `campaign.rng = seed.map(SimRng::new)`. Leave `Campaign::new_game` and
   `trpg_content::new_campaign` as they are: the bots and tests call them.
4. `Campaign::rng` is already optional and saved, so `SAVE_VERSION` doesn't
   change.
5. Say the rule in the docs of `Campaign::rng` and of `skirmish.rs`: the
   game sets it at New Game; without one the first use starts from seed 0.
6. In the Completion notes, under `### For the Act 1 playtest (1064)`, say
   that this replaces 1008's line "the campaign RNG starts at seed 0".
   Don't edit 1008 in `done/`.

## Acceptance criteria

- [ ] Two New Games from launches with different `music_seed`s have
      different `Campaign::rng`s, and so do two started at different times
      in one launch.
- [ ] A headless New Game (`DEFAULT_MUSIC_SEED`) has `rng: None`: no
      snapshot, fixture or winning playthrough changes.
- [ ] After a save and a load, the next story victory rolls the same groups
      as without them.
- [ ] A save with no `rng` loads and rolls from seed 0, as today.
- [ ] `core` has no new input or clock.
- [ ] The ticket changes no game system (no GDD part).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/ui/src/flow/tests.rs`): the seed function (default, two
  launches, two times in one launch).
- Integration (`crates/ui/tests/it/world_map.rs`, whose `launch_with` edits
  the context): New Game with a `music_seed` set gives the campaign on the
  world map an `rng`; without one it has none.
- Unit (`crates/core/src/worldmap/tests.rs`): among several seeds, the same
  victories give different groups. `saved_rng_and_groups_resume_the_same_sequence_and_rewards_cover_the_data`
  already covers save and load; keep it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
