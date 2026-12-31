---
id: "0775"
title: "The trial's demo and web preview are pushed together, by hand only"
type: infra
milestone: M6 Story & dialogue
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0775 — The trial's demo and web preview are pushed together, by hand only

## Context

The writer trial (0766) sends each applicant two password-protected itch.io pages:

- **The Chapter 1 web demo** (0914, 0915).
- **The web script preview**, where they drop their `.dlg` files (0767, the `story-trial` edition of 0771, ADR-0126).

Since 0778 both pages are pushed only by hand, but by **two workflows**:

- **The preview** by `.github/workflows/story-kit.yml` (**Actions → Story kit → Run workflow**). Its nightly run builds and checks the web preview and skips the push.
- **The demo** by `.github/workflows/demo.yml` (**Actions → Demo → Run workflow**, `publish` ticked).

So the two pages come from different commits whenever Nick runs only one, or `main` moves between the two runs. They can then disagree, for example on text-box behavior, and `docs/releasing.md` has to tell him to run both on the same day.

The fix: a trial's pages change only when Nick runs one workflow by hand, and both pages come from the same commit.

It doesn't block the writer trial (0766): until this is done, the two runs on the same day are good enough.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)): written again for the by-hand push 0778 shipped, its guard moves to demo.yml, and 0929's voice check is kept to the demo.

Related:
- `docs/releasing.md`: *The demo's itch.io pages* and *The script preview's itch.io page*, whose "Push it" bullet names Story kit; the table near the top has a row for each.
- ADR-0117 §4: nothing with the content or the bought art is uploaded as a GitHub artifact, hence one job from the build to itch.io.
- 0175 (open): a PR dry run of story-kit.yml. Either order (see **Out**).

## Nick input

None. When the trial pages are republished is a release-process choice. It changes neither what the game looks like nor how it plays. Verified by the xtask tests below and one by-hand Demo run on the PR's branch with publishing off. Nick's only step afterwards is the same button he already uses for the demo (**Actions → Demo → Run workflow**). The README and `docs/releasing.md` say so.

## Scope

**In:**
- **demo.yml's by-hand run publishes the web preview too.** Besides the demo's web and Windows packages, it builds the `story-trial` web edition, checks it, and pushes it to `ITCH_PREVIEW_PROJECT:web` from the same job layout and the same commit. All three uploads carry the same `+<sha7>` in their user version.
- **Story kit no longer pushes to itch.io.** Its `story-preview (web)` leg stays: it still builds the `story-trial` web edition nightly and checks that it holds no script line, so a break is caught before a packet day. It publishes nothing and says so in a notice. The Windows (and macOS) kit zips and story-check still go to the mirror's release `kit` as today.
- **The script-line check becomes one script.** It moves from story-kit.yml's "The program holds no script line" step into `.github/no-script-lines.sh`, used by both workflows.
- xtask tests (below).
- Docs:
  - `docs/releasing.md`'s two itch.io sections.
  - Both workflows' header comments.
  - The writer trial's README line on pushing the preview (`docs/writer-trial/README.md`, if 0766 has merged it; see step 6).

**Out (do not do):**
- **Keeping dropped `.dlg` files across a reload of the web preview.** They live only in the page's memory today. Whether they should persist is a separate question, not this ticket.
- **Freezing or pinning a trial to a commit by any other means** (a repository variable, a release branch). One by-hand run is the only publisher, which is enough.
- **The PR leg of demo.yml.** It stays the demo's web export without the art. It does not export `story-trial`.
- **0172's `assets-private.rev` in demo.yml's PR paths.** That is 0172's job. Either order: neither edits the other's lines.
- **A pull_request dry run of story-kit.yml** (0175). Either order:
  - If 0175 is done, delete the itch steps it skips on `pull_request` along with the rest (its PR-only `if`s on them go too).
  - If not, 0175 has fewer steps to skip. Add a line to 0175 saying the itch steps are gone.
- **Changing what the voice check of a package with the bought art checks** (0929, done; it is in demo.yml's *Check the reports* step). It only gets its condition: `matrix.edition == 'demo'`, because the `story-trial` preview ships no voices. **1771** deletes that check (the AI voices are cut, 1770), either order: once it is gone, there is no condition to add here, and the demo ships no voices either.
- **The full game's itch.io pages** (0901), and the playtest page (`playtest-itch.yml`).
- **Building the packet** (0766).

## Implementation steps

1. **Size first (rule 9).** About 450 changed lines:
   - demo.yml: +45
   - story-kit.yml: -40
   - the script: 40
   - xtask tests: 90
   - docs: 30
   - this ticket: 250

2. **`.github/no-script-lines.sh EXPORT_DIR DIALOGUE_DIR`.** Move the body of story-kit.yml's "The program holds no script line" step here unchanged in behavior:
   - Read `folder` from `EXPORT_DIR/export-report.json`.
   - Find `story-preview.exe`, `story-preview.wasm` or `*/MacOS/story-preview`, and `trpg-story-preview.pack`.
   - Take the first long speech line of `ch01`, `ch04` and `ch08` from `DIALOGUE_DIR/<name>.dlg` with the same `sed` pattern and `awk 'NR == 1'` (keep the ticket-0769 comment about `head -1`).
   - Exit 1 with the same `::error::` messages if a line is found, or if the program or a line to look for is missing.
   - `set -euo pipefail`, executable bit set.
   - story-kit.yml's step becomes `.github/no-script-lines.sh "dist/export/$EDITION/$TARGET" assets-private/content/dialogue`.

3. **story-kit.yml.**
   - Delete the steps "Can the web preview publish?", the one with `id: butler`, and "Push the web preview to itch.io", with the comment above them.
   - Add one step on the web leg that prints `::notice::The web preview was built and checked, not published: the Demo workflow's run by hand publishes it with the demo (ticket 0775).`
   - Update the header comment and the comment above the `preview` job, which both say the web preview goes to itch.io from here.

4. **demo.yml.** Turn the `export` matrix into `include` entries:
   - `{target: web, edition: demo, os: ubuntu-latest, project: ITCH_DEMO_PROJECT}`
   - `{target: windows, edition: demo, os: windows-latest, project: ITCH_DEMO_DESKTOP_PROJECT}`
   - `{target: web, edition: story-trial, os: ubuntu-latest, project: ITCH_PREVIEW_PROJECT}`

   A `pull_request` run keeps only the first entry, for example with two `fromJSON` lists chosen by event, as the matrix's `target` does today. Then:
   - **Job name:** `export (${{ matrix.edition }}, ${{ matrix.target }})`.
   - **private-assets inputs:** `voice: ${{ matrix.edition != 'story-trial' }}`. The preview ships no voice clips (0769; story-kit.yml's `preview` job passes `voice: "false"`). `art` and `content` stay as they are.
   - **cargo-about manifest:** `crates/story-preview/Cargo.toml` for `story-trial`, `crates/app/Cargo.toml` for `demo` (as story-kit.yml's `preview` job does).
   - **Export:** `cargo shuyi export "$TARGET" --release --edition "$EDITION" $WITHOUT_ART`.
   - **"Check the reports":** reads `dist/export/$EDITION/$TARGET` and greps `"edition": *"$EDITION"`. Keep the `content_root` grep for `demo` only, unless the `story-trial` exposure report names its own root. Check it, don't guess. The `voice/` check of the same step runs for `demo` only.
   - **Script-line check:** for `story-trial`, run `.github/no-script-lines.sh` before any push.
   - **"Can it publish?" and "Push to itch.io":** use `vars[matrix.project]`.
   - **By hand, per step:** the `butler` and "Push to itch.io" steps get `if: steps.itch.outputs.ready == 'true' && github.event_name == 'workflow_dispatch'`, written in that order. Today they rely on "Can it publish?" being by hand, which 0778's guard (step 5) doesn't read.
   - **Upload checks:** the `story-trial` web upload checks `index.html`, as the demo's web one does.
   - **Upload version:** for `story-trial`, the `trpg-story-preview` package version and `--userversion "$version-preview+${SHA:0:7}"`, as story-kit did. The demo's legs keep `trpg-app` and `-demo+`.
   - **Comments:** update the header comment to say the by-hand run is the only thing that publishes the trial's two pages, and why (one commit, nothing changes mid-trial on its own).

5. **Tests** in `crates/xtask/src/main.rs`'s tests, beside `no_job_with_private_files_caches_or_uploads_a_build`, reading the workflows as text as `workflow_guard` does:
   - **Move 0778's guard, don't write a second one.** `PUSH_BY_HAND_ONLY` in `crates/xtask/src/workflow_guard.rs` becomes `&["demo.yml"]`, with its comment. The test that reads it, `story_kit_pushes_to_itch_only_by_hand`, takes the condition out of the real file and expects at least 2 problems, so it would fail on a story-kit.yml with no push steps: rename it `the_trials_pages_are_pushed_only_by_hand`. If 1400 is open, change the old name in its text; if it is done, the guard is in `ci_rules.rs`.
   - One new test, `only_the_demo_workflow_names_the_trials_itch_projects`: across `.github/workflows/*.yml`, every file that names `ITCH_DEMO_PROJECT`, `ITCH_DEMO_DESKTOP_PROJECT` or `ITCH_PREVIEW_PROJECT` is `demo.yml`. The failure names the file.
   - `no_script_lines_passes_a_clean_program` and `no_script_lines_fails_on_a_script_line` (`#[cfg(unix)]`, like `levers_output`): write a temp folder holding `export-report.json` with a `folder`, `<folder>/story-preview.wasm` and a fixture `dialogue/` with `ch01.dlg`, `ch04.dlg` and `ch08.dlg`, each with one long speech line. Run `bash .github/no-script-lines.sh <export> <dialogue>`. Exit 0 when the Wasm holds none of the lines; exit non-zero, with `::error::` naming the `.dlg`, when it holds one.

6. **Docs.**
   - `docs/releasing.md`: replace 0778's wording. In the table, the preview's row says `demo.yml`, by hand. *The script preview's itch.io page*, "Push it": **Actions → Demo → Run workflow** pushes it with the demo, and Story kit only builds and checks it; the advice to run both on the same day goes. *The demo's itch.io pages*, "Push them", names the third upload. Add one sentence: during a trial nothing republishes either page on its own; a by-hand run changes both for every applicant at once.
   - If 0766 has merged `docs/writer-trial/README.md`, change its line on pushing the preview ("Actions → Story kit → Run workflow pushes it") to the Demo run. If not, add that line to 0766's ticket.

7. **Run it.** On the PR's branch: `gh workflow run demo.yml --ref <branch> -f publish=false`. All three export jobs must be green, and the `story-trial` job's log must show "None of 3 script lines". Run `zizmor` (`security.yml`) on the two changed workflows. After merge, Nick runs the publishing Demo run (**Actions → Demo → Run workflow**, `publish` ticked), the same button he already uses, so the trial's first publish follows this ticket.

## Acceptance criteria

- [ ] `story-kit.yml` contains no `butler` and no `ITCH_PREVIEW_PROJECT` (`grep -c` prints 0 for each).
- [ ] `cargo test -p xtask the_trials_pages_are_pushed_only_by_hand` and `only_the_demo_workflow_names_the_trials_itch_projects` pass. The second fails when the deleted push step is put back into story-kit.yml (tried, said in the Completion notes), and `story_kit_pushes_to_itch_only_by_hand` is gone.
- [ ] `no_script_lines_passes_a_clean_program` and `no_script_lines_fails_on_a_script_line` pass in CI's Linux test job.
- [ ] A by-hand Demo run on the PR's branch with publishing unticked shows `export (demo, web)`, `export (demo, windows)` and `export (story-trial, web)` green. The last one's log has the script-line check's "None of 3 script lines" line, and no push step ran. The run is linked in the Completion notes.
- [ ] The PR's own `pull_request` Demo run shows only `export (demo, web)`.
- [ ] `docs/releasing.md`'s preview section names the Demo workflow's run by hand as the way the web preview is published.
- [ ] `zizmor` passes on `demo.yml` and `story-kit.yml`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- **Unit (xtask):**
  - 0778's guard on demo.yml, and the test that only demo.yml names the trial's itch.io projects.
  - The two script tests of `.github/no-script-lines.sh` on fixtures.
- **Integration:** the by-hand Demo run on the branch with `publish=false` (CI evidence, linked).
- **Property / snapshot:** none (no rules, no look).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, follow-up tickets created, notes for Nick.)*
