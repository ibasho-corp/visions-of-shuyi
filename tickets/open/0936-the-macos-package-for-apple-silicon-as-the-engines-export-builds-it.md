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

Open engine ticket 3359 removes the `x86_64-apple-darwin` slice and
`lipo` from `shuyi export macos`. Once the game's pin passes it, the
game's release check fails: `scripts/check-release-package.sh` (its
`macos)` case, about line 170) requires an `x86_64` slice
(`fail "no x86_64 slice"`). Only `release.yml` runs that script, on a
tag, so no pull request's gates would catch it: the break would show
at release time.

## Nick input

**Decision**, asked before building with the `ask-nick` skill, one
yes/no: the engine's decision says Macs from the M1 on. Does the game's
own Mac release follow it (no Intel Macs, macOS 14.2 and later)? If he
wants Intel Macs for the game, this ticket instead files the engine
request (`engine-change`, "ticket and follow-up") to keep the slice as
an option, and stops.

## Scope

**In:**
- The game's release files follow the engine's Apple-silicon-only
  package, once the pin passes engine 3359.

**Out (do not do):**
- Moving the pin (an `engine-pin` issue does that).
- Any change to the engine.

## Implementation steps

1. ~~Check the pin is past engine 3359 (`docs/engine/pins.md`); if not,
   leave the ticket blocked.~~ Done by the pin move of 2026-12-19
   (`c53056cb` → `702605f1`, engine #1042): the game's `cargo shuyi
   export macos` now makes the `arm64`-only `.app` needing macOS 14.2,
   so a release fails `check-release-package.sh`'s `x86_64` check until
   this ticket lands.
2. `scripts/check-release-package.sh`: drop the `x86_64` slice check,
   keep `arm64`. If 3359 writes `LSMinimumSystemVersion`, check it.
3. `.github/workflows/release.yml`: the "Set up both Mac targets" step
   (`bash scripts/install-rust.sh target add aarch64-apple-darwin
   x86_64-apple-darwin` since 1543, which keeps rustup downloads behind
   its retries) adds `aarch64-apple-darwin` alone, still through the script; the `release_name` `macos-universal`
   becomes the name 3359 gives the package. The header comment's "macOS
   universal" follows.
4. `.github/workflows/story-kit.yml` (about line 187): the same `rustup`
   line.
5. `docs/releasing.md`: "macOS universal" in step 3 becomes the Apple
   silicon package.

## Acceptance criteria

- [ ] A release dry run on `macos-latest` (`cargo shuyi export macos
      --release`, then `scripts/check-release-package.sh`) passes.
- [ ] No game file names an `x86_64` Mac slice or "macOS universal".
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none (scripts and workflows).
- Property: none.
- Snapshot / integration: the release dry run above, its log linked in
  the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
