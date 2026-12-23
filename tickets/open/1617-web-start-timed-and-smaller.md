---
id: "1617"
title: The web start is timed again, its wasm tried smaller, and growth warned about
type: infra
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1617 — The web start is timed again, its wasm tried smaller, and growth warned about

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

A web player waits for the whole `.wasm` and the whole pack before the
title. Sizes in CI's `export` job (release package, no bought art):

| Date | `.wasm` (bytes) | Pack (bytes) | Both at 25 Mbit/s |
| --- | ---: | ---: | ---: |
| 2026-11-19 (ticket 1298) | 8,654,600 | 1,194,730 | 3.2 s |
| 2026-11-30 | 9,351,605 | 4,328,548 | 4.4 s |
| 2026-12-21 | 11,292,164 | 4,367,935 | 5.0 s |

The engine's web profile sets 5 s for the start (`startup_ms` in its
`targets/web.ron`), but nothing measures it. The only gate is the 25 MB
package budget. The pack's jump was the sound beds (1335); what grew the
wasm is not known. `docs/targets.md`, *The web's start*, still gives
November's times, and says itself that they stop at a content error,
because CI's package has no game content.

`[profile.release]` in `Cargo.toml` has `lto = "thin"` and no `opt-level`
(so 3, for speed), for the desktops and the web alike. No size setting has
been tried. The gain is unknown until CI builds it.

Also, `playtest-itch.yml` (the build Nick plays on the web) runs
`cargo shuyi web --release` without installing `wasm-opt`. That command,
unlike `export`, goes on without it, so his build's `.wasm` isn't shrunk.

## Nick input

None.

## Scope

**In:**
- **The size trial, in CI only**, on a draft PR: four builds by
  environment variables, never by editing `Cargo.toml`: as today;
  `CARGO_PROFILE_RELEASE_LTO=fat`; `CARGO_PROFILE_RELEASE_OPT_LEVEL=s`;
  both. Keep the smallest that passes **all three**:
  - the `.wasm` after `wasm-opt` is at least 10% smaller than today's;
  - the 99th percentile frame in a browser is under 16.7 ms;
  - the `export` job takes under 3 more minutes.

  If none passes, keep today's settings and write the numbers down.
- **A size line on every PR:** the `bench` job's summary shows the
  `.wasm`'s and the pack's bytes, `main`'s, the change in percent, and the
  seconds both take at 25 Mbit/s against 5 s. Over 3% growth of either is
  a `::warning::` naming the file, never a failure.
- **The start timed again** with the game's content, to the title taking
  a key, with raw files and with the `.wasm` gzipped as itch.io's
  documentation says it serves it.
- **What grew the wasm**, looked at once, and tickets for what stands out.
- `playtest-itch.yml` gets the Binaryen step the other web builds have.

**Out (do not do):**
- Moving the long loops out of the pack (1616). **Either order:** if 1616
  is done, say so beside the numbers; if not, 1616 times the start again.
- The download bar (1618), a first frame while the sounds load (1614).
- Running `wasm-opt` on Nick's machine: it stalls there. CI only.
- Any change to the desktops' or the Playdate's build settings, to the
  25 MB budget, or a promised saving.
- A size setting for some crates only: it would go in `Cargo.toml` and
  reach the desktops. If the numbers ask for it, file a ticket.
- Fixing what grew the wasm: file tickets (`write-ticket`).

## Implementation steps

1. **Trial.** On the draft PR, add a temporary job with a four-way matrix
   that copies the `export` job and also prints the `.wasm`'s raw and
   `gzip -9` sizes and the build's minutes.
2. **Frames.** In a temporary job that checks out the private content (as
   the `wasm` job does), build today's settings and the best one with
   `--debug-tools`, and play the biggest battle's enemy turn in headless
   Chromium. The engine's `tools/web-check/check.py` shows how to serve a
   build and drive it. Time each call of `wasm_exports.frame()` with
   `performance.now()` and print the median and the 99th percentile of
   both builds. **Upload no artifact and no screenshot from this job:**
   the repository is public and the build holds private content
   (ADR-0117). A shared runner is noisy, so run each build three times; if
   today's build is itself over 16.7 ms there, the rule becomes "no more
   than 10% slower than today's", and say so.
3. **Keep the winner.** Set its variables in the step that builds the
   release web package in `ci.yml` (`export`), `demo.yml`, `release.yml`,
   `story-kit.yml` and `playtest-itch.yml`. The middle three also build
   desktops: there, `export` them inside the step's script, under
   `if [ "$TARGET" = web ]`. Don't use an `env:` expression that is empty
   for the other targets: Cargo reads an empty `CARGO_PROFILE_RELEASE_*`
   as a bad value and stops. Add one test beside the workflow rules in
   `crates/xtask/src/ci_rules.rs` that reads the five files and fails when
   their values differ.
4. **The size line.** A small script beside `scripts/bench-known-over.sh`
   reads `dist/export/web/export-report.json`, which the `bench` job
   already downloads: the `.wasm` is in its `sizes`, the pack is its
   `pack`. If 0185 is done, `bench` no longer downloads the package: put
   the line in the `export` job's summary. `main`'s run saves its two numbers with `actions/cache`, under
   a key ending in the commit (a cache is never overwritten); a PR
   restores the newest by the key's prefix and never saves. With none to
   compare, it prints the sizes and says so.
5. **Time the start** as 1298 did (its Completion notes): one shared
   25 Mbit/s link, two runs, raw and gzipped, from opening the page to the
   title's first answered key. Do it in the job of step 2, so that the
   content stays in CI. Rewrite *The web's start* in `docs/targets.md`.
6. **The growth.** Build the wasm with names kept (`cargo build -p
   trpg-app --release --target wasm32-unknown-unknown` with `CARGO_PROFILE_RELEASE_STRIP=none`,
   no `wasm-opt`) at the commit of 2026-11-19 and today, and compare them
   by crate with a size tool such as `twiggy`. Put the ten largest
   differences in the Completion notes.
7. Remove the temporary jobs before the PR is ready.

Expected size: about 80 lines of script and workflow, 60 of tests.

## Acceptance criteria

- [ ] The Completion notes and `docs/targets.md` have a table of the four
      builds: raw size, gzipped size, build minutes; and the frame times of
      today's and the best.
- [ ] The kept setting passed all three rules, or none was kept and the
      table shows why.
- [ ] A PR's bench summary shows the size line; a run with a 4% bigger
      pack prints the warning and stays green (shown by the script's test).
- [ ] *The web's start* in `docs/targets.md` gives times up to the title
      answering a key, with the game's content, raw and gzipped.
- [ ] `playtest-itch.yml` runs `wasm-opt` (its log says so).
- [ ] The desktop packages are built with the settings they have today.
- [ ] No game system changes, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the size script on made-up reports: no earlier numbers, 2% and 4%
  growth, a smaller file; the test that the five workflows agree.
- Integration: CI's `export` and `bench` jobs on the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
