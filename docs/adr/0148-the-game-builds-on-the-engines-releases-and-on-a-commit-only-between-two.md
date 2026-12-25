# ADR-0148: The game builds on the engine's releases from crates.io, on a commit only between two, and tests a commit before the engine releases it

- **Status:** Accepted
- **Date:** 2026-12-25
- **Related tickets:** 1766 (this), 1767 (the first report by hand), 1426
  (`engine-status`), engine#2005 (the first release), engine#3551
  (`game-green`); amends
  [ADR-0063](0063-an-engine-and-a-game-one-boundary-now-two-repositories-later.md)
  §8 and
  [ADR-0096](0096-a-watcher-on-the-engines-main-moves-the-pin-when-its-public-api-changes.md)
  §1, §2 and §6

## Context

The game named one engine commit, by git revision, "and later by crates.io
versions" (ADR-0063 §8). Shuyi Engine 0.1.0 is on crates.io since
2026-12-25, built from the commit the game pinned that day. The engine
releases when there is a reason, with no fixed rhythm; before 1.0 a
breaking change or a feature is a minor release and a patch holds bug
fixes alone.

Naming only released versions would break two things:

- **The engine could never release again.** Its release is refused unless
  the game reported green on the release commit itself (`game-green`).
  The game reported on the commit it pinned, and a game on released
  versions never builds a commit that isn't out.
- **Breaks would be found late.** The moves of the pin are how the game
  finds what an engine change breaks, and nothing else does.

And the game never waits on the engine (AGENTS.md rule 9), so a ticket
that needs an engine change can't wait for a release.

## Decision

"The pin" is what the game builds the engine from: a release, or a commit.

1. **A release is the normal state.** The eight engine crates in the root
   `Cargo.toml`'s `[workspace.dependencies]` name one exact version
   (`version = "=0.1.0"`), and every engine package in `Cargo.lock` comes
   from crates.io.
2. **A commit, between two releases,** when a ticket needs one or a break
   should be fixed now. The root `Cargo.toml` then also has a committed
   `[patch.crates-io]` with the eight crates at one `rev` of the engine's
   `main`, and `shuyi-engine.rev` holds the same commit. That file exists
   only while the patch does. The next release that holds the commit ends
   both.
3. **`cargo xtask engine-pin`** is the only writer. With a version it
   moves the versions and the lock, and takes the patch and
   `shuyi-engine.rev` away. With a commit it writes them. Cargo uses a
   patch only when its version meets the requirement, so the requirement
   follows the version of that commit's workspace. The commit must be on
   the engine's `main`. A move that doesn't resolve changes nothing.
   `--check` holds one version, at most one commit, and the manifest, the
   lock, `shuyi-engine.rev` and the ledger's last section to the same pin.
4. **The report before an engine release.** `engine-report.yml`, started
   by hand with an engine commit, calls `ci.yml` on the game's `main` with
   that commit as its `engine` input. The Rust toolchain action, which
   every job that builds runs, then runs `engine-pin <commit>` in the
   runner; nothing is committed. The workflow sets the `visions-of-shuyi`
   status on that commit, green or red. `ci.yml`'s `engine-status` job
   goes on reporting for each push to `main`: on the patch's commit, or on
   the commit of the release's tag. Both use `scripts/engine-status.sh`
   and the `engine-status` environment.
   - Skipped on such a run: `bench` and `deps-cache` (not in `ci-result`),
     `sonar` and `tickets` (`main`'s own run checked the same files), and
     the skill pack's check, since the copy is the pin move's to take.
   - It saves no cache, so it never evicts `main`'s.
5. **A red report is an answer.** It means the game's `main` doesn't build
   or pass on that commit. The game then moves onto it with a patch (point
   2) in an `engine-pin` PR that fixes the break, and that PR's push to
   `main` reports green.
6. **When a move is due** (instead of ADR-0096 §2). Any of:
   - crates.io has a newer release than the game's. On a patch: a release
     that holds the patch's commit. All eight crates must have it, and a
     yanked or pre-release version doesn't count;
   - an engine PR past the pin breaks the public API (a `Breaking:` line or
     the `api: breaking` label);
   - an engine PR past the pin unblocks a game ticket.

   An added API and code that waited 48 hours no longer make a move due:
   they arrive with the next release.
7. **Where a move goes.** To the newer release when there is one, else to
   the engine's `main` as a patch. The report lists the engine PRs up to
   there, from the release's tag or the patch's commit. What lies past a
   new release is the next report's.
8. **The ledger.** A section's heading takes a version or 8 hex digits on
   either side: `## 2026-12-25: b8ca28e8 → 0.1.0 (0 engine PRs)`. The old
   sections stay as they are.
9. **The local checkout** replaces crates.io's crates
   (`[patch.crates-io]` in `.cargo/engine-patch.toml`, which wins over the
   committed patch), and starts at the release's tag or the patch's commit.
10. **Dependabot leaves the engine alone.** A move needs its review and
    its ledger section.

## Consequences

- Most moves are one per engine release, with its changelog, instead of
  one per public API change.
- The engine can release a commit the game never committed to: one run by
  hand answers whether it may.
- A break still reaches the game within the hour, as an `engine-pin` issue,
  not at the release.
- There are two states to understand instead of one. `engine-pin` and its
  `--check` keep them apart, and every reader of the pin (the watcher, the
  status script) reads it from the root `Cargo.toml` alone.
- A report costs a whole CI run. It is started by hand, for a release.
- The rust toolchain action now has a second job. In exchange a new job of
  `ci.yml` can't forget to build on the commit under test.
- A run by hand attaches its checks to the game's `main` commit, under
  `ci / …` names, so a red one never reads as a red `ci-result` of `main`.

## Alternatives considered

- **Released versions alone.** The two breaks in the Context.
- **Stay on git revisions.** No break to fix, but the game would never use
  what the engine's other users get, and a fault in the published packages
  (a missing file, a wrong feature) would reach them first.
- **A branch of the game that follows the engine's `main`.** It finds
  breaks as early, but every game PR would have to be merged into it, and
  its fixes would live apart from `main`.
- **The engine's CI builds the game** (engine#2014). Dropped on 2026-10-26
  for the pin's moves; it also needs the private content there.
- **`workflow_dispatch` on `ci.yml` itself.** One file fewer, but its
  `ci-result` check would land on the game's `main` commit, and a red
  report would read as a red `main`.
- **A caret requirement (`0.1`).** A patch release would come in with any
  `cargo update`, without its ledger section.
- **`[patch]` always, with the release's commit.** One state instead of
  two, but the game would never build from crates.io.
