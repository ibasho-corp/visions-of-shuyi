---
id: "1622"
title: "The bench draws what players see: the picture look, and the Playdate's changed rows only"
type: infra
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1622 — The bench draws what players see: the picture look, and the Playdate's changed rows only

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). CI's `bench` job
(`cargo shuyi bench`, `docs/targets.md`) counts each frame's instructions
against each target's budget. Two of its measurements aren't what a player's
device does.

**The Playdate.** `session_on` in `crates/tools/src/game_tools.rs` calls
`onebit::render`, the whole 400 × 240 screen, for every frame. The device
doesn't: `frame` in `crates/playdate/src/pd/entry.rs` draws nothing when the
buffer equals the last one shown, and otherwise calls
`onebit::render_changed`, which redraws only the parts that differ. Ticket
1057 found the device drew 9 of about 1,640 battle frames. A whole redraw is
about 1 million instructions of the 2 million budget (1248), so much of what
the bench counts is work the device never does. CI's costliest frames on
2026-12-20:

| Scenario on the Playdate | Instructions |
| --- | ---: |
| battle-idle | 1,838,539 |
| battle-cursor-sweep | 2,054,630 |
| dialogue-portrait | 2,554,754 |
| battle-attack | 2,835,280 |
| battle-danger-zone | 3,330,749 |
| battle-enemy-turn | 5,142,103 |

The last five are warnings (`KNOWN_OVER` in `.github/workflows/ci.yml`).

**Desktop and web.** The bench builds without the bought art, so
`map_view::has_pictures` is false and every battle scenario paints the old
glyph look. Players see the picture look. On the same battle the audit
measured 852 µs of CPU per frame for glyphs, 1,420 µs for pictures (1.7×)
and 2,770 µs for pictures zoomed out (3.3×). No gate would notice if the
picture look got several times slower. Scaled by those ratios, the new
scenarios should take about 2.4 and 4.7 million instructions, far under the
20 million budget; that is an estimate.

This is a measurement fix. Nothing gets faster for a player.

**Order with other tickets.** 1472 and 1248 read these Playdate numbers, so
this comes first. Best done before 0185, which freezes each known overrun's
value as a cap; if 0185 is done, the list is `bench/known-over.txt` and this
ticket also re-records the values left in it. 1170 later replaces the
device's front end; until then both sides use step 1's helper.

## Nick input

None.

## Scope

**In:**
- One helper that decides what a one-bit frame redraws, used by the device
  and the bench.
- A `--map-skin` start option of the game's tools, and two battle scenarios
  in the picture look on public test tilesets.
- `KNOWN_OVER` and `docs/targets.md` brought up to date.

**Out (do not do):**
- Changing a budget, or making a frame cheaper (1248, 1472, 1620).
- Reading the bought art in the bench: gates never do.
- Letting a scenario name its targets. That is an engine change; if the
  repeated Playdate runs cost too much CI time, say so in the completion
  notes for Nick.

## Implementation steps

Expected size: about 450 lines, half of them tests and docs.

1. **The helper.** In `crates/ui/src/onebit.rs` add a small type or function
   holding the last buffer shown. For the next buffer: none shown yet,
   `render`; equal, draw nothing; else `render_changed`, then
   `clone_from` (since the pin move of 2026-12-24, engine #1055, it copies
   into the last buffer's own memory, so keep that buffer and never
   replace it with a `clone`). It returns whether it drew. It needs a way
   to forget the
   last buffer, as `entry.rs` does when the portrait style changes. Use it
   in `entry.rs` and in `session_on`'s present hook. The compare and the
   copy stay inside the hook, so they are counted as on the device.
2. **Keep the full redraw covered.** The first frame is one. Check with a
   test that a scenario also has a later frame that changes most of the
   screen (`options-menu` opens a screen, `battle-cursor-sweep` scrolls the
   view). If none does, add one to `bench/`.
3. **`--map-skin <name>`** in `OPTIONS`, `Start` and `harness`: set the skin
   with `trpg_ui::map_view::skin_named` and `ctx.set_map_skin`, before the
   `playdate` block, so that the Playdate keeps its own skin. An unknown
   name is an error, handled as `--light`'s is.
4. **A tileset as deep as the real one.** `test_auto` covers every terrain
   of `side_company_ledger` and has unit sheets, but only 4 layers; the
   shipped tileset's main look has about 37. Have `cargo xtask test-tileset`
   (`crates/tools/src/test_auto.rs`; run by hand, its files are committed)
   also write `assets-test/tilesets/test_deep.ron`: `test_auto`'s picture
   and units with its layers repeated to 37, and trees if the format allows them on
   that picture. Give it a `linguist-generated` line in `.gitattributes`,
   as `test_auto.ron` has. Update the tests that list the test tilesets:
   `the_embedded_test_tileset_loads` (`crates/content/src/tileset.rs`) and
   `the_debug_round_goes_through_every_tileset_and_back_to_glyphs`
   (`crates/ui/src/map_view.rs`). The bench's build has the test files: its
   `shuyi-bench` profile keeps debug assertions on.
5. **Two scenarios** in `bench/`, both on `side_company_ledger` with
   `--map-skin test_deep`: `battle-pictures` (about 30 idle frames, then a
   short cursor sweep at 4×) and `battle-pictures-wide` (the same after
   `act("ZoomMap")`). The bench plays every scenario on every target, so on
   the Playdate these repeat its own look, where the zoom does nothing.
   That is why neither plays the enemy's turn: it would add a known overrun
   there. If a sweep still goes over on the Playdate, make it shorter;
   never add a key to `KNOWN_OVER`.
6. **Fail on a fall back to glyphs.** Extend
   `the_bench_scenarios_play_what_they_say`
   (`crates/tools/src/game_tools/tests.rs`): on the color targets both
   scenarios end with sprites of the tileset's picture in the frame, the
   wide one at zoom 2× (the zoom starts at 4×, and `ctx.set_map_skin`
   applies it). Add both to the list in
   `no_bench_frame_parses_a_text_after_the_load`, in the same file.
7. **The numbers.** From the PR's `bench` job, take each key now under its
   budget out of `KNOWN_OVER` with its comment. In `docs/targets.md` renew
   the table, say which look each scenario measures and what the stand-in
   leaves out (the bought pictures' sizes, portraits, framed windows,
   drifting effects), describe the changed-parts drawing where it says each
   frame is drawn "as the Playdate's build draws it", and fix *Over budget*.
   If `battle-cursor-sweep` comes out, say so in the completion notes:
   1472's engine change is still worth making, but not its list step.

## Acceptance criteria

- [ ] `crates/playdate` and the bench call the same helper; neither has its
      own choice between `render` and `render_changed`.
- [ ] `cargo shuyi bench --no-instructions` plays both new scenarios on every
      target, and `cargo shuyi frame-png a.png --battle side_company_ledger
      --map-skin nosuch` fails with an error naming it.
- [ ] The CI table has both new scenarios, under budget on desktop and web.
- [ ] `KNOWN_OVER` names only keys the PR's `bench` job still finds over.
- [ ] No budget in `targets/` changed.
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: over the frames of a scenario, the helper's picture equals a whole
  `render` of each frame; an unchanged buffer draws nothing; after
  forgetting, the next frame is drawn whole.
- Unit: `--map-skin` sets the skin on the color session and leaves the
  Playdate's alone; an unknown name is refused.
- Integration: steps 2 and 6; CI's `bench` job for the counts (Valgrind
  doesn't run on Windows).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
