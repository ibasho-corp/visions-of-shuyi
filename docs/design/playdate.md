# The Playdate version (Chapter 1)

Decided: 2026-10-15
Source: ticket 0061 (build tickets: 1025; technical test: 1026); the
one-bit pictures: ticket 0062

Nick judged rendered 400 × 240 one-bit mockups of Chapter 1's first battle
(Harrowby Ford), drawn with the game's own font (Terminus 8×16) and, for the
smaller sizes, Terminus 6×12, unscii-8 and Spleen 5×8. Every option shown
is in [`playdate/`](playdate/) at the device's real pixel size. Names,
numbers and the forecast in them are placeholders.

The pictures that show Chapter 1's map or its lines are in the private
assets repository, `story/design/playdate/` (ticket 0159): the `q1`,
`q2`, `q3` and `q3r2` mockups but `q2-c-info.png` and the chosen
`q3r2-e-grey.png` (the README shows it), every `1037-` and `1038-`
picture, `1039-map-menu.png`, the `0066-` pictures, `1043-`'s but the
faces, and `1044-map.png` and `1044-field.png`.

| Picture | Shows |
| ------- | ----- |
| `q1-a-8x16.png` | **Chosen size:** today's 8×16 cells, the map fills the screen, info in corner pop-ups |
| `q1-b-8x8.png`, `q1-c-6x8.png`, `q1-d-6x12.png` | The other sizes offered |
| `q2-a-forecast.png` | **Chosen layout:** the forecast in a pop-up over one side of the map |
| `q2-b-*.png`, `q2-c-*.png` | A strip along the bottom; info on its own screen (not chosen) |
| `q3r2-e-grey.png` | **Chosen:** your units solid black, enemies grey, acted units outlined; the range marks |
| `q3-*.png`, `q3r2-*.png` | The other ways offered to tell sides apart without colour |
| `1037-*.png` | **As built** (ticket 1037, `cargo shuyi frame-png --playdate --map`, shown at ×2): Harrowby Ford browsing, a unit's ranges, the danger zone, both, a path with its threat arrow, a unit that has acted |
| `1038-*.png` | **As built** (ticket 1038, `cargo shuyi frame-png --playdate`, shown at ×2): Harrowby Ford's battle screen browsing, with the pop-ups moved down, the action menu, a skill list with its note, the map menu, the unit list, the objective page, the end-turn question, a phase banner |
| `1039-*.png` | **As built** (ticket 1039, `cargo shuyi frame-png --playdate`, shown at ×2): the forecast (Quick Battle) on the half away from its units, with the kill skull, the EXP bar, Unit info's three pages for Ellery and a brigand in Harrowby Ford, the map menu with the turn and charges, the rewind list and its question |
| `1044-*.png` | **As built** (ticket 1044, `cargo shuyi frame-png --playdate`, shown at ×2): the title with its menu and with "Press any button", and the cinematic's march, fight and whole-field shots |
| `1066-*.png` | **As built** (ticket 1066, shown at ×2): the test world map at its start, every kind of place (a view edited to hold them all), a town's shops, the menu, Find, the shop's Buy tab and a sale |
| `1037-hp-options.png` | The HP line options Nick was shown at sign-off (A today's, B a box, C the HP lost dithered, D the letters' colour); **chosen: A for enemies, C for your units** |

## Nick's words

> **Q1, how big the text and the map are** (8×16, 8×8, 6×8 or 6×12):
> "both A and D look good but since it's a small screen" … [asked again,
> A or D:] "A. Today's 8x16"
>
> **Q2, how the battle screen is cut down:** "A. Corner pop-ups"
>
> **Q3, telling things apart without colour** (first round: your units
> solid, enemies solid, enemies framed, a black ground): "none, present
> more options" … [second round: bold letters, grey enemies, horn marks,
> capitals, HP lines, blinking:] "E. Yours black, foes grey" … [the range
> marks:] "Yes, keep them"
>
> **Q4, buttons and the crank:** "B. Menu + chords"
>
> **Q5, what the first version keeps:** "Music and sounds, 1-bit portraits,
> Simple combat picture, Title cinematic" … [voices and the other
> languages:] "is audio quality and ROM size enough to keep voices? if so,
> we can keep, but I doubt we can fit voices tbh! and probably we sell the
> diff language options separately rather than pack all into one tight
> ROM" … "Japanese and Chinese" … [told they all fit in one build:] "we
> can probably sell a license too all version builds with one sale, but
> each build should still be separate... I just don't think it makes sense
> to pack all in one ROM it is a limited device on purpose."
>
> **Q6, where it is sold:** "C. Both, itch.io first"

## Rules

The Playdate screen is 400 × 240 pixels, one bit (black or white, no greys,
no colour). Its controls are the D-pad, A, B, the crank and the system
Menu button, whose menu can hold three of the game's own entries.

### Size: today's cells (Q1 A)

- The Playdate version uses **today's 8 × 16 cells and today's font**:
  50 × 15 cells. A map tile stays two cells wide (16 × 16 pixels), so the
  map shows **24 × 15 tiles** at once (Fire Emblem on the GBA showed
  15 × 10). Chapter 1's 24 × 16 map fits but for one row, which scrolls
  with the cursor.
- The glyph look (ADR-0049) is the Playdate's look. The map tiles are the
  same glyphs as on the PC (`..`, `♣♣`, `≈≈`, `^^`, `╦╦`, …), in black.
- **The ground is white** and the glyphs black (the Playdate's own look;
  its screen is reflective, with no backlight). *Claude's starting rule*:
  Nick was shown a black ground and didn't pick it.

### Layout: the map fills the screen, info pops up (Q2 A)

Like Fire Emblem on the GBA.

- The map takes the **whole screen**. There is no side panel and no status
  line.
- **Browsing:** a small window in a corner shows the unit under the cursor
  (name, HP), and another the terrain (name, Def, Avoid). They sit in the
  top corners, and move to the bottom ones when the cursor comes near
  (*placement tunable*).
- **The forecast** is a window over one side of the map (the side away from
  the two units), with the same contents as the PC forecast
  (`look-and-feel.md`, *Attack forecast*): both sides' HP, Hit, Crit, the
  strikes in order, the kill skull.
- Anything else the PC side panel shows (stats, weapons, the chapter, turn
  and rewinds) is on the Unit info screen and in the map menu
  (*Claude's starting rule*).
- *Claude's starting rules from building the battle screen (1038, Nick
  can veto; pictures `assets-private/story/design/playdate/1038-*.png`):*
  - **The corner pop-ups** sit flush in the corners, in the battle's
    window look (white inside a double black frame). The unit's shows its
    name and `HP 19/19` (no bar); the terrain's its name and the PC's
    `DEF +0  AVO +0` line (and what it heals, on a tile that heals).
  - They **move to the bottom corners while the cursor is on the
    screen's top 5 rows** (*tunable*).
  - They show only while you look over the map: **not while a menu, a
    question, the objective page, the battle notes, a banner, a fight,
    the unit info or the EXP page is up**, and not while no cursor is on
    the map (the enemy's phase).
  - **No help bar** (the map menu and the Playdate's printed buttons
    stand in for it) and **no line of toggles**: the danger zone shows
    on the map, and the map menu has Danger zone and Auto-end.
  - **The message line** (what a skill, item or spell being aimed will
    do; a combat's message; a toggle's toast) is a one-line window in
    the middle of the screen's top edge, or its bottom edge while the
    cursor is in the top half.
  - **Menus open beside their tile, as on the PC**: right of the unit
    (or the cursor), left of it where there is no room, the first item
    level with it. A menu too tall for the screen scrolls with its
    focus, a `▲` or `▼` in the frame where there is more. The weapon
    and its uses (or the pack's size) are in the top of the frame; the
    focused line's description is under a rule at the bottom, as on the
    PC. A line too long for the screen is cut with `…` (the Equip list's
    uses are: 1075 asks Nick what the Playdate's line keeps).
  - **A question** is a window in the middle of the screen: its text, a
    blank row, and its buttons named inside (`A yes / B no`).
  - **The objective page and the battle notes** are a window across the
    middle, the title in the top of its frame, the notes wrapped again
    to the screen; kept off the rows of the units the notes are about,
    as on the PC.
  - **A banner** is a 24 × 6 window in the middle, its words black: one
    bit can't colour it by side, so the words tell (`ENEMY PHASE`).
  - **Heal numbers** are black on white a row over the unit (`+10`).
- *Claude's starting rules from building the forecast, Unit info, the
  fight box, the EXP and level-up pages and the rewind screen (1039, Nick
  can veto; pictures in the private repository's `pictures/docs/design/playdate/1039-*.png`):*
  - **The forecast** is a window **half the screen wide** (25 cells)
    down the half away from the two units, from the top, as tall as its
    rows. With one unit in each half it goes on the attacker's half, so
    the target stays in view. It has every line of the PC's: names, arms,
    what is left of them, HP with a 4-cell bar (HP kept black, HP that
    would be lost a checker, the rest white; 0480 made it `HP 19 → 6`
    over a 10-cell bar whose lost part blinks, and put the uses after the
    weapon's name: `look-and-feel.md`, *Attack forecast*), Hit, Crit, the strikes
    numbered down the middle, `!` on an effective one, the skull (black)
    on the kill and the strikes after it in grey dots, the totals and the
    art's notes. If they don't fit the screen, the rules between the
    parts go first, then the last notes.
  - **Unit info** is a window over the whole screen, the unit's name in
    its frame, in **four pages** that **left and right turn** (wrapping;
    `◀ 1/4 ▶` in the bottom of the frame): 1. class and level, HP with a
    bar, EXP, Mov, the movement type and the class's tags, the stats (a
    raised or lowered one as the bar) and the timed effects; 2. the
    weapons, the armor and the accessory; 3. the weapon ranks, each kind
    with its trait on a row (`Spear  E ×2 vs Mounted`; 0489: the
    traits didn't fit page 2); 4. the
    skills, then the spells two to a row. It opens on page 1; up and down show the next unit on the
    same page. A list too long for its page stops at the frame, as the
    PC's do. No portrait placeholder.
  - **The map menu** has the turn in the top of its frame and the rewind
    charges in its bottom (`3 of 3 charges left`), and is as wide as they
    need. There is no chapter to show: the PC's battle screen shows none.
  - **The fight box** (combat picture off or skipped) is a window across
    the top of the screen, as on the PC, the art's name in its frame; the
    striker's name is the bar while it flashes.
  - **The EXP bar** and the class box are a window across the top, where
    the fight box was. **The level-up page** is a window in the middle,
    the face at 1× in its top-left corner (as the guide's box) with the
    banner, the name and what changed beside it, the stats two to a row
    under them, each gain the bar. Without a face the words take its
    place.
  - **The rewind list** is a window half the screen wide down the right
    side, the full height, over the map showing the battle as it was: the
    title in the frame, the charges, the past actions wrapped to the
    window, the highlighted one the bar, `▲`/`▼` where there are more.
    **"Use 1 of N charges?"** is a question in the middle of the screen
    with its buttons named inside (`A rewind · B back`). No help line
    otherwise.

#### The guide's box (0066)

Decided: 2026-10-18. Source: ticket 0066 (built by 1058). Nick played
the 1055 build on his Playdate: the PC's lesson box covered the top of
the screen and ran off its right edge (`assets-private/story/design/playdate/0066-today.png`). He
was shown Chapter 1's first battle on the Playdate's map skin with the
"Moving the cursor" lesson and the "Your move" tip, each option drawn at
the device's size (the grey box stands in for the guide's one-bit face,
ADR-0040; the button names are the Playdate's):

| Picture | Shows |
| ------- | ----- |
| [`assets-private/story/design/playdate/0066-lesson.png`](../../assets-private/story/design/playdate/0066-lesson.png) | **Chosen:** the lesson in a window down the side away from the cursor, the 1× face, the text and checklist at once |
| [`assets-private/story/design/playdate/0066-tip.png`](../../assets-private/story/design/playdate/0066-tip.png) | **Chosen:** an ordinary tip in the same window |
| `assets-private/story/design/playdate/0066-q1-options.png` | Q1 at ×2: today's box, a strip along the top or bottom, the side window, a full page |
| `assets-private/story/design/playdate/0066-q2-options.png` | Q2 at ×2: the face at 2× (full page only), 1×, half size, none |
| `assets-private/story/design/playdate/0066-q3-options.png` | Q3 at ×2: all at once; the text first and then a small checklist window, or only a count |

##### Nick's words

> **Q1, where the box sits** (A a strip along the top or bottom, B a
> window down the side away from the cursor, C a full page over the
> map): "B. Side window"
>
> **Q2, the guide's face** (A 2×, B 1×, C half size, D the name only):
> "B. 1× face"
>
> **Q3, a lesson's text and checklist** (A all at once, B the text and
> then a checklist window, C the text and then a count): "A. All at
> once"

##### Rules

- **A window down the side of the screen away from the cursor**, like
  the forecast and Advance Wars' info windows: on the right when the
  cursor is in the left half of the screen, on the left otherwise. It
  moves when the cursor crosses over, as the PC's lesson box moves out
  of the cursor's way. Tips and lessons both use it.
- **The guide's face at 1×** (the 64 × 64 bust, 8 × 4 cells) in its
  top corner, the tip's or lesson's title beside it, the text under the
  face.
- **A lesson shows its text and its checklist at once**, as on the PC:
  the items (`[ ]` / `[x]`) under the text, ticked as they are done. The
  lesson takes no buttons; the map works under it as on the PC.
- *Claude's starting rules (Nick can veto):*
  - The window is **24 cells wide and the screen's full height** (15
    rows), so it covers half the map's width (*tunable*).
  - Its look is the one-bit look of the battle's windows: a white
    inside, a double black frame, black letters. The guide's name is in
    the top of the frame, as on the PC.
  - What the PC writes under the text goes **in the bottom of the
    frame**, to save rows: a lesson's "0 of 4 done", a tip's close hint
    ("A close").
  - The text **wraps at the window's width** (22 letters), by words:
    the line breaks the text has are the PC's. A checklist item too
    long for a line goes on under its own words, past the `[ ] `. A
    blank row parts the text from the checklist when there is room for
    it. Counted on 2026-10-18, every one of Chapter 1's tips and lessons
    fits this way.
  - **Every lesson fits the window at once.** A lesson whose text and
    items don't fit is a writing fix (its text made shorter), never a
    second page: a lesson can't turn pages with A, since A is one of
    its steps ("Select a unit: A").
  - **A tip too long for the window turns pages with A**, as dialogue
    does (a tip already takes A to close): "A more" in the frame until
    the last page, then "A close". None of Chapter 1's tips needs it.
  - With no face (a build without the bought art), the title takes the
    face's place and the text moves up, as in `0066-q2-options.png`'s D.
  - The window goes over the corner pop-ups (1038) on its side while it
    is up.

### Telling things apart without colour (Q3 E)

- **Your units:** the two letters **white in a solid black tile**.
- **Enemies:** the two letters on a **grey tile** (a 50% checker), each
  letter with a white edge so it reads over the checker.
- **A unit that has acted:** its tile becomes an **outline** with black
  letters (no fill).
- **HP:** the line along the bottom of the tile, as long as the HP left
  (as on the PC, `look-and-feel.md`, *Units on the map*).
- **Move range:** light dots over the tiles. **Attack range:** diagonal
  lines. **The danger zone:** a dashed line along its edge, so it shows
  over the ranges. Terrain glyphs on a marked tile keep a white edge.
- **The cursor:** the PC's corner marks, drawn by flipping the pixels they
  cover, so they show on white, grey and black tiles alike
  (*Claude's starting rule*).
- *Claude's starting rules (Nick can veto):* allies (no ally in Chapter 1)
  wait for a later chapter's decision; neutral units likewise. The threat
  arrows and their `!` marks are drawn in black with a white edge.
- *Claude's starting rules from building the map (1037, Nick can veto):*
  - The map is centred, one cell clear at each side: 24 tiles across, as
    above.
  - **HP:** decided by Nick at sign-off, below (*The HP line*).
  - A range doesn't show on a unit's tile (black, grey or outlined), as in
    the mockup. The **heal range** is the attack range's lines.
  - A unit under a **timed effect** (a buff or a debuff) has no mark on the
    map; the PC tints its tile. Unit info shows it.
  - Allies and neutral units are, until then, their letters alone (with a
    white edge) on the terrain.
  - The **danger zone's edge** is 2 pixels thick, inside the zone's tiles,
    and has none at the screen's edge where the zone goes on past it.
  - What the PC fades or tints, one bit flips or cuts: a unit a battle note
    is about, a unit just struck and a tile whose terrain just changed are
    shown **flipped** (black for white) for the first half of their flash;
    a falling unit is gone at the middle of its fall. The cursor doesn't
    pulse, and the *tile glow* cursor option flips the whole tile.

### The HP line (1037 sign-off)

Decided: 2026-10-17. Source: ticket 1037's sign-off. Nick saw the first
build's line (HP left black, HP lost white, so his own units at full HP
showed none) and asked: "lets look at the hp can we dither or use a box
outline or smth?" Shown four options on Harrowby Ford with some units hurt
(`assets-private/story/design/playdate/1037-hp-options.png`), he chose: "lets have A for enemy, but C
for ally. This gives more contrast for readability".

- **Enemies (A):** the line along the bottom of the tile, as long as the
  HP left, in black; the HP lost in white.
- **Your units (C):** the same line in the letters' colour (white in the
  black tile; black once the unit has acted and its tile is outlined),
  the HP lost in grey dots (a 50% checker). So the whole line always
  shows on your tiles.
- *Claude's starting rules (Nick can veto):* "ally" is read as your
  units; allies proper (none in Chapter 1) follow your units and neutral
  units follow enemies. The line is 2 pixels tall, a pixel in from each
  side of the tile, as on the PC.

### Buttons and the crank (Q4 B)

| Control | Does |
| ------- | ---- |
| D-pad | Moves the cursor (held: repeats) |
| A | Confirm |
| B | Cancel. With nothing to cancel, opens the map menu |
| A on an empty tile | Opens the map menu (as on the PC) |
| **A + B together** | End turn |
| **Hold B + left / right** | Previous / next ready unit |
| **Crank, wound backwards** | Rewind: the battle steps back one action per notch; A keeps that point (one charge), B cancels |
| Map menu | As on the PC, plus every shortcut the Playdate has no button for (Danger zone, Auto-end, Unit info, Dialogue log) |

- *Claude's starting rules (Nick can veto):* winding forwards steps back
  towards the present while choosing. The notch size is *tunable*. The
  crank does nothing else on the map. The three system-menu entries are
  Danger zone, Dialogue log and Options. Help text names the Playdate's
  buttons and the crank, through the keymap as everywhere else
  (`controls.md`).
- **No Dialogue log in the map menu** (Nick, 2026-10-17, ticket 1035):
  the log holds the conversation playing and opens only while one plays,
  when the map menu can't open, so on the map it would never work. Asked
  whether to leave it out, show it greyed out, or open the last
  conversation's log from the map, he picked **"Leave it out"**. During a
  conversation the system menu's Dialogue log opens it. So the Playdate's
  map menu gains Danger zone, Auto-end and Unit info, each only while it
  has no button.
- *Claude's starting rules (ticket 1035, Nick can veto):* the extra
  entries sit after Objective, in that order. Danger zone and Auto-end
  close the menu and do what their keys do (the danger zone then shows on
  the map). Unit info opens the info screen of the unit under the cursor
  and is greyed out on an empty tile. Winding the crank while "Use 1 of N
  charges?" is up does nothing; with nothing to rewind or outside the
  player's turn it does what the Rewind key does there. One notch is 30°
  (*tunable*, `keymap.ron`'s `crank`) wound one way; turning the other
  way starts a fresh notch, so after a step back the next step forwards
  takes a whole notch, and a hand resting on the crank never steps.

### New Game, Options, Key bindings and Profile (1045)

As built by ticket 1045 (`cargo shuyi frame-png --playdate`, shown at ×2):
[`1045-mode.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1045-mode.png),
[`1045-familiarity.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1045-familiarity.png),
[`1045-lead.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1045-lead.png),
[`1045-letter-grid.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1045-letter-grid.png),
[`1045-options.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1045-options.png),
[`1045-key-bindings.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1045-key-bindings.png) (and
[`-crank`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1045-key-bindings-crank.png),
[`-capture`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1045-key-bindings-capture.png),
[`-chord`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1045-key-bindings-chord.png)),
[`1045-profile.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1045-profile.png). The portraits in them are
the game's own placeholder faces (a build without the bought art).

*Claude's starting rules (Nick signs off in 1045, and can veto):*

- **The look of every window**: white inside a double black frame, its
  title in the top of the frame (as the guide's box), black letters on
  the white ground.
- **The focus is a bar**, white letters on black, wherever the PC lights
  up the focused line. What the PC dims because it can't be chosen is
  **grey dots**.
- **Game mode and familiarity:** the heading, the choices in a window,
  and **only the focused choice's explaining line** under them, wrapped
  to the screen (the PC shows every line, the others dimmed; one bit has
  no dimming).
- **The lead:** the two faces side by side **at 2×** (as in dialogue),
  the chosen one in a double frame, the other in a single frame and
  faded; the chosen one's name is the bar while the cursor is on the
  faces. The name and `[ Start ]` under them.
- **The letter grid** has a row of letters per row, with no blank row
  between them (the PC has one), so a grid with digits (a profile's
  name) fits the screen.
- **Options leaves out** what means nothing on the Playdate: **Layout**
  (no keyboard), **Fullscreen** (no window), **Colors** (the one-bit
  screen's inks), **Map look** and **Map zoom** (the Playdate's map has
  one look and doesn't zoom). Language has no row yet on either machine
  (0825; one build per language on the Playdate, 0061), nor the portrait
  style (1042).
- **A list too long for its window scrolls**, the focused line kept in
  the middle where it can be; a `▲` or `▼` in the frame says there is
  more. A message (`Tips will show again`) goes in the bottom of the
  frame; the help line is the screen's bottom row.
- **Key bindings** has only the Playdate's buttons (no keyboard side, no
  switch), and lists the crank's two actions as **Rewind back** and
  **Rewind forward**, after Rewind; it leaves out **Zoom map**. The
  first slot is wide enough for every Playdate name (`Crank forward`),
  the second and third cut a longer one; there is no room for the
  slots' headings (`Button 1`…). An action that just lost its button to
  another has a `*` before its name for a moment.
- **A chord is captured** by holding one button and pressing another
  (hold B, press ↓: `B+↓`), or pressing two together (A + B); it goes in
  when either is let go (the other then does nothing when it is let go).
  One button held alone for a second still backs out, as on the PC's
  controller side.

### The world map, towns and the shop (1066)

As built by ticket 1066 (`cargo shuyi frame-png --playdate`, shown at ×2):
[`1066-world-map-start.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1066-world-map-start.png),
[`1066-world-map-every-kind.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1066-world-map-every-kind.png)
(drawn from a view edited to hold every kind at once: the test map shows
no random skirmish or won battle at its start),
[`1066-town.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1066-town.png),
[`1066-menu.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1066-menu.png),
[`1066-find.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1066-find.png),
[`1066-shop-buy.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1066-shop-buy.png),
[`1066-shop-sell.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1066-shop-sell.png).

*Claude's starting rules (Nick can veto; judged in the Act 1 playtest,
1064):*

- **The map fills the screen** and scrolls with the cursor, kept in the
  middle where it can be; a map smaller than the screen is centred. No
  side panel and no help line, as on the battle screen.
- **The world map's glyph look in black on white**: the ground's glyphs,
  each road the same band as on the PC, white, outlined in black; a road
  to a place not open yet outlined in grey dots.
- **A place's kind is its symbol, as on the PC, and its plate's fill**,
  the battle map's three (*Telling things apart without colour*):
  - **black** (white symbol): a story battle `‼`, a side quest `♥`, a
    capital `⌂` (the places the story goes through);
  - **grey** (the symbol edged in white): a fixed skirmish `!`, a random
    skirmish `?` (fights you may take, as enemies are grey);
  - **outlined**: a town `⌂`, a battle won `·`;
  - **grey dots** for the outline and the symbol: a place not open yet
    (a town and a capital not open yet look the same, as on the PC);
  - a plain dot `●`: a place to pass through.
  The level marker (`Lv7`) is black above its place.
- **The army** is the lead's two letters white on a black plate under a
  black `▼` flag; **the cursor** the battle map's corner marks, which flip
  what they cover and don't pulse.
- **The place under the cursor** is a window on the side away from the
  cursor, in the top corner, or the bottom one when that hides fewer
  places: its name in the top of the frame, its kind and what the PC's
  panel says under it, the act and chapter in the bottom of the frame (cut
  with `…` past 22 cells).
- **A list** (the menu, Find, a town's shops) is a window at the top of
  that side, its title in its frame; the place's window goes under it when
  both fit.
- **The menu lists Find and Your army first** while their keys have no
  button (as the battle's map menu gains its shortcuts, 1035): Find,
  Your army, Save, Camp, Options. The system menu's Options opens Options
  on the map, as the menu's does.
- **The shop** is a window the screen's width: the shop's name and the
  gold in the top of the frame, the town (or the unit) and the tabs under
  it, the shown tab the bar; the lines (the item and its gold) between two
  rules, 8 at once, scrolling with the focus (`▲`/`▼` on the rules); **what
  the focused item is** (its numbers, the repair, or why the shop won't
  take it) under the second rule, since the PC's line has no room for it;
  the help on the bottom row. A sale's count is a window in the middle,
  its arrows in grey dots at their ends. A village's shop in battle looks
  the same.

### What the first version keeps (Q5)

Everything Chapter 1 has on the PC, made for the device:

- **Music and sound effects**, converted to formats the Playdate plays.
- **Portraits** in dialogue: **one-bit (dithered) versions** of the bought
  faces. Making them is an edit of the bought art: check ADR-0040's
  license notes first.
- **The combat picture**: a simple one-bit version.
- **The title cinematic.**
- **Voices**: none. They were kept because they fit (about 11 KB a second
  of compressed speech against the Playdate's 4 GB of storage), but the AI
  voices were cut from the whole game on 2026-12-30
  (`voices-languages-and-script.md`, *Voices*). If people record voices
  later, the Playdate can have them too.
- **Japanese and Chinese**: kept, but **each language is its own build**
  (Nick: "it is a limited device on purpose"). One purchase gets every
  language's build (*how the store hands them out*: see *Selling it*).

### Selling it (Q6 C)

- **itch.io first**, beside the Windows build: players sideload it.
- **Then apply to Panic's Catalog** (curated, needs an application).
- One purchase gets all the language builds (Nick: "we can probably sell a
  license too all version builds with one sale"). On itch.io that is one
  page with a download per language.

## One-bit pictures

Decided: 2026-10-15
Source: ticket 0062 (build tickets: 1040 converter, 1041 combat picture,
1042 portraits, 1044 title, 1052 launcher)

Nick judged one-bit versions of Chapter 1's real faces (the male lead,
Harl, Rue, the female lead), battlers (the female lead, the Brigand) and
title backdrop at 400 × 240, shown at ×2. In the second round they were
also on his Playdate, as a slideshow he sideloaded. Pictures made from
the bought art are not in this repository (ADR-0040). The committed
ones use only the game's own logo:

| Picture | Shows |
| ------- | ----- |
| [`playdate/0062-icon.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/0062-icon.png), [`×4`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/0062-icon-x4.png) | **The launcher icon** (32 × 32): the block S of `SHUYI` |
| [`playdate/0062-card-logo.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/0062-card-logo.png) | **The logo as on the launcher card**: white letters, a black shadow and rim. The checker here stands in for the dithered backdrop |

### Nick's words

> **Q1, the portraits' style** (A Bayer 4×4, B Floyd–Steinberg, C
> Atkinson, D threshold, E three tones, F Bayer with five flat greys):
> "I like A, B, and F for faces and hair, but seems none of the options
> capture mouth expressions very well. E seems best for the hat of the
> witch. I don't like C or D." … [round 2: the art's own dark lines kept
> solid (A+, B+, F+ lines, G: four flat greys plus lines), the skin
> lighter:] "if there is a way, without bloating ROM size, to include
> this as a toggle between a few rendering styles in playdate, we can do
> that. Otherwise I am leaning towards the original A now that mouth and
> eyes kept... not even A+lines" … [told it costs about 120 KB a style;
> which A, and which styles go in the toggle:] "A1 round 1" … "G as
> well,F+ lines,A+ lines"
>
> **Q1, the portraits' size** (A 3× speaker only, B 2× both faces, C 1×
> in a text box over the map): "both A and B seem workable, I would have
> to see how readable it would look on the real (small) playdate screen.
> Could be that we have to go with A for readable text" … [after the
> device:] "B. 2x, both faces"
>
> **Q2, the combat picture** (A dithered fighters, on a plain ground or
> the dithered backdrop; B silhouettes; C outlines; D the map tiles
> large): "A is more readable but the background is plain, I like A2
> background but with the dithering on both character and foreground they
> blend which is not good. B, C, D look bad." … [round 2, four backdrops:
> faded, outlined fighters, horizontal lines, only above the horizon:]
> "horizon looks good (D) but the brigand looks horrible here, his face is
> totally fucked up. The female model looks fine." … [the Brigand fixed,
> fighters in style A:] "Yes, this one"
>
> **Q3, the launcher card** (A the logo on white, B the dithered title
> backdrop with the logo, C a face beside the logo): "B. Dithered
> backdrop" … **the icon:** "where is the launcher icon shown in the
> playdate OS? I don't see it used anywhere" … [told: only in the
> launcher's list view, and every game must have one:] "A. The S from
> SHUYI"

### Rules

Every picture is made one-bit **ahead of time** by the converter (1040),
never on the device. Transparent pixels are white (the ground).
**Dithering is done at the screen's pixels**: the picture is enlarged
first, then dithered, so each dot is one Playdate pixel. In the first
round, dithering the art's own pixels and then enlarging gave blocky 2×2
dots and was not offered.

**The styles** (the names are the ones Nick saw):

| Style | How |
| ----- | --- |
| **A** (A1) | The picture's brightness is stretched so its darkest 3% is black and its lightest 3% white, then a 4 × 4 Bayer ordered dither: a regular grid of dots (the family of *Return of the Obra Dinn*'s 1-bit look) |
| **A+ lines** | A on a lighter picture (brightness curve 0.8, so skin is lighter), then the art's **own dark lines** drawn solid black on top. A line is an art pixel clearly darker than the brightest pixel around it, or very dark: this keeps mouths, eyes and brows |
| **F+ lines** | As A+ lines, but each grey is first rounded to one of 5 levels, so an area is one even dot pattern |
| **G** | As F+ lines with 4 levels: bolder and flatter |

The thresholds (3%, 0.8, how dark a line is) are *tunable*. Nick saw
that A alone loses some of the mouths ("none of the options capture
mouth expressions very well") and still chose it as the default. The
line styles are there for players who want the expressions.

#### Portraits (Q1)

- **Style A by default.** *Options* has a **portrait style** setting with
  **A, A+ lines, F+ lines and G** (Nick: "a toggle between a few
  rendering styles"). Each style is a separate set of pictures, about
  2 KB a face, about 120 KB a style for Chapter 1's cast. The setting
  exists only on the Playdate.
- **Size: the bust at 2×** (128 × 128 pixels), today's dialogue layout
  at half size: the speaker on the left in a double frame, the listener
  on the right in a single frame, the names under them, and a 3-line
  text box across the bottom (47 letters a line). 4× does not fit the
  240-pixel screen.
- *Claude's starting rules (Nick can veto):*
  - **The listener is faded** by turning every other pixel of its
    picture white (a 50% checker), as Nick saw in the mockups. One-bit
    has no dimming.
  - A face that faces the wrong way is mirrored, as on the PC.
  - The setting is called *Portrait style* and lists its choices by
    what they look like (wording *tunable*).

#### The combat picture (Q2)

- **The fighters are dithered in style A**, at double size (the PC's
  until ticket 1522 drew them at 4×)
  (`look-and-feel.md`, *Combat screen*), facing each other as on the PC.
  The portrait style setting does not change them: Nick saw the line
  styles on the Brigand and called his face "totally fucked up"
  (*Claude's starting rule*).
- **A fighter drawn at a size that isn't a whole number** (in
  Chapter 1 the Brigand, the Raider, Harl, the Cleric and the Mage, all
  at 1.25×) **is enlarged smoothly before it is dithered**, not by doubling pixels. Doubling
  some rows and not others broke the Brigand's face.
- **The backdrop shows only above the horizon:** the bought battle
  backdrop, lightened and dithered (Bayer 4 × 4), down to a black
  horizon line. Below it the ground is **plain white**, and the fighters
  stand on it, so they never sit on a pattern. A white rim (2 pixels)
  around each fighter keeps the tops of their heads apart from the
  backdrop.
- The plates (name, HP, damage, hit, crit) sit along the bottom and the
  result (`HIT -6`) pops up over the target, both in white boxes with a
  black edge. The striker's plate has the double edge. The motions are
  the PC's.
- *Tunable:* the horizon's height (110 pixels from the top in the
  mockup) and how much the backdrop is lightened. *Claude's starting
  rule:* the backdrop follows the PC's rules (terrain, time of day),
  each picture converted the same way.
- *Claude's starting rules (ticket 1041, Nick can veto):*
  - The backdrop is lightened as in the mockup Nick chose: each
    brightness `b` becomes `0.6 b + 0.47`, no stretch, so its darkest
    is a middle grey. It shows the rows of the picture the mockup
    showed. (1040's first conversion stretched it, which made the tree
    line solid black.)
  - Each plate is a box three rows tall across half the screen: the
    name and HP in the top of its frame, the damage, hit and crit
    inside. The mockup had both lines inside a thinner box; a box of
    the screen's text rows that holds two lines is a third taller and
    leaves less room for the fighters. The name is the bar while the
    fighter is about to strike, as in the fight box.
  - The result's box is one text row with a black edge a pixel wide,
    on the row over the target's head (the top row, under an art's
    name if one shows).
  - A fighter that is hit shows as a **black** shape for a moment (the
    PC's white one would vanish on the white ground), and a critical
    **flips** the whole picture above the plates, as a flashing map
    tile does.
  - The fighters stand 176 pixels apart, centred, feet 4 pixels above
    the plates; the motions are the PC's, pixel for pixel.

#### The launcher card and icon (Q3)

The Playdate's launcher shows a game as a **card** (350 × 155, the
default "cards" view) or as an **icon** with the game's name (32 × 32,
"list" view). Every game needs both, and a **launch image** shown while
it loads.

- **Card: the dithered title backdrop with the logo** (Nick: "B"). The
  backdrop is dithered in Bayer 4 × 4. The logo is drawn 4 pixels a
  block, its letters white, its shadow black, with a black rim one
  block wide so it reads over the dots.
- **Icon: the block S of `SHUYI`**, 2 pixels a block, black with its
  shadow as a 50% checker, on white.
- *Claude's starting rules (Nick can veto):*
  - The card's backdrop is **Fields B at dusk** (the one Nick saw). The
    card is fixed; the title's rotation is for the game's own title
    screen.
  - The first card and icon don't animate. Nick wants an animated card
    later ("seems the cards view lets you use animated gif or something
    so we should do that too at some point"): ticket 1054.
  - The **launch image** (400 × 240) is the card's look at full screen:
    the same backdrop and logo.
  - No "wrapping paper" (the optional pattern on a newly downloaded,
    unopened game).
  - A build without the bought art has the logo over a 50% checker
    instead of the backdrop (as in `0062-card-logo.png`).

#### The title cinematic (1044)

*Claude's starting rule:* its backdrops are dithered like the card's
(lightened, Bayer 4 × 4), and its logo is the card's (white letters,
black shadow and rim). Its fight shots use the combat picture above.
Nick saw the card, not the cinematic. Since 2026-10-21 that check is on the Act 1 playtest's list (1064).

As built by ticket 1044 (`cargo shuyi frame-png --playdate`, shown at ×2,
the public placeholder backdrop and fighters):
[`1044-title.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1044-title.png) (the menu, a debug build's
with Quick Battle), [`1044-prompt.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1044-prompt.png),
[`1044-map.png`](../../assets-private/story/design/playdate/1044-map.png) (turn 1's march),
[`1044-fight.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1044-fight.png),
[`1044-field.png`](../../assets-private/story/design/playdate/1044-field.png) (the whole field). In the
Simulator with the bought art (screenshots of the running game):
[`1044-simulator-title.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1044-simulator-title.png) (the
logo shot, the menu back), [`1044-simulator-fight.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1044-simulator-fight.png).

*Claude's starting rules (ticket 1044, Nick can veto):*

- **The title:** the launch's backdrop over the whole screen but the
  bottom row, its middle rows shown; the logo at the top, **3 pixels a
  block** (the card's 4 leaves no room for the menu), a block of black
  rim all round; the menu in a window (the look of 1045's windows) whose
  bottom is on the row over the help line, which is on a white bottom
  row. A notice (Continue can't) takes the help line's place.
- **No Quit** (the ticket's rule): the system menu leaves the game.
- **"Press any button"** in a window in the menu's place before the first
  press: the Playdate has no keys, and no keyboard or pad pictures.
- **No sparks:** dots are lost in the backdrop's dither.
- **No fades** (one bit has none): the menu and the cinematic each cut in
  at the middle of the PC's fade.
- **The map shots show about as much of the map as the PC's:** the file's
  zoom halved, rounded up (3× and 4× become 2×, 2× becomes 1×, so the
  whole field fits the screen), as the screen is half as wide.
- **The light:** the backdrops are already one picture per time of day;
  the map and the combat picture have no tints on the Playdate.
- **The talk and faces shots** are drawn by the dialogue screen's
  Playdate look (1043, below): the captions in its text box, the faces
  in its frames, half as far apart as on the PC.

#### The dialogue screen (1043)

As built by ticket 1043 (`cargo shuyi frame-png --playdate`, shown at
×2, the public placeholder faces): Chapter 1's opening scene,
[`1043-narration.png`](../../assets-private/story/design/playdate/1043-narration.png),
[`1043-listener-speaks.png`](../../assets-private/story/design/playdate/1043-listener-speaks.png),
[`1043-lead-speaks.png`](../../assets-private/story/design/playdate/1043-lead-speaks.png),
[`1043-choice.png`](../../assets-private/story/design/playdate/1043-choice.png),
[`1043-log.png`](../../assets-private/story/design/playdate/1043-log.png); the title cinematic's
[`1043-cinematic-talk.png`](../../assets-private/story/design/playdate/1043-cinematic-talk.png) and
[`1043-cinematic-faces.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/design/playdate/1043-cinematic-faces.png).

*Claude's starting rules (ticket 1043, Nick can veto; on the Act 1
playtest's list, 1064):*

- **The layout** is *Portraits* above at the full height: the two faces
  at 2× in 18 × 10 frames along the top (whoever speaks in a double
  frame, the other in a single one, faded), **each name in the bottom of
  its frame**, and the 3-line text box of 47 letters a line in a window
  across the bottom five rows. The screen has no row for name plates
  under the frames as well as the box.
- **The caption** goes on the top row, across the frames' tops.
- **A page holds 3 lines of 47 letters**, so a text box turns about twice
  as many pages as on the PC. The script's text is the same.
- **Narration** is in the same black letters as speech, from the same
  column (the PC's is dimmer; dimmed letters on one bit are grey dots,
  hard to read).
- **The key that goes on** (`A`) and the blinking `▼` are in the bottom of
  the box's frame, at the right.
- **A choice** grows the box upward over the faces, the replies under
  the line being answered, the focused one the bar. **The question
  before skipping** is asked in the box, as on the PC.
- **The place behind the talk is darkened in one bit by dotting its
  white ground** (light dots, one pixel in eight); its glyphs and units
  stay as the map shows them. One bit has no brightness, so the study's
  "darkened less" (60%) looks like the rest. An opening shows the place
  undarkened and cuts to the darkened look halfway through the PC's
  fade, as the cinematic cuts. A battle's scene darkens the battle
  below it the same way.
- **The dialogue log** is a window over the whole screen, its title in
  the top of the frame and its help in the bottom: a row per line, the
  speaker's name, then the text two cells in; the cursor's row the bar;
  lines seen past the one on screen in grey dots. **No faces in the
  log**: at 2× one would take 8 of its 13 rows.
- **The talk shots** wrap their text to the Playdate's 47 letters, and
  the box grows upward to hold it all (a cinematic turns no pages).

**Left to judge by playing (1064):** whether 47 letters a line in the
8 × 16 font reads well at arm's length; whether names in the frames'
bottoms are easy to find; whether the dotted place behind the talk is
too busy beside the faces; whether twice as many pages feels slow;
whether the log without faces is easy to follow.

## Open sub-questions

- Allies and neutral units on the Playdate (none in Chapter 1).
- Whether Catalog allows one purchase to cover several builds: checked
  when applying (a store question, not a design one).
