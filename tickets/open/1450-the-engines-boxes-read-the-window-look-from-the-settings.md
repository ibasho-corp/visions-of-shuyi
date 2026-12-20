---
id: "1450"
title: "The engine's boxes read the window look from the settings"
type: infra
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["engine#3283"]
nick_input: none
completed:
---

# 1450 — The engine's boxes read the window look from the settings

## Context

1381 (with 1433's part, 2026-12-02) framed the engine's boxes (Options,
key bindings, the layout picker, the profile screen, the text box, the
questions, the name boxes, the menus) through engine 3280's hook,
`GameData::panel_look(&self, kind, look)`, in `crates/ui/src/screen.rs`
(`frames::engine_look`). The hook sees no settings, and the frames depend
on *Window look*. So the game keeps a copy of it,
`Shuyi::windows_framed` (a `Cell<bool>`, pictures to start with), and its
skins refresh the copy (`frames::sync`) before each engine screen or
widget they draw: Options', key bindings' and the profile screen's
`paint_framed`, the dialogue text box, the save screens' and the shop's
questions, lead select's name boxes. Every piece is marked
`// engine-friction: engine#3283, moves (game 1450 deletes it)`.

engine#3283 hands the hook the settings. Once the pin passes it, the copy
and the refreshes go.

2026-12-03 (1382): `Shuyi::cursor_at`, the picture look's menu cursor's
place and time, now sits right after `windows_framed` in
`crates/ui/src/screen.rs`. It is not part of engine#3283 (only the game's
skins read it) and stays when the copy goes.

2026-12-20 (1550): `Shuyi::staging`, whether the game is one staged for a
picture of another's screen, was added to `crates/ui/src/screen.rs` near
the marked `windows_framed`. It is not part of engine#3283 (the drifting
effects' skin reads it) and stays when the copy goes.

## Nick input

None.

## Scope

**In:**
- Move the engine pin past engine#3283 (the `engine-change` skill, step
  7, with the `engine-pin` skill's review).
- Implement the engine's new settings-taking hook from `frames::pictures`'
  rule (the PC's skins, *Window look* on pictures); delete
  `Shuyi::windows_framed`, `frames::sync`, the three `paint_framed`
  wrappers (the skins' tables take `glyph::paint::<Shuyi>` again) and
  every `frames::sync(ctx)` call.
- The tests of 1381 that set the copy keep passing with nothing set
  (`frames::tests::the_engines_boxes_take_their_frames_by_kind` reads the
  settings instead).

**Out (do not do):**
- Any change to which frame a box wears.

## Implementation steps

1. Estimate: about 60 production lines removed, 20 added.
2. The pin move, then the hook, then the deletions (grep
   `engine#3283` and `windows_framed`: no hit left).
3. Run the picture-look tests and `frame-png` Options and a dialogue
   line with the bought art in both window looks.

## Acceptance criteria

- [ ] `git grep "engine#3283\|windows_framed\|frames::sync"` finds nothing.
- [ ] Switching *Window look* changes the engine's boxes on the next
      frame with no copy kept (a test through `change_settings`),
      the first launch's layout picker included.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the hook framed by the setting alone.
- Snapshot / integration: the picture-look tests of 1381 unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
