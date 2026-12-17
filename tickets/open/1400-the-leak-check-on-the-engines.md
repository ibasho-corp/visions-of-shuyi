---
id: "1400"
title: "The leak check on the engine's: check-leaks and the workflow guard go, shuyi check-leaks runs in CI"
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
  an artifact (`crates/xtask/src/workflow_guard.rs`, 388 lines, compiled
  only for its tests).

Engine ticket 3443 (`ibasho-corp/shuyi-engine`) adds `shuyi check-leaks`,
whose settings live in `shuyi.ron`'s `private_assets`. Each file this
ticket deletes is marked
`// engine-friction: engine#3443, moves (game 1400 deletes it)`.

2026-11-28 (game 0198): `workflow_guard.rs` now passes a private job's
`rust-cache` step with the literal `save-if: false` (restore only) as
well as `cache-targets: false`, and no longer passes the
`cache-workspace-crates`/`cache-all-crates` "false" pair; `ci.yml`'s
`test` and `bench` restore `deps-cache`'s `target/` that way.

2026-12-16 (game 1534, ADR-0146): `check-leaks` also refuses a tracked
picture outside `assets/`, `assets-test/`, `assets-src/` and
`crates/app/icon/` (`leaks::pictures` and its two tests). engine#3443
doesn't cover it: when this ticket deletes `leaks.rs`, keep that check
in the game (a small `cargo xtask` check in the tickets' checks) unless
`shuyi check-leaks` has gained a setting for it by then.
engine#3443's Scope failed any step without `cache-targets: false`;
its amendment (shuyi-engine PR 692, Nick's OK) passes the literal
`save-if: false` and fails the pair, as here. Check that it merged
before porting.

2026-12-04 (game 1466): `workflow_guard.rs` gained
`iterate_key_problems` and `ITERATE_PREFIX`, which check the key of
`mutants.yml`'s cache of caught mutants (the PR and the run, never the
merge base). It is no leak check and engine#3443 doesn't cover it, nor
should it: it names this game's workflow. When 1400 deletes the file,
it moves that function (and the `jobs`/`steps` readers it uses, and its
tests and `main.rs`'s `mutants_iterate_cache_is_keyed_by_pr`) to
`ci_rules.rs` instead of deleting it.

2026-12-01 (pin move `4a7b556f` → `81ff016f`): engine 3443 (#701) and
3499 (#712, the workflows half) are at the pin; PR 692 merged
2026-11-29. The engine's check differs from the game's in what Scope
now carries: it reads the private checkout's every `.dlg` and `.map`
under `private_assets.folders` (the same 10 scripts and 31 maps today)
through `parse_dlg`; it treats a job as private by `leaks.action`, whose
default is the template's `private-files`; it fails *every* upload of a
private job that `leaks.uploads` doesn't allow (the game's fails only
one under `target/` or `dist/`); and it doesn't read
`cache-workspace-crates`. `content_layer.rs` and `workflow_guard.rs`
have other users (below).

2026-12-04 (game 1465): `workflow_guard.rs` gains
`cache_without_pinned_toolchain` and its test (every rust-cache step
comes after `./.github/actions/rust-toolchain`, so the runner image's
toolchains don't change the key), and `main.rs` the test
`every_rust_cache_step_follows_the_pinned_toolchain`. It is not a
private-files check, so engine#3443 doesn't need it: it stays with
`pushes_not_by_hand` in the file of their own (Scope below).

## Nick input

None.

## Scope

**In:**
- ~~Move the pin past engine 3443 if it is behind (`engine-change` §7).~~
  (done by the pin move of 2026-12-01, `4a7b556f` → `81ff016f`)
- Set `private_assets.leaks` in `shuyi.ron` to today's values:
  - phrase 7, short 4, row 12;
  - unsearched `tickets/`;
  - `action: "./.github/actions/private-assets"` (without it no job is
    read as private, and the workflows half passes on nothing);
  - `uploads`: every upload of a job with the private files, by its
    `path:` as written: `ci.yml` `clippy` `clippy.json`; `ci.yml` `test`
    `lcov.info`; `ci.yml` `bench` `dist/bench`; `long-run.yml`
    `long-run` `dist/bench/long-report.*`; `mutants.yml` `pr`
    `mutants.out` and `outcomes`; `mutants.yml` `weekly` `mutants.out`;
    `playtest.yml` `detect` `reports/`; `playtest.yml` `build`
    `target/release/trpg-tools`; `playtest.yml` `play` `parts/` and
    `reports/`; `proptest-explore.yml` `explore` `proptest-report`;
    `release.yml` `package` `dist/release/kept/*` (check the list
    against the workflows when starting).
- In CI, `cargo shuyi check-leaks` runs in `ci.yml`'s `shuyi-checks`
  job (it builds trpg-tools and checks out the content), and the
  `tickets` job's `cargo xtask check-leaks` step goes. In
  `crates/xtask/src/gates.rs` the step moves from "tickets' checks" to
  the `shuyi-checks` gate. `check-leaks` joins xtask's `FORWARDED` and
  leaves the own-commands list of `main.rs`'s
  `the_forwarded_commands_are_not_xtask_s_own`.
- Delete `leaks.rs` and its line in `main.rs`. In `workflow_guard.rs`,
  delete `check`, `ALLOWED_UPLOADS`, `is_under` and `names_target` with
  their tests, and `main.rs`'s test
  `no_job_with_private_files_caches_or_uploads_a_build`.
  `PUSH_BY_HAND_ONLY` and `pushes_not_by_hand` (ticket 0778,
  `story_kit_pushes_to_itch_only_by_hand`), and
  `cache_without_pinned_toolchain` (ticket 1465) stay, with the parser they
  use (`jobs`, `steps`, `Step`, `uncomment`), in a file of their own
  name, without the marker.
- `content_layer.rs` is re-exported by `crates/tools/src/content_layer.rs`
  for `check-script` and `voice`: move its code there, remove it from
  `crates/xtask/src/lib.rs`, and update the `xtask` dependency's comment
  in `crates/tools/Cargo.toml` (the dependency stays for `FORWARDED`).
- Fix the docs that name the old command: `AGENTS.md`, the
  `content-change` skill, ADR-0118's "how it is checked" line and
  `run-gates`, `docs/engine/boundary.md`'s `check-leaks` row (now the
  engine's) and `docs/engine/friction.md`'s row for it.

**Out (do not do):**
- Changing what counts as a leak. If the engine's rules differ from the
  game's, say so in the completion notes, and keep the stricter rule
  through the settings.
- The game's `cache-workspace-crates: "true"` failure: the engine
  doesn't read it, no private job sets it, and every private rust-cache
  step has `cache-targets: false` or `save-if: false`.

## Implementation steps

1. Write the engine-friction estimate: about 30 lines added (config, CI
   and gate lines), about 750 removed; `content_layer` moves.
2. Set the config.
3. Run `cargo shuyi check-leaks` locally with the private files checked
   out (`cargo shuyi private-assets`). It must pass on `main`'s files.
   Its workflows line must count the 27 jobs that use
   `./.github/actions/private-assets`, not 0.
4. Plant a 7-word quote of a private line in a scratch file. It must
   fail, naming the place, not the words. Then remove the scratch file.
   Plant an upload of `target/` in a private job (a scratch edit): it
   must fail, naming the workflow, the job and the step. Revert it.
5. Delete the old code and update the docs.

## Acceptance criteria

- [ ] `grep -rn "engine-friction: engine#3443\|ALLOWED_UPLOADS\|mod leaks" crates`
      finds nothing; `crates/xtask/src/content_layer.rs` is gone;
      `ci.yml` runs `cargo shuyi check-leaks` in `shuyi-checks` and no
      `cargo xtask check-leaks`.
- [ ] `cargo shuyi check-leaks` passes in CI on the PR.
- [ ] The planted quote of step 4 fails it locally (noted in the
      completion notes).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new: the engine's tests cover the check. The game's CI run is
  the proof.

## Completion notes

*(Filled in by the session that completes the ticket.)*
