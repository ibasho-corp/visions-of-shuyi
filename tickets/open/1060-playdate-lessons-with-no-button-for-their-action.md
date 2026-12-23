---
id: "1060"
title: "Playdate: Chapter 1's lessons can all be finished, and lessons and tips name the way to an action with no button"
type: bug
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: low
status: todo
blocked_by: ["1035"]
blocks: ["1064"]
nick_input: none
completed:
---

# 1060 — Playdate: lessons and tips whose action has no button

## Context

Found in 1034's Simulator check: a lesson item asked for an action with no
Playdate button, showed `! not mapped`, couldn't be ticked, and held the
turn. **1545 has since fixed the block:** `Waiting::new`
(`crates/ui/src/screens/battle/lessons.rs`) leaves out a `Pressed(action)`
item whose action has no input on the device and counts it as done, and a
lesson with no item left never opens. The Playdate's keymap has
`"Info": []`, so the "Finding your units" lesson (id `next_unit`) now asks
only for `B+→` there. That comes from reading the code: nobody has played
the lessons through on the Playdate's bindings since.

What is left is wording. The placeholders still print `! not mapped` where
nothing leaves them out:
- the lesson item ticked by `RewindOpened`: `{Rewind}`. The Playdate opens
  the rewind with its crank (`RewindBack`), not with a button;
- the tips' `how` lines (`tips.ron`): `{Rewind}` in `low_hp`; `{Info}` in
  `level_up`, `skills` and `magic`; `{DangerZone}` in `danger_zone`; and
  `{Info}` in `export_save` and `export_profile`. Those two never pop up on
  a Playdate (`save_files::can_export` is false there), so only the Guides
  page can show them. The same goes for `{ZoomMap}` in the zoom lesson: the
  Playdate's map doesn't zoom.

1035 put the actions with no button in the map menu there (Danger Zone,
Auto-End, Unit Info: `MapEntry::SHORTCUTS`, `battle/map_menu.rs`).
`docs/design/playdate.md` (*Buttons and the crank*) decides both ways.

Amended 2026-12-22 (full audit): the turn-1 block is gone since 1545, so
the scope is a check and the wording, tips included
([report](../../docs/research/2026-12-22-full-audit.md)). **Proposed to
Nick: close this ticket as superseded by 1545 and 1062.** 1062 rewrites
the same lines for the Playdate and now has this scope, so work it there,
not here, unless he says no.

## Nick input

None. The design already says where these actions are on the Playdate
(the map menu, the crank); the text only needs to say so.

## Scope

**In:**
- **First the walk, as a test:** every Chapter 1 lesson on the Playdate's
  bindings (`Ctx::use_playdate_buttons`, `Keyboard::Absent`), finished with
  its buttons, crank and map menu only, the turn ending afterwards. Record
  in the completion notes what fails, and fix it. If it passes, this is a
  wording ticket: say so in the PR's title.
- **Then the placeholders.** In a lesson's or a tip's text, an `{Action}`
  with no button or chord on the active device names the way the platform
  offers:
  - an action with a map menu entry there (`map_menu::shortcuts` and
    `MapEntry::action`: Danger Zone, Unit Info) names that entry by its own
    words, with the button that opens the map menu (`{Cancel}` with nothing
    to cancel);
  - `{Rewind}` names what `RewindBack` is bound to (the crank).
  The words come from the language file and the keys from `ctx.help_keys()`,
  never a key name in code (`keyboard-input` skill).
- On the Guides page, a line whose action the platform doesn't have at all
  (exporting, zooming) is left out, as 1545 leaves out an item nobody can
  do.
- **Keep 1545's rule** for `Pressed` items: left out and counted as done.
  Don't make a map menu entry tick them.

**Out (do not do):**
- The PC: its lessons and their text are unchanged (tests).
- The lesson box's look on the Playdate (1058).
- New lessons, or rewording a lesson or tip beyond the placeholder.
- A lesson that holds the turn on the PC or a controller (1656).

**Either order with 1656:** it replaces `unbound` with one function that
says which actions can do an item; if it is done, use that. Its note that
this ticket ticks items from the map menu is out of date: see the rule above.

**Either order with 1170:** if 1170 is done, Danger Zone, Dialogue log
and Options are bound to `SystemMenu0`-`2` in the keymap's `playdate`
table, so `{DangerZone}` finds an input there: name the system menu's
entry then, not the map menu's; if not, nothing to do (1170 keeps this
ticket's walk test passing).

## Implementation steps

1. Read `battle/lessons.rs` (`Waiting::new`, `unbound`), `map_menu.rs`
   (`shortcuts`) and `crates/ui/src/tips.rs` (`fill_styled`, `key_text`).
2. Write the walk in `crates/ui/tests/it/ch01_lessons.rs`, with the context
   `tests/it/playdate.rs` sets up. Run it before changing anything.
3. The placeholder: one place in `tips.rs` for the lessons' and the tips'
   text, where `key_name` would give `! not mapped`. New strings in
   `assets/lang/en/ui.ron` and the `test` pack.
4. The Guides page (`battle/guides.rs`), then the unit tests.

## Acceptance criteria

- [ ] On the Playdate's bindings, every Chapter 1 lesson can be finished
      and the turn ends afterwards (integration test); the notes say what
      the first run of that test found.
- [ ] No lesson, tip or Guides page shows `! not mapped` on the Playdate's
      default bindings (a test over every lesson and tip).
- [ ] The PC's lessons and tips are unchanged (existing tests and snapshots
      pass unchanged; an action the player unbound still says so).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the placeholder for an action in the map menu, for Rewind on the
  crank, and for one the platform doesn't have.
- Integration: the Playdate walk through Chapter 1's lessons.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
