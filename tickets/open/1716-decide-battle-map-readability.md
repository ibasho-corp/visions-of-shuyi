---
id: "1716"
title: "Decide: ranges, the danger zone, HP bars and threat arrows that leave the battle map readable"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1716 — Decide: a battle map that stays readable

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). All of it is the
picture look, where the numbers were measured on real frames.

- **Ranges cover the ground.** `SPRITE_RANGE_STRENGTH` = 150
  (`crates/ui/src/map_view/skin.rs`) multiplies the engine's strengths
  (`RangeShow::strength`, `grid/ranges.rs`), capped at 1. The default Slab
  is 0.55 × 1.5 = 0.825, so about 18% of the picture is left, and under
  the passing glint 0.75 × 1.5 reaches the cap: none is left. Shimmer's
  peak does the same; Still comes to 90%. `look-and-feel.md` (*Range
  tiles*) and GDD part 7 say "about 55 to 60%" and 75%. Trees, hills and
  houses vanish just when the player picks a tile for them. Nick chose 150%
  from renders (1343) because red over bright grass turned to rust, so any
  answer must keep red reading as red. 1343 left the danger zone's look
  open.
- **The danger zone disappears under a move range.** The two tints are
  painted over each other, so a threatened move tile and a safe one differ
  by a contrast of 1.22 : 1. One outline runs round all ranges together,
  so the zone's edge isn't drawn there either. Alone, the zone
  (`danger_zone`, #3e1812) turns much of the view dark brown and reads as
  unlit ground.
- **HP bars sink into the grass.** The bar (`hp_bar`,
  `map_view/sprite/units.rs`) is two rectangles with no edge. Its green is
  1.28 : 1 on the Tiny Tales grass (most Act 1 maps) and 2.2 : 1 on
  Chapter 1's. At the start every unit carries the same full bar.
- **Threat arrows cross the enemy's face.** The engine's sprite skin
  starts them in the middle of the tile (`threat::Start::Middle`). The
  glyph look starts at the tile's edge (`Start::Edge`) so that it never
  covers the letters (0448).

The Act 1 playtest (1064) doesn't wait for this: it can run on today's
look, and the answer may come before or after it.

## Nick input

**Decision** (`ask-nick`), two rounds of real renders at 4×: ch01, ch02,
ch03, ch05 and one skirmish map, moving where the look moves.

**Round 1: ranges and the danger zone** (they share code)

1. **How a move or attack tile is colored.**
   - A. Color the picture instead of covering it: each pixel keeps its own
     light and dark and takes the range's hue. Needs an engine change;
     about 100 lines there.
   - B. A light fill (35 to 40%) with a strong edge, like Fire Emblem:
     Three Houses' see-through panels. Downside: red over green may turn
     to rust again; show it. About 50 lines.
   - C. Move tiles outlined only, attack tiles filled, near XCOM 2's
     outlined move range. Downside: which tiles are in range is less plain
     at a glance. About 50 lines.
   - D. As now, with trees, hills and houses drawn again over the tint.
   - Recommended: A, its glint at most about 10 points over the base.
     Before showing A, tell him it needs the engine.
   - Show with it: a unit on a range tile with a thin dark ring outside its
     side outline, since blue on blue is 1.05 : 1.
2. **The danger zone, alone and with a unit selected.**
   - A. A bright red outline and thin diagonal hatching, over move tiles
     too; the ground keeps its colors. Downside: busy over blue.
   - B. A light wash in a color of its own with an outline; move tiles
     inside it take a third color meaning "you can go there, but they can
     reach you". Downside: one more color to learn.
   - C. Alone as now; with a unit selected, small red corner marks on each
     threatened move tile.
   - Recommended: A alone, and C's marks on move tiles if the hatching is
     too busy.

**Round 2: bars and arrows**, over round 1's picks

3. **The HP bar's edge:** A. a 1-pixel near-black edge, as the cursor has
   (0444); B. a brighter green; C. both. Recommended: A. The bar then takes
   3 or 4 rows, so show both ways of keeping it off the feet, which he
   decided in 0039. About 40 lines.
4. **An unhurt unit's bar:** A. always shown, as now; B. only once hurt, as
   Advance Wars shows a unit's number only below full strength; C. when
   hurt, under the cursor, or while a unit is selected. Recommended: C.
   Tell him what 0039 records: the bar is "1 less pixel left and right …
   always active". He was asked about its width, so check that he doesn't
   also want it always shown.
5. **Where a threat arrow starts and ends:**
   - A. From the edge of the enemy's picture to the edge of the target's.
     Downside: a neighbor's arrow is only a few pixels long; show one.
   - B. From the `!` above the enemy's head.
   - C. Under the units, over the ground. This changes his rule that
     arrows are never hidden.
   - D. As now.
   - Recommended: A. About 20 to 40 lines.

"Or describe your own" on each.

## Scope

**In:**
- Both rounds, and the answers with Nick's words in `look-and-feel.md`
  (*Range tiles*, *Colour*, *Threat arrows*, the HP bar's rules).
- The wrong strengths corrected there and in GDD part 7: today's real
  numbers if nothing changes, else the new ones.
- A line in 1213 saying how the danger zone's edge is drawn.
- The build tickets, round 1's first. The range
  ticket adds a test that no `RangeStyle` ever tints a picture tile at
  100%, at any clock time. Each covers all five range looks and says what
  the title's cinematic shots, which use the map skin, show.

**Out (do not do):**
- Which enemies count as a threat, and when the zone shows.
- Look-alike units (0091), colors for color-blind players (1729; keep the
  picks' marks usable by it), lamps (1722) and the battle's readouts (1723).
- The glyph look and the Playdate, which keep theirs.
- Building any of it.

## Implementation steps

1. Read the sections above, 1343, 0923, 0908 and 0091.
2. Read 1213 and engine#3203 before asking: 3203 adds an outline of its own
   for a named range (`RangeOutline`) to the kit's glyph skin. See whether
   it reaches picture tiles; if not, the game can draw an edge, hatching or
   marks in `SpriteUnits::paint_under`, as `OneBitUnits` does on the
   Playdate. Say in 1213 which one the answer uses.
3. Render the options from a throwaway patch with `cargo shuyi frame-png
   --battle <id>`; never commit the pictures (ADR-0146). Hurt half the
   units for round 2, so yellow and red bars show too.
4. Ask, record, file.

**Engine** (Nick's OK first, the `engine-change` skill): 1A needs a range
look that recolors a tile's picture, keeping its light and dark, instead of
laying a wash over it. 5A and 5B need the sprite skin to let a game pick
where a threat arrow starts and ends.

## Acceptance criteria

- [ ] `look-and-feel.md` has the five answers with Nick's words, and rules
      that the danger zone can be told apart where it crosses another range.
- [ ] No strength in `look-and-feel.md` or GDD part 7 disagrees with the
      game or the filed build.
- [ ] Build tickets exist for everything that changes; the range one names
      the under-100% test.
- [ ] 1213 says how the danger zone's edge is drawn.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
