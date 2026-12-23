---
id: "1523"
title: "Decide: what fills the black parts of the screen: round the battle map and the world map, and behind the menus and opening captions"
type: design-decision
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1523 — Decide: what fills the black parts of the screen

## Context

Nick (2026-12-15), picking the battle map's 4× / 2× zooms (ticket 1522,
done): "we should fill the void in the zoom out toggle with something more
interesting than blackness". Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the same
plain black is on most other screens, so this ticket asks about all of them,
in two rounds.

**The battle map.** The screen is 1280 × 720; the map view is 130 × 43
cells, 32 × 21 tiles at 2× and about 16 × 10 at 4×.

- **At 2×** the black shows in **every** battle: all 14 battle maps are
  smaller than the view. Chapter 4's (29 × 16 tiles) is the largest;
  Chapter 1's (24 × 16) fills 57% of the view, `salt_road`'s (18 × 12) 32%,
  the three smallest skirmishes' (16 × 10) 24%.
- **At 4×**, where a new player starts, the map is 1024 × 640: a black
  strip 24 px high above it, 8 px at its left, and a band about 56 px high
  below that holds the help line. The side panel beside it has a carved
  gold frame and the map has none.
- The places behind conversations (25 × 16) are smaller than the 2× view
  too, and the title cinematic's last map shot (Chapter 1's whole field at
  2×, song time 1:44.5) shows the same black. Whatever fills the battle's
  view may fill them too, or say why not.

**The world map.** Act 1's picture is 560 × 480 (`worldmaps/act1.ron`,
70 × 30 cells), made for the old screen. `world_map/picture.rs` centers it
at 1× in a 1040 × 688 area, so it covers 38% of it and the rest is black.
The army is drawn at 2× on ground at 1× (`SPRITE_SCALE`), so the two pixel
sizes don't match. It is on screen between battles, and will be in store
pictures.

**The full-screen menus.** Share of the screen that is pure black, measured
on `frame-png` pictures: the game mode question 99%, Profile 96%, the lead
select 82%, class change 74%, Options 70%, the Pack 56%. The first two of a
new game come straight after the title's painted scene. Options opened in a
battle drops the map for black.

**A chapter's opening captions.** Chapter 1's first three captions play over
black, before the scene's first place, using only the bottom of the screen.

**Decided already, not asked again:** Game Over is on black (0830) and so is
the chapter title card (0812).

## Nick input

**Decision**, asked with the `ask-nick` skill: rendered pictures in the
picture look, side by side on one page, one round after the other. Make them
with `cargo shuyi frame-png --scale 1` (1280 × 720) or `--scale 2`: 1920 ×
1080 isn't a whole scale, and `frame-png` can't write it. The games named
below weren't checked: check each against a
screenshot first, or drop its name and describe the option plainly.

### Round 1: the maps (three questions)

**1. What fills the space round a battle map smaller than the view?**

- **A. The map's edge terrain carried on, darkened** (as many SNES and GBA
  tactics games do past a map's playable edge). No new art. *Downside:* it
  can look like ground a unit could walk to.
- **B. A picture of the place behind it, darkened** (the battle's backdrop,
  as Fire Emblem Engage frames its map views). *Downside:* a side view
  behind a view from above.
- **C. A table or parchment the map lies on, like a war map** (Triangle
  Strategy's diorama table, Unicorn Overlord's map board). *Downside:*
  needs art that suits it, and says "board game" in every battle.
- **D. Drifting cloud or mist over dark ground.** *Downside:* it moves at
  the edge of the eye all battle long, and needs drawn frames.
- **E.** Describe your own.

**2. What edges the map view, at both zooms?**

- **A. The side panel's carved frame round the map too.** *Downside:* it
  takes map pixels, and the view must stay a whole number of tiles.
- **B. A thin line in the frame's gold**, 1 or 2 px. *Downside:* the strips
  outside it stay black.
- **C. No frame: question 1's fill runs behind the strips and the help line
  too**, nearly black under the words so that they stay easy to read.
  *Downside:* it hangs on question 1's answer, and is weakest with a table.
- **D.** As now, or describe your own.

**3. How does the world map fill its screen?**

- **A. The picture at 2× (1120 × 960), the view following the cursor** (The
  Sacred Stones' world map is bigger than its screen too). Ground, places
  and army share one pixel size. No new art; about 100 to 150 lines.
  *Downside:* the whole act no longer fits on the screen.
- **B. A new, wider picture at 1×** that fills the area: more land and sea
  round the same places. *Downside:* art time
  (the private repository's `tools/worldmaps/act1_picture.py`, new
  positions in `act1.ron`), and the
  army is still at another pixel size.
- **C. The same picture laid on question 1's table or parchment.** Cheapest
  if that is picked for battles. *Downside:* the map stays small.
- **D.** Describe your own.

**Recommended: 1A, 2C, 3A.** None needs new art, and together they leave no
pure black round either map.

### Round 2: the screens (three questions)

**4. What stands behind the full-screen menus and New Game's questions?**

- **A. What you came from, darkened:** the title's painting behind the mode,
  the lead select, Profile and Options from the title (as Stardew Valley
  keeps its title scene behind making a character); the battle map behind
  Options in a battle. *Downside:* a busy picture behind a list, so it must
  be quite dark.
- **B. One quiet pattern from the bought window kits**, the same everywhere.
  *Downside:* plain, and it ignores where the player is.
- **C. A picture of a place on each screen:** the coming battle's place
  behind Preparations, for example. *Downside:* a picture to choose for
  every screen.
- **D.** As now, or describe your own.

**5. What stands behind a chapter's opening captions?**

- **A. Black**, as now. *Downside:* the game's first words are over nothing.
- **B. The act's world map**, drifting slowly toward the place (as the GBA
  Fire Emblem games narrate over a map). *Downside:* it shows the world map
  before the player has one.
- **C. The scene's own place, darkened**, from the first caption. Nearly
  free: the place is named earlier in the scene, no words change.
  *Downside:* it gives the place away before the words do.
- **D.** Describe your own.

**6. Which of these are built before the Act 1 playtest (1064)?** All, the
battle map only, or none.

**Recommended: 4A, with C for Preparations; 5B** if the map picture holds up
that large, else 5C; **6: the battle map and the menus**, which are on
screen the most. Build cost: about 100 to 200 lines for 4 (one shared
"paint what is behind" helper in place of each screen's black fill), about
80 for 5B.

Show one more thing with question 4: on the lead select, the name entry box
opens over both portraits' faces while the player names that character
(`TYPE_BOX`, `GRID_BOX` in `lead_select/glyph.rs`). Show it below them too.

## Scope

**In:**
- The decisions, recorded in `docs/design/look-and-feel.md`: *Zoom* (1, 2),
  *The world map* (3), a new section for the screens (4) and *Places behind
  conversations* (5). GDD part 7
  (`assets-private/gdd/parts/07-look-sound-and-voice.md`, *Lighting and
  zoom* and *The world map*) says there is black round a small map "for
  now": the build ticket that changes it edits that text.
- One build ticket per part he changes (`write-ticket`), blocked by this
  one: the battle map, the world map, the menus, the captions. Each keeps
  ADR-0038: the skin paints the fill, and a screen's view stays apart from
  its skin. Those he wants before the playtest get `blocks: ["1064"]`.
- The tickets the answers touch:
  - 1082 (the world map's icons) renders its candidates on this map. Put the
    world map's build ticket in its `blocked_by`. If 1082 is done, the build
    ticket redraws its icons at the new size.
  - 0860 (one New Game menu) and 0813 (how screens change): either order.
    Add question 4's answer to 0860 so that the merged screen starts with
    it, and tell 0813 what now stands behind the screens it changes between.
  - 1010 (the title cinematic's world map shot): note the new picture or
    zoom.

**Out (do not do):**
- Building any of it.
- The glyph look and the Playdate.
- Moving the side panel or the help line.
- Game Over and the chapter card.
- Any caption's or script line's words.
- What a conversation's place shows and who stands on it (1719).

## Implementation steps

1. Read how each screen gets its black. Most of the game's screens fill it
   themselves. Options and Profile are painted by the engine
   (`screens/options/glyph.rs`, `screens/profiles/glyph.rs`), and by reading
   both fill the whole screen with the background color before their panel.
   Check whether the game can keep its own picture behind them. If not, that
   part needs an engine change (Nick's OK first, the `engine-change` skill):
   the ready-made screens let a game paint what is behind their panel. Say
   so in the round 2 message, since it changes what 4A costs.
2. Round 1's pictures. A fill that suits a thin border may not suit a wide
   one, so render each option at 2× on a 16 × 10 skirmish
   (`act1_skirmish_ford`), `salt_road`, `ch01` and `ch04`; `ch01` at 4× too;
   and the world map. A mockup is fine: a real render, the fill painted
   round it from bought art; never hand-drawn character art. Mockups go in
   the private repository's `pictures/`, never here.
3. Ask round 1, and iterate.
4. Round 2's pictures: the game mode, the lead select, Options from the
   title, Options from a battle, Preparations, and the first caption. Reuse
   round 1's answers where they show. Ask, and iterate.
5. Record the answers, file the build tickets, update the tickets above.

## Acceptance criteria

- [ ] Nick was shown question 1's options on all four maps, and question 2's
      at both zooms.
- [ ] His answers to the six questions, and the rules they make, are in
      `look-and-feel.md`.
- [ ] Each part that changes has a build ticket with this one in
      `blocked_by`, and 1082, 0860, 0813 and 1010 say what they need from it.
- [ ] Whether Options and Profile need an engine change is written in the
      menus' build ticket.
- [ ] Each build ticket that makes GDD part 7 wrong names the part to edit (AGENTS.md rule 11); this ticket builds nothing and edits none.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
