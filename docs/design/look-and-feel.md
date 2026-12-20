# Look and feel

Decided: 2026-09-25
Source: ticket 0011 (attack forecast: 0404; bought portraits and battle art:
0021; bought tiles and sprites on the battle map: 0038; walking sprites,
effect marks, the glyph look as an option, busts in dialogue: 0039; which
bought tiles each terrain is: 0437; threat arrows: 0055; the title
screen: 0811; descriptions in lists: 0429; places behind conversations:
0029; arrows at the map's edges: 0449; Act 1's new cast: 0070; the
picture look's windows: 1379; the picture look as the game's look, the
glyph look an option: 1480)

Nick judged real renders, not descriptions. Every mockup was drawn with the
game's own font atlas at in-game size. The final ones are in
the private repository's `pictures/docs/screenshots/0011-*.png`:

| Screenshot | Shows |
| ---------- | ----- |
| `0011-battle-browse.png` | Battle screen, palette D, browsing: initials, HP bars (its bracket cursor was replaced by corner marks in 0416) |
| `0011-battle-selected.png` | A unit selected: move/attack ranges, path line with arrowhead |
| `0011-conversation.png` | Conversation screen with 32×32 shaded portraits (the portrait style was replaced by bought art in 0021; the layout stands) |
| `0011-portrait-expressions.png` | Old portrait style sample: confident, happy, angry, sad (replaced by bought art, 0021) |
| `0011-theme-c/d/e/g.png` | The four palettes offered as colour themes |
| `0404-forecast.png` | The attack forecast (decided 2026-09-27, ticket 0404) |

Names, stats, weapons and the sample face in the screenshots are placeholders.

## Nick's words

> **Colour mood** (first round A–C, then D–G): "A and C look better than B, but
> all three aren't ideal to me. Can we get some more options?" … "how about we
> just offer the choice of C, D, E, and G for the color settings. But for now
> if we want to nail the look and feel for one before doing scope creep D is
> the standout for me."
>
> **Units on the map:** "I like C [name initials] the best but I am wondering if
> we can get some more glyphs to represent rather than simply letters" … "for
> the unit symbol options I am still not impressed. […] if I had to pick the name
> initials themselves are still the best. Maybe if the whole UI is rendered and
> it shows more info when you hover a unit somewhere else on the screen then it
> would be more acceptable." … "I think backing is maybe where we can show the
> HP without hovering. Like a green/yellow/red bar showing % hp by fill." … "I
> think the thin bar works but I don't really care about faction backing."
>
> **Cursor:** "I like B [blinking brackets] the best" … "for the cursor I think B
> in general looks good and then maybe on selection it changes to E [arrows] to
> make it clear when you're in selected mode"
>
> [2026-09-27, ticket 0416, after playtesting the Quick Battle:] "the cursor
> overlaps units' names when adjacent. Like if Ar is on tile 1x1 and cursor
> [ ] is on tile 1x2 then it just says A [ ] the r in Ar is cut off. […] Make
> the cursor skinnier or something. I think z-indexing won't help here it
> would just clutter it" [shown thin brackets, corner marks and a tile glow:]
> "corner marks do look good but I wonder if we can make them more square than
> they are now -- they are more wide than tall" [shown 2×2, 3×3 and 4×4
> corners:] "3x3 default with 4x4 and the full tile glow as accessibility
> options"
>
> **Path:** "I would expect a path trace when you start to move from the
> selected unit, but I do like the move range and attack range colors" … "the
> start of path should either be Z-indexed under the character, or just start
> on the next adjacent tile since right now it obscures the unit name.
> Additionally, while the arrows work for selecting while ON a unit, once you
> start moving away it seems it makes it unclear what tile you end up at. So
> maybe the end of the traced path should be a rendered arrow (singular)."
>
> **Portraits:** "I think the line art isn't good." [On the shaded-blocks
> sample:] "He should be much more expressive and human looking" [on the
> redraw:] "this looks a lot better all around… if there is a way to give
> subtle shading to give more volume to the face it would be good" … "this new
> shaded style seems OK it does make this particular character look a bit old
> (i.e. like he has wrinkles) but the general theme is ok. And we can probably
> iterate on a character by character basis."
>
> **Where portraits appear:** "it might be nice to have portraits appear in
> hover/selection in battles. But combat screen probably we would have more like
> a full body rendering of the 2 battling units. But if we can have them display
> in hover/selection we have to make sure they won't clutter the UI" … [after
> seeing the 16×16 panel mini-portrait:] "that one looks like a memeface so we
> can just forego the battle portrait"
>
> **Bought character art** (2026-09-28 to 2026-09-30, ticket 0021): [on
> Claude's portraits and CaptainSkolot's bundle:] "I like the style better
> than your style" … "it's fantasy not modern day which fits the game" …
> "buying is OK as long as it's not super expensive" … "I'll buy it later
> when we finish more stuff" … [on the combat screen:] "I guess we need an
> itch artist who has a pack with portraits and battle sprites" … [shown
> mockups of five artist options:] "I like A2 the best but want to ensure you
> know how to route the animations correctly" … "AI assisted art is ok as
> long as it is not shipped without a human touch at all... the captain guy
> said he touched it up, that's alright" … [asked for a price ceiling:] "stop
> asking, I will decide each time if I am comfortable" … [told that the big
> Tiny Tales fighters are still images and only the small ones animate:] "1A
> seems best" [the big still images, moved by the game] … [characters no
> face fits:] "probably A or D" [the Character Generator, or Claude's small
> edits] … [classes with no animated fighter:] "since I am ok with 1A then 3A
> seems fine?" [still images as stand-ins] … [named characters without
> their own combat picture use their class's picture, recoloured:] "sure" …
> [Rue: the Witch's face and combat picture, or a generated face and a class
> picture:] "I think we can rewrite Rue's physical description as needed once
> we buy the art... I would rather have visual consistency at this time
> between portrait and battler" … [on commissions:] "this is where I veto --
> this would be expensive for just a single asset" … [Harl:] "let's just have
> a follow up for this Harl character I can shop around and find more
> contenders"
>
> **Bought sprites on the battle map** (2026-10-02, ticket 0038; Nick had
> bought the whole Mega Tiles bundle and judged spike renders of the battle
> screen: A today's glyphs, B glyph terrain with bought unit sprites, C the
> bought tileset with bought unit sprites, C2 the same at double size, C3
> the same darkened toward palette D, G1a/G1b a combat picture with a bought
> background in the box over the map and full screen): "I'm really digging
> these sprites... I think we can go ahead and move forward with replacing
> our tile rendering and battler rendering with these bought sprites without
> regret..." … "as for how the tilesets look, I'm between C, C2, and C3. But
> I think this actually has an easy answer. 1. Per-map lighting effects
> (i.e. if it takes place during what would be a low light time, it can be
> shaded like with C3. Or if it's noon, it can be like C/C2. 2. A key/button
> to toggle zoom (1x / 2x) with memory (i.e. going to next battle, keep the
> setting)" … "for G1a and G1b I think both are a little off. The main thing
> that's off though is that you put the enemy facing backwards... let's
> always mirror the image to face the player when battling. Other than
> that, I worry G1b won't be able to convey all the info, but maybe it can
> work with some additional in-battle overlays or pop up messages" … "for
> the cast, I guess you need to help me locate some more itch bundles to
> fill in with a similar style for rest of cast... or if these are
> non-battle units, I think the generator can work" … "I paid $100 for all
> these assets" … [asked how a sprite unit shows its side and that it has
> acted: A a coloured outline, B a tinted tile, C a corner mark, D the HP
> bar only:] "A, and potentially A with C" … [asked which key and button
> toggle the zoom:] "I think we can ask this as we build the zoom feature
> in another ticket? I will decide it later" … [asked whether the Chapter 1
> playtest waits for the bought-art map: A yes, B no:] "A"
>
> **Sprite units and dialogue busts** (2026-10-02, ticket 0039; Nick judged
> animated mockups J1–J3 of sprites standing still, walking only when
> moved, and stepping on the spot as well; K, four ways to mark a unit
> under an effect; H2/H3, faces and busts in the dialogue screen): [do
> sprites walk:] "1C - but make sure the hp bar is not overlapping the
> sprite... right now it is" … [the effect mark, shown as a purple square:]
> "what does under an effect mean here? like poison or something? can you
> show what a poison mark might look like then rather than a square" …
> [faces or busts:] "can you see if bust can be zoomed in more, it seems
> like there's empty space on top and sides makes me think bust 4x might be
> possible..." … [shown J4/J5 with the feet on the HP bar, K2 with an up
> arrow for a bonus and a down arrow for a penalty in the tile's corner or
> over the head, H4/H5 with busts at 4×:] "1A [the arrow in the tile's
> corner] but I want the mark raised one more pixel up... maybe 2" … "2C"
> [busts at 4×] … [may players pick the glyph look:] "if both exist I guess
> we can add the option and we already have the decoupled art/engine logic
> afaik" … "for walking with HP bar, can you raise the sprite 1-2 more
> pixels?" … [shown sheet L, the sprite raised 0, 1 or 2 more pixels and
> the arrow raised 1 or 2:] "let me see sprite up 1 mark up 2 vs sprite up
> 0 mark up 1" … [shown the two side by side, L2:] "sprite 0 mark 1 looks
> best to me" … [does the Chapter 1 playtest wait for the walking: A no, B
> yes:] "B" … [told that an acted unit standing still was Claude's
> addition:] "sure, unit can stand still if exhausted" … [on the arrows:]
> "I was thinking the mark itself could be animated a bit too, like
> bouncing up and down for up/down arrows, and maybe changing between
> colors for poison, etc" … "for the combined up/down arrow though, I
> don't know how I feel about it, maybe it should be a swirl? or alternate
> between the marks" … [shown K4, animated: both arrows stacked, the two
> taking turns, a turning swirl:] "I think B [taking turns] looks best...
> I am still seeing quite a bit of clipping with the unit when they are
> vertically adjacent and in the walking animation with the glow it clips
> heavily into the other units' health bar and feet... can we have a clip
> mask to shave their head so it doesn't clip like that?" … [shown M and
> M2: A shaved only under another unit, B always kept inside its own
> tile:] "A is best" … "can we also adjust hp bar to be 1 less pixel left
> and right? this would be always active" … [asked whether that goes for
> the glyph look too:] "I think glyph look should also have 14px hp bar
> otherwise rest is good"

Arrows at the map's edges (ticket 0449, 2026-10-21; Nick had asked on
2026-10-12: "when the map overflows the viewport, there should be little
arrows that show you can move the map, and I guess it would just happen
when you move the cursor past the viewport it moves"; shown Chapter 1's
first turn at 2× and the view scrolled to the fort, with A a small arrow
in the middle of each edge the map goes on past, A2 a bigger one, B the
arrow fading in and out, C a thin bright line along the edge):

> [which marks:] "can we try flashing big?" … [shown B2, the big arrow
> fading smoothly, and B3, blinking fully on and off:] "B2 smooth fade"
> … [when they show:] "Only while browsing" … [whether the view already
> scrolling once the cursor is 3 tiles from the edge is what he meant:]
> "we might revisit the threshold for when it moves but that should be a
> followup / 00 ticket rather than in this ticket" … [the glyph look's
> arrow:] "Cursor yellow"

Descriptions in lists (ticket 0429, 2026-10-14; shown four renders of the
knight's `Skill` menu and the lord's `Arts` menu: A a strip inside the menu
box, B a window under the list with the name in its border, C the help bar,
D the side panel):

> "A but with the more pronounced coloration of B. I don't like repeating
> the skill name but white is easier to read" … [asked whether the cursor
> should stop on greyed-out lines so they can be read:] "Stop on them"

## Rules

### Which look the game is

Decided 2026-12-12, ticket 1480. Nick, reviewing a design document of the
whole game:

> "ascii feel is mostly deprioritzed in favor of a more approachable
> traditional GBA inspired 2D sprite feel"
>
> "playdate is a hopeful target but should not make up a huge portion of
> the GDD"

- **The picture look is the game's look.** Pixel-art terrain from the
  bought tilesets, map sprites that walk, the close-up combat pictures,
  the portraits and the picture look's windows, in the style of the Game
  Boy Advance's tactics games. It is the default (Options' *Map look* and
  *Window look* both start on Pictures) and it is how the game is
  described wherever it is pitched: the README, store pages, a design
  document of the whole game.
- **The glyph look is an option.** It stays as Options' *Map look:
  Glyphs* and *Window look: Glyphs* (*Battle map: bought tiles and unit
  sprites*; *Windows (the picture look)*, 7), and it is what a build
  without the bought files shows (ADR-0038). Every rule in this file
  about glyphs (*Units on the map (the glyph look)*, the glyph cursor and
  arrows, the color themes as they recolor glyphs, the box-drawn
  windows) is that option's rule: it stays, and the option keeps working.
- **New design work starts from the picture look.** A question about how
  something looks is asked and drawn in the picture look; a glyph-look
  render only when the question is about the glyph option itself.
- **The Playdate is a hoped-for target.** Its decisions stay in
  [`playdate.md`](playdate.md) and its tickets stay open, but a design
  document of the whole game gives it a short section, not a large part,
  and the game's pitch calls it hoped-for, not a target equal to Windows
  and the browser.

### Colour

- **The game's palette is mood D, "Earthy painterly":** browns, olives and
  brick reds on a near-black base, and **every terrain has its own background
  tint** (olive grass, dark-green forest, deep-teal water, brown rock). The
  values are in `assets/data/palette.ron` *(tunable)*.
- Terrain draws its glyphs in `<terrain>` and its background in
  `<terrain>_bg` (e.g. `forest` / `forest_bg`).
- **Fort glyph is `╦╦` (battlements)**, in `fort` gold (decided 2026-09-28,
  ticket 0422). Nick: "not a fan of the fort glyph it looks too similar to a
  cursor" … "I like C for the fort". The old `[]` read as the cursor's
  brackets; terrain glyphs should never look like the cursor.
- **House, gate and throne are each one picture across the tile's two
  cells** (decided 2026-10-22, ticket 0037): our own glyphs (a lean-to
  shack, a portcullis, a crowned throne), not two of the same letter,
  which Nick found "visually confusing". Details in `terrain.md`,
  *Building tiles*.
- Move/attack/heal/danger overlays blend their colour over the terrain
  background at about **75%** *(tunable)*, so the ground stays visible
  underneath. Nick liked the move and attack range colours as shown.
  **The same 75% on the bought tiles** (decided 2026-10-04, ticket 0437:
  Nick was shown a selected unit's ranges over the picture tiles at 75%,
  50% and 35%: "75% looks ok").
- **An area skill's reach** (Inspire, Rally, Sanctuary…; ticket 0482):
  while its line is focused in the Skill menu, the tiles it reaches around
  the unit's path end (not its own tile) take the **heal** tint; moving the
  focus off it clears them (*the agent's starting rule*: a friend's
  playtest asked for a range indicator; Act 1 playtest, 1064).
  **The Skill list goes beside the reach, not over it** (decided
  2026-11-17, ticket 0492: Nick was shown the list beside the unit, beside
  the reach, kept in place with the map slid, and in a fixed corner, in
  both looks, and picked "A: beside the reach"): while an area line is
  focused, the list goes one cell past the reach's edge, right of it or
  left where it would leave the map view, by the same rule as every menu
  beside its unit (0454); on the PC and the Playdate.
- **Colour themes** (ticket 0806): Options has a **Colors** row with four
  palettes, **C Rich & painterly, D Earthy painterly (default), E War-table
  parchment (light), G Moonlit**. D is `assets/data/palette.ron`, the others
  `assets/data/palettes/{painterly,parchment,moonlit}.ron`. A theme recolours
  glyphs and the UI, never a picture. Their mockup values are recorded below;
  the colours the mockups didn't list were derived to match each theme's feel
  *(tunable)*. In E, `black` is the light console background and `white` is
  the strongest ink.

### Battle map: bought tiles and unit sprites

Decided 2026-10-02, ticket 0038. The renders Nick judged used bought files,
so they aren't in this repository (ADR-0032).

- **The battle map is drawn with the bought art**: terrain from the Tiny
  Tales 16×16-pixel tilesets, and each unit as its Tiny Tales **map sprite**
  (16 pixels wide, 20 tall, so a head overlaps the tile above). The art is
  the same size as our map tile (16×16 pixels), so nothing is scaled.
  Tickets 0436 (units) and 0437 (terrain).
- **The glyph look below stays in the game** (ADR-0038): it is what a copy
  of the public repository shows, since the bought files aren't in it.
- **Players may pick the look** (decided 2026-10-02, ticket 0039): an
  Options entry, **"Map look: Pictures / Glyphs"**, like Dwarf Fortress on
  Steam (new art or classic ASCII). Nick: "if both exist I guess we can
  add the option". Pictures is the default. *(Claude's starting rules: the
  entry switches terrain and units together; it changes the map at once
  and is remembered; a build without the bought files has only glyphs and
  doesn't show the entry.)* Ticket 0824.
- **Lighting is set per map.** A battle at noon shows the tiles as bought
  (render C). A battle in low light (dusk, night, indoors by torchlight)
  shows them darkened toward our earthy palette, as in render C3. Unit
  sprites keep their own colours in every light, as they did in C3
  *(Claude's starting rule: that is how C3 was drawn; Nick didn't comment
  on it)*. Built in ticket 0438: the lights are **noon** (the tiles as
  bought), **dusk** (render C3's numbers) and **night** *(Claude's
  starting values: darker and bluer than dusk)*, each a line of
  `assets/data/lighting.ron` *(all tunable; more lights are more lines)*.
  A map file names its light and a battle file may name another, so one
  map can be fought at two times of day. *Claude's starting rules:* the
  range colours, the path, the cursor and the HP bars aren't shaded
  either; the glyph map looks the same in every light. Which map is in
  which light: every map is at noon until Nick says otherwise (Chapter 1's
  battle is in the morning; the story doesn't call it low light).
- **Zoom:** a key and a controller button switch the map between **4×**
  (a 64-pixel tile on the 1280 × 720 screen, about 16 × 10 tiles in the
  map view) and **2×** (a 32-pixel tile, about 32 × 21 tiles), to see
  more. Tiles, unit sprites, HP bars, effect arrows, the cursor's marks,
  the path, the ranges, the arrows at the map's edges and what drifts
  over the map all grow together; the side panel, menus and text don't.
  The game **remembers** the choice: the next battle, and the next
  launch, open at the same zoom. **A new player starts at 4×.** Both are
  even zooms, so every pixel of the art is a whole number of screen
  pixels on 720p, 1080p and 4K (built by tickets 0439 and 1522; the
  history below). A profile saved before 1522 keeps the step it had:
  zoomed in (the old 2×) is 4×, zoomed out (the old 1×) is 2×.
  - **Until 1522** the zooms were 1× (a 16-pixel tile, render C) and 2×
    (render C2), on the 800 × 512 screen.
  - **A new player started at 2×** (Nick, 2026-10-12, shown Chapter 1's
    first turn at both, [`0439-zoom-1x.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/screenshots/0439-zoom-1x.png)
    and [`0439-zoom-2x.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/screenshots/0439-zoom-2x.png): "2x"). In
    the 0804 playtest he had found 1× too small: "I think we can scale
    the battle map bigger. tile size / overworld unit size. rn it's quite
    small". The cost he was told: Chapter 1's map is 24×16, so at 2× it
    scrolls (the fort is off screen at the start).
  - **The key and the button** (Nick, 2026-10-12): `Q` right-handed, `P`
    left-handed, the right trigger on a controller; optional. His words
    and when the key works: `controls.md`, *Zoom map*. Also a row of the
    Options screen, `Map zoom` (`options.md`).
  - **Only pictures zoom.** The glyph look's tile is two font cells: with
    it the key does nothing and the help doesn't list it.
  - **On the 1280 × 720 screen** (Nick, 2026-12-15, ticket 0267, shown
    three options side by side): the zooms became **4×** (a 64-pixel
    tile on 720p, 96 on 1080p, 192 on 4K, close to a Game Boy Advance
    Fire Emblem's view) and **2×** to see more, a new player at 4×, so
    every tile pixel is whole screen pixels on 720p, 1080p and 4K (built
    by ticket 1522). What fills the view around a map smaller than it,
    zoomed out: "something more interesting than blackness" (ticket
    1523).
- **Arrows at the map's edges** (decided 2026-10-21, ticket 0449; render
  [`0449-map-edge-arrows.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/screenshots/0449-map-edge-arrows.png)):
  where the map goes on past the view, a **big arrow** (a triangle 6 px
  deep and 11 px across, in the cursor's colour with a 1 px dark edge;
  times the zoom on screen) on the **middle tile of that edge**, pointing out,
  1 px in from the edge and above the HP bar. It **fades smoothly** from
  full to 35% and back once a second *(both tunable)*.
  - **Only while browsing:** shown while the cursor moves freely (browsing,
    a unit selected, choosing where to move after an attack); hidden during
    the enemy's turn, a unit's walk, menus, target picking and a fight.
  - It sits over the units and under the cursor: a unit on that tile is
    partly covered (Nick was told).
  - A map that fits the view has none. The view still scrolls once the
    cursor comes within 3 tiles of its edge; when it starts moving may be
    revisited (ticket 0072).
- **A sprite unit's side** (decided 2026-10-02): a **1-pixel outline in
  its side's colour** (player blue, enemy red, ally green, neutral yellow)
  around the sprite, as in renders B, C, C2 and C3. **The outline alone,
  no corner mark** (decided 2026-10-03, ticket 0436: Nick was shown the
  game's own frames with the outline alone and with a 3×3 corner mark in
  the tile's top-left, and picked "Outline alone").
  **The player's outline is a deeper blue** than the side's blue used
  elsewhere (`player_outline`, `#2a60ff`; decided 2026-10-13, ticket 0447).
  Nick, playing Chapter 1: "the blue outline is hard to see for
  friendlies, the red is very clear." Shown the game's frames with a
  deeper blue, cyan, a 2-pixel outline, a dark edge and mixes of them, he
  picked the deeper blue at 1 pixel: "A1 looks good". The other sides'
  outlines, the width, and the blue of names and of the glyph look are
  unchanged. It is the same in every color theme, as the tiles are.
- **An acted sprite unit** is drawn grey and darker, as in the renders;
  its outline dims with it. A change of brightness, not of hue, like the
  glyph look's rule. Each pixel goes 75% of the way to its own grey and is
  then three quarters as bright (*tunable*). The renders used 0.6 as
  bright; seeing it in the game on the dark glyph ground, Nick chose
  "Lighten a bit now" (2026-10-03, ticket 0436).
- **Which sprite each unit is** (ticket 0436; Claude's starting picks from
  the spike, *for Nick to change*: say which and they are swapped in
  `cargo xtask map-sprite-import`'s table). All are Tiny Tales map
  sprites:

  | Unit | Sprite |
  | ---- | ------ |
  | The lead | Heroes: Fighter (male) or Fighter (female), by the gender picked |
  | Exile (the placeholder lord's class) | Heroes: Fighter (male) |
  | Mage | Heroes: Witch |
  | Archer (ours and the enemy's) | Heroes: Archer |
  | Guard | *Faith and Evil*: Church Knight |
  | Cleric | *Faith and Evil*: Church Cleric |
  | Rider | Human Knights: Knight M1, **on foot**: nothing mounted exists in the bundle (ticket 0040 looks for mounted art) |
  | Brigand | Human NPC Advanced: Warrior M1 |
  | Raider | Human NPC Advanced: Fighter M1 |
  | Fire Elemental, Frost Elemental | *Elemental Forces*: Fire Elemental, Ice Elemental |
  | Any other class | Human NPC Advanced: Adventurer M1 |

  A sprite hangs off a class or a named character, not a side: the
  outline says whose a unit is. So an enemy Archer looks like ours (the
  spike gave enemy archers a Rogue sprite; that needs a sprite per side,
  which the tileset file doesn't have).
- **Which bought tiles each terrain is** (ticket 0437). The sets are
  Nick's decision of 2026-10-02; the picks within them are Claude's
  starting picks, *for Nick to change*: say which and they are swapped in
  `assets-src/tilesets/tiny_tales.ron`. A map outdoors is the World Map
  set in its Standard colours:

  | Terrain | Drawn as |
  | ------- | -------- |
  | Plain | The green grass ("Grass") |
  | Road | The tan ground ("Terrains"), with its own edge against the grass |
  | Forest | The small green trees, as a mass (Trees 1) |
  | Thicket | The dark grey-blue pines, as a mass (Trees 6) |
  | Mountain | The brown mountains ("Grasslands Mountain") |
  | Peak | The grey-purple mountains ("Ruin Mountains") |
  | Water | Shallow water, with the set's shore: sand, a wet band and foam |
  | Sea | Deep water; next to land it has a strip of shallows |
  | Bridge | The wooden bridge, turned to cross the water |
  | Fort | The grey stone tower: the only stronghold in the set that is one tile big |
  | Ice | The snow ground ("Snow"), laid on the water |
  | Burnt | Bare grey trees (Trees 3) on dark ground ("Grounds") |
  | Burning | Burnt's bare grey trees (Trees 3) with Krishna Palacio's *Minifantasy* flames over them (ticket 0460): three 8-pixel flames to a tile at their own size, each wholly inside it and starting on its own frame, moving (8 frames, 100 ms each); standing still on their first frame with idle motion off and on the Playdate |
  | Floor, Wall, Door | The Dungeons 1 "Fortress" set: blue-grey slabs, tan brick, a wooden door |
  | House | edermunizz's small gabled brown thatched cottage (*Castle and Village*, ticket 0460), one tile, on the grass |
  | Gate | The Fortress set's open archway, on the grass ("serviceable", Nick; 0471 found nothing better) |
  | Throne | ArMM1998's red-and-gold throne (*Tile Fantasy: Castle*, ticket 0460), on the floor's slabs, drawn whole: two tiles tall, its back on the tile above and its arms' tips a few pixels onto the tiles beside (Nick, 2026-11-27, shown it as it really is: "A: whole, 2 tall") |

- **Art bought beside Tiny Tales for the stand-ins above** (decided
  2026-11-22, ticket 0471; bought and imported 2026-11-27, ticket 0460:
  the table above shows them). Nick chose over four rounds of mockups: our
  map's tiles with each candidate pasted in from its store preview,
  moving where the art moves. Not chosen: Ivess's huts, the World Map
  house recoloured to straw, MattWalkden's and other packs' tidy houses,
  TinyWorld's hide huts; Pipoya's, Icarus Studios', Seliel's and
  16Pixel's thrones; the bundle's own brazier flame and brullov's
  fire.
  - **House:** edermunizz, *Castle and Village* ($9), its small
    **brown thatched cottages**, one tile each. Nick: [round 1, Ivess's
    huts, the house recoloured, the World Map house:] "dont like any of
    the options keep looking" … [asked which way to look:] "Thatched
    cottages" … [after one more search:] "Yes, edermunizz brown".
  - **Throne:** ArMM1998, *Tile Fantasy: Castle* ($5), its red-and-gold
    throne (one tile as 0471 saw it; the real file is two tiles tall,
    drawn whole: the table above). Nick: [Pipoya's, two tiles tall:] "B looks best
    but maybe too tall" … [cut to one tile two ways:] "dont like any
    keep looking" … [ArMM1998 against 16Pixel:] "ArMM1998".
  - **Burning:** Krishna Palacio, *Minifantasy: Raided Village* ($4.99):
    its animated flames on the burnt trees, in place of the orange-tinted
    forest. Nick: "B and C look best, with C looking better. But can I
    see it on the houses too?" … "is it possible to see each in motion"
    … [on burning cottages:] "try to make the fire cover the whole house
    if possible" … "Minifantasy". Its credit must name Krishna Palacio
    (the pack's licence). The pack is drawn on an 8-pixel grid; its
    flames are used at their own size.
  - **Gate:** no better one-tile gate turned up; the archway stays.
  - **Burning houses** (the mockups set the flames over cottages too):
    not a terrain today. Whether a raided village shows houses on fire
    is its own question (ticket 0094).

  A map **indoors** (its file says so: `look: (tiles: "indoor")`) is the
  Fortress set: slabs for the floor, brick for the walls, the door, and
  water as a dark pool with a stone rim. Terrains that set lacks (grass,
  trees, mountains) keep their outdoor pictures.
- **Tiles are joined from the terrain alone** (ticket 0437, ADR-0052): a
  shore, a road's edge and the outline of a wood are worked out from which
  tiles are which, and end exactly where their tiles end, so what is seen
  is what the rules count.
- **A wood stops inside its own tiles** (decided 2026-10-14, ticket 0452,
  after Chapter 1 playtest round 2). Nick saw the trees spill half a
  tile onto the road and the grass, and chose from six renders (today's,
  one tree per tile, one tree per tile on a dark floor, two other tree
  masses, and the trees cut off at the forest's tiles). His words: "C and
  D look better but the thing is D is clipped too aggressively, it would
  be better if the forest, rather than A and C overflowing, it
  underflowed, so just take the half trees out of D and it will still
  occupy the tiles it needs to without visually confusing anybody."
  So the trees are drawn only on the forest's tiles, and the wood's edge
  is a row of whole trees a few pixels inside them: no tree is cut in
  half and none stands on the road or the grass beside it. A forest tile
  alone is a small clump of whole trees in the middle of its tile.
  Thicket, burnt and burning trees are drawn the same way (*Claude's
  starting rule*: the same problem, the same art layout; say if they
  should differ). Where a wood turns a corner inward (forest above and
  beside a tile but not on the diagonal), the trees run on to the corner
  of the tile (*Claude's starting rule*).
- **What the bought-art maps don't have** (each its own ticket if Nick
  wants it): the bundle's castles, towns and houses bigger than one tile;
  moving water and waterfalls (one still frame is used); hand-placed
  decoration (rocks in the sea, single trees).
- **The Chapter 1 playtest waits for the bought-art map** (decided
  2026-10-02): units (0436) and terrain (0437) are in before Nick plays,
  and so is the walking below (0440; Nick, ticket 0039: "B").
- **Sprites step on the spot and walk** (decided 2026-10-02, ticket 0039,
  "1C"; like Fire Emblem on the GBA). Each map sprite has three walking
  frames in four directions:
  - A unit that **can still act steps on the spot**, facing the camera
    (about four steps a second in the mockup, *tunable*).
  - A unit that **has acted stands still** (and is grey). So "still" also
    says "done" (Nick: "sure, unit can stand still if exhausted").
  - A **moving unit walks along its path**, gliding from tile to tile with
    its legs going, and **turns to face the way it walks** (about a fifth
    of a second per tile in the mockup, *tunable*; the speed settings
    still apply). When it arrives it faces the camera again.
  Built in ticket 0440. The values (*tunable*, all in
  `crates/ui/src/screens/battle/walk.rs`): a step on the spot every
  250 ms; a walking sprite changes frame every 100 ms.
  - **How fast a sprite walks** (Nick, 2026-10-04, after seeing 5, 8, 10
    and 12 tiles a second side by side; 5 was "still too slow"):
    **6** tiles a second normally; **8** with the fast setting in
    Options (ticket 0805); **12** while the speed-up button is held.
    The two don't stack: "it's just 12 max". *(Claude's reading: the
    speed-up button is holding Confirm, which speeds up the enemy's
    phase, `controls.md`; holding Confirm during your own unit's walk
    still skips it, as before.)*
  - **The glyph look keeps its own walking speed**, 12 tiles a second
    (Nick, 2026-10-04: "original glyph version I think should have its
    original walking speed"). Glyph units jump from tile to tile.
    Nick kept the two speeds when asked again (2026-11-25, ticket 1358:
    "Keep the two speeds"), knowing a walk's footsteps follow the walk on
    screen and so fall sooner under glyphs. Nothing else heard changes
    with the look.
  - **The clip mask always holds** (Nick, 2026-10-04; decided in 0039 and
    0436): no sprite or outline is drawn inside a tile another unit
    stands on above it, walking or standing, not even the 1-pixel edge
    of an outline beside it. A unit below a walker passing over is cut
    for as long as the walker is on the tile above it.
  - On the glyph ground (the retro look with sprite units), a walking
    unit walks over the ground's glyphs: the tile it leaves shows its
    ground at once (Nick, 2026-10-04).
  - *(Claude's starting rule: a walking unit passing over a tile an ally
    stands on is drawn in front of the ally.)*
- **The HP bar never overlaps the sprite's feet** (Nick: "make sure the hp
  bar is not overlapping the sprite"). The sprite is drawn higher on its
  tile, so its feet stand **directly on top of** the 2-pixel HP bar (the
  16×20 sprite ends 2 pixels above the tile's bottom edge, and its head
  reaches 6 pixels into the tile above). Nick saw it raised 1 and 2
  pixels more and chose this ("sprite 0 … looks best to me"). HP bars are
  drawn over every sprite, so HP is never hidden.
- **The HP bar is 14 pixels wide**, one pixel in from each side of its
  tile, always and **in both looks** (Nick: "1 less pixel left and right
  … always active", "glyph look should also have 14px hp bar"), so the
  bars of units standing side by side don't run together. Sprite units
  get it in 0436, the glyph look in 0441.
- **A sprite never covers the unit above it** (decided 2026-10-02, ticket
  0039, "A is best"): a sprite and its coloured outline are **not drawn
  inside a tile another unit stands on**, so a head or hat is shaved off
  at the tile's edge instead of covering that unit's feet and HP bar. A
  unit with nobody above it keeps its whole head, and heads still overlap
  empty ground, trees and buildings. A walking unit is shaved the same
  way while it passes under someone. *(Claude's starting rule: a unit
  walking through a tile an ally stands on is drawn in front of the ally
  and not shaved there, or it would vanish.)*
- **A sprite unit under an effect** (decided 2026-10-02, ticket 0039,
  "1A"): a small **arrow in the top-right corner of its tile**: an **up
  arrow for a bonus** (a stance such as Sidestep's avoid +20) and a **down
  arrow for a penalty** (Pinning Shot's Mov −3, Pressure Point's Spd −3).
  The arrow is 5 pixels wide with a dark edge and sits **1 pixel higher
  than in the first mockup** (Nick: "mark 1"): with its edge it reaches 3
  pixels above the tile's top edge and 1 pixel past its right edge. The
  direction carries the meaning, not only the colour (light blue up,
  purple down in the mockup, *tunable*). On an acted unit the arrow dims
  with the sprite.
  - **The marks move** (Nick: "bouncing up and down for up/down arrows"):
    the up arrow bounces 1 pixel up and the down arrow 1 pixel down (every
    375 ms in the mockup, *tunable*).
  - **A unit with both a bonus and a penalty** shows one arrow at a time:
    **the two take turns** (every 750 ms in the mockup, *tunable*). Nick
    saw them stacked and as a turning swirl too: "B looks best".
  - **When another unit stands in the tile above**, the mark sits 4 pixels
    lower, inside its own tile, so it doesn't touch that unit
    *(Claude's starting rule, shown in mockup M)*. The same on the top row
    of the map view, where the arrow would otherwise be cut by the view's
    edge *(Claude's starting rule, ticket 0436)*.
  - **Which arrow**: an effect that lowers any of the unit's numbers is a
    penalty; any other is a bonus *(Claude's starting rule, ticket 0436:
    the rules don't label effects, and none today both raises and
    lowers)*.
  - *(Claude's starting rule: marks on an acted unit keep moving, dimmed,
    as in mockup K4.)*
  - The game has no poison or other lasting ailment today. If one is
    added it gets its own small picture in the same corner, **changing
    between two colours** (Nick: "changing between colors for poison";
    he was shown a green drop as an example).
  The glyph look keeps its tinted background.
- Cursor, path line, HP bar and range tints keep their rules below.

### Moving tiles and effects

Ticket 0096, asked 2026-11-23 over several rounds of moving mockups (the
game's own frames of Chapter 1, and each candidate pack's store previews
with our Tiny Tales units placed on them; kept in the session, never
committed: they show bought art). **Chapter 1 is drawn with ELV Games'
*Rogue Adventure*** (see *Which tileset* and *Chapter 1's map* below);
what is settled:

- **Motion is drawn by an artist, not made by the game.** Round 1 showed
  the game faking it: tree rows shifted one pixel to sway, the water's
  blues cycling, white glints, and stand-in specks for petals. Nick: "the
  rest is bad … everything but not the way you made it pref an animated
  tileset". So moving tiles come from a tileset (or add-on) whose frames
  are drawn, and drifting effects from effect art. **One exception: the
  cloud shadows** are made by the game's own code (ticket 1521, *Cloud
  shadows* below), because no drawn loop was good enough.
- **What should move on the battle map** (Nick: "everything"): rivers and
  the sea, shore foam or waves, trees or grass swaying, torches and
  braziers, chimney smoke. How fast is the art's own timing. Rogue
  Adventure's trees sway (12 drawn frames each); its grass tufts and lamps
  move too.
- **Small creatures on open ground** (rabbits, birds, a snail: ByteWright's
  *Ambient Critters*), idling and wandering. Nick: "I like the animals and
  particles usage". They stand only on open plain, never on a hill, wood,
  water or a unit's tile ("its weird that there are animals being occluded
  by hills").
- **Drifting effects, as kinds a chapter can name** (the palette that
  1362–1369 pick from): **petals, leaves (green and autumn), snow, ash,
  fireflies, cloud shadows** (the last added by 1521, below). Nick on the leaves: "a good idea but looks poorly
  implemented … we can also look if this kind of effect is an asset too".
  Art: **ByteWright's *Weather Overlays*** (bought 2026-11-24 in its
  *Everything So Far* bundle: 38 seamless loops, leaves, petals, snow,
  embers, ash and fireflies among them), as seen in the Chapter 1 mockups
  (summer leaves, dusk fireflies, autumn leaves). Elthen's *Weather and
  Ambient Effects* ($5) stays a possible later buy; its base licence is
  non-commercial, so it needs written permission for a sold game.
- **Where: the battle map only.** Talk scenes and the world map stay as
  they are. Nick: "battle map only and probably we decide density later".
  How many particles is decided later, per chapter (1362–1369).
- **The Playdate** (and any weaker target, 1314) shows the map still: no
  moving tiles, no drifting effects. Not contested; the default from
  1314.
- **Licences:** every bought pack's licence was read and allows a sold
  Steam game; each is recorded in `THIRD_PARTY_ASSETS.md` with its
  creator. Every creator is credited, even where the licence says credit
  is optional (Nick: "I wanna credit everyone artists, musicians, etc
  unless they explicitly dont wanna be credited").

#### Cloud shadows

Ticket 1521, asked 2026-12-19 over four rounds of moving loops of
Chapter 1's battle (the game's own frames, picture look; kept in the
session, never committed). Nick had asked whether anything adds moving
cloud shadows (2026-12-15).

- **The battle map can have cloud shadows**: soft shade of passing
  clouds drifting over the ground. They join the drifting effects that
  a chapter or a map can name, as `cloud_shadows` (Nick: "1A").
- **The game's own code makes them** (Nick's exception to *Motion is
  drawn by an artist*). The only drawn loop found was ByteWright's
  *Weather Overlays* `cloud_shadows`, which we already own. Nick: "I
  thought it used too many shapes, looked like cells multiplying and
  stuff". Calmer versions of it (bigger, one shade, half speed, fainter)
  did not fix that. Three searches, about 40 agents in all, found no
  other drawn loop. Every other cloud-shadow loop on sale was made by
  code or with AI, and the drawn ones were stills the game would slide.
  Nick turned down the stills (WinLu's, AlexPixels', and two free sets).
  Then Nick: "these all still don't hit right so maybe we make an
  exception and you can cook some AI generated stuff yourself, see if you
  can code gen some clouds that aren't looking like [...] cells they
  aren't alive".
- **The look is round 3's style 1, "cumulus"** (Nick: "lets just go with
  1"; he liked it and the streaked style best, and an in-between round
  didn't change his pick). Each cloud is a cluster of soft round puffs,
  like a cumulus seen from above. About a third of the ground is in shade
  at a time. The whole sky drifts with the wind, half a tile a second,
  and each puff swells, shrinks and wanders a little, so the shapes change
  slowly. Nothing splits or multiplies in place. The shade is one flat
  tone: ByteWright's shadow colour (#141826) at about a quarter of full
  darkness (62 of 255). It plays as a seamless 32-second loop of 256
  frames (256 × 256 pixels, 8 a second) that tiles in every direction,
  like the other drifting effects. The game works each frame out while
  it runs (1550, ADR-0147: no picture file), from the puffs
  `tools/effects/cloud_shadows.py` writes; that script's numbers and seed
  are this choice. Wind direction, speed, darkness and how many clouds
  there are are numbers in that script (*tunable*).
- **Over the units.** The shade falls on the ground, the units and the
  move and attack tiles alike, as the leaves do. Nick: "I think we [just]
  gotta do over the units although it reduces clarity slightly it's just
  better visual design, maybe we can toggle it in options menu (no
  keybind)". So **Options gets a switch** to keep the shade off the
  units (on the ground only). It is on by default (over the units), and
  no key is bound to it (`options.md`, *Cloud shade on units*, 1550).
  Its tab comes from ticket 1549 (Options in tabs).
- **With another effect.** A map may have cloud shadows *and* another
  drifting effect, the shade under the falling leaves (Nick: "4 A"). A
  battle file names its effects in a list, bottom first (1550).
- **The battle map only**, and the Playdate and weaker targets show none,
  as with every drifting effect (0096, 1314).

#### Which tileset

What the search found (four rounds, about 40 packs): flowing water and
waterfalls are common; drawn tree sway at 16 pixels is not; no single pack
has every terrain with water, trees, torches and smoke all moving. Tiny
Tales' own sets barely move: their Tiled files list frame loops for
coasts, hills and woods whose frames are all the same picture; only its
Beach sets (surf), waterfalls and objects (braziers, torches, smoke, doors)
truly move, and its RPG Maker water sheets are still too.

- **Round 1** (Tiny Tales' World Map set with a ground per terrain):
  "bad … search for other packs and even bought is ok as long as it has a
  lot of value and a good style and pref hand made". The 48-pixel sets in
  the bundle are three times our tile and were ruled out.
- **Round 2–3** (ten packs from their stores; then our units on two):
  - *The Fantasy Tileset* (Ventilatore): "I like fantasy tileset more than
    I thought", but "a little bright like for a cozy game" and "has a
    problem with scaling, everything is huge next to our chars".
  - *Mana Seed* (Seliel the Shaper): "while absolutely beautiful clashes
    heavily with the tiny tales characters".
  - Heroic Overworld (IKnowKingRabbit) and Puny World: "would work for our
    world map but not for the battle maps" (a note for the world map,
    1007, not taken further here). The rest: "not particularly good".
- **Round 4**:
  - Packs at Advance Wars scale (Clean Tactics, Franuka's Tactical RPG
    Overworld): "more overworldy not really battle tileset".
  - *Sunnyside World* (Daniel Diggle): "looks closest but not enough
    animated I think and a bit bright id rather it be more muted".
  - **Kept in the pocket:** Mana Seed's tiles with **Time Fantasy's**
    characters (finalbossblues: about 80 characters two tiles tall, 104
    portraits, side-view battlers), replacing every Tiny Tales picture.
    Nick: "mana seed and time fantasy is ok to keep in our pocket".
- **Round 5:** Nick liked **Rogue Adventure** (ELV Games) and **Pixel
  Grit** (Electric Lemon) most, and bought both lines: ELV's whole *Game
  Assets Mega Bundle*, Electric Lemon's bundle with *Stronghold*, and
  ByteWright's *Everything So Far* (effects, critters, sounds).
- **Chapter 1 in both:** "lets stick to rogue adventure for ch1". Pixel
  Grit's trees don't move. Mana Seed with Time Fantasy stays in the pocket.

#### Chapter 1's map

Settled over ten more rounds of mockups of Chapter 1's own map, units and
starting places (2026-11-24):

- **Water:** Rogue Adventure's animated river (8 frames), joined at its
  banks; plank bridges.
- **Roads** are whole dirt tiles that keep their full width through every
  bend and junction. Nick: "I don't want them to taper".
- **Woods: trees by footprint.** A big swaying tree stands with its trunk
  on one forest tile and its crown over the tiles to its left and right
  and the two above (3×3). Nick: "the trunk is 1 cell, to the right and
  left is also forest, and then up either 1 or 2 tiles is also forest".
  Big trees go wherever a 3×3 of forest is free; the rest of the forest
  gets **half-size trees** (one tile wide, two tall: the same tree's frames
  halved, still swaying), so 2×2 and 1×2 woods have trees of their own
  ("all need sway"). A darker forest-floor grass under every forest tile
  shows where the forest is; checked with the forest's tiles drawn over the
  map: "the forest tiles now better match the pixels so thats good".
- **Hills are raised ground with rounded edges:** a rim of stones round
  the hill's top, a rock face below its bottom edge, a soft shadow, and
  the hill's top is the plain's own grass. Every corner, outside and
  inside, is drawn round. The art is Electric Lemon's *Lonesome Forest*
  cliff kit, its stones recoloured from their violet and navy to a
  **sandy brown**. Nick's path there: Rogue Adventure's hill humps and
  grass masses had "no elevation"; ELV Farming Game plateaus were "better
  but the jagged transitions are amateur"; the grass must never meet the
  rock in a square corner ("make it rounded, smooth"). Of the colours:
  "lighter brown", then two shades lighter than the first brown.
- **Peaks** are Rogue Adventure's dark rock mass, inside the same raised
  ground as the hills next to them.
- **Harl's fort: the stone keep.** Rogue Adventure's ruins: the wall's top
  seen from above, round pillars at the corners, and a tall wall face with
  arrow slits on every side seen from the south (outside under the south
  wall, inside under the north wall), paving inside. Its gates stay open.
  Nick's path there: thin rims "doesn't look like it has solid walls";
  fences, palisades and stone blocks lost to the keep ("the stone keep
  looks the best so far"); the Farming Game's crenellated castle was
  tried, then "go w stone keep". Nothing covers the fort: hills and peaks
  are drawn under it.
- **Harrowby** is a small round stone tower (no cottage: Chapter 1 has
  none). **Lamps** burn at the fort's gate and the bridges.
- **Rocks** are few: "the rocks are too numerous".

#### Chapter 1's battle: what drifts and what lives there

Ticket 1362, asked 2026-12-02 over two rounds of moving mockups: the
battle's own frames, picture look, with the effects and creatures laid
over them (kept in the session, never committed: they show bought art).
Why these fit the story is in the private repository's
`story/design/look-and-feel.md`, under the same ticket.

- **Drifting: autumn leaves, at full strength** (`leaves_autumn`), over
  **autumn trees**: Rogue Adventure's own red variant of the same swaying
  trees (its `animated-trees`' `_s_03` sheets), big and half-size, in
  place of today's olive ones. The grass stays green. Nick: "if we wanna
  have autumn leaves the trees should be autumn trees too otherwise where
  are these orange leaves coming from", then "A: autumn trees". Shown and
  not picked: the leaves half see-through, green leaves (as drawn,
  lighter, or in the trees' own yellow-green), light ash, and none.
- **Moving tiles:** as 0096 built them (the river, the swaying trees, the
  lamps), now with the autumn trees.
- **Creatures** (ByteWright's *Ambient Critters*, in its `forest_autumn`
  colours): **rabbits, a songbird, a duck and a butterfly**, on open plain
  (0096), startling as 1323 decided. Nick: "not a fan of the snail but I
  like the bunnies, songbird, duck, and butterfly, rest not so good" (the
  hare, the heron and the dragonfly were the rest). *Claude's starting
  rule:* about five on the map, two of them rabbits; the duck keeps to
  plain beside the river.
- **Cloud shadows too** (ticket 1521, *Cloud shadows* above): the
  shade drifts under the autumn leaves. Nick: "5 A".
- **No change mid-battle.** Of the leaves settling at a death and a gust
  at the boss's fall: "I don't like these examples". A change mid-battle
  is for a big turn of a later chapter, such as a blizzard rising or a
  volcano erupting, with snow or ash starting to fall (1363–1369 ask it
  for their own chapters).
- **The Playdate** shows the map still, as everywhere (0096, 1314).

### Particles and small touches

Ticket 1323, asked 2026-11-23 to 2026-11-27 over five rounds of moving
mockups: real Chapter 1 fights and walks captured from the game, with the
effects laid over them (kept in the session, never committed: they show
bought art). This is the third palette the chapter passes pick from, with
0096's *Moving tiles and effects* and 1322's ambient sound. Nick on
Stardew Valley (2026-11-23): "I see they have particle effect for hits
[...] we need to take some inspiration from here for giving the game more
life even if its not a direct 1:1 copy".

- **The art is ByteWright's**: the *Pixel VFX & SFX Mega Pack* for every
  burst, and *Ambient Critters* for the creatures, both from the *Everything
  So Far* bundle Nick bought on 2026-11-24 (licence and credit in
  `THIRD_PARTY_ASSETS.md`: any number of games, commercial or not; edits
  allowed; credit optional, and we credit ByteWright; no resale or
  redistribution of the files; no AI training). Each effect is a sheet of
  frames drawn by the artist, with its own frame times and anchor point in
  its `.json`, played once from the moment it starts; nothing is drawn per
  pixel by the game (ADR-0038). Round 1's free pack (Ninja Adventure, CC0)
  was turned down: "look for other asset packs with these particle effects
  these look bad … probably I want a high quality pack".
- **Only the picture look was shown.** Nick: "dont need to render glyphs
  look option for now". *Claude's starting rule:* the glyph look shows the
  same moments with the font's own marks (`*`, `+`, `•`, `°`) snapped to
  the text grid and fading by darkening, like the title's embers.

#### Hits in the fight

Everything the combat stage does today stays (the white flash, the shake,
the crit's stage flash, `HIT -8` and `CRITICAL! -27`); the bursts go on
top, starting at the strike's impact, at the target's near edge where the
blow lands, drawn at the stage's zoom (2× until ticket 1522, 4× since).

- **C: a burst for every blow, and a crit gets its own.** Nick: "C looks
  best but some of the vfx look weird", and on how busy: "many bursts but
  crit gets the star". No blood.
- **By kind of strike** (the pack's effect, variant, colourway and size in
  pixels before the stage's zoom):

  | Strike | What flies off | Effect |
  | ------ | -------------- | ------ |
  | Sword, spear, axe | a dense shower of sparks | `spark` `dense` `spark` 64 |
  | Bow | an arrow flies from the bow to the target, then a small star pops where it lands | `arrow` `standard` `stone` 32, then `impact` `light` `holy` 32 |
  | Gauntlet | a puff of dust off the target, and dust at its feet | `poof` `standard` `dust` 48, `dust` `small` `dust` 32 |
  | Fire | a small explosion that goes to smoke | `explosion` `standard` `fire` 48 |
  | A miss | dust kicked up at the dodger's feet | `landdust` `standard` `dust` 48 |
  | A crit (any kind) | a big four-point star with a snapping ring, under the kind's own burst | `crit` `standard` `spark` 64 |

  - **The arrow:** wood splinters (round 2) were "weird"; of a white
    thrust line, a ring hit marker and sparks only (round 3): "the thrust
    line should be reversed but all look p bad"; then, of the reversed
    line, a flying arrow and a lone star (round 4), the flying arrow.
  - **The fire:** the ember pop (round 2) was "weird"; of fiery sparks, a
    small explosion and a fire ring: "small explosion looks best but
    probably bigger"; it grew twice ("bigger", then "A notch bigger
    again"), to the size in the table.
  - **The crit's star and the miss's dust** were shown in round 2 and
    kept.
- *Claude's starting rules, not shown to Nick* (judge them in the Act 1
  playtest, 1064): an **ice** spell plays the same explosion in the pack's
  `ice` colourway, and a spell with **no element** in `arcane` (as does
  an element with no burst of its own yet: water, lightning, wind, oil);
  an **Absorb** strike plays the fire or element burst on the target and
  the heal (below) at its feet too, since it is the one healed (1333;
  1323 wrote "on the striker"); a strike that is **deflected or does no
  damage** still plays its burst. A fight's blows take the artist's
  takes of a burst in turn. In the glyph look the bow's arrow is a `•`
  flying to its target.

#### A heal and a level up

On the unit's tile on the map (where a heal's `+6` already shows), drawn
at the map's zoom. Nick: "B crosses + D rays".

- **A heal:** green crosses rise out of a glowing ring (`heal` `small`
  `heal` 48), as the `+6` shows.
- **A level up:** rays of light shoot up out of a ring on the unit's tile
  (`levelup` `standard` `holy` 48), as the EXP bar fills past 100, before
  the level-up page opens.

#### Under units' feet

On the battle map, as a unit walks (at the game's own walking speed), one
touch per tile it steps onto. Nick: "B. Light".

- **Plain and road:** a small puff of dust (`dust` `small` `dust` 24).
- **Forest:** the same puff, and a few leaves falling from the canopy for
  one loop of the pack's falling leaves (`leaves` `light` `nature` 32).
- **Water** (a foot unit wading): a small splash and a ripple (`splash`
  `small` `water` 24, then `ripple` `small` `water` 24).
- *Claude's starting rule:* thicket counts as forest; every other terrain
  (bridge, floor, fort, hills and peaks, buildings) has no touch, and a
  flying unit leaves none anywhere (1334). Tiles side by side play the
  pack's takes of a touch in turn.

#### Hits on the map (combat animations off)

With combat animations off, fights still resolve at once, with no stage;
the map now marks each blow that lands.

- **One drawn frame, not an animation:** the small white star
  (`impact` `light` `holy` 16, its third frame) pops on the struck unit's
  tile for a tenth of a second, at the moment of each blow, one after the
  other (Tamsin's hit, then Harl's counter). Nick's path: the round 2
  bursts, "small burst but not these vfx"; three smaller ones, "all look
  bad, the animation should be small and fast"; three tiny fast ones,
  "these are all multi step animations it should be one step"; then the
  one-frame pops, "1. Small white star", one per blow.
- *Claude's starting rule:* a miss shows no star.

#### Creatures on the map

0096 put ByteWright's critters on open plain (*Moving tiles and effects*).
This decides what they do when a unit comes near. Nick: "C. Startle and
run".

- **A critter on a tile next to where a unit steps startles** (the pack's
  `startle` row), **runs a couple of tiles away** over open plain, and
  settles again, as Stardew Valley's critters do.
- The pack's birds (robin, duck, heron, gull) hop and walk; none takes
  off. Only butterflies, bees and dragonflies fly.
- Never on a tile the rules use for a unit, and never under the cursor or
  a unit (0096: only on open plain; Nick: "its weird that there are
  animals being occluded by hills").

#### The Playdate

None of it: the Playdate (`Reduced`, 1314) keeps today's flash and shake,
and its map stays still (0096). Nick: "None".

### Element states, marks and reactions on the map

Decided 2026-12-17. Source: ticket 1440, asked from 2026-12-12 over
seven rounds of moving mockups on Chapter 1's grass, with the pictures
laid on the game's own frames (kept in the session, never committed: they
show bought art). The rules the pictures show are `magic.md`'s *Element
states on tiles*; this section is how they look.

#### Nick's words

> **Round 1** (wet, frozen, steam, charged, oily; the mark; the
> reaction; the unit's own element): "1 B has the right approach but
> would rather have ripples than splashes unless it's actively raining on
> the map / 2 maybe C with less fog since rn it reads as obscuring vision
> but it doesnt / 3 A looks best but isnt quote right... the steam should
> potentially cover the unit in Z ordering? and be more voluminous / 4 A
> looks best but somehow off... would like to explore other options / 5 C
> looks fine as is, maybe combine adjacent oil pools into one big one /
> 6 B / 7 A / 8 B, probably with a toggle in option and keybind to swap
> between no mark, only on enemies, or on all units"
>
> **Round 2:** "1) don't want any drop effects... and prefer adjacent
> tiles of puddles to merge together... basically just little ripples
> here and there from something unseen like wind or an infinitesimally
> small water strider or fish / 2) B looks best but still should be
> smaller, not as frequent... / 3) B looks best of these but we need some
> way to handle the visual and mental connection of 1) there IS a unit
> visible to the party (though blocking attacks) 2) while still showing
> that blocking attacks visually..... like maybe lighten the opacity for
> when there is a unit behind the steam?? just so it's apparent yes
> they're behind steam but you can def still see them rn its a little
> hard to notice them / 4) B and D look best... one more round / 5) no
> no... modify it so they don't have clear edges when adjacent / 9) A,
> with Vix tut / 10) V will be taken, but anyway, maybe near the danger
> zone / zoom toggles... top row I guess but not next to rewind / 11) any
> other option?"
>
> **Round 3:** "1) I think the rings should reverberate out and for some
> of them you are having them be outside the puddle which doesnt make
> sense bound them by the puddle / 2) A seems fine but if it's going left
> to right make it pick up on the adjacent tiles to be continuous and
> logical / 3) D / 4) probably E but using B rather than A and keep the
> rings inside the puddles rn they're escaping into the bottom part of
> the tile a lot / 5) this is the right direction but still needs more
> blending thought put into it / 10) A / 11) actually why aren't we
> embracing the action menus other games use for toggles? like hold RT
> and press a face button type stuff? we should do that for less used
> toggles. zoom and danger zone can prob keep their binds but this one is
> probably less used"
>
> **Round 4:** "1) I mean they should reverb across the whole large
> puddle, not as separate effects, like a natural puddle's physics / 2)
> looks fine / 4) it can escape on the top of the puddle a little bit,
> now it's too confined to the puddle... lets also see this compared
> against just the big field / 5) B / 11) A / 12) A"
>
> **Round 5:** "1) somehow still looks very unnatural, just keep playing
> with it / 4) A". **Round 6:** "we can always make engine changes as
> needed...." and "C looks best but wanna see one more round with other
> engine change mocks". **Round 7:** "sure G".

#### The art

All drawn by ByteWright, from the *Everything So Far* bundle (bought
2026-11-24): the *Pixel VFX & SFX Mega Pack* for the states and bursts,
*Spell Circles & Runes* for the marks. Their motion is the artist's;
where a picture is recoloured or its parts are drawn in layers, the rule
says so (the licence allows edits). Below, a pack effect is named as
*effect variant colourway size*.

#### The states on a tile

States that touch **join into one patch**: each state's picture is laid
on every tile that holds it, and again between every two such tiles that
touch, so a patch reads as one body of water, ice or oil, never as tiles.

- **Wet ground**: the thaw puddle (`thawcrack standard ice 32`, its
  first frame), laid twice on each tile, higher and lower, so the water
  fills most of the tile. Water and sea are wet by their terrain and look
  as they do. Every few seconds (about 3.6 s, *tunable*) one ripple
  starts at a spot in the patch and spreads across the whole of it:
  - only the pack's ripple **rings**, no drop or splash (`ripple`,
    small to large: `small` 16, 24, 32 and 48 px, then `standard` 64), in
    turn, about 0.12 s a frame;
  - recoloured to soft water blues a little lighter than the puddle, and
    drawn as **light over the water** (brightening it), not as lines;
  - **cut exactly at the water's edge**;
  - a fainter **echo** follows 0.45 s later;
  - when a ring meets the shore it **bounces back**, fainter, and the
    edge where it touches **brightens** for a moment, as if it lapped the
    bank.

  No rain splashes, unless it rains on the map (not a map effect yet).
- **Frozen ground** (a stored frozen state; frozen rivers and sea stay
  today's `ice`): the same patch as one **pale ice sheet** (the puddle
  recoloured pale ice), with the pack's white crack at each tile's
  centre. A faint cold mist (`coldmist standard ice 24`, about a quarter
  strength) drifts **left to right along each row of ice, tile to tile**,
  about 1.6 s a tile, every 4 s or so, and only over the ice. It never
  looks like it hides anything: frozen ground doesn't block sight.
- **Steam**: **billowing white clouds**: the pack's smoke cloud
  (`smoke standard smoke 32`) recoloured white, three at a time staggered
  so it keeps rolling. Steam is drawn **in front of** a unit standing in
  it. Over a unit it is **thinner** (60%, *tunable*) and the unit's
  **outline, in its side's colour, is drawn on top** of the steam, so the
  party sees who is there while the cloud still says no shot passes. Its
  HP bar and marks stay on top. Empty steam stays thick.
- **Charged ground**: on the wet patch, the pack's **big static field**
  (`staticfield standard storm 24`) with its **crackling ring**
  (`electric sparse ice 24`, fainter) on each tile. Both stop at the
  water's sides and bottom and may **rise a little above its top edge**.
- **Oily ground**: **one black slick**: the pack's calm pool
  (`lava calm void 32`) recoloured black, laid twice on each tile and
  between touching tiles, drawn in three layers: every pool's dark rim,
  then one **flat dark inside over every rim** (so no rim crosses the
  slick), then the pool's moving **sheen in its two tones** at each
  tile's centre. Only the patch's outside edge shows.
- **Burning**: as today (the `burning` terrain).

#### A mark on a unit

The runes pack's **16 px element marks** (`05_spells/status_marks16`),
looping, drawn **small in the tile's top-left corner** at half the map's
pixel size (the buff and debuff arrow keeps the top-right). Fire is its
`infernal` mark, Ice `frost`, Lightning `storm`, Water `ether`, Wind
`verdant` (a leaf), Oil `earth` (the pack has no oil mark; this brown one
is the nearest).

#### When a reaction fires

The pack's **burst** for the reaction on the struck unit, with the
reaction's **name rising over it** and fading, in the reaction's colour
with a dark outline. The mark shows until the hit, then today's hit, then
the burst and the name. With combat animations on, the burst plays on the
fight's stage at the strike and the name joins the hit text
(`MELT -15`); with them off, on the map.

| Reaction | Burst |
| -------- | ----- |
| Melt | `thawcrack standard ice 24`, under the unit |
| Vaporize | `steam single white 24` |
| Overload | `explosion standard fire 48` |
| Ignite | `emberburst standard fire 32` |
| Frozen | `freeze small ice 24` |
| Charged | `arc standard ice 32` |
| Brittle | `shatter small ice 16` |
| Washed off | `splash small water 24` |
| Swirl | `gust standard white 24` |

#### A character's own element

A named character's own element (`magic.md`, *Who carries which
element*) shows **on the map** as its mark, small and **still** (the
mark's first frame), in its tile's **bottom-left** corner, and beside its
element's line in the side panel and the unit info (1441).

- **A setting with three values: off, enemies only, all units.** A new
  game starts on **enemies only**. It is in Options, and on the battle
  map's toggles line like the danger zone.
- **Its key cycles it:** `2` in the right-handed layout, `9` in the
  left-handed one (`controls.md`, *Bindings*; `V` is kept for something
  else).
- **On a controller, a trigger layer:** hold the right trigger and press
  the left face button (`RT` + `X`); a tap of the trigger still zooms the
  map. While the trigger is held, a small guide names what each face
  button does. The layer is for the less-used toggles; Zoom and Danger
  zone keep their own buttons (`controls.md`, *The trigger layer*).
- **Vix teaches it** in the elements lesson (1478).

#### The glyph look and the Playdate

*The agent's starting rule*, not shown to Nick: the glyph look draws each
state with the font's own glyphs over the tile, in the state's colour,
and a mark as a coloured glyph in the tile's corner; the Playdate draws
the states as its one-bit patterns and the marks as small glyphs, with no
motion (1314).

### Units on the map (the glyph look)

*The glyph look is an option (*Which look the game is*, 2026-12-12):
these are that option's rules.*

- A unit is drawn as **two letters: an initial pair from its name** (`Al`,
  `Be`), in its **faction colour** (player blue, enemy red, ally green, neutral
  yellow) on the terrain background. **No faction backing.**
  - Generic enemies use the first two letters of their class (`Br` Brigand,
    `Ra` Raider, `Ar` Archer); named enemies and bosses use their name.
  - Content can override the pair (e.g. two party members named "Al…"). A
    duplicate pair within one side on a map is a content validation error.
- **Acted** units are **dimmed** toward the background; their initials keep
  their case (`Al` stays `Al`). The dimming is a brightness change, not a hue
  change, so "has acted" doesn't rely on hue alone. *(Changed 2026-09-28 from
  "lowercase and dimmed". Nick, after playing 0404: "seems after moving the
  initials for my units goes from i.e. Lo to lo I think it should just stay Lo
  but be shaded different (it already has this aspect so keep it like that)".
  ADR-0029.)*
- **HP bar:** a thin bar (2 px of the 16 px tile height) along the bottom of the
  unit's tile, **14 px wide, 1 px in from each side** (changed 2026-10-02,
  ticket 0039, from the full 16; built in 0441), filling left to right by
  current HP %. It's `hp_high` above 2/3,
  `hp_mid` above 1/3 and `hp_low` at or below 1/3 *(thresholds tunable)*. The
  unfilled part is dark. The bar's length carries the information, not only its
  colour.
- **Arrows at the map's edges** (ticket 0449, as for the bought tiles
  above): an arrow glyph (`→ ← ↓ ↑`) in the **cursor's yellow** in one cell
  of the middle tile of each edge the map goes on past (the tile's outer
  cell on the right, its left cell elsewhere), fading into the cell's
  background and back once a second; the terrain glyph or unit letter in
  that cell gives way to it. Only while browsing. The glyph look's view is
  35 × 30 tiles, so no map the game has today shows them.
- The **side panel shows the unit under the cursor**: name, class, level,
  HP, stats, weapon and combat numbers, under the terrain. That's where
  class and full numbers are read (*Side panel* below, ticket 0078).
- Class symbols (`†`, `»`, `}`, …) were tried and rejected: the font's symbols
  are too small and generic. Custom-drawn class icons may be explored later
  (ticket 1006); until then, initials are the rule.

### Cursor and selection

- **Browsing:** thin **corner marks** around the tile, in `cursor` colour,
  **pulsing between bright and about half brightness** (period about 1 s,
  *tunable*). Never fully off. Each corner is two 1-pixel arms, **3 px** along
  and 3 px down (decided 2026-09-27, ticket 0416; the bracket cursor in the
  0011 screenshots is replaced). The marks sit in the gaps the font leaves
  around letters, so **they never cover a unit's initials, including a
  neighbour's**.
- **Accessibility options** (picked in the Options menu, ticket 0805):
  - **Large corners:** the same marks with **4 px** arms.
  - **Tile glow:** no marks; the tile's background is tinted towards the
    `cursor` colour (up to about 30% at full brightness, *tunable*), pulsing
    the same way.
- **On picture tiles** (the bought tiles; decided 2026-10-13, ticket 0444,
  from rendered options). Nick, 2026-10-12, after playing Chapter 1: "the
  cursor is also a bit hard to see". Shown thick marks, marks with a dark
  edge, both together and a frame round the tile, he picked: "can we use C
  style [thick marks with a dark edge] for 1x and B style [thin marks with
  a dark edge] for 2x?"
  - **Map at 1× zoom** (until ticket 1522): corner marks **2 px thick and
    4 px long**, with a 1 px near-black edge round them.
  - **Map at 2× and 4× zoom:** marks 1 px of the art thick and 3 long,
    with an edge of 1 px of the art (so at 2× 2 px thick, 6 long and a
    2 px edge on screen; at 4× 4, 12 and 4).
  - The marks and their edge stay inside the tile. The marks pulse as
    above; the edge doesn't, so the cursor never fades into the ground.
  - **Large corners:** the same, one pixel longer.
  - **Tile glow** is not drawn on picture tiles. Nick: "for tile glow imo
    we deprecate it for the 2D style it's simply unsustainable to keep it
    around for this style but for glyph we might consider keeping it".
    And of the Options menu: "just hide it on options menu, it should not
    be selectable when graphics are 2D/picture mode". So while the map is
    pictures the `Cursor` row offers only `Corners` and `Large corners`.
    A player who had picked the glow sees the corner marks, and the row
    says `Corners`, until they pick again or go back to glyphs (*Claude's
    starting rule*). The glyph look keeps its glow.
- **Unit selected, cursor still on it:** arrows `►Al◄` replace the corner
  marks. *(Open, see below: as whole glyphs they would cover a neighbour's
  initial, as the brackets did.)*
- **Moving the cursor away from a selected unit:** a **path line** runs through
  tile centres from the **edge of the unit's tile** (never over its letters) to
  the destination tile, and **ends in a single arrowhead** on that tile. It's
  drawn under glyphs, in `path` colour. The arrowhead marks the destination;
  there's no separate cursor frame there.

### Threat arrows

Decided 2026-10-12, ticket 0055, on mockups drawn over the Chapter 1 map
with the bought art (five looks: curved lines, straight arrows, a mark
over each enemy, a red frame around each enemy, lines and marks). The rule
(which enemies, when) is in `turn-structure.md`, *Threat arrows*.

> [which look:] "B + C" [straight arrows, and a mark over each enemy] …
> [shown the two together:] "pls shift the exclamation mark a few more
> pixels up, rn it covers the enemy's head and looks weird" … [an enemy
> off the screen: A the arrow comes in from the screen's edge:] "A"

- **A slim straight arrow from each enemy to the tile**, ending in an
  arrowhead just short of the tile's middle. In the mockup: a 1-pixel red
  line with a 1-pixel dark edge each side, starting at the middle of the
  enemy's sprite; the arrowhead's two barbs are 4 pixels long (colours
  and sizes *tunable*).
- **A mark over each of those enemies:** a yellow `!` with a dark edge,
  **above the sprite's head, not on it** (Nick: the first mockup had it 4
  pixels lower, "it covers the enemy's head and looks weird"). In the
  mockup the mark is 3 pixels wide and 9 tall (a 6-pixel bar, a 1-pixel
  gap, a 2-pixel dot), centred on the tile, its lowest pixel 4 pixels
  above the tile's top edge (*tunable*, but it must clear the head).
- **An enemy off the screen:** its arrow **comes in from the edge of the
  map view**, along the same straight line. (Its mark is off the screen
  with it.) Chapter 1's map fits on the screen whole, so this is for
  bigger maps and the zoom (0439).
- Arrows and marks are drawn over units and terrain, so they are never
  hidden.
- *Claude's starting rules (Nick can veto):*
  - **The glyph look** gets the same arrows and marks, drawn over the
    glyphs. Nick saw only the bought-art look. One difference (ticket
    0448): there an arrow starts at the **edge of the enemy's tile**, not
    its middle, so it never covers the enemy's two letters (the path line
    starts at its unit's edge for the same reason).
  - The arrows are in the palette's `enemy` colour and the marks in
    `text_highlight`, both edged in `black`, so they follow the colour
    theme (ticket 0448).
  - The mark is drawn in front of a unit standing in the tile above, and
    on the map view's top row it is moved down to stay inside the view.
  - Neither moves or blinks.

**Changed 2026-11-17 (ticket 0908, before the Steam release):** three
rounds of renders over the Chapter 1 map, both looks. Round 1, four
tunings of today's arrow (thicker, a bigger head, brighter or deeper red,
starting at the tile's edge): "ur thinking too much in the box, several
games use a more 3D opacity effect with blinking and such for the attack
range tiles and for threats". Round 2, moving and see-through (breathing,
pulses flowing to the tile, a glowing core, the tile blinking): "these
are more creative but start to sacrifice readability … how do modern
SRPGs handle it?". Round 3, from how other tactics games do it (arcs like
Fire Emblem: Three Houses and Triangle Strategy, dotted arcs like
Wildermyth, arcs and a framed tile like XCOM 2's flank shield), still and
solid: "lets do I as default, K as option, and A as an option too".

- **Arcs by default:** each arrow is an **arc bowing up the screen** over
  what lies between, from the enemy (its tile's middle in the picture
  look, its tile's edge in the glyph look, as before) to just short of
  the tile's middle: a 2-pixel line with a 1-pixel dark edge, bowed by
  0.4 of the distance between the two, ending 4 pixels short in a filled
  head 6 pixels long (*tunable*: the engine's `grid::threat`, ticket
  3223).
- **An option, Arcs + tile:** the same arcs, and a 1-pixel frame in the
  arrow's colour inside the threatened tile, edged dark.
- **An option, Straight:** the straight arrows above, unchanged.
- The `!` marks are unchanged in all three. The Playdate draws the same
  shapes in black edged in white.
- The player picks in Options (`options.md`, *Threat arrows*).

### Range tiles

Decided 2026-11-18, ticket 0923, over three rounds of moving renders of
the Chapter 1 battle (a selected unit's ranges), both looks. Round 1,
from other tactics games: today's still tints, see-through panels (Fire
Emblem: Three Houses), edges only (XCOM 2), and the range spreading out
from the unit then shimmering (Advance Wars): "spread and shimmer looks
best but not in the first iteration so play around more with this as the
base". Round 2, four takes on it (a stronger shimmer, a bright ring
riding the spread, a glint band, the shimmer on the outline only): "D1
and D3 look best but I don't like how theres 2 outlines one for blue one
for red it looks amateur. I also saw some 3D like effects on another game
that I wonder if we can use". Round 3, one outline around the whole
range, with the stronger shimmer, the glint, each tile raised, or the
whole range a raised slab: "can have each of these as options I think,
and maybe H as the default". Asked whether players also get today's
still tints: "Yes, add Still".

- **When a unit is selected, its ranges spread out from it**, ring by
  ring, about 45 ms a tile and fading in over 90 ms, so the whole range
  is there in about a third of a second (*tunable*).
- **One outline around the whole range**, the move and attack tiles
  together: none where blue meets red. Each stretch is its tile's range
  colour, lightened.
- **The tint is lighter than before** (about 55–60% instead of 75%,
  *tunable*), and moves in one of these looks, picked in Options
  (`options.md`, *Range look*):
  - **Slab (the default):** a glint band sweeps across the range about
    every 2.4 s, and the whole range is a raised slab casting a dark
    shadow below and to the right.
  - **Shimmer:** a slow wave of brightness runs across the tiles.
  - **Glint:** the glint band alone.
  - **Raised tiles:** the glint, and each tile a raised panel, its top
    and left edges lit and its bottom and right edges shaded.
  - **Still:** today's 75% tints, nothing spreads or moves (above,
    *Colour*).
- *Claude's starting rules:* ranges that show without a unit being
  selected (the danger zone, an area skill's reach) show at once, in
  the same look, without the spread. On the Playdate's one-bit screen
  the ranges spread out as above and are otherwise unchanged (it has no
  see-through tints to shimmer or shade).
- **The objective's tiles are always marked**, under every other range
  and under whoever stands on them: an escape map's exit area (0319) and
  a Seize map's seize point (0488, after Chapter 3's throne was hard to
  see with its boss on it). *The agent's starting look* for the seize
  point: teal (`seize_point` in each theme), apart from the move, attack
  and heal colours, the exit's olive and a buffed unit's purple; on the
  Playdate, vertical lines, and a unit standing on it is drawn two
  pixels smaller so a ring of the lines shows round its tile.

### Attack forecast

Decided 2026-09-27, ticket 0404, over three rounds of renders (the ticket's
two-column `DMG 7+8 ×2` panel, a stacked panel, a wide box over the map,
then three strike-list layouts). Screenshot: `0404-forecast.png`.

> "from what you shown me, none are perfect but here's what I like from each
> / I like the bar representing HP in the forecast. / I like not having all
> upper case for the statistics / as for multi strike, I am leaning towards
> having them on multiple lines somehow... idk how in practice but like
> Strike 1 Strike 2 etc? maybe showing a total? and number of strikes? / we
> should also forecast with a glyph showing it will kill on which strike
> (assuming all hit)" … "strikes should be in order they happen like E / the
> death glyph shouldn't be a cross it should be a skull or an X or something"
> … "ok skull is fine.. seems good"

- While a target is chosen, the forecast **replaces the side panel** (double
  border, title `Forecast`): the attacker in the left column, the target in
  the right, names in faction colour, weapon names dimmed under them.
  *Added by 0463: when left / right swap the weapon, a `◂▸` mark before
  the attacker's weapon and `Left/Right weapon` in the bottom border
  (`combat-arts.md`, *Showing that left / right swap the weapon*).*
- **Mixed-case labels:** `HP`, `Hit`, `Crit`. A side that can't counter shows
  `--` for Hit and Crit.
- **HP bars:** `HP 19` and a short bar. The part of the bar the unit would
  lose **if every strike hit** (no crits) is shaded in `hp_low`. *Changed
  by 0480 (below): `HP 19 → 6` and a 12-cell bar on its own row.*
- **Strikes in the order they happen**, one per row, numbered down the
  middle: the attacker's on the left (`8 dmg →`), the target's counters on
  the right (`← 9 dmg`). `no counter` in the right column when it can't.
  After a separator, a **total** per side: `17 ×2` (damage of its strikes and
  how many).
- **Kill mark:** a small **skull**, pixel-drawn in `hp_low`, on the strike
  that makes a unit fall if every strike before it hit. Strikes after it are
  dimmed: they happen only if something misses.
- Effective weapons put `!` after `dmg` in the highlight colour; a broken
  weapon shows `(broken)` in `hp_low` under its name *(Claude's starting
  rule, not rendered for Nick)*.
- The Combat Arts list and art line (0414) go above this forecast; that
  ticket works out the combined box.

#### HP after the fight, and the weapon's uses (0480)

Decided 2026-11-16, ticket 0480, over two rounds of `frame-png` renders of
three fights (a plain exchange, a double with a counter, a kill) in both
looks. A friend's playtest of the Act 1 build had found the forecast "hard
to parse visually … i.e. for seeing how much expected HP enemy will have at
the end". Options shown: A, the HP now and after as numbers (Fire Emblem:
Three Houses' forecast gives each unit's remaining HP); B, a longer bar
whose lost part blinks (Into the Breach's health pips flash the damage to
come); C, the strikes folded into one damage line per side; D, labelled
columns down the middle (Fire Emblem's GBA forecast).

> [HP after the fight:] "A + B" … [the strike list:] "Keep strike list" …
> [the weapon's durability:] "beside the weapon, or under when a art is
> used which drains dura, and then shows uses depleting like hp" …
> [round 2, an art's cost:] "E. Numbers only" … [the rest of round 2:]
> "just make sure unless the HP is expected 0 it doesn't show 0 cells lit
> up. its confusing if you're expected to live with 2 hp left and it
> floors to 0 cells"

Example: Ellery (19 HP) attacks a Raider (28 HP) with an Iron Sword that
has 20 uses left. Each column reads, top to bottom:

```
Ellery          Raider
Iron Sword 20   Iron Axe 20
HP 19 → 6       HP 28 → 21
████▒▒▒▒▒▒▒▒    █████████▒▒▒
Hit  92         Hit  71
Crit 2          Crit 1
```

- **HP now → after, as numbers:** `HP 19 → 6`, the HP if every strike
  hits (no crits). The after number is in its HP colour (`hp_high`,
  `hp_mid`, `hp_low`, as the bar), and a unit that falls shows a `0` in
  `hp_low`.
- **The bar has its own row under it, 12 cells** (it was 5 beside the HP).
  The HP that would be lost **blinks**: shaded in `hp_low`, then full in
  the HP colour of now, and so on.
- **A unit that lives keeps at least one cell lit** (Nick, round 2): with
  2 HP left of 28 the bar shows one cell, never none. Only an after of 0
  shows no kept cell. The same holds for the HP it has now.
- **The strike list stays** as 0404 decided: numbered, in the order they
  happen, the skull on the kill, the totals.
- **The weapon's uses go after its name:** `Iron Sword 20` (the uses left,
  no `/20`; a spell's uses the same way: `Fire 10`). There is no row of
  its own any more, so nothing above the HP reads like HP.
- **An art that spends durability** shows the uses going down **on a row
  under the weapon**, like the HP: `Iron Sword`, then `20 → 16`, the after
  number in the highlight colour (round 2's E; F, with a second blinking
  bar, was not picked). The art's line at the top shows only its name,
  `Guard Break` (it read `Guard Break (20 → 16)`). An art that breaks the
  weapon shows `3 → 0`. Both columns move down a row, so the two sides
  stay level.
- *Claude's starting rules (Nick can veto):*
  - The blink is half a second shaded, half a second full, from the
    shaded half (*tunable*).
  - A broken weapon shows `(broken)` in `hp_low` on the row under it, as
    the art's cost does (0404's starting rule, moved).
  - The row under Crit stays for the affinity (`(resist)`, `heals 9`) and
    is blank without one; 0333's armour mark, if it adds one, goes there.
  - The Playdate's window gets the same lines in its 10-cell columns, the
    weapon's name fitted to its uses as below (`Iron S… 20`) and a
    10-cell bar on its own row; the lost part blinks between the checker
    and black.

#### Short weapon names (0498)

Decided 2026-11-17, ticket 0498, over `frame-png` renders of three
forecasts (Steel Sword against Fordwarden's Spear, Steel Gauntlets and
Houndmaster's Axe) on the PC and the Playdate. 0480 cut a name too long
for its uses with `…`; Nick, asked then: "use shortened names rather than
truncated i.e. Stl Swo / probably need some mapping from long to short
name". Options shown: A, vowels dropped (`Stl Swd`, `Hndmst Axe`); B, the
first word shortened and the kind kept (`Stl Sword`, `Hound Axe`); C,
seven letters for every weapon so the Playdate never cuts (`Stl Swd`,
`Hnd Axe`, `Irn Swd`).

> [style:] "B. First word shortened" … [a weapon whose name fits:] "Keep
> the full name"

- **A weapon too long for its line has a short name, written by hand**
  (`short_name` in the items file, translated like its name):

  | Weapon | Short name |
  | ------ | ---------- |
  | Steel Sword | Stl Sword |
  | Steel Spear | Stl Spear |
  | Iron Gauntlets | Iron Gntlt |
  | Steel Gauntlets | Stl Gntlt |
  | Houndmaster's Axe | Hound Axe |
  | Fordwarden's Spear | Ford Spear |

- **The forecast shows the full name when it fits** with the uses after
  it (`Iron Sword 20`, `Moonblade 30`), else the short name (`Stl Sword
  25`). The PC's 13-cell column fits every weapon one way or the other.
- *Claude's starting rules (Nick can veto):*
  - A new weapon whose name doesn't fit gets a short name in the same
    style; the content check refuses one wider than the line less its
    uses.
  - Where even the short name doesn't fit (the Playdate's 10 cells), the
    short name is cut with `…` (`Stl Sw… 25`); a weapon without one is
    cut by its full name (`Iron S… 20`).

### Side panel

Decided 2026-11-16, ticket 0078 (built by 0484). A friend's playtest of
the Act 1 build, passed on by Nick (2026-11-07): "Make stats easier to
see, rather than needing to go to unit info or leveling up (we can
workshop ideas)". Until then the panel showed the terrain, then the
unit's name, class and level, HP and faction, and the gold: no stats and
no weapon, though this page said it showed both. Nobody had decided to
leave them out.

Nick saw Chapter 1's map at its start, hovering Ellery and a Brigand, in
both looks, with: A. stats and weapon on the panel; B. combat numbers on
it instead; E. both together; D. a window over the map beside the unit;
and the Playdate's corner window with stats, and with stats and combat
numbers. (A key that flips the panel was offered for the Playdate; the
PC's panel has room for everything.)

> [which:] "E: A + B on panel" … [the same for enemies?] "if the
> standard for Fire Emblem is that you can open a stat panel on enemy and
> all info is not hidden then we can keep it the same" [it is: the GBA
> games open an enemy's stat pages, items included] … [the Playdate:]
> "probably stay as name + HP, but what button do you propose to switch
> to full window given we don't have many buttons avail on Playdate? I
> think it might be worth exploring but only if there's a good option
> available." [shown hold B + Up, no button, crank forward:] "No flip
> button" … [unit info shows Ellery's Def 4 without her Leather Vest's
> +2; fights use 6:] "can u switch armor during a battle? I don't think so
> right, so prob with gear" [right: armor and accessories change only at
> Preparations]

**On the PC, both looks** (the panel is the same in both), from the top:

```
Road
DEF +0  AVO +0

Ellery
Exile  Lv 1
HP 19/19   ##########
Player

Str   8     Mag   1
Dex   7     Spd   7
Def   6     Res   5
Mov   5

Iron Sword        20/20
Atk  13     Hit 104
Crit  3     Avo  14
AS    5

Gold 0
```

- **The terrain and the unit block stay as they were**: terrain name and
  bonuses; name in faction colour, class and level, HP with its bar,
  faction.
- **Then the stats**, two to a row: Str, Mag, Dex, Spd, Def, Res, then
  Mov. They are **the numbers a fight uses**: with the equipped armor and
  accessory (Nick: "prob with gear") and the timed effects, so Ellery's
  Def reads 6 with her Leather Vest, not 4. Unit info shows the same
  numbers (built by 0484 too).
- **Then the equipped weapon** (or attack spell) and its uses, as the
  menus' top border names it (`Iron Sword 20/20`).
- **Then the combat numbers**, two to a row: Atk, Hit, Crit, Avo, AS.
  They are the unit's side of any fight, before the target counts:
  - `Atk` = Str (Mag for a magic weapon or spell) + the weapon's might;
  - `Hit` = the weapon's hit + Dex × 2;
  - `Crit` = the weapon's crit + Dex / 2;
  - `Avo` = Spd × 2 + the avoid of the terrain the unit stands on (+15
    with a gauntlet);
  - `AS` = attack speed;
  
  by the formulas in `stats-and-combat.md` and `weapons-and-items.md`,
  with a broken weapon's penalties. The forecast still gives the
  numbers of one fight against one target.
- **The same for every unit**, enemies included (Fire Emblem shows an
  enemy's full stats too).
- *The agent's starting rules (Nick can veto; on the Act 1 playtest's
  checklist, 1064):*
  - Labels are dim, values bright; labels in mixed case as in the
    forecast. A blank row between the unit block, the stats and the
    weapon.
  - `Hit` shows above 100 when it is (Ellery: 104), and `AS` below 0
    (the Brigand's Iron Axe is heavy for him: `AS -1`), as the formulas
    give them; neither is cut.
  - A unit with no weapon or attack spell in hand shows `--` for the
    weapon, `Atk`, `Hit` and `Crit`; `Avo` and `AS` still show.
  - Stats raised or lowered by a timed effect are marked as on unit info;
    gear doesn't mark them.
  - Skill bonuses count when they hold in any fight: timed effects, the
    equipped weapon's passive, an ally's aura reaching the unit where it
    stands. One that holds only in some fights (when attacking, against a
    kind of unit) isn't counted, as the Preparations' speed line leaves
    out bonuses that only apply in a fight.
- **The Playdate doesn't change** (Nick: "No flip button"): the corner
  window stays name and HP, and the full numbers are on Unit info,
  from the map menu.
- **Not chosen:** combat numbers alone (B), a window over the map (D:
  it covers the units around the one under the cursor), a key that flips
  the panel.

**While a spell, item or skill is aimed** (decided 2026-11-17, ticket
1286). Nick saw Fire aimed at a forest and a Potion aimed at a hurt
archer with: (a) a block at the top of the panel (the name, the preview
line, a rule) over the tile and unit; (b) the same above `Gold`; (c) for
a heal on a unit, its HP line showing the change with the preview line
under it, and (a) elsewhere.

> [asked how (a) and (c) differ, then:] "I like C but I don't like the
> redundancy of showing HP 6 -> 17/17 as well as the line under it saying
> potion on test archer... I think just the top line is better for a
> potion use case. Otherwise, like A has it for inanimate objs like a
> forest is good."

```
Fire                              Road
Forest → Burning (1 round)        DEF +0  AVO +0
──────────────────────────
Forest                            Test Archer
DEF +1  AVO +20                   Archer  Lv 1
                                  HP 6 → 17/17 ##########
                                  Player
```

- **A heal or potion aimed at a unit** (the Heal spell, a Potion, an
  Elixir): the unit's HP line says it, `HP 6 → 17/17` in the highlight
  colour, its bar showing the HP the heal leaves, after the line. No
  block and no preview line in the panel.
- **Anything else aimed** (a spell at a tile, a skill at a unit): a block
  at the top of the panel, the name in the highlight colour, the preview
  line under it wrapped to the panel (never cut), then a rule; the tile
  and unit follow as when browsing.
- The line over the help bar stays as it is in both cases (*Screen
  layout*). Attacks and attack spells at an enemy keep their forecast,
  which replaces the panel.

### Portraits and battle art (bought)

Decided 2026-09-30, ticket 0021 (it replaces the 2026-09-25 rule that
portraits are 32×32 pixel art drawn by Claude with Nick). Nick judged
mockups made from store previews in our dialogue screen and a stand-in combat
scene: one artist with both kinds of art (SolaarNoble, Tiny Tales, Time
Fantasy), and CaptainSkolot's portraits next to another artist's battle
sprites.

- **Artist: Mega Tiles, "Tiny Tales" packs** (<https://megatiles.itch.io/>),
  hand-drawn pixel art, medieval fantasy. The core packs are *Tiny Tales 2D
  Heroes: A New Beginning* and *Heroes 2: Rebellious Souls* ($24.99 each on
  2026-09-30). Each hero comes with a face set, a large portrait, a big still
  battle image, a small animated battle sprite and a map sprite. The still
  battler packs (e.g. *Vol.5 Faith and Evil*, *Vol.1 Monstrous Uprising*)
  add classes with a still battle image and a map sprite but **no face**.
- **Bought 2026-10-02:** Nick bought Mega Tiles' whole "2025 Bundle Sale"
  (37 products, $99.99; his words: "I paid $100 for all these assets").
  It holds both Heroes packs, the Character Generator EX, the still
  battler packs Vol.1–5, *Gods and Gallants*, *Epic Monsters*, the map
  sprite packs, five 16-pixel tilesets (World Map, Overworld, Dungeons 1
  and 2, Tower), *Battlebacks Vol.1* (24 battle backgrounds), and some
  packs we don't use (a sci-fi set, a sci-fi UI kit, three 48-pixel
  terrain and tree packs in another style). The files are in the
  private assets repository, never in this one (ADR-0032, ADR-0040).
  The purchase record is in `THIRD_PARTY_ASSETS.md`.
- **What the real files are** (checked 2026-10-02; earlier notes came
  from store previews): a face is 48×48 pixels and a **bust is 80×80**,
  and **both come in the same 8 expressions** (neutral, smile, stern,
  sad, surprise, thinking, sly, unique), as single files and as a sheet;
  a map sprite is a 48×80 sheet of 16×20 frames (3 walking frames, 4
  directions); every tile is 16×16; a battle background is 336×248. Each
  pack ships its art at 1×, 2× and 3×: we use the 1× files.
- **No Claude-drawn character art.** Portraits and battle art are bought.
  Claude may only make **small edits** to bought art: recolours, a scar,
  spectacles, a missing expression made from an existing face. No new hair,
  clothes or bodies (that's redrawing).
- **Paid art is fine; Nick decides each purchase himself.** He doesn't want a
  price ceiling asked. Music and sound stay free (`audio.md`).
- **AI-assisted art is acceptable if a human has worked on it**, e.g.
  CaptainSkolot's "local generative tool for rough concepts, then refined by
  hand". Art that is AI output with no human touch is not. The Tiny Tales
  packs say no generative AI was used. If AI-assisted art ships, the Steam
  page discloses it (ticket 0903).
- **Every bought work is credited** on the credits screen (0808), even when
  its licence doesn't ask for credit (`audio.md` rule 3).

#### Dialogue portraits

- **The busts, at 4×, filling the frame** (decided 2026-10-02, ticket
  0039, "2C"; it replaces 0021's rule of the 48×48 faces at 5×, whose
  reason, that the large portrait has only one expression, turned out
  wrong on the bought files). Each Tiny Tales hero has an **80×80 bust in
  8 expressions**. The bust is cut to its **middle 64 columns and bottom
  64 rows** and drawn with square pixels at **4×**, which is exactly the
  256×256 pixels of the existing 32×16-cell frame, so the dialogue layout
  doesn't change. Against the faces: the whole hat and the shoulders show,
  and a face is about four fifths as big. **What the cut loses:** the tips
  of very tall ears or horns (the Fox Miko's ears) and the outer edge of
  the widest shoulders. A bust that sits off-centre may be cut a few
  columns to one side instead *(Claude's starting rule)*. Nick first saw
  the bust at 3× with empty space around it and asked for it bigger ("makes
  me think bust 4x might be possible"). Ticket 0711.
- **Expressions:** the five the dialogue needs (`neutral`, `happy`, `angry`,
  `sad`, `surprised`) are mapped to the closest of the 8 per character
  (0706). A missing one may be made by a small edit.
- **The Chapter 1 cast's faces** (decided 2026-10-04 and 2026-10-11,
  ticket 0706; each character's sheet in `assets-private/story/characters/` has the
  face and its expressions):
  - **Bought heroes:** the lead is the Male and the Female Fighter, Aske
    the Archer, Rue the Witch. The female lead's top is recoloured from
    pink to his coat's blue (Nick: "for lead yes recolor").
  - **Generator faces**, picked by Nick from three mockups each ("for
    Hollis A, for Tamsin B, for Maud C, for Dace A, for messenger A, for
    soldier B", "for harl I actually like c") and made by him in the
    Character Generator: Hollis, Tamsin, Maud, Harl, Dace, the Vigil
    `messenger` and the one `soldier` face of unnamed enemies. Harl's hair
    and beard are brown ("there isn't a good red brown color in the
    generator for the hair"); Dace has no ears drawn ("he didn't look good
    w/ ears").
  - **What the generator couldn't do:** hoods, headscarves, caps, wrinkles.
    So Maud's hood is down, Harl has no headscarf in dialogue, and Hollis
    and Harl look younger than they are.
  - **Maud's eyes are softened by Claude's small edit** (decided
    2026-10-15, ticket 0730). Nick, after playing Chapter 1 (0804):
    "Maud's eyes look too scary like they are cat-like like too skinny,
    too focused, they stare into my soul... maybe she needs different
    eyes". The generator's eyes gave her 2-pixel irises with a lot of
    white and a hard flick at the outer lid. He was shown all 8
    expressions beside Hollis and Rue, at the game's size and 2×, in four
    versions: two other generator eye shapes (droopy, angled), Claude's
    edit of her own eyes, and the Dancer hero's eyes. He picked **the
    edit**: each iris one pixel wider, a white catch-light in the near
    eye, and the outer flick of the near lid turned to the lid's brown
    shade. Her map sprite and combat picture are the Church Cleric's, not
    this face, so they didn't change.
- **Characters who fight and have no fitting bought art**: Nick wanted
  more packs in a similar style (2026-10-02: "help me locate some more
  itch bundles to fill in with a similar style for rest of cast"). What he
  chose is in *Fighters with no Tiny Tales art* below (ticket 0040).
  **Characters who never fight** may get a face from the Character
  Generator ("if these are non-battle units, I think the generator can
  work").
- **Characters no bought face fits** (in Chapter 1 likely Hollis, Harl,
  Maud and Crane): first Mega Tiles' **Character Generator EX** (bought
  with the bundle; version 1.2), a Windows program that makes new
  characters in the same style: a face with 8 expressions, a small animated
  battle sprite and a map sprite. Its licence (the same text as the packs)
  allows the characters it makes in a sold game. It makes **no big still
  battle image**, so in combat a generated character uses its class's
  still image. Version 1.2 has six kinds of outfit (soldier, rogue,
  brawler, commoner, traveller, simple dress), one wizard hat, beards and
  moustaches, and no hoods, helmets or glasses, so some faces aren't
  possible yet. Otherwise, or on
  top, Claude's small edits, or rewriting the character's written look to
  fit a bought face (see *Combat screen* below; Nick allows it, done in
  0706 after purchase). **No commissions**: Nick vetoed them as too
  expensive for single assets.
- **Where portraits appear** (unchanged):
  - **Conversations:** two full portraits, speaker on the left at full
    brightness with a double-line frame, listener dimmed on the right, name
    plates underneath, 3-line text box below.
    The text box sits at the bottom of the screen, its bottom border on
    the last row, also in full screen (a playtester, 2026-11-07, ticket
    0763); the portraits stand on it one row above, so they move down
    with it (*the agent's starting rule*; on the Act 1 playtest's
    checklist, 1064).
    Narration (no face, no name) sits in the same box from the same
    column as speech, on the first text row, in the dim narration colour
    (ticket 0740; it was centred before).
  - **Not** in the battle side panel or hover (Nick dropped the mini
    portrait). What the panel shows is in *Side panel*.
  - **Preparations, Loadouts:** a three-quarter face (48×48) at the
    start of each row that names another unit's item (Nick, ticket 0479;
    `weapons-and-items.md`, *Loadout (per unit)*).

#### Combat screen

- Nick expects **full-body art of the two fighting units** there, not
  portraits.
- **The art is the big Tiny Tales still battle images, moved by the game**
  (like the enemies in Final Fantasy VI or Dragon Quest): each fighter is one
  picture; the game makes it lunge to strike, flash on a hit, shake, and fade
  when defeated. The packs' small animated battle sprites are **not** used
  there. Scale, the exact motions and the rest of the scene are ticket 0413.
- **The two fighters always face each other** (decided 2026-10-02, ticket
  0038): a picture that faces the wrong way is mirrored. In the mockups the
  player's fighter stood on the left and the enemy on the right; the enemy
  was drawn as bought and so faced away, which Nick called the main thing
  wrong with them.
- **The fight fills the screen above the help bar** (decided 2026-10-11,
  ticket 0413).
  Nick first saw two mockups (0038), one in the box over the map and one
  filling the screen, and found both "a little off"; his worry about the
  big one was that it "won't be able to convey all the info", though
  "maybe it can work with some additional in-battle overlays or pop up
  messages". In 0413 he saw four layouts with the facing fixed: the box
  with and without a background, and the map pane as a stage with and
  without one. "1A or 1B not the 2 option but torn between A and B", then,
  after seeing both with the run-up and Harl: **"1B"**. Seeing it run in
  the game, he dropped the side panel too: "the side panel is somewhat
  useless in the fight scene... it has the same information... we can
  just stretch the whole fight scene over" it. So:
  - While a fight plays, the map **and the side panel** make way for the
    two fighters at **the map's 4×** (double size until ticket 1522, on
    the smaller screen) in front of a bought **backdrop**; the help bar
    stays. There is always a backdrop. The stage is the map view's whole
    height; the backdrop shows its middle 320 of 336 columns and the rows
    round where the fighters stand (a backdrop narrower than the screen
    at its zoom has its two edges drawn again, mirrored, to fill the
    width). Nick allowed keeping the side panel for
    the glyph look; the stage is drawn the same whichever map look is on,
    so it never shows it *(Claude's reading; say if the glyph look should
    get the old box back)*.
  - **A plate per fighter** under the picture: name, HP with a bar, and
    its damage, hit and crit for this fight (or "no counter"). The name
    lights up when that fighter is about to strike.
  - **The result** (`HIT -8`, `MISS`, `CRITICAL! -27`) pops up over the
    target's head. An art's or an active's name shows at the top.
  - **The player's fighter stands on the left**; if neither or both are
    the player's, the attacker does *(Claude's starting rule; the mockups
    Nick chose from were drawn that way)*.
  - With **combat animations off** (Options) fights aren't shown at all,
    as before.
- **The motions** (decided 2026-10-11, ticket 0413, on GIFs of both): the
  striker **runs up to its target and back**, like Fire Emblem GBA, not
  the short hop of Final Fantasy VI (Nick: "2B"). The rest was in every
  GIF he saw and is *tunable* in `stage/motion.rs`:
  - a target that is **hit** flashes white and shakes;
  - a target that is **missed** steps back out of the way and returns;
  - a **critical** leans back first, then dashes; the whole stage flashes
    white and the target shakes twice as hard;
  - a fighter that **falls** fades and sinks.
  - *Claude's starting rules:* a fighter striking from **two tiles or
    more away** (a bow, a spell) only steps forward a little instead of
    running up; a strike that **heals** its target (Absorb) moves nobody;
    a line spoken inside a fight (a boss's, last words) plays **over the
    stage**, not over the map.
- **Backdrops** (ticket 0413): Tiny Tales' *Battlebacks Vol.1* has
  desert, oasis, two fields, meadows, two mountains and wasteland, each
  at day, dusk and night; nothing indoors, no forest interior, no town,
  no bridge or water. *Claude's starting rule:* a fight on a **mountain
  or a peak** is in front of the mountains, **every other terrain** in
  front of the fields with the forest edge behind (so a forest, a fort, a
  bridge and a village all fall back to the fields). Which one is the
  terrain the **defender** stands on. The picture follows the map's
  light (ticket 0438): the bundle's own dusk and night pictures of the
  same place; a light the bundle has no picture for *(none today)* shows
  the day picture shaded like the map's ground *(Claude's starting
  rule)*.
- **Classes with no hero art use a still image** (updated 2026-10-04,
  ticket 0040; the full list is in *Fighters with no Tiny Tales art*
  below):
  - **Cleric:** the church cleric (*Faith and Evil*); she is also Maud's
    picture.
  - **Guard:** the church knight (*Faith and Evil*).
  - **Brigand:** Shironejiya's bearded axe bandit in its second colours;
    **Raider:** its armoured axe fighter in red (decided 2026-10-11,
    ticket 0413; it was the orc axe fighter). Both classes fight with
    axes and the picture's weapon must match, and of the headscarf
    bandits only the bearded one holds an axe (the others are bare-handed
    or hold knives). So Brigands look like Harl in other clothes. Nick:
    "2A but open to change as we progress in development".
  - **Rider:** Pixel Flag's Paladin (it was an on-foot lance fighter).
  0413 picks the exact images. None of these have faces; they're generic
  enemies or get a face from the Character Generator.
- **Named characters use their class's picture, recoloured to their own
  colours** when they have no picture of their own (like Fire Emblem GBA,
  where most named units share their class's battle animation in their own
  palette). Characters with their own hero art use it for both face and
  combat picture.
- **Who is recoloured in Chapter 1** (decided 2026-10-11, ticket 0413, on
  renders of each pair; Nick: "1A", "2A", "3A"):
  - **The Guard:** the Church Knight's gold trim, tabard and shield are
    **red for the Red Company's guard** and **faded Veyne blue for
    Hollis** (both recoloured, so neither is the bought white and gold).
  - **The Archer:** **Aske is the Archer hero as bought**; the **Red
    Company's archers** are the same picture with dark hair and red in
    their clothes, so they aren't her twins.
  - **The female lead's** top is blue, as in her portrait (0706).
  - **The Rider** (decided 2026-11-16, ticket 0446, on renders of the
    intro's fight shot): the **Red Company's riders** are the Paladin
    with its gold trim, lance and cloth in red, like their guard; **Tamsin**
    keeps the gold trim and lance, and her tabard and saddle cloth are a
    clear red, her own colour (she wore the Red Company's red). Nick, on
    three options (as bought, Veyne blue, faded brick red): "prob a bit
    more red than A or C", then the reddest of three.
  - A **class's picture is what the enemy's soldiers of that class look
    like**; a named character of the player's who shares it gets their own
    recolour *(Claude's rule for how the files are set up; in Chapter 1
    the only soldiers without a name are the Red Company's)*.
- **Sizes** (decided 2026-10-11, ticket 0413): the **Church Cleric (Maud)
  and the Church Wizard (the Mage class) are drawn at 1.25×**, like
  Shironejiya's pictures, so they stand as tall as a hero; the Church
  Knight is already that tall and stays at 1×. The heroes are 1×.
- **Face and combat picture should match** (Nick prefers visual
  consistency). Where a character's written look doesn't fit the art we
  can buy, the written look is rewritten to fit the art after purchase
  (0706), not the other way round. First case: **Rue** uses the Tiny Tales
  **Witch** for both, hair recoloured as needed.
- **Harl** (Chapter 1 boss) has no fitting picture in the Mega Tiles
  catalogue: the axe fighters are orcs, beasts or a minotaur, and a human
  knight would change his weapon (weapon type is a rule, so the picture must
  match it). The orc, the Dragon Knight and the Magitek dark knight were
  shown and not chosen. **He uses Shironejiya's bearded axe bandit**
  (ticket 0040, below), and his written look was rewritten to fit it
  (ticket 0035, `red_captain.md`): a headscarf and a bare-armed vest, not
  a kettle helm and mail.

#### Fighters with no Tiny Tales art

Decided 2026-10-02 to 2026-10-04, ticket 0040, on mockups of each
candidate beside the lead in a combat scene. Four search rounds covered
itch.io, the Unity Asset Store, GameDev Market, CraftPix, OpenGameArt,
BOOTH, DLsite, Nico Commons, SRPG Studio and RPG Maker material, the
long-running Japanese free-material sites, stock sites and AI-made packs.
Nick's words on the first shortlist: "I hate all of them... these all look
like shit". What the search was held to after that:

- **A battle picture is drawn side-on, so the two fighters face each
  other** ("I need them to be facing each other ideally"). A picture that
  faces the camera is out.
- **Sizes between 1× and 2× are allowed** ("maybe 1.5x or 1.25x"), so a
  picture from another artist can stand as tall as a Tiny Tales hero.
  Tiny Tales' own class pictures are drawn smaller than its heroes (the
  Church Cleric is 42 pixels tall, the lead 62; Nick: "the scale is
  slightly different than the hero character"), so they may be enlarged
  the same way. 0413 sets each picture's size on the real screen.
- **AI-assisted art only sparingly**: "not a huge fan of them unless we
  use them sparingly like for bosses or rare enemies". None is used today.

**Who uses what:**

| Fighter | Combat picture | Size | Map sprite | Source |
| ------- | -------------- | ---- | ---------- | ------ |
| Mounted classes (Rider, Lancer, Outrider, Iron Rider; Tamsin) | The **Paladin** (armoured lancer on a white horse), recoloured per character | 1.5× | MattWalkden's riders, red (ticket 0499): the **lance rider** for the Rider, Lancer, High Lancer, Iron Rider and Juggernaut, the **bow rider** for the Outrider and Windrunner; 24×24 frames, a little bigger than a Tiny Tales sprite | Pixel Flag; MattWalkden |
| A rider who got off the horse (0083) | Not decided yet (ticket 0089); the Paladin until then | 1.5× | The Tiny Tales knight on foot (Knight M1), named for every mounted class in the tileset's `on_foot` (0499); drawn once 0334 puts the rider's state in the map scene | Pixel Flag; Tiny Tales |
| Harl | The **bearded axe bandit** (`bandanna05`) | 1.25× | a Tiny Tales human | Shironejiya |
| Brigand | The **bearded axe bandit in its second colours** (`bandanna05_b`) (0413) | 1.25× | a Tiny Tales human | Shironejiya |
| Raider | The **armoured axe fighter**, red (`fighter04_a`) (0413) | 1.25× | a Tiny Tales human | Shironejiya |
| Other human bandits (none in Chapter 1; they must not fight with axes) | The **headscarf bandits** (`bandanna01`–`04`) | 1.25× | a Tiny Tales human | Shironejiya |
| Aske | The **Archer** hero, as she is | 1× | the Archer's | Tiny Tales (owned) |
| Maud (the keeper; Cleric) | The **Church Cleric** | 1.25× (0413) | the Church Cleric's | Tiny Tales (owned) |
| Crane | The **old hooded man with a staff** (`mage_old_m01`), with a spectacle rim added by Claude (a 21-pixel edit) | 1.25× | a Tiny Tales human | Shironejiya |
| Brawler | The **fist fighter** (`martial03`) | 1.25× | a Tiny Tales human | Shironejiya |
| Dace | The **dark knight** (`darkknight`): black horned armour, closed helm, red cape | 1.25× | a Tiny Tales human | Shironejiya |

- **JAPANweb's art can't be used.** The art Nick liked best was
  JAPANweb's *SRPG Studio ICON オリジナル版* (riders, pegasus, griffon and
  wyvern riders, fighters and a monk, side-on, with map sprites): "would
  prefer if we can use japanweb". Its terms forbid use outside SRPG
  Studio, so Nick emailed the artist on 2026-10-03. He answered by
  2026-10-04; Nick: "apparently the reason he said SRPG Studio only is
  because he modified the SRPG Studio assets... so we really can't use
  them". SRPG Studio's own terms lock its bundled art, and every edit of
  it, to games made with SRPG Studio, so his permission would not be
  enough. The table above is therefore the answer, not a stand-in.
- **Aske and the keeper were rewritten to fit the art** (Nick: "I don't
  have a major attachment to any story beats... whatever is lowest lift in
  your POV that makes sense"). Aske is a Brennish girl of 17 drawn as the
  Archer; her pointed ears are never mentioned (the world has no elves).
  The keeper, a man called Piers, is a woman called **Maud** drawn as the
  Church Cleric ("Piers reads as a man's name so I would like the name
  changed") *(the name Maud is Claude's; it can be changed in
  `names.ron`)*.
- **Dace is not the Samurai hero**: "this samurai is clearly female".
  The dark knight's helm hides his face, so his dialogue face comes from
  the Character Generator and need not match (an exception to *face and
  combat picture should match*).
- **Shironejiya's bald monk** (`martial01`) is kept for one of the
  Brawler's promoted classes ("I like both assets... maybe we can use one
  for a promoted class"); which one is that class's ticket's call.
- **Holder's axe fighter** (free animated battlers) is "ok but not for
  harl or brigands": only for a party member it happens to fit. Use only
  Holder's own designs, not the ones modelled on RPG Maker's characters.
- **Fallback already judged**, if art is needed for a boss or a rare
  enemy and nothing above fits: from cogabushi's AI-assisted side-view set
  Nick "doesn't mind much" the red-armoured captain with a battle-axe and
  the crescent-axe fighter.
- **The sources and their terms** (read on 2026-10-03 and 2026-10-04;
  each gets a row in `THIRD_PARTY_ASSETS.md` when its files come in):
  - **Shironejiya (白螺子屋)**, <http://hi79.web.fc2.com/>, free,
    hand-made. 「シェアウェア等への商用利用可」「使用するゲーム作成ツール
    は特に制限無し」「素材の加工、修正可」: paid games, any tool and edits
    are allowed. The game must carry a text with the site's name, its
    address and "the materials in this game may not be reused"; the
    credits screen and a bundled text file do that. No redistribution.
    Adult games may not use it commercially. The terms also say 「生成AIと
    呼ばれるツールの使用は不可です」 (tools called generative AI may not be
    used), which in context is about feeding the art to image generators:
    we never do that.
  - **Pixel Flag (ぴくせるふらっぐ商店)**, *ドット絵TRPGのコマ「クラスと
    モブ」全64種*, <https://booth.pm/ja/items/7851483>, ¥500. Commercial
    use and edits allowed, no resale or redistribution, no credit needed,
    "AI生成不使用の手打ちドット100％". Nick likes only its Paladin.
    **Bought 2026-11-16** (ticket 0446). The whole pack is ours, so check
    it before buying another picture: 64 chibi pieces about 40 px tall,
    most facing the viewer, which the side-on rule above rules out
    without Nick's OK. Turned to one side are a gunner and two archers
    on foot, and three riders: a mounted archer, a cavalryman with a
    sword, and the Paladin. The rest are knights and fighters
    (templar, dragoon, valkyrie, samurai, viking, pirate and others),
    mages and clerics, and townsfolk (king, queen, maid, villagers, a
    dog and a cat). The private library's `pixel-flag/INDEX.md` lists
    each one with its size.
  - **MattWalkden**, *Fantasy Battle Pack*,
    <https://mattwalkden.itch.io/fantasy-battle-pack>, pay what you want.
    "Royalty free commercial and personal license"; "No generative AI was
    used". Idle, move, attack and death in 4 directions ("as long as they
    are animated same as rest of our units MattWalkden looks good").
    Downloaded 2026-11-17 (ticket 0499); its licence file allows use in
    a commercial game and edits, never handing the files out on their
    own. The private library's `mattwalkden/INDEX.md` lists the whole
    pack: lance, sword and bow riders, armoured lance and axe knights on
    foot, spear, sword and axe fighters, an archer, a thief and a wizard
    (each in blue, green and red, most in three skin tones), plus a
    tileset and battle UI pieces. Check it before buying another map
    sprite.
- **Not usable, so nobody rechecks:** SRPG Studio's bundled art and every
  edit of it (its terms allow it only in games made with SRPG Studio);
  RPG Maker stock-character lookalikes; Fire Emblem fan sprites (reworks
  of Nintendo's art, no commercial grant); JAPANweb's sets (built on SRPG
  Studio's art, as he told Nick; the others are fan art
  of licensed series, or barred from money-making use).
- **Seen and not chosen:** the *SRPG Maker Asset Pack* on Steam
  (<https://store.steampowered.com/app/2819000/>, $17.99; 1998 graphics
  with mounted knights, dragon riders, map units and faces; "Makerシリーズ
  以外でも利用可・商用利用可"), in a 1990s semi-realistic style. Nick has
  the link; nothing is decided about it.

#### Act 1's new cast

Decided 2026-10-26 to 2026-10-28, ticket 0070 (Hedda and the Hound
lieutenant left to 0076). Nick judged mockups
in the scratchpad (never committed, ADR-0040): each candidate's bust cut
as the dialogue frame shows it, and their combat picture at double size
on the fields backdrop facing Harl or the lead. Faces that don't exist
yet were rough mockups put together from the Character Generator's part
images, as in 0706; Nick makes the real ones in the generator. Two
searches beyond the bundle (itch.io, BOOTH, GameDev Market, CraftPix,
the Japanese free-art sites, RPG Maker resources with open terms) found
Shironejiya the only close match in style, so more of its pictures are
used; its own faces are an older 48×48 style that doesn't fit our
busts, so they aren't.

The story part of this decision is in the private assets repository, `story/design/look-and-feel.md`.

**Nick's words:**

> [Round 1, Joss:] "mostly like the thief hero but if its a swordsman
> doesnt really work... the other battlers dont work for me at all. would
> suggest looking at other packs." [Gil:] "B face looks best but the
> battlers look very bizarre for this character." [Hedda:] "both
> portraits are ok but is there any in between rather than scantily clad
> (she almost looks naked) and totally full body armor...?" [During the
> round:] "u can also look at other bundles from itch and wherever else if
> our bundle doesn't suit the new chars..."
>
> [Round 2, the Thief's knife lengthened into a sword by an edit:] "well
> his blade is tilted down which is bizarre and the aliasing on the sword
> looks off so no" [Oriel:] "only C looks any good, I think zealot using a
> sword is a bit weird, and the wizard in A is black while his portrait is
> white what.... search some other packs" [Ragna:] "A or C I guess"
> [Crane:] "make him bearded, better to have bearded sheet than
> de-bearding a sprite. but A looks weird is he supposed to be bald? idk I
> picture him with hair"
>
> [Round 3, Crane:] "F Long hair" [Ragna:] "idrc whichever fits her sheet
> better" [Bosses' faces:] "Only if they speak"
>
> [Round 4, Shironejiya's pictures:] Joss "F Hound black", Gil "None",
> Hedda "keep looking.", Oriel "D Court mage"
>
> [On the bosses' pictures:] "please give me more insights into who each
> character is before asking me to pick each char. I frankly have not
> kept pace with the story"
>
> [Round 5, after a summary of each boss:] lieutenant "Search more";
> Greywater "the prior with the Shironejiya mage sprite, since the cleric
> sprite is a female and priors can't be female afaik" (then, asked
> which: "B Dark priest"); the champion "the valkyrie / blue knight looks
> best but is female. is it ok for the story?" (yes: nothing in the
> story fixes the champion's sex); bosses' faces "we can iterate on the
> face together using generator components, and you can tell me what
> components are necessary, and then I will use the generator program.
> Since your simulated generator does not work as well as you think it
> does."
>
> [Round 6, Gil with the Sagak fighter at 1.5× and 2×:] "1.75X with
> sharpening might look ok? I like it but it's blurry." (The blur was
> the store preview, pasted and scaled; the bought file is sharp pixel
> art at its own size.) Hedda and the lieutenant: "idc keep looking."

- **Generator faces are made by Nick from a list of parts.** Claude's
  mockups pasted from the generator's part images are rough; for every
  generator face still to make (Gil, Oriel, Crane, Ragna, and a boss who
  speaks) the chapter ticket gives Nick the parts (body, hair, eyes,
  facial hair, outfit, colours) and they iterate together; Nick builds it
  in the generator.
- **Gil's picture is bought by Nick** (paid art is fine, Nick decides
  each purchase). It is credited (`assets/data/credits.ron`) and listed
  in `THIRD_PARTY_ASSETS.md` when Chapter 4 imports it; its licence:
  commercial use and edits allowed, no redistribution or resale.

- **Ragna** *(Claude's pick)*: her sheet isn't written yet (0743), so
  the bun and traveller's coat, which suit an envoy on the road, over the
  long red hair and dress. 0743 describes her to match.
- **Crane's sheet** changes from clean-shaven to a full white beard and
  long white hair (Nick's call; it matches his combat picture).
- **Lesson for these questions:** say who a character is in the story
  before asking Nick to pick their look.

**Hedda and the Hound lieutenant** (decided 2026-10-28, ticket 0076).
New searches (Mega Tiles, Sagak Art and Shironejiya had nothing new;
itch.io, GameDev Market by hand, CraftPix, OpenGameArt, Unity, BOOTH,
DLsite and the Japanese free-art sites) were opened to any style once
Nick said so; candidates were shown as the stores show them, since
Claude's cut-outs of store previews left artifacts. Both picks are
AI-assisted, which Nick accepted for these two, so the Steam page
discloses them (0903); both are shown in their three-quarter pose, which
faces the other fighter and still shows the face (a pure side pose hides
it behind the weapon).

> [Round 1, our own art recoloured:] "Hedda still looks bad. I don't
> care about "style" just find ANY candidates at all." [Lieutenant,
> cogabushi's Captain:] "C looks ok but your recolor looks like shit
> ... just present without recolor"; "the pack seems ok..... I might get
> it, wanna see other alternatives since it is a style clash but if we
> have no other candidates then we can use it"
>
> [Hedda:] "stop suggesting to park her ... You need to either - adjust
> her to find something that actually fits (character sheet) OR work
> harder"
>
> [Round 3:] "battle axemaiden looks good enough to me from elie
> automata. If she has a good one for fitting Silas as well it would be
> good to check" [elie automata's pack characters:] "do you have their
> side portraits? since that's what we'd use for the battles right";
> "the axemaiden seems fine for hedda but im not convinced by the pack
> chars for silas"
>
> [Hedda's face:] "generator, but I wonder how much her being 44 is
> integral to the story, or if her being younger matters much, since the
> battler still looks young." [Her age:] "About 32" [Silas, after one
> more search:] "Bandit Brigand"

- **Hedda** is 32 now, Ragna's younger foster-sister, and her sheet's
  look follows the Axemaiden (`shieldbearer.md`). Her face is a generator
  face, not the pack's painted portraits (they clash with the pixel busts
  and look about 25).
- **Silas** speaks in Chapter 2's scenes, so he gets a generator face;
  his sheet's look follows the Brigand (`hound_lieutenant.md`).
- **Fallback already judged** for an axe boss: cogabushi's red-armoured
  Captain from *Pixel art-like style Enemies Pack 300+*
  (<https://cogabushi.itch.io/pixel-art-like-style-enemies-pack-300>,
  $28.80), "ok" as sold, not recoloured.

### Title screen

Decided 2026-10-12, ticket 0811, over four rounds of renders at the game's
size. Screenshot of the built screen:
[`0811-title.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/screenshots/0811-title.png).

Round 1 (A big block lettering on black; B thin letters from box-line
glyphs; C the game's font at 4×; D the lettering over a glyph scene with a
castle; E the lettering over a bought battle backdrop, at night or at
dusk; F the lettering with embers drifting up; a line under the title: A
none, B "an ASCII tactics game", C his own; the music: A at once, B faded
in):

> 1. probably E1 or E2 with maybe F as well. But I was thinking probably
> have a distinction between Visions and Of. The Shuyi looks good but Of
> should not have same importance as Visions. We probably need to nail
> down the backdrop.
> 2. A
> 3. A

Round 2 (lettering L1 "VISIONS of" on one line, L2 "of" in the text font
between hairlines, L3 a small "OF" between two bars; nine backdrops side
by side; the embers over a backdrop: A as shown, B fewer or slower, C
none):

> 1. I like L1 and L3. Can I see lowercase of with the lines?
> 2. rotate between them on launch imo. Other than 7 and 8 probably.
> 3. A and we might tune it a bit later but it looks more dynamic than a
> static background this way

Round 3 (L4, a lowercase "of" between the bars; the rotation's rules):

> 1. can we make the of the same color as visions
> 2. yes sounds good

Shown `of` pale with the bars gold, and with the bars pale too:

> I like pale of, gold bars btw

- **The logo is block lettering in three rows:** `VISIONS` in pale
  letters, a small lowercase `of` between two short bars, and `SHUYI` big
  below, shaded from pale gold at the top to brown at the bottom. Every
  part has a dark edge down and to the right, so it reads on any backdrop.
  Each block is 8 screen pixels. `of` is the same pale colour as
  `VISIONS`, and the two bars are gold.
- **No line under the title** (Nick: "A"). "an ASCII tactics game" is
  gone.
- **Behind the logo is a bought battle backdrop** (Tiny Tales *Battlebacks
  Vol.1*), filling the screen above the help line, its edges mirrored to
  reach the sides as in fights.
- **The backdrop changes with each launch** (Nick: "rotate between them on
  launch"). The pool is seven pictures: Fields A at dusk and at night,
  Fields B by day, at dusk and at night, Meadows at dusk and at night.
  Mountain B at night and Wasteland at night are out (their mirrored edges
  looked wrong). *Claude's starting rules, which Nick agreed to ("yes
  sounds good"):*
  - One backdrop per launch, picked at random, never the same one twice
    in a row. Example: the game opens on Meadows at dusk; quit and start
    again, and it is any of the other six.
  - It stays for the whole launch: back from a battle or Game Over, the
    title shows the same picture.
  - The lettering is the same on every backdrop.
- **A campfire burns in the bottom-left corner, and embers rise from it**
  (ticket 0922, below). The 0811 sparks (46 dots drifting up the whole
  screen) are gone: the embers took their place.
- **The title music starts at once** on the first press, as before (Nick:
  "A"): the song's own opening is quiet and rising.
- **Layout:** the logo at the top; under it the menu, or `Press any key or
  button` with its two pictures on a dark band so it reads on a bright
  backdrop; a notice under the menu on a band too; the help line on the
  bottom row, which the backdrop doesn't cover.
- **The logo follows `title.md`'s precautions**: plain block letters, no
  sword or tree built into it. (The ticket's "crossed swords" idea was not
  offered for that reason.)
- **A copy of the public repository** shows the logo over a flat
  placeholder: the bought pictures aren't in it (ADR-0040).
- The intro cinematic's last shot (`title-screen.md`, *Intro cinematic*)
  and the Game Over animation (ticket 0830) use this logo.

#### The campfire, its embers and its crackle

Decided 2026-11-18, ticket 0922, over two rounds of moving renders of the
real title with the bought backdrops, and 30-second recordings to listen
to. Screenshot of the built screen:
[`0922-title.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/screenshots/0922-title.png). Nick, on the 0908 sparks: "we can probably enhance the title screen
some more in general, with additional sfx (fire burn) ambience and a
sprite of a campfire or smth which fades out when the cinematic plays
too".

Round 1 (the fire: 1 Idylwild's stone ring, 2 the same with smoke, 3
ArlanTR's bright outlined flames, 4 crad's crossed logs, 5 the bought
brazier; where: left of the menu at 3×, under the menu at 2×, the corner
at 4×, beside the logo at 2×, two either side of the menu; the embers:
today's sparks, rise, few, tall, mix; the crackle: his own two Freesound
picks, raw and at three compressor strengths, after "I want less popping
and a higher volume base sound I think he said to use a compressor for
that"):

> 2 Idylwild + smoke; Corner, 4×; [the embers:] render each with my prev
> selections

Round 2 (the five embers again with that fire and place; the loudness
under the song: 6, 12 or 18 dB under; the fade: with the picture, the
sound lingering, a slower fade, the crackle staying):

> [Embers:] Rise. [Crackle:] 2 light, and make sure it's volume controlled
> so it mixes well with the title music and doesn't overtake it.
> [Loudness:] prob in between -12 and -18 somewhere around there.
> [Fade:] With the picture.

- **The fire** is Idylwild's *Chromatic Campfires* (CC0), the orange fire
  in its ring of stones with a column of smoke over it, four frames
  (`assets/title/campfire.png`). It stands in the **bottom-left corner**,
  4× (104×208 screen pixels), on the row over the help line. A frame
  every 140 ms, and it flickers a little darker now and then *(both
  tunable)*. With idle motion off (Options) it stands still on its first
  frame and no embers rise *(Claude's starting rule)*.
- **The embers rise from the fire** ("Rise"): 26 dots and stars in warm
  colours, each from near the middle of the flames, 6 to 11 rows a
  second, drifting a few cells to one side and swaying; bright for the
  first half of their rise, then fading out 8 to 15 rows up *(all
  tunable, `title/glyph.rs`)*. They show from the first frame, before the
  first press too, as the sparks did.
- **The crackle** is HECKFRICKER's *Campfire 02* (Freesound, CC0), 40
  seconds of it looped, under the light compressor Nick picked (4:1) so
  the bed is louder and the pops quieter. It plays about **15 dB under the
  title song** ("in between -12 and -18"; the cue's volume in
  `audio.ron`, *tunable*). It starts with the song, on the first press.
- **They go with the picture** ("With the picture"): when the title goes
  idle, the fire and the embers go to black with the logo and the
  backdrop in 0.2 seconds, and the crackle fades out over the same 0.2
  seconds; the cinematic then comes in as before. On the cinematic's last
  shot, the logo, the fire is back, and so is the crackle (in the
  silence after a skip too) *(Claude's starting rule: the logo shot is
  the title's picture)*. Starting a game fades the crackle out the same
  way.
- **The Playdate's title** stays as it is for now (Nick: "decide later,
  followup ticket"): ticket 0924.

### Game Over screen

Decided 2026-10-13, ticket 0830, over two rounds of renders made with the
game's own renderer: five moving ones, then two stills.

Round 1 (what moves: A the battle fades to black, `GAME OVER` fades in, the
logo small and gray under it, as Fire Emblem's plain fade; B the battle
stays, dark, with a black band and red words, as Dark Souls' `YOU DIED`; C
the title's gold logo drains to gray and its sparks die; D the logo
crumbles away. Behind it: A black, B the lost battle, darkened. How long:
A two to three seconds and any press skips, B the same with no skip, C
about five seconds and any press skips):

> 1. A but align the GAME OVER with the logo better...
> 2. A
> 3. A

Round 2 (the logo at its title size, so the words and the logo are the
same width: A1 the words on top and the logo under them, A2 the logo on
top and the words under it):

> A2

- **The lost battle fades to black**, then **the logo fades in** where the
  title screen has it, at the same size, **drained to gray**; then the
  words **`GAME OVER` fade in under it in gold**, in block lettering as
  wide as the logo, their edges in line with its edges. Then the menu
  (`Rewind` while a charge is left, `Retry Battle`, `Title`) and the help
  line are there.
- **Black behind it** (Nick: "A"): nothing of the battle is left once it
  has faded. No backdrop and no sparks.
- **It takes two seconds** (Nick: "A", the short one): the battle is gone
  after 0.7 s, the logo is there from 0.6 s to 1.4 s, the words from 1.1 s
  to 1.9 s (*the split is tunable*, `game_over/glyph.rs`).
- **Any press skips it** (Nick: "A"): a key, bound or not, or a controller
  button jumps to the finished screen. That press does nothing else.
  Example: the cursor will be on `Rewind`; pressing Confirm during the
  fade shows the menu and does not rewind; the next Confirm does.
- **The menu can't be used before the end**: it isn't shown until then.
- The `defeat` music plays on through it, as before (`audio.md`); the
  animation is in time with nothing.
- *Claude's starting rules:*
  - Backing out of the rewind screen returns to Game Over as it was left,
    without the animation playing again.
  - The skip makes no sound.
  - The menu appears at once at the end; it doesn't fade in.
  - `GAME OVER` is a picture, like the logo
    (`assets-src/title/game_over.txt`), so it reads the same in every
    language until a language brings its own (ticket 0831).

### Descriptions in lists

Decided 2026-10-14 (ticket 0429). When you move the cursor over a line of
a list where you choose what a unit does, the menu box tells you what that
line does, on its own row under the list:

```
┌─ Iron Sword 20/20 ─────────────┐
│ Flowing Cut     −2 dur  E      │
│ Guard Break     −4 dur  D      │   ← the cursor is here
├────────────────────────────────┤
│ +10 hit; no counter            │
└────────────────────────────────┘
```

- The row is inside the same box, under a rule, and changes as the cursor
  moves. The name isn't repeated there: only what it does, in the normal
  (white) text colour.
- The box is as wide as its longest line or description, so it doesn't
  change size as the cursor moves.
- **Greyed-out lines can be read too:** the cursor stops on a line you
  can't use right now (`no uses left`, `out of range`, `broken`), shown as
  a dimmer bar, and its description shows. Pressing confirm on it does
  nothing. Example: the knight has spent all 3 Braces; the cursor can
  still go to `Brace  0/3  no uses left` and read `self: Def +5 Res +5`.
- The text is built from the game's own numbers (`+10 hit; no counter`,
  `self: Def +5 Res +5`), so it always matches the rules.
- Where it applies: the `Skill` menu and the `Arts` menu (0429). Later
  lists follow the same rule: the spell list, the preparations lists and
  the promotion choice.

### Places behind conversations

Decided 2026-10-15 (ticket 0029). Nick, after playing Chapter 1 (0804):

> "probably the conversations should have some kind of background imagery,
> similar to a cutscene... like even just Dace pacing a castle or
> whatever... and then flip to the conversation portraits with the
> background opacity lessened or otherwise darkened... it would set the
> mood better than portraits against black background"

He was shown real frames of the Chapter 1 conversations with the bought
portraits over: black with the place line (today); the place drawn in the
map's glyphs; the bought side-on painted backdrops (*Battlebacks*); a
top-down place laid out from the bought tilesets; the battle map itself;
and two moving openings (the lead and Hollis sparring in the yard, then the
talk over the darkened yard; Dace pacing a stone hall). His answers:

> [the look:] "probably E [a short moving scene, then the talk over the
> place, darkened], and C [a still backdrop] where E is infeasible. Glyphs
> if the player chooses it (or on playdate, I guess?) though with E, it
> seems it takes too long to get to the conversation, like conversation
> with Hollis and lead could probably start after 1/2 the current time it
> takes"
>
> [what picture:] "if the conversation is outside of battle, like we're
> using an omniscient view, then use the tileset that is appropriate. if
> it's taking place before or during or after the battle, then the battle
> tileset... this should be obvious"
>
> [when the moving part plays:] "Only where the script asks"
>
> [talk during a battle:] "The battle map, darkened"

- **Every conversation is drawn over its place, darkened.** The portraits,
  name plates, text box and place line are drawn as today; the black
  around them shows the place instead. The place is a top-down map, seen
  from above as the battle map is (the "omniscient view").
- **Which place:**
  - **Talk away from a battle:** a place laid out from the bought tilesets
    for that scene (a yard, a hall, a road), the same art and scale as the
    battle map.
  - **Talk just before, during or just after a battle:** the battle map
    itself, at the spot where the talk happens. During a battle (the
    boss's lines, death quotes, a turn's line) it is the map being played,
    darkened, with its units as they stand.
- **A short moving opening, only where the script asks.** Before the first
  line, the characters move in the place at full brightness (the lead and
  Hollis trading blows; Dace pacing alone), then the place darkens and the
  talk comes up over it. It is short: Nick found the mockup's (3 s of
  movement and 0.5 s of darkening) twice too long. Scenes the script
  doesn't ask for one open straight on the darkened place.
- **The look follows the map look.** With *Map look: Glyphs* (Options), and
  on the Playdate, whose look is the glyphs (`playdate.md`), the place is
  drawn in glyphs, as the battle map is; with *Pictures*, in the bought
  tiles. It is the same place either way.
- **No bought painted backdrops behind talk.** The *Battlebacks* stay the
  combat screen's backdrop (*Combat screen* above).
- **The place line stays** (`@caption`, today's top line: "Harrowby, the
  Thornmarch").
- **Chapter 1's places** (`assets-private/story/chapters/ch01.md`):

  | Scene | Place | Moving opening |
  | ----- | ----- | -------------- |
  | `ch01_intro` (the letter) | Harrowby, the yard behind the lead's rented house, dawn: a new tileset place | the lead and Hollis spar |
  | `ch01_prebattle` (the Red Company) | the battle map, at Harrowby by the chapel | none |
  | the battle's scenes | the battle map, as it stands | none |
  | `ch01_victory` (after the fight) | the battle map, at the toll-fort, noon, with the party where the battle left them | none: the field fades into the darkening |
  | `ch01_tbc` (Veyne Hall) | Veyne Hall, the lead's father's old study, night, darkened less (60%) | Dace paces |

**Round 3** (Nick, after playing Chapter 1 again, 2026-10-16; ticket
0738):

> [the sparring, ~1.5 s:] "they can spar for maybe 2s... anyway an issue
> is that they are yellow outlined? don't think I signed off on that, I
> want them with no outline."
>
> [Dace pacing, ~1.5 s:] "Longer"
>
> [the study at night, night light and 40%:] "Darken less in this scene
> only"
>
> [after the win, the empty toll-fort, darkened:] "show who's left
> standing, and fade to the darkened, rather than being darkened
> immediately, it looks like early morning not noon."

He kept the yard, the study and battle lines over the darkened live
battle as they were.

- **The people on a place have no outline.** The characters of an opening,
  and the party after a battle, are on no side: no outline in any side's
  colour in the pictures look, their label in the text colour in the glyph
  look, the letters alone on the Playdate; no HP bar and no marks.
- **The sparring lasts about 2 seconds; Dace paces about 2.4 seconds** (to
  the far wall, back, and half way across again).
- **A scene's place can be darkened less than the rest.** Its `@place`
  line says how bright (`@place veyne_study 12,7 bright 60%`); without it,
  the usual 40%. In Chapter 1 only the study is lighter, at 60%.
- **After a won battle, the field shows who is left standing**, where they
  stood when it ended. The enemies are gone (the battle was won), and so
  is anyone who fell. This replaces "the battle map with nobody on it" for
  the scenes after a battle; before a battle the field is still empty.
- **After a won battle, the field fades into the darkening:** it shows at
  full brightness, darkens over 0.5 seconds, then the first line comes up,
  as after a moving opening. Confirm skips to the line.
- **The victory at the toll-fort is at noon**, as the beat sheet says
  (`ch01.md`, *After the fight*). The battle map already had the noon
  light; it read as early morning because it was darkened at once.

**The faces over a darkened place** (decided 2026-11-18, ticket 0739).
Round 3 asked why the faces were darkened with the place. Nick was shown
real frames of the yard and the study with the bought portraits: the
listener not dimmed, dimmed to 80% or as today (55%); faces at full
brightness, hidden or dimmed during narration; and the place at 40%, 50%
and 60%. His answers:

> [the listener:] "I have no problem with the listener face as it is
> today. the concern is that the ambient lighting bleeds into the dialogue
> boxes. like in the study"
>
> [narration:] "again no concern here"
>
> [the place:] "this is not the problem. the problem is the study has its
> dialogue boxes being a ridiculously low brightness." (seen in the web
> build)

- **The listener stays dimmed as today** (about 55% of full colour), and
  so do both faces while a narration box is up.
- **The place stays at 40%** (the study at 60%, above).
- **The place's light never reaches the faces, the name plates or the text
  box.** The study's night light shades the floor and walls only. Nick
  saw them dark in the study in the October playtest's web build; today's
  web build and desktop window draw them as bright as over the yard
  (checked 2026-11-18, and Nick confirmed it was the old build).
- The title cinematic's talk shots are drawn by the same skin, so they
  follow these rules. They are never faded as a whole: the cinematic
  fades in from black only at its start, over a map shot.

*Claude's starting rules (Nick can veto):*

- The place behind the talk is at **about 40% of its brightness**, a
  little darker than the dimmed listener's portrait, so the faces stand out
  (tunable). The study at Veyne Hall is at 60% (round 3, tunable).
- A moving opening lasts **about 2 seconds** of movement (round 3: the
  sparring 2.05 s, Dace's pacing 2.4 s), then the place darkens over **0.5
  seconds** and the first line starts (tunable). A press of Confirm during
  it skips to the first line.
- The opening's characters are their map sprites (their glyphs in the glyph
  look), walking at the battle map's walking speed.
- Who is left standing after a battle is **the player's units still on the
  field**: not allies, not a unit down at 0 HP. They face the camera.
- Every scene played straight after a won battle fades in that way (a
  chapter's victory scenes, a side quest's), unless it starts on black or
  with its own moving opening.
- The intro and victory scenes of a chapter use the battle map only when
  the script names it: a scene like the letter, at dawn away from the
  field, gets its own place. In Chapter 1 that is the table above.
- A place is lit like its time of day (dawn, noon, night) with the battle
  map's lighting (ADR-0058) where the pictures have it; the glyph look has
  no lighting.
- A scene with no place named keeps today's black.
- The four scene music picks (`audio.md`, *Chapter 1's cues*) are asked
  about again once these scenes are in the game (Nick: "I want to see how
  the cutscenes would play out with this ambience").

### Dialogue log

Decided 2026-10-14 (ticket 0729). Nick, playing Chapter 1 (0804):

> "we should have a chat log, accessible via key shortcut, optional
> binding. when a conversation plays, press chat log button and able to
> scroll thru messages, hover to see the portraits and that dialogue how it
> was, click to skip back (with option to skip forward again to latest seen
> point). Also if we add VA then it will play the voice again."

He was shown three looks rendered over the Chapter 1 opening (the scene
behind showing the highlighted line with the log under it; a full-screen
list of names and text, like Fire Emblem: Three Houses' Log; a full-screen
list with each line's face) and picked **"C: full-screen with faces"**.
The other answers: replies passed on the way back are **"Asked again"**;
the log holds **"This scene"**; jumping forward: **"Both"** (pick a dim
line, or a *Back to latest* row); voices: **"also on hover with option to
disable this behavior"**; the title cinematic: **"No log there"**. The key
is in `controls.md`, *Dialogue log*.

- **The log fills the screen**, over the scene (and over the battle map
  when a scene plays during a battle). Each line the player has seen is a
  row: the speaker's **face as it was at that line** (the portrait's
  picture at 1×, with that line's expression), their name, and the text.
  Narration has no face and no name, in the dim narration colour. A reply
  the lead picked shows as the lead's line, starting `> `, with their face.
- **The cursor** starts on the line on screen and moves with the cursor
  keys; the list scrolls to keep it in view. The help under the log names
  the keys: move, jump to this line, close.
- **Confirm jumps to the highlighted line:** the log closes and the scene
  is back at that line, with the portraits, expressions and caption it had
  then, and plays on from there.
- **Jumping forward:** after a jump back, the lines seen past it stay in
  the log, dimmer. Confirm on one of them jumps forward to it. The last
  row, **Back to latest**, jumps to the furthest line seen. Example: Mia
  reads ten lines, opens the log, jumps back to line 7, reads on to
  line 8, opens the log again: lines 9 and 10 are dim, and *Back to
  latest* takes her to line 10.
- **A reply is asked again.** Jumping back to a line before a reply drops
  the reply and every line after it from the log; jumping forward goes
  only as far as the line the reply answers. Reading on, the replies come
  up again and any one can be picked. (Replies never change the story,
  `assets-private/story/outline.md`, so this is always safe.)
- **This scene only.** The log starts empty when a scene starts.
- **Cancel closes the log** and the scene goes on where it was. Nothing
  else closes it.
- **Voices** (when the game has them, ticket 0720): jumping to a line plays
  it as the scene always does, voice and all. **Moving the cursor onto a
  line plays its voice too**; an Options setting turns that off
  (`options.md`, *Voices in the dialogue log*).
- **No log in the title screen's cinematic**: it plays by itself.

*Claude's starting rules (Nick can veto):*

- A text box too long for one page is one row of the log, in full. The
  line still typing out when the log opens is in the log in full.
- Lines passed with *Skip scene?* aren't in the log: they were never read.
- Jumping to a line starts its text from the beginning, typing out as
  usual. The music is the music that was playing at that line.
- *Back to latest* is only there after a jump back (when the line on
  screen isn't the furthest one seen).
- The log sounds like a menu: opening it, moving the cursor and closing it
  make the menu sounds.
- While a scene plays, the text box shows the log's key next to the
  Confirm key (`b log   f ▼`). With no key, it shows nothing.

### The world map

Decided 2026-10-29, ticket 1007, over five rounds of rendered mockups
(the real font and palette; the picture look over the bought world-map
tiles, kept local). Nick's words:

> Markers: "for glyph look, symbol plates look best. make sure we also
> consider the tilemap / 2D sprite look tho. the game is not all glyph
> based anymore, it's an option. also, on glyph look, the roads/connections
> are hard to parse as-is"
>
> Army: "initials on node with flag"
>
> Roads (glyph): "mix of band + double lines, so it stands out most once
> we get to playdate I think" → "looks ok but how about having lines
> outlining the shaded road instead" → "the only problem is the roads are
> narrow when vertical and wide when horizontal" → (the same width both
> ways) "Yes, build it"
>
> Picture look: roads "Dotted"; "flag is prob unnecessary now, and pls
> render the cursor as well" → "for pixel look, flag is unnecessary, and
> it looks good"; the glyph look keeps its flag ("keep flag").

**Kept for later: WinLu's *Fantasy Tileset – Overworld*** (found by
ticket 1521's search for cloud art, 2026-12-19; not bought;
https://winlu.itch.io/fantasy-overworld). It is a hand-drawn overworld
set for 48 px tiles, with clouds that cast shadows, animated storm clouds,
castles, ships and dragons. Its licence allows a sold game and other
engines, and it says no generative AI was used. Nick: "WinLu looks quite
good as a pack we might consider per the name of the pack, for an
overworld, like could help fill out act 1 overworld or act as act 2
overworld (so pls bookmark it for later use, we might consider it for
that purpose)". As cloud shadows for the battle map, its clouds were
"only ok, not great".

**Glyph look** (`crates/ui/src/screens/world_map/glyph.rs`):

- **Places are symbol plates:** a 16 × 16 pixel plate in the place's
  colour, centred on its cell, with its symbol on it in the panel's dark
  ink: story battle `‼` on `text_highlight` gold, side quest `♥` on
  `ally` green, town `⌂` on `wood`, capital `⌂` on `fort` gold, a won
  battle `·` on `panel_border`. A place to pass through is a plain `●` in
  `path` colour, no plate. 1008's skirmishes take the mockup's marks:
  fixed skirmish `!` on a brick red plate, random skirmish `?` on a grey
  one (*colours tunable*).
- **The level marker** `Lv7` sits on the row above a battle not yet won,
  centred, in its kind's colour (gold, green for a side quest). A won
  battle has none.
- **A place not open yet**, one road from an open one (`world-structure.md`,
  *The world map screen*): its plate in `text_dim` grey with its kind's
  symbol, no level marker; its road a band of the ground's road colour
  with a `text_dim` edge (*Claude's look, tunable*).
- **Roads** are a shaded band 12 px wide (*tunable*), the same width
  across and down, outlined by 1 px lines in `path` colour; roads that
  meet join. The ground's glyphs give way to the band. A road runs
  straight across or down between its turns (the map file gives them).
- **The army** is the lead's two letters on a `player` blue plate where
  it stands, with a small `▼` flag above it in `player` blue.
- **The cursor** is the battle map's corner marks, pulsing the same way,
  round the plate under it (round the army's when it is on the army).
- **The ground** is terrain glyphs on each terrain's background tint,
  sparser than a battle map's (forests mostly `♣`, mountains `^` here and
  there, the sea `≈` now and then), from the map file's ground.
- **Layout:** the map on the left (70 × 30 cells, centred if smaller),
  the panel on the right with the place under the cursor (its name in the
  title, the act and chapter, its kind, its level or `Won`, a town's
  shops, `Your army is here`), a list over the map when one is open
  (menu, Find, a town's shops), the help line at the bottom.

**Picture look** (`picture.rs`), for a map with a picture when the
player's map look is pictures:

- The map's own picture under everything (made from the bought World Map
  tiles, ticket 1070). Towns and castles are the art's own pictures.
- **Roads are dotted:** pale `path` dots with a dark edge, one every
  8 px; a road to a place not open yet in `text_dim` dots, the place's
  plate grey.
- **The same plates and level markers** as the glyph look, with a dark
  edge (1082 may swap the plates for an icon set).
- **The army is the lead's map sprite** (its first frame, facing down,
  at twice its size) standing on its place, **no flag**.
- **The cursor** is the battle map's picture cursor: thick marks with a
  dark edge round the plate.

### Key names in hints

Decided 2026-11-16, ticket 0250, over five rounds of mockups (real
Chapter 1 frames in both looks, with only the key names repainted in the
real font and palette). Nick, playing Chapter 1 (0804), on the text box's
`b log` hint:

> "generally looks fine, but I think all hotkeys need to be more easily
> discernable right now they blend in "b log" looks like some word... if
> it were "<B> log" or "[B] log" or bolded B log or something with a
> different color for the keybind it would be better"

Shown brackets, angle brackets, a key colour, a key-cap box, bold and a
mix of brackets and colour, in lowercase and capitals:

> "can I see bold + keycap? also, this probably will need to be changed on
> console / playdate (console using i.e. colored buttons or official
> icons, and playdate consideration for 1-bit screen) -- these can be
> followup tickets. Let me see bold + keycap before deciding, in both
> lower and uppercase."
>
> "bold + capitals + keycaps looks good. But I think the centering can use
> some work. somehow keep the border/margin on keycaps more consistent.
> The top/bottom margin should be same. And left/right the same.
> Shouldn't have some keys like W and D and F going to top of the box."
>
> (Even margins, with longer names as written or in capitals:) "G3 when
> looking at Shift and Space. But for Arrows I think we can represent it
> with a combination keycap in the triangle-like shape it usually comes on
> the keyboard. That's how most games show it."
>
> (The arrows at 8 and 10 px a key; a cursor on other keys as a small
> lettered T, four caps or one wide cap:) "1: 8 px keys"; "four caps but
> seems the commas and period are currently behind the caps so fix that"

This is the keyboard's look. **A controller's buttons and the Playdate**
are open (*Open sub-questions*).

- **Every key name is a key cap**: wherever text names one of the
  player's keys (help bars, the text box's corner, tips and lessons,
  Options, Key bindings), the name sits in a small rounded box like a
  keyboard key, in the same place in the line. The words around it are
  unchanged. Example: the battle's help bar reads `F select · E info ·
  S next unit · Space end turn`, with `F`, `E`, `S` and `Space` each in a
  cap (no brackets).
- **The cap:** a box a shade lighter than the panel, with a 1 px edge
  lighter again (the mockup's `#4a402e` and `#807052`, *tunable*), its
  corners rounded. The name is in **bold**, in the `text` colour, brighter
  than the help line's `text_dim` words.
- **Even margins:** 2 px between the letters and the box's edge, the same
  above as below and the same left as right, for every capital letter
  (W, D and F sit as low as E). The cap is one text line tall. A
  lowercase letter that hangs below the line (the `p` of `Space`) may
  reach the bottom edge: Nick picked this seeing it.
- **Single letters are capitals** (`F`, not `f`). Longer names are
  written as the keymap writes them: `Space`, `Shift+Space`, `F2`,
  `Enter`. A chord is one cap holding the whole name.
- **The arrow keys** (the cursor on ↑ ← ↓ →): one picture of four small
  caps in an upside-down T, as on a keyboard, each 8 × 8 px with an
  arrow, one text line tall and three cells wide, in place of the word
  `arrows`.
- **The cursor on other keys:** four caps in up, left, down, right order,
  one space between them (`W A S D` as four caps).
- **Nothing hides behind a cap:** a comma, full stop or colon right after
  it is drawn whole, beside the cap's edge, not under it.
- **Both looks** (glyphs and pictures): the same caps.

*Claude's starting rules (Nick can veto):*

- An action with no key still reads `! not mapped`, in plain text, no cap.
- On the Key bindings screen the caps are the key names in the slot
  columns; a slot being captured keeps its prompt in plain text.

### The objective at a battle's start

Decided 2026-11-17, ticket 0481, on mockups of Chapter 1's and Chapter 2's
start in both looks. A playtester (passed on by Nick, 2026-11-07):

> "The battles should explain the objective without needing to go to the
> objective in the options menu (i.e. a brief popup banner at the start
> of battle so ch2 isn't a surprise)"

Shown: A, the phase banner's look with the parts joined by a gold `AND`;
B, labelled `Win:` / `Lose:` lines, as Fire Emblem: Three Houses lists a
battle's victory and defeat conditions, up for a few seconds; C, B's panel
waiting for Confirm. Nick picked **C**, with the Objective page using the
same wording (yes), then a `Bonus:` line for the village's rewards
(recommended option, picked).

- When a battle starts (after the pre-battle talk and the battle notes,
  before turn 1's `PLAYER PHASE`), an `OBJECTIVE` panel in the middle of
  the map: a double frame in the player's colour, the title, then one line
  per part, its label in a column in the highlight colour (gold in the
  default theme), the text after it in the text colour:

  ```
  ╔═════════════════════════════════════════╗
  ║                OBJECTIVE                ║
  ║  Win:   Defeat Silas Hendry             ║
  ║  Lose:  3 of 5 houses burn              ║
  ║  or     Ellery falls                    ║
  ║  Bonus: Save 4 or 5 houses for rewards  ║
  ╚═════════════════════════════════════════╝
  ```

- It stays until Confirm (help `continue`); no other key does anything
  under it. It is not timed.
- The lines (`turn-structure.md`, *The objective at a battle's start*):
  `Win:` and the objective; `Lose:` and the first thing that loses it,
  then `or` and each other one; `Bonus:` in a battle with a village whose
  houses past the minimum give rewards.
- The map menu's Objective page shows the same lines (the labels in a
  column, in the page's text colour), then the village's count
  (`Houses: 1 saved, 0 lost`) and the turn.
- The same in the picture look (the panel is drawn over the bought map as
  the phase banner is) and on the Playdate (a window in its inks, the
  labels in a column; a line too wide for the screen is cut).
- It shows on a fresh start and on Retry or Restart; not after a rewind,
  nor on a suspended battle carried on (*the agent's starting rule*, 0481).

### The chapter title card

Decided 2026-11-17, ticket 0812, on mockups at the game's size in palette
D. Shown: A, no card (the chapter opens on its first scene); B, the
chapter's number and name centred on black; C, B with a frame like the
phase banner's or with rules. Nick: *"let me see the 2 C variants with
perhaps different font choices to better accentuate a title card"*; then,
of the framed card and the card with rules each in three letterings
(spaced capitals, a big numeral, big block letters): *"I like C1
framed/lettering and C3 big block name the best but I wonder if we could
explore other fonts I think a titlecard is fine to break from our
established one font for everything"*. Of six open-licensed fonts (two
pixel blackletters, a pixel sans, Cinzel, IM Fell English SC, Grenze
Gotisch) he liked Jacquard 24, Cinzel and IM Fell English best, picked
**the rules** over the frame, then **Cinzel**, and Cinzel for the
`Chapter 1` line too (over IM Fell English).

- When a chapter starts (New Game, the next chapter, a loaded chapter
  save), before its first scene, the screen is black with two rules
  across its middle, each a double line broken by a small diamond in the
  dim border colour (`══════ ◆ ══════`); between them `Chapter 1` in
  Cinzel Medium in the text colour, and under it the chapter's name in
  Cinzel Bold, larger, in the highlight colour (gold in the default
  theme). Both come from the chapter file's `title` (`Chapter 1: The
  Letter`), split at its first `: `.
- The name is in Cinzel, the only text in the game that isn't the cell
  font (Nick: a title card may break from one font for everything). The
  longest Act 1 name (`The Hound's Country`) fits on one line.
- It closes by itself after a few seconds, or on Confirm or Cancel (the
  ticket's rule).
- The same in the picture look (the card covers the screen; there is no
  map behind it).

*The agent's starting rules (Nick can veto):*

- The card stays up **3 seconds** (*tunable*, `chapter_card.rs`).
- A world-map chapter shows it before its opening scenes; arriving at a
  battle on the world map doesn't show it again. Restarting or retrying
  a battle doesn't either.
- A title without `: ` shows whole as the name, with no line above.
- A language whose title has a character Cinzel lacks shows both lines in
  the cell font, in the same places.
- On the Playdate the card is the same in its inks, in the cell font (its
  screen is too small for Cinzel's name at this size).
- The debug Quick Battle shows no card (it goes straight to its battle).

As built: [`0812-chapter-card.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/screenshots/0812-chapter-card.png)
and, on the Playdate,
[`0812-chapter-card-playdate.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/screenshots/0812-chapter-card-playdate.png).

### Windows (the picture look)

Decided 2026-11-26/27, ticket 1379, over eleven rounds of mockups: the
game's own frames (`frame-png` of the unit menu, the forecast, a
dialogue line and Options, later the map menu) with each candidate's
pictures laid over them, kept local (ADR-0040). Nick (2026-11-26): *"I
want to rework UI elements using assets from itch … We need to go from
scratch like frames and such. We can again keep the glyph look as an
option but I want it to be more professional"*. Built by 1380 (the
battle's windows), 1381 (every other screen and the dialogue box) and
1382 (cursor, gauges, icons). Every pack used was checked for a licence
that allows a sold game (ADR-0013) and for an AI disclosure (packs
marked AI-assisted were set aside).

**What was looked at.** First every pack already bought (the audit table
in 1379's completion notes): eleven kits from Tiny Tales, ELV Games and
ByteWright on the four screens. Nick: *"out of these I like royal,
parchment, elv4, and crystal the best, but I don't wanna settle on any of
these. keep them as fallbacks but lets keep looking"*. Then itch.io (BOOTH
and the Japanese free sites had nothing that fit): fifteen kits, of which
he picked five to try (*"A, B, D, M, O look best"*); he bought Barely
Games' *2D Pixel Quest Vol.3* and *Post-Baroque UI/GUI Kit* and unTied
Games' *Royal Crown* (skipping its twin *Viking Hearth*: *"royal crown
looked better and they are almost identical"*), and tiopalada's *Dragon
Regalia* is free. Of the mixes: *"the screenshot from 'pixel quest panels
and post baroque filigree' has the best bars and potentially best look
overall"*.

**1. Frames.** One kit everywhere (*"probably one everywhere but could
reconsider"*), Barely Games' **2D Pixel Quest Vol.3** panels, with three
exceptions:

| Window | Frame | Fill |
| ------ | ----- | ---- |
| Side panel, forecast, unit info and the battle's other boxes | Pixel Quest `F-UI_Panel_H` (gold corner studs) | its plum |
| Unit menu and its sub-menus | Pixel Quest `F-UI_Panel_E` | its plum |
| Map menu (opened with Cancel on the map) | `F-UI_Panel_H`, as the side panel | **royal blue** |
| Full-screen Options | `F-UI_Panel_H`, as the side panel | **slate grey-blue** |
| Dialogue box | Pixel Quest `F-UI_Panel_G` (round corner studs) | its plum |
| Dialogue portraits | tiopalada's **Dragon Regalia** `20240707dragon9SlicesA`, its flourished corner mirrored to all four, its blue fill made the windows' plum | plum |
| Title, speaker and portrait name plates | Barely Games' **Post-Baroque** `UI_TitleB1` (gold end caps, dark body) | its dark |

Nick's words: of the map menu and Options, *"probably make the frame for
the press D map options menu and the fullscreen options menu the same as
the side panel even tho the background is different"*, *"keep it
minimal so no scrollwork but im thinking a diff color might make sense
like the background color maybe like blue"*, then *"Royal blue"* for the
map menu and, for Options (*"idk if the full screen options menu should
be blue like the map options menu is. maybe diff color"*), *"Slate
grey-blue"*. Of the dialogue: *"dialogue box should be pixel quest G.
portraits should prob be ornate"*; after four rounds of ornate frames
(Pixel Quest's knot corners, Post-Baroque's scrollwork, Royal Crown's gem
corners, Hypnobius's *Dark Ages UI*): *"dragon regalia 1.5x mirrored as
shown but with the portraits pushed up a bit so they dont overlap the
dialogue box. also ensure the names fit inside the nameplates"*, and
earlier *"dont like the names overflowing from their spaces"*.

- Every frame is a nine-slice cut where its edge is plain, so the corner
  ornaments show once and the edges stretch without repeating a pattern.
- Text stays on its cells inside the frame; a kit with wide corners has
  its frame drawn a little outside the window rather than over the text.
- A name always sits inside its plate's body, between its end caps; a
  plate is as wide as its name.
- The portraits sit higher than today so their frames clear the dialogue
  box, and each name plate sits inside its portrait's frame.

**2. Inside a window: solid.** Of solid, see-through at 82% and at 65%
(Fire Emblem's menus) over the map: *"Solid"*.

**3. The menu cursor: a pointing hand and a highlighted row.** *"yes hand
+ highlighted row"*. The row sits on Pixel Quest's dark red
`F-UI_Title C` bar, its text white. The hand is a white glove pointing
right at the row, nudging left and right a pixel at a time (*"the nudge
is good"*), half the size of the first mockup (*"the half size looks
better"*). After searching itch.io, OpenGameArt and the Japanese RPG
Maker sites for a hand-made one (*"a simple hand pointing right to the
option, and probably blinking in some way or going up and down or moving
the finger"*; the one he liked best, Harning's, is AI-assisted), the
pick is andreyin's CC0 **"Hand cursor"** on OpenGameArt: *"CC0 glove for
now"*. He still wants *"something bit more professional"* if one turns
up; swapping the picture is a small job.

**4. Gauges.** HP everywhere (side panel, forecast, the fight) on Pixel
Quest's `F-UI_DynamicBar_A1`, made symmetric (its right half mirrored, so
the slot runs between two matching caps), cut at its plain middle so the
caps show once. Its fill by the HP left: *"HP green for high hp, yellow
mid hp, red low hp"*. The **EXP bar and the Options' volume sliders**
are not decided: *"exp bar probably different?"*, *"volume slider I didnt
like the pick you had. probably new ticket for volume and exp bar"*
(ticket 1388).

**5. Icons.** *"yes, weapons and items"*: an icon before a weapon's or an
item's name wherever it is listed (the side panel, the Item, Equip and
shop lists), from ELV Games' **Rogue Adventure item icons** (the map's
artist). **Stat icons** too, but not the ones shown (ByteWright's): *"yes
stat icons but not these. new ticket"* (ticket 1387).

**6. The font.** No owned font with lower case fits the 8×16 cell
(ByteWright's Kingsrune and Crypt fit it but are capitals only). *"new
ticket to search for new font, with today's font as frontrunner"*
(ticket 1386). Until then the windows keep today's font.

**7. The option: two entries.** *"Two separate entries"*: Options keeps
*Map look: Pictures / Glyphs* and gains *Window look: Pictures / Glyphs*,
so either can be mixed with the other.

**8. The glyph look** keeps today's box-drawn windows and borrows
nothing: *"Nothing"*.

*The agent's starting rules (Nick can veto):*

- **The HP colours' thresholds:** green above half, yellow from half down
  to a quarter, red at a quarter or less (*tunable*). Today's `hp_high`
  and `hp_low` palette colours stay for the map's unit bars (*Units on
  the map*).
- **The nudge:** the hand steps 0, 1, 2, 3, 2, 1 screen pixels toward
  the row and back, about 0.6 s a cycle (*tunable*); it stands still
  while a key is held to scroll.
- **Sizes:** at the default window scale (2) the frames are drawn at the
  font's pixel, the portrait frames at 1.5× it and the hand at half
  of it. At another scale each rounds to the nearest whole screen
  pixel; at scale 1 the hand and the portrait frames are drawn at the
  font's pixel.
- The map menu's and Options' fills are the side panel's frame with its
  fill recoloured (an edit, credited as one).
- The two new Options entries are added to every language pack; *Window
  look* starts on *Pictures* when *Map look* is *Pictures*, and a
  public build without the bought art shows the glyph windows whatever
  it says.
- The `reduced` and `minimal` graphics tiers (ADR-0131) draw the picture
  windows if they cost no more than the box lines, else the glyph
  windows (1380 decides by measuring).
- The Playdate keeps its one-bit windows (1184, 1294).

**9. Frames stay on screen and apart** (ticket 1460; Nick, 2026-12-03:
*"we still have a lot of frames/borders cutting off at the top or
overlapping with each other when it's not appropriate"*). A picture
frame is thicker than a row of text and reaches a little outside its
window, and a title's plate reaches half a row above it, so the picture
look places some windows differently from the glyph look, which keeps
its places.

*The agent's starting rules (Nick can veto):*

- **Every frame and title plate shows whole.** A window with a title
  keeps off the screen's top row, so its plate isn't cut: the forecast
  and the side panel, the shop, the guides, the dialogue log and the
  world map's panel start a row down. Nothing painted after a window cuts
  its frame: the side panel, unit info and the boxes over the map end a
  row above the battle's key help.
- **Two windows side by side never touch.** They stand two columns
  apart: Preparations' three lists (Units 15 cells wide, the slots 35,
  the stock 46, each row's text still whole), class change's four
  columns (a cell narrower), and every box over the map keeps two
  columns off the side panel (a menu beside a tile at the map's right
  edge opens to the tile's left, as one at the screen's edge already
  did).
- **A window opened over another may cover it**: a question over the
  screen it asks about, the shop's sale box over its list, unit info
  over the map, the box for the lead's name over the two portraits.
- **A box inside a window keeps its own frame only when it clears the
  window's**: camp's list would touch its panel's frame, so in the
  picture look it has none; its rows and cursor show on the panel's own
  fill.
- **The dialogue's portraits** stand a row and 4 pixels higher than in
  the glyph look, so their dragon frames clear both the place's caption
  on the top row and the speaker's plate on the text box, which keeps its
  place and its three lines. (Shrinking the text box, lowering it, or
  raising the portraits a whole row each left something touching.)
- Options' title plate is cut while its panel rises to the top row to
  hold every row; the engine places that panel (engine ticket 3813, game
  ticket 1463).
- The screen is the same 160 × 45 cells at every window size, the Steam
  Deck's included, so these places hold there too (16:9, 1280 × 720;
  `options.md`, *A big screen*).

### Screen layout

As in ADR-0018 and the screenshots: map on the left (single-line frame), side
panel on the right (single-line; **double-line** when a unit is selected), a
status line on top (chapter, objective, phase and turn, rewinds), and a 2-row
message and key-help bar at the bottom. The side panel is 30 columns wide;
the map takes the rest of the screen's width and height (130 × 43 of its
160 × 45 cells since the screen became 16:9, ticket 0267).

**The bottom bar** (ticket 0445; Nick, 2026-10-04 and 2026-11-17, from
rendered frames of the Quick Battle):

```
 w danger zone: OFF                                      Shift+Space auto-end: OFF
 f select · e info · s next unit · r rewind · d menu     Space end turn    F2 debug
```

- The toggles' row: the danger-zone hint from the left edge, where the key
  help starts ("left align the w danger zone hint"); in the picture look
  the zoom hint goes first, before it (`q zoom: 4× · w danger zone: OFF`).
- While browsing, `end turn` is always in one column, padded out to the
  longest of the browsing help lines, and the auto-end hint sits right
  above it ("align shift+space auto-end to a column with space end
  turn"). When the key help has no `end turn` (a unit selected, a menu,
  a prompt, aiming, a fight, the enemy phase) both toggle hints are
  hidden. Nick picked this over auto-end following `end turn` wherever it
  lands.
- Messages (Nick: "toast in a different part like a new row under or on
  top of the banner which appears briefly"; then "for INFO level like
  Auto-End ON it can be 1, for WARN/ERR level messages probably 4 but
  left aligned"):
  - a brief note (`Auto-end: ON`, what a unit picked up) shows on a
    shaded strip over the map's bottom row, just above the bar;
  - a warning or an error (the save failing) shows in a small box at the
    bottom left of the map, just above the bar; a long one wraps inside
    the map's width ("Wrap inside the map");
  - what a spell, item or skill will do while you aim it, and a fight's
    lines, stay where they were, at the left of the toggles' row ("as it
    is today but make it not conflict with any new additions"); the toggle
    hints are hidden then, so nothing meets. Nick also wants the preview
    in the side panel "somehow": ticket 1286, *Side panel* (*While a
    spell, item or skill is aimed*).

## Theme palettes for ticket 0806 (*mockup values, tunable*)

Base colours, as `bg / text / dim / highlight / panel_bg / border / focus /
player / enemy`:

| Theme | Base colours |
| ----- | ------------ |
| C Rich & painterly | `#0b1416 #b8ccc6 #5e7a78 #e8b848 #0f2024 #2e7c86 #e8b848 #6ec8f0 #e8582a` |
| D Earthy painterly | see `assets/data/palette.ron` |
| E War-table parchment | `#e8dcc0 #2a2218 #7a6a50 #8a2a10 #d8c8a4 #6a5438 #8a2a10 #1a4a9a #b01e10` |
| G Moonlit | `#06080e #f0e0c0 #7a8090 #ffb040 #0c1018 #3a4a60 #ffb040 #60b0ff #ff5030` |

Terrain glyph colour / background:

| Theme | grass | forest | water | mountain |
| ----- | ----- | ------ | ----- | -------- |
| C | `#8aa050/#1a2412` | `#3ea83a/#0e2410` | `#58c0d8/#0c3440` | `#c09868/#2c2016` |
| E | `#b0a078/#e8dcc0` | `#3a6a2a/#dcd8b0` | `#2a5a8a/#c8d4d0` | `#6a5030/#d8c8a8` |
| G | `#3a5a5a/#0a1216` | `#2e7a64/#081410` | `#4a78b0/#0a1a30` | `#6a7a8a/#10141c` |

Overlays and cursor, as `move / attack / cursor / hp_high / hp_low`:

| Theme | Values |
| ----- | ------ |
| C | `#3a6fd0 #d83020 #f0c850 #8cd050 #e8582a` |
| E | `#3a6fd0 #d83020 #2a2218 #3a7a2a #b01e10` |
| G | `#3a6fd0 #d83020 #ffc860 #70d080 #ff5030` |

E is a light theme: "acted" dimming must fade toward the background, not toward
black.

The move and attack colours were brightened in ticket 1319 (a new player
found the two hard to tell apart over grass), and Nick decided there
(2026-11-23) that the move, attack and heal ranges are **the same in every
theme**: a theme doesn't change them, so a washed-out theme such as
Parchment doesn't wash them out too. A test in `crates/ui`
(`map_view/range_contrast_tests.rs`) keeps them equal and a minimum
contrast apart over every theme's ground.

## Open sub-questions

- The Playdate's title: whether it gets the campfire, its crackle or
  neither (ticket 0924).
- Selection arrows `►Al◄` next to another unit: whole-glyph arrows would hide
  one of its letters (the 0416 bracket problem). Ask Nick before 0403 draws them.
- Combat screen (ticket 0413 decided where it is shown, the backdrop, the
  motions, the sizes and the Chapter 1 recolours): which backdrop each
  terrain gets (today mountains or fields, Claude's starting rule).
- Sprite units on the map: the outline alone or with a corner mark
  (0436).
- On the bought tiles (seen in ticket 0437, not decided): the picks in
  the terrain table above (the burning wood's flames, 0460, are judged
  in the Act 1 playtest, 1064).
- Key names in hints with a controller (coloured buttons or the
  platform's icons, ticket 0255) and on the Playdate's one-bit screen
  (ticket 0256): the keyboard's key caps are decided (*Key names in
  hints*); these two are asked when their tickets are picked up.
