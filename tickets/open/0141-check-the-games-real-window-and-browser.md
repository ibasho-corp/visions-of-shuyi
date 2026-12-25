---
id: "0141"
title: CI opens the exported web game in a real browser and fails when it doesn't boot
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0141 — CI opens the exported web game in a real browser and fails when it doesn't boot

## Context

CI builds the web game and never opens it. The `export` job
(`.github/workflows/ci.yml`) makes the release web package on every code
PR and uploads it as the artifact `export-web`; only the `bench` job
downloads it, to measure its size. Raster and scene tests can't show that
the page's loader boots. No broken build is known today.

This is wanted soon because Nick plays Act 1 on the web build (1064): a
page that doesn't start should be caught on the PR that breaks it.

The engine already has the checker, at the game's pin:
`tools/web-check/check.py` (engine 2018 and 2019, both done; its header
documents each mode). `boot <dir>` serves the folder, opens it in headless
Chromium and fails on a console error, a page error, a failed request, a
canvas of one color, or a right click or side button the browser acts on.
Don't copy or fork it. The engine's own `web-render` CI job is the pattern.

The `export` job checks out neither the private content nor the bought
art (`--without private-assets`), so its package and pictures of it may
be public artifacts (ADR-0117, ADR-0146).

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): split. This
ticket is the boot check, on the package CI already exports; the capture
builds and their comparisons are a second ticket, which step 6 files.

## Nick input

None. No new account, secret or check after merge.

## Scope

**In:**
- A CI job `web-boot` that needs `export`, downloads `export-web` and runs
  the pinned engine's checker on it, in `boot` mode at 1280x720.
- The checker taken from exactly the engine commit the game builds on.
- A proof that the job fails on a broken loader.
- Its failure picture and console log as an artifact, and a timeout.
- The second ticket (step 6).

**Out (do not do):**
- Building a web version again: the artifact is the build.
- The `capture` feature, capture plans, and native or web picture
  comparisons (the second ticket).
- A new browser checker, or an entry in the checker's allowed errors to
  hide a miss.
- The private content or art in this job, and any picture from a build
  that holds them.
- Replay hashes (0142); the ship bar (`cargo shuyi verify --complete`).

## Implementation steps

1. Read the `export` job and confirm what `export-web` contains: no
   `private-assets` action step, no bought art. If that has changed,
   upload no picture and no log from this job, and say so in the PR.
2. Add `web-boot` to `ci.yml`: `needs: [changes, export]`, the same
   `code == 'true'` condition, `timeout-minutes`, `ubuntu-latest`.
   Download `export-web` as `bench` does.
3. Check out `ibasho-corp/shuyi-engine` at the pin (the tag of the release
   the root `Cargo.toml` names, `v<version>`, or a patch's commit, which
   `shuyi-engine.rev` holds; amended 2026-12-25 by 1766, ADR-0148), below a job-temporary path, with
   `persist-credentials: false`, and verify its HEAD equals the pin. Don't
   run `cargo xtask engine`, and never read tools from the engine's
   `main`. Install the checker's hash-pinned `requirements.txt` and its
   browser with `install-browser.sh`, as the engine's job does.
4. Run `check.py fixtures`, then `check.py boot <package folder>
   --size 1280x720 --out <folder>`. The size matters: the default is an
   engine example's. Upload the `--out` folder when the job fails.
5. Prove the failure: in a disposable copy of the package, break the
   loader (rename the `.wasm`), run `boot`, and require a nonzero exit.
   Keep it as a step of the job if it is quick; otherwise record the
   command and output in the PR.
6. Add the job to `ci-result`'s `needs` and the local command to
   `run-gates` in one or two lines (0189's budget). Then file the second
   ticket with `write-ticket`, `blocked_by: ["0141"]`: an opt-in `capture`
   feature of `trpg-app` forwarding `shuyi-app/capture`, and its flag in
   `shuyi.ron`'s web `features`; three short plans
   (`shuyi_platform::capture::Plan`) for the title, a battle and the test
   world map; Linux captures under Xvfb and web captures in Chromium,
   each compared with the same frame's raster within the engine's
   tolerance (engine ADR-0052). It builds on public placeholder files
   only, because its failure pictures are public artifacts.

If `boot` fails on today's package, that is a real finding: fix it here
when it is small, else file a bug that blocks 1064 and say so.

Expected size: about 60–100 workflow lines and a few lines of docs.

## Acceptance criteria

- [ ] On a code PR, `web-boot` opens the `export` job's own package in
      Chromium at 1280x720, and `ci-result` needs it.
- [ ] A deliberately broken loader fails the check (output in the PR).
- [ ] The checker comes from exactly the pin; the job fails if
      that commit can't be checked out. No copy of the checker is here.
- [ ] A failing run uploads the picture and the console log, from a
      package without the private content and art.
- [ ] The second ticket exists and is named in the Completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the real browser run in CI.
- Negative: the broken loader, and the checker's own `fixtures` mode.
- Gate wiring: skipped on a docs-only PR without failing `ci-result`.

## Completion notes

*(Filled in by the session that completes the ticket: commands, the
negative check, the job's time, deviations and follow-ups.)*
