---
id: "0883"
title: "Decide whether the game's menus answer the mouse"
type: design-decision
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0883 — Decide whether the game's menus answer the mouse

## Context

Nick decided the game is played from the keyboard (ticket 0015,
`docs/design/controls.md`: "Keyboard only. The game is played entirely
from the keyboard (no mouse needed)"; his words: "I just used vim as an
example meaning 'no mouse' or 'keyboard power user'"). The title's "press
any key or button" isn't ended by a click, "the game has no mouse
controls" (`docs/design/title-screen.md`; `crates/ui/src/screens/title.rs`,
`clicked_alone`).

The pin move of 2026-11-29 (`230080db` → `4a7b556f`, `docs/engine/pins.md`)
passed engine PRs #679 and #691 (engine tickets 2409 and 2418): the
engine's own screens now take the mouse and taps where their painter
records hit areas, as the engine's glyph painters do. A row or cell under
the pointer takes the focus, a click does what Confirm does, a click on a
value's `◄` or `►` does what Left or Right does, and the wheel scrolls a
long menu. The game shows four of those screens with the engine's
painters: **Options, Key bindings, the profiles list and the layout
picker** (`crates/ui/src/screens/options.rs`, `key_bindings.rs`,
`profile.rs`, `layout_picker.rs`), and the questions Options asks. So
since that move these four answer the mouse, while every screen of the
game's own (the battle map, camp, the world map, dialogue, saves, the
title) doesn't. Nothing needs the mouse: every screen still works from the
keyboard alone.

The pin move took the engine's behaviour for now rather than decide for
Nick; this ticket asks him. The engine has no switch for a game to take
no pointer at all: the game's app hands every event to the engine's run
loop (`shuyi_app::run_app`).

The pin move of 2026-12-13 (`670e4f93` → `c9b95f1a`) passed engine PRs
#902 and #912 (engine tickets 2415 and 2419): the right, middle and side
buttons are keys a keymap binds (`MouseRight`, `MouseMiddle`, `MouseBack`,
`MouseForward`), and a click carries the actions held
(`PointerInput::held`, a shift-click). The Key bindings screen, one of the
four engine screens, already takes a right or middle click into a slot.
That is part of today's partial state too.

## Nick input

**Decision**, with the `ask-nick` skill: options drawn from real games,
plus "describe your own". Show what each looks like where it matters (a
menu row lit under the pointer). The options to start from:

- **A. Keyboard only, everywhere** (as decided in 0015): the mouse does
  nothing on any screen, as in NetHack or the classic Dwarf Fortress.
  Building it takes an engine option for a game to take no pointer (an
  engine ticket, `engine-change` skill), then a small game change.
  Keyboard only also means the Key bindings screen refuses mouse-button
  keys, which needs the same engine switch or a game filter on
  `Key::is_mouse`.
- **B. The mouse on menus, never on the battle map**: every menu answers
  it (the game's own menus too, so they all behave the same), while
  battles stay on the keys.
- **C. The mouse everywhere**, the battle map included (a click on a tile
  does what Confirm does there; the engine's grid maps already can), as
  in Into the Breach on PC. It can also take right-click to cancel and
  shift-click, as PC tactics games do: a keymap line like
  `"Cancel": [..., "MouseRight"]`, no new code.
- **D. Describe your own.**

Say plainly that today (since the pin move) it is only the engine's four
screens, which is neither A, B nor C.

## Scope

**In:**
- Ask Nick (`ask-nick`); record the answer in `docs/design/controls.md`
  (a new subsection under *Rules*) and, if it changes the title's rule,
  `docs/design/title-screen.md`.
- File the build tickets the answer needs (`write-ticket`): for A, the
  engine ticket for the switch (`engine-change`, "ticket and follow-up")
  and the game ticket blocked on it; for B, the game's own menus on the
  engine's pointer (`Menu::point_with_sound`, the `shuyi-input` skill's
  rule 9); for C, B's ticket and one for the battle map. The completion
  notes name the ticket that ends today's four-screen interim.

**Out (do not do):**
- Building any of it here.
- The Playdate, which has no pointer.

## Implementation steps

1. Read `docs/design/controls.md`, `docs/design/title-screen.md` and the
   two engine tickets' notes (`cargo shuyi docs "mouse and taps"`).
2. Run the question with `ask-nick` (several rounds if he wants them).
3. Record the answer and file the build tickets.

## Acceptance criteria

- [ ] `docs/design/controls.md` states which screens answer the mouse,
      in Nick's words.
- [ ] The build tickets the answer needs exist in `tickets/open/`, with
      their `blocked_by` set.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None here (a decision); the build tickets name theirs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
