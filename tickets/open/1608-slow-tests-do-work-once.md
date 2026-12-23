---
id: "1608"
title: "The slowest tests load, render and replay once instead of up to 106 times"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1601"]
nick_input: none
completed:
---

# 1608 — The slowest tests load, render and replay once

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

Several slow tests repeat the same work inside one test, or across tests
that each run in their own process (CI's nextest starts one per test, so
a shared `static` never helps between tests). Seconds on Ubuntu /
Windows, run 50691516066:

| Test | Repeats | Time |
| --- | --- | --- |
| `a_music_volume_plays_at_that_percent_of_full` (`crates/ui/tests/it/voice.rs`) | 106 content loads | 9 / 30 |
| `assemble_reports_each_loaders_errors_alone` (`crates/content/src/tests.rs`) | 37 loads of every table, and more inside each | 25 / 51 |
| six sound tests (`crates/tools/src/sfx.rs`, and one in `main.rs`) | 9 renders of the whole set | 46 / 73 |
| three merge tests (`crates/tools/src/playtest/tests.rs`) | real bot games to test a join of records | 85 on Ubuntu (run 50688796552) |

They also run in the local test gate and in the mutants baseline. 0128
did the same for the UI's tests and set the rule: **every assertion and
every input stays; only the repeated work goes.** Expect well under a
minute off each CI leg for the first three rows together.

## Nick input

None.

## Scope

**In:** the tests above, `play_gives_the_same_report_on_any_thread_count`
(step 4), and one refresh of `.config/nextest.toml`'s names (step 5).

**Out (do not do):**
- Dropping or loosening an assertion, fewer volumes, names or lines.
- Compiler settings for the test legs (1607; either order works).
- A check or a warning step that says when the slow list is stale.
- The order in which a mutant's own module's tests run (1606).
- `the_lines_halves_bring_armies_alike` (`crates/bots/src/arrival/tests.rs`),
  which replays recorded wins 504 times where 144 are enough: 1689.
- `cargo xtask bot-wins`, which replays the earlier wins too: its search
  very likely costs far more.

**Open tickets that touch the same tests:** 1747 deletes
`playtest/tests.rs`, and 1404 its merge tests: if either is done, skip what
it deleted from step 4.

## Implementation steps

1. **`voice.rs`.** Load once, with `Ctx::embedded()` as today (it also
   checks the UI text's keys), keep a clone of its `game.content`, and
   make each case's context with `Ctx::from_content(content.clone())`.
   It is on the public `ShuyiCtx` trait, so no new helper is needed. Each case still starts
   its own game. Use the same in `frames_carry_the_voice_volume`.
2. **`crates/content/src/tests.rs`.** Keep `units_failing` and its
   callers. Make the `ok_*` helpers, and the loaders they and
   `units_failing` call directly (`item::load`, `names::load`,
   `audio::load`, `crate::image::load`, ...), return clones of a result
   held in a `std::sync::LazyLock`, so each file is loaded once per
   process. Every table is `Clone` (`Content` is). Tests that check a
   loader itself keep calling it.
   `the_english_of_the_data_needs_every_file_it_comes_from` gains too.
3. **`sfx.rs`.** Split `run(root, check)` so that the part after
   `render_all()` is a function taking the rendered sounds
   (`run_with(root, check, &sounds)`), and `render_all` so that the raw
   samples and their gains can be had from the same render. Then one
   test replaces `sounds_are_as_long_as_their_recipes`,
   `the_level_up_set_is_two_db_under_the_first`,
   `sounds_keep_the_pages_relative_loudness`,
   `rendering_twice_writes_identical_files` and
   `committed_sounds_are_up_to_date`. It renders twice in all:
   - once in memory. Named helper functions, one per old test, check the
     lengths, the set's offset, the loudness and the trimmed tails, each
     with its own failure message;
   - once through `run(&temp, false)`. Its message starts with
     `sfx: wrote `, and the files it writes equal the first render's
     bytes (`pcm16_wav`) exactly, which keeps the determinism check;
   - with `run_with` and the first render: the temporary folder is up to
     date, a junk `miss.wav` is named and `heal` isn't, and the
     committed files are up to date.

   Keep `sfx_check_passes_on_the_committed_files` in `main.rs`: it is
   the one test of the command's exit code 0. So 3 renders are left of 9.
4. **`playtest/tests.rs`.** `merged_parts_are_one_run`,
   `mismatched_parts_are_an_error` and `merge_files_reads_the_json_reports`
   build their parts from the file's made-up `record()` with different
   seeds, judged by the same checks, instead of playing. Keep every
   assertion. `a_blocked_merge_is_blocked` keeps its one-turn games.
   `play_gives_the_same_report_on_any_thread_count` compares 1 thread
   with 4 once, without a second run on 1: two runs that agree on 1 and
   4 threads already show that a run repeats. Keep this step small, as
   the file is due to go (1747).
5. **`.config/nextest.toml`.** From this PR's own logs, once: in the
   `mutants` override remove the names that don't exist (today
   `every_tile_of_the_map_has_one_picture_of_its_own_and_none_spills`,
   `tiles_lie_inside_the_area_edge_to_edge` and
   `the_choices_are_drawn_under_the_slot_or_over_it_on_the_last_rows`)
   and those now well under 5 s, and add every test of 5 s or more from
   the mutants baseline (once 1606 is done that job runs only some
   crates: read the Ubuntu `test` leg then). In the `ci` override remove
   `merged_parts_are_one_run` if it is quick now. The list only sets the
   order, so a wrong name loses no check.

Expected size: about 230 changed lines, nearly all tests; about 20
production lines in `sfx.rs`.

## Acceptance criteria

- [ ] The Completion notes have a before and after table of each test's
      time on the three CI legs, and list where each assertion of a
      merged test went.
- [ ] `a_music_volume_plays_at_that_percent_of_full` loads the content
      once and still checks 0 to 100, the four named volumes and the
      saved profile.
- [ ] `assemble_reports_each_loaders_errors_alone` still goes through
      all 37 `NAMES`.
- [ ] The sounds are rendered 3 times in all of `trpg-tools`' tests.
- [ ] `mutants (diff)` is green, so nothing the changed code did is
      untested now.
- [ ] The ticket changes no game system (no GDD edit).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the tests above, with all their assertions.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
