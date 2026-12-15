---
id: "1504"
title: "The danger zone and threat areas fast again on the engine's strike_area"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["engine#2183"]
nick_input: none
completed: 2026-12-14
---

# 1504 — The danger zone and threat areas fast again on the engine's `strike_area`

## Context

1180 (#1004) moved the game's threat areas onto the engine's
`threat::strike_area` and `strike_area_from`. The seeded results stayed
the same, but the engine's `strike_area` walks every row of the grid for
each stop tile, where the game's own loop walked only the rows in range.
On Chapter 1 (1180's Completion notes, *Speed*; `docs/engine/friction.md`,
1180's row of 2026-12-11):

- a danger zone takes 177 µs, 67 before;
- every unit's threat area takes 277 µs, 125 before;
- a persona's playtest try takes 20–40% longer.

1180 recorded the fix, "an engine optimization (clip the rows to the
farthest range)", as an engine ticket awaiting Nick's OK, and nothing
holds it: no open ticket names `strike_area`. The retro of PRs
#958–#1026
([`docs/research/retro-2026-12-14-prs-958-1026.md`](../../docs/research/retro-2026-12-14-prs-958-1026.md),
§3 and §6, *strike_area holder*) asked for this holder. It also found
that the game's own AI pays the cost, not only the bots:
`crates/core/src/movement.rs:461`, `475`, `520` and `530` call
`strike_area` or `strike_area_from` (`attack_tiles`, `area_tiles`,
`threat_tiles`, `threat_area`), and the danger zone, the threat
markers and `ai.rs`'s `danger` build on them. A cost on the Playdate is
inferred, not measured. No bench scenario isolates the danger zone;
`bench/battle-enemy-turn.bench.ron` shows it only indirectly.

The fix is the engine's: the game already calls the engine and keeps no
workaround, so the game's side is a pin move, a measurement and maybe a
bench scenario (the `engine-change` skill, §2 *hand it to the engine*,
and §7).

Sibling tickets of the retro's *Code structure* bucket: 1503 (the
`Command::Act` constructor) and 0857 (amended: a soft file-size warning).

## Nick input

None. Nick OKed the engine step on 2026-12-14: engine#2183
(`strike_area` walks only the rows within the farthest range) holds the
change, and its engine PR makes it too. This ticket starts when
engine#2183 is in the engine's `tickets/done/` and the pin is at or past
it.

## Scope

**In:**
- Once the engine ticket is done and pinned (`engine-change` §7): ~~moving
  the pin if an `engine-pin` PR hasn't already~~ (done by the pin move of
  2026-12-14, which passes engine#2183's PR #958), and measuring the danger
  zone, the threat areas and a persona's try on Chapter 1 the way 1180
  did, before and after.
- A bench scenario that toggles the danger zone on the biggest battle
  (`bench/`, `cargo shuyi bench`; `docs/targets.md` for the budgets), if
  the measurement shows the existing scenarios don't see the change.
- The `docs/engine/friction.md` row of 1180: its outcome column (which
  names this ticket since the retro) gets the engine ticket's number and
  the measured result.

**Out (do not do):**
- The engine change itself, here: it is the engine ticket's, in
  `ibasho-corp/shuyi-engine`, after Nick's OK.
- A game-side copy of the old row-clipped loop as a workaround: the
  results are right today and only slower, so the game waits on the
  engine (`engine-change`, *Don'ts*: ship as is and follow up).
- Any change to the AI's choices, the bots' scores or the danger zone's
  look.

## Implementation steps

1. (Done 2026-12-14.) With Nick's OK, the engine ticket engine#2183 is
   written and this ticket gets `blocked_by: ["engine#2183"]` and
   `status: todo` (Nick input above).
2. When `engine#2183` is in the engine's `tickets/done/` and the pin is at
   or past it, or an `engine-pin` PR moves it, start from the moved pin
   (`engine-change` §7; the `engine-pin` skill's review for the engine PRs
   it passes).
3. Measure as 1180 did: a danger zone and every unit's threat area on
   Chapter 1, and a persona's try (`cargo shuyi playtest` on a Chapter 1
   battle), and put the before and after in the PR body. The seeded
   playtest results must be unchanged.
4. If `cargo shuyi bench` doesn't move, add a scenario that turns the
   danger zone on in `side_company_ledger` (the battle
   `battle-enemy-turn` uses) with the `DangerZone` action, and say in the
   PR body what it measures.
5. Update 1180's row in `docs/engine/friction.md` (Scope).

## Acceptance criteria

- [x] The PR body gives the Chapter 1 danger zone and threat-area times
      before and after, and the after is at or below 1180's "before"
      (67 µs and 125 µs) within noise, or says why not.
- [x] The seeded playtest results of the Chapter 1 battles are unchanged.
- [x] Either a new bench scenario shows the danger zone's cost, or the PR
      body names the existing scenario that does.
- [x] 1180's row in `docs/engine/friction.md` names the engine ticket and
      the measured result.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none new in the game (the engine ticket tests `strike_area`).
- Property: none new; the existing movement and AI properties must pass.
- Snapshot / integration: the playtest's seeded results; the bench
  scenario, if added.

## Completion notes

The engine side was engine#2183 (`strike_area` walks only the rows
within the farthest range, ibasho-corp/shuyi-engine#958), made in this
session with Nick's OK. The pin move of 2026-12-14 (#1043) passes it, so
this ticket moved no pin.

**Speed on Chapter 1** (`ch01`, 24 × 16, 20 units at its start; a
throwaway release-build test timing the game's `danger_zone` for the
player's side and `threat_tiles` for every unit, best of 7 runs of 2,000
calls, not committed). The same machine and method on both pins, the
old pin's three files checked out for "before":

| | before (pin `c9b95f1a`) | after (pin `5307ffc5`) | 1180's before |
| --- | --- | --- | --- |
| danger zone | 69.2 µs | 50.6 µs | 67 µs |
| every unit's threat area | 116.0 µs | 78.1 µs | 125 µs |

Both are under 1180's "before". 1180's 177 µs and 277 µs came from
another method, so only this table's two columns compare.

**Personas** (`cargo xtask playtest ch01 --bot all --runs 20 --seed 1
--threads 1`): every try's line is the same on both pins (casual 9/20,
normal 10/20, hardcore 14/20 succeed). The time per try is noise on this
machine, which was short of memory (two runs on the new pin differed by
up to 45%): casual 0.35 → 0.38 s, normal 1.24 → 1.32 s, hardcore 4.29
→ 3.53 s. The persona's share of the time in threat areas is too small to
see here; the two timings above are the measure.

**Bench.** On `main`'s CI the pin move took `battle-enemy-turn`'s
heaviest frame from 4,554,593 to 4,524,572 instructions on desktop
(−0.7%), with 17 other engine PRs in the same move, so it doesn't
isolate this. New scenario `bench/battle-danger-zone.bench.ron` shows
the danger zone of `side_company_ledger` three times (each a
`danger_zone` over fifteen enemies) and
`the_bench_scenarios_play_what_they_say` checks the zone is shown, on
the colour targets and the Playdate. Its first CI run: the costliest
frame 3,246,437 instructions on desktop and web, 3,376,078 on the
Playdate, over the Playdate's 2,000,000 like the other battle scenarios;
it joins CI's `KNOWN_OVER` (Nick, 2026-12-14) and 1248's scope.

1180's row in `docs/engine/friction.md` names engine#2183 and the
result. No game system changed, so no GDD part.

Follow-ups: none.
