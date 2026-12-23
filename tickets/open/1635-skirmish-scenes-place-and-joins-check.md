---
id: "1635"
title: "World-map battles' scenes play over their battle map, and joins and deaths are checked where they play"
type: bug
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1635 — World-map battles' scenes play over their battle map, and joins and deaths are checked where they play

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

**Scenes on black.** `docs/design/look-and-feel.md` (*Places behind
conversations*) says every conversation is drawn over its place, and one
just before or after a battle over the battle map itself. A scene with no
`@place` line is drawn on black. Nine scenes that play in Chapters 4 and 5
have none:

- the fixed skirmishes' `ch04_aldwater_intro`, `ch04_millhaven_road_intro`,
  `ch05_salt_road_intro`, `ch05_cove_intro`, and the `_victory` of each;
- the chapter victory scene `ch05_tide`.

The content check blocks the natural fix. `PlaceRefs::new`
(`crates/content/src/dialogue/setting.rs`) knows the scenes of chapters and
battle triggers only, so `@place battle` in a world-map battle's scene is
refused ("no battle plays …"). The game itself supports it: `world_fight`
and `play` (`crates/ui/src/flow.rs`) hand over that battle's field, with
the survivors after a win. Ticket 1072 worked around the refusal by naming
the map file in its two side quests' scenes, so their victory scenes show
an empty field.

**Joins and deaths nobody carries out.** Only `FlowScreen::play` carries
out `@joins` and `@dies`. A scene played by a battle trigger, a support
conversation or a camp event ignores them, and the loader says nothing: the
character would silently never join, or stay in the army after dying. Two
more gaps in who may be gone (`Cast`,
`crates/content/src/dialogue/presence.rs`):

- `with_joins` walks chapters only, so someone recruited in a world-map
  battle's scene never counts as possibly absent later;
- it treats a recruit of a chapter's opening scenes as certain in its intro
  scenes. On a world-map chapter, skirmishes come between the two, and in
  Classic the recruit can die there.

No shipped script hits these today. 0852–0854, 1083, 1084 and 1090 write
the next ones.

## Nick input

None. `@place` edits are allowed while writing is paused (0766).

## Scope

**In:**
- `PlaceRefs` and `Content::battle_of_scene` know the scenes of side quests
  and fixed skirmishes.
- `@place` lines in the nine scenes above, and `battle` instead of the map
  id in the side quests' four (`side_ledger_intro`, `side_ledger_victory`,
  `side_letters_intro`, `side_letters_victory`).
- The `@joins` / `@dies` check, and the two `Cast` gaps.
- `assets/dialogue/README.md`: *Places*, and *Joins* and *Deaths* under
  Rules.

**Out (do not do):**
- Any change to a script's words.
- Carrying out joins or deaths during a battle, a support or a camp event:
  that is a design change.
- The drafted scenes of `ch06.dlg` to `ch08.dlg`, which nothing plays yet.
  They have no `@place`, and one has a `@dies`: they must keep loading. Their battles' tickets give them places.

## Implementation steps

1. **Places.** Add `PlaceRefs::with_places(places: &[SideQuest], battles)`,
   as `Cast::with_places` is: each place's intro and victory scenes belong
   to its battle. Keep `battles: None` as it is (nothing is checked then).
   Call it in `check_dialogue` (`crates/content/src/lib.rs`) with
   `worldmap::place_scenes()`. The refusal's text (`battle_problem`) lists
   whose scenes may use `@place battle`: add a world-map battle's.
2. **Preview.** `Content::battle_of_scene` also looks through
   `self.worldmaps` for `NodeKind::SideQuest` and
   `NodeKind::FixedSkirmish` places. Only the debug scene preview and the
   story preview use it, so this fixes the writer's preview, not play.
3. **Joins and deaths.** Beside `check_presence`, report each `@joins` or
   `@dies` line of a scene that a trigger, a support or a camp event plays,
   even if a chapter plays it too: file, line, and what plays it. A scene
   that nothing plays is no error.
4. **`Cast::with_joins`.**
   - For a chapter with a `world_map`, a recruit of its opening scenes is
     certain in the opening scenes only, not in the intro scenes or on turn
     1 of the battle. A recruit of the intro scenes stays as today, and so
     does a chapter with no world map.
   - A world-map place's recruits go into `may_be_absent`, and are certain
     where a chapter's are, since a place is won once: a recruit of its
     victory scenes in all the place's scenes and its battle's triggers; a
     recruit of its intro scenes in the intro scenes and, if the battle
     places them, on turn 1. `with_places` registers those scenes, so do
     this after it.
5. **Scripts**, a private pull request with its pin file (the
   `content-change` skill). Add `@place battle x,y` after each skirmish
   scene's `@caption`, on the tile where the talk happens, as `ch04_gate`
   does. Give `ch05_tide` the map `ch05_quay` uses (`saltmere_quay`), by
   the water. Look at each with
   `cargo shuyi frame-png <out>.png --scene <id>`; pictures go to the
   private repository's `pictures/`, never this one.
6. **A test that keeps it so**, on the real content (it starts with
   `skip_without_the_game`): every scene of a chapter's opening, intro and
   victory lists and of a world-map battle names a place before its first
   text box. A test build also loads `assets-test/`: leave out chapters and
   world maps whose id starts with `test`, and `quick`. Exceptions go in one list with a reason, empty today.

Expected size: about 90 production lines, all in `crates/content`.

## Acceptance criteria

- [ ] `@place battle` loads in a side quest's and a fixed skirmish's intro
      and victory scenes, and is still refused in a support conversation.
- [ ] The eight skirmish scenes play over their battle maps, `ch05_tide`
      over the quay, and the six world-map battles' victory scenes show who
      was left standing.
- [ ] The test of step 6 lists the nine scenes before the script change and
      passes after it.
- [ ] `@joins` or `@dies` in a trigger's, support's or camp event's scene is
      a load error naming the line and what plays the scene; the drafted
      scenes nothing plays still load.
- [ ] No script line's words changed.
- [ ] No game system changes, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/content/src/dialogue/tests/places.rs`, `presence.rs`,
  `deaths.rs`): `with_places` with a tile on and off the map; a refused
  join and a refused death for each of the three kinds of player; a scene
  nothing plays; a place's recruit, in their own scene and in a later one;
  an opening recruit with and without a world map.
- Unit (`crates/content/src/tests.rs`,
  `a_scenes_battle_is_its_chapters_or_its_triggers`): a place's scene. The
  test world's side quest plays `test_wm_intro` for battle `test`.
- Integration: step 6's test; in `crates/ui/tests/it/`, a won world-map
  battle's victory scene has the survivors in its place.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
