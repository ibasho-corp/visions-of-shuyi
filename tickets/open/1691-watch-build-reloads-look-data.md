---
id: "1691"
title: "The watch build reloads every look table while the game runs, with the battle's feel numbers in a data file"
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1687"]
nick_input: none
completed:
---

# 1691 — The watch build reloads every look table while the game runs, with the battle's feel numbers in a data file

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`cargo shuyi run --watch` runs a debug build that reads the game's files
from disk (ADR-0124). When one changes, `HotContent`
(`crates/ui/src/hot.rs`) loads the whole content again, but only for a
theme palette or a `.dlg` file (`reloads`), and it keeps only the
palettes, the dialogue and its stand-ins (`take`). An effect, a
light, a portrait crop, a tileset or a line of screen text needs a restart
and a walk back to the same moment.

The numbers that make a hit feel right (shake, flash, bounce) are worse
off: they are Rust constants, so each try is a rebuild too. Settling the
range tint alone took three tickets and three PRs (0923, 1319, 1343).

1687 comes first: it settles how development builds read the files and
the bought art from disk. Read its Completion notes before starting.

Rules: ADR-0004 and ADR-0124 decision 4 (rules data never changes under a
running game), ADR-0038 (graphics are a skin).

## Nick input

None. Every value stays as it is today. Choosing new ones is a later
tuning session with him (`work-ticket`'s `references/live-tuning.md`).

## Scope

**In:**
- Part 1: every look table reloads; a changed rules table says that it
  needs a restart.
- Part 2, in a second commit: `assets/data/feel.ron`, with the battle
  numbers judged by eye.
- A dated amendment of ADR-0124, and `live-tuning.md`'s list of what
  reloads.

**Out (do not do):**
- New values for any number, or a tuning menu.
- Reloading maps, battles, classes, items or anything else the rules or
  a replay read.
- Layout sizes, numbers of screens outside battle, and sounds if their
  reload is awkward (step 1).
- 1270 (a `read_folder` that leaves files out). Either order works.

If the two parts don't fit one PR, ship part 1 and file part 2 with
`write-ticket`, `blocked_by` this one.

## Implementation steps

Expected size: about 350 lines for part 1 and 500 for part 2, tests
included.

**Part 1: look tables**

1. In `crates/content/src/tables.rs`, give each row of `tables!` a mark
   the macro requires, so a new table has to choose:
   - `look`: `palette`, `themes`, `dialogue`, `stand_ins`, `images`,
     `tilesets`, `lighting`, `battle_lights`, `effects`, `battlers`,
     `portraits`, `title`, `frames`, `cinematics`, `openings`, `lang`,
     `names`, `tips`, `credits`, `guide_pictures`.
   - `rules` (kept until a restart): all the others, with `terrain`
     (rules and looks in one table), `lessons` (a battle holds its
     progress), `keymap` and `font`.
   - `audio` and `ambience`: `look` if the players take a changed table
     without trouble, else `rules`, with the reason in a comment.
2. The macro also writes `Content::take_look(&mut self, new: Content) ->
   Vec<&'static str>`: it moves the `look` tables of `new` into `self`
   and returns the names of the `rules` tables that differ from
   `self`'s (`Content` is `PartialEq`). The fixture table list in that
   file's tests gets the marks too.
3. `HotContent::reloaded` loads on any changed file and calls it. Keep
   what `take` does for the palette in use. Delete `reloads`.
4. For the names returned, note one line a table under an id of its own
   (`ctx.note_reload("rules", &Reload::Failed(...))`, which draws the
   lines over the frame), such as `items: changed on disk; restart to see
   it`; with no names, note `Reload::Reloaded` under that id, which clears
   them. So changing the file back clears the line, since the comparison
   is with what the game runs. The `Harness` and the Playdate
   change a few tables after loading (`new_game`, `tips`, `keymap`):
   check that an untouched rules table is never reported, and compare
   with the tables as loaded if it is.
5. The map skin holds a copy of its tileset. When it has a
   `tileset_id()`, build it again: `skin_named(&content, id)` (or
   `default_skin` if the tileset is gone), then `with_marks` with the
   settings' threat arrows and range style, as the settings change in
   `crates/ui/src/screen.rs` does, then `at_zoom` with the zoom it had.
6. A look id can now vanish while something still names it. Search the
   screens for lookups that would panic (`content.<table>[id]`, or a
   `get` with `expect`) and make them draw what a missing picture draws.
   Most already use `get`; the debug portrait viewer
   (`crates/ui/src/debug/portrait_viewer.rs`) indexes `portraits[id]`.
7. Pictures: the engine already uploads a changed picture again
   (engine 2242, `crates/app/src/pictures.rs` there), through the
   game's own file function, which reads the folders on disk. Check by hand that a changed PNG of
   `assets/` shows, and one of the bought art when 1687's option is on.
   If the art's folder isn't watched, add it to the folders the app
   reads (`folders_on_disk` in `crates/app/src/main.rs`).
8. What a screen copied when it opened (a scene, a cinematic, a battle's
   light) shows at its next opening. Say so in the ADR and
   `live-tuning.md`; don't chase it.

**Part 2: `feel.ron`**

9. Add `assets/data/feel.ron` and `crates/content/src/feel.rs`, loaded
   like `lighting.ron`, as a `look` row. `Content` is `Eq`, so the fields
   are whole numbers (milliseconds, percent, 0 to 255), each with a
   comment on what it changes:

   | Today's constant | Value | File under `crates/ui/src/` |
   | --- | --- | --- |
   | `SHAKE_S`, `SHAKE_STEP_S` | 300, 40 ms | `screens/battle/stage/motion.rs` |
   | `CRITICAL_SHAKE` | 200 % | same |
   | `FLASH_S`, `CRITICAL_FLASH_S`, `VEIL_S` | 100, 200, 70 ms | same |
   | `REACTION_MS` | 1200 ms | `screens/battle/playback/reacted.rs` |
   | `TERRAIN_FLASH_S` | 400 ms | `screens/battle/effects.rs` |
   | `BOUNCE_MS` | 375 ms | `map_view/sprite/units.rs` |
   | `RIPPLE_EVERY_MS`, `ECHO_MS` | 3600, 450 ms | `map_view/sprite/states.rs` |
   | `ECHO_OPACITY`, `RIPPLE_LIGHT` | 160, 90 of 255 | same |
   | `GROUND_BLEND` | 35 % | `map_view/states.rs` |
   | `SPRITE_RANGE_STRENGTH` | 150 % | `map_view/skin.rs` |

   The loader refuses a zero length, a step longer than the shake, a
   blend over 100 % and an unknown field, each with its line.
10. Pass the numbers from `ctx.game.content.feel` to the functions that
    used the constants (`struck`, `veil`, `shows`, `effect_mark`,
    `with_marks`, ...) and delete the constants, with those made from
    them (`REACTION_S`, `TURN_MS`). `grep -rnw <name> crates/` finds
    every caller. The title's cinematic shots
    (`crates/ui/src/cinematic.rs`) and the Playdate's stage share these
    painters: they read the same file and look the same as today.

## Acceptance criteria

- [ ] Under `cargo shuyi run --watch`, a changed light, effect, tileset
      crop, line of `lang/en/ui.ron` and `feel.ron` number each show
      without a restart (by hand; say so in the Completion notes).
- [ ] A changed rules file shows the restart line and changes nothing in
      the running battle.
- [ ] A new row in `tables!` without a mark doesn't compile.
- [ ] No existing snapshot changes, and none of the table's constants is
      left in `crates/ui/src/`.
- [ ] ADR-0124 is amended and `live-tuning.md` says what reloads.
- [ ] The ticket changes no game system (no GDD part to update).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `take_look` on the fixture tables (looks taken, a changed rules
  table named and kept); `feel.ron` equals the values above; each bad
  value is reported with its file and line.
- Integration, in `crates/ui/tests/it/hot_reload.rs`, with
  `Harness::change_file`: a light, an effect, a line of screen text and
  a tileset (at a zoom other than the default) each show on the next
  frame; a changed rules file leaves a running battle's state hash
  unchanged and notes the restart; changing it back clears the note; a
  changed shake length changes the next strike's pose. The test
  `the_palettes_and_the_scenes_reload_and_nothing_else` is replaced by
  these.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
