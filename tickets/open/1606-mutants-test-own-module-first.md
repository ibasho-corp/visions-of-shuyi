---
id: "1606"
title: "The mutants baseline tests only the mutated crates, and a mutant's own module's tests run first"
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1601"]
nick_input: none
completed:
---

# 1606 — The mutants baseline tests only the mutated crates, and a mutant's own module's tests run first

## Context

`.github/workflows/mutants.yml` is the slowest check of most pushes that
change Rust code. In the audit's sample of green one-shard runs since
2026-12-05 the medians were 24 minutes for the workflow, 14.6 for its
`baseline` job and 6.5 for the shard. Two parts of it wait for nothing
useful:

- **The baseline tests everything.** The shards wait for `cargo nextest run
  --workspace` (about 6,100 tests), but cargo-mutants tests a mutant with
  its own package's tests only, and CI's `test` legs run the whole suite on
  the same push anyway. The `gate` job (fmt, clippy) also runs when no
  mutant is left to test, and on drafts, although CI's own `fmt` and
  `clippy` run then too.
- **A mutant waits for the alphabet.** nextest runs tests of equal priority
  in name order, so a mutant in `screens::…` first waits for every module
  that sorts before it. Caught `trpg-ui` mutants took a median of 35 s of
  testing. Over ten modules that time follows the module's place in the
  alphabet closely, though those modules' own tests take 0.1 to 7 s.
  The estimate with them first is 5 to 10 s. That a mutant is caught by its
  own module's tests is inferred from this, not read in the logs.

The rules this builds on:
[ADR-0073](../../docs/adr/0073-mutation-shards-build-incrementally-and-run-slow-tests-last.md)
(slow tests last) and
[ADR-0100](../../docs/adr/0100-mutation-shards-of-at-most-sixty-mutants-with-a-150-minute-limit.md)
(shards, and why they wait for `gate` and `baseline`). 1601 first: today
the baseline's last test is the one 1601 fixes.

Found by the full audit of 2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- `baseline` tests only the packages with mutants left to test; `gate` is
  skipped when there are none.
- `cargo xtask mutants-order <diff>`, run in `plan` and used by the `pr` job.
- Dated notes in ADR-0073 and ADR-0100, and a line in 1425's Context: the
  engine's workflow must keep both.

**Out (do not do):**
- Skipping a test or a mutant, or changing the shard counts, the timeout,
  `--iterate` or the slow list.
- Building once per shard and mutants whose lines shifted (1609).
- Running `cargo mutants` on Nick's machine, except with `--list`.
- **If 1425 is done first**, the workflow is the engine's: these become
  inputs of it, which needs an engine change (Nick's OK first, the
  `engine-change` skill): the baseline's packages and a step before the
  mutants run. Stop and ask.

## Implementation steps

1. **Check the inference first.** Download one finished run's
   `mutants-pr-*` artifacts with `gh run download`, and in
   `mutants.out/log/` find the failing test of at least 30 caught `trpg-ui`
   mutants. Count how many failed in the mutant's own module. Under about
   half, leave out steps 4 and 5, write the count in the notes and do the
   rest. Don't quote log text in the PR: it can hold private content.
2. **Baseline.** In `plan`'s count step, map the `crates/<folder>/` of each
   line of `mutants.txt` to the `name` in that folder's `Cargo.toml` (the
   `trpg-` prefix is not everywhere: `xtask`; the file doesn't exist when
   the diff is empty). Output them as `-p` arguments.
   `baseline` reads them from an `env:` variable (never `${{ }}` inside
   `run:`, which zizmor refuses) and passes them in place of `--workspace`
   and its two `--exclude`s.
3. **Gate.** `gate` gets `needs: [changes, plan]` and
   `if: needs.plan.outputs.mutants != '0'`. On a draft `plan` is skipped,
   so `gate` is too. `mutants (diff)` still needs `plan`, so a failed plan
   stays red.
4. **The order.** Add a pure function in a new
   `crates/xtask/src/mutants_order.rs` (`mutants_rules.rs` is built only for
   the tests) that turns the diff's changed paths
   and the list of source files into one nextest override with
   `priority = 100`, printed by `cargo xtask mutants-order <diff>`:
   - `crates/<c>/src/a/b.rs` and `src/a/b/mod.rs` give `test(/^a::b::/)`;
   - a file that has other modules below it (`src/a/b/` holds more than
     test files) gives only its own test modules,
     `test(/^a::b::\w*tests?::/)`, or it would bring them all to the front;
   - `lib.rs` and `main.rs` give `test(/^\w*tests?::/)`;
   - a changed `tests/it/x.rs` gives `test(/^x::/)`; `tests/it/main.rs` and
     a file straight under `tests/` give nothing;
   - names are escaped, and an empty result prints nothing.
5. Make the block once, in `plan`, when there are mutants to test: every
   shard would otherwise build xtask first. `plan` builds nothing today, so
   note the time this adds (it should be under a minute; xtask depends on no
   crate of the game) and correct the job's comment. Hand the block over as
   a job output, read in `pr` from an `env:` variable. Before `cargo
   mutants`, append it to the **end** of `.config/nextest.toml` as another
   `[[profile.mutants.overrides]]`. The first matching override decides a
   test's priority, so the slow tests of the list keep `-100` and still
   run last. cargo-mutants copies the tree, so each copy reads it. A
   failure to make or append it only loses the order: warn (`::warning::`)
   and go on.
6. Write the notes, the `run-gates` skill's *Mutation testing* (what the
   baseline runs) and 1425's line. ADR-0100's note says what this gives up:
   a push whose tests fail only in a crate without mutants now starts its
   shards, and CI's `test` legs still turn it red.

Expected size: about 80 production lines in xtask, 40 in the workflow.

## Acceptance criteria

- [ ] On a PR whose mutants are only in `trpg-ui`, the baseline's log names
      only `trpg-ui`'s tests. The notes give the job's time beside the 14.6
      minutes above; it is shorter.
- [ ] A PR push with no mutants left to test, and a draft, run neither
      `gate` nor `baseline`, and `mutants (diff)` is green.
- [ ] A test broken on purpose in a mutated crate stops the shards (one
      push, then reverted).
- [ ] The same diff, run with and without the order, gives the same
      `MISSED` list, and the median test time of caught `trpg-ui` mutants
      falls to under 12 s. Both runs are linked in the Completion notes.
      (This ticket's own diff has only `xtask` mutants: use a throwaway
      test PR (not a draft) with a `trpg-ui` change, closed after.)
- [ ] CI's `zizmor` passes, and all gates in the `run-gates` skill pass.

## Tests required

- Unit (`mutants_order.rs`): one case for each rule of step 4, two files in
  one diff, a deleted file, and the empty result.
- Unit: the block parses as TOML text of the form nextest reads, checked on
  its exact output for one diff.
- Integration: the PR's own mutants run, and the test PR's.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
