---
id: "0176"
title: A red main opens one issue and gets one fix, and repo state turns only the tickets job red
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0176 — A red main opens one issue and gets one fix, and repo state turns only the tickets job red

## Context

From the [retro of PRs #616–#735](../../docs/research/retro-2026-11-17-prs-616-735.md)
(T12). #626 and the stacked #627 were both green, but together they left
two copies of ticket 1262. CI on `main` failed at 04:39 UTC on
2026-11-11 and was green at 05:04. In those 25 minutes, #630, #631,
#632 and #634 each deleted the same stale copy: nothing told the other
sessions that #630 was already fixing it. The one bad file also turned
`tickets`, all three `test` legs and the coverage run red, because tests
re-run the `tickets` job's commands on the real repository (for example
`ticket_lint_succeeds_on_the_real_repo` in `crates/xtask/src/main.rs`). The
retro of 2026-11-28
([report](../../docs/research/retro-2026-11-28-prs-736-844.md)) counted 4
such errors in 9 days, each costing about 46-56 job-minutes. The mutants
`baseline` job runs those tests too. So the repeated tests go first (steps 1
and 2), then the issue.

ADR-0042 says a red `main` is fixed first. This ticket makes that fix
happen once.

2026-12-14: Amended by the 2026-12-14 retro (docs/research/retro-2026-12-14-prs-958-1026.md): two more cases. (1) The serde_json advisories RUSTSEC-2026-0649, -0650 and -0659 turned `deny` red on every PR for about 10.5 h; 4 sessions diagnosed it, one wrote a fix that was thrown away (8502dc7c, never on `main`), and the fix finally rode inside an unrelated PR (#1002, 2c23dfe5). `cargo xtask gates` stops at the first failing gate (`crates/xtask/src/gates.rs`), so a red `deny` also hid every later gate. (2) #965 and #962 merged 22 s apart (fa72c1f7, 7cf4225c on 12-02) and `main` was red for about 2 h 44 min: one more case for the merge-without-updating risk ADR-0042 accepts, counted by the `main-red` issue, not fixed here. Bucket siblings: 1505 (docs-only CI), 1500 (apt sources, in PR #1027; this retro's retry part waits for that merge).

Amended 2026-12-22 (full audit): the list of tests after 0188 split xtask,
their deletion first, and the gate rows that name a fix dropped
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None. Verified by a dry run of the workflow and by the xtask tests.

## Scope

**In:**
- Tests that only repeat a CI step on the real repository go, in
  `crates/xtask` and `crates/tools` (steps 1 and 2, worked first). The
  `tickets` and `shuyi-checks` jobs and `run-gates` still run each command.
- A `main-health` workflow that keeps one `main-red` issue open while
  `main` is red and closes it when `main` is green.
- `work-ticket`, `run-gates` and ADR-0042 say: a PR red from a red
  `main` waits for or merges the open fix PR, and doesn't fix it again.
- A `deny` advisory on `main` gets its own lockfile-only PR, opened by
  the first session that sees it (step 8).
- Optional: `cargo xtask gates` runs on past a failing `deny` and
  reports it at the end, so the later gates still say something.

**Out (do not do):**
- **A merge queue or "require up to date".** ADR-0042 rejected both
  ("Revisit if `main` goes red often"), and one 25-minute red is not
  often. The closed `main-red` issues become the count a later ticket
  and ADR would need.
- Two open PRs taking one ticket or ADR number: 0131 and 0144 (done).
- Cancelled runs shown as neutral, fixed proptest seeds: 0150 (done).
- Push runs on `main` cancelling each other: 0174 (done) keys them by
  sha. The issue closes on the next green run.
- `the_real_repository_reads` (`crates/engine-watch/src/fetch.rs`) and
  `check_script_exits_zero_on_the_repository_scripts`: no CI step repeats
  them. Neither does one repeat `the_real_repo_lists_0761_and_0477`
  (`crates/xtask/src/playtest_notes.rs`), so it stays too, unless a CI step
  runs that check by then.
- Gate rows that say whether `origin/main` fails too and which PR fixes it.

## Implementation steps

1. **Delete the tests a CI step repeats.** Find each by name. Keep the
   argument and fixture checks that share a test with one:

   | Test | File | The CI step that repeats it |
   | --- | --- | --- |
   | `ticket_lint_succeeds_on_the_real_repo` | `crates/xtask/src/main.rs` | `tickets`: `ticket-lint` |
   | `real_repo_tickets_pass` | `crates/xtask/src/tickets.rs` | `tickets`: `ticket-lint` |
   | `ticket_lint_on_the_real_repo_exits_0` | `crates/xtask/tests/cli.rs` | `tickets`: `ticket-lint` |
   | `engine_pin_check_passes_on_the_real_repo` (keep the `check_report` and argument lines, under a new name) | `crates/xtask/src/main.rs` | `tickets`: `engine-pin --check` |
   | `the_real_repo_agrees_with_itself` | `crates/xtask/src/engine.rs` | `tickets`: `engine-pin --check` |
   | `engine_pin_check_on_the_real_repo_exits_0` | `crates/xtask/tests/cli.rs` | `tickets`: `engine-pin --check` |
   | `check_keys_passes_on_the_real_repo` | `crates/tools/src/main.rs` | `shuyi-checks`: `check-keys` |
   | `check_text_passes_on_the_real_repo` (keep `--bogus` gives 2) | `crates/tools/src/main.rs` | `shuyi-checks`: `check-text` |
   | `the_checks_pass_on_this_repository` (keep `max_literals` is 0, which no step checks) | `crates/tools/src/game_tools/tests.rs` | `shuyi-checks`: both |
   | `the_real_repo_has_the_pinned_engine_s_pack` | `crates/tools/src/skill_pack.rs` | `shuyi-checks`: `skill-pack --check` |

   **Either order with 1224:** if 1224 is done, delete the pack test it
   moved instead. Before deleting, check that the step still runs the same
   command.
2. **Keep a success-path test for each wrapper,** so mutants still fail.
   Split `ticket_lint` into `fn ticket_lint_in(root: &Path, args:
   &[String]) -> u8` and test it on a temp dir (`tickets.rs` has
   `make_temp_tickets_dir`). Do the same for any wrapper whose 0 path
   loses its only test, `engine::check` on a folder with no problem too.
3. Add `.github/workflows/main-health.yml`. It runs on a schedule every
   10 minutes (`"7-59/10 * * * *"`) and on `workflow_dispatch` with a
   `dry_run` input that defaults to `true`, as `engine-watch.yml` does.
   Don't use `workflow_run`, which zizmor flags. Set `permissions: {}`
   at the top and give the one job `actions: read` and `issues: write`.
   It needs no checkout. Use `concurrency: main-health` with
   `cancel-in-progress: false`.
4. Its bash step uses `set -euo pipefail` and no `$?` capture. For each
   of `CI`, `CodeQL` and `Security`, take the newest completed push run
   on `main` that wasn't cancelled (`gh run list --workflow <name>
   --branch main --event push --status completed --json
   databaseId,conclusion,headSha,url`). Read its jobs with `gh run view
   <id> --json jobs`. The run is red when a required check in it
   failed: `ci-result`, `tickets`, `codeql-result`, `deny`, `machete`,
   `typos` or `zizmor` (ADR-0041). Read the jobs, not the run's
   conclusion: `bench` fails without blocking until 1250.
5. If something is red and no `main-red` issue is open, open one titled
   "main is red". List each red workflow's failed job, run link, head
   commit and that commit's PR (the `(#NNN)` in its subject). End the
   body with "Fixing it? Comment here with your PR before you start."
   If the issue is already open, edit its body. If nothing is red, close
   the issue with the green runs' links. Create the label first with
   `gh label create main-red --force`. A dry run only prints.
6. In `work-ticket` §6, add to the bullet "Wait for CI. If a check
   fails…": if it fails on something the PR didn't touch, run `gh issue
   list --label main-red --state open`. If the issue names an open fix
   PR, wait for it to merge, then merge `origin/main`. If you can't
   wait, merge its branch (`git fetch origin pull/<n>/head && git merge
   FETCH_HEAD`). If it names none, comment your PR on the issue first,
   then fix it. Put one line after `run-gates`' *Order* list that points
   there. Then run `pwsh -File scripts/sync-agent-skills.ps1`.
7. In ADR-0042's Decision bullet "If `main` goes red after a merge…",
   add that the `main-red` issue (ticket 0176) names the one fix PR.
8. **Advisories.** In `work-ticket` §6 and `run-gates`, beside step 6's
   line: when `deny` fails on an advisory the PR didn't add, check the
   `main-red` issue; if no PR names the advisory, open one that changes
   only `Cargo.lock` (`cargo update -p <crate> --precise <fixed>`),
   comment it on the issue, and never fold the bump into the ticket's
   own PR. `main-health`'s issue body lists a red `deny` with the
   advisory ids. Optionally, mark the `deny` gate in
   `crates/xtask/src/gates.rs` to keep going on failure (the run still
   exits non-zero), with a unit test.

## Acceptance criteria

- [ ] A dispatch dry run of `main-health` prints its decision and
      changes no issue (run link in the PR body).
- [ ] With a second copy of an open ticket (same id) in
      `tickets/open/`, `cargo test -p xtask -p trpg-tools` passes and
      `cargo xtask ticket-lint` fails with `duplicate ticket id`. The copy
      is then deleted.
- [ ] The ten tests of step 1 are gone (or cut down as it says), and
      `the_real_repo_lists_0761_and_0477` still passes.
- [ ] `work-ticket` and `run-gates` say a `deny` advisory from `main`
      gets its own lockfile-only PR.
- [ ] `work-ticket` and `run-gates` name the `main-red` issue, and
      `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `ticket_lint_in` gives 0 on a clean fixture and 1 on a fixture
  with a duplicate id; the same for each wrapper from step 2.
- Workflow: one dispatch dry run on the branch (`gh workflow run
  main-health.yml --ref <branch>`); zizmor passes on the new file.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
