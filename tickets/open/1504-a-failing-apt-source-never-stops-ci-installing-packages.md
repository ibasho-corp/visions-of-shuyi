---
id: "1504"
title: A failing third-party apt source never stops the game's CI from installing its packages
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1504 — A failing third-party apt source never stops the game's CI from installing its packages

## Context

GitHub's `ubuntu-latest` runners are Ubuntu 26.04 now (image
`ubuntu-26.04`). The image carries a third-party apt source,
`https://packages.microsoft.com/ubuntu/26.04/prod`, that the game never
installs anything from. On 2026-12-13 that source answered
`403 Forbidden`. apt also said the source was "no longer signed", and
`apt-get update` exited 100 even though every Ubuntu source had refreshed.
A step that runs `apt-get update && apt-get install …` takes the update's
failure as its own, so the install never runs and the job fails before it
builds anything. A bare `apt-get update` on its own line does the same,
because a step's `bash -e` (or an explicit `set -euo pipefail`) stops at
it.

The engine hit this first and fixed it: engine ticket 3952
(`tickets/done/3952-apt-source-fails-setup.md` in Shuyi Engine,
[PR #930](https://github.com/ibasho-corp/shuyi-engine/pull/930)). Seen on
the engine's PR #912, job `coverage`, run 49145139646, 2026-12-13. The
engine's rule is that **a failed `apt-get update` is a warning and never
the failure**. apt still refreshes every source that answered, so the
install after it finds the distribution's packages. If a package really
can't be fetched, `apt-get install` fails, and that is the error the
reader sees. The engine's guard is a test that scans every workflow,
action and shell script and fails any `apt-get update` that isn't
followed directly by `||`. 3952's completion notes and PR #930's body
name the game's workflows as the same class, in a repository that PR
couldn't edit. This ticket is that half. It came out of the engine retro
of PRs #838–#941.

By the engine's next run (49174838642) the Microsoft source had
recovered. It can break again on any day the game can't choose, and so
can any other source a runner image carries.

**The class** is every `apt-get update` the game's CI runs on a machine
whose apt sources it doesn't own. The game has no `setup-linux.sh`
(`docs/engine/pins.md`, the #475 row), so every install is written by
hand. `grep -rn "apt-get update" .github scripts tools` finds 18 today,
in 7 workflows. No action under `.github/actions/`, no `.github/*.sh`
and no script under `scripts/` or `tools/` runs one.

Chained with `&&` (13):

| File:line | Job | Installs |
| --------- | --- | -------- |
| `ci.yml:85` | `clippy` | macroquad's libraries |
| `ci.yml:142` | `test` | macroquad's libraries |
| `ci.yml:224` | `deps-cache` | macroquad's libraries |
| `ci.yml:288` | `doc-tests` | macroquad's libraries |
| `ci.yml:511` | `docs` | macroquad's libraries |
| `mutants.yml:189` | `baseline` | macroquad's libraries |
| `mutants.yml:235` | `gate` | macroquad's libraries |
| `mutants.yml:275` | `pr` | macroquad's libraries |
| `mutants.yml:492` | `weekly-baseline` | macroquad's libraries |
| `mutants.yml:530` | `weekly` | macroquad's libraries |
| `playtest.yml:271` | `build` | macroquad's libraries |
| `private-land.yml:184` | `land` | macroquad's libraries (`apt-get update -q &&`) |
| `proptest-explore.yml:61` | `explore` | macroquad's libraries |

Bare, on their own line, where `bash -e` or `set -euo pipefail` stops the
step (5):

| File:line | Job | Installs |
| --------- | --- | -------- |
| `ci.yml:435` | `playdate` | the ARM compiler's `.deb`s (`--download-only`, ticket 0150's retry) |
| `ci.yml:446` | `playdate` | `apt-get install -f` after a failed `dpkg -i` |
| `ci.yml:777` | `bench` | macroquad's libraries and Valgrind |
| `long-run.yml:47` | `long-run` | macroquad's libraries |
| `release.yml:169` | `package` (sniper SDK container, no `sudo`) | git, ssh, the build tools, macroquad's libraries |

`release.yml`'s `package` job runs in the Steam runtime's container,
which carries no Microsoft source today. It is still in the class: the
container's sources aren't the game's either.

## Nick input

None.

## Scope

**In:**
- **Every one of the 18 lines takes the tolerant form,** with the install
  on its own line after it:
  `sudo apt-get update || echo "::warning::apt-get update failed for some source; installing from the lists it could refresh"`.
  `private-land.yml` keeps its `-q` (`sudo apt-get update -q || echo …`).
  `release.yml:169` has no `sudo`. A one-line `run:` becomes a `run: |`
  block of two lines. The installs and their package lists don't change.
- `ci.yml:435` (`playdate`): the update before the download-only fetch
  takes the same form. 0150's retry of the fetch stays as it is.
- `ci.yml:446` (`playdate`, after a failed `dpkg -i`): the same form, so
  `apt-get install -f` still runs.
- **The guard,** in the game's own checks, mirroring the engine's
  (3952's `every_apt_update_lets_the_install_run_after_it_fails`):
  1. `crates/xtask/src/ci_rules.rs` gains
     `apt_updates_that_stop_the_install(file: &str, text: &str) -> Vec<String>`.
     It reads the text as `caches_saving_off_main` does (`uncomment`
     drops comments). On every line holding `apt-get update` (or
     `apt update`), the rest after the update's own flags (`-q`, `-qq`,
     `-y`, `-o …`) must start with `||`. So `apt-get update && apt-get
     install …` fails, and so does `apt-get update && apt-get install foo
     || echo failed`, whose `||` would swallow a failed install too. A
     line that ends at the update fails as well: `bash -e` stops there.
     A line holding Playwright's `--with-deps` or an `install-deps`
     without `--dry-run` fails too, as in the engine: Playwright runs its
     own `apt-get update && apt-get install` (the game has none today).
     Each problem is one line that names the file, the line number and
     the form to write.
  2. A test in `crates/xtask/src/main.rs`'s tests, beside
     `every_rust_cache_step_saves_only_on_main`:
     `every_apt_update_lets_the_install_run_after_it_fails`. It scans
     `workflow_files()` (the workflows and every
     `.github/actions/*/action.yml`), every `.github/*.sh`, every file
     under `scripts/` that ends in `.sh` or starts with `#!` (the git
     hooks are extensionless), and every `*.sh` and `*.yml` under
     `tools/`. It asserts no problems, and that it saw at least 18
     `apt-get update` lines, so that a scan that silently matches nothing
     fails.
  3. Unit tests in `ci_rules.rs`'s own `mod tests`: the tolerant form
     passes, with `sudo`, `$sudo`, none and `-q`. The `&&` form fails,
     and so do `&& install || echo failed`, a bare update line, and
     `npx playwright install --with-deps`. A commented-out
     `# apt-get update && …` passes.

**Out (do not do):**
- Deleting, disabling or editing any apt source, the Microsoft list
  included.
- Running the update against the distribution's sources only
  (`-o Dir::Etc::SourceParts=…`): which files those are differs across
  images and layouts. Tolerating the failure covers them all.
- Pinning `runs-on` to `ubuntu-24.04` to dodge the image. That only puts
  the problem off to the next image and the next source.
- More retries of the update, or longer waits. A source that refuses
  refuses every try.
- Moving the hand-written installs into a shared action or a
  `setup-linux.sh`. Worth doing, but it's a separate change with its own
  ticket if wanted. This one only makes each install tolerant.
- The engine's workflows. 3952 fixed them, and the game calls none of
  them for these installs today.
- 1425's work (`mutants.yml` becomes a call to the engine's workflow).
  **Either order works.** If this ticket lands first, 1425 removes
  `mutants.yml`'s five lines, and the guard scans the short caller it
  leaves. If 1425 lands first, `mutants.yml`'s installs are the engine's
  and 3952 already made them tolerant. Fix whichever of the 18 lines are
  still in the game's files, and lower the test's floor to match.

## Implementation steps

1. Write the guard first (`ci_rules.rs` and its unit tests, then the
   repository test in `main.rs`). Run
   `cargo test -p xtask every_apt_update_lets_the_install_run_after_it_fails`
   and see it fail with the 18 lines in *Context*. That failing run is
   the reproduction a bug ticket asks for.
2. Change the 18 lines in `ci.yml`, `mutants.yml`, `playtest.yml`,
   `private-land.yml`, `proptest-explore.yml`, `long-run.yml` and
   `release.yml` to the form in *Scope*. Keep each step's name, `if:`,
   package list and flags. The test now passes.
3. Prove the guard holds: add
   `sudo apt-get update && sudo apt-get install foo || echo failed` to
   one workflow, see the test fail with that file and line, and remove it.
   Then do the same with a bare `sudo apt-get update` line.
4. Check that the workflows still parse:
   `cargo xtask gates --fast`, plus
   `cargo clippy -p xtask --all-targets` and `cargo test -p xtask`, and
   on the PR every job that installs packages gets past its install
   step.
5. Completion notes: what changed, a `Guard:` line naming the tests, and
   `Nothing for the playtest: CI only`.

Expected size: about 40 workflow lines changed, about 80 production
lines in `ci_rules.rs`, about 90 lines of tests, and this file. Under
500 lines in all.

## Acceptance criteria

- [ ] Every one of the 18 `apt-get update` lines in *Context* is followed
      directly by `|| echo "::warning::…"` (`|| echo …` in `release.yml`),
      with its install on the next line. No `apt-get update` in
      `.github/`, `scripts/` or `tools/` is chained with `&&` or stands
      alone.
- [ ] `every_apt_update_lets_the_install_run_after_it_fails` failed on
      the workflows as they were, naming the 18 lines, and passes after
      the fix.
- [ ] The test fails on an added
      `sudo apt-get update && sudo apt-get install foo || echo failed`
      line and on an added bare `sudo apt-get update` line (checked by
      hand, then removed; the completion notes say so).
- [ ] `ci_rules.rs`'s unit tests cover the passing and failing forms
      listed in *Scope*.
- [ ] On this ticket's PR, every Linux job that installs packages gets
      past its install step. If `packages.microsoft.com` refuses then, the
      log shows the warning and the job goes on. If it doesn't, the notes
      say so, and the unit tests are what prove the path.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (It changes none.)
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/xtask/src/ci_rules.rs`): the tolerant forms pass; the
  `&&` form, the `&& install || echo` form, a bare update line and
  Playwright's `--with-deps` fail; a commented-out line passes.
- Integration (`crates/xtask/src/main.rs` tests): the scan of every
  workflow, action and shell script finds no problem and sees at least
  18 updates.
- Property / snapshot: none (text rules over a few files).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
