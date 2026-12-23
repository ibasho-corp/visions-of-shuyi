---
id: "1621"
title: "Playtest CI plays a battle only when what it reads changed"
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1621 — Playtest CI plays a battle only when what it reads changed

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

The Playtest workflow (`.github/workflows/playtest.yml`,
[ADR-0014](../../docs/adr/0014-ci-gates-skip-docs-only-prs.md), tickets
0514, 0530 and 0173) plays every battle 100 times with each of three
bots. From 2026-12-05 to 12-20 it did so in 66 runs, at about 68
job-minutes each, and 63 of them gave exactly the tries of an earlier
run. Most were started by a change no battle reads: a drawing or dialogue
file in `crates/content`, a new engine pin.

The cause: `.github/playtest-inputs.sh` makes one hash of all of
`crates/core`, `crates/content`, `crates/bots`, `assets` and the pin, so
any edit there misses the stored reports of all the battles. But the
seeds are fixed, so a battle's tries depend only on the battle as built
(`BattleSetup`, `crates/core/src/battle.rs`: the map, every table, the
units and the triggers), the AI's weights, the bots' settings and the
code that plays it.

With a key per battle, about 41 of those 66 runs would have played
nothing: about 2,500 job-minutes in 16 days, and up to eight runner slots
freed for the other workflows each time. Such a run still builds the tool
(about 7 minutes). The repository is public and Playtest is advisory, so
the gain is waiting and runner slots, not money or a blocked merge.

## Nick input

None.

## Scope

**In:**
- `trpg-tools playtest --keys`: one line per battle, its id and its key.
- The workflow plays only the battles whose key has no stored report, and
  the summary says for each battle `played` or `reused from run <n>`.
- A note under ADR-0014's Playtest row, and `docs/playtesting.md`.

**Out (do not do):**
- Playing a smaller sample first and trusting it: it can miss a rare
  change. Every battle whose key is new plays all its tries.
- Changing the tries, seeds, bots, bands or which battles are split.
- Making Playtest required.
- Moving the plan (1207), the workflow or the merge (1747, 1404) to the
  engine's command.

**Either order with 1207 and 1747:** 1207 moves `playtest::stage` out of
`crates/tools/src/playtest.rs`, and 1747 moves the workflow to the
engine's command and deletes that file. So the key's code goes in a module
of its own that only takes a `BattleStage`, the checks and the settings.
Whichever is done, `.github/playtest-code.sh` lists the files that hold
the stage and the plan at that time. If 1747 is done first, put this
ticket's steps in the workflow it left; if this is first, 1747 carries the
module, the stored reports and the summary's wording over (it says so).
1404 changes only how a split battle's parts are joined: the joined report
is what is stored, whoever joins it.

## Implementation steps

Expected size: about 130 lines of Rust, 130 of workflow and shell, 150 of
tests, 30 of docs.

1. **The key** (`crates/tools/src/playtest_key.rs`): the engine's
   `shuyi_core::state_hash` (64 bits; it takes anything `Serialize`, so
   strings too; no new dependency) over
   - the `Debug` text of every army line's setups of the stage
     (`playtest::stage`, both modes), with `seed` set to 0. `core` uses
     no hash map, so that text is stable;
   - `content.ai`, the personas read from `personas.ron`, the tries, first
     seed and turn cap the workflow uses, and which bots play;
   - the battle's tier and its checks (`Targets::checks_of`), so that a
     changed band plays its battles again instead of showing an old
     verdict;
   - where the army comes from (`playtest::army`'s `from`), which the
     report prints;
   - the rules-code hash, passed as `--code <hash>`.

   Print only ids and keys. The setups hold private content, and the log
   is public.
2. **The rules-code hash** (`.github/playtest-code.sh`), one sha256 of:
   - `git ls-files -s` of `crates/core/src`, `crates/bots/src` and the
     files that play and report a try (`crates/tools/src/playtest.rs`,
     `crates/tools/src/playtest/`, the key's module), without test files
     (`*/tests/*`, `*/tests.rs`, `*_tests.rs`, `*/testkit.rs`), plus
     `rust-toolchain.toml` and the `Cargo.toml` of `core` and `bots` (not
     the root one: it names the engine's commit);
   - the tree of the engine's `crates/core` at the pin. `cargo metadata`
     gives the path of `shuyi-core` after the build, and
     `git -C <path> rev-parse HEAD:crates/core` its tree. Two pins with
     the same tree then give the same key;
   - `Cargo.lock` **without the `source` lines of the engine's
     packages**. They hold the pin's commit, so with them every pin move
     would miss.

   When a part can't be read, the script fails, and the workflow plays
   everything.
3. **The store.** The workflow keeps one folder, `<battle>-<key>/` with
   the report's text, its status and the run that played it. The `build`
   job, after building, restores the newest one (a cache whose name ends
   in the run id, found by its prefix). GitHub lets a push or a dispatched
   run read no pull request's cache, so the `playtest` job also uploads the
   folder as an artifact, and `build` downloads it: on a push to `main`,
   from the merged PR's last run, as `detect` finds it today; on a
   dispatched run, from the branch's last PR run, if it has one. `build`
   then needs `actions: read`. The run needn't have passed: each battle has
   its own status. `build` runs `--keys`, puts the battles without a folder
   in the matrix, and hands the others' reports to the `playtest` job as an
   artifact. That job saves the folder again
   with only the keys of this run. A battle that wasn't played or has no
   status is never stored.
4. **Keep today's whole-input hash in front**, so that identical inputs
   skip the build too, and today's levers in front of that. With no
   battle to play, `play` and `merge` are skipped and `playtest` still
   gathers and judges: a reused blocked battle still fails.
5. **"Run workflow" always plays every battle.** For each battle whose key
   was stored (step 3), it compares the new tries with the stored ones,
   leaving out the times, and fails naming the battle if they differ. That is the
   check that the key misses nothing. The summary says how many battles
   had a stored report, so a run that compared none can't look like a pass.
6. Docs and ADR-0014's note.

## Acceptance criteria

- [ ] On this ticket's PR, a commit that edits only a drawing file of
      `crates/content` gives a run that builds, plays no battle and lists
      each as `reused from run <n>`; a commit that moves one difficulty's
      band in `crates/bots/targets.ron` plays only the battles of that
      difficulty.
      Both runs are linked in the PR, and the test commits are not in its
      final diff.
- [ ] A dispatched run on the branch, after a PR run of the same commit,
      plays all the battles, compares every one with its stored report and
      finds them equal.
- [ ] A battle that is blocked fails the run, played or reused.
- [ ] No log line shows a setup's text.
- [ ] The PR body says how many job-minutes a run that reused everything
      took, against about 68.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (the key): it changes with one unit's HP, one weapon's might, one
  AI weight, one persona weight, one check's band, one army line and the
  code hash; it stays with another battle's change, an effect file, a
  guide picture and the setup's seed; two runs give the same key.
- Unit (beside `playtest_levers_skip_comments_tests_and_presentation` in
  `crates/xtask/src/main.rs`, unix only): the code hash stays for a test
  file's edit and for a lock file that differs only in the engine's
  commit; it changes for a rule's edit and another crate's version.
- Integration: the runs named above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
