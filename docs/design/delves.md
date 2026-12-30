# Dungeon delves

Decided: 2026-11-30
Source: ticket 0088

A delve is a dungeon on the world map: a small party goes down through
dark floors, each one a battle on the grid, and comes home by a Way Out.
Delves are where the legendary beasts hide (0087), and they also stand
alone as world-map places.

## Nick's words

During the hook research (2026-11-16):

> "or if our open world had some dungeon delves with creepy music and
> many floors... maybe mystery dungeon like (though with SRPG grid
> rather than party based, and with escape tile rather than moving each
> turn to a staircase if that makes sense)"
>
> "probably a subset like 3-6 depending on dungeon"
>
> "by side mode its more like a node on the world map not a literal
> option on main menu"

On the "Torchlight" sketch (dark floors, the Way Down collapsing behind
the first unit, loot kept only through a Way Out, lingering wakes
something): "this sounds fine".

Ticket 0088, 2026-11-30, over five rounds of pictures (a staged dungeon
floor in the picture look, with the dark, the hole and the marks painted
over by hand; kept local, as they show the bought art). The options he
picked are quoted as he picked them.

> **The party:** "Lord goes, swap at Way Out (Recommended)"
>
> **Floors:** "6–9, new each visit, small (Recommended)"
>
> **Damage between floors:** "Carries; Way Out floor rests (Recommended)"
>
> **The Way Down**, first round: "undecided b/w lord starts vs collapse.
> collapse sounds frantic for a classic playthrough. wonder if it will be
> too unfair."
>
> Second round: "3 turns per battle just feels too fast, the turn limit
> shouldn't be so punishing, probably 5 turns if we have a bot tuner to
> ensure its not overly harsh and yea maybe anyone should be able to
> start it. then we could keep the collapse so long as there is a vix tip
> that it will happen and maybe some top corner Turn 1 / 5 before
> collapse type thing"
>
> **Lingering** (a second count that wakes a monster), on reading it:
> "im not sure what this means I thought the collapse was the turn limit
> please explain more cuz now if the collapse isnt the turn limit then im
> confused about earlier questions. Lets clear this up first"; then
> "stop playing cutesy w me and use non game terms... use a lot of words
> so I understand wtf ur on about..."; then, on a turn-by-turn
> explanation: "in that case one timer, and not even the 10/5 timer you
> propose, depending on mob density I would want the timer tighter. Like
> a single 7 turn cave in timer or smth. The powerful monster is cute and
> a persona throwback and I like it but I think cave in is more inspired"
>
> **How a floor ends:** "probably should require a victory condition of
> everyone thru way down or all enemies killed. if any enemy left
> standing --> they join next battle. and for our units affected by
> collapse they will be proportionately displaced from the rest of the
> party by however far away from way down they were when it collapsed.
> we should prob keep approximately the same enemy density per floor so I
> think the 7 turn range might be a good starting point. don't need to
> consider density or turn ranges atm but could revisit"
>
> On that rule written back to him: "Yes, but enemies only follow after a
> cave-in"
>
> **A safe landing for a unit left behind:** "no, proportionately
> displaced, even if its thrown near an enemy"
>
> **How far units see** (2 or 3 tiles, shown side by side, then with the
> party spread out): "2 tiles"
>
> **Enemies you can't see.** On fading footprints and noise rings,
> animated: "these both suck and make the fog of war useless... it
> shouldnt show their exact location but probably be a more directional
> indicator / how many in that direction indicator... something that can
> do that visually would be better, this current mockup is too much
> info". On arrows with a count: "1 and 2 is the opposite of what I want.
> I want something indicating it not a literal interpretation. 3 is in
> the right direction and might work but keep trying". On eyes in the
> dark, the dark creeping in, uneasy units and guttering light: "eyes or
> the glows from before... can we see both side by side"; then "eyes /
> red glow as options in the menu with eyes as the default. both looks
> bad it wont be an option"
>
> **Loot and defeat:** "not sure what marked chests means but otherwise
> probably retry from last checkpoint makes most sense"; on marked
> chests (Lufia II's blue chests) explained: "retry is a pure retry, dont
> keep anything"
>
> **Rewinds:** "3 per stretch of 3 floors (Recommended)"
>
> **A unit that falls in Casual:** "At the next Way Out floor
> (Recommended)"
>
> **Coming back:** "Top or any Way Out reached (Recommended)"
>
> **The mark on the world map:** "C looks best but anyway we'll be
> replacing the glyph icons with real images at some point so just say C
> is the low res option or whatever"

## The rules

### The place and the party

- A delve is a **place on the world map** (`world-structure.md`), not a
  main-menu mode. Entering it opens the party picker.
- **The party's size is set by the dungeon**, between 3 and 6. The player
  picks who goes. **The lord always goes** (so "the lord falls = game
  over" stays the one rule, `death-and-difficulty.md`).
- Units not picked wait at camp and earn nothing, as undeployed units in
  any battle. The world map doesn't run while the party is down there.
- On a **Way Out floor** (below) units can be swapped: send a unit home,
  bring one from camp down. The party stays inside the dungeon's size
  range, with the lord in it.

### Floors

- A dungeon has **6 or 9 floors** (a multiple of 3; the dungeon sets
  which). Each floor is one battle on the grid.
- **Floors are generated new on every visit**: rooms and corridors of
  about **14 × 10** tiles (*tunable*). A beast's lair at the bottom is
  drawn by hand (0087).
- **About the same number of enemies on every floor** (Nick: "keep
  approximately the same enemy density per floor"); their count is
  *tunable* and checked by the bots.
- The floor's music is the `dungeon_tense` cue (`audio.md`) unless a
  dungeon names its own.

### The hole down (the Way Down) and the count

- Somewhere on each floor, in the dark, is a **hole down to the next
  floor**. Any unit can walk into it as its move; it then leaves the
  floor and waits on the next one.
- **One count per floor:** **7 turns** (*tunable*, the same on every
  floor for now; Nick: the balance bots check it isn't too harsh). It
  runs from the floor's first turn and is shown in the screen's top
  corner, for example `Hole caves in: turn 2 of 7`. Walking into the hole
  early doesn't change it. There is no other timer on a floor (the
  monster that wakes was dropped for the cave-in).
- The **first time** the player meets it, a Vix tip says the hole will
  cave in (its words wait for the writer, 0766).
- **The floor is won** the moment either:
  - every player unit still standing has walked into the hole, or
  - every enemy on the floor is dead; then the whole party goes down
    together and nobody is left behind.
- **When the count runs out**, the hole caves in and the floor ends:
  - **Your units that didn't make it** start the next floor away from
    the group, **as far from the group as they were from the hole** when
    it caved in. A unit 9 tiles from the hole lands about 9 tiles from
    the others. There is **no safe spot**: it may land next to an enemy.
    It doesn't die from the fall.
  - **Enemies still alive** follow the party down and join the next
    floor's battle, placed by the same rule: as far from the group as
    they were from the hole.
  - **If nobody walked into the hole**, everyone falls: each unit lands
    as far from the next floor's starting spot as it was from the hole.
- Enemies left alive when the floor is **won** by everyone walking in do
  **not** follow (Nick: "enemies only follow after a cave-in").

### Between floors

- **Damage carries down:** a unit starts the next floor with the HP it
  ended this one with. Staves and Vulneraries are how it heals.
- **A Way Out floor (every third floor: 3, 6) is a rest:** the party's HP
  is restored, Preparations opens (items from the convoy), units can be
  swapped, and the rewinds refill (below).
- EXP and levels are earned as in any battle.

### The dark

- Delve floors are **dark**. Each unit **sees 2 tiles** round it (a
  circle of radius 2 on the grid, 5 × 5 at its widest). The floor's
  layout shows dimly so moves can be planned; **units in the dark are
  hidden**.
- **Enemies see by the same rule**: they act only on what their own
  units see (the AI and the bots follow the rule, never the whole
  state).

### Hints of enemies you can't see

They suggest, never show: no tile, no exact count.

- **Eyes in the dark (the default):** pairs of glowing eyes blink in the
  dark roughly where unseen enemies are, never on their real tiles, and
  a pair comes and goes so they can't be counted.
- **A red glow:** the edge of your units' light glows red on the side the
  danger is on, stronger with more enemies or closer ones.
- **An option in the Options menu** picks one of the two; the eyes are the
  default. Both at once is not an option.
- *Starting values (tunable):* the hints count unseen enemies within 10
  tiles of a player unit, grouped by direction from the party.

### Loot, defeat and retrying

- **The haul** is the gold, items and materials found since the party
  went in. It comes home only when the party **leaves by a Way Out**.
- **A defeat** (the lord falls, or every unit on the floor falls) is a
  game over that offers **Rewind** (if charges are left) or **Retry from
  the last Way Out floor** (or from the entrance, before the first Way
  Out).
- **Retry is a pure retry:** everything goes back to how it was when the
  party reached that Way Out floor (units, HP, EXP, the haul, rewinds).
  Nothing found since is kept. There are no marked chests.

### Rewinds

- **3 rewinds for each stretch of three floors** (*tunable*), refilled on
  every Way Out floor and at the entrance. They can be spent on any of
  those three floors.
- Leftovers pay the usual unused-charge EXP bonus (7% of a level each,
  `death-and-difficulty.md`) on reaching the next Way Out floor.
- A retry from a Way Out floor gives back the rewinds the party had
  there.

### Falling in Classic and Casual

- **Classic:** a unit that falls dies, as in any battle.
- **Casual:** a unit that falls retreats and is back **at the next Way
  Out floor** (not on the next floor); until then the party is one short.

### Coming back

- A dungeon can be entered **any time** it's open. The floors are new on
  every visit.
- A visit starts **at the top or at any Way Out floor the party has
  reached before** (reached floor 6 last time: start on floor 6).
- What happens to a beast's dungeon after its beast is beaten is 0087's.

### The mark on the world map

- A delve's place is a **cave mouth** (a dark arch) on a **stone-grey
  square**, with the enemy level above it like the other battles
  (`look-and-feel.md`, *The world map*; Lv8 in the picture). It differs
  from the random skirmish's grey `?` by its symbol. This is the
  low-resolution stand-in: real icons replace every place's square later
  (1082).
- The side panel, on the cursor: the dungeon's name, `Dungeon`, its level
  and its number of floors (`Lv 8 · 6 floors`), and the deepest floor
  reached (`Deepest: floor 3`) (*the mockup's wording, tunable*).
- The glyph look uses the same symbol from the font on the same square
  (*Claude's starting rule*).

## Open sub-questions

- **The bottom floor of a dungeon with no beast:** what waits there, and
  whether the count runs on it (it has no hole). Starting rule for 1277:
  the last floor (6 or 9) is a Way Out floor, so its stop comes on
  arrival; its battle has no hole and no count, is won by routing its
  enemies (or by beating the beast, 0087), and winning it ends the visit
  with the haul.
- **How a Way Out floor is presented:** the starting rule for 1277 and
  1281 is a stop on arrival (rest, Preparations, the swap, then `Leave` to
  go home with the haul or `Go on` to play the floor). The Way Out is
  left by choosing to, not by walking to a tile.
- **Light other than a unit's own sight** (a torch, a fire, a brazier):
  none today. Nothing lights a dark tile but a unit seeing it.
- **Whether some classes see farther** in the dark (as Fire Emblem's
  thieves do): asked, not answered. Everyone sees 2 tiles until Nick says
  otherwise.
- The count's length per floor size or enemy count: Nick, "don't need to
  consider density or turn ranges atm but could revisit".
