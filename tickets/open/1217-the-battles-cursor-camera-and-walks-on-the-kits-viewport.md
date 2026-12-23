---
id: "1217"
title: "The battle's cursor, camera and walks on the kit's Viewport and walk helpers, and one UnitView gait helper"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3206"]
nick_input: none
completed:
---

# 1217 — The battle's cursor, camera and walks on the kit's Viewport

## Context

Found by the game/engine boundary audit of 2026-11-03. The battle
screen wires the tactics kit's `Cursor` and `Camera` together by hand,
and five places re-derive walk progress from `walk::steps`:

- `BattleScreen` (`crates/ui/src/screens/battle/mod.rs`) keeps `camera`,
  `view` and `cursor` as three fields, with `follow`, `camera_in` and the
  free `fit_camera`, step-then-follow in `move_cursor`, jump-then-follow
  in `cycle` and elsewhere (`grep -n "cursor.jump"`), and `cycle`'s reading-order search. `cursor::dir` (`battle/cursor.rs`)
  matches the cursor actions onto `Dir`, which `Action::ui` already maps
  (`crates/content/src/keymap.rs`).
- `mode.rs`: `walk_steps`, `walk_done`, `walk_pos` and `Mode::entered`;
  `ai_phase.rs`: `AiAction`'s `steps_at`, `entered` and `walker_pos`;
  `flight.rs`: `Flight::views`; `cinematic/action.rs`: `walk_on`.
- Three hand copies of a `Gait`'s facing, frame and offset onto a
  `UnitView`: the free `animate` (`mod.rs`), `Flight::views`, `walk_on`.

Both `entered` methods return **the tiles entered**, the slice
`path[was + 1..=now]`, since 1334: each tile a unit enters gets its small
touch on the map. `tiles_entered` is only that slice's length.

Engine 3206
([link](https://github.com/ibasho-corp/shuyi-engine/blob/main/tickets/open/3206-a-grid-viewport-reading-order-cycling-and-walk-progress.md))
adds `grid::Viewport`, `grid::cycle`, `walk::{tile_at, arrived,
entered}` and `UiAction::dir`. The engine's `MapUnit` has no facing, so
the gait helper stays here.

**Needs an engine change (Nick's OK first, the `engine-change` skill).**
engine#3206 plans `entered(len, from_tiles, to_tiles) -> usize`, a count.
It should be given the path and return the slice of tiles entered, whose
length is the count. This ticket can go ahead without that
change (see Scope).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the walk helpers must keep giving the tiles, not only how many; and how
the scroll looks is out of scope, with its next step under *Out* and in
step 7.

## Nick input

None. Behavior is unchanged; the battle, AI-phase, flight and
cinematic tests are the check.

## Scope

**In:**
- `BattleScreen` holds one `Viewport` for `camera`, `view` and
  `cursor`; `follow`, `camera_in` and `fit_camera` go;
  `move_cursor`, `cycle`, the jump-then-follow pairs and `refit`'s
  camera half call it. `refit` keeps `player_view` and the AI pan
  (`followed` gives the pan's end camera, as in `apply_ai`).
- `cycle` calls `grid::cycle(&self.ready_units(), ..)`; `ready_units`
  stays (which units are ready is this game's).
- `cursor::dir` goes: `move_cursor` uses `action.ui().and_then(UiAction::dir)`;
  `battle/cursor.rs` keeps its re-exports.
- `mode.rs`, `ai_phase.rs`, `flight.rs` and `cinematic/action.rs` use
  `tile_at`, `arrived` and `entered`. `Mode::entered` and
  `AiAction::entered` keep returning `&[Pos]`. If the engine's `entered`
  still gives only a count, each works out the first tile entered with
  one `walk::steps` call. Each keeps its own clock rules:
  Moving's hold skip, the AI's played-out guard and `walk_start`, the
  cinematic's milliseconds and its arrival filter.
- `UnitView::with_gait(self, Gait) -> Self`
  (`crates/ui/src/map_view/scene.rs`) for the three gait copies.

**Out (do not do):**
- The AI pan's lerp (`AiAction::camera`).
- `map_view/place.rs`'s `centred_on`, a one-off picture.
- Any change to walk speeds, pacing or what the camera shows.
- **How the scroll looks.** The camera's origin is a whole tile, so at
  4× zoom (a new player's) the map jumps 64 pixels at a time, for the
  cursor and for the enemy turn's pan alike. That stays as it is here;
  whether it glides is Nick's decision, filed in step 7. To keep that
  door open, let the rules, the cursor and the input read the
  `Viewport`'s position in one place and the drawing in another, but only
  where that costs no extra code.

1228, 1230 and 1233 are done: build on them, and update the
`screens/battle/{cursor,path,walk}.rs` row of `docs/engine/boundary.md`,
which says the cursor, camera and walks move with 1217.

**1417** (the AI's playback on the engine's `MovePlayback`) waits for this
ticket and then replaces what is left of `AiAction`'s walk: change
`ai_phase.rs` as above and no further.

**Either order with 1661 and 1684** (the cursor and camera go back, or go to
what happened): both add jumps and follows in `mod.rs`. If one is done, move
its calls onto the `Viewport` too and keep its tests unchanged; if not,
nothing to do.

## Implementation steps

1. Move the pin past engine 3206's merge (`engine-change` §7, the
   `engine-pin` skill), unless an open `engine-pin` PR has done so.
2. Replace the three fields with a `Viewport` in `BattleScreen::new`,
   then each site above. `BattleScreen::cursor()` and
   `camera()` read the viewport's.
3. Move `cycle` and `move_cursor`; delete `cursor::dir` and its test
   (the engine tests `UiAction::dir`; `keymap.rs` tests `Action::ui`).
4. The walk helpers in `mode.rs`, `ai_phase.rs`, `flight.rs` and
   `walk_on`.
5. `UnitView::with_gait` with a unit test; use it in the three places.
6. `cargo xtask code-lines` before and after. Expect about 50
   production lines removed and 15 added; record it in the completion
   notes.
7. File one decision ticket (`write-ticket`): "Decide: does the battle
   map glide when it scrolls or pans", asked with moving mockups (kept
   private, ADR-0146). Its options: (A) as now, a tile at a time; (B) the
   map glides to its new place in about 80 to 100 ms, and the enemy
   turn's pan slides; (C) as B, and the cursor glides between tiles too.
   Say in it that input and rules would still move a whole tile at once,
   and that B and C need an engine change (Nick's OK first, the
   `engine-change` skill): a sub-tile camera offset on the grid scene.
   Read 0072 first: it decides *when* the map scrolls, and its option D (a
   jump or a quick glide of half a view) touches this question. If 0072 is
   done, start from its answer; if it is open, add a line to each naming
   the other, so Nick isn't asked about a glide twice.

## Acceptance criteria

- [ ] `cargo xtask ticket-lint --check-engine` passes with the pin past
      engine 3206.
- [ ] `fit_camera`, `camera_in`, `BattleScreen::follow`, `cursor::dir`,
      `walk_steps`, `walk_done` and `walk_pos` are gone (`grep`).
- [ ] No production file under `crates/ui/src` calls `walk::steps`
      outside `ai_phase.rs`'s played-out guard and, while the engine's
      `entered` gives only a count, where the first tile entered is
      worked out.
- [ ] `Mode::entered` and `AiAction::entered` still return the tiles, in
      order, and the touches' tests (1334) pass unchanged.
- [ ] The facing, frame and offset of a `Gait` are copied in one place,
      `UnitView::with_gait`.
- [ ] Every battle, AI-phase, flight and cinematic test and snapshot
      passes unchanged (`cargo test --no-fail-fast`).
- [ ] The decision ticket of step 7 is in `tickets/open/` and named in
      the completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `UnitView::with_gait`.
- Integration: the existing battle-screen tests of cursor, camera,
  next/previous unit, skin change (`refit`) and AI phase, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
