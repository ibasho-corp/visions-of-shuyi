---
id: "0266"
title: "The debug hint and the debug tools name their keys in key caps"
type: bug
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 0266 — The debug hint and the debug tools name their keys in key caps

## Context

Nick, 2026-12-14, watching the title's opening cinematic: "the button
helper text like F2 Debug doesn't use our new keyboard control font /
icons".

`docs/design/look-and-feel.md`, *Key names in hints* (0250): **every**
key name is a key cap, in both looks; `F2` is its own example of a
longer name in one cap. 0254 and 0257 turned caps on in every hint but
left the debug tools out by their own scope ("plain, as the engine
leaves them"; the engine's key caps, engine 2347, left them plain too).
That was an agent's scope cut, not Nick's: the hint shows on screens he
plays (debug builds are how he plays), over the title, its cinematic and
the battle.

Where the plain text comes from:

- `crates/ui/src/screens/mod.rs`: `debug_hint` is the engine's
  `shuyi_ui::debug::hint` (a `String`, `F2 debug`), and
  `paint_debug_hint` is the engine's `shuyi_ui::debug::glyph::paint_hint`,
  which prints it as plain cells. Views holding it as `Option<String>`:
  the title (`screens/title/view.rs`), the battle (`screens/battle/view.rs`
  and its `guides`, `rewind`, `shop` views), the shop (`screens/shop.rs`);
  painted by `screens/title/glyph.rs`, `screens/title/playdate.rs`,
  `screens/battle/glyph.rs`.
- The game's debug screens build their help with the plain
  `help_line(...)` and `key_name(...)`: `crates/ui/src/debug/cinematic.rs`,
  `portrait_viewer.rs`, `scene_preview.rs`, `sprite_test.rs`.
- The engine's own debug screens (the menu F2 opens), if they print key
  names plain.

## Nick input

None. The design already says every key name is a cap; the debug tools
take the same caps as the rest.

## Scope

**In:**
- The debug hint as styled text with its key in a key-cap span
  (`StyledText`, as `widgets::help::key_styled` makes one), and the
  views' `debug_hint` fields as `Option<StyledText>`, so a plain string
  can't come back without a compiler error.
- Painting it right-aligned with caps on every skin that shows it (the
  Playdate's one-bit skin shows no caps, 0256: plain there, as its other
  hints).
- The game's debug screens' help lines in caps (`help_line_styled`,
  `action_key`).
- ~~The engine's side~~: done by engine 3299 (engine PR #982), in the
  pin since the pin move of 2026-12-15: `shuyi_ui::debug::hint` returns
  `Option<StyledText>` with its key in a key span, `paint_hint` takes
  `&StyledText` and draws caps, and the engine's debug screens' help is
  styled. That pin move kept the game's hint plain: `debug_hint` in
  `crates/ui/src/screens/mod.rs` takes `.plain()` and `paint_debug_hint`
  wraps the `&str` back into a `StyledText`. This ticket deletes both
  shims and passes the engine's styled hint through.

**Out (do not do):**
- Rewording any hint; the debug menu's items.
- Controller buttons in hints (0255) and the Playdate's button names
  (0256).
- 1412's move of the help bars to the engine's styled help (it changes
  no look; if it is done first, use what it moved).
- The opening's map tiles (0884) and portrait frames (0885).

## Implementation steps

1. Estimate the lines first (ADR-0092): about 60 to 100 in the game
   (the field's type in five views, the painter, four debug screens).
2. Make `debug_hint` return `Option<StyledText>`, its key a key span from
   the Debug action's key (`HelpKeys`, never a literal `F2`; the
   `keyboard-input` skill).
3. Paint it with the styled printer the help lines use
   (`print_styled`), right-aligned one cell in, skipping when the cells
   hold text, as `paint_hint` does.
4. Switch the debug screens' help to `help_line_styled`.
5. File the engine ticket (after Nick's OK) for the engine's half, or
   do it now if he has given it.

## Acceptance criteria

- [x] On the title (menu and cinematic) and the battle, with debug tools
      on, the hint's key is a cap: a test reads the view's `debug_hint`
      spans (the key span holds the Debug action's key name) and a look
      test finds the cap's sprite or cells where the key is.
- [x] Rebinding Debug changes the cap's name (a test).
- [x] The debug cinematic viewer, portrait viewer, scene preview and
      sprite test show their keys in caps (view tests on their help's
      spans).
- [x] `grep -rn "debug_hint: Option<String>" crates/` finds nothing.
- [x] A `cargo shuyi frame-png` of the title's cinematic with debug
      tools on, cropped to the hint, in the PR.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the hint's spans; a rebound Debug key; each debug screen's help
  spans.
- Snapshot / integration: snapshots with the hint re-blessed only in
  the key cells' colours (as 0254's were); say how many in the
  Completion notes.

## Completion notes

- `screens::debug_hint` is the engine's `shuyi_ui::debug::hint`, now
  `Option<StyledText>`: the Debug key's name in a key span (a key span
  with a controller in use too: the Debug key is keyboard-only), the
  words unchanged. `screens::paint_debug_hint` is the engine's
  `paint_hint`, which measures the hint with the buffer's widths (a
  cap's extra cells counted) and prints it styled, right-aligned one
  cell in, still skipping when the cells hold text. On the Playdate's
  one-bit look the frame has no caps (0256), so it reads as plain text
  there without a special case.
- The five views' `debug_hint` fields are `Option<StyledText>`; the
  battle's room for the info hint (1307) measures the hint's real width.
- The game's debug screens (cinematic viewer, portrait viewer, scene
  preview, sprite test) build their help with `help_line_styled` /
  `key_pair` / `action_key` and print it styled; the scene preview's
  view holds `StyledText`.
- **Engine side (Nick's OK, 2026-12-15):** engine#3299 written and done
  in ibasho-corp/shuyi-engine#982: the engine's `hint` and `paint_hint`
  styled, and its debug menu, "Debug view" and scene camera help in key
  spans. This branch first built and painted the styled hint itself,
  marked for a follow-up (1519) to delete; then the pin moved past
  engine#3299 on `main` (#1061, which kept the game plain with two
  shims), so the merge of `main` deleted both the game's copy and the
  shims and calls the engine's functions, and 1519 was never needed (it
  is not filed; engine#3299's notes name it). The engine PR also
  amends engine#3202 (the sprite test's coming engine screen) to build
  its help in key spans; 1212's Context has the dated line.
- Deviation: the debug screens other than the scene preview have no
  view, so their tests read a `help(ctx)` function's spans instead.
- Snapshots: 11 game snapshots (the portrait viewer, the debug
  cinematic's seven shots, the sprite test, the title prompt, the
  key-caps battle bar) and 9 private ones (the title cinematic's shots,
  ibasho-corp/visions-of-shuyi-assets#67) re-blessed only in the key
  cells' colours; the key-caps battle snapshot also gains the hint's cap
  (`F2  debug` and its box).
- Picture: `docs/screenshots/0266-debug-hint-cap.png`, `cargo shuyi
  frame-png --wait 31` (the title cinematic over its turn-one shot,
  debug tools on), cropped to the hint.

Engine friction: estimate 90 production lines (the ticket's 60 to 100:
five views' field, a painter, four debug screens), measured 83 added
before the pin reached engine#3299 (0.9x); after it, the game's copy is
gone and the hint is the engine's; signals: workaround no (deleted when
the pin reached engine#3299, ibasho-corp/shuyi-engine#982), third copy
no, budget no.

PR size: 521 changed lines (`cargo xtask pr-size`).

GDD: no system change

### For the Act 1 playtest (1064)

Nothing for the playtest: a debug-tools hint's look, no gameplay rule.
