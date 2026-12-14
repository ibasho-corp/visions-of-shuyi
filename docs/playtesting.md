# Automated playtesting

Bots play a battle many times and a report says how it went: how often they
won, who fell and when, how many items they used, how many turns it took,
and whether each player type succeeded about as often as it should. What
the numbers should be (the bands per player type) is Nick's decision in
[`design/playtest-bots.md`](design/playtest-bots.md); how the bots are built
is [ADR-0033](adr/0033-playtest-bots.md).

## What a bot is

A bot is a player made of code. It plays the Player phase with the same
commands a person gives (move, attack, use an item, end the turn); the enemy
plays its own phases exactly as in the game. A bot:

- **never rewinds** and never restarts: one try is one play from the first
  turn;
- **can't see the dice**: it can't know whether an attack will hit before
  making it;
- **can't see reinforcements** before they arrive, like someone playing
  the map for the first time;
- knows nothing about how the game looks, so a change of graphics can't
  change a result;
- **never gets off a horse** (ticket 0334): its riders stay mounted, as
  they played before, because getting off isn't among the commands it
  picks from (`trpg_core::legal_commands`, *Exclusions*). A player who
  gets off against spears (the action menu's Dismount line, ticket 1455)
  may do better than the bots report.

A **try** is one play of a battle with fresh luck. Each try has a **seed**,
a number that fixes its luck: the same battle, bot and seed always play out
the same way, so any try in a report can be played again.

Bots:

| Bot | Plays in | How it plays | A try is a success when… |
| --- | -------- | ------------ | ------------------------ |
| `casual` | Casual mode | Cares about winning and the lord. A unit falling doesn't upset it, but its units are tools it needs to win. Plans little and makes mistakes: a weaker player than Normal. | it wins |
| `normal` | Classic | Wants nobody dead, spends items when that helps, doesn't hurry. Plans further, makes few mistakes. | it wins, nobody dies, and it used at most 3 items |
| `hardcore` | Classic | Nobody dead, few turns, few items. Plans the furthest and never strays: it stands in for veterans. | it wins, nobody dies, and it used at most 1 item |
| `baseline` | `--mode` | The enemy AI playing the player's side: charges, attacks the best target, never uses items. A yardstick, with no target. | — |

### The army

The army a bot fields (`crates/tools/src/playtest.rs`, `stage`: the
playtest and the autobalance build it the same way) is, for a battle:

- **with a `bots_army`** (a generated skirmish, a side quest, an optional
  fixed skirmish): the reference army (*Generating skirmishes*);
- **of a story chapter after the first, or a fixed skirmish that guards
  the way to one:** the armies the chapters before it leave, **one per
  line** of the bots' recorded wins (tickets 0520 and 0531,
  `crates/bots/src/arrival.rs`; the guards, 1071; ADR-0130). A line is one
  player's way through the story, a winning playthrough of each battle on
  the way (the player's commands in `crates/bots/wins/<battle>.ron`, 24
  lines a file), each recorded from the army that line's wins before it
  leave. For each line the campaign starts as New Game; each earlier
  chapter's battle is won by that line's recording, the enemy playing as in
  the game, and its result applied as the game applies it: the EXP, every
  rewind charge unused (their bonus EXP), the clear gold and items, the
  pack's leftovers back in the stock, everyone rested. Whoever a scene
  recruits by the chapter joins fresh from the character data. On a
  world map, the fixed skirmishes that guard the way to a chapter's story
  battle are won first, each by its line's recording in the same way
  (ticket 1071: every player wins them; `aldwater` before Chapter 4,
  `salt_road` before Chapter 5), so a guard is played with the army its
  chapter brings, after the guards before it. Then the battle's
  Preparations: the pack (below), nothing else (weapons and armour stay
  where they are). **Each try fields one line's army**: try N fields line
  (N − 1) mod 24 + 1, so 400 tries play each line 16 or 17 times and
  `--seed 17 --runs 1` plays try 17's army again. No single recording's
  luck (who got the kills) sets the chapter's numbers (Nick, 2026-11-21:
  "Several playthroughs"; 24 of them, 2026-11-22);
- **else** (Chapter 1, the debug Quick Battle, the test battles): the
  characters of its player slots fresh from the character data, with the
  battle's default pack.

The same content and recorded wins always give the same armies. Every
report says which they were from its second line, Classic's units with
their class and level, the pack and the gold; for the lines, a row each
and every unit's mean level:

```
army · fresh from the character data · Lead exile lv 1, retainer guard lv 4, … · pack potion, potion · gold 0
army · campaign after ch01 · 24 lines: try N fields line (N − 1) mod 24 + 1
  line 1 · Lead exile lv 5, Hollis Marr guard lv 4, … · pack potion, potion, potion · gold 100
  …
  mean · Lead 4.6, Hollis Marr 3.4, …
```

**The pack in Preparations** (*the agent's starting rule*): first the
stock's consumables, the dearest first, up to the pack's cap; then, while
the pack has room, the dearest consumable the chapter's basic shop sells
that the gold still pays for, bought and packed. So Chapter 2's bots,
whose Chapter 1 playthrough drank its three Potions, buy three with 900
of the 1000 gold it gave (Potions cost 300) and bring them.

**Recording the lines.** `cargo xtask bot-wins --all` records every
battle's 24 lines in story order, each line on a thread of its own (the
recorder's search: `trpg_bots::record`, the best of 300 tries at each
Player phase, judged after the enemy has answered; under 2 minutes in all
on Nick's 24-thread laptop, 110 s on 2026-12-03). `cargo xtask` always
runs it optimised (ticket 0537: unoptimised, the same work took 8 to 10
times as long, and one run used 50 CPU-hours); the first run after a
change builds `trpg-tools` in release first, a few minutes, and says so.
`--threads <n>` records on fewer threads than the cores (the default):
fewer threads than lines record in waves, so only to keep the machine
free. A search that finds no
win (Chapter 4's can wander past turn 60) is tried again with its seed
plus 1,000, then 2,000. `cargo xtask bot-wins ch03` records Chapter 3 and every battle
after it on the way, since their armies change with it, and keeps the
earlier ones. `--seed` and `--out` record another set of lines elsewhere,
to compare (ticket 0531's measure). A recording the rules no longer win (a
balance change to an earlier chapter) stops the playtest of every later
chapter with an error naming the battle and the line: record them again
and look at what the change did to the chapter. `trpg-ui`'s replay
fixtures (`crates/ui/tests/it/fixtures/<battle>_winning.ron`) are the
replay tests' own: re-recording one moves no army.

**Within the noise.** A test keeps it so in CI
(`trpg_bots`, `the_lines_halves_bring_armies_alike`): the odd lines and the
even ones (recorded with different seeds) bring every later battle armies
whose units' mean levels are within the margin ADR-0130 states.

### How the personas think

Casual, Normal and Hardcore are the same bot with different settings
(`crates/bots/personas.ron`): the engine's turn planner. Before each
command it:

1. **talks** first, if two units can talk that haven't yet (talking costs
   nothing);
2. **plans its turn**: short sequences of its own commands, each step from
   a list of **candidates**: each unit's best attack; what the enemy AI
   would do in its place; healing a wounded unit; moving each unit as far
   towards the enemy (the boss, the tile to seize) as it can walk; moving
   each unit to the nearest tile out of every enemy's reach (in a hold,
   which has nothing to walk towards, each unit in reach to the one
   nearest where it stands, ADR-0115); each unit's
   attack on its other targets (after every unit's move, ADR-0112); the
   other ways of attacking; and ending the turn last;
3. plays each partial plan on a few **copies** of the battle with fresh
   luck and no hidden reinforcements, and **scores** where each copy got
   to, by what the persona cares about. It never plays the enemy's turn
   out: like a player, it sees the danger zone and the forecasts (which
   enemies can reach which unit, and how hard they would hit and be hit
   back), not whom the enemy will choose (Nick, 2026-10-21);
4. keeps the best few partial plans at each step, extends them, and plays
   the first command of the best plan (or, with a temperature, sometimes
   a little worse one); then it plans again for its next command.

**Skill** is the thinking budget and the mistakes:

| Setting | Casual | Normal | Hardcore | What |
| ------- | -----: | -----: | -------: | ---- |
| `width` | 2 | 4 | 8 | Partial plans kept at each step. |
| `candidates` | 10 | 10 | 12 | Commands tried from each partial plan. |
| `depth` | 2 | 3 | 4 | The most of its own commands a plan holds. |
| `samples` | 2 | 4 | 6 | Copies each partial plan is played on. |
| `temperature` | 100 | 25 | 0 | How far a pick may stray, in points: a command this many points below the best is half as likely. 0 always picks the best. |

**Player type** is what it scores, in points per thing counted (a cost is
negative):

| Weight | Casual | Normal | Hardcore | Per |
| ------ | -----: | -----: | -------: | --- |
| `won` | 10000 | 10000 | 10000 | the battle won |
| `lost` | −10000 | −10000 | −10000 | the battle lost |
| `lord_fell` | −10000 | −10000 | −10000 | lord fallen |
| `unit_fell` | −1000 | −15000 | −15000 | other unit fallen (for Normal and Hardcore more than a win is worth) |
| `hp_lost` | 0 | −5 | −10 | HP a standing unit lost (a heal counts back) |
| `lord_hp_lost` | −20 | −5 | −10 | HP the lord lost |
| `enemy_fell` | 100 | 100 | 150 | enemy fallen, or gone down (a boss who can't be killed) |
| `progress` | 10 | 10 | 15 | enemy HP taken in a rout (the boss's in a boss fight, a tile closer in a seize, a unit escaped in an escape) |
| `approach` | 2 | 2 | 3 | tile the units came closer to the nearest enemy (the boss, the tile to seize, the exit), walking; a unit that escaped reached the exit |
| `exposed` | 0 | −5 | −10 | HP the enemies that can reach a unit are expected to take from it next phase, by the forecast |
| `lord_exposed` | −20 | −5 | −10 | the same for the lord (not counted once the lord is alone in a rout or a boss fight: waiting can't win) |
| `at_risk` | −300 | −3000 | −3000 | unit that falls if every enemy that can reach it strikes and hits |
| `lord_at_risk` | −5000 | −5000 | −5000 | the same for the lord (not counted once it is alone in a rout or a boss fight) |
| `counter` | 10 | 10 | 15 | HP the units are expected to strike back at the enemies that can reach them |
| `turns` | 0 | 0 | −200 | turn that began (a plan ends with its turn, so this counts only in a longer search) |
| `items` | 0 | −50 | −300 | item used |
| `houses` | 500 | 500 | 500 | house saved, less house burned, in a battle with a village goal (0313; one value for all, added with the rule) |

Why the bots work this way, and what was changed after the first runs
of Chapter 1 and why, is
[ADR-0095](adr/0095-playtest-personas-plan-their-turn-and-score-what-a-player-sees.md).
From now on the settings are **fixed**: they are never changed to make a
battle pass. Only the comparison with Nick's own play (ticket 0508) may
change them, and never for one battle.

## Running it

```bash
cargo xtask playtest ch01 --bot all
```

`ch01` is a battle id: the name of a file in `assets/battles/` (or the
test files' `assets-test/battles/`) without `.ron`. Options:

| Option | Default | What |
| ------ | ------- | ---- |
| `--bot <bot>` | baseline | Who plays: `baseline`, `casual`, `normal`, `hardcore`, or `all` (the three personas). |
| `--runs <n>` | 100 | How many tries per bot. |
| `--seed <n>` | 1 | Seed of the first try. The tries play seeds `n`, `n + 1`, … |
| `--mode classic\|casual` | classic | The baseline's game mode. A persona plays its own. |
| `--turn-cap <n>` | 60 | A try still going after this many turns is stopped (unfinished, a failure). |
| `--json <path>` | | Also write the whole report as JSON. |
| `--history <dir>` | `target/playtest-history/` | Where every run is kept. |
| `--threads <n>` | five sixths of the cores | Threads to play on. Changes the speed only, never the numbers. |
| `--until-sure` | off | Stop each persona once its share of successes is clearly inside or outside its band (*Trying a variant cheaply*). A screen, never a verdict. |

`cargo xtask playtest --help` prints the same list. `cargo xtask` always
builds and runs `trpg-tools` optimised for `playtest` and `bot-wins`
(ticket 0537), whatever profile xtask itself was built in; the first run
after a change builds it in release first, a few minutes, and says so.
On Chapter 1 a try takes one core about 8 s for Hardcore, 3 s for Normal
and 1 s for Casual with every thread busy (about 6, 2 and 0.5 alone), so
100 tries of all three take about a minute on Nick's 24-thread laptop (60
s on 2026-12-03; it was 5 minutes before 0537). The tries are shared out
from one queue, Hardcore's first, so no thread is left with the longest
ones at the end. The default threads are the fewest that play within 15%
of every core's speed (0537's table: on Nick's machine 20 threads took
22 s for 144 tries of `ch01 --bot all`, 24 took 20 s, 12 took 33 s and 6
took 53 s), which leaves the machine a little room.

### Trying a variant cheaply

Most tuning variants are clearly off, and a full run of the three
personas on two seed ranges to find that out is most of a tuning
session. Screen each variant first, then give the one you keep the full
run:

```bash
cargo xtask playtest ch03 --bot normal --runs 40 --until-sure
```

One persona (Normal, whose band the tuning usually aims at), 40 tries,
and `--until-sure`: every 10 tries from 20 on, in seed order, it works out
the 99% Wilson interval of the share so far and stops the persona once
the interval is wholly inside its band or wholly outside it (an interval
touching an edge isn't sure). The report then says `stopped at 20 of 40
(sure: outside)` under the persona's lines, and judges the tries played as
a full run does, with the 95% interval. Checking often with a 95%
interval would stop wrongly too often; 99% keeps a wrong stop unlikely.
The stop depends only on the tries before it, so it is the same at any
`--threads`, and the tries kept are the full run's first ones.

What a screen can say: a variant whose share is far from the band (0528
missed by 25 points) is off, usually after 20 or 30 tries, in seconds. A
variant still unsure at 40 is near the band, and only the full run tells
which side. What it can't say: anything about the other personas, the
other seed range, or whether Hardcore still beats Normal on turns. The
variant you keep always gets the full `--bot all` on both seed ranges, as
before. CI's playtest never stops early: its reports are compared and
reused by the hash of their inputs (0173).

On 0528's two runs, a screen like this would have stopped Normal at 40
and Hardcore at 20 on seeds 1–100, and played on near the band on seeds
101–200 (ticket 0537's replay). A 40-try Normal screen of Chapter 1 took 6
s on 2026-12-03.

The command exits with 1 when the battle is **blocked**: Casual succeeds in
under 20% of tries, the battle is basically unwinnable. A band missed is
only reported. CI plays every battle in `assets/battles` with `--bot all`
(`.github/workflows/playtest.yml`) only when a pull request or a push to
`main` changes a **balance lever**: a battle, a map, a number table in
`assets/data` (classes, items, spells, skills, arts, characters, AI,
terrain, supports, the new game), the rules (`crates/core`), how content
becomes a battle (`crates/content`), the bots, the engine pin, or the
playtest itself. The list is `.github/playtest-levers.sh` (ticket 0514);
the content modules no battle reads (credits, tips, languages, audio,
voice, fonts, pictures, palettes, portraits, cinematics, the keymap) are
not levers, and an edit to a lever's comments or in-file tests doesn't
play (ticket 0173). "Run workflow" on the Actions page always plays. It
fails only on a blocked battle, or one not played; the tables are in the
summary of the `playtest` job. Playtest is advisory: no ruleset requires
it (ADR-0014). Each battle plays in a job of its own (`play (ch03)`),
all three personas in one run, and `playtest` gathers their reports
(ticket 0530: one job playing every battle in turn ran past its 150
minutes once Act 1 had 14 battles). The slowest battles (`SPLIT_BATTLES`
in the workflow: ch03 and side_company_ledger) play in two jobs of 50
tries, `play (ch03 1/2)` and `play (ch03 2/2)`, and `merge (ch03)` joins
them with `cargo xtask playtest --merge a.json b.json` into the report
one run of 100 gives. Each set of inputs is played once (ticket 0173):
the seeds are fixed, so `detect` hashes the inputs
(`.github/playtest-inputs.sh`) and reuses the reports of a run with the
same hash, from the cache or, on the push to `main` that merges a pull
request, from that pull request's last run; the summary's first line
says which. A push to `main`
is never cancelled by the next one, so every push's own changes are
judged (ticket 0515); a pull request's newer commit cancels its older run.

## Reading the report

Chapter 1 on 2026-10-22 (ticket 0506):

```
ch01 · Normal tier · casual, normal, hardcore · turn cap 60
100 tries (seeds 1–100)

casual   · 44/100 succeed                band 30–55%   ✓
normal   · 59/100 succeed                band 50–75%   ✓
hardcore · 51/100 succeed                band 50–75%   ✓
hardcore · turns median 8 (normal 10)    lower ✓

try 3 · casual · Victory · turns 17 · deaths 0 · items 3 · lord fell 0 · retreats 0 · turns 17 · won 1
…

casual   · Casual  · won 44/100 · retreats per try  0: 1  1: 7  2: 11  3+: 81 · most: sergeant 93×
                     items per try  median 3  max 3 · turns median 23 · 2.52 s per try
normal   · Classic · won 90/100 · deaths per try  0: 59  1: 32  2: 7  3+: 2 · most: retainer 24×
                     items per try  median 3  max 3 · turns median 10 · 9.30 s per try
hardcore · Classic · won 83/100 · deaths per try  0: 79  1: 17  2: 4  3+: 0 · most: retainer 10×
                     items per try  median 1  max 3 · turns median 8 · 45.46 s per try
```

| Part | Meaning |
| ---- | ------- |
| first line | Battle, its tier (its `difficulty`, which picks the bands), the bots, the turn cap. |
| `army · …` | The army the bots fielded (*The army*): where it comes from, each unit's class and level, the pack, the gold. |
| `N/100 succeed … band … · 95% lo–hi%` | How many tries met the bot's success rule, the band its tier wants, and the 95% interval of that share (below): **✓** in the band, **✗ too hard** when the whole interval is under it, **⚠ too easy** when the whole interval is over it, **~ maybe too hard** or **~ maybe too easy** when the share is outside but the interval still reaches the band. `blocked` after it: under the 20% floor. |
| `turns median … lower` | Hardcore's median turns against Normal's, both over the tries won with nobody dying: **✓** when Hardcore is faster. A **✗** here says the bots are wrong, not the map. **–** when one has no such try. |
| `try N · …` | One line per try: `N` is its seed, how it ended (`Victory`, `Defeat`, or `unfinished` at the turn cap), the turn it stopped on, then its measures: `deaths` (Classic) or `retreats` (Casual), each unit that fell (`fell keeper 1`) and on which turn (`fell keeper turn 6`), `items` used, whether the `lord fell`, `turns` played (the cap if it stopped there), `won`, and what each player unit did (*Units that fall behind*): `dealt Rue 58`, `kills Rue 4`, `exp Rue 112`, `levels Rue 1` (a 0 is left out). |
| `… · units (…)` | A table per bot, a line per player unit: *Units that fall behind*. |
| bot lines | Per bot: its mode, the tries won, how many tries had 0, 1, 2, 3 or more units fall and the unit that fell most often, items used per try, the median turns, how long a try took (the only numbers that differ between two runs with the same arguments), and the previous run's success count as `was …`. |
| `previous` | The run before this one, when there was one; its numbers are the `was …`. |

To watch one try again: `cargo xtask playtest ch01 --bot normal --seed 17
--runs 1`.

**How sure a count is** (ticket 0532, engine#2149). A count of 100 tries
is noisy: a bot that really wins half the time lands anywhere from about
40 to 60 out of 100 by luck of the seeds (±10 points), and a band is 25
points wide. At 200 tries the noise is about ±7 points. So each rate line
since 2026-11-24 prints the share's 95% interval (a Wilson score
interval, in whole percents), the range the true rate is in 19 times out
of 20:

```
casual   · 44/100 succeed                band 30–55% · 95% 35–53%   ✓
normal   · 49/100 succeed                band 50–75% · 95% 40–58%   ~ maybe too hard
hardcore · 15/100 succeed                band 50–75% · 95% 10–23%   ✗ too hard
```

Only a ✗ or ⚠ says the battle is out of its band for sure; retune for
those. A **~ maybe** is a share a little outside whose interval still
reaches the band: run another seed range (`--seed 101`) before
retuning, as 0529 had to by hand (ch05 Hardcore, 71 on seeds 1–100, 77
on 101–200). The 20% floor and `blocked` are judged on the share itself,
not the interval, so CI fails a battle exactly when Casual is under its
floor. Autobalance also still aims at the band on the share itself.
(The older examples on this page were printed before the interval.)

Chapter 2 on 2026-11-03 (ticket 0520), with the army Chapter 1 leaves,
after the autobalance raised every unnamed Hound from level 1 to 5:

```
ch02 · Normal tier · casual, normal, hardcore · turn cap 60
army · campaign after ch01 · Lead exile lv 1, retainer guard lv 5, sergeant rider lv 6, poacher archer lv 2, keeper cleric lv 1, heretic mage lv 3 · pack potion, potion, potion · gold 100

             seeds 1–100            seeds 101–200
casual       47/100  band 30–55% ✓  50/100 ✓
normal       52/100  band 50–75% ✓  61/100 ✓
hardcore     55/100  band 50–75% ✓  57/100 ✓
hardcore turns median 4 (normal 5) lower ✓    5 (normal 4) lower ✗
```

(Condensed.) With the fresh army and the level-1 Hounds 0848 tuned
against, the campaign army made it too easy: 70, 76 and 84 out of 100.
The ✗ on seeds 101–200 is Hardcore stalling in front of the guarded
ford, a fault of the bots tracked by ticket 0523
(`design/playtest-bots.md`, *Hardcore is faster than Normal*).

After 0523 (2026-11-03, ADR-0112: each unit's best attack first, its
other targets after every unit's move), Chapter 2 unchanged:

```
             seeds 1–100            seeds 101–200
casual       75/100  band 30–55% ⚠  64/100 ⚠
normal       64/100  band 50–75% ✓  67/100 ✓
hardcore     62/100  band 50–75% ✓  60/100 ✓
hardcore turns median 5 (normal 6) lower ✓    5 (normal 6) lower ✓
```

The stall is gone, and Casual plays Chapter 2's ford better too. Two runs of
the autobalance (160 evaluations) found no setting with every band met:
Casual now wins about as often as Normal wins with nobody dying, and
enemy numbers move both alike. Ticket 0524 re-tunes Chapters 1 and 2.

After 0524 (2026-11-04). Chapter 1: the autobalance's one change, the
raider at the road bridge's north end from level 2 to 1 (every other Red
Company enemy is already at level 1), and a new recorded playthrough
(won on turn 10, nobody lost):

```
ch01         seeds 1–100            seeds 101–200
casual       45/100  band 30–55% ✓  50/100 ✓
normal       61/100  band 50–75% ✓  56/100 ✓
hardcore     70/100  band 50–75% ✓  67/100 ✓
hardcore turns median 8 (normal 9) lower ✓    8 (normal 9) lower ✓
```

Chapter 2, with the army that playthrough leaves (retainer lv 4, sergeant
lv 8, heretic lv 3) and a second raider beside the west house's, at 1,13:

```
ch02         seeds 1–100            seeds 101–200
casual       43/100  band 30–55% ✓  39/100 ✓
normal       54/100  band 50–75% ✓  60/100 ✓
hardcore     64/100  band 50–75% ✓  72/100 ✓
hardcore turns median 5 (normal 6) lower ✓    5 (normal 6) lower ✓
```

Why a raider and not levels: over 200 traced tries Normal won 178 and
Casual 139, so Normal's misses are deaths and Casual's are defeats (28
by the village, 33 by its lord). Casual mostly loses the village when a
house goes unevacuated on the Hounds' first turn. The second raider
meets whoever evacuates the west house with two axes on that turn:
Normal sends someone sturdier or kills one, while Casual often loses its
evacuator there and runs short later. Placement matters: the count
knob's own tile for the copy, 1,11, put Normal at 41 on both ranges.

Chapter 3 on 2026-11-04 (ticket 0849), with the army Chapters 1 and 2
leave, the first story battle with a Seize objective:

```
             seeds 1–100            seeds 101–200
casual       37/100  band 30–55% ✓  34/100 ✓
normal       67/100  band 50–75% ✓  62/100 ✓
hardcore     52/100  band 50–75% ✓  66/100 ✓
hardcore turns median 9 (normal 10) lower ✓    9 (normal 11) lower ✓
```

It showed two faults of the personas on a Seize map, both fixed by 0849
(`trpg_bots::order`, `seize_distance`): a seize was never among the
commands tried (it is now listed with the escapes), and the progress to
the Seize point was counted as the crow flies, so a lead on the shore
walked away from the causeway to the corner nearest the scriptorium
across the lake and stayed there (it is now counted walking).

After 0524's new Chapter 2 recording (2026-11-04), Chapter 3's army is
Lead lv 3, retainer lv 6, sergeant lv 8, poacher lv 5, keeper lv 3, heretic lv 8 and
defector lv 3, and Chapter 3 unchanged:

```
             seeds 1–100            seeds 101–200
casual       49/100  band 30–55% ✓  47/100 ✓
normal       70/100  band 50–75% ✓  72/100 ✓
hardcore     69/100  band 50–75% ✓  74/100 ✓
hardcore turns median 9 (normal 10) lower ✓    8 (normal 10) lower ✓
```

Chapter 4 on 2026-11-05 (ticket 0850), `ch04`, with the army
Chapters 1 to 3 leave (Lead lv 5, retainer lv 8, sergeant lv 9, poacher lv 6,
keeper lv 5, heretic lv 12, defector lv 3), the first story battle won by a boss
who retreats:

```
             seeds 1–100            seeds 101–200
casual       52/100  band 30–55% ✓  40/100 ✓
normal       61/100  band 50–75% ✓  60/100 ✓
hardcore     63/100  band 50–75% ✓  56/100 ✓
hardcore turns median 7 (normal 7) lower ✗    7 (normal 7) lower ✗
```

As first built (the boss 30 HP, Str 10, Def 6; two riders behind the party
on turn 4) Casual was too easy, 68/100, with Normal at 53 and Hardcore
at 63. `cargo shuyi autobalance --stage ch04` (12 evaluations, then its
time ran out) found no change to the unnamed enemies that helped. The
three bots fail the same way here, the lead falling to the boss, so their
rates move together: raising the Hounds' levels left Casual at 68–71,
and the boss on `Stationary` let every bot through (Casual 75–84). What
separated them was a boss hard to put down rather than hard-hitting
(40 HP, Str 11, Def 8: Normal fails by single deaths to the boss's blows,
Casual by its army bleeding out before the lead reaches the boss) and the
riders back on turn 7 instead of 4. The `lower ✗` is the bots' (ticket
0525).

0850 also fixed the bots' arrival army: it recruited only for the
chapter being played, so Chapter 4's army replayed Chapter 3 without
the units recruited before it, and failed. Each chapter on the way now
gets its recruits before its battle (`trpg_bots::arrival`).

Chapter 5 on 2026-11-08 (ticket 0851), `ch05`, the first hold
(Survive 6 turns), with the army Chapters 1 to 4 leave and the chapter's own unit (Lead
lv 7, shieldbearer lv 8, retainer lv 10, sergeant lv 10, poacher lv 7, keeper lv 5, heretic
lv 14, defector lv 3). A hold has its own Casual band (Nick, 0851) and no
faster check (`playtest-bots.md`, *Holds have their own Casual band*):

```
             seeds 1–100            seeds 101–200
casual       86/100  band 40–70% ⚠  80/100 ⚠
normal       65/100  band 50–75% ✓  70/100 ✓
hardcore     62/100  band 50–75% ✓  57/100 ✓
```

As first built (7 turns, a wave over the roofs on turn 5, the officer
32 HP, Str 10 on the near pier, the sergeant by the street door) Casual won
78, Normal 27 and Hardcore 11: Classic deaths, the defector's most, and
Hardcore's potions. `cargo shuyi autobalance --stage ch05` (47
evaluations in 40 minutes) found only every starting Hound at level 1,
which left Casual at 78: the pressure is the reinforcements', which it
doesn't change. By hand: 6 turns and no turn-5 wave; the officer harder
(40 HP, Str 13, Def 8) and at the far end of the wide pier, so he
reaches the door on turn 2 (careful bots meet him; on the near pier he
killed the lead on turn 1 in 94–97 tries of every bot at Str 12, and in
11–15 at Str 11); the sergeant's slot upstairs (she rode onto the quay on
turn 2 and fell there most). What didn't separate the bots: more Hounds,
more turns, quay archers (they kill the heretic), unbarred ground-floor
shutters. Casual's lead waits indoors and falls only to the officer, so
nothing tried moved it under 78 without sinking Normal; no bot holds the
door against him (ticket 0526).

After 0526 (2026-11-08). The bots now stand a unit in the door: in a
survive the order had no advances or holds to offer (no goals), so every
place it tried went to attacks, and with the officer on the near pier he
walked onto the door tile and killed the lead on turn 1. The order now
offers each ready unit its cover, the tile that keeps the enemies off a
lord they can reach (ADR-0114). That lets the officer be dangerous to a
careless guard only: `ch05` now has the officer on the near
pier, (13, 13), at the door on turn 1; Str 15 instead of 13; and Survive
8 instead of 6. The army: Lead lv 8, shieldbearer lv 8, retainer lv 9, sergeant lv
10, poacher lv 8, keeper lv 5, heretic lv 14, defector lv 3.

```
             seeds 1–100            seeds 101–200
casual       58/100  band 40–70% ✓  63/100 ✓
normal       58/100  band 50–75% ✓  62/100 ✓
hardcore     69/100  band 50–75% ✓  68/100 ✓
```

Casual now loses the way a careless player would: its guard in the door
(the shieldbearer, mostly) falls to the officer on turns 2–3, the rest thin out
(three or more retreats in 87 tries of 100), and the lead falls on turns
4 to 8. The steps, Casual and Normal on seeds 1–100 then 101–200:

| Change (each on the one before) | Casual | Normal |
| ------------------------------- | ------ | ------ |
| The cover alone (officer a turn away, Str 13, Survive 6) | 89 | 70 |
| Officer on the near pier | 87 | 62 |
| Officer Str 15 | 71, 76 | 62, 62 |
| Survive 7 | 63, 72 | 59, 61 |
| **Survive 8** | **58, 63** | **58, 62** |

Tried and not kept (each with the officer on the near pier): Str 16 (77,
75; Normal 66, 75), Str 17 (76), Str 15 with Dex 14 (88, 79) or Spd 12
(80, 74) or Spd 13 (72), 50 HP and Def 11 (75; Normal 52); with Str 15,
the turn-4 boat at level 10 (72, 74), and with Survive 7 too (61, 68;
Normal 64, 60); Survive 7 with Str 16 (67, 67; Normal 65, 75).

After 1071 and 0529 (2026-11-10). 1071 put the guards on the road
(`aldwater` before Chapter 4, `salt_road` before Chapter 5), and the armies that win them arrive stronger: Chapter 4
went to 59 / 58 / 51 (Casual over) and Chapter 5 to 77 / 85 / 13. Why
Hardcore fell to 13 was the bots': traced over every Hardcore try of
seeds 1–100 that lost someone, 35 of its 58 deaths were units its own
scoring knew could fall, most of them wounded on the roofs, and a
survive offered no unit a way out of reach (no goals, so no holds), so
it drank all three Potions and then lost the unit. The order now offers
a unit in reach in a survive its hold, the tile out of every reach
nearest where it stands (ADR-0115). With that alone, Chapter 5 went to
85 / 83 / 85 (Hardcore's tries losing someone 41 → 11, its median items
3 → 0): every bot too easy, Hardcore now the best of the three.

Chapter 4: every unnamed Hound lv 7 → 9 (`cargo shuyi autobalance
--stage ch04 --tries 200` found +4, 98 / 102 / 103 of 200, with Normal
and Hardcore on their floor; +2 does it with less EXP for Chapter 5's
army). The army: Lead lv 6, retainer lv 9, sergeant lv 10, poacher lv 6, keeper
lv 5, heretic lv 14, defector lv 3.

```
             seeds 1–100            seeds 101–200
casual       52/100  band 30–55% ✓  46/100 ✓
normal       50/100  band 50–75% ✓  53/100 ✓
hardcore     51/100  band 50–75% ✓  59/100 ✓
```

Chapter 5: the Hounds by the water (the quay, the docks, the boats) lv
13, the ones over the roofs lv 9, Survive 10 instead of 8. The army
(after Chapter 4's new playthrough): Lead lv 11, shieldbearer lv 8, retainer lv
11, sergeant lv 11, poacher lv 7, keeper lv 6, heretic lv 16, defector lv 5.

```
             seeds 1–100            seeds 101–200
casual       62/100  band 40–70% ✓  65/100 ✓
normal       52/100  band 50–75% ✓  63/100 ✓
hardcore     71/100  band 50–75% ✓  77/100 ⚠
```

Over the 200 tries, 63.5 / 57.5 / 74%: in every band. The steps, on the
army before Chapter 4's new playthrough (poacher lv 10, keeper lv 8), seeds
1–100 then 101–200:

| Change (each on the one before, from 0529's fix) | Casual | Normal | Hardcore |
| ------------------------------------------------ | ------ | ------ | -------- |
| Every Hound lv 8 → 10 | 65 | 67 | 86 |
| lv 12 | 61 | 37 | 60 |
| lv 11 | 66 | 49 | 76 |
| lv 11, the autobalance's +1 and −1 on two quay Hounds | 69, 65 | 56, 50 | 72, 76 |
| Roofs lv 9, the rest lv 12 | 68, 66 | 66, 71 | 77, 81 |
| Roofs lv 9, the rest lv 13 | 74, 78 | 55, 56 | 67, 70 |
| Survive 9 | 69, 74 | 53, 56 | 67, 69 |
| **Survive 10** | **66, 69** | **52, 56** | **67, 69** |

Uniform levels can't put Normal and Hardcore in one band: Hardcore leads
by about 25 points (the band is 25 wide). They lose different units:
Normal its lightest on the roofs (the poacher, the defector), Hardcore almost never
there, so the roofs went down and the water up. Casual, which loses
only when the lead falls (on any turn from 2 to 10), moved with the
length of the hold and with little else. Tried and not kept: roofs lv 11
with Survive 9 (67, 67; Normal 27, 46); the officer lv 12 (71, 74, no
change).

After 0864 (2026-11-17). Tamsin Spd 6 and Def 6 (Nick's pick) broke
Chapter 1's recording, and the new one (won on turn 10, nobody lost)
leaves Chapter 2 the Lead lv 5, retainer lv 4, sergeant lv 6, poacher lv 3,
keeper lv 2, heretic lv 3, where the old one left the sergeant lv 8 and
the Lead lv 1. Chapter 1 played the same:

```
ch01         seeds 1–100
casual       53/100  band 30–55% ✓
normal       51/100  band 50–75% ✓
hardcore     69/100  band 50–75% ✓
hardcore turns median 6 (normal 9) lower ✓
```

Chapter 2 fell to 15 / 15 / 12 (blocked), and a Chapter 1 recording made
with no change to Tamsin gave 14 / 37 / 46: its bands had leaned on the
old recording's level-8 sergeant, the one unit that reached the west house
on the Hounds' first turn (ticket 0531). Enemy levels didn't bring it back
(the autobalance's best after 2.5 hours, every Hound 4 levels down: 34 /
45 / 76); "save 2 of 5" did (37 / 60 / 70), but Nick kept 3 of 5 and asked
that no house burn on the first turn. So the west house's raider starts
at 1,15, two turns away, and 0524's second raider beside it and the ford's
at 7,9 are gone (each reached a house on the first turn; wherever the
ford's stood, it burned one or opened the ford to Hendry):

```
ch02         seeds 1–100            seeds 101–200
casual       48/100  band 30–55% ✓  36/100 ✓
normal       50/100  band 50–75% ✓  58/100 ✓
hardcore     65/100  band 50–75% ✓  63/100 ✓
hardcore turns median 5 (normal 4) lower ✗    5 (normal 4) lower ✗
```

Chapters 2 to 5 were recorded again after it, and the later armies moved:
ch03 68 ⚠ / 70 / 42 ✗, aldwater 100 / 50 ✗ / 80, ch04 50 / 32 ✗ / 31 ✗,
salt_road 100 / 94 / 96 ⚠, ch05 51 / 15 ✗ / 11 ✗ (seeds 1–100). Ticket
0876 brings them back.

After 0528 (2026-12-02): a `Guard` on open ground comes at the party
once one of them is within two of its moves (`trpg_core::ai`), and the
bodyguards are `Hold`. Chapter 1 with nothing else changed fell to
38 / 26 ✗ / 24 ✗ (seeds 1–100): the fort road's rider (Mov 7) woke on
the first turn and took Tamsin on turn 2 in most tries. With that rider
on `Hold` (tried and not kept, Normal on seeds 1–100: the footbridge's
brigand 26; the road bridge's three 23; every bridge's 29; the rider and
the road bridge's three 51, but 39 on seeds 101–200):

```
ch01         seeds 1–100            seeds 101–200
casual       46/100  band 30–55% ✓  40/100 ✓
normal       46/100  band 50–75% ~  52/100 ✓
hardcore     57/100  band 50–75% ✓  50/100 ✓
```

Chapter 2, with the army those new lines leave (`bot-wins --all`, the
Lead and Hollis Marr lv 3, Tamsin lv 4), fell to 35 / 34 ✗ / 71 and
27 ~ / 42 ~ / 64. Its rider woke the same way. With it on `Hold`
(holding the bridge road's archer or the two north-west swordsmen too
changed nothing: 39 to 45 / 48 to 49 / 80 to 81):

```
ch02         seeds 1–100            seeds 101–200
casual       42/100  band 30–55% ✓  33/100 ✓
normal       48/100  band 50–75% ~  43/100 ~
hardcore     81/100  band 50–75% ~  80/100 ~
```

No ✗ or ⚠ on either range, but Normal sits low and Hardcore high (it
was 79 ⚠ over seeds 1–400 before, 0531); the enemies' levels move both
together, so the autobalance can't part them. The later battles are
0876's, measured by the pull request's CI run (its numbers are in
0876's Context).

## Units that fall behind

The battle's numbers can't show one unit falling behind: Nick's Act 1
playtest (2026-11-08) found Aske unable to hurt Chapter 2's armoured
guards and Rue doing most of the killing, while every band was met. So
after the bot lines the report has a table per bot, one line per player
unit at the battle's start (ticket 0527):

```
ch02 · units (normal, 5 tries)
Aske         lv 3   can hurt 11/13  dealt med 8    kills med 0   levels med +0   exp share 7%    ⚑ exp < half a share
Rue          lv 3   can hurt 13/13  dealt med 70   kills med 3   levels med +2   exp share 37%
```

| Part | Meaning |
| ---- | ------- |
| `lv` | Its level arriving at the battle: the army the chapters before leave (*The army*), the lower median over the army lines the bots field (ADR-0130), so run each chapter to see the levels chapter by chapter. |
| `can hurt h/n` | Of the `n` enemies on the map at the start, how many it can hurt at all (the lower median over the army lines): any weapon or attack spell it can equip forecasts more than 0 damage against the enemy on its own tile, its terrain included, with any Combat Art it may use (`trpg_bots::can_hurt`). No play needed: the same for every bot. |
| `dealt med` | The median per try of the HP it took off enemies (the overkill of a last strike not counted). |
| `kills med` | The median per try of the enemies it felled: a kill is the last unit to hurt it. |
| `levels med` | The median per try of the levels it gained in the battle. |
| `exp share` | Its share of all the EXP the army earned over every try (`-` when nobody earned any). |
| `⚑ …` | Its flags, below. |

The flags (*the agent's starting values*, tunable: the constants in
`crates/bots/src/units.rs`):

- `can hurt < 2/3`: it can hurt under two thirds of the enemies;
- `lv 3+ below the army`: it arrives 3 or more levels below the army's
  median;
- `exp < half a share`: it earned under half of an even split of the
  army's EXP (with 6 units, under 1/12).

A flag is a line to read, never a failure, as a band missed is only
reported. It **proposes, never tunes**: the player's units, classes and
growths are Nick's (`design/playtest-bots.md`), and the autobalance never
changes them. Read a flag against the unit's job: a cleric that can hurt
nobody and earns its EXP by healing is flagged as `can hurt < 2/3` by
design; an archer flagged the same way is the problem Nick found.

The first run, 2026-11-22 (ticket 0527), `--bot all`: Chapter 1 over
100 tries, Chapters 2 to 4 over 30 (a Hardcore try of Chapter 3 takes
about 18 minutes of one core). It was made before the bots fielded 24
army lines of their own recorded wins (ADR-0130), with the one army the
recorded playthroughs left; a run now reads the lines. Normal's tables:

```
ch01 · units (normal, 100 tries)
Lead         lv 1   can hurt 14/14  dealt med 65   kills med 4   levels med +2   exp share 26%
Hollis Marr  lv 3   can hurt 14/14  dealt med 34   kills med 1   levels med +0   exp share 11%
Tamsin Rook  lv 2   can hurt 14/14  dealt med 74   kills med 2   levels med +2   exp share 20%
Aske         lv 2   can hurt 13/14  dealt med 10   kills med 1   levels med +0   exp share 9%
Maud         lv 1   can hurt 7/14   dealt med 0    kills med 0   levels med +1   exp share 13%   ⚑ can hurt < 2/3
Rue          lv 1   can hurt 14/14  dealt med 47   kills med 3   levels med +2   exp share 21%

ch02 · units (normal, 30 tries)
Lead         lv 5   can hurt 13/13  dealt med 24   kills med 1   levels med +1   exp share 18%
Hollis Marr  lv 4   can hurt 13/13  dealt med 17   kills med 0   levels med +1   exp share 18%
Tamsin Rook  lv 6   can hurt 13/13  dealt med 20   kills med 1   levels med +0   exp share 10%
Aske         lv 3   can hurt 11/13  dealt med 7    kills med 0   levels med +0   exp share 10%
Maud         lv 2   can hurt 0/13   dealt med 0    kills med 0   levels med +0   exp share 10%   ⚑ can hurt < 2/3
Rue          lv 3   can hurt 13/13  dealt med 45   kills med 2   levels med +2   exp share 34%

ch03 · units (normal, 30 tries)
Lead         lv 5   can hurt 13/14  dealt med 125  kills med 4   levels med +4   exp share 33%
Hollis Marr  lv 4   can hurt 14/14  dealt med 11   kills med 1   levels med +1   exp share 9%
Tamsin Rook  lv 7   can hurt 14/14  dealt med 48   kills med 1   levels med +1   exp share 9%
Aske         lv 3   can hurt 11/14  dealt med 6    kills med 0   levels med +0   exp share 5%    ⚑ exp < half a share
Maud         lv 2   can hurt 0/14   dealt med 0    kills med 0   levels med +2   exp share 14%   ⚑ can hurt < 2/3
Rue          lv 4   can hurt 14/14  dealt med 70   kills med 4   levels med +3   exp share 24%
Joss Pellam  lv 3   can hurt 10/14  dealt med 2    kills med 0   levels med +0   exp share 5%    ⚑ exp < half a share

ch04 · units (normal, 30 tries)
Lead         lv 12  can hurt 13/13  dealt med 103  kills med 4   levels med +2   exp share 24%
Hollis Marr  lv 5   can hurt 12/13  dealt med 28   kills med 1   levels med +2   exp share 17%
Tamsin Rook  lv 9   can hurt 10/13  dealt med 16   kills med 0   levels med +0   exp share 4%    ⚑ exp < half a share
Aske         lv 5   can hurt 10/13  dealt med 14   kills med 1   levels med +1   exp share 13%
Maud         lv 4   can hurt 0/13   dealt med 0    kills med 0   levels med +1   exp share 12%   ⚑ can hurt < 2/3
Rue          lv 9   can hurt 13/13  dealt med 86   kills med 4   levels med +2   exp share 24%
Joss Pellam  lv 3   can hurt 10/13  dealt med 2    kills med 0   levels med +0   exp share 6%    ⚑ exp < half a share
```

Casual and Hardcore differ from Normal only in the EXP flags: Hardcore
also flags Aske in Chapters 1 and 2 and Hollis Marr in Chapter 3, Casual
flags Maud in Chapter 2, and neither flags Joss in Chapter 3 (8% and
11%). Chapter 4 flags Tamsin,
Maud and Joss for all three.

How to read it against Nick's notes:

- **Aske** can hurt every enemy but one in Chapter 1, and 11 of 13 in
  Chapter 2 (the two `hound_guard`s, Def 15, are the ones her Iron Bow
  can't scratch; `trpg_bots`' test checks it), 11 of 14 in Chapter 3,
  10 of 13 in Chapter 4. More telling than the share: in every chapter
  she deals the least of the units that fight but Joss, 6 to 14 HP
  per try, and her level gain is +0 or +1 where Rue's is +2 or +3.
- **Rue** deals the most in Chapter 2 and the second most in Chapters 3
  and 4 (the third in Chapter 1), and takes a fifth to a third of the
  army's EXP, rising from lv 1 to lv 9 by
  Chapter 4: what Nick saw.
- **The Lead** deals the most from Chapter 3 on and arrives at Chapter 4
  at lv 12; the bots lean on the lead, so read its share as theirs as
  much as the map's.
- **Joss** joins at lv 3 for Chapter 3 and the bots barely use him (2 to
  12 HP per try). Nick found him a bit too strong; the bots don't play
  him enough to show it, so this line says little about his numbers.
- **Maud**, the cleric, is flagged `can hurt < 2/3` by design (7 of 14 in
  Chapter 1, by her gauntlet; none after); her EXP comes from healing.
- No unit arrives 3 levels below the army's median: Joss in Chapter 4 is
  2 below.

## History

Every run is added to a file in the history folder, one file per battle and
bot (`ch01-all.jsonl`, `quick-baseline-classic.jsonl`; one run per line,
with the date and the git commit). The next run of the same battle and bot
prints the last one's success counts as `was …`, so a change to a battle
shows as "47/100 succeed … was 58/100 succeed". The folder is under
`target/`, so it isn't committed and `cargo clean` empties it; pass
`--history <dir>` to keep runs somewhere else.

## Autobalancing

```bash
cargo run --release -q -p xtask -- shuyi autobalance --stage ch01
```

(`cargo shuyi autobalance --stage ch01`, built optimised.) The three
personas play the battle and, while one of them lands outside its band
for the battle's tier, the search changes the battle and plays it again,
until every band is met or its budget runs out. Only the battle changes,
never the bots (`docs/design/playtest-bots.md`, *Autobalancing*). The
search and the command are Shuyi Engine's (`autobalance`, `Knob`,
engine#2127; `shuyi autobalance`, engine#2541); the game gives the plan
(`crates/tools/src/game_tools/balance.rs`) and the knobs
(`crates/bots/src/balance.rs`).

**What it may change** depends on the battle file's `kind`
(`assets/battles/README.md`). Every kind has the *enemy numbers* for now:
the unnamed enemies only (a template with no `id` or `name`, not a boss,
not a green unit), each knob in the order the search tries it:

| Knob | Steps | What a step does |
| ---- | ----- | ---------------- |
| `unnamed enemies' level` | −10 to +10, first in steps of 4 | Every unnamed enemy that many levels up or down (kept within 1 and the level cap). |
| `<enemy>: level` | −5 to +5 | That enemy alone. |
| `<enemy>: count` | −1, +1 | −1 removes it; +1 adds a copy of it (same group, same AI) on the nearest free tile within 2 of it, after it in the list. |
| `<enemy>: class` | the battle's templates | Another template the battle already uses, in the battle's order, at the enemy's level, with that template's gear. |
| `<enemy>: weapon` | −1, +1 | Its first weapon a tier down or up in the same kind (iron → steel). |

`<enemy>` reads like `Brigand at 16,11`: its name and its tile as
authored. Named units, the player's slots, reinforcements, the map, the
objective and the story moments are never changed (a test checks every
step of every knob). A step that can't apply (no free tile, no higher
tier, a class that can't stand there) is skipped. A generated skirmish has its own set (*Generating
skirmishes*).

**The output** first names the battle, its tier and kind, and the army
(as the playtest's second line does), then why the
search stopped and how many evaluations it made, then each change it
kept, in the knobs' words:

```
test_too_hard · Normal tier · SideQuest
army · fresh from the character data · …

stuck: no knob brings it nearer its bands · 28 evaluations
unnamed enemies' level -8: every unnamed enemy -8 levels

before: 20 tries (seeds 1–20)

casual   · 0/20 succeed                 band 30–55%   ✗ too hard · blocked: under the 20% floor
normal   · 1/20 succeed                 band 50–75%   ✗ too hard
hardcore · 2/20 succeed                 band 50–75%   ✗ too hard
…
after: 20 tries (seeds 1–20)

casual   · 8/20 succeed                 band 30–55%   ✓
normal   · 10/20 succeed                band 50–75%   ✓
hardcore · 13/20 succeed                band 50–75%   ✓
```

(`--tries 20 --quick 10 --budget 40 --turns 20` on the test battle.)
Each change reads `<knob> <step>: <what it does>`. Then come the playtest
reports (as above) of the battle as authored (`before`) and as changed
(`after`), each at the full `--tries`: `after` decides whether the
battle is in its bands, whatever the stop line says (the search judges
its own runs at `--quick` tries, which can miss a band the full run
meets). `already in bands` means the battle as authored meets them and
nothing changed. The
search's own runs use `--quick` tries (a fifth); `--budget` caps the
evaluations (100), `--time` the seconds, `--threads` the threads (never
the result: the same seed finds the same changes). It exits with 1 while
a rate is still outside its band. `cargo shuyi autobalance --help` lists
every option.

**`--apply`** writes the changes to the battle file
(`assets/battles/<id>.ron`, or the test files' `assets-test/battles/`).
Only the enemy list is rewritten: everything else, comments too, stays as
written; a changed enemy keeps its own line with only the changed fields
rewritten (`level: Some(4)` added or replaced), a copy goes after its
original (on a line of its own when the list puts one a line), and a
removed enemy's line goes with it; the comment lines above it stay, for
you to keep or delete. The edits land all together or not at all: one
the file refuses is an error, and nothing is written. The edits that
undo it are printed (`undo of <file>`). Review the diff and the `after`
report before committing it.

Autobalance is a dev tool Claude runs; CI never runs it, only the
playtest.

## Generating skirmishes

Nick says where and what (`docs/design/playtest-bots.md`, *Generating a
skirmish to order*), and the tool writes the battle:

```bash
cargo run --release -q -p xtask -- skirmish new --at 10,10 --level 35 --units mix
cargo run --release -q -p xtask -- skirmish new --at 13,13 --level 40 --units mage --chapters 2
```

Those are his two examples: "a skirmish on grid 10,10 of open world map
that's lv35 scaled difficulty, made up of a mix of units" and "a skirmish on
grid 13,13 lv40 scaled difficulty showing up in ch2 only made up wholly of
mages". `cargo xtask skirmish new --help` lists every option. Same arguments
and `--seed`, same files. It refuses a cell on open sea or with a place on
it, and a battle file that already exists.

**What it writes**, beside the world map's file (`assets/`, or `assets-test/`
for a test map): `maps/<id>.map`, `battles/<id>.ron`, where the id is
`<world map>_skirmish_<x>_<y>`, and then either

- `--kind fixed`, the default: a place on the world map at that cell, optional
  to fight, with a road from the nearest place. With `--chapters` it opens only
  in those chapters and is out of sight the rest of the time; once won it stays
  on the map, as every won place does.
- `--kind random`: an entry in the map's random pool
  (`skirmishes/<world map>.ron`). A random group has no place of its own: it
  appears on a cleared battle place at the level the game gives it, so `--at`
  only picks the ground and `--chapters` is refused.

Nothing is written while a band is missed (`--force` writes it anyway): try
another `--seed`. Without `--map` it uses the story's first world map. Run it
with `cargo run`, as above: a binary built before the last skirmish was written
doesn't have that battle embedded, and refuses the next one.

**The battle.** A 14 by 10 map, its ground drawn from the world map's within 3
cells of the place, with the middle row clear so every unit can cross. Six
enemies, each within a level of `--level`, from the `skirmish_<class>` templates
of `characters.ron`: with `--units mix`, the classes of the tier the army has
reached by that level; with a class or a weapon type, only those (`mage` is the
tier-1 Mage at any level). No healers: a template must be able to attack.

**The reference army** (`bots_army` in the battle file,
`crates/bots/src/army.rs`) is what "a lv 35 battle" means for the bots, and
`cargo xtask playtest` and `cargo shuyi autobalance` field it too. No rule of
play reads it: in the story the player brings their own army. An approximation:

| Part | What it is |
| ---- | ---------- |
| Who | The New Game roster and whoever a scene recruits by the chapter: the earliest of `--chapters`, else the story's last. A chapter's victory scenes count from the next chapter on, since a place of that chapter is fought before them. |
| Level | Exactly `--level`. A unit's stats rise by the average of its class's growths, its talent included; a level up's luck and minimum gains don't count. |
| Class | Promoted at lv 13 and lv 33, into the first class its class promotes to, by the rules' own promotion. Nothing forces a promotion; that is about when a player who keeps up makes it (about 2 levels a battle, mastery in about 6 and 10 battles, `progression.md`). |
| Gear | The best of each weapon kind and the best armour the basic shop sells by the chapter, as far as the unit's ranks allow. The pack is full of the best consumable on sale. |

**The search** lands the three bots in the skirmish bands of the battle's tier
(`--tier`; a random battle is always Easy; `docs/design/playtest-bots.md`,
*Skirmishes have their own bands*). A generated skirmish changes under
the random-skirmish rules whatever its kind (Nick, *Generating a skirmish to
order*):

| Knob | Steps | Fixed | Random |
| ---- | ----- | :---: | :----: |
| `<enemy>: level` | −3 to +3, so the enemies stay around the level asked for | ✓ | |
| `<enemy>: count` | −1, +1 | ✓ | |
| `<enemy>: class` | another template the battle uses | ✓ | ✓ |
| `<enemy>: weapon` | a tier down or up | ✓ | |

A pool battle keeps only its classes: a spawned group replaces every level and
may field fewer enemies than the file lists, and the pool refuses authored
weapons. Layouts and the position, reinforcement and terrain knobs are ticket
0522, and until then a one-class random battle has nothing to turn.

## Attaching to a running build (the live link)

The bots play headless. To press keys on, and read, a build that is
actually running (the desktop window, or the web build in a browser), an
agent attaches to it over the engine's live link (engine ADR-0047 and
ADR-0190; ticket 1471). The game's `link` feature turns it on; it works
only in a build with debug tools, and `cargo shuyi export` refuses it
(`error[SH1002]: an export never turns on 'link'`), so no build that
ships has it. No CI build turns it on, the playtest page's included.

**The desktop build:**

```bash
SHUYI_LINK=0 cargo run -p trpg-app --features link
```

Its log says `shuyi link: listening on <address>, token <token>`; pass
both to `cargo shuyi attach <address> --token <token> [steps]`, or to the
MCP session's `start` with `link` (`address`, `token`), then `step` and
`frame_png` as usual (no `scene`, no events, no `reset` over the link).

**The web build, in the app's browser pane** (checked 2026-12-04):

1. Build it with the link, a debug build (no `wasm-opt`):
   `cargo shuyi web --debug-tools --link`.
2. Serve `dist/web` on loopback, in the background:
   `python -m http.server 8765 --bind 127.0.0.1 --directory dist/web`.
   The bridge takes a page only from `http://127.0.0.1` or
   `http://localhost` (any port).
3. Start the bridge, in the background:
   `cargo shuyi attach --serve --port 8766`. Its first line is the hash
   to open the page with: `#link=127.0.0.1:8766&token=<token>`.
4. Open `http://127.0.0.1:8765/` with that hash in the browser pane. The
   page's console says `shuyi link: open to ws://127.0.0.1:8766/`.
5. **If the pane is hidden** (it usually is), the page's
   `requestAnimationFrame` never fires, so the game runs no frames and
   can't answer: an attach then fails with `SH3006` "didn't answer in
   10 s", and the bridge lets the page go (its console: "the link ...
   failed or closed; reload the page"). Before attaching, wait about 15 s
   for the `.wasm`, then drive the frames from a `MessageChannel` loop
   (timers are throttled in a hidden page) with the browser tool's
   JavaScript:

   ```js
   const queue = [];
   window.requestAnimationFrame = (cb) => { queue.push(cb); return queue.length; };
   const ch = new MessageChannel();
   let last = performance.now();
   ch.port1.onmessage = () => {
     const now = performance.now();
     if (now - last >= 16) { last = now; for (const cb of queue.splice(0)) cb(now); }
     ch.port2.postMessage(0);
   };
   ch.port2.postMessage(0);
   animation();
   ```

   After a failed attach, reload the page (and run the loop again): it
   never dials twice.
6. Attach with the same token, the bridge's address in place of a
   build's: `cargo shuyi attach 127.0.0.1:8766 --token <token> --act
   Confirm --frames 30 --screenshot target/web.png`, or the MCP `start`
   with `link` `{address: "127.0.0.1:8766", token}`, then `step`. The
   picture is the page's canvas. One client at a time; `stop` leaves the
   page running.
7. Stop the bridge and the file server when done.

## For developers

- **The engine's part** (`shuyi_core::bots`): the bot trait and the play
  loop (ticket 1116); `Determinize`, `Evaluate` and `Order` (engine#2125);
  the turn planner, `TurnPlan` and `PlanSettings` (engine#2128); the
  playtest runner, `Entrant`, `Measure`, `Tries`, `play_tries`, `judge`,
  the checks (`Check::Rate`, `Check::Median`) and the report's table
  (engine#2126).
- **The game's part**:
  - `trpg-core`: `Determinize` for `BattleState` (fresh luck, pending
    reinforcements dropped: `reseed_luck`, `drop_pending_reinforcements`)
    and `BattleState::threat_forecast` (the forecast a player reads off a
    threatening enemy, with a boss's hardest-hitting active or art), all for the bots only.
  - `crates/bots` (`trpg-bots`): `BaselineBot`; the personas
    (`persona.rs`: the candidates' `order`, the scoring `Tally` and
    `Weights` with the danger the units stand in, `PersonaBot` with the
    talk rule); the battle on the runner
    (`playtest.rs`: `BattleMeasure`, `BattleEntrant`, `Targets`). Pure, like
    `core`: no files, no clock. It is dev tooling: `trpg-ui` and
    `trpg-app` never depend on it, and it never depends on them (a test in
    `xtask` checks the manifests). `personas.ron` and `targets.ron` are
    beside it, dev tooling too, not game content.
  - `crates/tools/src/playtest.rs`: the command. It loads the battle and
    the two files, plays the tries on threads with the engine's
    `play_tries` (one shared queue, the persona that thinks most first;
    `--until-sure`'s stop in `playtest/sure.rs`), judges them once with
    `judge`, and writes the report, the JSON and the history.
  - The personas' cost (ticket 0537): a persona keeps a memo of the flow
    fields to the objective's goals and the enemies' threat areas
    (`persona/memo.rs`), shared by its order and its scoring, keyed by
    everything they read, so a hit gives the score working it out again
    would. `legal_commands` lists a spell's tile casts only at the tiles
    in its range (most of a try's time before). A change to either is
    checked against the old way by the property tests beside them.
- A new bot implements the engine's `Bot<BattleState>` and gets a
  `BattleEntrant` (and a name in `Bot` in `playtest.rs`). It gets the try's
  seed for its own randomness; the same seed must give the same play.
