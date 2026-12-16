---
id: "1523"
title: "A `ship:` bar in `play.ron`, checked by `cargo shuyi verify --complete` before a release"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1523 — A `ship:` bar in `play.ron`, checked by `cargo shuyi verify --complete` before a release

## Context

The engine pin move of 2026-12-15 (`docs/engine/pins.md`) brought engine
4002 (engine PR #987): `cargo shuyi verify --complete` checks a game's
completeness bar, a `ship:` section in `play.ron`, item by item through
the tool contract (title, menus, pause, settings with rebinding, the
HUD, win, lose, restart, the levels, audio cues, a credits screen, no
placeholder text, a web build; problem codes `SH2201`–`SH2213`).

The game's `play.ron` has no `ship:` section, and nothing checks that a
release build has all of these: CI's `cargo shuyi verify` plays the
scenarios only, and the release tickets (0141, 0903) check by hand.

## Nick input

None.

## Scope

**In:**
- A `ship:` section in `play.ron` with the game's own facts (the steps
  into a battle, the HUD's scene pointers, how the scene counts levels,
  its screen names: pause, options, key bindings, credits).
- Run `verify --complete` once and record what it reports. A failing
  item the game should pass gets a ticket (`write-ticket`); one that
  doesn't apply to the game is left out of the bar with a comment why.
- Run it as a step of the release workflow, not on every pull request
  (it builds the web export).
- 0141's and 0903's text point at the bar for what it checks.

**Out (do not do):**
- Fixing what the bar finds (its own tickets).
- Rewording any player text a placeholder check finds (AGENTS.md rule 3).

Estimate: about 40 lines of `play.ron`, 15 of workflow, 20 of docs; no
Rust.

## Implementation steps

1. `cargo shuyi docs ship` and the engine's `play.ron` reference for the
   bar's fields.
2. Write the bar; run `cargo shuyi verify --complete`.
3. The release workflow's step; the two tickets' text.

## Acceptance criteria

- [ ] `play.ron` has a `ship:` bar and `verify --complete`'s answer is in
  the PR.
- [ ] The release workflow runs it.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `cargo shuyi verify` still passes with the bar in
  `play.ron`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
