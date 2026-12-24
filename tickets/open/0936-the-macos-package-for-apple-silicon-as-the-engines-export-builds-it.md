---
id: "0936"
title: "The macOS package for Apple silicon alone, as the engine's export builds it"
type: infra
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0936 — The macOS package for Apple silicon alone, as the engine's export builds it

## Context

Found by the engine pin move of 2026-12-01 (`4a7b556f` → `81ff016f`,
issue #928), reading engine PRs #728 and #740. They record Nick's Mac
cutoff in the engine's `docs/decisions.md` (2026-11-29): Macs from the
M1 on, no Intel Macs, macOS 14.2 as the floor (CPAL's). He said it while
listening to this game's package on his M1.

Engine ticket 3359 took the `x86_64-apple-darwin` slice and `lipo` out of
`shuyi export macos`, and the game's pin passed it on 2026-12-19
(`c53056cb` → `702605f1`, engine #1042). So the package is now an
`arm64`-only `.app` that needs macOS 14.2, while
`scripts/check-release-package.sh` (its `macos)` case, about line 182)
still requires an `x86_64` slice (`fail "no x86_64 slice"`).

**Since that pin move every release run fails its macOS package.** The
`sums` job of `release.yml` has `needs: package`, so it is then skipped,
and `attest` after it: no target gets its `SHA256SUMS` or attestation,
not only the Mac. Only `release.yml` runs the script, on a tag or by
hand, so no pull request's gates show it. (Read from the scripts and the
engine's notes; no failed run was looked up.)

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): what the
break costs, today's line numbers, and ADR-0009's row.

## Nick input

**Decision**, asked before building with the `ask-nick` skill, one
yes/no: the engine's decision says Macs from the M1 on. Does the game's
own Mac release follow it (no Intel Macs, macOS 14.2 and later)? Tell him
that the engine can no longer build for Intel Macs, so keeping them now
means new engine work, and releases stay broken until it is done. If he
wants Intel Macs for the game, this ticket instead files the engine
request (`engine-change`, "ticket and follow-up") to bring the slice back
as an option, and stops.

## Scope

**In:**
- The game's release files follow the engine's Apple-silicon-only
  package, and ADR-0009 says so.

**Out (do not do):**
- Starting the package without a window (0948, either order). If its step is
  already in `release.yml`, this ticket's dry run is the first to reach it on
  macOS: say in the Completion notes that it passed.
- Moving the pin (an `engine-pin` issue does that).
- Any change to the engine.

## Implementation steps

1. Ask Nick (above).
2. `scripts/check-release-package.sh`: drop the `x86_64` slice check and
   keep `arm64`. Check that `Contents/Info.plist` has
   `LSMinimumSystemVersion` 14.2, which engine 3359 writes.
3. `.github/workflows/release.yml`: the "Set up both Mac targets" step (about line
   241; `bash scripts/install-rust.sh target add aarch64-apple-darwin
   x86_64-apple-darwin` since 1543, which keeps rustup downloads behind
   its retries) adds `aarch64-apple-darwin` alone, still through the
   script, and is renamed "Set up the Mac target". The `release_name` `macos-universal`
   (about line 104) becomes `macos-arm64`, like `windows-x64` and
   `linux-x64`. The header comment's "macOS universal" follows.
4. `.github/workflows/story-kit.yml` (about lines 190-192): the same step.
5. `docs/releasing.md`: "macOS universal" in step 3 becomes the Apple
   silicon package.
6. `docs/adr/0009-distribution.md`: the table's `macOS (universal)` row
   becomes Apple silicon alone, macOS 14.2 and later (`aarch64` on
   `macos-latest`), and the Status line gets a dated clause that says so
   and names this ticket.

## Acceptance criteria

- [ ] A release dry run on `macos-latest` (`cargo shuyi export macos
      --release`, then `scripts/check-release-package.sh`) passes.
- [ ] No game file names an `x86_64` Mac slice or "macOS universal"
      (`git grep -i "x86_64-apple\|macos.universal"`; old tickets, research
      and `docs/engine/pins.md` are history and stay).
- [ ] The dry run's `sums` job runs and lists every package.
- [ ] ADR-0009's macOS row and Status line say Apple silicon, macOS 14.2 and
      later.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none (scripts and workflows).
- Property: none.
- Snapshot / integration: the release dry run above, its log linked in
  the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
