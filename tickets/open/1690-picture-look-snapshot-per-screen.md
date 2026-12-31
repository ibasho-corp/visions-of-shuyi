---
id: "1690"
title: Every screen has one snapshot in the picture look, the look the game ships
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1690 — Every screen has one snapshot in the picture look, the look the game ships

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

The picture look (bought frames, tiles and icons) is the look the game
ships, but the test `Harness` starts without the bought frames and with
key caps off (`embedded_ctx` in `crates/ui/src/harness.rs`). So nearly
every whole-screen snapshot shows line windows on glyph terrain. Ticket
1516 added what a picture-look snapshot needs, and used it for the
title's opening only:

- `with_picture_look(ctx)` (`crates/ui/src/harness.rs`): the `test_auto`
  tileset as map skin, stand-ins for the bought frames (names and sizes,
  never the art), key caps and idle motion.
- `Harness::sprite_snapshot()`: one line per sprite in drawing order
  (layer, picture path, source and destination, clip, opacity, paint).

Only `crates/ui/tests/it/title_cinematic.rs` calls them. No snapshot
shows a framed battle panel, forecast, Preparations, shop or save screen.

What exists already: `crates/ui/src/frames/guard_tests.rs` (1460) checks
on most screens that frames and title plates are whole and don't
overlap. It doesn't see **which** picture is drawn, icons, the hand
cursor or gauges. That is this ticket's gain. `sprite_snapshot()` leaves
text and cell colors out, so text over a frame and wrong colors stay
unseen; don't claim otherwise.

Rules: ADR-0038 (graphics are a skin), ADR-0040 (a snapshot names pictures,
never holds them), ADR-0118 (snapshots of the real content are private).

Amended 2026-12-30 (1770): the AI voices are cut, and 1771 deletes the voices question.
Either order; skip every step and check here that names it.

## Nick input

None. Tests only; nothing the player sees changes.

## Scope

**In:**
- One table-driven test, `every_screen_in_the_picture_look`, in a new
  file `crates/ui/tests/it/picture_look.rs` (declared in `main.rs`): a
  row per screen a player sees, each with one snapshot.
- A check that every screen has a row or a written reason (step 4).

**Out (do not do):**
- Changing any screen or painter. A fault the snapshots show gets its
  own ticket (`write-ticket`); the snapshot records today's picture.
- Text, cell colors, the Playdate's skins, the glyph look.
- The title's opening (1516 covers it) and debug screens
  (`crates/ui/src/debug/`, `story_preview.rs`).
- 1294's table of screens and one-bit skins. Either order works: if
  `crates/ui/src/screens/looks.rs` exists, take the list of screens from
  its `SCREEN_LOOKS` in step 4 instead of scanning the folder.

## Implementation steps

Expected size: about 350 lines of test code, plus the snapshots (which
`cargo xtask pr-size` doesn't count).

1. **Measure first.** Write the test with five rows: title menu, battle
   browsing, forecast, a save screen, Preparations. Start each with
   `Harness::with_layout_and(RIGHT_HANDED, with_picture_look)` (the
   layout picker with `Harness::first_launch_and(with_picture_look)`) and
   reach it with `keys(...)`, as the screen's existing test in
   `crates/ui/tests/it/` does. Note the lines of code a row takes, its
   snapshot's lines and the test's run time.
2. **Keep the map out of all rows but one.** With a battle map behind it,
   a snapshot is hundreds of lines, nearly all ground tiles (1516's map
   shots are 397). Only "battle browsing" keeps the whole output. The
   other rows leave out the lines that draw the ground's sheet
   (`tilesets/test_auto.png`), so the diff shows the windows. Don't cut
   at the `--- backdrop` line instead: only the cinematic's shots and the
   tips' picture have one. The battle paints its map straight into the
   frame, its tiles listed among the windows' sprites.
3. **Add the remaining rows**, one snapshot each, named for the screen:
   - *New game:* mode select, familiarity, voices question, lead select,
     chapter card, dialogue.
   - *Battle:* unit menu, combat stage at a strike, unit info, map menu,
     Guides, a tip, a lesson, level-up, rewind, the battle shop.
   - *Between battles:* results, save prompt, save slots, each tab of
     Preparations, town, world map and its list, camp, class change.
   - *The rest:* options, key bindings, credits, game over, the demo's
     end, profile, language list, layout picker, save import.

   If the first five show that the rows won't fit one PR (rule 10: about
   2,000 counted lines), ship the battle and between-battles rows here,
   and file the others as a new ticket (`write-ticket`). List them in
   step 4 with that ticket's id as the reason.
4. **The check**, `every_screen_has_a_picture_look_row`: list the screen
   modules of `crates/ui/src/screens/` (folder read through
   `CARGO_MANIFEST_DIR`, a `<name>.rs` and its `<name>/` once; leave out
   `mod.rs` and the shared helpers `actions`, `backdrop`, `files`,
   `playdate` and `shop`, the three shops' common flow). The rows of
   Guides, rewind and the battle shop name `battle`; a tip's screen is
   outside the folder (`crates/ui/src/tips/`) and names no module. Each needs a row naming
   it, or an entry in a list of `(module, reason)`. A row or a reason for
   a module that is gone fails too. The message names the module and says
   what to add. Modules, not `impl Screen` lines: options, key bindings
   and the layout picker return the engine's screens and have none.
5. **Public or private.** `Harness` starts New Game on the public test
   chapter, but some tables (names, tips, Guides, items, Preparations'
   stock) come from the private content when it is checked out. A row
   whose sprites come only from the test chapter and the frames uses
   `insta::assert_snapshot!`. A row whose sprites would change with the
   private content, or that names a private file, uses
   `assert_private_snapshot!` (`crates/ui/tests/it/main.rs`) behind
   `trpg_content::bundle::content_tests()`, and lands with the
   `content-change` skill. Prefer changing the row's start so that it is
   public. No public snapshot may name a story map or character.
6. **Prove it works** with two throwaway edits, not committed: give one
   screen another icon, and move the hand cursor by a pixel. Say in the
   Completion notes which snapshots changed.

## Acceptance criteria

- [ ] `every_screen_in_the_picture_look` passes, and each row's snapshot
      holds at least one `ui/` picture or the row says why not (a comment).
- [ ] `every_screen_has_a_picture_look_row` passes, and fails with the
      module's name when a row is removed.
- [ ] Only one snapshot holds a whole battle map.
- [ ] The two edits of step 6 each changed a snapshot (Completion notes),
      with the new test's run time.
- [ ] The ticket changes no game system (no GDD part to update).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: the table above, one snapshot a row.
- Unit: the list's check on a made-up module with no row and no reason.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
