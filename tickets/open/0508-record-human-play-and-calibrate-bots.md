---
id: "0508"
title: "The persona bots are compared with Nick's Act 1 play and calibrated against it"
type: feature
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1743", "1064"]
nick_input: setup
completed:
---

# 0508 — The persona bots are compared with Nick's play and calibrated

## Context

Last step of the automated playtesting bots. 0506's persona bots use
settings chosen from descriptions, not from real players. Studios that make
bots play "like humans" learn from human games: Maia Chess (McIlroy-Young et
al., 2020) was trained on human games in each rating band, and King's
Candy Crush bot learned from real players' moves (Gudmundsson et al., 2018).
We don't have that volume, but a battle's commands replayed from its first
state rebuild it exactly (ADR-0007 layer 5), so Nick's own play, and later
testers', can be measured with the same numbers as the bots
(`BattleMeasures`, `crates/bots/src/measures.rs`).

**1743 records the play:** builds with the debug tools keep every battle,
and the F2 menu exports the records. A record holds the battle's first
state, with the army the player really brought, and its commands
(`trpg_ui::crash::BattleRecord`), with the result, the rewinds used, the
restarts before it and the play time beside them. `docs/playtesting.md`
describes the format. This ticket reads those files.

1180 is done: the personas are the engine's `Persona`, read by
`personas_from_ron` (`crates/bots/src/persona.rs`).

**Either order with 1207:** if 1207 is done, `playtest-compare` runs
beside `cargo shuyi playtest` and reuses the game's playtest plan; if
not, use the current runner (`crates/tools/src/playtest.rs`) and 1207 (or
1747, which deletes that file) moves that integration, preserving the
comparison's report.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the recorder and the
export moved to 1743, because they must exist before the one play-through
they record (1064).

## Nick input

**Setup:** the recordings come from Nick's Act 1 playtest: at the end of
1064 he exports the play records from the F2 menu and says which of Casual /
Normal / Hardcore he played as. No separate play-through is asked for this
ticket (Nick, 2026-10-21: no spot checks of gameplay tickets).

## Scope

**In:**
- `cargo xtask playtest-compare <folder>`: replays exported records,
  measures them, and prints them next to the persona bots on the same
  battles.
- One calibration pass on the persona settings.

**Out (do not do):**
- Recording, storing and exporting play (1743). If a field the comparison
  needs is missing from the record, file a ticket.
- Recording in shipped builds, telemetry, or sending anything anywhere.
- Imitation learning (training on human moves); a follow-up ticket if 0507
  says go and there is enough data.
- Changing 0033's targets. Only the bots' skill settings move here.

## Implementation steps

Expected size: about 250 production lines, 600 changed in all.

1. **Compare.** `cargo xtask playtest-compare <folder> [--runs 100]`, a
   command of `trpg-tools` with its name in `FORWARDED`
   (`crates/xtask/src/lib.rs`, ADR-0129). It takes a folder of a PC's
   exported files, or the web's one file that holds them all. For each
   record:
   - replay the commands from the record's first state, sharing the code
     `cargo shuyi replay` uses (`crates/tools/src/game_tools/plays.rs`),
     and fill `BattleMeasures`;
   - check that the replay reaches the recorded result. If not, report the
     record as broken (a build with other rules made it, say); don't guess;
   - a battle suspended and continued left two records with the same first
     state: drop the first.
2. **The bots beside him.** Run the three persona bots from the record's own
   first state, with Nick's army and in his mode, on `--runs` seeds. The
   bots' usual stage builds a reference army from a `BattleSetup`
   (`BattleStage`, `crates/bots/src/playtest.rs`), so starting from a
   recorded state is the new piece. Print one table per battle: rows = each
   of Nick's tries and each bot's median; columns = result, turns, fallen,
   items, rewinds, restarts, time (bots never rewind, restart or take time:
   leave those cells empty).
3. **Calibrate once.** With Nick's answer to "which type did you play as",
   adjust only that persona's search settings in `crates/bots/personas.ron`
   (budget, lookahead, temperature, scoring weights) until its median turns,
   fallen and items are within ±20% of Nick's, or record why that isn't
   reachable. Write before/after settings and tables in
   `docs/playtesting.md`. Other personas keep their settings unless Nick
   says the gap between types looked wrong.
4. **What the calibration moves.** The personas judge every battle's band, so
   the PR's playtest runs all of them again. List each battle that left its
   band in the PR and file a tuning ticket for it (`write-ticket`); tune no
   battle here.

## Acceptance criteria

- [ ] `playtest-compare` on a folder of exported records prints one table per
      battle, with Nick's tries and the three personas.
- [ ] Integration test `a_recorded_battle_compares_to_its_result`: a record
      of a scripted harness battle with a carried army and one rewind in it
      replays to its result, and its measures are the battle's.
- [ ] A record whose replay reaches another result is reported as broken, and
      the other records are still compared.
- [ ] The bots start from the record's first state (a test compares their
      army with the record's).
- [ ] The comparison table from Nick's recordings is in the Completion notes,
      with his answer to the one question and the calibration before/after.
- [ ] Every battle the calibration moved out of its band has a ticket.
- [ ] The ticket changes no game system (no GDD part).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: reading a folder of files and the web's single file; dropping the
  first of a suspended pair; the table's layout on fixed measures.
- Integration: the replay test above, and the broken record.
- Property: none new.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
