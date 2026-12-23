---
id: "1077"
title: "One-bit skins: lists scroll by the engine's rule, one menu text and the window box on the engine's panel"
type: infra
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1077 — One-bit skins scroll by the engine's rule

## Context

From the retro of the last 50 PRs (2026-10-22). The Playdate's battle
skin (1038, #392) landed three days after 1160 (#363) moved the game's
13 hand-written list cursors and 6 scroll windows onto the engine's
`ListCursor` and `Scroll`, and 1165 (#370) moved the PC skins onto the
engine's drawing helpers. The one-bit skins (1045's and 1038's) missed
both:

1. **A fourth scroll rule.** `pd::first_shown`
   (`crates/ui/src/screens/playdate.rs`) keeps the focus in the middle
   as `focus - room / 2`; the engine's `Scroll::Centered` is `focus -
   (rows - 1) / 2`. With an even window (the Options and Key bindings
   skins show 12 rows) the two differ by a row. 1160 kept it because it
   "rounds the other way", but the middle rule is one of *the agent's
   starting rules* (`docs/design/playdate.md`, 1045's rules) that says nothing
   about rounding: nobody decided the difference. Its users: the
   battle's one-bit menus (`shown` in `screens/battle/playdate.rs`, when
   a menu has no window of its own), the battle's one-bit shop list
   (`screens/battle/playdate/shop.rs`), `options/playdate.rs`,
   `key_bindings/playdate.rs`.
2. **Two copies of a menu item's text**: `item_text`
   (`screens/battle/playdate.rs`) and `menu_text`
   (`screens/playdate.rs`) are the same function.
3. **The window box copies the engine's panel.** `pd::window` fills a
   rectangle, draws a double box and prints a title two cells in: the
   engine's `GlyphBuffer::panel` with `PanelLook::new(BoxStyle::Double,
   …)`.

The larger part, the one-bit skins of the engine's own screens moving
into the engine, is 1184 (after engine#2371); this ticket is what the
game can tidy now.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the battle notes' part (the view
carries the texts, each skin wraps them, `unwrap_notes` goes) is 1410's
alone; both tickets listed it. This is a tidy-up, so it no longer blocks
the Act 1 playtest; 1184 still waits for it.

## Nick input

None. The one visible change (an even scrolled list's window one row
off from today) is in one of *the agent's starting rules*; list it in the
Completion notes for the Act 1 playtest's checklist (1064). Verified by
the snapshots.

## Scope

**In:**
- `pd::first_shown` goes: the one-bit skins ask the engine for the
  window: `ListCursor::new(len).scrolling(Scroll::Centered).at(focus)`, then
  `.window(room)`, whose `start` is the first row (the engine's public
  `window_for` takes each row's height, more than these lists need). No
  focus counts as row 0, as now. Where the logic already knows the rows
  (a menu built with `Menu::showing`), the skin reads `first_shown` from
  the view as it does now.
- One menu item text function, in `screens/playdate.rs`, used by both.
- `pd::window` on `GlyphBuffer::panel`, with `PanelLook::new(BoxStyle::Double,
  ink.text, ink.inside).with_border(ink.frame)` (the shape 1238 gave the PC
  skins' boxes, without their picture frame), `None` for an empty title, if
  its title sits where `window` puts it (two cells in, a space either side,
  cut to fit: the snapshots say); otherwise leave `window` and say why in the Completion notes.
- The one-bit skins 1039 made, `forecast.rs`, `info.rs`, `progress.rs`
  and `rewind.rs` in `screens/battle/playdate/`, are swept the same way if
  they carry any of the above.
- Snapshot changes, reviewed.

**Out (do not do):**
- The battle notes' wrapping and `unwrap_notes` (1410; either order).
- Moving one-bit skins into the engine (1184).
- The yes/no prompts and the PC skins' leftovers (1185).
- The two other functions named `first_shown`, which are not this rule:
  `screens/battle/glyph/rewind.rs`'s windows blocks of different heights
  (the one-bit rewind uses it too), and `screens/shop.rs`'s only reads its
  cursor.
- Changing the PC look.

## Implementation steps

1. **Read** `screens/battle/playdate.rs` (`shown`, `item_text`,
   `paint_menu`), `screens/battle/playdate/shop.rs`,
   `screens/playdate.rs` (`first_shown`, `menu_text`, `window`), and the
   engine's `widgets/list.rs` (`ListCursor`, `Scroll`) and
   `frame/draw.rs` (`panel`, `PanelLook`).
2. **Scroll**: replace each `pd::first_shown` call (the battle's menus and
   shop, Options, Key bindings); delete it and its tests; update the
   snapshots that move by a row.
3. **Menu text** and **window** as in Scope.
4. Run the PC and Playdate snapshot tests; review every changed
   snapshot (the PC ones should not change).

Expected size: about 30 production lines changed, net fewer (about 30
removed).

## Acceptance criteria

- [ ] `grep -n "fn first_shown" crates/ui/src/screens/playdate.rs` finds
      nothing, and no skin calls `pd::first_shown`.
- [ ] No PC snapshot changes.
- [ ] One function gives a one-bit menu item's text.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the window rule at an even and an odd room.
- Snapshot: the one-bit Options, Key bindings, battle menu and shop snapshots
  (reviewed).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
