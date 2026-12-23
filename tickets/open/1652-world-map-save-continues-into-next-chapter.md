---
id: "1652"
title: "A world-map save from the end of the content goes on when the next chapter ships"
type: bug
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1652 — A world-map save from the end of the content goes on when the next chapter ships

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; not played.

Winning the last chapter built so far on the world map (`next: None`)
offers "Save your progress?" (0869) and writes a `SavePoint::WorldMap`
save. In `crates/ui/src/flow.rs`, `world_won` had no next chapter to give
`Campaign::clear_node`, so the save's `campaign.chapter` is still the one
just won, with its place cleared.

Loading it calls `FlowScreen::begin_world`, which shows the map and never
looks at the chapter's `next`. `WorldMap::is_open`
(`crates/core/src/worldmap.rs`) opens a story battle's place only for
`campaign.chapter`, and the won place can't be won again.

- **Steps:** win the last chapter (Chapter 5 today) and save at the prompt.
  Install a build where that chapter's `next` names a new one. Load.
- **Expected:** the new chapter starts, with its title card and scenes.
- **Actual:** its place stays locked for good. The player must go back to a
  save from before the last battle.

[ADR-0039](../../docs/adr/0039-save-file-format.md)
promises that a save made at the end of the content continues, but only for
`ChapterCleared` saves, where it is true (`begin_loaded`).

The fix is on loading, so it also mends saves already made. It is best done
before Chapter 6 ships (0852); either order works.

## Nick input

None.

## Scope

**In:**
- `begin_world` starts the next chapter for such a save.
- The save slot's line for it, by the rule `ChapterCleared` saves have.
- A line on `WorldMap` saves in ADR-0039, and one in
  `docs/design/world-structure.md`.
- A line in 1065's Context: its act-complete load builds on this check.

**Out (do not do):**
- The act's **final** place (`final_node`), the act-complete mark and the
  next act's map: 1065. Such a save loads on its map, as today.
- `SAVE_VERSION` and the save's format: nothing new is stored.
- Changing `is_open` or `clear_node`.

**Expected size:** about 40 production lines.

## Implementation steps

1. Write the first test below and see it fail.
2. In `begin_world`, after `adopt`, go on if all of these hold:
   - the campaign's map has a place of kind `StoryBattle(campaign.chapter)`
     and `is_cleared` says it is cleared;
   - that place isn't the map's `final_node`;
   - the chapter's `next` names a chapter the content has.

   No other save meets this: in play, winning a story battle whose next
   chapter is on a map moves `campaign.chapter` on at once, and one whose
   next is off the map writes a `ChapterCleared` save.
3. Then do as `world_won` does: `start_chapter(ctx, &next)` for a chapter
   with a `world_map` (card, opening scenes, then the map with its place
   open), `next_chapter(ctx)` for one without. Otherwise show the map, as
   today. Saves made later from the map's own menu take the same path.
4. In `save::slot` (`crates/ui/src/save.rs`), use `next_chapter_title` for a
   `WorldMap` save that meets the first two conditions: it reads
   `… (cleared)` while no chapter follows, and the next chapter's title once
   one does. Today it looks the same as a save from before the battle. Share
   the check with step 2 (a method on `WorldMap` or `Campaign` in `core`,
   where `is_cleared` is).
5. ADR-0039, decision 1: `WorldMap` is a save point too; loading one whose
   chapter is won goes on with its `next`, looked up when loading.
6. `world-structure.md`, *Claude's starting rules*, "Save your progress?" when
   the map won't come back (0869): it says that such a save loads on the map
   with that battle won. Add: once the game has the next chapter, it loads at
   that chapter's start.

## Acceptance criteria

- [ ] A save made with `next: None` and loaded with `next` set shows the next
      chapter's title card, then the map with its place open, and keeps the
      army, gold, stock and cleared places.
- [ ] The same with a next chapter that has no world map starts that chapter
      (Camp first when it has anything to show, as `next_chapter` does today).
- [ ] Loaded with `next` still `None`, it shows the map, as today.
- [ ] A cleared `final_node` with a `next` loads on its map, as today.
- [ ] A world-map save made during a chapter, its battle not yet won, loads
      on the map with no card.
- [ ] The save slot reads as step 4 says in each case.
- [ ] ADR-0039, `world-structure.md` and 1065 have their lines.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration, `crates/ui/tests/it/world_map.rs`: save with `launch_last`
  and `win_the_last`, then load the same storage with `launch` (`test_wm1`
  goes on to `test_wm2`), and with `next = Some("test")` for the chapter off
  the map. `win_the_last_story_battle_then_save_on_the_map` keeps passing.
- Unit, `flow/tests.rs`: the final place, and a chapter not yet won.
- Unit, `save/tests.rs`: the slot's title and `cleared` for the save with no
  next chapter, with one, and from before the battle.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
