---
id: "1764"
title: "The rest of CI's downloads outlast a runner's network blip, and MSYS2 is never partly upgraded"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1764 — The rest of CI's downloads outlast a runner's network blip

## Context

Found by the engine pin move `702605f1` → `d71b3ed3` (issue #1087), reading
engine PRs #1051 (engine ticket 4232), #1060 (4233), #1068 (4235), #1077
(3591), #1084 (4242) and #1091 (4243).

Ticket 1543 made cargo's and rustup's downloads outlast a network blip of a
few minutes. The engine then did the same for every other download its CI
makes. The game's workflows make the same kinds of download on the same
GitHub runners and still give up early:

- **13 steps use `taiki-e/install-action`** (`ci.yml` 3, `mutants.yml` 5,
  `story-kit.yml` 2, `demo.yml`, `release.yml` and `security.yml` 1 each)
  for `cargo-nextest`, `cargo-llvm-cov`, `cargo-mutants`, `cargo-about` and
  `cargo-machete`. Engine 4233 read its v2.90.14: against a connection that
  fails at once it gives up after about 55 seconds. The game is on v2.90.16.
- **Six downloading `curl`s.** Four have no retry: the `binaryen` and
  `butler` actions, the Playdate SDK in `ci.yml`, and rustup's installer in
  `release.yml`. Two wait about 20 seconds in all (`--retry 4
  --retry-delay 5`): the `private-assets` action and `changes.yml`.
- **18 `apt-get install` lines** use apt's own 3 retries, about 7 seconds
  (engine 4235's reading of apt).
- **`security.yml`'s `deny` job uses `EmbarkStudios/cargo-deny-action`**,
  whose fetch of the advisory database is tried once, with no setting for
  more (engine 4232). `deny` runs on every pull request with code.
- **Three workflows run `pacman.exe -Sy --needed`** (`demo.yml`,
  `release.yml`, `story-kit.yml`): new package lists over a runner image
  that is weeks old. MSYS2 doesn't support such a partial upgrade: a new
  package can need libraries newer than the image's.

## Nick input

None.

## Scope

**In:**
- `scripts/install-tool.sh`, `scripts/sha256.sh` and `scripts/retry.sh`,
  after the engine's files of the same names at the pin (`cargo xtask
  engine`, then `shuyi-engine/scripts/`). They are the game's own copies,
  as `scripts/install-rust.sh` is.
- All 13 `taiki-e/install-action` steps replaced.
- The retry forms on every `curl`, `apt-get` and `pacman` above.
- A composite action `.github/actions/cargo-deny`, after the engine's of the
  same name at the pin, in place of `EmbarkStudios/cargo-deny-action`.
- A guard in `crates/xtask/src/ci_rules.rs`.

**Out (do not do):**
- The other third-party actions' own downloads (`crate-ci/typos`,
  `actions/*`), and `git` and `gh` calls.
- `scripts/upload-debug-file.sh`: its `curl`s are API calls and uploads.
- The `pacman -S` lines written for a person (`crates/tools/src/playdate.rs`,
  `crates/playdate/README.md`, `AGENTS.md`).
- Changing which tools or packages CI installs, its caches or its jobs.

**Other open tickets on these files, either order:**
- **1755** downloads the Playdate SDK to a file and checks its SHA-256. If
  it is done, only add the retry to its `curl`. If not, download to a file
  here and leave the checksum to 1755.
- **1425** replaces `mutants.yml` with a call to the engine's workflow. If
  it is done, that file has nothing left to change.
- **1603, 1609, 1611 and 1612** change other steps of the same workflows.
  Whichever lands second merges `main`.

## Implementation steps

Expected size (ADR-0092): about **410 lines**: the scripts 170, the
cargo-deny action 60, the other workflows and actions 60, the guard 120;
and about 130 lines of tests.

1. **`scripts/install-tool.sh <tool>@<version>...`** with `sha256.sh`. Give
   it only the rows the game needs, each a release archive and its SHA-256:
   - `cargo-nextest` on Linux, Windows and macOS (the `test` and
     `deps-cache` matrices);
   - `cargo-llvm-cov`, `cargo-mutants` and `cargo-machete` on Linux;
   - `cargo-about` on Linux, Windows and macOS (`demo.yml`'s and
     `story-kit.yml`'s matrices). The engine has no row for it: take the
     archives and digests from its GitHub release, and check that each
     archive holds the program.

   Use the versions the last green run on `main` installed (its log says),
   so this ticket moves no tool. Keep `sha256.sh`'s way of comparing: a
   macOS runner's `sha256sum` refuses GNU's long options (engine 4243).
2. **The 13 steps** become `- run: bash scripts/install-tool.sh …`, each
   after the job's checkout, with the step's `if:` kept.
3. **`curl`:** all six get `--retry 40 --retry-delay 10
   --retry-all-errors` (400 seconds) and write to a file, never into a
   pipe: a retry in the middle of a pipe repeats what was already read.
   So the Playdate SDK is unpacked, and rustup's installer run, from a
   file.
4. **`apt-get`:** `-o Acquire::Retries=20` on each `update` and `install`
   (481 seconds in apt 2.3.7 or later). Every `update` keeps its `||`
   (ticket 1500). Two special cases:
   - `release.yml`'s Linux job runs in SteamRT's sniper, whose apt 2.2
     retries without waiting: run its install under `bash
     scripts/retry.sh`;
   - `ci.yml`'s ARM compiler `fetch` keeps its `timeout 180` and its
     second try (ticket 0150), and only its `Retries=3` changes.
5. **`pacman`:** the three lines become the engine's export workflow's:
   `-Syu --noconfirm`, its failure only echoed (an update of MSYS2's core
   stops that run), then `-Syu --noconfirm`, then `-Syu --needed
   --noconfirm mingw-w64-x86_64-gcc mingw-w64-x86_64-lld`.
6. **`cargo deny`:** the new action installs one pinned release (checked by
   its SHA-256, with the `curl` form), then runs `cargo-deny fetch db` and
   `fetch index`, each tried again for seven minutes. The `deny` job runs
   `bash scripts/install-rust.sh`, the action, then `cargo deny --offline
   --all-features check`: `--all-features` is what the replaced action
   passes by default (check its `action.yml` at the pinned commit), and
   leaving it out would check fewer crates than today. Use the cargo-deny
   version the last green run used. The local gate's `cargo deny check`
   stays as it is.
7. **`timeout-minutes`:** a job or step whose limit is shorter than one of
   these waits needs no change, but say in the notes which they are.
8. **The guard,** beside `bare_rustup_downloads` in `ci_rules.rs`, with its
   test in `main.rs` walking `.github/` and `scripts/` as
   `every_apt_update_in_ci_lets_the_install_run` does. Join lines
   continued with a backslash first. It fails:
   - a `curl` that downloads (it has `-o` or `-O`, or a pipe follows it)
     without the three flags, and any `wget`;
   - an `apt-get install` without `Acquire::Retries=20`, unless it runs
     under `scripts/retry.sh`;
   - a `pacman` sync whose flags lack `y` or `u`;
   - a `uses: taiki-e/install-action` or `uses:
     EmbarkStudios/cargo-deny-action`.

   It also counts what it found, so that it can't pass by reading nothing.
   `ci_rules.rs`'s fixture that names `taiki-e/install-action` in a
   workflow with no Rust gets another action.

## Acceptance criteria

- [ ] `grep -rnE "taiki-e/install-action|cargo-deny-action" .github` finds
      nothing, and the `deny` job passes on the PR with `--offline` and
      `--all-features`.
- [ ] `grep -rnE "pacman(\.exe)? -Sy " .github` finds nothing.
- [ ] Every downloading `curl` and every `apt-get install` in `.github/`
      waits at least six minutes over its tries, or runs under
      `scripts/retry.sh`, except the ARM compiler's (its `timeout 180`).
- [ ] The guard's test passes on the repository and fails on a fixture of
      each kind in step 8.
- [ ] A wrong SHA-256 in a row of `install-tool.sh` stops it before
      anything is unpacked (tried once locally, said in the notes).
- [ ] On the PR, `test` passes on Linux, Windows and macOS, and `export`,
      `playdate`, `machete` and the mutation jobs pass.
- [ ] On the branch, `demo.yml` run by hand with `publish` off passes on
      the web and Windows, and `release.yml`'s dry run passes on every
      target (macOS only once 0936 is done: until then its package check
      fails for another reason, so read its download steps).
      `story-kit.yml` has no dry run, since a run by hand publishes: don't
      run it, and say in the notes that its next nightly run is the first.
- [ ] The tools' versions are the ones CI used before.
- [ ] The ticket changes no game system, so no GDD part changes.
- [ ] All gates in the `run-gates` skill pass, and zizmor
      (`--min-severity medium`) finds nothing new.

## Tests required

- Unit (`ci_rules.rs`): a passing and a failing text for each rule of step
  8, one with a `curl` continued over two lines, and an uploading `curl`
  that passes.
- Integration: the PR's CI and the runs by hand above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
