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
`tickets`, `test` ×3 and `coverage` red, because xtask tests re-run
`tickets` job commands on the real repository (for example
`ticket_lint_succeeds_on_the_real_repo`, `crates/xtask/src/main.rs:1336`).
The mutants `baseline` job (`mutants.yml:94`) runs them too.

ADR-0042 says a red `main` is fixed first. This ticket makes that fix
happen once.

2026-12-14: Amended by the 2026-12-14 retro (docs/research/retro-2026-12-14-prs-958-1026.md): two more cases. (1) The serde_json advisories RUSTSEC-2026-0649, -0650 and -0659 turned `deny` red on every PR for about 10.5 h; 4 sessions diagnosed it, one wrote a fix that was thrown away (8502dc7c, never on `main`), and the fix finally rode inside an unrelated PR (#1002, 2c23dfe5). `cargo xtask gates` stops at the first failing gate (`crates/xtask/src/gates.rs:208`), so a red `deny` also hid every later gate. (2) #965 and #962 merged 22 s apart (fa72c1f7, 7cf4225c on 12-02) and `main` was red for about 2 h 44 min: one more case for the merge-without-updating risk ADR-0042 accepts, counted by the `main-red` issue, not fixed here. Bucket siblings: 1505 (docs-only CI), 1500 (apt sources, in PR #1027; this retro's retry part waits for that merge).

2026-12-17: engine 3755 (ibasho-corp/shuyi-engine#1034, passed by the
pin move of 2026-12-17) solved the same problem in the engine's own
xtask: a key computed from what failed (gate name plus each failed test,
each `error` line with its place, each `Diff in <file>`, with paths,
line numbers, times and run ids taken out), a claim as the ref
`refs/shuyi/fixes/<key>` on `origin` (first push wins; `who`, `wait`,
`release`, `renew`, stale after 2 h without a PR or 24 h), a failed
gate's row naming the owner or `nobody fixes it yet: <command>`, and the
gate run once more on `origin/main` to say `the base fails too`. The
engine's xtask isn't published, so the game can't call it.

## Nick input

None. Verified by a dry run of the workflow and by the xtask tests.

## Scope

**In:**
- A `main-health` workflow that keeps one `main-red` issue open while
  `main` is red and closes it when `main` is green.
- `work-ticket`, `run-gates` and ADR-0042 say: a PR red from a red
  `main` waits for or merges the open fix PR, and doesn't fix it again.
- xtask tests that only repeat a `tickets` job command on the real
  repository go. The `tickets` job and `run-gates` still run each one.
- A `deny` advisory on `main` gets its own lockfile-only PR, opened by
  the first session that sees it (step 8).
- Optional: `cargo xtask gates` runs on past a failing `deny` and
  reports it at the end, so the later gates still say something.
- Optional, after the `main-red` issue: the game's `cargo xtask gates`
  says, for a failed gate, whether it fails on `origin/main` too and
  names the fix PR from the `main-red` issue, on the model of engine
  3755's gate rows (read `crates/xtask/src/fix.rs` and `gates.rs` at the
  pin). A claim ref per failure is not copied unless the issue proves
  too coarse; if porting it would pass about 1,500 lines, run
  `engine-friction` (engine feature: `cargo shuyi` could carry it; any
  engine step waits for Nick's OK).

**Out (do not do):**
- **A merge queue or "require up to date".** ADR-0042 rejected both
  ("Revisit if `main` goes red often"), and one 25-minute red is not
  often. The closed `main-red` issues become the count a later ticket
  and ADR would need.
- Two open PRs taking one ticket or ADR number: 0131 and 0144.
- Cancelled runs shown as neutral, fixed proptest seeds: 0150.
- Push runs on `main` cancelling each other: 0174 keys them by sha.
  The issue closes on the next green run.
- `the_real_repository_reads` (`crates/engine-watch/src/fetch.rs`) and
  `check_script_exits_zero_on_the_repository_scripts`: no `tickets`
  job step repeats them.

## Implementation steps

1. Add `.github/workflows/main-health.yml`. It runs on a schedule every
   10 minutes (`"7-59/10 * * * *"`) and on `workflow_dispatch` with a
   `dry_run` input that defaults to `true`, as `engine-watch.yml` does.
   Don't use `workflow_run`, which zizmor flags. Set `permissions: {}`
   at the top and give the one job `actions: read` and `issues: write`.
   It needs no checkout. Use `concurrency: main-health` with
   `cancel-in-progress: false`.
2. Its bash step uses `set -euo pipefail` and no `$?` capture. For each
   of `CI`, `CodeQL` and `Security`, take the newest completed push run
   on `main` that wasn't cancelled (`gh run list --workflow <name>
   --branch main --event push --status completed --json
   databaseId,conclusion,headSha,url`). Read its jobs with `gh run view
   <id> --json jobs`. The run is red when a required check in it
   failed: `ci-result`, `tickets`, `codeql-result`, `deny`, `machete`,
   `typos` or `zizmor` (ADR-0041). Read the jobs, not the run's
   conclusion: `bench` fails without blocking until 1250 (`ci.yml:496`).
3. If something is red and no `main-red` issue is open, open one titled
   "main is red". List each red workflow's failed job, run link, head
   commit and that commit's PR (the `(#NNN)` in its subject). End the
   body with "Fixing it? Comment here with your PR before you start."
   If the issue is already open, edit its body. If nothing is red, close
   the issue with the green runs' links. Create the label first with
   `gh label create main-red --force`. A dry run only prints.
4. In `work-ticket` §6, add to the bullet "Wait for CI. If a check
   fails…": if it fails on something the PR didn't touch, run `gh issue
   list --label main-red --state open`. If the issue names an open fix
   PR, wait for it to merge, then merge `origin/main`. If you can't
   wait, merge its branch (`git fetch origin pull/<n>/head && git merge
   FETCH_HEAD`). If it names none, comment your PR on the issue first,
   then fix it. Put one line after `run-gates`' *Order* list that points
   there. Then run `pwsh -File scripts/sync-agent-skills.ps1`.
5. In ADR-0042's Decision bullet "If `main` goes red after a merge…",
   add that the `main-red` issue (ticket 0176) names the one fix PR.
6. Delete the real-repo checks, and keep the argument and fixture
   checks that share a test with them:
   - ticket-lint: `main.rs:1336`, `tickets.rs:864`
     `real_repo_tickets_pass`, `tests/cli.rs:20`.
   - check-keys and check-text: `main.rs:1578`, `main.rs:1594` (keep
     `--bogus` → 2), `game_tools/tests.rs:492`
     `the_checks_pass_on_this_repository`.
   - engine-pin: `main.rs:1584` (keep the `check_report` and argument
     lines), `engine.rs:614` `the_real_repo_agrees_with_itself`,
     `tests/cli.rs:77`.
   - skill-pack: `skill_pack.rs:236`. **Either order with 1224:** if
     1224 is done, delete the test it moved instead.
7. Keep a success-path test for each wrapper, so mutants still fail.
   Split `ticket_lint` into `fn ticket_lint_in(root: &Path, args:
   &[String]) -> u8` and test it on a temp dir (`tickets.rs` has
   `make_temp_tickets_dir`). Do the same for any wrapper whose 0 path
   loses its only test.
8. **Advisories.** In `work-ticket` §6 and `run-gates`, beside step 4's
   line: when `deny` fails on an advisory the PR didn't add, check the
   `main-red` issue; if no PR names the advisory, open one that changes
   only `Cargo.lock` (`cargo update -p <crate> --precise <fixed>`),
   comment it on the issue, and never fold the bump into the ticket's
   own PR. `main-health`'s issue body lists a red `deny` with the
   advisory ids. Optionally, mark the `deny` gate in
   `crates/xtask/src/gates.rs` to keep going on failure (the run still
   exits non-zero), with a unit test.
9. **Optional: gate rows that name the fix.** After steps 1–3, read the
   engine's `crates/xtask/src/fix.rs` and `gates.rs` at the pin (engine
   3755). Make the game's `cargo xtask gates` say, for a failed gate,
   whether it also fails on `origin/main` (`the base fails too`) and
   which fix PR the open `main-red` issue names (or that none does).
   Take the design, not the code. Add a claim ref keyed from the
   failure only if the issue proves too coarse; estimate the lines first
   (ADR-0092) and run `engine-friction` past about 1,500.

## Acceptance criteria

- [ ] A dispatch dry run of `main-health` prints its decision and
      changes no issue (run link in the PR body).
- [ ] With a second copy of an open ticket (same id) in
      `tickets/open/`, `cargo test -p xtask` passes and `cargo xtask
      ticket-lint` fails with `duplicate ticket id`. The copy is then
      deleted.
- [ ] `rg -n "real_repo|on_this_repository" crates/xtask` finds no test.
- [ ] `work-ticket` and `run-gates` say a `deny` advisory from `main`
      gets its own lockfile-only PR.
- [ ] `work-ticket` and `run-gates` name the `main-red` issue, and
      `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `ticket_lint_in` gives 0 on a clean fixture and 1 on a fixture
  with a duplicate id; the same for each wrapper from step 7.
- Unit (if step 9 takes failure keys): a failure seen from two worktree
  paths gives one key.
- Workflow: one dispatch dry run on the branch (`gh workflow run
  main-health.yml --ref <branch>`); zizmor passes on the new file.

## Amended by the 2026-11-28 retro

From the [retro of PRs #736–#844](../../docs/research/retro-2026-11-28-prs-736-844.md).

Split step 6 (delete the real-repo tests that repeat the tickets job) into its own small ticket and do it first: one ticket-file error fails tickets plus three test legs plus coverage, about 46–56 job-minutes each time, 4 times in 9 days, once on `main`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
