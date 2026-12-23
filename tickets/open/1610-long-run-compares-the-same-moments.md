---
id: "1610"
title: "The weekly long run compares the same moments of its loop and reports its time per frame, and issue 1102 is settled"
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1610 — The weekly long run compares the same moments of its loop

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`long-run.yml` plays `bench/act-loop.long.ron` every week (ticket 1355,
`docs/targets.md`, *Long runs*): 350 loops of 2,856 frames. It fails when
the most live heap of the last quarter of its samples is over the first
quarter's by more than 64 KiB (`judge` in the engine's
`crates/cli/src/bench/long.rs`). On 2026-12-21 it failed (run 50846538332,
GitHub issue 1102, open): 3,421,663 bytes to 3,510,696, "grew most under
draw +69,488, paint +21,112". The gap was 32 KB on 11-30 and 55 KB on
12-15.

That can't be told from chance, because the two quarters sample different
moments of the loop:

- `sample_every` is 5,000, which doesn't fit a loop of 2,856 frames. No
  frame of the loop is due for a sample in both quarters.
- A sample is taken **at the end of the script step** that reaches the due
  frame, not at that frame. The script has steps as long as `wait(25.0)`
  (1,500 frames), so most samples slide to the end of a long wait. Counted
  by simulating the file: each quarter really samples 6 moments, and they
  share 1.

A real leak may still be there: the audit didn't rerun it.

The same run took 2.3 times as long as the week before: 217 s a play (0.22
ms a frame) against 93 s (0.09 ms). Nothing reports that. The `bench` job's
instruction counts on `main` say where it came from, one merge:

| `main` at | battle-idle | battle-cursor-sweep | dialogue-portrait |
| --- | ---: | ---: | ---: |
| c4f51aa11, before 0267 | 1,525,111 | 1,420,157 | 1,261,089 |
| 3e3b018ff, 0267 (PR #1057) | 2,218,002 | 2,066,827 | 2,265,697 |
| fb5d61d72 (12-21) | 2,400,483 | 2,235,053 | 2,347,441 |

(Mean instructions a frame, desktop and web.) 0267 made the picture
1280 × 720 instead of 800 × 512, 2.25 times the pixels, so the growth is
the bigger screen's price. All later merges together added 4 to 8 %. The
12-21 runner was slower too (its build took 1.3 times as long).

## Nick input

None.

## Scope

**In:**
- `bench/act-loop.long.ron`: the long waits split, and a `sample_every`
  that fits the loop.
- A test that the first and last quarters sample the same moments.
- A long run started by hand, and issue 1102 closed or its leak named.
- Seconds and ms a frame of each play in `long-run.yml`'s job summary.
- `docs/targets.md`, *Long runs*, and the scenario's header comment.

**Out (do not do):**
- Raising or lowering the 64 KiB slack.
- Failing a run on its time: runners differ, so it is information only.
- Fixing a large leak or making the frame cheaper: file a ticket
  (`write-ticket`). 1613 and 1620 make drawing cheaper, 1622 changes what
  the bench draws. Either order works; numbers written here are of the
  day's `main`.
- Any engine change.

## Implementation steps

1. In `bench/act-loop.long.ron`, write each wait over one second as waits
   of `wait(1.0)` (`wait(25.0)` becomes 25 of them; also 6.0, 3.0 twice
   and 2.0 twice). The frames stay 2,856 a loop; the script goes from 52
   steps to 87.
2. Set `sample_every: 4964` (73/42 of the loop). Simulated with step 1: 197
   judged samples, 49 a quarter, the same 42 moments in both quarters.
   Without step 1 it would be only 12, so do both.
3. Add `the_long_run_samples_the_same_moments_in_both_quarters` beside
   `the_bench_scenarios_play_what_they_say` in
   `crates/tools/src/game_tools/tests.rs`. Read the file as `bench_played`
   reads a scenario (a small struct with `script`, `repeat`, `warm_up` and
   `sample_every`). It plays nothing, so it needs no
   `skip_without_the_game` and takes no time: an `Act` step is 1 frame, a
   `Wait` is `shuyi_platform::script::wait_frames(seconds)`, and any other
   step panics, saying to teach the test its frames. Assert that a loop is
   2,856 frames (the measured 999,600 over 350). From each step's end in the
   loop, compute the samples of all `repeat` loops as the engine's
   `Sampler::take` does (a sample at the first step end at or past the due
   frame, then the next multiple of `sample_every` past that frame), drop those up to `warm_up`, and take the first and
   last quarter (count / 4). Assert that both quarters hold the same set
   of positions in the loop, and at least 24 of them. See it fail on
   today's file first. The failure message says to refit `sample_every`
   to the loop's length.
4. In `long-run.yml`, time each play. The command prints
   `bench: act-loop, a long run`, `bench: act-loop, the second run` and
   `bench: the reports are in …` as each starts or ends (the first two on
   stderr, so pipe `2>&1`); stamp those lines as they pass, and keep the
   command's exit code (`pipefail`). The step that posts the table adds one line per play: seconds, and ms a frame
   with the frame count from `long-report.json`. A missing stamp adds a
   note, never a failure.
5. Push, then run it on the branch: `gh workflow run long-run.yml --ref
   <branch>`. A failed run comments on issue 1102, which is fine.
   - **Flat:** put the numbers in the PR, and write `Closes #1102` in its
     body.
   - **Still over the slack:** it is a real leak. Compare the samples at
     the same moment of the loop in the `long-report` artifact, and find
     which moment and tag grow. First suspects are the caches under `draw`
     and `paint` that merged from 12-15 to 12-21 (1334, 1547, 1550). Fix a
     small one here with a test. For a larger one file a ticket with those
     tags, and link it from the issue, which stays open.
6. Update the scenario's header (loop, samples, the measured heap range and
   ms a frame, and that `sample_every` must follow the loop's length) and
   `docs/targets.md`, *Long runs*: "Every 5,000 frames" is wrong now, and
   it gets a sentence with 0267's step from the table above.

## Acceptance criteria

- [ ] The new test fails on the old file and passes on the new one.
- [ ] One loop is still 2,856 frames.
- [ ] A long run by hand on the branch ran to its end, twice with equal
      hashes, and its summary shows seconds and ms a frame for each play.
- [ ] Issue 1102 is closed by the PR with the flat numbers, or names the
      real leak and its ticket.
- [ ] The slack is still 64 KiB.
- [ ] `docs/targets.md` and the scenario's header say what runs now.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `the_long_run_samples_the_same_moments_in_both_quarters`.
- The long run itself, by hand on the branch.

## Completion notes

*(Filled in by the session that completes the ticket.)*
