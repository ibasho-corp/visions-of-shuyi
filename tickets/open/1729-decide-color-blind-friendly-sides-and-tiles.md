---
id: "1729"
title: "Decide: colors and marks for color-blind players (enemy outlines, attack tiles)"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1729 — Decide: colors and marks for color-blind players (enemy outlines, attack tiles)

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

About 1 man in 12 has red-green color blindness. In the picture look, two
things the player reads all the time are told by hue alone:

- **Attack tiles.** Move tiles stay a clear blue, but red over grass turns
  into the grass's own yellow-brown. Only the outline round the whole range
  shows that those tiles are in it.
- **Whose unit it is.** The side is a 1-pixel outline (`outline_color` in
  `crates/ui/src/map_view/sprite/units.rs`). The player's blue holds up; the
  enemy's red sinks into the grass.

Color difference (CIE76 ΔE, the measure `range_contrast_tests.rs` uses; its
own minimum between move and attack tiles is 30), with both kinds of
red-green color blindness simulated at full strength. Tiles are tinted at
0.825, today's default (Slab, 0.55 × `SPRITE_RANGE_STRENGTH` 150%):

| Pair | Normal | No red (protan) | No green (deutan) |
| ---- | ------ | --------------- | ----------------- |
| Attack tile / Chapter 1's grass (`#547222`) | 76 | 12 | 13 |
| Attack tile / Tiny Tales grass (`#59cf93`) | 99 | 37 | 34 |
| Attack tile / heal tile, Chapter 1's grass | 96 | 20 | 18 |
| Enemy outline / Chapter 1's grass, default colors | 65 | 20 | 16 |
| The same in Rich & painterly / Moonlit | 80 / 91 | 4 / 6 | 27 / 31 |
| Enemy / ally color | 80 | 22 | 23 |
| Player's outline / Chapter 1's grass | 139 | 122 | 123 |

The rules already ask for more: GDD part 7 says "meaning is never carried by
hue alone", and ADR-0012 (*Never colour alone*) promises a glyph or pattern
beside every color and a color-blind palette variant. `docs/ROADMAP.md` lists
that palette as an idea; no ticket holds it. The tests check normal vision
only, over the Tiny Tales grass and not Chapter 1's (the comment on
`GRASS_PICTURE` there says Chapter 1, but a frame of Chapter 1 measures
`#547222` today). The Playdate already tells its ranges apart by dots and
lines (1037).

The simulation is the worst case; many players have a milder form. No
color-blind player has looked at the game yet.

## Nick input

**Decision** (`ask-nick`): one message, two questions. Show every option as
real frames, each in normal vision beside both simulated ones: Chapter 1, one
battle on the Tiny Tales grass, a road, water and a dark map, with a move,
attack and heal range and an enemy, an ally and a neutral unit.

**1. How does the game help a color-blind player?**
- **A. A `Side colors` row in Options:** Standard or Color-blind friendly. It
  changes outlines, names, range tiles and threat arrows together. FTL and
  Into the Breach both have a color-blind switch. The usual look stays as he
  picked it; the downside is that a player has to find the row. Cost: small
  to medium.
- **B. A drawn pattern for everyone, no setting:** attack tiles carry light
  diagonal lines or a small corner mark, and enemies a second cue beside the
  hue (for example a broken outline). Nobody has to find anything; but it changes the look he picked for
  every player and adds marks to a busy map. Cost: small to medium.
- **C. The player picks each side's color** from a short list, as Overwatch
  lets players do for friends and enemies. Fits every kind of color
  blindness; but it is more rows, and some mixes will read badly on some
  ground. Cost: medium.
- **D. Only a lighter enemy outline, for everyone.** The cheapest. Attack
  tiles stay as hard to see as today. Cost: small.
- **Or describe your own.**

**2. If A: does the color-blind setting also draw B's pattern on attack
tiles?** Yes: the tiles no longer depend on finding one color that works over
every ground. No: colors only, a cleaner map.

**Recommendation:** A, and yes to 2.

## Scope

**In:**
- The frames, the questions, and Nick's answers with his words in
  `docs/design/look-and-feel.md` (*Colour*, *Range tiles*, *A sprite unit's
  side*) and, for a new row, `docs/design/options.md`; a row for the decision
  in `docs/design/README.md`'s table.
- The build ticket (none is needed only if he wants no change). It has:
  - a contrast test in normal, protan and deutan vision for the set he
    picked, over both grasses, road and water: an extension of
    `range_contrast_tests.rs`. Tritan (blue-yellow) numbers are reported in
    the ticket, and its minimum is decided there;
  - every place that shows the enemy color. `UiColor::Enemy` also paints
    things that aren't a side (the Game Over screen, the glyph look's fire,
    the hints of unseen enemies), so it says which of them change;
  - how the choice combines with the four color themes, whose range colors
    are the same on purpose (1319);
  - what the title's cinematic shots, the title, the Playdate skins and the
    debug tools show, since they share the map skin;
  - ADR-0038: a pattern is a sprite item painted by the map skin, and tests
    of which tiles are in range keep reading the scene.
- If there is a row: 1549 gets it with a proposed tab (Accessibility). If
  1549 is done, the build ticket names the tab by 1549's rule instead.

**Out (do not do):**
- Building any of it.
- How strongly a range covers the ground, the danger zone and HP bars: 1716.
  Either order works. If 1716 is done, draw over its picks and measure again;
  if not, tell 1716 which marks this one uses.
- Telling look-alike units apart: 0091. Either order works. If 0091 gave
  units a shape or a ring that differs by side, not only its color, this
  ticket covers only tiles, names and arrows. If this one comes first, add a
  line to 0091 with the answer.
- Element states, element marks and item colors.
- Text size (1714), and the glyph look's own colors.

## Implementation steps

1. Read the sections above, 0091, 1716, 1319 and 1343.
2. Write a throwaway script that applies a color-blindness simulation (for
   example Machado 2009, in linear light) to a picture. Check it against the
   table above. The engine's ticket 2324 plans such a view in its tools; don't
   wait for it.
3. Pick candidate colors and measure them over **every** ground before
   showing them. The audit's first two show why: pale red `#ffaa99` is at
   least 38 from Chapter 1's grass in all three visions, but only 10 to 11
   from the Tiny Tales grass for red-green color blindness. Pale orange
   `#ffcc66` stays at 31 or more on both, but it is close to the neutral
   side's yellow, so neutral units would need another color.
4. Render the options from a throwaway patch (`cargo shuyi frame-png`).
   Never commit the pictures (ADR-0146).
5. Ask, record, file the build ticket, update 1549 and 0091.

## Acceptance criteria

- [ ] `look-and-feel.md` has Nick's answers with his words and the date.
- [ ] If anything changes, a build ticket is in `tickets/open/`, and it names
      the simulated-vision contrast test, its grounds and its minimum.
- [ ] If there is an Options row, `options.md` describes it, and 1549 (or,
      if that is done, the build ticket) names its tab.
- [ ] 0091 and 1716 say what this answer means for them, if still open.
- [ ] No picture, mock-up or simulation patch is in the diff.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, parts 7
      and 8, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision). The build ticket carries the contrast test.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
