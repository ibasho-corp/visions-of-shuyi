---
id: "0134"
title: A mutants shard logs its disk and memory
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0133"]
nick_input: none
completed:
---

# 0134 — A mutants shard logs its disk and memory

## Context

In PR #483's two mutants runs (40984462041 and 40996161089, ticket
0133), one shard of eight in each run died before its time limit:

- run 40984462041, shard 7: *The runner has received a shutdown
  signal* after 73 minutes;
- run 40996161089, shard 4: *The hosted runner lost communication with
  the server. Anything in your workflow that terminates the runner
  process, starves it for CPU/Memory, or blocks its network access can
  cause this error* after 86 minutes.

Both end as failed or cancelled shards, so `mutants (diff)` is red with
no missed mutant. GitHub gives this message when a hosted runner runs
out of memory or disk. A shard builds each mutant incrementally in two
copies of the tree under `/tmp` (ADR-0073), and those copies grow as
the shard moves through crates; nextest also runs many test processes
at once. Nothing in the log says which one ran out, so the fix can't be
chosen yet.

Ticket 0133 gave big diffs more, smaller shards, which may be enough on
its own. This ticket makes the next loss diagnosable.

2026-12-14: Amended by the 2026-12-14 retro (docs/research/retro-2026-12-14-prs-958-1026.md): one loss now has a known cause. In #962's run 46845149450, `mutants (diff, shard 1)` ran 51 minutes and lost its runner: a mutated hand-written search in the delve code queued tiles forever and ate the memory (commit cfec1ebc, which moved it onto the engine's flow field). The 720 s per-mutant timeout (`mutants.yml:324`) didn't catch it, because the runner died first. Added step 4: cap each test's memory, and prefer the engine's bounded searches. The sampler stays, for losses with other causes.

## Nick input

None.

## Scope

**In:**
- `.github/workflows/mutants.yml`, job `pr`: a sampler that writes the
  free disk of `/` and `/tmp`, the free memory and the size of the
  mutant copies to the job log about once a minute while cargo mutants
  runs, and the same once after it ends (`if: always()`).
- A memory cap per test process in the `pr` job (step 4), so a mutant
  that allocates without bound fails as caught instead of killing the
  runner.
- One line in the `run-gates` skill's mutation section: a search over
  tiles uses the engine's bounded searches (flow field, paths) rather
  than a hand-written queue.

**Out (do not do):**
- Any change to what is tested (`--timeout`, `--jobs`, the nextest
  profile, the shard rule): ADR-0100.
- A fix for losses other than the unbounded search before the sampler
  has shown their cause; when it has, write the fix as its own ticket.

**Either order with 1425** (the engine's redundancy sweep of 2026-11-28): if 1425 is done, `mutants.yml` is
a call to the engine's workflow, so make this change in the engine's
workflow through an engine ticket (the `engine-change` skill), or as one
of the inputs 1425 passes. If not, change the game's file as planned,
and 1425 carries it into the inputs.

## Implementation steps

1. In the step *Run cargo mutants on this shard of the diff*, start a
   background loop before cargo mutants, for example
   `( while sleep 60; do echo "::group::resources $(date -u +%T)"; df -h / /tmp; free -m; du -sh /tmp/cargo-mutants-* 2>/dev/null; echo "::endgroup::"; done ) &`,
   and stop it after (the step's `run` becomes a `|` block; keep
   `CARGO_INCREMENTAL=1` and every cargo mutants flag as they are).
   Check where cargo-mutants puts its copies (`/tmp` by default) and
   name that directory.
2. Add a step after it, `if: always()`, printing `df -h / /tmp` and
   `free -m` once.
3. One sentence in the `run-gates` skill, *Mutation testing (CI only)*:
   a shard that died early has its disk and memory in the `resources`
   groups of its log.
4. **Memory cap.** In the *Run cargo mutants* step, cap each test
   process's memory (for example `ulimit -v` in a nextest wrapper
   script set through the `mutants` profile in `.config/nextest.toml`,
   or `systemd-run --user --scope -p MemoryMax=`), at a size well above
   the unmutated `baseline` job's peak (measure it there first) and
   below the runner's memory shared by `--jobs 2`. Add the bounded-search
   line to `run-gates` and run `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] A shard's log shows a `resources` group about once a minute with
      disk, memory and the copies' size, and one after cargo mutants
      ends.
- [ ] The cargo mutants command line is unchanged apart from how the
      step's `run` is written and the memory cap.
- [ ] A throwaway test that allocates without bound fails under the cap
      with a memory error, and the runner survives (link the run, then
      revert it).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None in Rust: a workflow change. The shards only run on a PR with
  Rust changes, so either work this ticket's PR on top of a small Rust
  change of its own ticket, or check the sampler's output on the next
  PR with mutants and say so in the Completion notes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
