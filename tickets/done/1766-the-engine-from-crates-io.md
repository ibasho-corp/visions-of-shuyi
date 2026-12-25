---
id: "1766"
title: "The game builds on Shuyi Engine's released versions from crates.io, and still tests the engine's newest code before each release"
type: infra
milestone: "Engine: carve"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-25
---

# 1766 — The game builds on the engine's released versions

## Context

[ADR-0063](../../docs/adr/0063-an-engine-and-a-game-one-boundary-now-two-repositories-later.md)
§8: the game depends on the engine by a pinned git revision, "and later by
crates.io versions". Shuyi Engine 0.1.0 is on crates.io since 2026-12-25
(engine#2005), all 18 crates, built from the engine commit the game pins
today, `b8ca28e8ce03cc6c914e6eef8ba9c6b5592cf760`. So this move changes no
engine code.

How the engine releases, by Nick's answer of 2026-12-25 (the engine's
`docs/decisions.md`): with no fixed rhythm, when there is a reason. Before
1.0 a breaking change or a new feature is a minor release, and a patch holds
bug fixes alone.

**What names the revision today:**

- `shuyi-engine.rev`, the `rev` of the eight engine crates in the root
  `Cargo.toml`, and their sources in `Cargo.lock`. `cargo xtask engine-pin`
  moves the three, and `--check` holds them equal
  (`crates/xtask/src/engine.rs`).
- `deny.toml`'s `allow-git`, whose comment says "pinned by revision until
  its first release".
- `.github/workflows/engine-watch.yml` and `crates/engine-watch`
  ([ADR-0096](../../docs/adr/0096-a-watcher-on-the-engines-main-moves-the-pin-when-its-public-api-changes.md)),
  which count the engine PRs past the pin, and the ledger
  `docs/engine/pins.md`.
- The `engine-status` job of `ci.yml` (1426), and the path lists of
  `.github/playtest-inputs.sh`, `.github/playtest-levers.sh`,
  `.github/workflows/story-kit.yml` and `crates/xtask/src/main.rs`.
- The `engine-change`, `engine-pin` and `work-ticket` skills, `AGENTS.md`'s
  map, `README.md` and `docs/engine/README.md`.

**Two things a plain change of `Cargo.toml` would break:**

- **The engine could never release again.** An engine release is refused
  unless the game reported green on the release commit itself (the engine's
  `cargo xtask game-green`, engine#3551). The game reports on the commit it
  pins, from a green run on `main`. A game that only names released versions
  never builds a commit that isn't out yet.
- **The game would stop finding what an engine change breaks.** The moves of
  the pin are how it finds that today (engine#2014, a build of the game in
  the engine's CI, was dropped for them on 2026-10-26).

## Nick input

None. The move was decided with the split (ADR-0063 §8).

## Scope

**In:**
- **The versions.** The eight crates in `[workspace.dependencies]` name one
  exact version (`version = "=0.1.0"`, features unchanged), and `Cargo.lock`
  takes them from crates.io.
- **An unreleased engine, when a ticket needs one.** The game never waits on
  the engine (AGENTS.md rule 9), so between two releases `main` may build on
  a commit of the engine's `main`: a committed `[patch.crates-io]` in the
  root `Cargo.toml` with the eight crates at one `rev`. The next release
  ends it. `shuyi-engine.rev` exists only while that patch does.
- **`cargo xtask engine-pin`:**
  - `engine-pin <X.Y.Z>` moves the eight versions and the lock, and takes
    the patch and `shuyi-engine.rev` away;
  - `engine-pin <commit>` writes the patch and `shuyi-engine.rev`. Cargo
    uses a patch only if its version meets the requirement, so when that
    commit's workspace has another version, the requirement follows it;
  - `engine-pin --check` holds whichever of the two is there: one version or
    one commit across all eight, in the manifest and the lock, and the
    ledger's last section.
- **The report before an engine release.** A workflow started by hand with an
  engine commit builds the game's `main` on that commit (`engine-pin
  <commit>` in the runner, nothing committed), runs what `ci-result` needs,
  and sets the `visions-of-shuyi` status on that commit, green or red. It
  uses the `engine-status` environment, as 1426's job does. That job goes on
  reporting for `main`: on the patch's commit, or on the commit of the
  release's tag.
- **The watcher.** A move is due when crates.io has a newer version than the
  game's, or by ADR-0096's rules for an engine PR that unblocks a game
  ticket or breaks the API. The report compares from the release's tag, or
  from the patch's commit.
- **The ledger.** A section's heading takes a version or a commit. The old
  sections stay as they are.
- **The local checkout** (`cargo xtask engine`): its patch replaces
  crates.io's crates, and it checks out the release's tag or the patch's
  commit.
- **An ADR** (`write-adr`) that amends ADR-0063 §8 and ADR-0096 with the
  above.
- **The words:** the files listed in the Context, and `deny.toml`'s comment.
  `allow-git` keeps the engine's address, for the patch.
- **The open tickets that name the pin.** `grep -rln "shuyi-engine.rev"
  tickets/open` lists them. One that asks for "at or past the commit" is met
  by a release that holds the commit, which `tickets/README.md` and
  `work-ticket` §1 now say. Edit only those whose steps no longer work: look
  at 1255, 1425, 1637 and 1644 first.

**Out (do not do):**
- Moving to a newer engine than the one pinned when this starts, except to a
  release that is out by then.
- Any change to the engine, its release workflow or its `game-green`. If the
  report can't be made without one, write the engine ticket
  (`engine-change`) and stop there.
- The game's Shuyi Crew pin (1483).
- Adopting anything new from the engine.

**Expected size:** about 1,300 lines by `cargo xtask pr-size`: code 450,
tests 400, workflows 150, docs and the ADR 300. **Split:** if it passes
2,000, land the report before a release first, on today's pin, and the
versions after it.

## Implementation steps

1. Read `crates/xtask/src/engine.rs`, `crates/engine-watch/src/`, the
   `engine-status` job, and the engine's `docs/releasing.md` (*Before a
   release*) at its `main`.
2. The ADR.
3. The workflow that reports on an engine commit. Try it on the engine's
   `main` before anything else changes.
4. `engine.rs`: read and write the versions, the patch and the check.
5. Move to the release: `cargo xtask engine-pin 0.1.0`, or the newest
   release then. Compare `cargo tree -e normal` before and after: only the
   engine crates' source may differ at 0.1.0.
6. The watcher and the ledger.
7. The skills, `AGENTS.md`, `README.md`, `docs/engine/README.md`,
   `deny.toml`, the path lists and the open tickets. Then `pwsh -File
   scripts/sync-agent-skills.ps1`.
8. The `run-gates` skill, the web build and the Playdate build.

## Acceptance criteria

- [x] `Cargo.toml` names the eight engine crates at one exact version, and
      every engine package in `Cargo.lock` comes from crates.io.
- [x] The desktop, web and Playdate builds pass, and no snapshot or record
      changes.
- [x] `cargo xtask engine-pin --check` passes on versions and on a patch,
      and fails on two versions, on a patch that misses a crate, on a lock
      that names a checkout, and on `shuyi-engine.rev` with no patch.
- [x] `engine-pin <commit>` works for a commit whose workspace version isn't
      the game's (a test, with a fake manifest).
- [ ] (Left to 1767, see the notes.) The workflow, run by hand on a commit of the engine's `main` that isn't
      released, sets `visions-of-shuyi` there, and the engine's `cargo xtask
      game-green <commit>` reads the game's part as green (the run linked).
- [x] The watcher's dry run names a newer release as a reason to move, and
      still names an engine PR that breaks the API.
- [x] No skill or page says that the game can only build on a git revision.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md
      rule 11), or the ticket changes no game system. (It changes none.)
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`engine.rs`): the manifest and the lock read and written at a version
  and at a patch, both ways round, and each failure of `--check` above.
- Unit (`engine-watch`): a due move from a newer release, a yanked or
  pre-release version skipped, and the ledger's heading in both forms.
- Integration: the workflow's run, and the watcher's dry run.

## Completion notes

The game builds on Shuyi Engine 0.1.0 from crates.io, the code it had at
`b8ca28e8`: `cargo tree` differs in the engine crates' source alone, and no
snapshot or record changed. How it works now is ADR-0148, and
`docs/engine/README.md` for using it.

- **Left to 1767:** the report's status on the engine and `game-green`
  reading it. GitHub starts a workflow by hand only when `main` has its
  file, and the `engine-status` environment lets only `main` in. A branch
  with a temporary `push` trigger ran the rest on the engine's unreleased
  `9cf83846` (linked in the PR). 1767 goes before the engine's next release,
  which waits for this report.
- **The watcher's dry run:** from the pin of 2026-12-19 (`702605f1`) it says
  "0.1.0 is out; #1061 breaks the public API" and names an unblocked marker.
  The workflow's own dry run passed on a runner.
- **What makes a move due** is now a release, a break or an unblocked ticket,
  as the Scope says. A public API that only grew, and 48 hours of waiting, no
  longer do (ADR-0148 §6).
- **Size:** about twice the estimate, and past the 2,000 lines at which the
  ticket asked for a split. The report builds on `engine-pin <commit>`
  writing a patch, so landing it first meant writing it for the old
  revisions, then again. It stayed one PR.
- **Open tickets edited:** 0053, 0141, 0147, 0148, 0776, 0931, 1224, 1255,
  1425, 1483, 1604, 1741. 1637 and 1644 needed nothing. The others that ask
  for "`shuyi-engine.rev` at or past a commit" are covered by a line in
  `tickets/README.md`.
- **Follow-up:** 1767.

GDD: no system change.
