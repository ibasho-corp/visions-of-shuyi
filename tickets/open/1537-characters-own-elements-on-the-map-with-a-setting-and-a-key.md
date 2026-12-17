---
id: "1537"
title: "Characters' own elements on the map, with a setting and a key"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1440", "1441", "1536"]
blocks: ["1064"] # who resists what is read from the map from Chapter 1
nick_input: none
completed:
---

# 1537 — Characters' own elements on the map, with a setting and a key

## Context

1442 gave named characters an element they resist. 1440 (2026-12-17)
decided with Nick how a player sees it (`docs/design/look-and-feel.md`,
*A character's own element*; `docs/design/controls.md`, *Bindings*):
its mark, small and still, in the character's tile's bottom-left on the
map and beside the element's line in the side panel and unit info (Nick:
"8 B, probably with a toggle in option and keybind to swap between no
mark, only on enemies, or on all units"); a setting off / enemies only /
all units, starting on enemies only (Nick: "9) A, with Vix tut"); the
key `2` / `9` (Nick: "10) A"); on the battle map's toggles line. The
controller's button is 1538's trigger layer.

## Nick input

None: decided by 1440. Verified by tests and `frame-png` pictures.

## Scope

**In:**
- The setting (`crates/ui/src/settings.rs`, saved with the others) and
  its Options row; the toggles line's entry (`screens/battle/glyph.rs`,
  `TogglesView`) with its words in `assets/lang/`.
- A new optional action that cycles it (the `keyboard-input` skill,
  *Adding an action*): `2` / `9` in `assets/data/keymap.ron`, the Key
  bindings screen's row, no pad button here (1538 adds `RT` + `X`).
- `UnitView`'s own element for the scene (1440 left a field for it, or
  add it), filled by the setting; the mark's first frame at the tile's
  bottom-left in the sprite skin (1536's sheet), and a glyph in the
  glyph and Playdate looks.
- The mark beside the element's line in the side panel and unit info
  (the line is 1441's).

**Out (do not do):**
- The pad's trigger layer (1538).
- Vix's lesson about it (1478).

## Implementation steps

Expected size (ADR-0092): about **350 production lines**: the setting
and Options ~80, the action and toggles line ~80, the scene and three
skins ~120, the panel's mark ~70. Comparable: 0445's danger-zone toggle
on the toggles line.

## Acceptance criteria

- [ ] A Harness test: `2` cycles off → enemies only → all units → off,
      read from the scene's units.
- [ ] A test: a new game starts on enemies only.
- [ ] The keymap-matches-design test passes with the new row.
- [ ] `frame-png` pictures of each setting.
- [ ] The GDD part this changes is updated (a new setting and key), or
      none changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Screen and Harness tests; look tests with the skins.

## Completion notes

*(Filled in by the session that completes the ticket.)*
