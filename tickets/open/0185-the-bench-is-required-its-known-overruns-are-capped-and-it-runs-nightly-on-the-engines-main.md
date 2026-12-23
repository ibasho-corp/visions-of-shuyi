---
id: "0185"
title: The bench is required, its known overruns are capped, and it runs nightly on the engine's main
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0185 — The bench is required, its known overruns are capped, and it runs nightly on the engine's main

## Context

From the retro of PRs #616–#735 (item T7,
[report](../../docs/research/retro-2026-11-17-prs-616-735.md)). CI's
`bench` job (ticket 1244, `docs/targets.md`) is not in `ci-result`'s
`needs`, so it never blocks a merge. Its `KNOWN_OVER` list
(`scripts/bench-known-over.sh`) turns any value of a listed key into a
warning, with no cap, for 5 of the 7 Playdate scenarios. #732 (a pin
move) put `battle-cursor-sweep` back over budget a week after #630
fixed it, and nothing went red. No job benches the engine's `main`
before a pin move. The web budget is measured on the `export` job's
`--without private-assets` package, with none of a release's content
or art.

1250 waited for every overrun to be fixed before making the job
required; two of its blockers are still open, 1248 and 1472. This ticket
makes the job required now, with each known overrun capped. Bringing the
cursor sweep back under is 1472.

2026-12-14: Amended by the 2026-12-14 retro (docs/research/retro-2026-12-14-prs-958-1026.md): a known overrun outlives its reason. #986 (2026-12-04) put `battle-cursor-sweep` back in `KNOWN_OVER` until 1472; the pin #1008 (2026-12-11) moved past the engine fix it waited for, engine 3292, and the line stayed. Added step 7: a line expires when a pin passes the engine ticket it names. (That fix wasn't enough: the sweep is still over, and 1472 now has another one. Either order with 1472.)

Amended 2026-12-22 (full audit): `bench` no longer waits for `export`, and every number is compared with `main`'s recorded one ([report](../../docs/research/2026-12-22-full-audit.md)). Three reasons:

- **Minutes.** `bench` needs `export` only to weigh the web package, so it ends at about 15 minutes (median of 31 runs: `export` 4.9, then `bench` 8.5). Side by side, the required bench ends at about 9.
- **A slow rise nobody sees.** The most instructions in a frame on desktop and web, from `docs/targets.md`'s table (2026-11-18) to `main` at 43ded1cc (2026-12-21). All are far under the 20,000,000 budget, so nothing warned. On the Playdate, `options-menu` and `battle-idle` moved under 2%, so most of the rise is in what only the color targets draw.
- **The uncapped list hid growth.** On the Playdate `battle-enemy-turn`
  went from 4.53 million (PR #558) to 5,142,103, up 13.5%, and
  `battle-attack` from 2,736,166 (2026-12-04) to 2,835,280, up 3.6%. Every
  run stayed green.

The slow rise on desktop and web:

| Scenario | 2026-11-18 | 2026-12-21 | Change |
| --- | ---: | ---: | ---: |
| battle-idle | 1,451,217 | 2,411,128 | +66% |
| battle-cursor-sweep | 1,478,510 | 2,470,010 | +67% |
| battle-attack | 1,681,760 | 2,790,095 | +66% |
| battle-enemy-turn | 3,686,421 | 5,135,971 | +39% |
| options-menu | 531,901 | 1,052,172 | +98% |
| dialogue-portrait | 2,174,466 | 3,993,394 | +84% |

**Order:** 1622 changes what the bench draws, so it is best done first. If this ticket lands first, 1622 re-records the caps and the recorded numbers. 1761 (the bench's portrait stand-ins) may take `dialogue-portrait` off the list; either order.

## Nick input

None. Verified by unit tests and by CI going red on a capped overrun
(below). Nothing here is judged by playing.

## Scope

**In:**
- `bench` required; `KNOWN_OVER` becomes a file of capped lines, each
  with an open ticket (steps 1–3).
- The web package budget measured on a content-and-art build that is
  never uploaded or cached, in an `export` job that runs beside `bench`
  (step 4).
- Every number compared with the one recorded for `main`: a rise over 10%
  warns and never fails (step 8), and one look at why Options doubled
  (step 9).
- A nightly bench of the game on the engine's `main` (step 5).
- The rule in two skills and `docs/targets.md` (step 6).
- A known-over line that names an engine ticket expires when the pin
  passes it (step 7).

**Out (do not do):**
- Bringing any number under its budget: the cursor sweep is 1472, the
  one-bit drawing 1248, where a battle frame's time goes 1057.
- Making a color frame cheaper: step 9 files a ticket at most.
- Caching `BattleScreen`'s panel view or dropping the Glyph-only skip of
  #720 (commit 6be0f11e). That is Playdate frame work for the 1057/1248
  lane.
- Raising a budget. Adding anything to CI's caches (0171, 0198).
- Deleting `bench/known-over.txt` and its handling once 1248 and 1472
  have emptied it (1250, narrowed to that).

## Implementation steps

Expected size: about 700 lines (about 350 of code and workflow, 250 of
tests, the rest docs).

1. **The gate in xtask.** Add `crates/xtask/src/bench_gate.rs` and a
   `bench-gate` command in `dispatch` (`crates/xtask/src/main.rs`) and
   `USAGE`. `cargo xtask bench-gate <exit code> <log> <report.json>`
   does what `scripts/bench-known-over.sh` does today. Keep its key
   format (`target/what/scenario`, or `target/package`) and its
   `error[SH` check. It reads the known list from `bench/known-over.txt`.
   Each line is `<key> <recorded value> <ticket id>`, and `#` starts a
   comment. Check that `cargo shuyi bench` ignores a file in `bench/`
   that isn't `*.bench.ron`; if it doesn't, put the list next to it in
   `bench-known-over.txt` at the root. Rules:
   - an over-budget key not in the list: error;
   - a listed key above `recorded × 1.02`: error naming both numbers;
   - a listed key whose ticket has no file in `tickets/open/`: error;
   - a listed key at or under its recorded value: warning naming the
     ticket;
   - a listed key no longer over budget: notice "take the line out".
   Delete `scripts/bench-known-over.sh`.
2. **The list.** Write `bench/known-over.txt` from the five keys in the
   `Bench` step's `KNOWN_OVER` (`ci.yml`, the `bench` job). The values of
   2026-12-21, to be read again when starting, from the newest
   `bench-report` artifact on `main` (kept 14 days; a docs-only push has
   none, so take the newest run that has one):

   ```text
   playdate/frame-instructions/battle-attack        2835280 1248
   playdate/frame-instructions/battle-enemy-turn    5142103 1248
   playdate/frame-instructions/dialogue-portrait    2554754 1248
   playdate/frame-instructions/battle-danger-zone   3330749 1248
   playdate/frame-instructions/battle-cursor-sweep  2054630 1472
   ```

   All five must be there, or the job, once required, turns every pull
   request red. If 1472, 1622 or 1761 is done first, take only the keys
   `KNOWN_OVER` still has. Point the `Bench` step at `cargo xtask
   bench-gate` and drop the env var.
3. **Required.** Add `bench` to `ci-result`'s `needs` and rewrite the
   comments above the `bench` and `ci-result` jobs, and the reasons of the
   `export` and `bench` entries of `GATES` (`crates/xtask/src/gates.rs`)
   where they no longer hold.
4. **Web with content, beside the bench.** `export` and `bench` stay two
   jobs that each need only `changes`, both in `ci-result`'s `needs`.
   - **`export`** gets a `private-assets` step (`id: private`) with
     `art: "true"`, `content: "true"` and `required: "true"`, and passes
     its `export-flag` output to `cargo shuyi export web --release`, as `release.yml`'s
     `Export` step does. Delete its `upload-artifact` step: the package now
     holds private files and never leaves the runner.
   - **Its cache.** A job with private files must not save a build cache
     (ADR-0117 §4), so today's `key: export` cache goes. Restore
     `deps-bench` with `save-if: false`, as `bench` does: it holds the tool
     program's dependencies, not the wasm ones, so the web build itself
     runs cold (the slowest `export` step seen was 8 minutes). Write in the
     job's comment which cache it restores and why it saves none.
   - **The size check** is a last step of `export`:
     `cargo xtask bench-gate package dist/export/web/export-report.json`.
     The report's own `sizes` is the whole zip, but the budget counts what
     loads at start. So sum the files under the report's `folder`, without
     the top folders `web.music` and `web.voice` of `shuyi.ron` name
     (`at_start` in the engine's `crates/cli/src/bench.rs` is the rule to
     match). The web's budget is in the engine's profile: keep it as one
     constant in `bench_gate.rs`, and let `bench-gate`, in the `bench`
     job, fail when it differs from the `web` target's `package_bytes` in
     `bench-report.json`. Over the budget is an error unless
     `web/package` is in `bench/known-over.txt`, with step 1's cap. Write
     the size, the whole package and the budget to the job's summary.
   - **`bench`** loses `export` from its `needs` and the download step.
     Without a package the engine's report says "no package measured" as a
     limit, not an error; check that it still exits 0 for it.
   - If the package check turns out awkward (over about 100 lines, or it
     can't match the engine's number), do it the simple way instead: the
     export's steps move into `bench`, before `Bench`, and the `export` job
     goes. `bench` never saves a cache (0198): keep its `save-if: false`,
     and no separate target folder is needed. Measuring the real
     package matters more than the minutes. Say so in the PR body.
   - Either way, check that `dist/bench`, which `bench` uploads, holds only
     the report: no package and no private file.
   - 1482 adds an xtask test that every private-assets step of `ci.yml`
     passes `art: "false"`. If it is done, name this job there as an
     exception: a pin that moves only the art then stays docs-only, and
     the next code change weighs the package.
   - 1617 puts a size line in `bench`'s summary from the exported files:
     if it landed first, move that line to `export`.
   Record both jobs' minutes before and after in the PR body.
5. **Nightly on the engine's `main`.** Add
   `.github/workflows/engine-bench.yml`: a `schedule` (once a day, off the
   hour) and `workflow_dispatch`, with `permissions: contents: read,
   issues: write`.
   - Stop early if the engine's `main` (`gh api
     repos/ibasho-corp/shuyi-engine/commits/main --jq .sha`) is the pin. Else
     check out the content, install Valgrind as `bench` does, and run
     `cargo xtask engine` (clones the pin, writes the patch).
   - Run `cargo shuyi bench --out dist/bench-pin`. Then
     `git -C shuyi-engine checkout --detach origin/main`, and run the bench
     again into `dist/bench-main`. Skip the package if the bench has a
     flag for it; otherwise ignore package rows.
   - Follow the workflow rules `crates/xtask/src/ci_rules.rs` tests (1543):
     install Rust with the `./.github/actions/rust-toolchain` action (it
     runs `scripts/install-rust.sh`), and set `CARGO_NET_RETRY: 40` and
     `RUSTUP_MAX_RETRIES: 10` in the top `env:`, as `engine-watch.yml` does.
     No pull request runs this workflow, so add its path to `LIGHT` there
     and to the same list in `changes.yml` (`workflow, tested by xtask`).
   - No `rust-cache`, and no artifact other than the two reports
     (`dist/bench-pin`, `dist/bench-main`). Add both paths to
     `ALLOWED_UPLOADS` in `crates/xtask/src/workflow_guard.rs`, or its
     check fails: the job holds private content.
   - Add `cargo xtask bench-gate compare <pin.json> <main.json>`. It
     prints the keys whose value rose more than 1%, or that went over a
     budget. Read the report's per-scenario shape from a recent artifact.
   - If any key moved, create or edit the one open issue labeled
     `engine-bench` (create the label if it is missing). Its body is the
     table, both SHAs, the compare link
     `https://github.com/ibasho-corp/shuyi-engine/compare/<pin>...<main>` and
     `git log --oneline <pin>..origin/main` (the subjects carry the engine
     PR numbers). Close the issue when nothing moved.
   - If the game doesn't build on `main`, write a notice and exit 0. API
     breaks are the `engine-pin` issue's job.
6. **Rules and docs.** In `.claude/skills/run-gates/SKILL.md` and
   `.claude/skills/engine-pin/SKILL.md`, add one rule. A new line in
   `bench/known-over.txt`, or a higher recorded value, needs an open
   ticket that brings it under, and the PR body says why. Never raise a
   budget instead. A pin move reads the open `engine-bench` issue first.
   Run `pwsh -File scripts/sync-agent-skills.ps1`. Update `docs/targets.md`:
   - *Running it*: the cap, the content package, the nightly run and step
     8's recorded numbers.
   - *The numbers*: the table again, for all seven scenarios on both kinds
     of target (`battle-danger-zone` has no row today), from this PR's or
     `main`'s latest bench run, with its date and link.
   - *Over budget*: link to `bench/known-over.txt` for the overruns and
     their tickets instead of repeating them. Cut the history of 1259, 1261
     and 1285 to a line each. Rewrite the closing paragraph: "reports these
     three as warnings" (five today), and "ticket 1250 makes it required"
     (this ticket does; 1250 deletes the list once it is empty).
7. **Expiry by pin** (2026-12-14 retro). A line may add an optional
   fourth field, the engine ticket whose fix it waits for
   (`engine#3292`). `cargo xtask engine-pin --check` (or the pin PR's
   `engine-pin` skill step) reports each such line whose engine ticket
   the new pin passes, and the `engine-pin` skill says: in the pin PR,
   rerun the bench and take the line out, or open (or schedule) the
   game ticket that does, linked in the PR body.
8. **What moved since `main` was recorded** (2026-12-22 audit). Add
   `bench/recorded.txt`: one line per scenario and kind of target (the
   color targets share one run) with its most and mean instructions and
   its heap peak, taken from `main`'s newest `bench-report.json` (step 2)
   (`runs[].instructions` and `runs[].peak_heap`). `bench-gate` compares
   every run with it on **all** targets and prints a table of old, new
   and percent in the job's summary. A rise over 10% is a `::warning::`
   naming the scenario, the number and both values. It **never** fails
   the job, and a scenario missing from either side is a notice.
   `cargo xtask bench-gate record <report.json>` writes the file. A PR
   that means to move a number records it anew and says why; whoever
   records also renews the table of `docs/targets.md` (step 6), which says
   so beside it. Do both in this PR.
9. **Why Options doubled**, looked at once. On Linux (or in a temporary
   CI step), run `cargo shuyi bench --scenario options-menu` and keep
   Callgrind's dumps, which are the bench's working files and may not be
   in the uploaded report. Run `callgrind_annotate` on the dump of the
   costliest color frame (2 on 2026-12-21) and list its five dearest
   functions in the Completion notes. If one explains most of the
   +0.5 million, file a ticket for it (`write-ticket`; an engine cause
   needs Nick's OK first, the `engine-change` skill). First suspects, not
   confirmed: the UI kit's framed windows (#887, #937) and the engine pin
   moves #926, #986 and #1008. Upload no dump.

## Acceptance criteria

- [ ] `ci-result`'s `needs` has both `bench` and `export`, `bench` does not
      need `export`, and `scripts/bench-known-over.sh` is gone. (With step
      4's simple way: `bench` alone, and the `export` job is gone.)
- [ ] On this PR, a throwaway commit that lowers one recorded value in
      `bench/known-over.txt` by 5% turns `ci-result` red. Reverting it
      turns it green; the PR body links both runs.
- [ ] The web package's size in the summary is measured from the
      content-and-art export and gated against the web's budget, and no
      job uploads or caches that package.
- [ ] The `bench` summary shows every scenario's change against
      `bench/recorded.txt` on all targets, and a fixture 11% over it
      warns and exits 0 (unit test).
- [ ] `bench/known-over.txt` has a line for every key `KNOWN_OVER` had, each
      with a value and an open ticket.
- [ ] `docs/targets.md`'s table has all seven scenarios with the run's date,
      and *Over budget* links to the list instead of repeating it. The Completion
      notes list the five dearest functions of `options-menu`'s costliest
      color frame.
- [ ] `cargo test -p xtask` passes with `engine-bench.yml` in `LIGHT` and in
      `changes.yml`.
- [ ] A `workflow_dispatch` run of `engine-bench.yml` finishes and its
      log shows the compare output; its link is in the PR body.
- [ ] A fixture list line naming an engine ticket inside the pin is
      reported by the pin check (unit test).
- [ ] Both skills and `docs/targets.md` state the cap rule;
      `sync-agent-skills.ps1 -Check` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`bench_gate.rs`): parsing the list (comments, a bad line), each
  of the five rules in step 1, and `compare` at 0.9%, 1.1% and a new
  overrun. `package` under and over its budget, leaving out the music and
  voice folders. Step 8 at 9%, 11%, a fall, and a scenario missing on
  either side; `record` writes what the comparison reads back. Use small
  JSON fixtures in the test module.
- CI: the red/green proof above, and one manual run of the nightly
  workflow.

## Amended by the 2026-11-28 retro

From the [retro of PRs #736–#844](../../docs/research/retro-2026-11-28-prs-736-844.md).

The bench was the only check that caught Playdate overruns in the window: #742 (2,339,925 instructions against a 2,000,000 budget), #757 and #828; 8 PR CI runs failed on bench alone. Rank it next among the CI tickets.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
