---
id: "0883"
title: "Decide: whether the game answers the mouse, and what the title says to a click or a tap"
type: design-decision
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0883 — Decide: the mouse, and what the title says to a click or a tap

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

The pin move `702605f1` → `d71b3ed3` passed engine PRs #1087 and #1088
(engine tickets 2430 and 2431). **The mouse cursor now shows more.** On a
screen whose painter records hit areas, the system's cursor no longer
hides after 2 seconds of rest or in fullscreen, and it turns into a hand
over a row. The game's own menus and questions are painted by the
engine's painters (`frames::paint_menu_in` in `crates/ui/src/frames.rs`,
`ask::glyph::paint_in`), so they record hit areas too: on the title's
menu, camp, saves and the battle's menus the hand shows over rows that a
click does nothing on. With no menu or question up, the cursor hides as
before. `Ctx::set_cursor` asks for another shape for one frame, and
`GlyphBuffer::clear_hits` after a painter forgets its hit areas, which
ends the hand and lets the cursor hide. #1088 adds a held press that
repeats, a double click and the sideways wheel (`PointerInput::repeats`,
`double_clicked`, `wheel_x`).

**What each answer costs.**

- **Menus.** The game's own menus take keys at 13 places
  (`handle` or `handle_with_sound`: `battle/mode.rs` 4, `world_map.rs` 3,
  `camp.rs` 2, and `dialogue.rs`, `language_list.rs`, `title.rs` and
  `mod.rs`'s `pick_one` 1 each); none calls the engine's
  `Menu::point_with_sound`. Seven more screens keep lists of their own:
  the shop, Preparations, saves, class change, lead select, Rewind and the
  Guides. That is one or two tickets.
- **The map scrolls near its edge.** At the default 4× zoom the view is
  about 16 × 10 tiles, and it scrolls when the cursor is within 3 tiles of
  an edge (`Camera::MARGIN`). If hovering moved the cursor, only the middle
  10 × 4 tiles would leave the map still under the hand.
- **Touch.** The engine turns a touch into a left click
  (`crates/app/src/pointer.rs`), so a touch-screen laptop gets today's
  mix too: Options answers a tap, the title and the map don't.

**The title is silent to a click or a tap.** `clicked_alone` puts the
prompt back to waiting and shows nothing. That a click doesn't start the
game is the agent's starting rule (`docs/design/title-screen.md`), not
Nick's words. A phone visitor to the web page has no key to press, so they
wait for the download (15 MB before music, `docs/targets.md`) and are then
stuck. itch.io only warns a phone visitor when a page isn't marked Mobile
Friendly; they can still start the game
(<https://itch.io/docs/creators/html5>). On a desktop, a click is a common
first try.

Amended 2026-12-22 (full audit): the costs, C split in two, the wheel and
the title's question ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

**Decision**: two questions, one message each.

### 1. Which screens answer the mouse?

With the `ask-nick` skill: options drawn from real games,
plus "describe your own". Show what each looks like where it matters (a
menu row lit under the pointer). The options to start from:

- **A. Keyboard only, everywhere** (as decided in 0015): the mouse does
  nothing on any screen, as in NetHack or the classic Dwarf Fortress.
  Try it in the game first: `GlyphBuffer::clear_hits` after the engine's
  painters should leave a click, a hover and the wheel nothing to land on,
  and let the cursor hide (check it on all four engine screens, the game's
  menus and its questions; `assert_menus_framed` in
  `crates/ui/src/frames/tests.rs` reads the hit areas and would need
  another way to find a menu's box). Only if that falls short does it need
  an engine change (Nick's OK first, the `engine-change` skill): a switch
  for a game to take no pointer.
  Keyboard only also means the Key bindings screen refuses mouse-button
  keys, which needs the same engine switch or a game filter on
  `Key::is_mouse`.
- **B. The mouse on menus, never on the battle map**: every menu answers
  it (the game's own menus too, so they all behave the same), while
  battles stay on the keys. One or two tickets. The downside: a hand on
  the mouse goes back to the keys in every battle.
- **C. The mouse everywhere**: B, plus the battle map, in one of two ways
  (one more ticket). Either can also take right-click to cancel, as PC
  tactics games do: a keymap line like `"Cancel": [..., "MouseRight"]`, no
  new code.
  - **C1. A click moves the cursor to the tile, a second click there
    confirms**; hovering moves nothing. It takes two clicks, but it can't
    drag the view, and it is the only one that also works by touch (a
    finger has no hover). The engine also reports a double click on one
    hit area (`PointerInput::double_clicked`), if he wants that to
    confirm instead.
  - **C2. Hovering moves the cursor, a click confirms**, as in Into the
    Breach on PC. Faster, but that game's board fits its screen: ours would
    have to scroll only at the very edge for the mouse, a rule of its own.
- **D. Describe your own.**

**Recommended: B now, C1 as a later ticket**, with every screen still
complete from the keyboard. Sub-question if he picks B or C: does the wheel
do anything besides scroll a long menu, such as zoom the battle map (C
only)? 0847 already asks whether it opens the dialogue log.

Say plainly that today (since the pin move) it is only the engine's four
screens, which is neither A, B nor C, and that the game's own menus show a
hand over rows a click does nothing on.

### 2. What does the title answer to a click or a tap?

Show `cargo shuyi frame-png` mockups of the title in the picture look.

- **A. Nothing, as now.** No cost; a phone visitor thinks it is frozen.
- **B. A line says so** (recommended): on a click or a tap the prompt
  brightens and a second line says the game is played with a keyboard or a
  controller. About 60 lines, one text key.
- **C. B, plus a notice before the download** on a device that has only
  touch: a picture and a line to play on a computer or with a controller,
  with the store link once there is one (recommended before the public web
  page, 0901). It needs an engine change (Nick's OK first, the
  `engine-change` skill): the web page shows a game's own notice before it
  loads the game when the device has only a touch pointer.
- **D. A click starts the game**, as in most PC games. It fits only if
  question 1's answer is B or C; a phone visitor would get through the
  menus and then be stuck in the first battle, unless he picks C1.
- **E. Describe your own.**

## Scope

**In:**
- Ask Nick (`ask-nick`); record the answer in `docs/design/controls.md`
  (a new subsection under *Rules*) and, if it changes the title's rule,
  `docs/design/title-screen.md`.
- File the build tickets the answer needs (`write-ticket`): for A, the
  game's ticket, and the engine's for the switch only if `clear_hits` falls
  short and once Nick has said yes to it (`engine-change`); for B, the game's own menus on the
  engine's pointer (`Menu::point_with_sound`, the `shuyi-input` skill's
  rule 9); for C, B's ticket and one for the battle map. For question 2,
  the title's line, and the notice as a ticket of its own once Nick has
  said yes to the engine change. The completion notes name the ticket that
  ends today's four-screen interim.

- GDD part 8 (`assets-private/gdd/`, *Keyboard first, no mouse* and its open
  questions), which says today that this is open: a private pull request with
  its pin file (`content-change`).

**Out (do not do):**
- Building any of it here.
- The Playdate, which has no pointer.
- Real touch play on a phone.
- The map's scroll margin for the keys and the controller: that is 0072's.
  This ticket decides only the mouse's.

## Implementation steps

1. Read `docs/design/controls.md`, `docs/design/title-screen.md` and the
   two engine tickets' notes (`cargo shuyi docs "mouse and taps"`).
2. Run the two questions with `ask-nick` (several rounds if he wants them).
3. Record the answer and file the build tickets.

## Acceptance criteria

- [ ] `docs/design/controls.md` states which screens answer the mouse,
      in Nick's words, and `docs/design/title-screen.md` what the title
      does on a click or a tap.
- [ ] The build tickets the answer needs exist in `tickets/open/`, with
      their `blocked_by` set.
- [ ] GDD part 8 says what was decided, and no longer lists it as open.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None here (a decision); the build tickets name theirs. The title's sits
  beside `a_click_does_not_dismiss_the_prompt` (`crates/ui/tests/it/title.rs`).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
