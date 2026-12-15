---
id: "1504"
title: "The danger zone and threat areas fast again on the engine's strike_area"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: []
nick_input: none
completed:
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

None for the game. **Blocked on Nick's OK for the engine step**, as every
engine step is (AGENTS.md, *Who decides what*): writing the engine
ticket that clips `strike_area`'s rows to the farthest range. The
session that gets his OK writes the engine ticket (`engine-change` §2,
step 1), then sets this ticket's `blocked_by: ["engine#NNNN"]` and
`status: todo` in the same engine-ticket session's game PR, or in a
one-line game PR of its own.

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

1. (Before this ticket is ready.) With Nick's OK, the engine ticket is
   written and this ticket gets `blocked_by: ["engine#NNNN"]` and
   `status: todo` (Nick input above).
2. When `engine#NNNN` is in the engine's `tickets/done/` and the pin is at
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

- [ ] The PR body gives the Chapter 1 danger zone and threat-area times
      before and after, and the after is at or below 1180's "before"
      (67 µs and 125 µs) within noise, or says why not.
- [ ] The seeded playtest results of the Chapter 1 battles are unchanged.
- [ ] Either a new bench scenario shows the danger zone's cost, or the PR
      body names the existing scenario that does.
- [ ] 1180's row in `docs/engine/friction.md` names the engine ticket and
      the measured result.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none new in the game (the engine ticket tests `strike_area`).
- Property: none new; the existing movement and AI properties must pass.
- Snapshot / integration: the playtest's seeded results; the bench
  scenario, if added.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
