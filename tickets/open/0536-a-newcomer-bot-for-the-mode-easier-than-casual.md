---
id: "0536"
title: "A newcomer bot that plays the mode easier than Casual"
type: feature
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["0098", "0880"]
blocks: ["1064"]
nick_input: answer-first
completed:
---

# 0536 — A newcomer bot that plays the mode easier than Casual

## Context

Nick (2026-11-22): a mode below Casual "would need a new bot profile to
pair". Personas are in `crates/bots/personas.ron` and
`crates/bots/src/persona.rs`; their bands per tier in
`crates/bots/targets.ron` (`Targets`, `crates/bots/src/playtest.rs`);
the design is `docs/design/playtest-bots.md` (personas around line 71,
bands around line 90). Bots play each try once and never rewind.
0098 sets the new bot's band; 0880 builds the mode.

Three bots are written into the code and its checks, so a fourth entry in
`personas.ron` isn't enough:
- `--bot` knows its names one by one, and `all` is a fixed list of three
  (`Bot::parse`, `Bot::entrants`, `crates/tools/src/playtest.rs`).
- `Targets::from_ron` refuses a skirmish row that leaves out a persona which
  its tier's row, or a hold's, names.
- `personas_file_lists_the_three_types` (`crates/bots/src/persona/tests.rs`)
  asserts exactly three names.

CI plays each battle in a job of its own, with `--bot all`
(`.github/workflows/playtest.yml`, `play`: a 60-minute limit; the slowest
battle has taken 29 minutes on a slow machine).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
where Chapter 1's run lives (the test file this named doesn't exist), what a
fourth bot touches and costs, and a mode of more rewinds only.

## Nick input

**Answer first:** 0098 (the band). Verified by the bot runs.

**If 0098 picks only more rewinds,** the mode changes nothing the bots can
see. Then report the newcomer's win rate in Casual instead, and set no band
for the new mode.

## Scope

**In:** a `newcomer` persona that plays like someone new to games
(e.g. a smaller thinking budget, more mistakes: walking into enemy
ranges, attacking without checking the forecast, sometimes ignoring the
objective), playing 0880's mode; its row in `playtest-bots.md`; and:
- **Where it plays.** Chapter 1's job in `playtest.yml` plays it. The session
  decides whether `all` includes it for the other battles too, and states
  the added minutes per job in the PR.
- **Its success rule and band** in `targets.ron`: 0098's band in the Normal
  tier, and in every skirmish and hold row that must then name it. Or a rule
  that a persona can be judged on named battles only; choose the smaller one
  if it plays only Chapter 1. Don't invent bands for the other tiers: 0098
  sets Chapter 1's.
- **The assertion on three names** in `persona/tests.rs`.

Either order with 1747, which replaces this command in CI: if it is done, the
names are the playtest plan's (`Trpg::playtest_plan`) and `--entrant`, not
`Bot`.

**Out (do not do):** retuning Chapter 1 to meet the band (file a tuning
ticket if it misses); human-play calibration (0508).

## Implementation steps

Expected size: about 200 to 400 lines.

1. Persona data and any new behavior knobs in `crates/bots`.
2. Its name in the playtest command, its success rule and band, the test of
   the names, the workflow, the docs row.
3. Run `cargo xtask playtest ch01 --bot <its name>` (after 1747: `--stage
   ch01 --entrant <its name>`) and put the result in the PR.

## Acceptance criteria

- [ ] The newcomer persona loads and plays Chapter 1 in 0880's mode (a
      test).
- [ ] Its Chapter 1 win rate and interval are in the PR; a miss files a
      tuning ticket.
- [ ] The Playtest workflow's `ch01` job reports it, and the PR states the
      minutes it adds to each job that plays it.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The bots' persona and band tests: the names in `personas.ron`, the bands
  read by `Targets::from_ron`, and the command's `--bot` names
  (`crates/tools/src/playtest/tests.rs`).

## Lesser targets

None (bots are dev tooling, never in the game).

## Completion notes

