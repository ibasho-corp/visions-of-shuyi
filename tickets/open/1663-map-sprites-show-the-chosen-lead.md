---
id: "1663"
title: "Map shots and conversation openings show the lead the player chose, not always the default one"
type: bug
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1663 — Map shots and conversation openings show the lead the player chose, not always the default one

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The preview case
was seen in pictures; the title case was read from the code.

`docs/design/title-screen.md` (*Intro cinematic*) says the lead follows the
most recent save, name and face. The talk, face and combat shots do. The
**map shots** don't, though the tileset has a walking sheet for each look:

- `picture_ids` (`crates/ui/src/map_view/sprite/units.rs`) picks `lead_m`
  or `lead_f` from `ctx.game.lead`. After a launch that is the default male
  lead until a campaign is loaded (`FlowScreen::adopt`).
- `battle_scene` (`crates/ui/src/cinematic.rs`) builds the units with
  `ctx.game.lead` too, not with the lead given to `CinematicPlayer::new`.

**Steps:** save with the female lead, restart, leave the title alone.
**Expected:** she walks in the map shots. **Actual:** the male sprite walks,
between shots of her portrait. Map shots are about 67 of the 115.8 seconds
before the logo.

The **story preview** (the writer's tool) has the same fault. With "The lead
is female" on, a scene's opening shows the male sprite beside her portrait:
`cast_unit` (`cinematic/opening.rs`) is given the right lead but uses it
only for the glyph label.

In a campaign nothing is wrong: `adopt` sets `ctx.game.lead`.

## Nick input

`None.` The design document says it.

## Scope

**In:** the lead's look carried by the unit in the map scene, for the title
cinematic's map shots and for openings (in the game and in the preview).

**Out (do not do):**
- New art; which save the title follows (`save::latest_lead`); the talk,
  face and combat shots.
- The other readers of `ctx.game.lead` (the world map, Preparations,
  results, the combat stage in a battle): they run inside a campaign.
- `Place::of_battle`: it places no units, so it needs no lead.

## Implementation steps

Expected size: about 25 production lines, 90 of tests. Write the failing
cinematic test first.

1. Add a field to `UnitView` (`map_view/scene.rs`), for example `look:
   Option<CharacterId>`: the picture its character goes by when the scene
   knows better than `ctx`. `UnitView::of` leaves it `None`. `MapScene` is
   the engine's type and has no slot for a game's data, so the unit
   carries it. This keeps ADR-0038's split: the scene says who it is, the
   skin finds the picture. The full struct literals (`opening.rs` and about
   six test helpers) and the field check in `sprite.rs`'s tests need the
   field.
2. `picture_ids` uses `look` first, then the character's own id, and falls
   back to `ctx.game.lead.portrait_for` when `look` is `None`. Keep the
   order: the look's picture, then the plain `lead`. If 1411 has moved the
   painter, do it where `picture_ids` went. The glyph and Playdate skins
   draw labels and need nothing.
3. `battle_scene` takes a `&LeadProfile`: it builds the campaign with it
   and sets `look` to `lead.portrait_for(LEAD_ID)` on the lead's unit.
   `CinematicPlayer::new` passes the lead it resolved; tests pass
   `&ctx.game.lead`. With no save the look is `lead_m`, as now.
4. `cast_unit` sets `look` the same way from the lead it already receives.
   `DialogueScreen::opening_cast` passes the player's lead, so the game and
   the preview are both covered.
5. Search the map skins for any other `ctx.game.lead`
   (`grep -rn "game.lead" crates/ui/src/map_view`): only the fallback should
   remain.

## Acceptance criteria

- [ ] With a female lead in the last save and the default lead in
      `ctx.game.lead`, a map shot paints `lead_f`'s picture; with no save,
      `lead_m`'s.
- [ ] The preview's female-lead switch changes the sprite in an opening.
- [ ] A battle's own map paints the lead as before; its snapshots are
      unchanged.
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, in `map_view/sprite/units.rs` beside the test of `picture_ids`: a
  unit with a `look` against `ctx`'s other lead; one without; a unit that
  isn't the lead.
- Unit, in `cinematic/shot_tests.rs`: a `CinematicPlayer` given a female
  lead while `ctx.game.lead` is male has `lead_f` in its map scene
  (`CinematicPlayer::scene`), and the picture skin paints that sheet. The
  tileset there needs a `lead_f` picture: the `picture_ids` test shows how to
  add one.
- `cinematic/opening/tests.rs`: `cast_units` with each lead.
- `tests/it/story_preview.rs`: the switch, read from the scene. Tests of the
  real cinematic or scenes skip without the private content, as theirs do.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
