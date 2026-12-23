---
id: "1743"
title: "Debug builds keep every battle played, and the F2 menu exports the records"
type: feature
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1743 — Debug builds keep every battle played, and the F2 menu exports the records

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

0508 compares the playtest bots with a person's play, and that play is
Nick's one play-through of Act 1 (1064). Nothing in the game records it
today, so the recorder has to exist before he plays. This ticket builds
it; 0508 keeps the comparison and the calibration.

Most of the format exists. `trpg_ui::crash::BattleRecord`
(`crates/ui/src/crash.rs`, 1245) holds a battle's first state and the
commands applied since, and `cargo shuyi replay` already plays one
(`replay_crash`, `crates/tools/src/game_tools/plays.rs`). Battle id plus
seed, as the bots' `PlayRecord` has, is not enough here: a campaign
battle starts with the army the player carried in.

A rewind drops the commands it undoes (`BattleHistory::rewind_to`), so a
record holds the commands that survived and only counts the rewinds.

## Nick input

None. Nick exports the records at the end of 1064.

## Scope

**In:**
- With `ctx.debug_tools` on, each battle that is won, lost, restarted or
  suspended is stored in the game's storage.
- F2 menu: "Export play records" and "Delete play records".
- `cargo shuyi replay` plays an exported record, and a small command splits
  the web's one download into such records.
- A cap on what the store keeps, from a measured record size.

**Out (do not do):**
- `playtest-compare` and tuning the personas (0508).
- Any recording in a build without the debug tools; sending anything
  anywhere. The Playdate build (`debug_tools` is off there).
- Commands undone by a rewind, and a battle lost by closing the window.
- A change to the save format (`SAVE_VERSION`) or to `BattleRecord`.

**Either order with 1195:** it stamps the bots' records (`Made`) so that
`replay` refuses one of another build (`SH3007`). The record here has a
`made` too, from `save_files::made()` (the game's version and the content's
fingerprint), but only to read: don't pass it on in `ReplayRun::made`. The
fingerprint covers every shipped file, art included, and 1195's build name
holds a hash of the bots' wins, which `trpg-ui` can't see, so a record of
the playtest build would never match the tools'.

## Implementation steps

Expected size: about 250 production lines, 650 changed in all.

1. **The record.** New `crates/ui/src/play_records.rs`, built with the `std`
   feature only, as `crash.rs` is (the Playdate builds `trpg-ui` without
   it, so the calls need the same `cfg`). A RON struct `PlayedBattle` with
   `version`, `battle` (id), `result` (`Won`, `Lost`, `Restarted`,
   `Suspended`), `rewinds` (used), `restarts` (before this try), `resumed`
   (continued from a suspend save), `played_s`, `made: Option<Made>` and
   `record: BattleRecord`. The mode is in the first state. Nothing about
   the look (ADR-0038).
2. **Writing it.** The battle screen (`crates/ui/src/screens/battle/mod.rs`)
   closes with a `BattleEnd` in three places: `close_banner` (won),
   `leave` (restart, suspend) and the `GameOverChoice` match (`Retry` and
   `Title`: lost). Call one function for won, lost and restart; some need
   `&mut Ctx` passed in. A defeat the player rewinds from Game Over isn't
   an end. A suspend is recorded in the flow's `suspend`
   (`crates/ui/src/flow.rs`), which has the battle screen, and only after
   the suspend save is written: when that fails, the battle goes on.
   - Rewinds used: the first state's `rewind_charges()` less
     `charges_left()`.
   - Play time: `ctx.clock_s` since the screen's first update (`ui` reads
     no clock of its own). After a resume it counts from the resume, which
     `resumed` says.
   - Restarts: count them on the flow's `Fight`, which outlives a restart
     (`Restart` and `Retry` both close with `BattleEnd::Restart`), and hand
     the number to the battle screen. A resumed battle starts from 0.
   - `made()` reads every shipped file: compute it once per launch.
   - A battle suspended and continued gives two records with the same first
     state; say so in the docs, so that a reader drops the first.
3. **Storing it.** Key `playrec-<battle>-<n>`, in the computer's storage
   (`ctx.storage.computer_mut()`), not the profile's: a profile's export
   takes every key of the profile. A failed write logs a warning and never
   stops the battle.
4. **The cap.** Measure the RON size of records of `ch01` and `ch05`
   played to the end (the winning fixtures in `crates/ui/tests/it/fixtures/`
   play them) and put the numbers in the PR. Browsers commonly allow about
   5 MB for all of a site's local storage, saves included, so keep at most
   about 2 MB of records, dropping the oldest first. If that holds fewer
   than 40 records, make them smaller before settling for fewer: Act 1 with
   its retries must fit.
5. **The menu** (`tools()` in `crates/ui/src/debug.rs`). The export entry
   names how many records there are. On a PC it offers one file per record
   (`ctx.offer_file`), which the platform writes in the `exports` folder
   beside the saves; on the web, one download holding them all
   (`save_files::offer`, a `SaveBundle` with the records as its entries).
   The menu reads a label again only when its entry runs, before the
   platform has answered, so afterwards it says what was asked: "12 records
   to <folder>/exports" (`save_files::place`), or "12 records downloaded".
   `save_files::hear` drops the platform's answer when neither the Profile
   nor the Load Game screen is open: have it log a warning for a failed
   offer there. Delete asks for a second press ("Press again to delete 12
   records"). Like the menu's other entries, the labels are debug text, not
   language keys. Put both entries after "Map skin" and before the engine's,
   and update the menu tests that count from the end.
6. **Replay.** In `plays::replay`, read the new record before the bots'
   `PlayRecord` and share `replay_crash`'s code. If a won or lost record
   doesn't reach its result, or a command is refused, say so with the
   record's `made` and this build's: the content most likely changed.
7. **The web's file.** `cargo xtask play-records <file> <folder>`
   (`crates/tools/src/main.rs`, and `xtask`'s list of the tool program's
   commands in `crates/xtask/src/lib.rs`) writes each `playrec-*` entry of
   the bundle as its own `.ron`. The reading is a function of
   `play_records.rs` over the engine's `read_bundle`
   (`shuyi_ui::storage::bundle`; `trpg-tools` has no `shuyi-ui`).
   `replay` takes one battle a file, and Nick plays on the web.
8. Describe the format, the keys, the cap, the export and the command in
   `docs/playtesting.md`. If the format differs from what 0508 says about
   the records, correct 0508.

## Acceptance criteria

- [ ] With the debug tools on, winning, losing to `Title` or `Retry`,
      restarting and suspending a battle each store one record with the
      right result, rewinds and restarts. With them off, nothing is stored.
- [ ] A stored record of a campaign battle with a carried army replays
      through `cargo shuyi replay` to the same final state.
- [ ] A battle with a rewind replays too, and its record counts the rewind.
- [ ] Export offers one file per record on a PC and one file on the web;
      delete takes two presses and removes only `playrec-*` keys.
- [ ] `cargo xtask play-records` splits a web export into files that
      `cargo shuyi replay` plays.
- [ ] A suspend whose save fails stores no record.
- [ ] A profile's exported file holds no play record.
- [ ] Over the cap the oldest record goes, and a record that can't be
      written stops neither the battle nor the suspend save.
- [ ] The PR gives the measured record sizes and the cap chosen.
- [ ] The ticket changes no game system (no GDD part).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`play_records.rs`): a round trip through RON; the next number; the
  cap; a storage that refuses writes.
- Integration (`crates/ui/tests/it/play_records.rs`, the harness): each way
  a battle ends, debug tools on and off, rewinds, restarts, resume; the two
  exports; delete.
- Unit (`crates/tools/src/game_tools/tests.rs`): `replay` plays a record
  to its end; a record of another version is refused; one that misses its
  result says so; `play-records` on a bundle of two.
- Snapshot: `debug_menu_snapshot` with the two new entries.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
