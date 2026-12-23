---
id: "1693"
title: "Chapter 1 back in its bands after the boss began to halve the party's fire"
type: tuning
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1693 — Chapter 1 back in its bands after the boss began to halve the party's fire

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Chapter 1 is the
demo and every new player's first battle, and it is now harder than Nick's
own targets (`docs/design/playtest-bots.md`, *Targets*). The Playtest
workflow, `ch01`, 100 tries, seeds 1–100 (✗ is surely out of band, ~ is
"maybe"):

| Run | Casual (30–55) | Normal (50–75) | Hardcore (50–75) |
| --- | --- | --- | --- |
| `main` 12-18, 50189548895 | 47 | 45 ~ | 57 |
| `main` 12-19, 50548287518 (the same on a pull request, 50604723422) | 43 | 38 ✗ | 41 ~ |

1441 landed between the first two. Its Completion notes have the same
numbers and leave the fix to 1444, but 1444 waits for 1477 and others, so
Chapter 1 is split out here. It needs no flask: its elements come from the
cast, the boss and the river. Chapter 2 stays with 1444, and Chapters 3 to 5
with 0876, which comes after it.

**The likely cause, not proven yet.** Since 1441 a unit takes half from a
hit of its own element. The boss (`red_captain`) and Rue both have Fire, and
he stands on a fort (Def +2, Avoid +20). At level 1, on him, her Fire does 3
instead of 7 and her Cinder Oath 5 instead of 11, out of his 30 HP.
Tamsin's arts are Fire too. So may be the lead's: the bots never pick an
element, they field the lead with the first one the battle offers, always
in the order of `Element::SIX` (Fire, Ice, Water, Lightning, Wind, Oil),
whatever the file's order (`BattleDef::lead_choices`,
`crates/core/src/campaign.rs`). `ch01.ron` names no `elements`, so that is
Fire.

## Nick input

None. The bands are his and stay; the numbers are tuning. Verified by the
bots.

## Scope

**In:**
- Proving the cause, then the boss's HP, and his Def only if HP isn't
  enough, in the private `content/data/characters.ron`.
- The recordings the change breaks, and `docs/playtesting.md`.

**Out (do not do):**
- The half-damage rule: `magic.md` gives this very fight as its example.
- The boss's fort tile and that he never leaves it: the chapter's design
  puts him there.
- The bands, `personas.ron`, the party's stats, and the lead's default
  element (what a player's question starts on).
- Chapter 1's element list and starting tile states (1681, 1444). Either
  order with 1681: its list for Chapter 1 has Fire, so the bots' lead stays
  Fire.
- How bosses fight and how long they stand (1697), and Chapter 2 onward.

**Depends on, either order:**
- 1692 asks how pairs react on a boss with an element. If it is answered
  **and built**, measure with that rule. If it is answered but not built,
  say so in the PR; its build ticket re-runs Chapter 1.
- 1702 may give Chapter 1 another tier. If it is answered first, tune to
  that tier's bands and say so; if not, use today's.
- 1444 comes later and must leave these bands as this ticket left them.

## Implementation steps

Expected size: one or two numbers, the recordings and a table; about 150
lines that count (recordings may add more).

1. `cargo shuyi private-assets`, then measure today:
   `cargo xtask playtest ch01 --bot all` and the same with `--seed 101`
   (seeds 101–200). If both already have no ✗, record it, change nothing
   and close the ticket.
2. **Prove the cause** with local edits that are not kept, each on both
   seed ranges (one share of 100 moves by up to 10 by luck alone):
   - the boss with his `element` line removed;
   - his element back, and the lead fielded with Water: a temporary
     `elements: [Water, Oil]` in `ch01.ron`. Leave Fire out, or the lead is
     Fire again.

   Write down which element the lead had in each run. If removing the boss's
   element does **not** bring Normal and Hardcore clearly back toward the 45
   and 57 of before 1441, the cause is something else in 1441 or after it: find it before changing
   any number, and say what it was.
3. **Tune, one step at a time.** `cargo shuyi autobalance` can't do this: it
   never changes a named enemy. Screen a variant with
   `--runs 40 --until-sure`, and give the full 100 tries on both seed ranges
   only to the one you keep.
   - His HP, 30 → 27, then 26.
   - If a ✗ stays at 26, also his Def, 6 → 5.
   - If that isn't enough, stop: write the table here and set out the next
     choices in the PR instead of trying other levers.

   Take the smallest change with no ✗ or ⚠ on either range.
4. **Record again.** `cargo xtask bot-wins --all`, since Chapter 1's lines
   make every later chapter's army. Then the replay fixtures that no longer
   win, in story order, with the command in each `*_winnable.rs` header
   (Chapter 1's is also embedded by `crates/playdate`).
5. Run `cargo xtask playtest ch02 --bot all` before and after. If Chapter 2
   gets a new ✗, put the numbers in the PR and in 1444. Later chapters are
   1444's too; the PR's own Playtest run shows them.
6. Add the before, the proof and the after to `docs/playtesting.md`, beside
   *After 0528*.
7. Land the private change with the `content-change` skill.

## Acceptance criteria

- [ ] The PR has a table, both seed ranges: today, without the boss's element, with a Water
      lead, and the chosen numbers, with the lead's element in each row.
- [ ] `cargo xtask playtest ch01 --bot all` shows no ✗ and no ⚠ on seeds
      1–100 and on 101–200.
- [ ] The boss still has his element, stands on his fort and halves Fire.
- [ ] If a number changed: the lines are recorded again (`cargo xtask
      bot-wins --all`) and every winning playthrough passes.
- [ ] Chapter 2's bands before and after are in the PR.
- [ ] The private pull request is linked and its pin file is in this PR.
- [ ] The ticket changes no game system (numbers only): no GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Bots: `ch01` on both seed ranges, `ch02` on one.
- Integration: `ch01_winnable` and the later winnable tests.
- No new unit test: 1441's `a_units_own_element_does_half_and_leaves_no_mark`
  covers the rule.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick. What is left to judge by playing
goes under `### For the Act 1 playtest (1064)`.)*
