---
id: "1527"
title: "A `ship:` bar in `play.ron`, checked by `cargo shuyi verify --complete` before a release"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 1527 — A `ship:` bar in `play.ron`, checked by `cargo shuyi verify --complete` before a release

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

- [x] `play.ron` has a `ship:` bar and `verify --complete`'s answer is in
  the PR.
- [x] The release workflow runs it.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `cargo shuyi verify` still passes with the bar in
  `play.ron`.

## Completion notes

- `play.ron` has a `ship:` bar: the steps from the title into the first
  battle (the second scenario's), Cancel for the pause, the engine's
  Options and Key bindings screens, the game's credits, and the HUD's
  values (turn, phase, the lead's name, HP and level). `levels` is left
  out with a comment: the scene doesn't count the battles (1530).
- `cargo shuyi verify --complete` on 2026-12-16, with
  `dist/licenses/THIRD_PARTY_LICENSES.html` made first: the 3 scenarios
  pass; 6 of 13 parts hold (title, menus, settings, HUD, credits,
  placeholder). The failures, each a ticket:
  - `pause` SH2203: Cancel opens the map menu, a mode of the battle
    screen, not a screen (1529).
  - `win` SH2206, `lose` SH2207, `restart` SH2208: no scenario plays a
    battle to its end (1531).
  - `levels` SH2209: not written (1530).
  - `audio` SH2210: the engine reads `audio.ron` at the root of the
    game's files; the game's is `assets/audio/audio.ron` (1532).
  - `web` SH2213: the bar exports a debug web build, which embeds the
    test files and fails `shuyi.ron`'s disclosure (SH3012); without the
    licenses page it fails first on `export.beside` (SH1002) (1533).
- Deviation: no part is left out because it doesn't apply; each failing
  part is one the game should pass. Only `levels` is unwritten, because a
  pointer to a value the scene doesn't have would just be wrong.
- The release workflow's `ship-bar` job runs it beside the packages, with
  the private files and the `licenses` job's page; no package waits on
  it, since it fails until 1529–1533 land (a release reads its summary,
  `docs/releasing.md` step 4). Its log prints only the verdict lines, as
  CI's shuyi-checks does, because the log is public. Once the bar passes,
  making the package jobs wait on it is a one-line `needs` change
  (named in 1533, the last of them to need the workflow).
- 0141's Out and 0903's Context point at the bar for what it checks.
- Follow-up tickets: 1529, 1530, 1531, 1532, 1533.
- GDD: no system change.

Nothing for the playtest: tooling only, no gameplay change.
