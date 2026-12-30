---
id: "1693"
title: "Chapter 1 measured again without elements, and its boss tuned if it is out of its bands"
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

# 1693 — Chapter 1 measured again without elements, and its boss tuned if it is out of its bands

## Context

Chapter 1 is the demo and every new player's first battle, so it must sit
inside Nick's own targets (`docs/design/playtest-bots.md`, *Targets*). The full
audit of 2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md))
found it harder than that after the boss began to halve the party's fire. The
Playtest workflow, `ch01`, 100 tries, seeds 1–100 (✗ is surely out of band, ~
is "maybe"):

| Run | Casual (30–55) | Normal (50–75) | Hardcore (50–75) |
| --- | --- | --- | --- |
| `main` 12-18, 50189548895, before the halving | 47 | 45 ~ | 57 |
| `main` 12-19, 50548287518, with it | 43 | 38 ✗ | 41 ~ |

1769 removed the halving with the rest of the element system, so the first row
is the likelier picture of today, with Normal still at its edge. Nobody has
measured since: this ticket does. Fire at a forest no longer changes the
ground either, which the bots' recorded wins used in this chapter.

Chapter 2 is 1444's, and Chapters 3 to 5 are 0876's, which comes after it.

## Nick input

None. The bands are his and stay; the numbers are tuning. Verified by the
bots.

## Scope

**In:**
- Measuring, then, only if a band is out, the boss's HP, and his Def only if
  HP isn't enough, in the private `content/data/characters.ron`.
- The recordings the change breaks, and `docs/playtesting.md`.

**Out (do not do):**
- The boss's fort tile and that he never leaves it: the chapter's design
  puts him there.
- The bands, `personas.ron` and the party's stats.
- How bosses fight and how long they stand (1697), and Chapter 2 onward.

**Depends on, either order:**
- 1702 may give Chapter 1 another tier. If it is answered first, tune to
  that tier's bands and say so; if not, use today's.
- 1444 comes later and must leave these bands as this ticket left them.

## Implementation steps

Expected size: one or two numbers, the recordings and a table; about 150
lines that count (recordings may add more).

1. `cargo shuyi private-assets`, then measure today:
   `cargo xtask playtest ch01 --bot all` and the same with `--seed 101`
   (seeds 101–200). If both already have no ✗ and no ⚠, record it in
   `docs/playtesting.md`, change nothing and close the ticket.
2. **Tune, one step at a time.** Look for a bot fault first: read the tries
   that fail. `cargo shuyi autobalance` can't do this: it
   never changes a named enemy. Screen a variant with
   `--runs 40 --until-sure`, and give the full 100 tries on both seed ranges
   only to the one you keep.
   - The boss's HP, 30 → 27, then 26 (up if the battle is too easy).
   - If a ✗ stays at 26, also his Def, 6 → 5.
   - If that isn't enough, stop: write the table here and set out the next
     choices in the PR instead of trying other levers.

   Take the smallest change with no ✗ or ⚠ on either range.
3. **Record again.** `cargo xtask bot-wins --all`, since Chapter 1's lines
   make every later chapter's army. Then the replay fixtures that no longer
   win, in story order, with the command in each `*_winnable.rs` header
   (Chapter 1's is also embedded by `crates/playdate`).
4. Run `cargo xtask playtest ch02 --bot all` before and after. If Chapter 2
   gets a new ✗, put the numbers in the PR and in 1444.
5. Add the before and the after to `docs/playtesting.md`, beside
   *After 0528*.
6. Land the private change with the `content-change` skill.

## Acceptance criteria

- [ ] The PR has a table, both seed ranges: today and the chosen numbers.
- [ ] `cargo xtask playtest ch01 --bot all` shows no ✗ and no ⚠ on seeds
      1–100 and on 101–200.
- [ ] If a number changed: the lines are recorded again (`cargo xtask
      bot-wins --all`), every winning playthrough passes, Chapter 2's bands
      before and after are in the PR, and the private pull request is linked
      with its pin file in this PR.
- [ ] The ticket changes no game system (numbers only): no GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Bots: `ch01` on both seed ranges, `ch02` on one.
- Integration: `ch01_winnable` and the later winnable tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick. What is left to judge by playing
goes under `### For the Act 1 playtest (1064)`.)*
