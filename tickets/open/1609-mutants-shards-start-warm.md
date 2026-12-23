---
id: "1609"
title: "A mutation shard builds the game once, and a push that only shifts lines keeps the mutants already caught"
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1606"]
nick_input: none
completed:
---

# 1609 — Mutation shards start warm, and shifted lines stay caught

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Two wastes in
`.github/workflows/mutants.yml` (ADR-0073, ADR-0100):

1. **Each shard builds everything twice, cold.** A shard runs
   `cargo mutants --jobs 2`: two copies of the tree, each without
   `target/`. Both build the third-party crates, the engine and the game
   from nothing at the same time on 4 cores. In 52 shards read, the first
   build of a package in a copy took 99 to 292 s, against 7 to 18 s once
   warm. Cold builds were 33% of shard time, about 290 s a shard. One
   shard built for 151 s to test 8 mutants in 31 s.
2. **A push that moves lines tests caught mutants again.**
   `--iterate` matches a mutant by its name, with file, line and column,
   so one line added near the top of a file re-tests all below it. In
   five pairs of consecutive pushes, up to 64 of the 89 mutants the later
   push tested (72%) had been caught by the push before under the same
   file, function and replacement.

The gate must not get weaker (AGENTS.md rule 5): the same mutants, the
same outcomes.

## Nick input

None.

## Scope

**In:**
- The `pr` job builds the shard's packages once and each cargo-mutants
  copy starts from that build.
- The list of caught mutants follows its lines from the tested commit to
  the new one, in a tested xtask function.
- ADR-0100 gets a dated note. The `run-gates` skill's sentence on
  `--iterate` is updated.

**Out (do not do):**
- `--timeout`, `--jobs 2` (except step 3's fallback), the nextest
  profile, and what is mutated.
- `target/` in any cache or artifact: it embeds the private content
  (ADR-0117 §4). The warm folder never leaves the runner.
- A fifth `deps-cache` leg for the shards, unless step 2's build in the
  checkout still takes most of a small shard. Then write down the
  numbers and file a ticket.
- The weekly full run (0155) and the shard's disk log (0134).
- 1425 replaces this file with a call to the engine's workflow, and is
  blocked. If it is done first, this needs an engine change (Nick's OK
  first, the `engine-change` skill): a warm start and a line-following
  caught list in the shared mutation workflow. If this is done first,
  add a line to 1425 naming both as things its inputs must keep.

## Implementation steps

**Part 1, the warm start**

1. Pick a small PR diff and note the outcome lists (`caught`, `missed`,
   `unviable`, `timeout`) and each shard's times from its last run.
2. In job `pr`, before `cargo mutants`, build in the checkout the way
   cargo-mutants does: read its debug log or `mutants.out/log/` for the
   exact command. Today it is a `cargo nextest run --no-run` with
   `--package` for the mutant's own crate, so build **per package of
   this shard's mutants**, one command each: building them together can
   turn on other features and make other builds. Use the same
   environment: `CARGO_INCREMENTAL=1`, `NEXTEST_PROFILE=mutants` and no
   `RUSTFLAGS` (`-D warnings` would make a mutant that only warns
   unviable). List the shard's packages with the same `--in-diff`,
   `--iterate` and `--shard` arguments plus `--list`.
3. Run `cargo mutants` with `--copy-target=true` (27.1 has it) and
   read what the first build in each copy compiles. Registry and git
   dependencies should be fresh. The game's own crates may not be:
   cargo compares file times, and a copy can change them. Check too that
   no test runs with the checkout's path built in
   (`env!("CARGO_MANIFEST_DIR")`): it would read the unmutated tree. If
   more than the mutated crate and what depends on it is built, compare
   `--in-place --jobs 1`, which surely reuses the folder but tests one
   mutant at a time, on both a small and a full shard. Keep the faster,
   and note how long the copy of `target/` takes and the disk left
   (two copies plus the original). If neither makes a small shard
   shorter with the build step counted, leave part 1 out, write the
   numbers in ADR-0100's note, and do part 2 alone.
4. If the warm start moves a shard's fixed cost a lot, check whether the
   shard steps (1 up to 40 mutants, 4 up to 160) still fit, and change
   them only with the numbers in ADR-0100's note.

**Part 2, the caught list**

5. Save the tested commit beside `base.txt`, as `tested.txt`, in job
   `save`. **That is `github.sha`, not the PR's head:** the jobs check
   out the merge commit GitHub makes of the PR and its base, and the
   list's line numbers are that tree's. In `plan`, fetch the old one
   (`git fetch origin <sha>`).
6. Write an xtask command that replaces
   `scripts/mutants-iterate-trim.sh` in the `plan` job. A pure function
   takes the caught names, the `git diff -U0 <old> <new>` hunks and the
   new tree's mutants from `cargo mutants --list --json`, which give each
   mutant's function and its span (check the field names in a real
   output). It keeps a caught mutant only if:
   - its line is in no changed hunk, and maps to a new line by the lines
     added and removed above it;
   - the new tree has a mutant with the same text and column on that
     line;
   - no hunk, also one that only deletes, touches that mutant's function.
     A mutant with no function is dropped.

   It writes the kept mutants with their new lines. Files renamed or
   gone are dropped.
7. Keep 1466's rule before it: when the merge base moved, mutants in
   files the base move changed are dropped. Keep the fallbacks: with no
   `tested.txt`, or an old commit that can't be fetched, do exactly what
   the script does today; with an unknown base, empty the list.
8. `plan` builds nothing today. Measure what building xtask adds there
   (it depends on no crate of the game): keep the job's
   extra time under about a minute, well below what a small push saves.
9. Delete the script, and point `mutants.yml`'s comments at the new
   command. Keep `mutants_iterate_cache_is_keyed_by_pr` green (the cache key
   names the PR and the run, never the base).
10. Add the dated note to ADR-0100: its 2026-11-27 note says "code that
    moves is tested again", which stops being true for a function that
    only moved. The accepted trade stays: a mutant caught once isn't
    tested again when only the test changed.

Expected size: about 200 lines of xtask, 250 of tests, 60 of workflow.
Land part 1 and part 2 as separate commits. If the PR grows past about
2,000 lines, split part 2 off with the `write-ticket` skill.

## Acceptance criteria

- [ ] Part 1 is in with the next two boxes met, or left out by step 3's
      rule with its numbers in the notes.
- [ ] The same diff has the same `caught`, `missed`, `unviable` and
      `timeout` lists before and after part 1.
- [ ] The first build of each package in a copy takes under 60 s, and a
      small PR's shard is shorter overall with the new build step
      counted. The notes hold both numbers.
- [ ] A follow-up push that only adds a line above caught mutants of
      other functions leaves them out: the plan's summary shows the
      count.
- [ ] A push that edits a function tests all of that function's mutants
      again.
- [ ] No step caches or uploads `target/`; `cargo test -p xtask` and
      zizmor pass.
- [ ] ADR-0100 has the note and `run-gates` describes the new rule.
- [ ] The ticket changes no game system (no GDD edit).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (xtask), one each: a line inserted above; a line deleted above;
  an edit on the mutant's line; an edit elsewhere in its function; a
  deletion only, inside its function; two hunks above adding up; a
  renamed file; a new tree with no matching mutant; the base moved with
  the file touched and not touched; no `tested.txt`; an empty list.
- Property: for a random set of hunks, every kept mutant's new line in
  the new text equals its old line in the old text.
- Integration: two pushes of this PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
