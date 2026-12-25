# Roadmap

Goal of the first phase: **a playable, story-driven Chapter 1** on Windows and
in the browser, then publish to itch.io, then Steam.

All work is in [`tickets/`](../tickets/README.md). Status is read from the
folders: `tickets/open/` vs `tickets/done/`.

> **The critical path now is Act 1** (2026-10-21, ticket 0129): Chapters
> 1–8 (`assets-private/story/outline.md`) playable on the web and on the Playdate,
> then **one** playtest of the whole act by Nick (**1064**). It replaces
> Chapter 1 playtest round 4 (0804) and the Chapter 1 play-through on the
> Playdate (1050), both folded into 1064. Nick, the same day: "any tickets
> that say 'check after merge' aren't gonna happen -- I will save all my
> checking for either design (i.e. 00 tickets) or for the full act 1
> playtest itself." So he answers design questions, does setup steps, and
> plays once at the end; the bots (0506, 0509, 0512) check balance. The
> engine carve is done (1118); the plan, in phases, is *Act 1 critical
> path* below.

## Milestones

| Block | Milestone | Outcome | Tickets |
| ----- | --------- | ------- | ------- |
| `00xx` | Design decisions | Nick's answers recorded in `docs/design/` | 0001–0029 |
| `01xx` | M0 Foundation | Workspace, CI on 3 OSes, security scanners, SonarCloud, mutation gate, release + Pages pipelines | 0101–0108 |
| `02xx` | M1 Engine | Coloured glyph console in a window and browser, keyboard input with right/left-handed layouts, screens + test harness | 0201–0208 |
| `03xx` | M2 Core rules | Maps, units, pathfinding, combat, turns, items, rewind, gold/shops, spells, terrain magic, class skills, Combat Arts — pure and heavily tested | 0301–0312 |
| `04xx` | M3 Battle UI | Cursor, move/attack loop, forecast, combat playback, info screens, tips, item menus, preparations, shops, spell menus, battle notes, skill menus, combat scene art, arts menu | 0401–0414 |
| `05xx` | M4 Enemy AI | Enemies that fight back, animated enemy phase, boss arts; automated playtest bots, autobalancing | 0501–0509 |
| `06xx` | M5 Progression | EXP and class points, level-up screen, promotion and reclass, level-up sounds | 0601–0605 |
| `07xx` | M6 Story & dialogue | Story bible, dialogue engine, two-portrait scenes, Chapter 1 art + script, lead reply choices | 0701–0708 |
| `08xx` | M7 Chapter 1 | Full flow, saves, Chapter 1 content, **Nick's playtest**, options, colour themes, music, credits, end-of-battle music, results, title art, chapter card, transitions | 0801–0813 |
| `09xx` | M8 Release | itch.io, Windows polish, Steam readiness; the launch: plan, store pictures, trailer, Steam page, clips, demo for Next Fest, press kit, runbook ([research](research/2026-12-20-ai-disclosed-steam-launches.md)) | 0901–0903, 0939–0947 |
| `11xx` | The engine | Shuyi Engine, an open-source 2D engine carved out of this codebase; the game built on it ([`docs/engine/`](engine/README.md), [its repository](https://github.com/ibasho-corp/shuyi-engine)) | 1101–1118, 1131, 1151–1153, 1157, 1158–1187 (the rest moved to the engine's repository) |

**Audio** (decided in 0020, [`docs/design/audio.md`](design/audio.md)) runs
across the blocks: **0212** playback plumbing → **0213** our own sounds and
**0214** the imported music and sounds → **0424** battle sounds, **0425** menu and
cursor sounds, **0710** `@music` in scenes, **0807** title and battle music,
**0808** credits screen, **0809** victory/defeat stings and Game Over music
(picked in **0022–0024**); later places get their music picked in **0025**
world map, **0026** capital, **0027** camp, **0028** shops (played by 1007,
1003, 0409). Level-up and EXP sounds are Nick's own work (**0605** plays
them once he supplies them). The Content ID check of the music (**0904**) was
closed without doing it: Nick chose to swap a track or add a streamer mode
only if a claim ever happens (`audio.md`).

**Title intro cinematic** (Nick, 2026-10-01: a cinematic on the title as
long as the title song, looping with it, ending on the logo): **0036**
decided 2026-10-03 (`design/title-screen.md`, *Intro cinematic*: one
press to the menu, the cinematic after 15 idle seconds, a press skips to
the logo; "Trailer cuts" storyboard; whole-step zoom; it did not wait for
**0811** title art, the logo shot shows whatever 0811 makes) →
**0228** pan and zoom over a glyph scene → **0817**
cinematic file format and player (also needs **0227**, the music clock,
which has no open dependencies and can start any time) → **0818** character and conversation shots and
**0819** the title plays it in time with the music, and **0827** shots
where units march and fight → **0820** the real shots (after Chapter 1's
map, faces and script) → **1010** the overworld shot (after the world map,
1007; Nick places it). **0041** picks the skip sound (any time). **0724**
rewrites the Chapter 1 script with fewer quips; the cinematic shows that
script's opening lines, whatever they are. On the Chapter 1 critical path
since 2026-10-12 (see *Playtest round 2* below).

**Playtest round 2** (Nick, 2026-10-12, after playing `v0.1.0`: the
feedback "impacts my first impression more than I thought"; 0804 is parked
until it is built). 0804 now also waits for: **0727** a Confirm tap no
longer fast-forwards the next page of dialogue · **0724** the script
rewrite (American English, lines that read plainly) · **0447** the
player's blue outline easier to see · **0444** the cursor easier to see (done) ·
**0055** → **0448** which enemies can attack the tile you are moving to ·
**0442** Combat Arts in their own menu · **0439** the 1× / 2× zoom (and
which one the game starts at) · the title's logo and cinematic (**0012** →
**0811** → **0819** → **0820**, with **0817**, **0818**, **0827**) ·
**0830** the Game Over animation with the logo (after 0811). All of these
are on the critical path now.

**Playtest round 3** (Nick, 2026-10-14, after playing `v0.2.0`: "it's my
top priority to get all this feedback done and then replay ch1 over and
over to get the feel correct"). 0804 now also waits for: **0607** the lead's
portrait on level-up · **0451** point at a hurt
ally to heal · **0452** forest tiles that show where the forest ends ·
**0429** what a skill or art does, shown while choosing it · **0728** the
Chapter 1 script reworked as scenes (0719, 0722 and 0726 wait for it) ·
**0729** the dialogue log · **0730** the keeper's softer eyes · **0832** a
combat-scene shot → **0833** the title cinematic moving like the game
(also after 0728) · **0834** the sergeant less dominant · and the decisions
**0056** Cinder Oath's range (decided 2026-10-15: range 1, the enemy
can't counter; built by **0317**), **0057** a tutorial (decided 2026-10-14:
New Game asks how familiar you are, a Fox Miko guide, checklist lessons in
Chapter 1, Guides in the battle menu; built by **0455** the guide's face in
the tip box, **0835** the familiarity question → **0456** checklist lessons
→ **0457** the lessons → **0458** new tips and Guides → **0731** the guide's
name and lines), **0058** which options
belong to a save (decided 2026-10-14: player profiles hold every option
and their own saves; built by **0836** profiles under the options and saves
→ **0837** the title's Profile screen (also after **0839**, leaving
Options asks whether to keep the changes), and **0838** the tutorial level
in Options, after 0835 and 0839), **0029** backgrounds behind conversations (decided 2026-10-15:
the talk over its place, darkened; a short moving opening where the script
asks; the battle map for talk around a battle; built by **0732** the
`place` directive and the darkened place → **0733** Chapter 1's yard and
study → **0734** the moving openings, whose sign-off asks again about the
scene music), each with the tickets it creates. All of these are on the critical path now.

**Playtest round 4** (Nick, 2026-10-16, after playing `v0.3.0`: "generally
it's an 8/10, where before it was 3 or 4/10... we can park playtest 4 til
after engine carve and playdate port"). **The engine carve (to 1118) and
the Playdate port (to 1050) come first**. 0804 and every round 3 ticket
wait for both, except **0464**, **0467** and **0841** (tutorial bugs the
Playdate shares), which wait for nothing and come before 1050.
Then 0804 waits for: **0736** research what makes
fantasy dialogue compelling → **0737** the Chapter 1 script written again
from the beats (0719, 0722 and 0726 now wait for it) → **0742** other music
for three scenes · **0738** the places' round 3 notes (longer openings, no
outline on actors, a lighter study, the party at the toll-fort) · **0739**
how much faces dim over a place · **0740** narration left-aligned (after engine#2305) · **0741**
the pre-battle place reads as the chapel green · **0843** the intro's fixes
(longer news, shorter fight hold, hit sounds, the logo on the chord, a
start through black) · **0844** a setting to turn the intro off · **0446**
the sergeant's combat picture · **0449** arrows where the map goes past the view (done)
· **0466** a zoom tip · **0464** lessons only when they can be done →
**0465** the end of the lessons points at Guides and offers a fresh start ·
**0467** tips lost before they show · **0841** Tutorial None stops what's
queued · **0463** the forecast's weapon swap easy to find · **0468** Vix's
ears · **0842** Vix's profile nudge on the title · **0250** key names that
stand out (decided: key caps; built by **0254** after engine#2347 and
engine#3215) · **0847** a better dialogue log key · **0461** the road up to a
bridge · **0462** aiming starts on an enemy · **0318** Cinder Oath can't
counter · **0845** the objective becomes defeating Chapter 1's boss → **0846** the lead
a little stronger. Parked, not before round 4: **0063** rework the intro's
shots, **0064** a story role for Vix, **0065** naming Vix and the lead,
**0469** pictures in Guides, **0908** polish before the Steam release
(sparks, arrows; 0903 waits for it).
**Folded into the Act 1 playtest (2026-10-21, ticket 0129):** round 4
was never played; 0804 and 1050 closed into **1064**, which waits for
every round 4 ticket above, and none of them waits for 1118 or 1050 any
more (Lane G of *Act 1 critical path*).

**A new player's Chapter 1 session** (Nick, 2026-11-22, watching a
player new to games play Chapter 1; all on the Act 1 critical path, by
Nick's pick, except the terrain rules, which wait for their decisions):
**1311** the low-HP tip shows whenever its moment comes · **1312** Vix's
tip steps aside while unit info or another full page is open · **1319**
stronger move and attack range colours · **1320** the game fills a
1280×720 window · **0267** the game's screen is 16:9 (Nick, 2026-12-15) · **0882** a volume is a straight
percentage of full (Nick, 2026-11-26: music at 20 played at 0.4%) · **0095** how the lead stands out on the map → **1313**
· **0098** a mode easier than Casual → **0880** the mode → **0536** a
newcomer bot · **0096** the tileset overhaul, moving tiles and drifting
effects, and **1314** a graphics tier per target with a still fallback
for every moving look (Nick: the Playdate and a future GBA come later
but are never forgotten) → **1315** flowing water and swaying trees ·
**1316** drifting petals · **1318** the tileset overhaul (ground and
river) → **1359** hills, **1360** the fort and lamps · **More life,
chapter by chapter** (Nick, 2026-11-23, after Stardew Valley's small
touches): **1322** ambient sound and **1323** hit particles and map
touches (with 0096, the palette) → **1332** the ambience player ·
**1333** hit bursts in the fight · **1334** dust, splashes, heals and level ups → **1547** creatures
(both after 1316) · **1521** cloud shadows (code-made) → **1550** their
build, two effects on a map and an Options switch → **1370** ·
**1362–1369** each chapter's maps picked
(Chapters 6–8 after their battles) → **1370–1377** their data; and
apart from the particles, **1324–1331** each chapter's sound beds
picked (after 1322; Chapters 6–8 after their battles) → **1335–1342**
their data (after 1332) → **1344**
passing calls asked again (Nick: not "for now"); **1317** every
ticket says what the lesser targets get (after 1314) · **1321** Vix's
tips show a small moving picture (after **0469**, widened to the tip
box). **1459** the pictures keep each topic's important part in frame and
scale to fit, and **1460** window frames stay on screen and apart (Nick,
2026-12-03). Not yet on the critical path: **0099** deep water and who swims →
**0336**. On it since 0097 (2026-12-05: Chapters 3–5 get them):
**0337** barricades · **0338** doors and ledges → **1474** Act 1's
battles get them (before 1064).

**Replaceable graphics** (Nick, 2026-10-01: swapping the map's glyphs for
sprites from image files must be a small job; ADR-0038): **0231** pictures
in the frame as sprite items (no open dependencies; 0711 and 0413 now draw
bought art with it, so it is on the Chapter 1 critical path) → **0232**
`cargo shuyi frame-png`, a picture of any scripted frame without a window.
**0432** the battle map is painted by a map skin from a plain-data map
scene, look unchanged (no open dependencies) → **0433** a sprite skin read
from a tileset file, behind the debug menu, and **0434** battle tests read
the scene instead of cells. Bots and play records already never touch the
look (ADR-0033); 0505 and 0508 now check it.

**Bought art on the battle map** (Nick, 2026-10-02, ticket 0038: he bought
the whole Mega Tiles bundle and chose its tiles and map sprites for the
battle map, with per-map lighting and a zoom key): after **0433** and
**0110**, **0436** units as the bought map sprites (→ **0440** they step
on the spot and walk along their path) → **0437** terrain from
the bought tilesets (auto-tiling; done 2026-10-03, ADR-0052) → **0438**
per-map lighting (done 2026-10-12, ADR-0058); **0439** the
1× / 2× zoom toggle (after 0433; Nick picks its key when it is built).
Nick wants the bought-art map in his Chapter 1 playtest, so **0432, 0433,
0436, 0437 and 0440 are on the critical path** (0438 is not; 0439 is since
2026-10-12, for playtest round 2).
**0039** (done 2026-10-02) settled the rest: sprites step and walk (0440,
which the playtest waits for), an up or down arrow marks a unit under an
effect (0436), dialogue shows the busts at 4× (0711), and players may
pick the glyph look in Options (**0824**, after 0436 and 0805; not on the
critical path).

**Machine-made now, replaceable by people later** (Nick, 2026-10-03,
[`docs/design/voices-languages-and-script.md`](design/voices-languages-and-script.md):
AI voices with an off switch, machine-translated Japanese and Chinese
options (Chinese added 2026-10-04), and a
script a hired writer can take over; **not** a blocker for Chapter 1 or
Act 1). Shared first step: **0717** every dialogue line gets an id (no
open dependencies).
*Japanese* (ADR-0045): **0042** Nick picks the Japanese font, names and
title (how a language is chosen and labelled was 0045's, for every
language) → **0233** screen text by key (no open dependencies) → **0234** the
rest of the screens (the battle and class change screens: **0243**) and **0235** data names, tips and dialogue (also needs
0717); **0236** wide glyphs (the first wide font: Chinese's, since
0042 is open; engine#2301 done) → **0237**
line breaking for Chinese and Japanese (after engine#2302); **0825** the Options row (after 0805); **0718** the translation
pipeline → **0719** Chapter 1 and the screens in Japanese (after 0716).
*Chinese (Simplified)*, on the same engine work: **0045** done
(2026-11-24, Chinese first: 姝怡, the title 姝怡的魔幻之境, Fusion Pixel
12px, Nick's wife checks the lists and plays Chapter 1) → **0239** a
wide font per language and Chinese line breaking (after 0236, 0237;
engine#2303 done) → **0261** Unifont 16px as a second font in Options
(after 0825); **0262** typing Chinese names with the system's input
method (after 0068; not Chapter 1); **0725** done (2026-11-25: the
pipeline, the glossary, the Chinese names and the style sheets, in the
private repository's `story/zh/`; the pack itself lands with 0726)
→ **0726** Chapter 1 and the screens in Chinese (after
0716, 0825, Nick's wife's review of the lists, and **0934**: the demo
keeps a pack's entries for what it holds; 0719 waits for it too).
*Voices* (ADR-0046, ADR-0107): **0043** done, Nick picked the tools, what is
voiced and each voice by ear; **0238** playback plumbing (after 0717) →
**0754** the voice's word for the player's name, **0720** the dialogue screen
plays them, **0721** the generation tool, **0752** done, directions on script
lines (ADR-0109) → **0758** Chapter 1's directions, **0826** the Options rows
(after 0805) → **0722** Chapter 1's voices → **0755**, **0756** Japanese and Chinese,
**0077**, **0757** later chapters; **0475** → **0476** Vix speaks; **0859**
auto-advance; **0860** a New Game options menu.
*Script:* **0723** a scriptwriter's kit (after 0715).
*Disclosure:* **0907** credits and store text say what is machine-made
(0901 and 0903 use it).

**The engine: Shuyi Engine** (Nick, 2026-10-14: split an open-source,
general 2D engine from the game, which stays paid; networking too, "if it
turns out feasible without jeopardizing our own velocity").

- **The study.** Ticket 1101: [`docs/engine/feasibility.md`](engine/feasibility.md)
  is the report and ADR-0063 the split.
- **Nick's answers.** Plan B. The engine's own repository,
  [`ibasho-corp/shuyi-engine`](https://github.com/ibasho-corp/shuyi-engine), is public under MIT OR Apache-2.0 and
  holds its ADRs, tickets, decisions and roadmap. The extra game styles
  and networking are parked until the engine reaches parity with the game.
- **The critical path.** From 2026-10-16 the carve was the critical
  path; it is done (1118). Since 2026-10-21 the critical path is Act 1
  (the note at the top, *Act 1 critical path*).

The order:

1. **Done or any time:**
   - ~~**1102**: the `engine/` folder and the boundary gate~~ (done).
   - **0059**: whether the tactics kit is open, and who may contribute.
     Any time.
   - **0060**: does the army ever walk around freely? After 0804.
2. **Now, the carve, one at a time (the critical path):** **1103** → **1104** →
   **1105** → **1106** → **1107** → **1108** → **1109** → **1110** →
   **1111** → **1112** → **1113**. **1114** (the tactics kit in `core`)
   runs beside them. Then **1115** and **1116** → **1117** → **1118**,
   the first example. **1151** (the engine-friction rule: game code far
   bigger than the job triggers a review) can start once 1118 is done.
   Then ~~**1131**, the code moves to the engine repository~~ (done
   2026-10-19; the game builds on its releases since **1766**), then
   **1152** (the engine-change skill for two repositories) → **1157**
   (the engine parts of open game tickets move to the engine repository)
   → **1153** (the first friction sweep of the game).
   - **What the sweep filed** (`docs/engine/friction.md`, *Sweeps*):
     game tickets that delete the game's own versions once the engine
     has the piece, each blocked by its engine ticket: **1158** and
     **1159** (screen results, engine 2306), **1160** (list cursor,
     2307), **1162** (menu values, 2308, after **1161**), **1163**
     (questions, 2309), **1164** (the profile screen, 2310), **1165**
     (drawing helpers, 2311), **1166** (frame time, 2312), **1167**
     (map skins, 2313), **1168** (option rows, 2314), **1169** (content
     loaders, 2208 and 2209), **1170** (the Playdate front end, 3010,
     3028 and 3029; now waits for engine 2388, the inks as
     patterns, and 3096, the export's package and features). Ready now, no engine needed: **1161** (one list
     mode in the battle), **1171** (one owner for the campaign
     settings), **1172** (`code-lines --tree` for sweeps), and **0470**
     (the forecast's kill mark as a sprite). None is on the Chapter 1
     critical path.
   - **What the engine's own tickets need of the game:** **1175** (the
     game's `main` and tests on the engine's platform boundary, engine
     3003), done by whichever PR first moves the pin past 3003. 1170
     builds on it.
   - **What the 0506 sweep filed** (2026-10-22): **1180** (the game's
     playtesting on the engine's: engine#2129–2132, #2532, #2533,
     #2021).
   - **What the retro of the last 50 PRs filed** (2026-10-22): **1183**
     (0509's autobalance on `shuyi autobalance`, engine#2541; done by
     0509's PR, since **1188** pinned engine#2541),
     **1184** (the engine's one-bit look replaces the game's one-bit
     skins of engine screens, engine#2371, after 1077), **1185** (the
     first sweep's leftovers: frame time, yes/no prompts, cursors,
     cuts), **1186** (one rule for a broken content file,
     engine#2233), **1187** (friction estimates against a reference,
     the signals in the PR). None is on the Act 1 critical path.
   - **Then the next friction sweep**, when the `11xx` block closes:
     **1432** (the fourth sweep; 1397 ran the third on Nick's request),
     written by **1174** (an area column in the friction log, `cargo
     xtask friction-check` in the gates, net lines for refactors) and
     blocked by the block's other open tickets, so it is scheduled, not
     left to whichever session notices.
3. **Then the engine's own tickets, in its repository:** its MVP
   (parity), then what comes after, and the parked tickets. Our game's
   own multiplayer stays **0053**'s decision, after launch.

## Act 1 critical path

Written 2026-10-21 (ticket 0129, Phase 0: the backlog moved off the
Chapter 1 playtest gates onto 1064). Only Chapter 1 exists as content
(`assets-private/content/chapters/ch01.ron`); the chapter flow already chains chapters
with `next`. Phases run in order, but Phase 1's questions and Phase 2's
lanes overlap: a lane starts as soon as its own tickets are ready.
Within a lane, → is order and · is "side by side". Act 1 waits for the
playtest bots' engine tickets (engine#2125–2128, Lane C; re-gated
2026-10-21 by 0130; engine#2128 added by 0506), and engine#2398's
per-request fade to silence for **1087**'s 3 s fade-outs (**1080**'s
fade-ins are at the pin, engine 2341).

**What each chapter still lacks** (ticket 0877): `cargo xtask
act1-coverage` prints a table of Ch1–Ch8 by battle, map, script, faces,
battle and map art, voice, backdrop, music, seals and supports, each
cell `ok`, `n/m`, `missing` or `deferred (<ticket>)`, and warns of every
shipped system whose data table is empty (supports, camp). Every piece
passes its own gate, so this is the one place the gaps after Chapter 1
show; it reads the content, and the bought art and voices when they are
checked out. It is a report and never fails. A gap a decision defers is
listed in `crates/tools/src/act1_coverage/deferred.ron`; `--list` names
the ids behind each count, for a session to work from (the default
output names none, so it can go on a public page). 1064's checklist
shows its output.

**Phase 1: Nick's design queue**, in this order (each unblocks the
tickets in brackets):

1. **0037** building tiles, capturing, healing tiles (done: house, gate,
   throne; seize only; no tile heals → 0322, 0471)
2. **0044** the Preparations shop's basics and tiers (0443, 1070) →
   **0073** four armour weights (0321, 0320, Chapter 1's loadouts) →
   **0074** the Steel armour sold from Chapter 5 (its data ticket)
3. **0028** shop music (0473)
4. **0069** Act 1's battle rules: the escape objective, a boss who
   flees, a boss who can't die, a story death and its Classic fallback, the
   kinds of side-quest reward, what each early chapter introduces
   (0319, 0848, 0849, 0750, 1072, 1083, 1084)
5. **0025** world map, **0026** capital and **0027** camp music (1007,
   1003) · **0071** story-battle themes and scene music for Chapters
   2–8 (0848–0854)
6. **0070** faces and combat pictures for the new cast (0848–0854,
   1069); **0076** the two it left open, the shieldbearer and the Hound lieutenant
   (0848, 0851, 1069)
7. **0606**'s question, where to promote and reclass (asked inside 0606
   before it is built)
8. **0013** the number scale, decided before Act 1 is balanced
   (0848–0854, 1070–1072, 1083, 1084; done 2026-10-22: FE-sized, built by 0323
   and 0608)
9. ~~**0018** higher-rank arts and special weapons~~ ✅ decided
   2026-10-26 (0325–0329, then 0848, 1072, 1083 and 1084)
10. **1007**'s world-map glyph mockup (asked inside 1007 before it is
    built)

Optional, any time: **0812** chapter title card, **0813** screen
transitions, **0067** the bought tiles and sprites on the Playdate's
map, **0063**–**0065** (the intro's shots, a story role for Vix, naming
Vix and the lead). Asked when their ticket is picked up: the questions
inside Lane G's tickets (0250, 0449, 0463, 0739, 0741, 0742, 0846,
0847) and 1062's; **1009** (quest recruitment) only if 1083's runaway
recruit joins outside battle.

**Phase 2: systems**, in lanes that run side by side:

- **A. World map:** **0322** the house, gate and throne tiles (after
  0037) → **0313** save the village · **0471** a tileset for poor
  houses and a throne (after 0322) → **0460** import the cottages,
  throne and moving fire (Nick buys) · **0094** houses on fire? · **0409** the shop
  screen → **0473** its music (after 0028) · **0443** the Preparations shop tab (after
  0044) → **0474** a negative bonus reads `Res -3` · **0606** promote and reclass · **1003** supports and camp
  screens (after 0027) → **1007** the world map (after 0409, 0025,
  0026; mockup first) → **1008** skirmishes → **1065** the act ends
  (closing scene, "Act 1 ends", the army carried over) · **1074** a
  discovered side quest shows when it closes (after 1007) · **1081** Vix
  explains the world map (after 1007, 1070) · **1082** icons for the
  world map's picture look (after 1007) · **1198** the world map's
  shortcuts on the Key bindings screen (after 1007, engine#2395).
  **1080** corrects both camp and map music: 3 s fade-ins after 5 s camp
  quiet or 30 s map quiet, on engine 2341 → **1087** the 3 s fade-outs
  (after engine#2398); ordinary switches keep their default duration.
- **B. Battle rules:** **0319** escape, a boss who retreats, a boss
  who can't die, a scripted death (after 0069) → **0324** the escape
  objective names its exit · **0511** bosses use their
  debuff and stance arts · **0513** green units carry their own
  consumables (0044) · **0321** the four armour weights in the data
  (after 0073) → **0320** specialty stores and **0855** Chapter 1
  back in its playtest bands · **0323** extra strikes need
  a gap or a share of the enemy's speed, ceilings HP 200 / stats 100
  (0013) · **0608** the level pace, fast early and slow late (0013).
  The 2026-11-01 PR audit adds **0330**, first-hit numeric debuffs in
  the remaining combat and preview, then **0521**, AI art reach and
  Cascade scoring, before final bot certification; **0328** reuses the
  corrected first-hit handling.
- **C. Bots**, engine first (0130): each step is an engine PR in
  `ibasho-corp/shuyi-engine`, then the game PR that moves the pin and adds
  the game's parts. engine#2125 the rollout bot (`Determinize`, flat
  Monte Carlo) · engine#2126 the playtest runner with pass bands (both
  done) → engine#2128 the turn planner (whole-turn plans; one command at
  a time the personas stalled on Chapter 1) → **0506** Casual / Normal /
  Hardcore (the personas' order and scoring, the battle's `Determinize`,
  measures and targets; done 2026-10-22, all three in their bands on
  Chapter 1) → **0516** the personas score an escape and a downed boss
  right (before Chapter 6's escape map, 0852) · **0515** playtest CI on
  `main` plays every balance change · **0530** it plays one battle per
  job (it ran out of time once Act 1 had 14 battles)
  · engine#2127 the autobalance search (after engine#2126) → **0509**
  autobalance (the battle's knobs) → **0510** skirmishes to order.
  engine#2541 (`shuyi autobalance`, pinned by **1188**): 0509
  implements its plan hooks instead of a command of its own, and 0509's
  PR moves **1183** to done.
- **D. Playdate, Chapter 1's base:** **1178** arrows at the map's
  edges · **1075** weapon and spell lines that fit (asks Nick first) ·
  **1039** → **1041** →
  **1044** · **1042** → **1043** · **1046** · **1058** · **1060** →
  **1062** · **1051** the AI plans once per phase · **1057** → **1059**
  · **1056** (done) · **1076** the exit area and a downed enemy get
  looks of their own · **1077** one-bit skins wrap their own notes and
  scroll by the engine's rule (after 1039).
- **E. Playdate, Act 1:** **1086** the start-up load stalls past 10
  seconds and the game crashes on launch (done) · **1068** one chapter's assets at a time
  (ready; measure first) · **1196** saves survive a power cut (ready) · **1066** world map, towns and shop (after
  1007, 1008, 0409, 1038) · **1067** camp, supports, promotion and the
  Preparations shop (after 1003, 0606, 0443, 1046) · **1069** one-bit
  faces and pictures of the new cast (after 0070, 1042, 1041).
- **F. Optional engine work** (in the engine's repository; nothing
  waits for it): engine#2305 (done; **1177** picks it up), engine#3045,
  engine#3043, engine#3052, engine#3008 → engine#3009. The bots'
  engine tickets aren't here: Lane C waits for them. engine#3009
  (slicing a bot's thinking over frames) isn't the bots': they run on
  a PC. Its first user is the enemy AI on the Playdate (**1051**,
  which doesn't wait for it). The MCP server's fixes, engine#2545
  (done), engine#2546 and engine#2542, and the skill pack, engine#1134,
  → **1189** moves the pin past them. **1190** (done) replaced pin
  tickets with a watcher on the engine's `main`
  ([ADR-0096](adr/0096-a-watcher-on-the-engines-main-moves-the-pin-when-its-public-api-changes.md)):
  1177, 1188 and 1189 were the last. The engine starts it on each merge
  (engine#2031, a token Nick sets up once; until then it runs hourly),
  and an `engine-pin` issue follows a release, a break of the public API or
  an unblocked ticket (ADR-0148, **1766**). The `engine-pin`
  skill works it: each move reviews what the engine PRs give the game
  and writes `docs/engine/pins.md`, which CI checks. No more pin
  tickets. **1192** (done) took the skill pack into `.claude/skills/`
  at the pin (ADR-0097) → engine#2559 (`check-skills` asks a worked
  example only of the pack's skills) → **1194** makes `check-skills` a
  gate.
- **G. Chapter 1's round 4 fixes:** **0736** first, because its craft
  research governs every Act 1 script → **0737** the Chapter 1 script
  → **0742** · **1177** the engine pin (moved by 0740) · **0449** (done) · **0845** →
  **0846** · the rest of round 3's tickets: **0254** (0250 decided), **0318**,
  **0446**, **0461**, **0462**, **0463**, **0465**, **0466**, **0468**,
  **0738**, **0739**, **0741**, **0842**, **0843**, **0844**, **0847**.
  Cheap Chapter 1 gaps, any time: **0450**, **0453**, **0454**,
  **0470**, **0472** (a downed unit's panel; the objective line fits),
  **0735**.
- **H. A friend's playtest of the Act 1 build** (passed on by Nick,
  2026-11-07): **0478** Loadouts show each item's numbers → **0479** who
  holds an item on the swap rows (asks Nick) · **0480** a forecast that is
  easier to read (asks Nick) → **0463** · **0481** the objective shown
  when a battle starts, AND / OR highlighted (asks Nick; Chapter 2's rule) ·
  **0482** an area skill's reach shown while chosen → **0492** the Skill list leaves it in view (asks Nick) · **0483** Vix
  explains wading · **0078** → **0484** stats easy to see in battle ·
  **0609** a spell learned in battle comes with its uses · **0762**
  voiced lines without long pauses (→ **0757**) · **0763** the dialogue
  box at the bottom · ~~**0864** the sergeant a little stronger~~ done → ~~**0531** the bots' armies don't hang on one recorded win~~ done (8 lines of the bots' own wins; **0535** one table-driven replay test and `record-wins` after it, off the path) → **0876** Chapters 3–5 back in their bands (also after 0527 and 0528, Lane I) ·
  **0865** the music dips under a voiced line (after engine#2511 →
  engine#2342 → engine#2343).
- **I. Nick's playtest of the Act 1 build** (2026-11-08). Decisions
  first, each building in its own ticket: **0079** who wields the
  Houndmaster's Axe → **0332** · ~~**0080** how the army gets through
  armour~~ ✅ decided 2026-11-22 (bows and spears pierce: a hit does at
  least 2 and 3; the bots report player-side changes, **0533**, after
  0527) → **0333** (after **0534** the bots' army repairs its worn
  weapons, found by 0080) · **0081** a bigger EXP cut for a level gap →
  **0610** · **0082** Chapter 2's houses within reach → **0867** ·
  ~~**0083** getting off and back on a horse~~ ✅ decided 2026-11-17 →
  **0335** one list of what a unit can do → **0334** → **1455** the menu line and key (its look, not blocking: **0089**, ~~**0499**~~ done) · **0084**
  Chapter 3's throne and its guards → **0868**. Without a decision:
  **0527** the bots report units that can't hurt the enemy or fall
  behind (first, so the balance tickets show per-unit numbers before
  and after) · **0528** enemies close in instead of waiting · **0870**
  the defector a little weaker (asks Nick) · **0485** the end-of-lessons box
  only in Chapter 1 · **0486** shop lines show every number · **0487**
  previous and next unit in Loadouts · **0488** the seize point stays
  visible under a unit · **0489** Vix explains weapon effectiveness ·
  **0490** the Arts lesson shows an art is an attack · **0491**
  Chapter 4's doorways look like doors · **0869** a save after the last
  chapter's win (→ **1065**) · **1088** the world map's cursor follows
  the roads · **1089** a town's world-map picture cut right ·
  **0453** (Lane G) gives Cinder Oath its "no counter" note. The
  balance tickets (0332, 0333, 0610, 0870, 0528, 0867, 0868) and 0876
  re-record the bots' winning playthroughs; since **0531** they may run
  side by side (whichever lands second re-records with the first in;
  rule dropped by the feedback-latency retro, 2026-11-24): **0528** and
  **0610** now (no decision waits), **0876** and **0538** (Act 1's two
  side quests back in their bands, found by 0528), and 0333 · 0870 · 0867 ·
  0868 as Nick's decisions arrive, 0332 after 0079. **0532** (band reports show
  a 95% interval) may go any time.
- **J. A human writer** (Nick, 2026-11-08: the dialogue reads robotic
  after three or four rewrites; AI writing of dialogue is paused until
  a writer is hired). ~~**0153** research: keep the story private~~
  ✅ 2026-11-10 (`docs/research/0153-keeping-the-story-private.md`;
  Nick picked moving the story and the game's content into the private
  assets repository, as a private repository's CI costs far over $30 a
  month) → **0156** the private content layer → **0157** the scripts'
  tests ready for it → **0162** the data's (content and core) → **0163** the UI's unit tests · **0164** the UI's integration tests and pictures · **0165** the bots' and tools' · **0166** the comments outside the tests · **0158** the public web build and releases without it,
  Nick's full build on a restricted page · **0159** the story documents
  move → **0160** the game's content and scripts move (after 0162–0166, 0158)
  → **0167** the public READMEs and docs name no story people
  → **0152** a private mirror of the scripts a writer can propose
  changes to (copied from the assets repository) · engine#2586 the dialogue preview screen → **0764** a
  script preview program for writers · **0765** the writer's guide for
  an outside writer · engine#3082 demo editions and **0872** save
  export (the demo ends on "Export save?") → **0914** the Chapter
  1 web demo → **0915** the demo on a password-protected page → **0766**
  find a writer (the ad, the trial scene, the pick), after **0773**
  (writer tools wait for the pick; the story import runs once end to
  end before the writer joins the mirror). While 0766 is open no dialogue is written by an agent:
  **1073**, **1083** and **1084** wait for it. Short instructional tips
  (0483, 0489, 0490, 1081) go ahead in plain words; the writer may
  redo Vix's wording later.
- **K. The Chapter 1 demo, before it goes to the writers** (Nick,
  2026-11-12, after 0915): **0494** Vix speaks every tip and lesson (three
  tips have no clip; her lines aren't preloaded on the web) · **0495** her
  boxes don't take the keys meant for other screens (asks Nick) ·
  from Nick's itch.io play (2026-11-17): **1295** the unit info screen
  shows the unit's portrait · **1292** a tip that misses its moment waits
  for the next one, not for a key press · **1293** a scene's first voice
  lines are loaded before it starts · **1296** so are those of the scenes
  the battle plays and a world-map battle's intro (from 1293) · from
  0766's test audit of the demo (2026-11-19): **1303** unnamed enemies
  show the soldier face in unit info. All before **0766** sends the demo
  out.
- **L. A new player's Chapter 1 session** (Nick, 2026-11-22; all before
  1064 by Nick's pick): **1311** the low-HP tip · **1312** the tip steps
  aside for unit info · **1319** range colours · **1320** the window
  filled · **0095** → **1313** the lead on the map · **0098** → **0880**
  a mode easier than Casual → **0536** its newcomer bot · **1314**
  graphics tiers and fallbacks → **1317** the lesser-targets checklist;
  **0096** → **1315** moving tiles · **1316** drifting petals (both also
  after 1314) · **1318** the tileset overhaul → **1359**, **1360** · **1322**, **1323** →
  **1332**, **1333**, **1334** → **1547**; **1362–1369** → **1370–1377**
  (**1521** → **1550** cloud shadows, before 1370)
  particles and touches chapter by chapter; **1322** → **1324–1331** →
  **1335–1342** (after 1332) sound beds chapter by chapter → **1344** passing calls
  asked again · **0469** → **1321**
  pictures in Vix's tips · **1459** guide pictures framed · **1518**
  Vix's box a slim strip → **1517** V puts it away → **1545** she says so and the hint names her · **1460**
  window frames on screen and apart. After their decisions say which battles:
  **0099** → **0336** deep water. On the Act 1 critical path (0097,
  Chapters 3–5): **0337** barricades · **0338** doors and ledges →
  **1474** placed in Act 1's battles.
- **M. Element states in Act 1** (Nick, 2026-12-01, 0085: "can start at
  ch1 but slowly ramp up interactions"): ~~**1442**~~ ✅ decided
  2026-12-11 (named characters carry one, the lead picks; Wind in
  Chapter 2, Ice in 3, Lightning in 4) · **1091** the tile
  states → **1439** marks on units · **1441** innate elements and the
  new spells · **1477** a thrown flask per element (after 1439) ·
  **1478** Vix teaches the elements (after 1440, 1441, 1477) ·
  **1443** powder kegs → **1440** on
  screen (after 1439; decided 2026-12-17) → **1535** the states'
  pictures · **1536** marks and reaction bursts (→ **1546** a reaction
  on the map with combat animations off → **1548** one that fells its
  unit) → **1537** own elements
  on the map, a setting and key (after 1441) → **1538** the controller's
  trigger layer · **1444** Act 1's battles bring them in, a
  chapter at a time (before 1064). Chapters 6–8's battles (0852–0854)
  take them in either order.
- **N. What the full audit found** (2026-12-22,
  [report](research/2026-12-22-full-audit.md)). Rules: **1625** units
  felled by a hit's own reaction · **1626** the forecast counts
  reactions · **1628** roots and charged tiles hold · **1629** each
  campaign its own seed. Screens: **1650** Cancel keeps the new game ·
  **1683** what a battle won is shown · **1684** the map goes to what
  happened · **1685** the first hour's screens and words · **1723** the
  panel names elements and marks. Before the elements are balanced in
  **1444**: **1627**, **1630**, **1638**, **1653**, **1654**, **1681**,
  **1682**, **1692** (Nick), **1749**. **1693** Chapter 1 back in its
  bands · **1743** the debug build records every battle, before the
  playtest is played · **1726** (Nick) the tileset of the later chapters,
  before their moving tiles are picked.

**Phase 3: content.** **0743** the new cast's character sheets (after
0736) → the scripts, one chapter at a time because the ledger makes
them sequential: **0744** (Chapter 2, after 0737) → **0745** → **0746**
→ **0747** → **0748** → **0749** → **0750** (Chapter 8, also after
0069). **0753** repairs the finale's knowledge on Classic death paths
before **0854** wires it; it preserves the decided finale beat.
Each chapter's battle after its script, 0509, 0323, 0608, 0070 and
0071: **0848** Chapter 2 (also 0313, 0409, 0443, 0069, 0329) → **0858**
Chapter 2's art (after Nick buys the Hound lieutenant's picture and builds the face)
and **0520** the bots play a chapter with the army the chapters before
it leave → **0523** Hardcore stops stalling in front of a guarded
chokepoint (then **0524** Chapters 1 and 2 back inside their bands)
→ **0849** Chapter 3 (also 0037, 0069), **0850**–**0854**
Chapters 4–8 (also 1007, 1008, 0319, 1070); **0871** records Chapter 5's
win again after 0846 made the lead stronger. The world map's content: **1070** nodes,
towns and the random pool (after 1007, 1008, 0044, 0323, 0608) → **1071** the
fixed skirmishes of Chapters 4 and 5 (after 0746, 0747; then **0529**
Chapters 4 and 5 back in their bands) → **1090** those of
Chapters 6 and 7 (after 0748, 0749) and **1072**, **1083** and **1084** the five
side quests (after 0018, 0329, 0069 and their chapters' scripts). The
arts for ranks C–S and the special weapons (0018 decided them): **0325**
the arts that change numbers → **0326** stances that react, **0327**
strikes at several units, **0328** Disarm, Marked Shot and Unbroken
Stride, **0329** special weapons (0848, 1072, 1083, 1084); **0075** decides the
Moonblade's questline (with Act 2's outline); **1073**
supports and camp events (after 1003, 0743, 0750).

**Phase 4: proof.** **0512** the bots play all of Act 1 (softlocks,
balance bands, save and load at every node, a Playdate memory and
timing run; after Phases 2 and 3) → **1064** Nick plays Act 1 on the
web and on his Playdate. Its checklist's starting rules come from
**1256** → **0183** (sorted by area and by whether play shows them).

**Off the path** (nothing in Act 1 waits for them): engine 3010, 3028,
3029, 3090, 2388, 3096 and game **1170** (the Playdate front end on the engine's
backend: cleanup, the game's own front end already runs on the
device), with its bounded adoption/cleanup tickets **1203–1206**, and
**1180** → **1207** for bot semantics then playtest tooling adoption;
the boundary audit's tickets (2026-11-03) **1211**–**1229** (each
after its engine ticket) and **1230**–**1240** (the game's own
cleanup);
**1253** the Playdate build on a pattern map instead of inks (after
engine#2388; engine 2389 removes the inks after it);
**0141** native/browser capture checks, **0142** cross-target game replay
goldens, and **1202** world-map scene data for the existing CLI/MCP hook;
languages and voices (0042, 0043, 0045, 0236, 0237, 0239,
0718–0726, 0825, 0826, 0907, 1048, 1049); mods (0054, 1011–1024);
replayability decisions **0046**–**0052** and **0060** (after 1064) and
**0053**; release work (0901, 0903, 0906, 0908, 0938, 1052–1054); **0857**
(the battle's mode and its own data set in one place); from the
2026-11-17 retro, **0532** band intervals and **1287**–**1291** (engine
adoptions, the content build's list parser, test drivers, snapshots,
the guide); and the rest of
the `01xx` and `11xx` tooling tickets (among them **0131**, ticket
numbers checked against open PRs, and 1183–1187).

## Nick's queue (answer these first; any order within a row)

Design answers unblock most of the rules work. Suggested order:

1. **0001** stats & combat · **0002** turn structure · **0003** weapons & items · **0004** magic · **0006** death & difficulty · **0007** setting, tone & story beats
2. **0005** level ups & classes (after 0001) · **0008** world structure · **0009** Chapter 1 scope (after 0007) · **0014** Combat Arts (after 0003) · **0016** the lord's unique class line (after 0005, 0009)
3. **0011** look & feel sign-off (after the font ticket 0203 shows real pixels)
4. Before the Chapter 1 playtest: **0021** bought portraits and battle sprites (done: Tiny Tales) · **0035** the red captain's combat picture (done: Shironejiya's bearded axe bandit) · **0040** more packs for fighters with no fitting art (done) · **0413** how the combat scene looks · **0022** victory sting (done: Fupi's Win Jingle, a random version each win) · **0023** defeat sting (done: no sting; The Fallen plays from the banner through Game Over) · **0024** Game Over music (done: The Fallen loops, with a pause between rounds) · **0810** how battle rewards are shown
5. Anytime, low priority: **0039** sprite units: walking, the effect mark, the glyph look as an option, face or bust · **0012** title (then **0811** title art) · **0041** the sound when a press skips the title cinematic · **0025**–**0028** world map / capital / camp / shop music · **0812** chapter card · **0813** transitions
   · **0059** Shuyi Engine: is the tactics kit open, and who may contribute (`docs/engine/feasibility.md`)
   · **0042** Japanese: font, naming the lead, names, title · **0043** AI voices: the tool, what is voiced, each voice by ear · ~~**0045** Chinese~~ ✅ decided 2026-11-24 (the characters for "Shuyi", the Chinese title, the fonts, who checks it, and for every language how one is picked and labelled)
6. Now, for Act 1 (*Act 1 critical path*, Phase 1, re-gated 2026-10-21): **0013** number scale (done) → **0323** strike rule & ceilings, **0608** level pace · ~~**0018** higher-rank Combat Arts & special weapons~~ ✅ decided 2026-10-26 (built by 0325–0329) · **0037** more building tiles (village, gate, throne), capturing, healing tiles (done) · **0044** the Preparations shop's basic items and tiers · **0069** Act 1's battle rules · **0070** the new cast's faces → **0076** the shieldbearer's and the Hound lieutenant's · **0071** Chapters 2–8's music · **0073** four armour weights (done) → **0074** the Steel armour
   · From a friend's playtest (2026-11-07): **0078** stats easy to see in battle; asked inside their tickets: **0479**, **0480**, **0481**, **0864**
   · From Nick's playtest (2026-11-08, Lane I): **0079** who wields the Houndmaster's Axe · ~~**0080** how the army gets through armour~~ ✅ decided 2026-11-22 (bows and spears pierce) · **0081** a bigger EXP cut for a level gap · **0082** Chapter 2's houses within reach · ~~**0083** getting off and back on a horse~~ ✅ decided 2026-11-17 (how a rider on foot looks: **0089**) · **0084** Chapter 3's throne and its guards; asked inside its ticket: **0870** (**0184** puts these first, in the order the balance tickets need them). Lane J's setup: ~~**0153**~~ ✅ (picked B+: the story and the content to the private assets repository), **0156** a Dependabot secret, **0158** the restricted itch.io page, **0152** the scripts repository, **0766** the ad and the pick
   · From a new player's Chapter 1 session (2026-11-22): **0095** the lead on the map · **0096** tilesets, moving tiles, drifting effects · **1322** ambient sound · **1323** hit particles and map touches → **1324–1331** each chapter's ambience · **0098** a mode easier than Casual · **0099** deep water and swimmers · **0097** barricades and one-way doors
   · After the Act 1 playtest (1064): **0060** does the army ever walk around freely (towns, camp, dungeons)? (decides whether the engine's free movement is game work)
7. After the Act 1 playtest (1064), replayability (`design/replayability.md`): **0046** stars, Replay and "Move on?" · **0047** Visions and heat for random skirmishes · **0049** Ironman · **0050** the run mode (after 0047) · **0051** the randomizer · then **0048** what stars and Visions pay (after 0046, 0047) · **0052** replays, the veteran's ghost, sharing (after 0046) · **0054** the mod policy: what mods may change, modded saves, Workshop, the licence
8. ~~**0061** the Playdate version of Chapter 1~~ ✅ decided 2026-10-15 (`design/playdate.md`) · **0062** how the Playdate's one-bit pictures look (portraits, combat picture, launcher card) · **0066** the guide's tip and lesson box on the Playdate's screen · **0067** the bought tiles and unit sprites on the Playdate's map, in one-bit (instead of 0061's glyphs?)
9. After the single-player launch: **0053** multiplayer (modes, armies, fairness, servers)
10. After the writer audition (0766), the storefront hook (Nick, 2026-11-16: legendary beasts hidden at the bottom of dungeon delves, fought as a raid, with timed parries and a stolen turn): ~~**0085** element states on tiles~~ ✅ decided 2026-12-01 (six elements, marks on units, from Chapter 1 a little at a time; who carries which: **1442**) · **0086** timed presses and Steal the Turn · **0087** legendary beasts, their hunts, their parts and forging (the story answer goes private) · **0088** dungeon delves; then **0772** the beasts in the story documents (after 0087, with the writer)

No sign-offs after merge any more (Nick, 2026-10-21): he checks design
(the `00xx` tickets and questions asked before building) and plays the
Act 1 playtest (1064); `tickets/README.md`, *No checks after merge on
gameplay tickets*. Setup steps (accounts/secrets): 0103, 0104, 0106,
0108, 0116, 0901, later 0903.

## Chapter 1 critical path

**History.** Since 2026-10-21 the critical path is *Act 1 critical
path* above. What's below is the history of what led up to Chapter 1
playtest rounds 1 to 3; round 4 was folded into the Act 1 playtest
(1064).

What's still open between now and Nick's playtest (0804), by dependency depth
(tickets on the same row can run in parallel sessions/worktrees). Updated
2026-10-01 from the tickets' `blocked_by` lists, after a dependency check:
done tickets were dropped, 0711 now waits for 0110 (it needs the bought
files), and 0803 now waits for 0710 and 0807 (it sets Chapter 1's music).
0231 (pictures as sprite items, ADR-0038) was added to row 1: 0711 draws
the bought faces with it.
Nick also put the combat scene (0413), the red captain's picture (0035) and 0316
(non-attack skills cost uses per battle) in front of the playtest, and
0822 (Game Over offers Rewind while charges are left; "yes", PR #140).
2026-10-02: 0714 (dialogue speakers who aren't units) was added to row 1
and the script (0707) moved to row 2 behind it; without it the script
couldn't pass its check until 0803, which waits for the script.
Later that day the script (0707) was done and left the table. It found
that a companion who dies in Classic still talks in the victory scene, so
**0715** (script lines that depend on who is still in the army) joined row
1 and **0716** (the Chapter 1 scenes rewritten with it) row 2, both in
front of the playtest unless Nick says they can wait.
Also 2026-10-02 (ticket 0038): Nick bought the art and wants the battle
map drawn with it before he plays, so the map skin (0432, then 0433), the
bought unit sprites (0436, which also needs 0110) and the bought terrain
(0437) joined the table. Ticket 0039 added 0440 (walking sprites) the
same day: Nick said the playtest waits for it.

```
 1  0022 0023 0024 0413 0706 0822
 2  0803 0809
 3  0804  ◄── Nick plays Chapter 1
```

The table was brought up to date on 2026-10-04 (ticket 0121): every other
ticket named above is done.

**0035** (the red captain's picture) left row 1 on 2026-10-04: Nick chose it in 0040
(Shironejiya's bearded axe bandit), so 0413 and 0706 no longer wait on it.
The private assets repo is
done (0110 and 0116, 2026-10-02, ADR-0040): Nick uploaded it and added its
build key, so 0711 and 0436 no longer wait on it.

**0435** (found by 0411) adds the `PLAYER PHASE` banner missing at the
start of a battle, which `turn-structure.md` asks for.

The `01xx` gates (0103–0106) aren't needed by the game itself but should land
early so every later PR is checked by them.

## After Chapter 1 (`10xx`+, tickets created when relevant)

- World map (0008 chose FE Sacred Stones-style, after the linear opening
  chapters): 1007 nodes/travel/towns/save/camp, 1008 fixed and random skirmishes.
- Supports (FE GBA-style, earned in battle) and camp events: 1002, 1003.
  Parked far-future ideas: hub activities (1004), pair abilities (1005).
- **The storefront hook** (Nick, 2026-11-16, after five rounds of hook
  research): legendary beasts hidden at the bottom of dungeon delves,
  hunted against a rival column and fought as a raid. It stands on three
  battle systems that make the enemy's turn the exciting part. Design
  first (Nick's queue, row 10: 0085–0088, then 0772 with the writer).
  Since #939 (11-30), 1277, 1278, 1095 and 1281 are built alongside Act 1
  and the rest after its playtest (1064), tickets on one row side by side:
  1. **1091** element states on tiles (then **1439** marks on units ·
     **1441** innate elements and the new spells · **1477** a thrown
     flask per element, after 1439 · **1443** powder kegs; then **1440** the states and marks on screen, after
     1439; all of them → **1444** in Act 1, Lane M) · **1092** timed presses in the
     rules · **1095** the beast army and its Beast Phase · **1099**
     materials and forging gated by chapter · **1277** dungeon delves
  2. **1093** the timing ring and bar in the combat frame (also after
     1078, the Playdate's fight at 30 frames a second) · **1096**
     beasts on several tiles with parts · **1275** the forge at the
     blacksmith · **1278** dark floors and hints of unseen enemies (→ **1445** light from the elements, also after 1091) · **1281** delves on
     screen (the world-map mark, the party picker, the floors' flow)
  3. **1094** Steal the Turn · **1097** aiming at a part · **1279** beast
     hunts on the world map
  4. **1098** a broken part as terrain or material → **1276** the grinder
     bot and the shop-only balance check
  5. **1280** the first legendary beast, the frost wyrm's lair
- **Playdate port of Chapter 1** (Nick, 2026-10-15: "rush" it; unparked
  ahead of the engine carve. Since 2026-10-16 the carve comes first and the
  port second: the note at the top): 1026 technical test (do the rules build for
  the device, how long an enemy turn takes) and 0061 Nick's decisions
  (decided 2026-10-15, `design/playdate.md`) ran side by side; 1025 wrote
  the build tickets (2026-10-15). The rules run on Nick's Playdate
  (ADR-0070: stable Rust and the SDK's C build; a 14-enemy turn thinks for
  1.2 s, start-up loads in 3.7 s). Not on the Chapter 1 critical
  path; nothing on the desktop or web game changes for it. The build
  tickets in order (tickets on one row can run side by side):
  1. **1027** `core` without `std` (+ the `no-std` CI job) · **1030** the
     console size passed in (`ConsoleSpec`, ahead of carve ticket 1108) ·
     **0062** Nick decides the one-bit pictures (portraits, combat
     picture, launcher card)
  2. **1028** `content` without `std` → **1029** `ui` without `std`
  3. **1031** `crates/playdate`, the game on its own stack,
     `cargo xtask playdate` and its CI job · **1032** the one-bit frame
     (1-bit font, Playdate palette, renderer)
  4. **1033** the front end runs the game (loop, D-pad/A/B, saves)
  5. **1034** button chords → **1035** the crank rewinds, the system menu,
     map menu entries · **1036** load only what the Playdate uses, loading
     card · **1037** the one-bit map skin · **1055** the one-bit render
     fast enough on the device (1033 measured ~360 ms a frame; now ~17 ms)
  6. **1040** one-bit images → **1061** the bought art in the Playdate's
     bundle · **1047** sound and music · **1038** the
     battle screen (after 0242) → **1039** forecast, unit info, level-up,
     rewind (after 0248)
  7. **1041** the combat picture · **1042** one-bit portraits (both after
     1061) · **1045**
     New Game and Options screens (after 0247) · **1046** preparations,
     results, saves, game over
  8. **1043** the dialogue screen (after 0249) · **1044**
     the title screen and cinematic · **0066** Nick decides the guide's
     tip and lesson box on the Playdate → **1058** builds it (Nick saw
     the PC's box run off the screen, 2026-10-16) · **1060** lessons
     whose action has no Playdate button can be finished (after 1035) →
     **1062** the guide's words without colours or keys (Nick decides
     the keys lesson on the Playdate)
  9. ~~**1050** Nick plays Chapter 1 on his Playdate~~ (folded into
     **1064**, the Act 1 playtest, on 2026-10-21) · **1051** the AI plans
     once per phase (done before 1064: Act 1's battles are bigger) · **1057** the
     battle's own frame time on the device (1055 measured 18 ms a frame
     at least; either order with 1050) → **1059** the battle map at 50
     frames a second (the screen's most; after 1038) · **0067** Nick
     decides whether the map uses the bought tiles and sprites (its build
     tickets follow, after 1037 and 1040)
  10. **1052** package and sell on itch.io (after 0901 and 1064) →
      **1053** the Catalog application
  11. When their inputs exist: **1048** voices (after 0722) · **1049** one
      build per language (after 0719, 0726)
- Controller support on every build (web, Windows, Linux, macOS; needed for
  Steam Deck): 0032 decide buttons → 0219 input → 0220 button names in help
  bars → 0816 rebinding (after 0815). Not on the Chapter 1 critical path;
  0219 can land any time after 0032. Steam-specific gaps: 0903.
- Class tiers 4 and up; tier-3 class skills (1001).
- Claude-drawn 16×16 class icons (1006): parked. Nick chose the bought map
  sprites for units (0038), so this waits until he asks for icons.
- Audio still open after 0020: a banter conversation track, the crit sound of
  a spell with no element, fliers' movement (`docs/design/audio.md`).
  World-map / capital / camp / shop music: 0025–0028.
- Colour-blind palette variant; text size options.
- Difficulty modes; more chapters (story pipeline repeats per chapter).
- Fuzzing the content parsers (`cargo-fuzz`).
- Automated playtesting bots (Nick, 2026-09-30): 0033 decide the player
  types and targets → 0504 legal moves and luck reseeding in `core` → 0505
  `cargo xtask playtest` runner (after 0801) → 0506 Casual/Normal/Hardcore
  bots (after 0803, engine#2125, engine#2126 and engine#2128) → 0507 trained
  AlphaZero-style bot (research) and 0508 recording Nick's play to
  calibrate the bots (after 0802) → 0509 autobalancing battles with the
  bots (after engine#2127) → 0510 generating skirmishes to order (after
  1007, 1008). Targets: `docs/design/playtest-bots.md`; how to run them
  and read the report: [`docs/playtesting.md`](playtesting.md). 0506,
  0509 and 0510 are on the Act 1 critical path (Lane C), engine first
  since 0130.
- Replayability (Nick, 2026-10-04/05, `docs/design/replayability.md`):
  fixed stars on story battles and fixed skirmishes, with Replay and a
  "Move on?" question after a win (0046); Visions, an opt-in pick of three
  on random skirmishes (0047); their rewards (0048); an Ironman mode (0049);
  a roguelike run mode on the title menu (0050); a randomizer (0051);
  replays, the veteran's ghost and sharing a battle (0052). Multiplayer
  after the single-player launch (0053). Modding and dev tools (a mod
  folder, a map editor, a small scripting language, the bots as a balance
  tester): Nick said yes. 0054 the mod policy (Nick) → 1011 ADR on how
  mods work (its engine parts: engine#2207, engine#2101, engine#1129) →
  1012 mod layers in the asset bundle (after engine#2207) → 1013 data
  entries merged by id and 1014 the mods folder (also after engine#2207)
  → 1015 Mods screen and modded saves, 1016 `vos-modkit check`/`new` →
  1017 scripted skill effects on the engine's script runtime (after
  engine#2101) → 1018
  scripted events and objectives; 1019 → 1020 → 1085 the map editor; 1021
  `vos-modkit playtest` (after 0506); 1022 mod campaigns; 1023 guide and
  example mod; 1024 Steam Workshop (after 0903).
