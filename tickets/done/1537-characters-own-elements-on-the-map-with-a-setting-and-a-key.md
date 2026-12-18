---
id: "1537"
title: "Characters' own elements on the map, with a setting and a key"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["1440", "1441", "1536"]
blocks: ["1064"] # who resists what is read from the map from Chapter 1
nick_input: none
completed: 2026-12-18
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

- [x] A Harness test: `2` cycles off → enemies only → all units → off,
      read from the scene's units.
- [x] A test: a new game starts on enemies only.
- [x] The keymap-matches-design test passes with the new row.
- [x] `frame-png` pictures of each setting.
- [x] The GDD part this changes is updated (a new setting and key), or
      none changes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Screen and Harness tests; look tests with the skins.

## Completion notes

- **The setting**: `OwnElements` (Off, Enemies only, All units) in
  `crates/ui/src/settings.rs`, `ShuyiSettings::own_elements`, saved only
  when not the default (a save from before loads as Enemies only); its
  Options row *Characters' elements* under *Unseen enemies*, on the PC
  and the Playdate.
- **The action**: `Action::OwnElements`, optional, `2` / `9` in the two
  layouts, `[]` in the `pad` and `playdate` tables (1538 adds `RT` + `X`);
  its Key bindings row after *Put away the guide*, as `controls.md` lists
  it. In battle it cycles the setting in any phase, as the zoom key works.
- **The toggles line**: `2 elements: ENEMIES` after the danger zone,
  shown only while the device in use has an input for the action (a pad
  shows none until 1538; noted in 1538's Context).
- **The scene**: `UnitView::own_element`, filled by
  `UnitView::with_own_element` from the setting in the battle screen
  (not in a scene played over the battle, a cinematic or the rewind),
  in the scene's text as `own=<element>`.
- **The skins**: the sprite look draws the mark's first frame, 8 px, in
  the tile's bottom-left corner standing on the HP bar, at every graphics
  tier, dimmed once the unit has acted; the glyph look a 3 px square of
  the mark's colour a pixel over the HP bar; the Playdate the same square
  in the letters' ink.
- **The panel and unit info**: `ElementLineView` replaces 1441's
  `(label, name)` pair, carrying the element; the mark goes a cell after
  the line (right after it where only that fits: `Lightning` in the side
  panel), as a sprite while the windows wear pictures, else a `■` in the
  mark's colour. The Playdate's info page keeps its text line alone.
- Deviation: none from Scope. Measured 215 production lines against the
  ticket's 350 (0.6×).
- Pictures: the private repository's `pictures/pr/1537/` (each setting in
  the picture and glyph looks, the toggles line, the panel).
- 1168's Context gained a dated line for the new `impl Named`.

GDD: Part 5 (status), Part 7 (*A character's own element*) and Part 8
(optional keys, toggles row, Options rows) updated, private pull request
on branch `t1537-characters-own-elements`.

### For the Act 1 playtest (1064)

- *The agent's starting rule*: "enemies only" means every side hostile to
  the player's army, a beast's too (not green allies or neutrals).
- *The agent's starting rule*: on the map the mark stands on the HP bar
  in the bottom-left corner (the bar stays whole); in the glyph and
  Playdate looks it is the same small square as a hit's mark, in the
  other corner.
- *The agent's starting rule*: the side panel and unit info show the mark
  whatever the setting (the setting is about the map).
- *The agent's starting rule*: the key works in any phase, as Zoom does,
  and makes no sound or message: the marks changing and the toggles line
  are the answer.
