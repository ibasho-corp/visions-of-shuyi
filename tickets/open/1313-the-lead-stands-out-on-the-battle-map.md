---
id: "1313"
title: "The lead stands out on the battle map"
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["0091", "0095"]
blocks: ["1064"]
nick_input: answer-first
completed:
---

# 1313 — The lead stands out on the battle map

## Context

Nick (2026-11-22): the lead's map sprite is bland next to Tamsin's
mounted knight. 0095 decides how the lead stands out (a new sprite, a
mark, a ring, or both). 0091 decides how the two sides' units are told
apart, perhaps with a ring or color under every unit, and the lead's mark
sits on top of that answer and must stay distinct from it. Sprite lookup:
`crates/ui/src/map_view/sprite/units.rs` (`lead_m`/`lead_f` first, then the
class picture); map skins paint the map scene (ADR-0038); `is_lord` is in
core's unit data (`crates/core/src/unit.rs`), and the scene doesn't carry it
yet.

0091's build ticket edits the same files, so the two are worked one after
the other, never at once: 0091's first if both are ready.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
0091 blocks this, the sprite rows' real place, and no glyph-look picture.

## Nick input

**Answer first:** 0091 and 0095. Nothing to check after merge: verified by tests
and `frame-png` pictures; what's left to judge in play goes on 1064's
checklist.

## Scope

**In (per 0095):**
- A new sprite: the `lead_m` and `lead_f` rows of the `SPRITES` table in
  `crates/tools/src/map_sprite_import.rs` (step 2); credits row if from a
  new pack. (`assets-src/tilesets/tiny_tales.ron` holds no units.)
- A mark or ring: a `lord` flag on the unit in the map scene
  (`crates/ui/src/map_view/scene.rs`, from `is_lord`), drawn by every map
  skin — the sprite skin as a sprite item from an asset file, the glyph
  skin as a glyph or color, the Playdate skin one-bit.
- Every Act 1 lord gets it (the lead is the only one today).

**Out (do not do):** the combat (duel) picture; boss marks unless 0091
or 0095 asks for them (else file a ticket); the sides' own rule (0091's
build).

## Implementation steps

1. The scene field (`lord: bool`) and its test.
2. If 0095 picked a new sprite: edit the two `SPRITES` rows and run `cargo
   xtask map-sprite-import`. Commit the unit sheets it writes to
   `assets-private/game/units/` in the private pull request (the
   `content-change` skill). Then run `cargo xtask tileset-import` only to
   look at the result, and leave the packed `tiny_tales.png` and `.ron`
   uncommitted: the merge packs them (ADR-0141), and `assets-pin --add`
   refuses a branch that commits them.
3. Each skin's drawing of the mark, if 0095 picked one, over 0091's side
   rule; the asset row for the mark.
4. `frame-png` pictures of Chapter 1's opening, in the picture look and the
   Playdate skin, in the private repository's `pictures/` (ADR-0146).

## Acceptance criteria

- [ ] A scene test: the lead's unit in the map scene is marked as the
      lord; Tamsin's is not.
- [ ] `frame-png` pictures of Chapter 1's opening in the picture look
      and the Playdate skin show the lead as 0095 decided, told apart from
      0091's side marks.
- [ ] A look test per skin, the glyph skin's included, finds the lead's mark
      (if 0095 picked one).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the map scene's lord flag. Look tests (cells/sprite items) only
  for each skin's mark.

## Lesser targets

The Playdate skin draws it one-bit (or leaves it out if 0095 says so,
with a `TODO(0095)` naming the asset still needed). No GBA target yet.

## Completion notes

