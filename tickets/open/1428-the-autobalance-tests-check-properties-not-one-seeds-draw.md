---
id: "1428"
title: The autobalance tests check properties, not one seed's draw
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1428 — The autobalance tests check properties, not one seed's draw

## Context

From the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T6, bucket *Tests*; its siblings are 0199 and 1429).

`the_too_hard_battle_is_brought_into_its_bands_and_written` in
`crates/tools/src/game_tools/balance/tests.rs` (`changes.len() == 1`, from
the seed in its helper `balance`) and
`autobalance_brings_the_too_hard_battle_into_its_bands` in
`crates/tools/tests/cli.rs` ("every unnamed enemy -5 levels") pin what
seed 51 happens to find. #814 moved both from seed 1 to 51; `tickets/done/1346` lines 96–106 record that only
2 of the 5 seeds tried pass the assertion (seed 1 sticks at −8, seeds 21
and 61 land on −4 plus one more change). #814 went 1.8× over its estimate
partly on this seed search, and the next change to bot seeding, persona AI
or the test pack breaks both tests for no behavior reason.

The CLI test also repeats the unit test's whole search (same battle, seed
and options): 17.5 s on CI's Ubuntu leg and 10.3 s on Windows, beside the
unit test's 30.0 s and 21.7 s.

Amended 2026-12-22 (full audit): the CLI test's search gets small
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- The unit tests assert properties: the search ends with every bot in
  its band, the written file loads, the same seed gives the same changes,
  and the changes touch only the allowed settings.
- The CLI test (`autobalance_brings_the_too_hard_battle_into_its_bands` in
  `cli.rs`; rename it for what it now checks) runs the smallest search the
  options allow, and checks only the report's header and an exit code that
  a finished search gives. Whether a search lands in its bands stays the
  unit test's job, which keeps the full search, its two runs and
  `assert!(answer.ok)`.
- Drop the exact "-5 levels" and `changes.len() == 1` checks.

**Out (do not do):**
- Changing the search itself or the bands.

## Implementation steps

1. Rewrite the unit test; run it with seeds 1, 21, 31, 51 and 61 locally
   to show the properties hold for each that converges.
2. In the CLI test, pass `--entrant casual --tries 1 --budget 1 --turns 3`,
   as `QUICK` in `crates/tools/src/skirmish/tests.rs` does. Accept exit
   code 0 (in its bands) or 1 (finished, not in them), never 2 (wrong
   arguments). A 1 can also be a failure, so the header is what shows that
   the search ran. Nobody has run this search yet: check its exit code and
   its time, and give the time in the Completion notes. It still loads the
   content and plays a battle, so expect a few seconds.

Expected size: about 80 test lines changed.

## Acceptance criteria

- [ ] No test names a level count or a change count.
- [ ] The CLI test makes one evaluation of one try, and passes whether or
      not the battle lands in its bands.
- [ ] The properties hold for every seed of the five that finds its bands
      (listed in the Completion notes).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit and integration: the rewritten tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
