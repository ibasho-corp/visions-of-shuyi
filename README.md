<div align="center">

# Visions of Shuyi

**A tactical RPG you can play entirely from the keyboard.**
*Fire Emblem's battles, Game Boy Advance-style pixel art, a text editor's hands.*

[Roadmap](docs/ROADMAP.md)
&nbsp;·&nbsp; [Backlog](tickets/README.md)
&nbsp;·&nbsp; [Design decisions](docs/design/README.md)
&nbsp;·&nbsp; [Shuyi Engine](https://github.com/ibasho-corp/shuyi-engine)

[![Quality Gate Status](https://sonarcloud.io/api/project_badges/measure?project=ibasho-corp_visions-of-shuyi&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=ibasho-corp_visions-of-shuyi)
[![Coverage](https://sonarcloud.io/api/project_badges/measure?project=ibasho-corp_visions-of-shuyi&metric=coverage)](https://sonarcloud.io/summary/new_code?id=ibasho-corp_visions-of-shuyi)

</div>

## What it is

A turn-based tactics game in the spirit of Fire Emblem. You play it entirely
from the keyboard or a controller: a cursor on the map, the arrow keys and
the home row by default or a mirrored left-handed layout, one hand steering
and one hand acting. Every key and button can be rebound.

- **Setting and tone:** a medieval fantasy war between European-style
  kingdoms, in a world with other continents that feel different. Dark, with
  warmth and humor in between (think *Path of Radiance* and *Triangle
  Strategy*). It ends in a hard-fought victory, not a tragedy.
- **Your lead:** a disgraced, exiled young noble, with a gender and a name
  you choose and a class line of their own.
- **Battles:** weapon durability and Combat Arts, spells that set forests on
  fire or freeze rivers, class skills, four weights of armor, and a limited
  number of turn rewinds per map. Maps to rout, seize, escape or defend a
  village. Classic mode (fallen units are gone) or Casual.
- **Between battles:** a world map in the style of *The Sacred Stones*, with
  towns and their shops, a camp, side quests and skirmishes; level ups and
  promotions; supports earned by fighting side by side; and dialogue scenes
  with two portraits over the place where the talk happens.
- **The look:** hand-made 2D pixel art in the spirit of the Game Boy
  Advance's tactics games: portraits, map tiles, unit sprites that walk,
  a close-up combat scene. The colored glyphs of Dwarf Fortress or Rogue,
  where the game began, stay as an option in Options.

## What you can play today

**Pre-alpha.** There is no public build: the game's story and content are
kept private (ticket 0158), and the game is played on password-protected
pages only (ticket 0920). Today **New Game** plays the first five chapters of
Act 1:

- **Chapters 1 to 3** run one after another: a title card, scenes, a
  battle, more scenes. New Game asks how familiar you are with games like
  this, and in Chapter 1 a guide, Vix, teaches by doing: tips as new
  things come up, lessons to tick off, and Guides to read again from the
  battle menu. Chapter 1's lines are voiced, and so is Vix.
- **From Chapter 4** the army travels a world map: towns with an armory, a
  vendor, an alchemist, a tailor and a blacksmith; a camp; random
  skirmishes; Chapters 4 and 5's four fixed skirmishes, one of them a
  recruitment; and the first two side quests, which open only while a
  certain companion lives.
- After **Chapter 5** the game says "To be continued".

In a battle you can:

- move units with the cursor, see move and attack ranges, the enemy danger
  zone and which enemies can reach the tile you are moving to, and read
  terrain and unit info;
- attack with a full forecast (hit, crit, damage, doubling, counters) and
  watch the exchange in the close-up combat scene;
- cast spells, including ones that burn forest or freeze water, and point
  at a wounded ally to heal them;
- use Combat Arts (stances that react, strikes that hit several units,
  disarms) and class skills, potions and gear, special weapons, and swap
  weapons;
- shop before a battle on the Preparations screen;
- rewind a turn when a move goes wrong, and on Game Over too while you have
  rewinds left;
- fight enemies and bosses that use arts, stances and skills, and raiders
  who burn the houses you are trying to save;
- earn EXP and level up;
- trigger dialogue on the battlefield: boss lines, last words, and *Talk*;
- zoom the map in and out, and read back earlier lines in the dialogue log.

Around the battles: player profiles, each with its own options, keys and
saves; saving and loading (with a suspend save in the middle of a battle);
an options menu with color themes, the tutorial's level and voices on or
off; rebinding for keys and controller buttons; a credits screen; music
and sound throughout. Leave the title screen alone for 15 seconds and it
plays an intro cinematic, in time with the title music.

**Not in yet:**

- Chapters 6 to 8's battles and the end of Act 1 (their scripts are
  drafted).
- Three more side quests, Chapters 6 and 7's fixed skirmishes, and support
  conversations and camp events.
- Promoting and changing class from the between-battle menu.
- Faces and close-up pictures for some of the cast who join from Chapter 2
  on (stand-ins for now).
- Voices after Chapter 1, and ambient sound on the battle maps.
- Transitions between screens.

### Progress

*As of 2026-11-26. Work is tracked as tickets in [`tickets/`](tickets/README.md);
the numbers below count finished tickets out of all tickets written so far.*

| Act 1 | Done |
| ----- | ---: |
| Chapter scripts drafted | 8 / 8 |
| Chapter battles built | 5 / 8 |
| Side quests | 2 / 5 |
| Fixed skirmishes | 4 / 8 |
| Chapters voiced | 1 / 8 |

| Area | Progress | Done |
| ---- | -------- | ---: |
| Game-design decisions | `██████████░░░░░░░░░░` | 60 / 119 |
| Project foundation | `█████████████░░░░░░░` | 65 / 98 |
| Drawing, input and audio | `██████████████████░░` | 62 / 69 |
| Battle rules | `████████████████░░░░` | 30 / 37 |
| Battle screens | `█████████████████░░░` | 106 / 127 |
| Enemy AI and playtest bots | `██████████████░░░░░░` | 18 / 26 |
| Level ups and classes | `██████████████░░░░░░` | 7 / 10 |
| Story and dialogue | `████████████████░░░░` | 73 / 91 |
| Chapters and game flow | `█████████████░░░░░░░` | 58 / 88 |
| Release | `██████████████░░░░░░` | 31 / 45 |
| World map and later plans | `████░░░░░░░░░░░░░░░░` | 11 / 59 |
| Playdate version | `███████████░░░░░░░░░` | 37 / 67 |
| Shuyi Engine and tooling | `████████████░░░░░░░░` | 86 / 145 |
| **Total** | `█████████████░░░░░░░` | **644 / 981** |

Many open tickets are for after Act 1 (other languages, modding, replay
modes), which is why the bars look emptier than Act 1 really is. Shuyi
Engine's own tickets are counted in
[its repository](https://github.com/ibasho-corp/shuyi-engine).

## Roadmap

```mermaid
flowchart TD
    C1["✅ Chapter 1<br/>three rounds of playtest feedback"] --> A1["Act 1: Chapters 1–8<br/>world map · towns · camp · side quests"]
    W["A human writer<br/>for the script"] --> A1
    A1 --> B["The bots play all of Act 1"]
    C1 --> P["✅ Chapter 1 on the Playdate"] --> PA["Act 1 on the Playdate"]
    B --> N(["🎮 Nick plays Act 1<br/>on the web and the Playdate"])
    PA --> N
    N --> F["itch.io<br/>Windows + browser"] --> G["Steam"]
    N --> PI["Playdate on itch.io, then Catalog"]
    N -.-> H["After Act 1<br/>replay modes · languages · mods · more acts"]
```

### Now: Act 1

Act 1 is eight chapters, and it ends with one playtest of the whole act by
Nick, on the web and on his Playdate. Before that:

1. **The rest of the act:** Chapters 6 to 8's battles, the act's closing
   scene, the remaining side quests and fixed skirmishes, and each
   chapter's ambient sound and map effects.
2. **Two playtests of the Act 1 build** (a friend's, and Nick's on
   2026-11-08) became tickets. The easier-to-read forecast and stats and
   the objective shown when a battle starts are in; enemies that close in
   instead of waiting, a way through armor, riders who dismount and more
   are next.
3. **A human writer.** The script is drafted for all eight chapters, but
   it will be rewritten by a person: no new dialogue is written until a
   writer is found. The script preview and the guide for an outside
   writer are ready; finding the writer is next.
4. **The bots play all of Act 1** as a Casual, a Normal and a Hardcore
   player: no softlocks, every battle inside its balance bands, and a save
   and load at every stop.

The full plan, in dependency order, is in
[`docs/ROADMAP.md`](docs/ROADMAP.md) (*Act 1 critical path*).

### Then: release

itch.io first (Windows, Linux, macOS and the browser), then Steam.

### Hoped for: the Playdate version

A hoped-for version for [Playdate](https://play.date), the small handheld
with a one-bit screen and a crank. Chapter 1 already runs on the device, and Nick
has played it there: the glyph look in black and white with information in
the corners (as in Fire Emblem on the Game Boy Advance), the D-pad, A and B,
and **the crank, wound backwards, rewinds the battle**. Music, sounds,
one-bit portraits, a simple combat picture and the title cinematic are all
in ([`playdate.md`](docs/design/playdate.md)). Next it gets the world map,
the camp and the new cast, and loads one chapter at a time so all eight
fit. It will be sold on itch.io first, then on Playdate's Catalog.

It shares the game's code, and nothing in the Windows or browser game
waits for it.

### Planned after Act 1

- **Reasons to replay:** star ratings with optional challenges on each
  battle, and optional "Visions" that trade a drawback for a reward on
  random skirmishes.
- **Extra modes:** Ironman, a roguelike run mode with its own saves, and a
  randomizer.
- **Replays and sharing:** watch a battle back, or compare yourself with a
  veteran's run.
- **Other languages:** Japanese and Simplified Chinese.
- **Modding:** a mods folder, a map editor, and player-made campaigns.
- **More game:** more acts and continents, higher class tiers, and
  difficulty modes.
- **Multiplayer**, after the single-player game is out.

The voices and translations are machine-made at first and built so that
people can replace them later; the game will say which parts are
machine-made, and Options turns voices off.

## How it's built

It is written in Rust and runs as a Windows program and in the browser from
the same code, with Linux and macOS builds and a Playdate build from the
same rules. The rules of the game are kept separate from how it looks,
which is what makes turn rewind, the two looks and the Playdate version
possible. It is also what lets **playtest bots** play every battle as a
Casual, a Normal and a Hardcore player: their results are checked against
bands for each battle, and CI plays them again whenever a balance number
changes.

The parts that aren't about this game (drawing, input, audio, screens,
cinematics, the turn-based grid kit, the bots and the testing tools) are
[**Shuyi Engine**](https://github.com/ibasho-corp/shuyi-engine), open source
under MIT or Apache-2.0. The game builds on one of its releases from
crates.io, or on one commit between two; [`docs/engine/`](docs/engine/README.md) says how the
two work together.

| Where | What |
| ----- | ---- |
| [`tickets/`](tickets/README.md) | The backlog. Each ticket is a Markdown file; finished ones move to `tickets/done/` |
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | Milestones and the path to the Act 1 playtest |
| [`docs/design/`](docs/design/README.md) | Game-design decisions, made by Nick |
| [`docs/story/`](docs/story/README.md) | Where the story beats, bible and characters are: the private assets repository (spoilers!) |
| [`docs/adr/`](docs/adr/README.md) | Technical decisions |
| [`docs/engine/`](docs/engine/README.md) | How the game works with Shuyi Engine |
| [`docs/targets.md`](docs/targets.md) | Each platform's performance budgets and the benchmarks that hold them |
| [`docs/releasing.md`](docs/releasing.md) | How a release is cut |
| [`crates/`](crates) | The code |
| [`AGENTS.md`](AGENTS.md) + [shared skills](.claude/skills) + [Codex loaders](.agents/skills) | Instructions for the AI sessions that build the game |

## License

**Source-available, not open source.** Copyright (c) 2026 Ibasho Corp., all
rights reserved. You may read and learn from the code, use it in
non-commercial teaching, make free non-commercial mods, and stream or post
videos of the game (monetized is fine). You may not redistribute or sell it or
games made from it. See [`LICENSE`](LICENSE) for the exact terms, and
[`THIRD_PARTY_ASSETS.md`](THIRD_PARTY_ASSETS.md) for third-party material.
Shuyi Engine is open source under its own license.
