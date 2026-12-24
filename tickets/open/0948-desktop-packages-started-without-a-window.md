---
id: "0948"
title: "Every desktop package is started once, with no window, before it leaves its job"
type: infra
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0948 — Every desktop package is started once, with no window, before it leaves its job

## Context

Found by the engine pin move of 2026-12-24 (`702605f1` → `d71b3ed3`, issue
#1087), reading engine PR #1131 (engine 4808, engine ADR-0259).

No workflow starts a desktop package it built.
`scripts/check-release-package.sh` reads the package's files, sections and
imports; the headless gates run the game from `trpg-tools`, which is another
program and doesn't read the pack beside the exported one (ADR-0120). So a
package whose program can't load its own `trpg-app.pack` passes every check
and shows its error to the first player who opens it. No such package is
known today.

Three workflows build desktop packages:

| Workflow | Targets | The package |
| --- | --- | --- |
| `release.yml`, job `package` | windows, linux, macos | `dist/export/<target>/` |
| `demo.yml`, job `export`, by hand | windows | `dist/export/demo/windows/` |
| `story-kit.yml`, job `preview` | windows, and macos when asked | `dist/export/story-preview/<target>/` |

Since the pin named above, every desktop build of the engine starts without a
window when `SHUYI_START_CHECK=<report file>` is set. `cargo shuyi
try-package <archive or folder>` does it on a package, on the package's own
system: it unpacks an archive, starts what a player starts, plays 60 frames
after the load with the storage in memory, prints a report and ends the
program after a minute. It exits 0 when the game loaded and logged no error,
1 when it failed, 2 when the run couldn't be made, 3 on another system, and
101 on a panic. It needs no display and never looks for the player's folder.
The engine's `docs/targets/desktop.md`, *A start without a window*, has the
report's form.

The game reads all its content in its first load, so reaching the title is
enough to prove the pack.

**The logs are public.** The report's `why:` and `log:` lines, and the
program's own log on standard error, can quote a file of the private content
(ADR-0117), so CI prints neither.

## Nick input

None. Nothing the player sees changes.

## Scope

**In:**
- `scripts/start-package.sh <export folder> [version]`, which runs
  `cargo shuyi try-package` and prints only the safe lines of its report.
- One step that calls it in each of the three jobs above, desktop targets
  only, before anything is uploaded or pushed.
- A test in `crates/xtask/src/ci_rules.rs` that keeps the step there.
- `docs/releasing.md`: the step in the release's list, and the line to run by
  hand under *One package by hand*.

**Out (do not do):**
- The web package: 0141 opens it in a browser.
- The window, the graphics, the sound device and controllers: this start
  opens none of them, and its report says so.
- A script of a player's input, or a folder of saves (`--script`, `--saves`).
- A new package job, or a desktop export on pull requests.
- The macOS package's `x86_64` check, which is 0936's.

**Either order with 0936:** until it is done, `release.yml`'s macOS job fails
in *Check the package*, before this ticket's step. Add the step for macOS all
the same. If 0936 is still open, add a line to it: its dry run also shows this
step passing on macOS.

**Either order with 0175**, which gives `release.yml` and `story-kit.yml` a
dry run on a pull request: these steps run in it unchanged.

**Either order with 0901**, which pushes the packages to itch.io from the
`package` job: its push goes after this step.

## Implementation steps

1. On Windows, export with the content and the art (`docs/releasing.md`, *One
   package by hand*) and run `cargo shuyi try-package
   dist/export/windows/<package>.zip`. Do the same for `--edition demo` and
   `--edition story-preview`. An error logged at the start fails the check: if
   one shows, fix its cause here when it is small, else file a bug and say so.
2. Write `scripts/start-package.sh` (about 35 lines, `set -euo pipefail`):
   - Read `package` from `<export folder>/export-report.json` as
     `check-release-package.sh` reads its fields. On macOS it names a folder,
     which `try-package` takes too.
   - Run `cargo shuyi try-package` on it with `DISPLAY` and `WAYLAND_DISPLAY`
     unset, its report to a temporary file and its standard error to
     `/dev/null`. Keep the exit code.
   - Print only the report's `result`, `game`, `version`, `target`, `pack`,
     `frames`, `screen`, `warnings` and `errors` lines. On a failure, print
     the exit code and the command that shows the whole report on a local
     machine, then exit with that code.
   - Fail too unless `pack:` names a file and a stamp and `screen:` isn't
     `none`, and, when a version is given, unless `version:` is that one.
     (`story-preview` gives the engine no version, so its report says
     `unknown`: pass none for it.)
3. `release.yml`: a step after *Check the package*, `if: matrix.target !=
   'web'`, with check-version's version. `demo.yml`: after *Check the
   reports*, for `windows`. `story-kit.yml`: after *The program holds no
   script line*, for every target but `web`.
4. In `ci_rules.rs`, a function that takes a workflow's name and text and
   gives a problem for each job that runs `cargo shuyi export "$TARGET"`
   without `scripts/start-package.sh` after it; tests on the three real files
   and on a copy with the step removed. (`ci.yml`'s `export` job exports `web`
   by name, so it isn't caught.)
5. `docs/releasing.md`.

Expected size: about 35 lines of shell, 20 of workflow, 30 of Rust with 30 of
tests, and 10 of docs.

## Acceptance criteria

- [ ] A dry run of `release.yml` on this branch starts the Windows and the
      Linux package, and each step's log shows `result: passed`, the version
      and a screen (link in the PR). The macOS package too if 0936 is done;
      else 0936 has the line that asks for it.
- [ ] On Windows, `scripts/start-package.sh` passes on the game's, the demo's
      and the story preview's packages (output in the Completion notes).
      `story-kit.yml` isn't run by hand for this: such a run publishes.
- [ ] With `trpg-app.pack` deleted from a copy of the package, with one byte
      changed in the pack, and with a wrong version given, the script exits
      other than 0 (output in the Completion notes).
- [ ] The script prints no `why:` or `log:` line and nothing of the program's
      own log.
- [ ] The `ci_rules.rs` test fails when the step is taken out of any of the
      three workflows.
- [ ] `docs/releasing.md` names the step and the line to run by hand.
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the workflow rule, on the real files and on a copy without the step.
- Integration: the release dry run, and the three broken packages above by
  hand.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
