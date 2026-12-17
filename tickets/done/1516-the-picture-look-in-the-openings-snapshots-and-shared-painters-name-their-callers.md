---
id: "1516"
title: "The picture look in the opening's snapshots, and a ticket that changes a shared painter names its other callers"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 1516 — The picture look in the opening's snapshots, and shared painters name their callers

## Context

Nick, 2026-12-14, found three things wrong in the title's opening
cinematic at once (tickets 0884, 0885, 0266): the map's water and trees
stand still, the portrait frames squeeze against the screen's edge, and
the `F2 debug` hint isn't a key cap. Each came from a feature built for
one screen and never checked on the cinematic, which borrows that
screen's painter:

| Feature | Built for | The cinematic's difference | Why no test saw it |
| --- | --- | --- | --- |
| Moving tiles (1315) | the battle map, which sets `scene.clock_ms` each frame | map shots paint their map once, at clock 0 (0817, 1154) | 1315's tests set the clock on a scene; the cinematic's tests are of the glyph look's cells |
| UI-kit portrait frames (1381) | the dialogue screen, whose frames never leave the screen | the characters shot (0818) slides them past the edges; the engine fits a frame to the screen | the cinematic's snapshots are glyph cells, where a box past the edge is cut correctly |
| Key caps (0254, 0257) | every hint but the debug tools, left out by the tickets' own scope | the debug hint shows over the title and its cinematic | the hint is a plain `String`; nothing checks key names outside the switched views |

Two gaps are common to all three:

1. **The gates don't see the picture look.** Since 2026-12-12 (1480)
   the picture look is the game's look, but the cinematic's snapshots
   (`crates/ui/tests/it/snapshots/it__cinematic__*.snap`, and the
   storyboard's private snapshots in `crates/ui/tests/it/title_cinematic.rs`,
   `the_storyboard_plays_shot_by_shot`) record cells and colours only.
   Sprite items (tiles, frames, caps) are in no snapshot, so a change to
   them is not in any review.
2. **A ticket that changes a shared painter doesn't list who else draws
   with it.** 1315, 1381 and 0257 each scoped the screen they were for;
   none named the cinematic, in or out.

## Nick input

None.

## Scope

**In:**
- A snapshot form of a frame's sprite items in the harness (one line
  per item: its image's name, source and destination rectangles, clip,
  layer; in drawing order), next to the cells, for tests that are about
  the picture look. Bought art's images are named, never included
  (ADR-0040); a snapshot of the real game's content stays a private
  snapshot (ADR-0118), as the storyboard's are.
- The storyboard test (`the_storyboard_plays_shot_by_shot`) also takes
  each shot in the picture look, and a moving shot at two moments (a
  map shot over water, the characters shot with a face crossing each
  edge), so 0884's and 0885's kind of change shows in a snapshot diff.
- `write-ticket` (`.claude/skills/write-ticket/SKILL.md`, then `pwsh
  -File scripts/sync-agent-skills.ps1`): a ticket that changes how a
  shared painter looks or behaves (the map skin, panels and frames,
  portraits, hints and key caps, the text box) lists the other places
  that draw with it, found by searching its callers: always the
  cinematic's shots, the title, the Playdate skins and the debug tools.
  Each is under **In** or **Out**, and an **Out** that leaves something
  the player sees against a rule of `docs/design/` names the ticket
  that fixes it.
- `work-ticket`'s check before the PR (or its reference file on look
  changes): a change to a shared painter takes a `frame-png` of the
  cinematic's shots too, if it changed their look.

**Out (do not do):**
- Fixing the three bugs (0884, 0885, 0266): this adds the checks that
  catch them; their own tests come with them. If one of them is done
  first, its snapshots are blessed here as they then are.
- Picture-look snapshots for every screen: start with the opening, and
  file a ticket for the rest if the form proves useful.
- Any engine change (`shuyi-test`'s snapshots are the engine's); if the
  sprite form belongs in the engine's harness, note it as engine
  friction and keep it in the game for now.

## Implementation steps

1. Estimate the lines first (ADR-0092): about 60 for the sprite form,
   80 of tests, 20 of skill text.
2. Add the sprite snapshot form to `crates/ui/src/harness.rs`, beside
   `snapshot_of` (tests can already read `buf.sprites()`; see
   `crates/ui/src/map_view/sprite/moving.rs`'s tests).
3. Run the storyboard in the picture look (as the frames' and sprite
   skin's tests set it) and add the private snapshots
   (`assert_private_snapshot!`), each named for its shot and moment.
4. Edit the two skills and sync the loaders (`-Check` passes).

## Acceptance criteria

- [x] `the_storyboard_plays_shot_by_shot` (or a sibling) snapshots each
      shot's sprite items in the picture look, the map and characters
      shots at two moments each.
- [x] With 0884 or 0885 undone, a snapshot shows the difference (say in
      the Completion notes which snapshot would have changed).
- [x] `write-ticket` and `work-ticket` carry the shared-painter rule;
      `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the sprite snapshot form on a small buffer with two sprites.
- Snapshot / integration: the storyboard's picture-look snapshots
  (private).

## Completion notes

- **Sprite form** (`crates/ui/src/harness.rs`): `sprites_of(buf)` and
  `Harness::sprite_snapshot()`, one line per sprite in drawing order
  (layer, image path, `src -> dest`, then `clip=`, `flip`, `opacity=`,
  `bright=` and the paint only when not the default). A backdrop adds a
  `--- backdrop` line and the scene's sprites its window shows (a whole
  map's would be thousands of lines). Text runs' glyph sprites are left
  out. Unit test: `the_sprite_form_lists_each_sprite_in_drawing_order`.
- **Deviation:** the ticket said the snapshots record cells and colours
  only. The engine's `to_snapshot` already lists sprites (its
  `--- overlays ---`); what hid the pictures was that the tests run
  without the bought art, so the cinematic painted in the glyph look.
  So the harness also gets `with_picture_look(ctx)`: the `test_auto`
  tileset (its water flows) as the map skin, the bought frames'
  stand-ins (`bought_frames`, moved here from `frames/tests.rs` so
  integration tests can use it), key caps and idle motion. The sprite
  form stays: it is what a picture-look review reads, without the cells.
- **Storyboard** (`crates/ui/tests/it/title_cinematic.rs`): a sibling,
  `the_storyboard_in_the_picture_look`, snapshots shots 1 (at 8 s and 14
  s, the river in view), 2, 3 (31.3 s, the faces coming in at the right;
  40.3 s, one face cut by each edge, asserted), 4, 5 and 12, as private
  snapshots `title_cinematic_pictures_*` (ADR-0118), in
  ibasho-corp/visions-of-shuyi-assets on branch
  `t1516-picture-openings-snapshots` with its pin file.
- **Acceptance 2, checked by a throwaway edit:** with the map shots
  painted at the shot's clock (0884's fix, roughly), `_1_party` (16
  water tiles) and `_5_turn_one` changed. For 0885,
  `_3_faces_crossing` already shows the squeeze: the edge faces' frame
  middles are 199 and 23 px wide against 290 for the whole one; the fix
  changes those lines. 0266's debug hint shows in `_12_logo` with key
  caps on.
- **Skills:** `write-ticket` step 4 (a shared painter's callers, the four
  always named, In or Out, an Out against `docs/design/` names its
  ticket) and `work-ticket` §4 (check the cinematic's sprite snapshots
  and add a `frame-png` of its changed shots). Loaders synced.
- Engine friction: the sprite lines repeat the engine's private
  `sprite_line`; a public overlays-only snapshot in the engine would
  replace them. Kept in the game, as the ticket says.
- No picture-look snapshots for other screens yet (Out); file one if the
  form proves useful.

GDD: no system change (test tooling and skills).

### For the Act 1 playtest (1064)

Nothing for the playtest: test tooling and skill text only.
