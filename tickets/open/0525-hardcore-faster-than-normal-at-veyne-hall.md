---
id: "0525"
title: "Hardcore no faster than Normal on Chapter 2, and a check short skirmishes can't pass"
type: bug
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0876", "1444", "1474"]
nick_input: none
completed:
---

# 0525 — Hardcore no faster than Normal on Chapter 2, and a check short skirmishes can't pass

## Context

The bots' report checks that Hardcore is faster than Normal: its median
turns must be lower, over the tries each won with nobody dying
(`docs/design/playtest-bots.md`, *Hardcore is faster than Normal*). A miss
is "a problem with the bots, not the map". It never fails CI.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
this ticket was filed for Chapter 4 (Veyne Hall), where both medians were 7. That
has changed. CI's run on `main` of 2026-12-19 (run 50548287518, seeds 1–100):

| Battle | Hardcore | Normal | Check |
| ------ | -------- | ------ | ----- |
| ch01 | 8 | 10 | ✓ |
| ch02 | 4 | 4 | ✗ |
| ch03 | 9 | 11 | ✓ |
| ch04 | 6 | 7 | ✓ (7 against 7 on 2026-12-12) |
| side_letters_home | 7 | 8 | ✓ |
| side_company_ledger | 12 | 12 | ✗ |
| aldwater, salt_road, act1_random_road, act1_random_ash | 3 | 3 | ✗ |
| act1_random_ford | 4 | 4 | ✗ |
| millhaven_road | 4 | 3 | ✗ |
| smugglers_cove | 4 | 5 | ✓ |

ch05 is a hold, which has no such check (`medians: false` in
`crates/bots/targets.ron`). Seeds 101–200 were not run. These numbers have
0531, 0864 and 0528 in, but not the tickets this one waits for, so step 1
measures again.

So there are two things here:

1. **Chapter 2** ties (and in `docs/playtesting.md`'s table after 0864
   Hardcore needed 5 turns to Normal's 4), and Chapter 4 may be fine now.
2. **Skirmishes.** Medians are whole turns, and on a fight of 3 or 4 turns
   the better bot can hardly be a whole turn faster. Six of the seven
   skirmishes show a ✗ that says nothing, so people learn to ignore it. How
   well Hardcore plays there already shows in its success share.

It runs after the tickets that still change these battles: 1444 puts enemy
casters, healers and maybe kegs in and rebalances them with bots that 1638 has
changed, 0876 brings Chapters 3 and 4 back into their bands, and 1474 changes
Chapter 4's gate and side door. If Nick folds 0876 into 1444, take it off
`blocked_by`.

## Nick input

None. Tell Nick in the PR, in plain words, that skirmishes no longer have the
"Hardcore is faster" line and why: `playtest-bots.md` describes that check.

## Scope

**In:**
- **Measure first**, before any tracing: ch02 and ch04, `--bot all`, seeds
  1–100 and 101–200. If Hardcore is faster in both battles on both ranges,
  there is no bot to fix: only the skirmishes' check is left.
- **Skirmishes, fixed and random, drop the median check**, as holds do.
- **The battle that still fails**, if one does: trace Hardcore and Normal on
  it, a few seeds command by command as 0523 did, and fix the cause in
  `crates/bots`, with a test that fails without the fix. Or say why the
  check can't be met there.
- Chapters 1 to 4 still in their bands after a bots fix, both seed ranges.

**Out (do not do):**
- Changing a battle to make the check pass (it's the bots').
- Dropping the check for story battles or side quests, or changing any band.
- Tracing `side_company_ledger`: report its numbers, and fix it only if the
  same cause explains it.

## Implementation steps

1. Run `cargo xtask playtest ch02 --bot all`, the same with `--seed 101`, and
   both for ch04. Put the four median lines in `docs/playtesting.md`.
2. In `crates/bots/targets.ron`, add `medians: false` to the `"skirmish"` kind
   and say why in its comment. Correct the comments that say only holds skip
   it (`Targets`, `SKIRMISH` and `checks_of` in `crates/bots/src/playtest.rs`),
   the section in `playtest-bots.md`, and the legend's `turns median … lower`
   row in `docs/playtesting.md`. GDD part 6 (*Difficulty targets*) says holds
   have no such check: add skirmishes there (the `content-change` skill).
3. Then, by what step 1 showed:
   - **Both pass on both ranges:** there is nothing to trace. Close the ticket
     with the numbers and step 2 alone, and say so in the PR.
   - **ch02 fails, or ch04 does again:** trace that one. Two leads, neither
     proven: 0523 found (and fixed) Hardcore standing for turns in front of
     ch02's guarded ford, because doomed attacks filled its list of moves to
     try (ADR-0112), so look for turns ended with nothing done; and on a
     defeat-the-boss map a bigger thinking budget may buy nothing if the boss
     weighs no more for Hardcore than for Normal. On ch04 the boss is a
     `Guard` and his two bodyguards `Hold` (0528): the guards stay by him
     whatever happens.

## Acceptance criteria

- [ ] `docs/playtesting.md` has ch02's and ch04's medians on seeds 1–100 and
      101–200, measured after 0876, 1444 and 1474.
- [ ] A skirmish's report has no `turns median … lower` line; a story battle's
      and a side quest's still have it, and a hold's still doesn't.
- [ ] ch02 and ch04 show `lower ✓` on both seed ranges, or the PR says why one
      can't.
- [ ] If the bots changed: a test of the fix fails without it, and ch01 to ch04
      are each still in their bands and `lower ✓` on both seed ranges, or the
      PR says why one can't.
- [ ] `playtest-bots.md` says which battles have the check, and the PR tells
      Nick.
- [ ] GDD part 6 says the same (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/bots/src/playtest/tests.rs`): with the real `targets.ron`,
  `checks_of` for a fixed and a random skirmish holds no `Check::Median`; for a
  story battle and a side quest it does; for a hold it doesn't.
- Unit, if the bots changed: the persona's choice on a small map that shows the
  cause.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
