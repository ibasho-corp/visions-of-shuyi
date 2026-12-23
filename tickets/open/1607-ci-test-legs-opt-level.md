---
id: "1607"
title: "Measure the CI test legs with the rules, content, bots and tools crates lightly optimized, and keep it if a leg gets shorter"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1601"]
nick_input: none
completed:
---

# 1607 — Measure the CI test legs with four crates lightly optimized

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`Cargo.toml` builds dependencies at `opt-level = 2`
(`[profile.dev.package."*"]`), but the workspace's own crates at 0. So
`trpg-core`, `trpg-content`, `trpg-bots` and `trpg-tools` run
unoptimized in every CI test. Tests that mostly play bots take about
520 of the Ubuntu leg's test-seconds and 1,100 of Windows's (each
test's own time added up, run 50691516066; the leg runs several at
once). The longest single ones take 58, 53, 48 and 48 s on Ubuntu, 127,
111, 95 and 91 s on Windows.

**The gain is unknown.** 0537 measured the bots 8 to 10 times slower in
debug than in release, but release also drops the debug assertions
(`next_command` in `crates/core/src/ai.rs` clones the state and applies
each command again in one) and adds LTO. This ticket keeps the
assertions, and must pay for optimizing about 150,000 lines. So it
measures first and decides by a rule.

Optimizing workspace crates in the shared dev profile was turned down
twice: in ADR-0073 because it slows every mutant's rebuild, in 0537
because it slows every other build.
Neither reason applies to CI's `test` job, which builds once and runs
once.

1601 comes first: its test builds a whole program during the run, and
hides any other change.

## Nick input

None.

## Scope

**In:**
- `.github/workflows/ci.yml`, job `test`: the four crates at
  `opt-level` 1, then 2, on each leg, measured; the setting is kept only
  under the rule in step 5.
- A dated note in ADR-0073 with the numbers and the decision, whichever
  way it goes.
- The cost of one content load in a test process, recorded (step 4).

**Out (do not do):**
- `Cargo.toml`'s profiles, local builds, the local gates, `mutants.yml`.
- Turning off debug assertions or overflow checks anywhere.
- Running `trpg-ui`'s unit tests in one process. Step 4 only says
  whether it is worth a ticket.
- Making single tests cheaper: 1608. Either order works; say in the
  notes which of the two was in the tree measured.

## Implementation steps

1. Take the "before" numbers: three runs of the `test` job on this PR's
   branch with no setting (re-run the job; runner speed varies about
   1.7 times between runs, so one run proves nothing). The PR must not be
   a draft (a draft runs Ubuntu only) and must already change `ci.yml`,
   if only by a comment, or the job is skipped as docs. Don't push while
   a run you need is going: a push cancels it. For each leg note
   the build time and the test time of the step that runs the tests, and
   whether the dependency cache was a full hit.
2. Pass cargo the setting in the steps that run the tests, for each of
   `trpg-core`, `trpg-content`, `trpg-bots` and `trpg-tools`:

   ```
   --config 'profile.dev.package.trpg-core.opt-level=1'
   --config 'profile.dev.package.trpg-core.debug-assertions=true'
   --config 'profile.dev.package.trpg-core.overflow-checks=true'
   ```

   That is 12 flags. Fold the command over lines with YAML's `>-`: the
   Windows step runs in PowerShell, where a trailing `\` doesn't continue
   a line. A step's `env:` can't do it, as cargo reads no variable for a
   package's profile.

   The last two flags are the dev profile's defaults, written out so that a
   later profile change can't drop them: say so in a comment. The
   `deps-cache` job already passes profile settings with `--config`.
   Check that `cargo llvm-cov nextest` hands `--config` on to cargo; if
   it doesn't, write the same settings to `$CARGO_HOME/config.toml` in a
   step before it.
   - Don't use job-level `CARGO_PROFILE_*` variables: rust-cache puts
     variables starting with `CARGO` in its key, so the job would miss
     the cache `deps-cache` saves.
   - `deps-cache` needs no change. The dependencies' settings stay the
     same and rust-cache drops the workspace's own builds.
   - The doc-test step (Ubuntu) builds in another folder than llvm-cov,
     so it builds these crates itself either way. Leave it at today's
     settings unless its log shows that the setting saves time, and
     count its time in the leg's total.
3. Measure level 1, then level 2, three runs each, as in step 1. Check
   in the log that the dependency cache is still a full hit.
4. From the same logs, note what a content load costs a test process:
   compare `trpg-ui`'s unit tests that load nothing (about 0.015 s
   each) with its median, and add up the crate's test-seconds, before
   and after. `harness::embedded` (`crates/ui/src/harness.rs`) keeps one
   load per process, but nextest starts a process per test, so about
   2,000 of its 2,414 tests load the content again. Divide the crate's
   total by the runner's cores for its wall time. If it is still over a
   minute on Windows, say in the notes that running those tests in one
   process is worth a ticket; otherwise say that it isn't.
5. Decide, leg by leg, on the median of build plus tests:
   - keep the better level on a leg that gets at least about 1.5 minutes
     shorter;
   - on Ubuntu, also compare `lcov.info`'s line coverage of the four
     crates with the "before" run. If a crate moves by more than about
     0.5 points, leave Ubuntu at today's settings;
   - if no leg qualifies, take the setting out and close the ticket with
     the numbers. That is a good result too.
6. Write the note in ADR-0073: the numbers, the decision, and why CI's
   test legs may differ from the mutation shards. If a level stays, add
   a comment in `ci.yml` pointing there.

Expected size: about 20 workflow lines and the ADR note.

## Acceptance criteria

- [ ] The Completion notes hold a table: leg × (none, level 1, level 2),
      with build and test time of three runs each.
- [ ] The setting is in `ci.yml` only for legs whose median is about 1.5
      minutes shorter or more, or nowhere.
- [ ] If it stays, debug assertions and overflow checks are set
      explicitly for each of the four crates, and the test count of each
      leg equals the one before.
- [ ] `git diff origin/main...HEAD -- Cargo.toml .github/workflows/mutants.yml`
      is empty.
- [ ] ADR-0073 has the dated note.
- [ ] The notes give the content load's cost and the answer on
      `trpg-ui`'s one-process run.
- [ ] The ticket changes no game system (no GDD edit).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- No new test: the PR's own `test` legs are the check. A test that fails
  only when optimized is a real finding: fix it or leave the crate out,
  never skip the test.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
