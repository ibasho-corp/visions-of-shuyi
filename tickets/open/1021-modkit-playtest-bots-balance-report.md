---
id: "1021"
title: "vos-modkit playtest: the bots' balance report for a mod's battle"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1016", "1207"]
nick_input: none
completed:
---

# 1021 — `vos-modkit playtest`: the bots' balance report for modders

## Context

The game's battles are tested by bots that play each one many times as a
Casual, Normal and Hardcore player and report win rates against bands per
map tier (`docs/design/playtest-bots.md`, ADR-0033, `cargo shuyi
playtest`). Giving modders the same report ("your map, played
100 times") is something no other tactics game offers them.

The bots are dev tooling and are never linked into the game (`AGENTS.md`,
ADR-0033). 1011's ADR puts them in `vos-modkit`, a separate tool shipped
beside the game (1016).

1207 comes first: it replaces the game's own report code
(`crates/tools/src/playtest.rs`) with the engine's playtest command and the
game's plan for it (`Trpg::playtest_plan`). Moving the old report here first
would be work 1207 then deletes.

Amended 2026-12-22 (full audit): waits for 1207, and reads the shipped pack.
Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- `vos-modkit playtest <mod folder> <battle id> [--tries N]`: layers the
  mod (as `check` does), then gives the same report `cargo shuyi playtest`
  gives, with the bands for the battle's tier and every try listed.
- The army the bots bring: the battle's player slots as written; a flag
  for a generated level N army (0510's code in `crates/bots/src/army.rs`).
- The release build reads `trpg-app.pack` beside it, through 1016's `packed`
  feature. The personas and targets (`crates/bots/personas.ron`,
  `targets.ron`) aren't in the pack, so the modkit embeds them.
- A short guide section (in 1023's guide; add it there if 1023 is done,
  else note it in 1023).

**Out (do not do):** autobalancing a modder's battle (0509's tool stays a
dev tool unless asked); the trained bot (0507); a GUI.

## Implementation steps

1. Read ADR-0033, `crates/bots/`, `Trpg::playtest_plan` as 1207 left it
   (`crates/tools/src/game_tools/plays.rs`) and 1016's crate.
2. Put what both callers need (the stage, the entrants, the checks and the
   summary's measures) in `crates/bots`, or in a function shared with
   `crates/tools`. `crates/modkit` depends on neither `trpg-tools` nor
   `xtask`. Keep `cargo shuyi playtest`'s output unchanged. If the engine's
   report lines can't be made outside its command, print the shared measures
   from the modkit; a library form of them needs an engine change (Nick's OK
   first, the `engine-change` skill).
3. Add the subcommand; keep the default tries modest (the ADR or 0505's
   default) so it finishes in minutes.

## Acceptance criteria

- [ ] `vos-modkit playtest` on a test mod's battle gives the same per-try
      measures, summary numbers and verdicts as `cargo shuyi playtest` for
      the same battle and seeds (test).
- [ ] `cargo shuyi playtest`'s output is unchanged (its tests pass).
- [ ] `bots_stay_out_of_the_game` (`crates/xtask/src/main.rs`) still passes,
      and `crates/modkit/Cargo.toml` names neither `trpg-tools` nor `xtask`.
- [ ] A packed `vos-modkit playtest` plays a battle of the game's own content
      from the pack (run once by hand; say so in the PR).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the subcommand on a test mod.

## Completion notes
