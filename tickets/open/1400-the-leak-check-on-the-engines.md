---
id: "1400"
title: "The leak check on the engine's: check-leaks and the workflow guard go, shuyi check-leaks runs in CI, the picture check stays"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1400 — The leak check on the engine's

## Context

The third engine-friction sweep (1397,
`docs/research/2026-11-27-engine-shaped-code-audit.md`, row C1) found
that the game's private-files checks name nothing of the game. The
checks, and the files they live in:

- No tracked file quotes a line of a `.dlg` script or a row of a `.map`
  (`crates/xtask/src/leaks.rs`, ticket 0157, ADR-0118, about 325
  production lines). The game's layer order is in `content_layer.rs`,
  about 65 lines.
- No workflow job with the private files caches `target/` or uploads
  an artifact (`crates/xtask/src/workflow_guard.rs`, 587 lines, compiled
  only for its tests).

Engine ticket 3443 (`ibasho-corp/shuyi-engine`) adds `shuyi check-leaks`,
whose settings live in `shuyi.ron`'s `private_assets`. Each file this
ticket deletes or empties is marked
`// engine-friction: engine#3443, moves (game 1400 deletes it)`.

Both halves of the engine's check are at the pin (engine 3443 and 3499).
Where it differs from the game's:

- It reads every `.dlg` and `.map` of the private checkout under
  `private_assets.folders`, through `parse_dlg`.
- It takes a job as private by `leaks.action`, whose default is the
  template's `private-files`.
- It fails *every* upload of a private job that `leaks.uploads` doesn't
  allow; the game's fails only one under `target/` or `dist/`.
- It doesn't read `cache-workspace-crates`. A private job's `rust-cache`
  step passes with `cache-targets: false` or the literal
  `save-if: false`, as in the game (0198).
- Since engine 4052 (engine PR #1102) it also fails a tracked file that is
  byte-equal to a private file of 256 bytes or more (both paths named), and
  searches for the strings of private `lang/<tag>/*.ron` packs and of the
  tables `leaks.text` names. The game's check has neither. On 2026-12-24 no
  tracked file was such a copy, and the private repository had no pack.

Four checks in the files this ticket empties are the game's own, and the
engine has none of them. They stay:

- `leaks::pictures` (1534, ADR-0146) refuses a tracked picture outside
  `assets/`, `assets-test/`, `assets-src/` and `crates/app/icon/`. The
  engine's `Leaks` settings have nothing for it.
- `workflow_guard::iterate_key_problems` (1466) checks the key of
  `mutants.yml`'s cache of caught mutants.
- `workflow_guard::cache_without_pinned_toolchain` (1465): every
  rust-cache step comes after `./.github/actions/rust-toolchain`.
- `workflow_guard::pushes_not_by_hand` (0778): the story kit goes to itch
  only by hand.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the check's speed.
`cargo xtask check-leaks` takes 29 to 52 s of the 77 to 104 s `tickets` job
(four runs of 2026-12-21) that every pull request runs, a docs-only one included, and it runs again
in the local gates. `Sources::find` (`leaks.rs`) searches each of the
tree's 1.2 million lines for every short line and every map row, one
pattern at a time (some 490 patterns: hundreds of millions of searches),
and copies seven strings for each of 3.6 million words, in an unoptimized
build. The engine's `check_leaks.rs` at the pin has the same loops. It
should still be much faster, because a dependency builds at `opt-level = 2`
(`Cargo.toml`, `[profile.dev.package."*"]`); nobody has timed it. The same
audit added the missing `mutants.yml` upload, and gave the four checks that
stay a home.

## Nick input

None for the move. An engine ticket for a faster search, if step 4 shows it
is needed, waits for Nick's OK.

## Scope

**In:**
- ~~Move the pin past engine 3443 if it is behind (`engine-change` §7).~~
  (done by the pin move of 2026-12-01, `4a7b556f` → `81ff016f`)
- Set `private_assets.leaks` in `shuyi.ron` to today's values:
  - phrase 7, short 4, row 12;
  - unsearched `tickets/`;
  - no `text`: most public stand-ins of the data tables are close copies
    of the private ones on purpose (ADR-0121), so a search for the
    tables' strings fails on `assets/data/lessons.ron`,
    `assets/data/tips.ron` and the snapshots that show them. Say so in a
    comment beside the setting;
  - `action: "./.github/actions/private-assets"` (without it no job is
    read as private, and the workflows half passes on nothing);
  - `uploads`: every upload of a job with the private files, by its
    `path:` as written: `ci.yml` `clippy` `clippy.json`; `ci.yml` `test`
    `lcov.info`; `ci.yml` `bench` `dist/bench`; `long-run.yml`
    `long-run` `dist/bench/long-report.*`; `mutants.yml` `plan`
    `mutants-iterate/previously_caught.txt`; `mutants.yml` `pr`
    `mutants.out` and `outcomes`; `mutants.yml` `weekly` `mutants.out`;
    `playtest.yml` `detect` `reports/`; `playtest.yml` `build`
    `target/release/trpg-tools`; `playtest.yml` `play` `parts/` and
    `reports/`; `proptest-explore.yml` `explore` `proptest-report`;
    `release.yml` `package` `dist/release/kept/*` (check the list
    against the workflows when starting).
    The playtest build's path becomes `target/release/trpg-tools.enc`
    when 0178 lands. Whichever of the two lands second uses the encrypted
    path here and allows no plain one.
- In CI, `cargo shuyi check-leaks` runs in `ci.yml`'s `shuyi-checks`
  job (it builds trpg-tools and checks out the content), and the
  `tickets` job's `cargo xtask check-leaks` step becomes `cargo xtask
  check-pictures`. In
  `crates/xtask/src/gates.rs` the step moves from "tickets' checks" to
  the `shuyi-checks` gate. `check-leaks` joins xtask's `FORWARDED` and
  the `check-keys, …` line of trpg-tools' `USAGE`
  (`crates/tools/src/main.rs`; its test
  `xtask_forwards_every_command_of_this_program` compares the two), and
  leaves the own-commands list of xtask's `main.rs`
  (`the_forwarded_commands_are_not_xtask_s_own`).
- Delete `leaks.rs`, except `pictures`, `PICTURE_EXTENSIONS`,
  `PICTURE_FOLDERS`, `tracked` and the two picture tests. Those move to
  `crates/xtask/src/pictures.rs` as `cargo xtask check-pictures`, with the
  picture half of today's `command` (its message, exit code 1). It runs
  where `check-leaks` runs today: the "tickets' checks" of
  `crates/xtask/src/gates.rs` and `ci.yml`'s `tickets` job. In `main.rs`
  it takes `check-leaks`'s place in the usage text, the dispatch and the
  own-commands test.
- In `workflow_guard.rs`, delete `check`, `ALLOWED_UPLOADS`, `is_under`
  and `names_target` with their tests, and `main.rs`'s test
  `no_job_with_private_files_caches_or_uploads_a_build`. The rest moves
  to `ci_rules.rs`, without the marker, and `workflow_guard.rs` goes:
  - `PUSH_BY_HAND_ONLY` and `pushes_not_by_hand`;
  - `cache_without_pinned_toolchain`;
  - `ITERATE_PREFIX` and `iterate_key_problems`;
  - their tests, and the parser they use (`jobs`, `steps`, `Step`; one
    `uncomment`, as `ci_rules.rs` has its own).

  `main.rs`'s tests that call them stay and name the new module:
  `story_kit_pushes_to_itch_only_by_hand`,
  `every_rust_cache_step_follows_the_pinned_toolchain` and
  `mutants_iterate_cache_is_keyed_by_pr`.
- `content_layer.rs` is re-exported by `crates/tools/src/content_layer.rs`
  for `check-script` and `voice`: move its code there, remove it from
  `crates/xtask/src/lib.rs`, and update the `xtask` dependency's comment
  in `crates/tools/Cargo.toml` (the dependency stays for `FORWARDED`).
- **1755, either order:** it adds checks of the workflows to
  `workflow_guard.rs` and narrows the `mutants.yml` uploads. If it is done,
  its checks move to `ci_rules.rs` with the others, and `uploads` lists the
  paths as it left them.
- The check takes under about 5 s in CI once the program is built,
  measured (step 4), or the faster search is asked for (below).
- Fix the docs that name the old command. Where the text is about
  pictures it names `check-pictures`, elsewhere `cargo shuyi check-leaks`:
  - `AGENTS.md` and the `work-ticket` skill (pictures);
  - the `run-gates` skill (both), the `content-change` skill (the quotes,
    and the deleted test it names) and `crates/README.md`;
  - ADR-0117 §4's amendment (it names the deleted test and file),
    ADR-0118 §4, ADR-0121, ADR-0129 (its lists of xtask's commands and of
    `content_layer`'s readers), ADR-0146 (pictures), and their rows in
    `docs/adr/README.md`;
  - `docs/engine/boundary.md`'s `check-leaks` row (now the engine's) and
    `docs/engine/friction.md`'s row for it.

**Out (do not do):**
- Skipping the font files (more than half of the lines searched) or any
  other file to save time: that would search less than today.
- Raising `xtask`'s own `opt-level`: this ticket deletes the slow code. Only
  if the ticket has to wait is it worth a line in `Cargo.toml`
  (`[profile.dev.package.xtask]`), timed before and after.
- Changing what counts as a leak. If the engine's rules differ from the
  game's, say so in the completion notes, and keep the stricter rule
  through the settings.
- The game's `cache-workspace-crates: "true"` failure: the engine
  doesn't read it, no private job sets it, and every private rust-cache
  step has `cache-targets: false` or `save-if: false`.

## Implementation steps

1. Write the engine-friction estimate: about 40 lines added (config, CI
   and gate lines, the new command), about 700 removed, tests included;
   the picture check, the three workflow checks and `content_layer` move.
2. Set the config.
3. Run `cargo shuyi check-leaks` locally with the private files checked
   out (`cargo shuyi private-assets`). It must pass on `main`'s files.
   Its workflows line must count the number of jobs that use the action,
   not 0: what `grep -rn "uses: ./.github/actions/private-assets"
   .github/workflows` finds, 28 on 2026-12-22, one a job.
4. Time the old and the new check on the same tree, each already built
   (run it once first): `cargo xtask check-leaks` and `cargo shuyi
   check-leaks`. After the push, read the new step's time in CI's
   `shuyi-checks` job. Put the three numbers in the completion notes. Over
   about 5 s in CI: it needs an engine change (Nick's OK first, the
   `engine-change` skill): the private-files leak check looks for all its
   short lines and rows in one multi-pattern pass over each file, and for
   its phrases without copying words, with identical findings. This ticket
   doesn't wait for it.
5. Plant a 7-word quote of a private line in a scratch file outside
   `tickets/` and `git add` it (only tracked files are searched; never
   commit it). It must fail, naming the place, not the words. Then unstage
   and delete the file.
   Plant a copy of a private file of 256 bytes or more the same way: it
   must fail, naming both paths. Unstage and delete it.
   Plant an upload of `target/` in a private job (a scratch edit): it
   must fail, naming the workflow, the job and the step. Revert it.
   Then, once `check-pictures` is in, `git add` a small `.png` under
   `docs/`: the tickets' checks must fail and name it. Unstage and delete
   it.
6. Delete the old code and update the docs.

## Acceptance criteria

- [ ] `grep -rn "engine-friction: engine#3443\|ALLOWED_UPLOADS\|mod leaks" crates`
      finds nothing; `crates/xtask/src/content_layer.rs` and
      `workflow_guard.rs` are gone;
      `ci.yml` runs `cargo shuyi check-leaks` in `shuyi-checks` and no
      `cargo xtask check-leaks`.
- [ ] `cargo shuyi check-leaks` passes in CI on the PR.
- [ ] In CI, the `cargo shuyi check-leaks` step takes under about 5 s once
      built, or the completion notes give its time and the engine ticket
      Nick agreed to (or that he was asked).
- [ ] The planted quote, copy and upload of step 5 fail it locally (noted in
      the completion notes).
- [ ] A tracked `.png` under `docs/` still fails the tickets' checks, in
      the local gates and in CI's `tickets` job (`cargo xtask
      check-pictures`; its two moved tests pass).
- [ ] The toolchain, iterate-key and itch-push checks still run in
      `cargo test -p xtask`, with their tests.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new: the engine's tests cover the leak check, and the game's CI
  run is the proof. The tests of the four checks that stay move with them,
  unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
