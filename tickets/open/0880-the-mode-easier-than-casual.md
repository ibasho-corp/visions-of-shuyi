---
id: "0880"
title: "The mode easier than Casual"
type: feature
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["0098"]
blocks: ["1064"]
nick_input: answer-first
completed:
---

# 0880 — The mode easier than Casual

## Context

Nick (2026-11-22) wants a mode below Casual; 0098 decides what it
changes, its name and where it's picked. Modes live in `GameMode`
(`crates/core/src/battle/triggers.rs`); rewind charges by map tier
(`Difficulty`); the Classic → Casual switch is at Preparations. Saves
carry the mode (check the save format's version rules before adding a
variant). The new bot that plays it is 0536.

**Most of the code treats "not Casual" as Classic.** A third `GameMode`
variant makes the compiler point at every `match`, but not at the `==`
comparisons. The worst is `crates/core/src/delve.rs`: `let casual =
self.mode == GameMode::Casual`, whose `else` loses the fallen unit for good
and ends its supports. So the easiest mode would have permanent death in
delves. `Campaign::downgrade_mode` (`campaign.rs`) sets Casual from any
mode, so it would move a player of the easier mode to a harder one.

Amended 2026-12-22 (full audit): the comparisons to replace, delves, the
switch and the GDD ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

**Answer first:** 0098. Nothing to check after merge: verified by tests
and 0536's bot bands; what's left to judge in play goes on 1064's
checklist.

## Scope

**In (per 0098):** the new mode in core (a `GameMode` variant or a
separate setting, whichever 0098's answer fits), its rules through
`Command` → `Event` (ADR-0004), its picker and text by key, saves and
old saves loading, the play record saying which mode was played.

**If the answer is a `GameMode` variant:**
- Give `GameMode` questions of its own, each an exhaustive `match`: for
  example `fallen_come_back()` and `may_switch_to(other)`, answered as
  0098 says.
- Replace the comparisons with them. Grep `GameMode::Casual` and
  `GameMode::Classic` again; on 2026-12-22, outside tests, they were in:
  - core: `delve.rs` (above) and `Campaign::downgrade_mode`;
  - `crates/ui/src/flow.rs`: `take_in` and `sync`;
  - `crates/ui/src/screen.rs`: `switch_to_casual`;
  - `crates/ui/src/screens/options.rs`: `can_switch_mode`, `switch_mode`;
  - `crates/ui/src/screens/preparations.rs`: `switch_to_casual`,
    `uncovered`;
  - `crates/bots/src/playtest.rs`: the `deaths` and `retreats` counts,
    which would both read 0 in a third mode.
- `MODES` in `crates/ui/src/screens/mode_select.rs`, a fixed array of two,
  grows by a row (or 0860's list, if that is done).
- The compiler finds the rest, such as the names in `options.rs`
  (`mode_key`) and `save.rs`.

0049's Ironman will use the same questions, so don't name them after one
mode. **If the answer is a separate setting**, `GameMode` stays as it is;
check the same places for what the setting changes.

**Either order with 0857:** it leaves one place that writes the battle's
mode, so two of the places above (`sync`, Preparations) are gone if it is
done.

**Out (do not do):** the bot (0536); retuning Casual or Classic.

## Implementation steps

1. Core: the mode and its rules, the questions on `GameMode` and the
   comparisons replaced, unit and property tests.
2. Content: any data it needs (enemy stat scale, rewind counts).
3. UI: where 0098 says it's picked; the mode shown on the status/
   objective screen.
4. Saves: the variant, a load test of an older save.

## Acceptance criteria

- [ ] Core tests for each rule 0098 names.
- [ ] If fallen units come back in the new mode (0098): one that falls in a
      delve does too, beside `a_way_out_floor_rests_the_party_refills_the_rewinds_and_brings_back_casual_units`
      in `crates/core/src/delve/tests.rs`.
- [ ] A switch never moves a player to a harder mode unless 0098 allows it
      (test, beside `mode_goes_from_classic_to_casual_only`).
- [ ] No non-test code decides what a mode does with `== GameMode::…`.
- [ ] A save made before this ticket still loads (a test).
- [ ] The picker's view test.
- [ ] The GDD describes the mode (`assets-private/gdd/parts/`:
      `01-vision.md`, `03-battle-rules.md`,
      `06-campaign-delves-and-replayability.md`,
      `08-controls-interface-options-and-platforms.md`; AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit/property (core); save round-trip; screen view tests.

## Lesser targets

Playdate: the same rules; the picker in its skin (0091's Options rules).
GBA: no target.

## Completion notes

