---
id: "1503"
title: A Command::Act constructor and one shared test helper
type: infra
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 1503 — A `Command::Act` constructor and one shared test helper

## Context

The retro of PRs #958–#1026
([`docs/research/retro-2026-12-14-prs-958-1026.md`](../../docs/research/retro-2026-12-14-prs-958-1026.md),
§3 and §6, *Command::Act builder*) found that every new field on
`Command::Act` (`crates/core/src/battle.rs:1068`) is a change to every
place that writes the variant out by hand:

- `main` has 236 `Command::Act {` sites in 70 files of `crates/`
  (`git grep -c "Command::Act {" -- crates`): core 83, bots 56,
  content 5, ui 92. About 45 of them are patterns with `..`; the rest
  build a command, most of them in tests. Together the literals are
  about 1,400 lines.
- 0334's `mount: Option<bool>` field (#976) added 150 `mount: None`
  lines across 58 files, 43 of those files only for that line, and 0334
  was split into #976 and #983 to fit.
- Eight test files each keep their own `act` helper:
  `crates/bots/src/testkit.rs:179`;
  `crates/content/tests/it/arts.rs:101`, `skills.rs:134`, `supports.rs:102`;
  `crates/core/src/ai/tests.rs:641`, `battle/tests.rs:1037`,
  `campaign/tests.rs:139`, `delve/tests.rs:146`. (`save_import.rs` and
  `story_preview.rs` also have an `act`, unrelated: they press input
  Actions.)
- #1008 also rewrote 40 test files that built engine structs by
  literal: the same habit made that pin move heavier.

1092 (timed presses) is the next change to what an act carries. Its step
5 picks a `Command::Pressed` wrapper over a field on `Act` "so the ~200
existing `Act`s ... stay as they are". With a constructor, a field costs
one line in one place, so 1092 can choose wrapper or field on its merits
(play records, the prefix promise), and its own tests build acts through
the shared helper. Either order works: 1092 doesn't wait on this ticket,
since its wrapper plan already avoids the ~200 sites; if this lands
first, 1092 may weigh a field instead.

Sibling tickets of the retro's *Code structure* bucket: 1504 (the
`strike_area` slowdown) and 0857 (amended: a soft file-size warning).

## Nick input

None.

## Scope

**In:**
- In `trpg-core` (not behind a feature: the AI, the bots, the cinematic
  and the battle screen build acts too): a constructor
  `Command::act(unit, dest, action) -> Command` that leaves `mount` at
  `None`, and a setter for the rider's move (for example
  `.mount(Some(true))` or `.getting_off()` / `.getting_on()`; pick one
  and document it). A field added later gets its default in the
  constructor and a setter of its own.
- In core's `testing` feature (`crates/core/Cargo.toml`, the fixtures
  feature of 1237): one shared helper that builds and applies an act
  (`fn act(s: &mut BattleState, id: u32, dest: Pos, action: UnitAction)
  -> Vec<Event>`, the shape five of the eight local helpers share), and
  if useful one that only builds it from a bare `u32` id.
- The eight local `act` helpers above are deleted or become one-line
  calls of the shared one; `bots/src/testkit.rs`'s (it takes an `x`) keeps
  its signature and calls the constructor.
- Every site that builds a `Command::Act` by literal, in production and in
  tests, uses the constructor. Patterns that match an act with `..` stay.

**Out (do not do):**
- Any change to `Command`'s serialized form or to old play records: the
  variant, its fields and `#[serde(default, skip_serializing_if)]` on
  `mount` stay as they are.
- 1092's press field or wrapper.
- The engine structs #1008 rewrote by literal: only `Command::Act` here.
- Other `Command` variants (`Equip`, `MoveAfter`, `Talk`, `EndPhase`),
  unless one needs the same treatment for a site this ticket touches.

## Implementation steps

1. Add the constructor and setter next to `Command` in
   `crates/core/src/battle.rs`, with a doc comment that says new fields go
   there. A unit test: `Command::act(u, d, a)` equals the literal with
   `mount: None`, and the setter sets only `mount`.
2. Add the shared helper to core's `testing` module and replace the eight
   local helpers.
3. Replace the literals crate by crate: core, bots, content, ui. Use
   `git grep -n "Command::Act {" -- crates` and leave only the `..`
   patterns and the variant's own definition and `match` arms.
4. Measure with `cargo xtask pr-size`. Expected size: about 80
   production lines added (constructor, setter, helper), and about 1,650
   changed lines in all, almost all of them shrinking literals. If the
   estimate before coding says over 2,000, split before coding: this
   ticket keeps core, bots and content, and a new ticket (`write-ticket`)
   takes the ui crate's 92 sites.

## Acceptance criteria

- [ ] `git grep -n "Command::Act {" -- crates` lists only the variant's
      definition, `match` patterns and arms (no literal that builds a
      command); the PR body gives the before and after counts.
- [ ] The eight local `act` helpers listed in Context are gone or call
      the shared helper.
- [ ] A test shows the constructor equals the literal with `mount: None`.
- [ ] The play records in the repository replay unchanged (the existing
      replay and save tests pass with no snapshot change).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the constructor and setter (step 1).
- Property: none new; existing ones must pass unchanged.
- Snapshot / integration: none new; no snapshot may change.

## Completion notes

`Command::act(unit, dest, action)` builds an act with `mount: None`;
`.mount(Some(true))` / `.mount(Some(false))` sets the rider's move (one
setter taking the field's own `Option<bool>`, since several sites pass a
value they computed). Any other command goes through `.mount` unchanged.
The variant's doc and the constructor's say new fields get their default
in `act` and a setter of their own. Serialized form untouched.

`trpg_core::testing` gained `act(s, id, dest, action) -> Vec<Event>`
(checks `BattleState::check` accepts it, as `battle/tests.rs`'s did, then
applies it, panicking on a refusal) and `act_command(id, dest, action)`.
The seven local helpers in core and content are gone: those that applied
import `testing::act`; `ai/tests.rs` and `supports.rs`, which only built,
import `act_command as act`. `bots/src/testkit.rs`'s keeps its signature
and calls the constructor.

`git grep -n "Command::Act {" -- crates`: 236 lines before, 85 after: 83
`match`/`let`/`matches!` patterns (with `..` or binding every field) and
two in the constructor's unit test, which destructures every field with
no `..` so a new field breaks it until its default is checked. 154
building literals became constructor calls (by a script that skipped any
literal followed by `=>`, `=`, `|` or `if`; the build confirmed none was
a pattern). No snapshot or play record changed.

Deviation: the ticket counted about 45 `..` patterns; there are 83
patterns, many binding all four fields without `..`. They stay.

Sizes: 82 production lines added, 120 removed (ticket: about 80);
`pr-size` 1,420 (ticket: about 1,650), so no split.

GDD: no system change.

Nothing for the playtest: a refactor; no rule changed.
