---
id: "1235"
title: "One report helper for the xtask and trpg-tools commands: a usage error, an outcome and a problem list each written once"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1235 — One report helper for the xtask and trpg-tools commands

## Context

From the game/engine boundary audit of 2026-11-03 (finding tooling#5).
Amended 2026-12-22 (full audit): most of the wrappers have moved to
`trpg-tools` (ADR-0129), so the work is there ([report](../../docs/research/2026-12-22-full-audit.md)).

Two programs hold command wrappers that repeat the same blocks: a usage
check (`eprintln!("usage: …"); return 2;`) and an outcome tail
(`Ok(s) => { println!("{s}"); 0 } Err(e) => { eprintln!("<name>: {e}"); 1 }`).

- `crates/tools/src/main.rs` (the game's tool program), 19 tails: `icon`,
  `voice`, `voice_test_clips`, `sfx`, `test_tileset`,
  `map_sprite_import_in`, `battler_import_in`, `title_art_in`,
  `tileset_import_in`, `ui_import_in`, `lettering`, `playdate`,
  `playdate_images_in`, `playtest` (two), `portrait_import`, `lines`,
  `voices`, `check_script`. Its `report` helper has one caller,
  `skill-pack`.
- `crates/xtask/src/main.rs` (the process tool), 5 tails: `ticket_next`,
  `gates_command`, `clean_merged_targets`, `code_lines`, `pr_size`. Its own
  copy of `report` serves `engine`, `engine-pin` and `assets-pin`.

Five places print a problem list by hand: `check_report` (engine-pin),
`ticket_lint`, `check_mentions` and `friction_check::command` in xtask, and
`skill_pack_in --check` in trpg-tools.

The commands xtask forwards are listed twice: `FORWARDED`
(`crates/xtask/src/lib.rs`) and again by hand at the end of xtask's `USAGE`.

Some live documents still send the reader to `crates/xtask/src` for tools
that moved.

This is game-side structure, not an engine gap: the engine's own xtask
has one `report` per command, and `shuyi_cli::run` dispatches Shuyi's
tools. No engine change.

## Nick input

None.

## Scope

**In:**
- The helpers once, in xtask's library, which trpg-tools already depends on
  for `FORWARDED`, and every wrapper of both programs that repeats a block
  calling them. Behavior unchanged: the same exit codes, the same stdout and
  stderr text (but friction-check's new headline, step 4).
- A table of trpg-tools' commands that take no arguments.
- xtask's usage text builds its list of forwarded commands from `FORWARDED`.
- Folding the tests that only check exit codes into one table test in each
  program.
- Correcting the six stale paths of step 6.

**Out (do not do):**
- Changing any command's arguments, messages or exit codes (`icon` and
  `check-script` exit 2 on a failed run today; they keep doing so).
- Deleting commands. Other open tickets may delete theirs: 1206
  (`playdate`), 1207 (`playtest`), 1224 (`skill-pack`), 1221
  (`playdate-images`), 1229 (`icon`), 1449 (`lettering`). Route whatever
  the two files still have when this starts; a ticket that deletes a command later deletes
  its call too. 1172 (`code-lines --tree`) changes an argument list;
  whichever lands second rebases.
- Engine ergonomics (game commands listed by `cargo shuyi`).
- The packed tileset's header line, which also names the old path
  (`tileset_import.rs` and its test): changing it repacks the tileset, so it
  waits for 1451, which edits that file.
- ADRs, `docs/engine/pins.md`, `docs/engine/friction.md`, and the
  `git show <hash>:crates/xtask/src/…` lines in `assets-src/README.md`,
  `assets/images/README.md` and `assets-test/README.md`: those are right for
  that commit.

## Implementation steps

Expected size: net about 130 production lines fewer in all, most of them in
`trpg-tools` (an estimate made before the move: count the repeated lines
again before starting and write the new number in the PR), and about 70 test
lines fewer.

1. Add `crates/xtask/src/report.rs`, `pub mod report;` in `lib.rs`, and
   delete both programs' `report`. The module needs
   `#![allow(clippy::print_stdout)]`, as both `main.rs` files have: the
   workspace lint warns in a library.
   - `pub fn report(outcome: Result<String, String>) -> u8`: today's.
   - `pub fn usage(text: &str) -> u8`: prints `text` to stderr, returns 2.
   - `pub fn report_named(name: &str, outcome: Result<String, String>) -> u8`:
     `Ok(s)` prints `s` (with `print!` when it already ends in a newline,
     as `code-lines` and the `--list` outputs do, and nothing when it is
     empty) and returns 0; `Err(e)`
     prints `{name}: {e}` to stderr and returns 1.
   - `pub fn report_problems(outcome: Result<String, Vec<String>>, head: impl Fn(usize) -> String, after: &str) -> u8`:
     `Ok` as above; `Err` prints `head(n)` (each caller keeps its words:
     `engine-pin: N problem(s)`, `ticket-lint: N error(s)`, skill-pack's
     hint), each problem indented, then `after` if not empty
     (check-mentions' backticks advice), and returns 1.
   The dependency on xtask's library stays after 1400 anyway (for
   `FORWARDED`).
2. In trpg-tools, a table for the commands with no arguments:
   `const NO_ARGS: [(&str, fn(&Path) -> Result<String, String>); 3]` with
   `voice-test-clips` (`voice_test::run`), `lettering` (`lettering::run`;
   leave it out if 1449 has deleted it) and `test-tileset` (its three `run`
   calls joined in one function). `dispatch` looks a name up there first:
   extra arguments give `usage("usage: cargo xtask <name>")`, else
   `report_named(name, run(&repo_root()))`. Their wrappers go.
3. Rewrite the other wrappers' tails and usage checks on the helpers, in
   both files. `map-sprite-import`, `battler-import`, `tileset-import` and
   `ui-import` share one more shape (no arguments runs, `--list`, `--help`,
   else usage): one helper for it, if it comes out shorter. `icon` and
   `check-script` keep exit 2 on a failed run: `usage(&format!("icon: {e}"))`.
   Where a run that worked can still exit 1, or prints more than its summary
   (`gates`, `clean-merged-targets`, `ticket-next`, both `playtest` tails,
   `check-script`), keep the `Ok` arm and send only the `Err` arm through the
   helper: `Err(e) => report_named("gates", Err(e))`. Their own flag parsing
   stays.
4. Send the five problem lists through `report_problems`; `check_report`
   goes. `friction_check::command` prints its problems with no headline
   today; it gains `friction-check: N problem(s)` and the indent. Then
   replace the typed list at the end of xtask's `USAGE` with one built from
   `FORWARDED` (`USAGE` becomes a function, `usage_text()`, so that its
   name doesn't clash with the helper; the order and line breaks of the
   list may change).
5. Tests: replace the "bad arguments give 2" assertions with one table test
   over `dispatch` in each program, each row `(args, expected code)`. In
   trpg-tools: `voice_test_clips_takes_no_arguments`,
   `sfx_rejects_unknown_args`, `lettering_rejects_args`,
   `test_tileset_rejects_args`, and the bad-argument lines of the import,
   playdate, portrait, title-art, playtest, lines and voices tests. In
   xtask: `check_mentions_takes_exactly_one_argument` and the bad-argument
   lines of the code-lines, pr-size and clean-merged-targets tests. Keep the
   tests that run a command for real and those of `--help` and `--list`.
   In `the_forwarded_commands_are_not_xtask_s_own`, keep the loop that finds
   each forwarded name in the usage text (it now proves the list is built),
   and add the missing own commands `gates`, `push-guard`, `assets-pin` and
   `playtest-notes`.
6. Correct the paths: `assets/tilesets/README.md` (`map_sprite_import.rs`),
   `docs/targets.md` (`game_tools.rs`) and three in `docs/voice.md`
   (`voice/files.rs`, `voice/synth.rs`, `voice/audit.rs`) are in
   `crates/tools/src`. `assets/fonts/README.md` should name the engine's
   `ATLAS_RANGES` (`shuyi_cli::font_atlas`), and in place of its "a test in
   `xtask` … and another" the one test that compares both atlas files,
   `committed_atlas_is_up_to_date` in `crates/tools/src/game_tools/tests.rs`.
7. Measure with `cargo xtask code-lines` and put the numbers in the PR
   (ADR-0092).

## Acceptance criteria

- [ ] No wrapper prints an outcome itself:
      `rg -n 'eprintln!\("[a-z -]+: \{e\}"\)' crates/tools/src/main.rs crates/xtask/src/main.rs`
      finds none (24 before).
- [ ] `voice-test-clips`, `lettering` (if it still exists) and
      `test-tileset` run from `NO_ARGS`, with no wrapper function each.
- [ ] A command added to `FORWARDED` shows in `cargo xtask`'s usage text
      with no other edit (`the_forwarded_commands_are_not_xtask_s_own`).
- [ ] `grep -n "crates/xtask/src" assets/tilesets/README.md assets/fonts/README.md docs/targets.md docs/voice.md`
      finds nothing.
- [ ] Every command's exit codes are unchanged: the table test covers a
      bad-argument case of each command that has one, and the kept
      real-run tests pass unchanged.
- [ ] `cargo xtask code-lines` shows the two crates together with at least
      90 fewer production lines, most of them from trpg-tools.
- [ ] This changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `report_named` and `report_problems` return 0 and 1 (a test
  each); the dispatch table tests (step 5).
- Integration: the existing real-run tests in both `main.rs` files, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
