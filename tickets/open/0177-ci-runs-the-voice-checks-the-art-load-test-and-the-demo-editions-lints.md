---
id: "0177"
title: CI runs the voice checks, the demo edition's lints and tests, and a type-check of the bought-art tests
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1741"]
nick_input: none
completed:
---

# 0177 — CI runs the voice checks, the demo edition's lints and tests, and a type-check of the bought-art tests

## Context

The retrospective of PRs #616–#735
([report](../../docs/research/retro-2026-11-17-prs-616-735.md), T14)
found content checks that pass in CI without checking anything:

- **Voice.** `every_lesson_and_tip_the_guide_says_has_a_clip`
  (`crates/tools/src/voice/tests.rs`) returns at once when `voice/en/` has
  no manifest, and
  `the_disclosure_list_names_the_music_voices_and_licenses_a_package_ships`
  (`crates/tools/src/game_tools/tests.rs`) `continue`s past a missing
  `voice/`. CI's test jobs never have `voice/`: each passes `art: "false"`,
  and `.github/actions/private-assets` copies `voice/` only with the art.
- **The bought-art tests don't compile anywhere on a PR.** The module
  `crates/content/tests/it/private_assets.rs` exists only with the
  `private-assets` feature, and `crates/content/build.rs` stops a build with
  that feature when the art isn't there, so the clippy job never compiles
  it. The engine pin of #1008 broke it (a `match` with no `_` arm), nothing
  saw it before the merge, and the Playtest page had no new build for about
  66 hours (12-12 to 12-14, until 1502). 1741 runs these tests on the PRs
  that change the art or the content; the type-check here is for every PR
  that changes code, and needs no art.
- **Demo.** `crates/content/build.rs` sets the `demo_edition` cfg when
  `SHUYI_CONTENT` names `crates/content/demo`. `demo.yml` compiles it on
  content PRs, but no clippy and no test ever runs under it.

The retro's fourth point (the 192 `skip_without_the_game()` guards) is
dropped: they go through `there_or_skip` in `crates/content/src/bundle.rs`,
which already panics in CI.

1741 is worked first: it adds the `content` output to `changes.yml` and
runs the bought-art tests on PRs, which was part of this ticket. The demo
job here reuses that output.

Amended 2026-12-22 (full audit): the bought-art test job moved to 1741, and
the type-check covers every build of the playtest page
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- CI fetches `voice/` for the Linux `test` leg, and the two voice tests
  fail there when it is missing.
- A `ci.yml` job runs clippy and the tests of `trpg-content` under the
  `demo_edition` cfg on same-repo pull requests whose `content` output
  (1741) is true.
- A type-check without the art (step 5): an env var lets `build.rs` build
  with the `private-assets` feature and no art, the clippy job compiles
  with it what `playtest-itch.yml` builds, and the `engine-pin` skill runs
  the same commands before a pin PR.
- A line in the `content-change` skill: run the bought-art tests locally
  after adding a bought file.
- ADR-0040 §6 and ADR-0117 §3 say which jobs now fetch what.

**Out (do not do):**
- The `content` output and the job that runs `private_assets::` on PRs
  (1741).
- The `skip_without_the_game()` guards and a local "N skipped" report (CI
  already fails on them).
- The `story-trial` root (same cfg as the demo; one root is enough).
- Fetching `voice/` in `mutants.yml` or the other `test` legs.
- `demo.yml`'s trigger on a pin move (0172), and dry runs of
  `playtest-itch.yml` (0175).
- The disclosure lists themselves (0180). Either order: this ticket
  changes only the voice test's skip.

**Either order with 1482** (the pins compared by folder): the Linux `test`
leg reads `voice/` after this ticket, so `same-tree.sh` must compare `voice`
too. If 1482 is done, add it there and name this ticket's step as the
exception in 1482's `art: "false"` test, if it needs one.

## Implementation steps

1. **Action.** In `.github/actions/private-assets/action.yml`, add an
   input `voice-without-art` (default `"false"`): with `art: "false"`,
   `"true"` adds `voice` to the sparse folders and runs the existing
   "Put the voice clips beside the game" copy (widen that step's `if:`).
   It sets no `features` output (the art is still out).
2. **Test helper.** In `crates/tools/src/voice.rs`, add
   `#[cfg(test)] pub(crate) fn voice_or_skip(root: &Path, needed: bool) -> bool`:
   `true` when `root/voice` is a folder; otherwise it panics if `needed`,
   else prints a skip line naming `cargo shuyi private-assets` and
   returns `false`. The two tests call it with
   `std::env::var_os("SHUYI_NEEDS_VOICE").is_some()` (read at run time,
   so only the job that fetched `voice/` fails), in place of the silent
   `return` and `continue`. Fix their doc comments.
3. **Test job.** In `ci.yml`'s `test` job, pass
   `voice-without-art: ${{ matrix.os == 'ubuntu-latest' }}` and set
   `SHUYI_NEEDS_VOICE` on that leg only.
4. **Demo job.** Add `demo-edition` to `ci.yml`, with the `if:` of 1741's
   `private-assets` job (`needs.changes.outputs.content == 'true'` and not
   a fork). Its `private-assets` step passes `art: "false"`,
   `content: "true"` and `required: "true"`. Set
   `SHUYI_CONTENT: ${{ github.workspace }}/crates/content/demo`. The path
   must be absolute: `build.rs` resolves it from the crate's folder. Run
   `cargo clippy -p trpg-content --all-targets --locked -- -D warnings` and
   `cargo test -p trpg-content --locked`. Run both locally first. If a test
   checks something the demo leaves out by design, give it
   `#[cfg(not(demo_edition))]` and a comment; never weaken an assertion.
   Its `rust-cache` step has `key: demo-edition`, `cache-targets: false` and
   the `save-if:` the other jobs with the content have (0171, 0174).
   Add the job to `ci-result`'s `needs` (0185 and 1612 edit it too;
   whichever lands later keeps the others' entries), and to `GATES` in
   `crates/xtask/src/gates.rs` with `Filter::Output("content")`, as 1741
   did, or `every_ci_job_is_a_gate_with_its_filter` fails.
5. **Type-check without the art.** In `crates/content/build.rs`, let an env
   var (for example `SHUYI_TYPECHECK_ONLY`) make a build with the
   `private-assets` feature skip the assert on `assets-private/game` and
   write its art tables empty, as a build without the feature does. Add it
   to the `rerun-if-env-changed` lines, and say in a comment that nothing
   built with it may run or ship. In `ci.yml`'s clippy job, add a step with
   the variable set that compiles what the two `--no-run` builds of
   `playtest-itch.yml` ("Build the content's tests with the bought art")
   compile:

   ```bash
   cargo clippy -p trpg-content --all-targets --features private-assets --locked -- -D warnings
   cargo clippy -p trpg-content --all-targets --all-features --locked -- -D warnings
   ```

   In the `engine-pin` skill's step 3, these commands replace the build with
   `--all-features` that 1507 wrote there. Add them to `run-gates` too.
6. **Texts.** Amend ADR-0040 §6 and ADR-0117 §3 for the new job, the
   variable and `voice/`. Add the demo commands to the `run-gates` skill
   (with `SHUYI_CONTENT`). In the `content-change` skill, beside its line on
   `every_bought_file_has_a_credit`, add: after adding a bought file, run
   `cargo test -p trpg-content --locked --features private-assets --test it
   private_assets::` before pushing. Then run
   `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] On the PR, a throwaway commit without step 3's `voice-without-art`
      turns the Linux `test` leg red with `voice_or_skip`'s message (link
      the run in the Completion notes, then revert it).
- [ ] The Linux `test` log shows both voice tests ran, not skipped.
- [ ] `demo-edition` passes on the PR, and a docs-only PR skips it.
- [ ] The `content-change` skill names the local command, and
      `sync-agent-skills.ps1 -Check` passes.
- [ ] A throwaway commit that breaks `private_assets.rs` (a `match`
      with a missing arm) turns the clippy job red on the PR with no art
      fetched (link the run, then revert it).
- [ ] Without the variable, a build with `--features private-assets` and no
      art still stops with today's message.
- [ ] `engine-pin` names the type-check before the pin PR.
- [ ] `zizmor` (the `security` workflow) reports nothing new.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `voice_or_skip` on a temp dir with and without `voice/`, and its
  panic when `needed` (`#[should_panic]`; no `set_var`, which is `unsafe`
  in edition 2024).
- Integration: the two voice tests and the new CI jobs themselves.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
