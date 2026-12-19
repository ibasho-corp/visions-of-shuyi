---
id: "1543"
title: "The game's CI outlasts a runner's network blip: cargo's and rustup's retries, and a retried Rust install"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 1543 — The game's CI outlasts a runner's network blip

## Context

Found by the engine pin move of 2026-12-19 (`c53056cb` → `702605f1`,
issue #1081), reading engine PRs #1049 (engine ticket 4226) and #1052
(4231). The engine's CI lost runs to a runner's network blip while
downloading crates and installing the pinned Rust, the same downloads the
game's jobs make on the same GitHub runners. The engine fixed it in its
own workflows and in the template a new game gets; the game was not made
from that template, so it has neither:

- #1049: every engine workflow that runs cargo or rustup sets
  `CARGO_NET_RETRY: 40` and `RUSTUP_MAX_RETRIES: 10` at its top `env:`
  (cargo's sleeps grow to 10 s, so 40 tries wait at least about 380 s;
  the PR's body gives the reading of cargo's `retry.rs`). Its
  `check-workflows` rule 7 fails a workflow that runs cargo or rustup
  without both.
- #1052: rustup fetches the channel's manifest once, with no retry and no
  setting for one, so `scripts/install-rust.sh` runs `rustup toolchain
  install` (or the rustup command it is given) and tries again after 15,
  30 and six times 60 seconds. Every job runs it before its first cargo
  or rustup command, and every other rustup download (`target add`,
  `component add`, nightlies) goes through it. Rule 8 fails a job that
  doesn't.

The game's workflows set neither variable (searched `.github/` for
`CARGO_NET_RETRY`, `RUSTUP_MAX_RETRIES`), and install Rust with a bare
`rustup show` or `rustup toolchain install` (`.github/actions/rust-toolchain/action.yml`,
`demo.yml`, `mutants.yml`, `playtest-itch.yml`, `private-land.yml`,
`release.yml`, `story-kit.yml`), plus bare `rustup target add` steps.

## Nick input

None.

## Scope

**In:**
- Every game workflow that runs cargo or rustup sets both retries at its
  top `env:`, at the engine's values.
- A `scripts/install-rust.sh` that does what the engine's does (read the
  engine's at the pin: `cargo xtask engine`, `shuyi-engine/scripts/install-rust.sh`;
  write the game's own, as the game's scripts are its own), used by
  `.github/actions/rust-toolchain/action.yml` and every job's install and
  `rustup target add`/`component add`.
- A guard in the game's xtask beside `ci_rules.rs` (ticket 0174's rules,
  read from the workflows as text): a workflow that runs cargo or rustup
  without both retries fails, and so does a bare rustup download.

**Out (do not do):**
- The engine's workflows or template.
- Other CI changes (caching, job layout).

## Implementation steps

Expected size (ADR-0092): about **120 lines**: the script ~40, the guard
~60 with its tests, the workflows' lines ~20.

1. Write `scripts/install-rust.sh` after the engine's.
2. Put both variables in each workflow's top `env:`; route the installs
   and rustup downloads through the script.
3. Add the guard and its fixtures; the repository's own workflows pass.

## Acceptance criteria

- [x] Every workflow that runs cargo or rustup sets `CARGO_NET_RETRY` and
      `RUSTUP_MAX_RETRIES`.
- [x] Every job installs the pinned Rust, and makes every other rustup
      download, through the retrying script.
- [x] Guard: a test fails on a workflow without the retries or with a
      bare rustup download, and passes on the repository.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the guard's fixtures (a workflow without the retries, one with a
  bare `rustup target add`, the repository's own).
- Property: none.
- Snapshot / integration: CI's own run on the PR.

## Completion notes

- `scripts/install-rust.sh`: the engine's script at the pin (`702605f1`),
  word for word but for its comment: `rustup toolchain install` (or the
  rustup command it is given), tried again after 15, 30 and six times 60
  seconds.
- Every workflow that runs cargo or rustup (12) sets `CARGO_NET_RETRY: 40`
  and `RUSTUP_MAX_RETRIES: 10` at its top `env:`; `long-run.yml` and
  `security.yml` got a top `env:` for it.
- The rust-toolchain action, and every bare `rustup show`, `rustup
  toolchain install`, `rustup target add` and `rustup component add` in
  the workflows, now run the script. `security.yml`'s `machete` job ran
  `cargo machete` with no install at all (rustup's proxy downloaded the
  pinned Rust unretried); it runs the script first now.
- Guard (`ci_rules.rs`, test `every_rustup_download_in_ci_retries`):
  `net_retry_problems` fails a workflow that runs cargo or rustup without
  both retries, or a job whose first cargo or rustup command comes before
  the install (the engine's rule 8); `bare_rustup_downloads` fails a
  rustup download outside the script in a workflow or an action. Commands
  are read per line with quoted text and comments dropped, so a message
  naming `cargo xtask` doesn't count.
- Deviation: the old `rustup toolchain install --no-self-update` calls
  now run the script's plain `rustup toolchain install`, as the engine's
  do.

GDD: no system change.

Nothing for the playtest: CI only.
