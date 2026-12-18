---
id: "1538"
title: "A controller trigger layer for the less-used toggles, with a guide while it is held"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1537"]
nick_input: none
completed:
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
- If the keymap can't tell a held trigger from a tap: the engine change
  first (`engine-change`, ask Nick before its ticket and PR).

**Out (do not do):**
- Moving other toggles onto the layer: each is a design call for Nick.
- The Playdate (no triggers; it switches the setting in Options).

## Implementation steps

Expected size (ADR-0092): about **300 production lines**: the hold vs
tap ~100, the guide's view and skin ~150, data ~50. Comparable: 1517's
put-away key and its strip.

## Acceptance criteria

- [ ] A Harness test (pad): `RT` + `X` cycles the elements setting;
      `RT` alone still zooms; `X` alone still toggles the danger zone.
- [ ] A Harness test: the guide shows while `RT` is held, and goes on
      release.
- [ ] The keymap-matches-design test passes with the new pad row.
- [ ] `frame-png` pictures of the guide.
- [ ] The GDD part this changes is updated (the controller's layer).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Harness tests with pad input; a snapshot of the guide's view.

## Completion notes

*(Filled in by the session that completes the ticket.)*
