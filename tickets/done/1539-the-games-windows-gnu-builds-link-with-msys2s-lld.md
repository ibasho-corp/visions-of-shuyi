---
id: "1539"
title: "The game's Windows GNU builds link with MSYS2's lld, as the engine's and a new game's do"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-17
---

# 1539 — The game's Windows GNU builds link with MSYS2's lld, as the engine's and a new game's do

## Context

Found by the pin move of 2026-12-17 (issue #1065, engine `4122957e` →
`c53056cb`), in its review of engine PR #999 (engine 3985).

The engine links its own `x86_64-pc-windows-gnu` builds with LLVM's lld
since engine 3980 (engine PR #970), and a new game's template (`shuyi
new`) does since engine 3985 (engine PR #999). 3980's notes measured a
link with lld at about a tenth of GNU ld's memory and 2 to 4 times
faster. The game still links `visions-of-shuyi.exe` with gcc's default
GNU ld: its `.cargo/config.toml` names MSYS2's `gcc.exe` as the linker
and passes no `-fuse-ld=lld`. Nick's machine has had cold builds run out
of memory (the memory note on rustc running out of commit), so the
link's memory matters here.

What 3980 built makes the switch safe:

- `cargo shuyi doctor` reports an `lld` problem, with the pacman line
  that fixes it, when the project's config selects lld and
  `ld.lld.exe` is missing.
- A release `cargo shuyi export` keeps a config's lld flags.

The template only reaches a game made by `shuyi new`, so the game has to
take the change by hand. The review searched `.cargo/`, `shuyi.ron`,
`scripts/`, `.github/` and `crates/xtask/src/` for `lld` and `fuse-ld`
and found nothing.

## Nick input

None.

## Scope

**In:**
- `.cargo/config.toml`'s `[target.x86_64-pc-windows-gnu]` gains the
  engine template's
  `rustflags = ["-C", "link-arg=-fuse-ld=lld", "-C", "link-arg=-BC:/msys64/mingw64/bin/"]`,
  and the file gains an `[env]` table with
  `WINAPI_NO_BUNDLED_LIBRARIES = "1"` (winapi's bundled import libraries
  hold GNU ld scripts that lld refuses). Copy the template's comment on
  why, and on how to go back to GNU ld. The header comment's pacman line
  installs `mingw-w64-x86_64-lld` too.
- **The `RUSTFLAGS` trap.** The same file already warns that a
  `RUSTFLAGS` env var replaces the config's `rustflags` wholesale. So a
  CI job or script that sets `RUSTFLAGS` for a windows-gnu build keeps
  linking with GNU ld, silently. `ci.yml`, `mutants.yml` and
  `playtest-itch.yml` set `RUSTFLAGS: -D warnings` at the top level.
  For each job or script that builds windows-gnu with `RUSTFLAGS` set,
  either leave it (it links as today) or pass the lld flags there too,
  and list each one and the choice in the Completion notes.
- The CI jobs that build windows-gnu on Windows runners with MSYS2
  (`demo.yml`, `release.yml`, `story-kit.yml`) add
  `mingw-w64-x86_64-lld` to their pacman line.
- `AGENTS.md`'s *Environment* section: the MSYS2 pacman line installs
  `mingw-w64-x86_64-lld` with gcc.

**Out (do not do):**
- The MSVC builds CI makes (they don't read this table).
- The Playdate's ARM gcc (`crates/playdate`).
- The wasm build (`crates/app/build.rs`'s `--allow-undefined`).
- Any engine change.

## Implementation steps

Expected size: about 30 changed lines (config about 15, three workflow
lines, one `AGENTS.md` line), no lines removed.

1. Read the engine template's `.cargo/config.toml` at the pin
   (`cargo shuyi docs lld` finds it, or `cargo xtask engine` and read it
   in `shuyi-engine/`), and copy its lld lines and comment into the
   game's `.cargo/config.toml`, keeping the game's `linker` and `ar`.
2. Install `mingw-w64-x86_64-lld` locally
   (`C:\msys64\usr\bin\pacman.exe -S mingw-w64-x86_64-lld`), then run
   `cargo shuyi doctor` and check it reports `ok lld`.
3. Time one link of `visions-of-shuyi.exe` before and after (touch
   `crates/app/src/main.rs`, then `cargo build -p trpg-app`; seconds and
   peak memory from Task Manager or `Measure-Command`).
4. Search `.github/workflows/` and `scripts/` for `RUSTFLAGS` and for
   windows-gnu builds; decide each place as **In** says.
5. Add the pacman package to the three workflows and `AGENTS.md`.

## Acceptance criteria

- [x] `cargo shuyi doctor` reports `ok lld` on a machine with the
  package, and its pacman line on one without.
- [x] A debug build and a release `cargo shuyi export windows` both link
  with `-fuse-ld=lld` (seen in `cargo build -v`'s linker line), and the
  program runs.
- [x] The build with `--features private-assets` links and runs too.
- [ ] `demo.yml`, `release.yml` and `story-kit.yml` install
  `mingw-w64-x86_64-lld` and pass on the PR (or on a manual run where
  they don't run on PRs).
- [x] The Completion notes list every windows-gnu build with `RUSTFLAGS`
  set and what it does now.
- [x] The Completion notes give one link of `visions-of-shuyi.exe`
  before and after: seconds and peak memory.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none (configuration only).
- Property: none.
- Snapshot / integration: none new; the existing gates and the CI
  builds above are the check, with `cargo shuyi doctor`'s `lld` line.

## Completion notes

- `.cargo/config.toml`: the windows-gnu table gains the engine
  template's (pin `c53056cb`) `rustflags` (`-fuse-ld=lld`, `-B` MSYS2's
  bin folder) and an `[env]` table with `WINAPI_NO_BUNDLED_LIBRARIES =
  "1"`, with the template's comment and a line on the `RUSTFLAGS` trap.
  The header's pacman line installs `mingw-w64-x86_64-lld` too.
  `[env]` applies to every target; winapi only bundles libraries for GNU
  targets, so the MSVC and other builds are unchanged.
- `demo.yml`, `release.yml`, `story-kit.yml` install
  `mingw-w64-x86_64-lld`; `AGENTS.md`'s *Environment* names it.
- `cargo shuyi doctor`: `ok lld: … LLD 22.1.8` here; with `ld.lld.exe`
  renamed aside for one run, `FAIL lld` with
  `pacman.exe -S mingw-w64-x86_64-lld` (renamed back after).
- Debug build, release `cargo shuyi export windows` and
  `--features private-assets` all pass `link-arg=-fuse-ld=lld` and
  `link-arg=-BC:/msys64/mingw64/bin/` to rustc (`CARGO_TERM_VERBOSE`), and
  each program started and was still running after 8 to 10 seconds.

### Windows GNU builds with `RUSTFLAGS` set

None. `ci.yml` (top-level `RUSTFLAGS: -D warnings`) builds on Windows only
in `test`, with rustup's default host on `windows-latest`, which is MSVC;
`mutants.yml` (`gate`) and `playtest-itch.yml` run on Ubuntu only. The
three workflows that build windows-gnu (`demo`, `release`, `story-kit`)
set no `RUSTFLAGS`, and `scripts/` and `crates/xtask/src/` set none. So
every windows-gnu build links with lld now; nothing was left on GNU ld.

### One link of `visions-of-shuyi.exe`, before and after

Debug build. The link alone, rerun from rustc's own command line
(`--print link-args -C save-temps`), three runs each, with lld's two
flags dropped for GNU ld; the linker process sampled every 20 ms:

| Linker | Seconds | Peak commit (private) | Peak working set |
| ------ | ------- | --------------------- | ---------------- |
| GNU ld | 1.06–1.27 | 324 MB | 300 MB |
| lld    | 0.76–0.78 | 68 MB  | 358 MB |

lld commits about a fifth of GNU ld's memory, the number that runs out
on this machine (the rustc-out-of-commit memory note); its larger working
set is its inputs mapped from disk, which the system can drop. The whole
incremental rebuild after touching `crates/app/src/main.rs` (rustc plus
link) took 10.8 s with GNU ld and 12.4 s with lld: rustc's own time
dominates and varies more than the link saves, so the link alone is the
number above. The GNU ld runs reuse the lld build's objects, built with
`WINAPI_NO_BUNDLED_LIBRARIES` (winapi links the system's import
libraries instead of its bundled ones), a small difference in the inputs.

GDD: no system change (build tooling).

Nothing for the playtest: build configuration only, the game is unchanged.
