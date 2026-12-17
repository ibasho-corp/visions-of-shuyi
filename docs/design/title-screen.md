# Title screen

Decided: 2026-09-30
Source: ticket 0034

> **The title's look** (the logo, its backdrops, the campfire and its
> embers and crackle; no line under the title; the music starts at once)
> is decided in [`look-and-feel.md`](look-and-feel.md), *Title screen*
> (tickets 0811 and 0922).
> The small text mockups below predate it: where they show `Visions of
> Shuyi` and `an ASCII tactics game` as text, the game now shows the
> logo picture and no second line.

## "Press any key" on the web build

Browsers block a page's sound until the player presses a key or clicks, so on
the web build the title music could not start with the title. Nick picked a
keyboard prompt over a click.

### Nick's words

> since this is entirely keyboard driven game, using mouse makes it weird...
> can we have Press Enter or something to start instead? Or space or F or
> something

Asked: which key (A any key / B only the Confirm key), how it looks (A a
line on the title screen, like GBA Fire Emblem's "Press Start" / B a black
screen before the title), web only or Windows too (A web only / B both):

> 1A
> 2A
> 3A for now

### Rules (Nick fixed)

1. **Web build only.** The Windows game opens the title with the menu and
   music straight away, as before. "For now": Nick may revisit it.
2. **Any key starts.** Every key counts, whatever the player's key bindings
   are, so the prompt never names a key.
3. **On the title screen.** The title and subtitle show as normal. Where the
   New Game / Quit menu goes, a single line reads `Press any key`.
4. **The first key press** removes the line, shows the menu in its place and
   starts the title music.

```
                Visions of Shuyi
             an ASCII tactics game


                 Press any key
```

**As built (tickets 0820, 0833 and 0843, `assets-private/content/cinematics/title.ron`).**
The cuts were moved onto the song's changes, measured in the song file
(the agent can't hear it; Nick judges them by ear in the Act 1
playtest). Nick's playtest of Chapter 1 (2026-10-14, ticket 0833) asked
for a third of the talk, units that move as the game moves them, and the
combat scene; his round 3 (2026-10-16, ticket 0843) for a slightly
longer talk, a shorter hold after each fight, hit sounds, the logo on
the chord and a cleaner start:

| Shot | Storyboard | Built | What the song does there |
| ---- | ---------- | ----- | ------------------------ |
| The party | 0:00 | 0:00 | Starts |
| `ch01_intro` lines | 0:15 | 0:15 | Still quiet (the menu's 15 seconds end here) |
| Six faces | 0:31 | 0:30.75 | Swells into the middle section |
| `ch01_prebattle` line | 0:50 | 0:48.5 | A note, the bar before the phrase at 0:50 |
| Turn 1: the march, 3× | 1:08 | 0:56 | A note comes in after a hush |
| Combat scene: the brigand attacks the lead | 1:25 | 1:09.95 | A note |
| Turn 2: the party moves up, 3× | | 1:14.5 | On the beat |
| Combat scene: Tamsin attacks the footbridge's brigand | 1:35 | 1:28.2 | Inside the loud part (it came in at 1:25.25) |
| Aske crosses the footbridge, 4× | | 1:31.25 | An accent |
| Turn 3: the party moves up the road, 3× | | 1:35.5 | Lifts again |
| The whole field, 2× | 1:45 | 1:44.5 | Lifts again |
| The logo | 1:57 | 1:55.8 | The last chord strikes |

- **The snippets:** the first **three** boxes of `ch01_intro` (the three
  opening captions, about 5 seconds each) and the first **one** box of
  `ch01_prebattle` (Tamsin's news, three lines, up for **7.5 seconds**;
  0833 had cut it from 18 to 6, and Nick asked for 7 to 8).
- **The battle plays as turns** (one action on the real Chapter 1 map):
  one unit at a time walks, then acts; first the party's phase, then the
  enemy's. A walk goes at the game's own walking speed in a battle with
  the bought pictures (6 tiles a second), and the moves fall on the
  song's beats, about one and a half seconds apart.
  - Turn 1: the party sets off east along the road while Tamsin rides for
    the footbridge and Aske follows. In the enemy's phase the brigand
    south of the road comes down beside the lead (on the phrase at 1:08.5)
  and attacks him.
  - Turn 2: the enemy archer by the road falls back to the road bridge.
    The lead, Hollis, Rue and Maud move up the road; Tamsin crosses the
    footbridge and attacks the brigand who guards it; Aske crosses after
    her.
  - Turn 3: the party moves up toward the road bridge, Tamsin and Aske
    along the north bank. The fort is in view at the end.
- **Every fight is the combat scene**, as in a battle with combat
  animations on (the game's default), worked out by the rules
  (ticket 0832): the brigand hits the lead and falls to his counter (the
  lead is left with 10 HP of 19); Tamsin fells the footbridge's brigand
  (she is left with 13 of 21). The road fight takes 4.1 seconds and the
  footbridge fight 2.55; each shot starts so that it holds the fight's
  last moment for about **half a second** (*the agent's starting rule*)
  before the cut, and the map shot before it runs that much longer. Back
  on the map, the HP bars show what the fight left. Two enemies fall,
  nobody of the party.
- **The fights sound as in a battle** (ticket 0843): each combat shot
  plays the hit, miss, block and critical sounds the combat scene plays
  for the same attack, at the same moments, over the song, at the
  effects' volume.
- **The storyboard's "two party units bring down a second enemy"** is
  now Tamsin alone, with Aske following her across: the combat scene
  starts every fight at the battle's starting HP, so a second fight on
  the same enemy would show him unhurt.
- **The first shot** drifts from the fords down to the party; at 3× the
  party's corner of the map leaves no room to pan across them.

### Claude's starting rules (Nick can veto)

- The key that dismisses the prompt does nothing else: it doesn't also move
  the menu cursor or choose New Game.
- The line is in the dim text colour, like the subtitle, and doesn't blink.
- The bottom help line (move / select / back) is hidden while the prompt
  shows, since those keys do nothing yet. It appears with the menu.
- A mouse click does not dismiss the prompt (the game has no mouse
  controls).
- The prompt shows once per page load. Going back to the title later shows
  the menu straight away.

## Every build, keys and buttons (changed 2026-09-30, ticket 0032)

With controller support (ticket 0032, `controls.md` *Controller*), Nick
revisited the "for now":

> "pick your layout is after the screen that grabs audio focus whcih says
> press any button... so I guess we can add that screen to native build as
> well... and then use it to also infer which control style plaeyr is
> using."
>
> Wording (A `Press any key or button` / B keep `Press any key`): "A - but
> also display a keyboard and controller glyph or sprite to make it
> obvious"

Changes to the rules above:

- **Rule 1 is replaced:** the prompt shows on **every build** (web,
  Windows, Linux, later Steam), once per launch.
- **Rule 2 is extended:** any key **or any controller button** starts.
- The line reads **`Press any key or button`**, shown with a small
  **keyboard picture and controller picture** so it's obvious either works.
  How they look is mocked up for Nick first (ticket 0226).
- The first press also tells the game which the player is using: a key
  opens "Pick your layout" if no layout has been chosen yet; a button
  skips it (`controls.md`, *Pick your layout with a controller*).
- The web build still needs the first press to unlock sound; a controller
  press may not unlock it in every browser. If it doesn't, the music starts
  at the first key press instead (*Claude's starting rule*, checked in
  0226).

```
                Visions of Shuyi
             an ASCII tactics game

┌─┬─┬─┬─┬─┐                                 ╭─────────╮
├─┴┬┴─┴┬┴─┤     Press any key or button     │ ┼ ╭─╮ ◯ │
└──┴───┴──┘                                 ╰───╯ ╰───╯
```

### The pictures (ticket 0226)

Nick picked from three rendered title screens (A: three tiny keycaps and a
one-line pad on the text's own line; B: a key grid and a small pad outline,
3 rows tall; C: a boxed keyboard and a pad with grips, 4 rows tall),
2026-10-04:

> "B: three rows"

- **Keyboard on the left, controller on the right**, each 3 rows tall and
  11 cells wide, drawn with the font's line glyphs; the words sit on the
  middle row. No key or button is named in either picture.
- Screenshot of the built screen:
  [`0226-press-any-key-or-button.png`](https://github.com/ibasho-corp/visions-of-shuyi-assets/blob/main/pictures/docs/screenshots/0226-press-any-key-or-button.png).

*Claude's starting rules (ticket 0226; Nick can veto):*

- The pictures are in the dim text colour, like the line, and don't
  blink or move.
- They keep the same gap (5 cells) from the words in every language.
- **First launch, a key at the prompt:** "Pick your layout" opens over the
  title, and the title's menu and music start once it closes. Example: Mia
  presses `F` on a fresh install; she sees "Pick your layout", picks
  right-handed, and then the menu appears and the music starts.
- **Web sound after a controller press:** browsers only unlock sound on a
  key press, click or touch, not on a controller button. So a player who
  starts with a button sees the menu at once but hears nothing until their
  first key press or click; the music then starts from its beginning.
  (Built so by 0224's page script; not checked on a real controller in
  Chrome and Firefox: Nick's sign-off does that.)

## Intro cinematic

Decided: 2026-10-03
Source: ticket 0036

Nick judged animated mockups drawn with the game's font at the game's size,
playing against the title song (three ways to fit the menu, three
storyboards, three zoom styles, then his own flow). The mockups used
stand-ins: the logo as plain letters (0811 decides the real one), the rough
Chapter 1 map sketch, empty frames for faces, a made-up fight.

### Nick's words

> on the title screen, it would be great to have an actual intro cinematic...
> something reminiscient of old pokemon games and probably other rpgs like
> dragon quest
>
> basically showing a pan/zoom over a battlefield, over the overworld, past
> some characters, brief conversaiton (non spoiler segments) snippets... all
> the little things we expect from the game. It should match the length of
> the title song, and loop when the song does (i.e. take a brief pause same
> as the song currently does) and then it can show our logo whatever it
> might be and pause there during the brief pause before looping the
> song/cinematic again...

Round 1 (cinematic and menu: A cinematic first, B menu over it, C title
first; storyboards 1 "One long march", 2 "Trailer cuts", 3 "Quiet story,
then the fight"; zoom: A whole steps, B smooth, C pan only):

> 1A
> 2 2
> 3 in between A and C right now, def not B

Round 2 (what happens to the menu after a press; coming back from the game;
the lines and the lead):

> 1. There should be 1 press to get to the menu, not 2. The beginning of
> song will play (first few seconds), and then after inaction (15s timer),
> the menu will fade opacity to 0 and cinematic will start. If the player
> ever presses again it will skip to the silence part, with some sound
> effect i.e. swords clashing. Then we will again start a short timer like
> 15s or however long silence happens, and then if player again has no
> action, then menu fade and cinematic / song loops. But again player has
> agency to skip ahead to logo screen / menu screen.
>
> 2. A, with similar behavior to 1 [A: straight to the logo and menu]
>
> 3. dawg these dialogue lines are cheesy and cringe asf we'll need to
> rewrite them. but anyway we can use C [C: the lead follows the most
> recent save]

Round 3 (the cinematic starts 15 seconds into the song: A joins the song
where it is, B the song restarts, C the cinematic opens on 15 s of logo;
what is wrong with the lines; the overworld shot: A leave it out for now,
B a map made just for the cinematic):

> 1A
> 2 idk... there's just too many quips in general as a starting tone...
> quips should be during downtime, not on ch1 opening not on a serious
> battle... I'm not against quips as support ranks rise as the game reaches
> more high notes in terms of closeness but this just ain't it chief.
> anyway that's a diff ticket than this one but you can say we'll load the
> same script file anyway and just play whatever is there for first few
> lines..
> 3A but make sure to clearly document in 1010 that it updates the
> cinematic or make a new ticket dependent on both this and 1010

A setting in Options to turn the cinematic off (yes / no / later): "Later", then "Yes, an on/off setting" (see *Open sub-questions*, ticket 0844): Options has **Intro: On / Off**, On by default. Off, the title never goes idle into the cinematic: it keeps the logo, the backdrop, the campfire and its embers and the menu, and the song and the crackle loop under them. The Playdate has the row too since it has the cinematic (ticket 1044).

### The title song

`title`, New Sunrise V1, 133.7 s. Its last chord strikes at 1:55.8 and
has died away by about 1:57 (117 s); the rest is silence until it loops.
"The silence" below means the logo (1:55.8, ticket 0843) to the loop,
about 18 seconds.

| Time | What the music does |
| ---- | ------------------- |
| 0:00–0:30 | Very quiet opening, slowly rising |
| 0:31–1:24 | Middle section, moderate |
| 1:25–1:56 | Full and loudest |
| 1:57–2:14 | The last note has ended; silence until the loop |

### How the title behaves (Nick fixed)

1. **One press reaches the menu.** The `Press any key or button` press
   shows the logo and the menu and starts the song from its beginning, as
   the title does today.
2. **Left alone for 15 seconds, the cinematic takes over.** The menu and
   the title's picture go to black, then the cinematic fades in from black
   (Nick, round 3, ticket 0843: the menu no longer dissolves over the
   cinematic). Example: the player presses a key, reads the menu and puts
   the controller down; 15 seconds later the screen goes black and the
   cinematic comes up.
3. **The cinematic follows the song and joins it where it is.** The song
   never restarts for the cinematic. On launch the cinematic therefore
   begins about 15 seconds in, and its first shot is only seen on later
   loops.
4. **A press during the cinematic skips to the silence.** A sword-clash
   sound plays, the song jumps to its silent ending, and the logo and menu
   show. The player can always get back to the menu with one press.
5. **In the silence the logo and menu show.** If the player does nothing,
   the menu goes to black when the song loops (about 18 seconds), and the
   cinematic comes in from black at its first shot, with the song.
6. **The logo is the cinematic's last shot**, held for the whole silence.
   The silent end of the song is not trimmed.
7. **Coming back to the title from the game** (after a battle, "To be
   continued", Game Over): the logo and menu, the song from its beginning,
   then the same rules: 15 seconds without a press and the cinematic takes
   over.

### The cinematic's look (Nick fixed)

- **Storyboard 2, "Trailer cuts".** Shots change with **hard cuts** on the
  music's changes. No fades between shots (the title's own fades in rule
  2 are the only ones).
- **Zoom is whole steps: 2×, 3× or 4×**, always crisp. **A shot keeps one
  size while it is on screen**; the size only changes at a cut. No gradual
  zoom ("def not B").
- **Conversation snippets play in the game's real dialogue screen**, by
  themselves, with the text typing out.
- **The snippets are the Chapter 1 script itself.** The cinematic loads the
  same script file the game plays (`assets-private/content/dialogue/ch01.dlg`) and shows
  the first few lines of a scene, whatever they are at the time. There is
  no separate list of cinematic lines, so when the script is rewritten the
  cinematic changes with it. The lines shown in the mockups were **not
  approved**: Nick finds the script's opening too full of quips
  (`assets-private/story/design/setting-and-tone.md`, *Where the jokes go*; rewrite: ticket 0724).
- **No spoilers:** only the opening lines of scenes that play **before**
  the Chapter 1 battle (`ch01_intro`, `ch01_prebattle`), and never past a
  reply choice.
- **Six faces slide past with their names:** the lead, Hollis, Tamsin,
  Aske, Maud, Rue (the bought faces, 0706; names from the names table).
- **The lead follows the most recent save:** the name and face the player
  chose there. With no save, the male lead, `lead_m` (Nick, 2026-10-04,
  ticket 0706: "just use male, or randomly pick, either is ok").
- **Units march and fight** in the loud part of the song (ticket 0827).
- **No overworld shot for now.** Ticket 1010 adds it once the world map
  (1007) exists, asks Nick where it goes, and updates this storyboard.

### Storyboard

Times are seconds into the song. 0820 may move a cut by a second or two to
land on the music. "Size" is how many times bigger than normal the map is
drawn. Which units walk where and who fights whom is set on the real
Chapter 1 map by 0820; the mockup's fight was made up.

| Start | On screen | Movement | Size |
| ----- | --------- | -------- | ---- |
| 0:00 | The Chapter 1 battlefield, the party standing at its starting places, nobody moving. On launch the menu covers this shot (rule 3); it is seen from the first loop on. | Slow pan across the party | 3× |
| 0:15 | Dialogue screen: the opening lines of `ch01_intro`, as the script has them. | None; the text types out | Dialogue screen |
| 0:31 | Six faces in frames, each with its name under it, one after another: the lead, Hollis, Tamsin, Aske, Maud, Rue. | Faces cross from right to left | Faces at dialogue size |
| 0:50 | Dialogue screen: the opening lines of `ch01_prebattle`, as the script has them. | None; the text types out | Dialogue screen |
| 1:08 | Party units march from their starting places toward the enemy; an enemy comes to meet them. | Pan that follows the march; units walk | 3× |
| 1:25 | Close-up: a party unit and an enemy trade blows; the enemy falls. | Still camera; units strike | 4× |
| 1:35 | Close-up somewhere else on the field: two party units bring down a second enemy. | Still camera; units strike | 4× |
| 1:45 | The whole battlefield at once: the rest of the party advances; the enemy fort is in view. | Still camera; units walk | 2× (whole map) |
| 1:57 | The logo (0811), alone on the screen, with the menu (rule 5). Held until the song loops. | None | Logo |

### Claude's starting rules (Nick can veto)

- **The menu also appears when the cinematic reaches the logo by itself**,
  not only after a skip: whenever the logo is up, so is the menu. (Claude's
  reading of rule 5; it was in the last mockup and said to Nick.)
- **Any press while the menu is up restarts the 15 seconds**, including
  moving the menu cursor. Example: the player moves down to Load Game at 14
  seconds; the menu stays another 15.
- **A press in the silence** (after a skip) puts the menu back on the
  15-second rule instead of fading at the loop, so it never vanishes under
  a player who is using it.
- **The press that skips the cinematic does nothing else:** it doesn't move
  the menu cursor or choose New Game.
- **The timer only runs on the title itself**, not while Load Game, Options
  or another screen is open over it.
- **Fades** (ticket 0843): the menu and the title's picture go to black
  over 0.2 seconds (*the agent's starting rule*), the campfire with them
  and its crackle fading out over the same 0.2 seconds (Nick, ticket
  0922: "With the picture"), then the cinematic fades
  in from black over half a second (*tunable*); on the logo the menu
  fades in over half a second (*tunable*). **15 seconds** is Nick's
  number (*tunable*).
- **Before the first press** the title shows the logo and
  `Press any key or button` as today; no cinematic and no music yet.
- **The cinematic's sounds** (ticket 0843, replacing 0832's "no sounds"):
  its fights play the combat scene's hit, miss, block and critical sounds,
  over the song. No step sounds on the map shots.
- **The skip sound** is the game's sword hit (`hit_sword`) until Nick picks
  one (ticket 0041).
- **The song fades out on a skip** over the half second every piece of
  music in the game fades over, instead of cutting dead (ticket 0819).
  The logo and menu show at once; the song starts again 17.9 seconds
  after the skip, as long as the logo shot lasts.
- **The logo shot always has the menu** (ticket 0819). If the 15 seconds
  run out while the logo is up, the menu waits for the song to loop.
  Example: the player moves the cursor a moment after the logo appears;
  15 seconds later the logo is still up, so the menu stays until the song
  starts again, then goes to black.
- **A press while the menu goes to black** brings the menu straight back
  and counts as a normal menu press (ticket 0819). Example: the menu
  starts to darken and the player presses down; the menu is back at once
  with the cursor one line lower. **A press while the cinematic fades in
  from black** brings the menu back and does nothing else (ticket 0843,
  *the agent's starting rule*): the menu wasn't showing, so the press
  can't have meant a line of it.
- **While the song has not started yet** (its file is still loading), the
  cinematic waits at its first picture for up to 3 seconds, then runs
  without the song (ticket 0819).
- **Snippet length:** each dialogue shot shows as many opening boxes of its
  scene as can be read comfortably in its time (0818's timing; the
  counts are under the storyboard, *As built*).
- **How a snippet's text appears** (0818, *tunable*): the boxes of a
  dialogue shot share its time equally. A box types out at the text speed
  from Options and then stays up until the next. A long box types faster
  so that it is always whole for the last third of its time. Example: two
  boxes in a 16-second shot get 8 seconds each; a 60-letter line is typed
  in 1 second at Normal speed and stays for 7.
- **How the faces cross** (0818, *tunable*): at one steady speed, in a
  row, from just off the right edge until the last has left on the left.
  When one face is in the middle of the screen, half of the next is
  already in and half of the one before is still leaving. They face the
  way they move (left). Each is in the frame the dialogue screen gives
  whoever is speaking, with the first name under it ("Hollis", not
  "Hollis Marr"); the lead's is the name the player gave.
- **"The most recent save"** is the one written last, a chapter save or
  a suspend save. If that one is gone (a suspend save is used up when the
  battle is resumed), the cinematic takes the suspend save if there is
  one, else the lowest save slot in use.

### Open sub-questions

- **A setting to turn the cinematic off** (a still title for players who
  dislike motion). Nick: "Later", then in playtest round 3 (2026-10-16),
  having seen it: "Yes, an on/off setting". Built by ticket 0844 (Options, *Intro*).
- **Which sword-clash sound** plays on a skip: ticket 0041.
- **Where the overworld shot goes** and what it replaces: ticket 1010.
