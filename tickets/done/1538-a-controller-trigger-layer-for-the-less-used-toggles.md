---
id: "1538"
title: "A controller trigger layer for the less-used toggles, with a guide while it is held"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["1537"]
nick_input: none
completed: 2026-12-19
---

# 1538 — A controller trigger layer for the less-used toggles

## Context

1440 (2026-12-17), Nick, asked which button should switch the
characters' elements on the map: "actually why aren't we embracing the
action menus other games use for toggles? like hold RT and press a face
button type stuff? we should do that for less used toggles. zoom and
danger zone can prob keep their binds but this one is probably less
used"; then the right trigger ("11) A") and a guide while it is held
("12) A"). The rules are in `docs/design/controls.md`, *The trigger
layer*: hold `RT`, and the face buttons do the layer's toggles while it
is held; a tap of `RT` still zooms the map; a small guide names each
face button after a short hold. Its first toggle is 1537's characters'
elements, on `X` (`RT` + `X`).

The engine's keymap already binds two buttons pressed together
(`ButtonChord::pair`, the Playdate's `B` + left); whether a held trigger
can be a chord's first button while its own tap still zooms is the
first thing to check.

**2026-12-19, the pin move `c53056cb` → `702605f1`:** it can. Engine
#1054 (engine ticket 2428), made for this ticket, is in the pin: list
`RightTrigger` in the keymap file's `layer_buttons` (`KeymapDef::
layer_buttons`), bind `"RightTrigger+West"`, and the trigger held as long
as the player likes gives its chords' partners their second meaning,
while a tap alone gives its own action (zoom) on release. The guide reads
`InputState::held_layer` (the button held and for how long) and
`Keymap::chords_with` (its chords and their partners). The engine's
`shuyi-input` skill and the book's `actions.md` show it. Use these; write
no hold-or-tap timing of the game's own.

**2026-12-18, ticket 1537:** the action is `Action::OwnElements`, with
`[]` in `keymap.ron`'s `pad` table (and the keymap test's). The battle's
toggles line shows its hint (`elements: ENEMIES`) only while the device
in use has an input for it (`Keymap::has_input`), so a pad shows none
today: binding `RT` + `X` brings it back on a pad, and the controller
help-bar tests and snapshots (`it/controller.rs`) change with it.

## Nick input

None: decided by 1440. Verified by tests and `frame-png` pictures.

## Scope

**In:**
- `RT` held + a face button as the layer: the elements toggle on `X`;
  `RT` tapped and released alone still zooms. In `assets/data/keymap.ron`'s
  `pad` (and the Key bindings screen's button rows, rebindable).
- The guide while `RT` is held (a short hold first, *tunable*): a view
  and its skin (ADR-0054), its words in `assets/lang/`.
- ~~If the keymap can't tell a held trigger from a tap: the engine change
  first.~~ Done by the pin move of 2026-12-19: the engine's layer buttons
  (engine #1054) tell them apart.

**Out (do not do):**
- Moving other toggles onto the layer: each is a design call for Nick.
- The Playdate (no triggers; it switches the setting in Options).

## Implementation steps

Expected size (ADR-0092): about **300 production lines**: the hold vs
tap ~100, the guide's view and skin ~150, data ~50. Comparable: 1517's
put-away key and its strip.

## Acceptance criteria

- [x] A Harness test (pad): `RT` + `X` cycles the elements setting;
      `RT` alone still zooms; `X` alone still toggles the danger zone.
- [x] A Harness test: the guide shows while `RT` is held, and goes on
      release.
- [x] The keymap-matches-design test passes with the new pad row.
- [x] `frame-png` pictures of the guide.
- [x] The GDD part this changes is updated (the controller's layer).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Harness tests with pad input; a snapshot of the guide's view.

## Completion notes

- **The engine first**: engine ticket 2428 (ibasho-corp/shuyi-engine#1054)
  added *layer buttons*: a button named in the keymap file's
  `layer_buttons` waits until it is let go however long it is held, so
  its chords fire whenever a partner is pressed in the hold, and tapped
  alone it gives its own action on release. Before it, the trigger gave
  its own action (zoom) after the 80 ms chord window, and `X` pressed
  after that switched the danger zone. Nick moved the pin (#1083).
- **Keymap** (`assets/data/keymap.ron`): `OwnElements` on
  `RightTrigger+West` in `pad`, and `layer_buttons: ["RightTrigger"]`.
  The Key bindings screen's row shows the chord and stays rebindable
  (its snapshots updated: `X+RT`, the engine's fixed order).
- **Zoom on release**: a tap of `RT` now zooms when it is let go, not
  as it goes down (the cost of telling a tap from a hold).
- **The hold** (`screens/battle/layer.rs`, `LayerHold`): the battle
  follows the layer button from the frame's pressed and released buttons
  and the keymap's `is_layer_button`, so no button is named in code. It
  ends on release, on a resume, and when a screen goes over the battle.
  The engine's `InputState::held_layer` answers the same, but screens
  get a `FrameInput`, which doesn't carry it (engine friction, below).
- **The guide** (`LayerGuideView`, painted by the battle's glyph skin,
  so in both looks): after `GUIDE_DELAY_S` (0.3 s, tunable) a small box
  at the map's bottom left, above the help bar: `RT held`, then a row
  per chord of the held button, its partner in a key span and the
  action's Key bindings name (`X Characters' elements`), each button
  named as the pad in use names it (`R2` / `□`, `ZR` / `Y`). Off a pad,
  none. Words: `battle.layer.title` in `assets/lang/en/ui.ron`.
- **The toggles row** on a pad now shows `RT+X elements: ENEMIES`: the
  hint names the layer button first (`layer::keys`), where the engine's
  chord name would read `X+RT`; its three texts take `{keys}` instead of
  `{OwnElements}`.
- **Harness**: `pad_down` / `pad_up` hold a button across frames.
- **Pictures**: `pictures/pr/1538/guide-picture-look.png` in the private
  repository (ibasho-corp/visions-of-shuyi-assets#79, landed by this
  PR's merge), `frame-png` of `--battle ch01` with the bought art,
  cropped to the guide and the help bar. `frame-png` can't keep a button
  held, so it was taken from a local build whose guide showed without
  the hold (not committed).
- Engine friction: estimate 300, measured in the PR body. Signals: one
  workaround (the hold followed from the frame's buttons, since
  `FrameInput` has no `held_layer`) and the chord name's order; both
  are small, and an engine ticket for them waits on Nick's OK.

GDD: no system change in this ticket: Part 8 (*The trigger layer*)
already describes it as built (written with 1440's decision).

### For the Act 1 playtest (1064)

- *The agent's starting rule*: the guide shows after 0.3 s of holding the
  trigger (tunable, `GUIDE_DELAY_S`), so a tap to zoom never flashes it.
- *The agent's starting rule*: the guide is a small box at the map's
  bottom left, just above the toggles row, titled `RT held`, each row a
  button and the toggle's name (not its current setting, which the
  toggles row shows).
- *The agent's starting rule*: a tap of the trigger zooms when it is let
  go, not as it is pressed.
