# Full audit, 2026-12-22

Nick asked for an audit of everything: make the game and its tooling much
faster, find every redundancy, and find what would make the game more fun
and better looking, as tickets and not as code. This is the summary; the
detail is in the tickets.

## 1. How it was run

- **Finders:** 168 read-only agents in five tracks: speed (24), the
  screens' code (26), the rules, content and tools code (28), the game's
  design, looks and sound (38), and the backlog (52). They read the code
  in full, computed combat and economy numbers from the real data, and
  looked at rendered pictures of the real game.
- **Skeptics:** a second and often a third agent re-checked the findings
  of the first four tracks. Of 1,265 verdicts, 837 confirmed,
  399 corrected the numbers or the scope, and 29 refuted a finding
  or found it covered. Most backlog findings got no skeptic: the agent that
  amended the ticket checked the claim instead.
- **Result:** 1,064 findings, many of them the same thing seen from
  several sides, became **141 new tickets** and amendments of **282 open
  ones**. Another agent reviewed each new ticket against the code.
- **Not done:** nothing was built, run or profiled for the findings,
  except pictures from `frame-png`. Speed figures come from CI logs and
  counts; the tickets say which are estimates. Findings about looks and
  fun are opinions: they are filed as questions, not as work.

## 2. Headline

- **One test wastes most of CI's test time.** It rebuilds the whole tool
  program with full optimization to read one line of help text: 490 to
  1,181 seconds on every test leg, and 892 of 899 seconds in one Windows
  run. The fix is about 80 lines (1601).
- **"100x" exists only in places.** A battle frame on the PC is already
  far under its budget. The big multiples are elsewhere: the drifting
  effects' pictures (25 MB each in memory, 0.2% of it drawn), the web
  version's start, the test above, and CI replaying bot battles that
  nothing changed.
- **The elements are the least finished system.** Damage from reactions,
  kegs and pushes changes HP with nothing on the screen saying so, the
  forecast misses some of it, and a unit can stay standing at 0 HP. These
  should be fixed before the elements reach Act 1's battles (1444).
- **The rules and the pictures are strong; what the player is told is
  weak.** Wins, new arts, arrivals and reactions often happen in silence,
  small text is hard to read at Steam Deck size, and in most
  conversations the lead looks away from the person talking.
- **The Act 1 playtest's path got longer, and one sitting can shorten it.**
  It waited on 97 open tickets before the audit and on 132 now, because
  the audit found wrong rule results and screens that would mislead the
  playtest. Three questions about what the playtest must include decide
  about 45 of them (0184).

## 3. Where to start

Small fixes with a large effect, no answer needed:

- **[1601](../../tickets/open/1601-moved-command-test-builds-nothing.md)** The slow test. First, because every other ticket's CI gets faster.
- **[1602](../../tickets/open/1602-pr-size-hook-prefilter.md)** The hook that starts `cargo` up to three times for ordinary shell commands.
- **[1650](../../tickets/open/1650-campaign-screens-cancel-panel-music-and-cursor.md)** One Cancel on the element question throws a new game away.
- **[1625](../../tickets/open/1625-reaction-deaths-fall-and-pay.md)** A unit felled by its own shot's reaction stays on the map at 0 HP.
- **[1653](../../tickets/open/1653-show-damage-and-falls-outside-a-fight.md)** Damage outside a fight (reactions, kegs, pushes) is shown.
- **[1686](../../tickets/open/1686-picture-look-parchment-portraits-and-plates.md)** The Parchment theme's unreadable text, and portraits that face each other.
- **[1633](../../tickets/open/1633-army-slots-skirmishes-side-quests.md)** Two recruits get a slot in the skirmishes and side quests.
- **[1657](../../tickets/open/1657-range-tints-and-trees-around-tile-states.md)** Trees near water stop flashing blue; ranges show over oil and ice.
- **[1683](../../tickets/open/1683-results-and-level-up-show-every-reward.md)** The results screen says what was won.
- **[1613](../../tickets/open/1613-drift-effects-small-pictures.md)** The drifting effects' 25 MB pictures, before Chapters 1 to 8 use them.
- **[1614](../../tickets/open/1614-title-answers-while-sounds-load.md)** The web title no longer freezes while the sounds load.

Questions for Nick that release the most work or change the game most:

- **[1742](../../tickets/open/1742-ask-playtest-questions-first.md)** puts the questions the playtest waits on first in his queue (0184).
- **[1726](../../tickets/open/1726-decide-act-1-tileset.md)** Which tileset Act 1 is drawn with after Chapter 1. Fourteen look tickets depend on it.
- **[1692](../../tickets/open/1692-decide-element-gaps-before-act-1-balance.md)** The gaps in the element rules, before Act 1 is balanced with them.
- **[1716](../../tickets/open/1716-decide-battle-map-readability.md)** Range colors that let the map show through.
- **[1715](../../tickets/open/1715-decide-impact-critical-and-kill.md)** How a hit, a critical and a fall look and sound.
- **[1615](../../tickets/open/1615-decide-battle-waiting.md)** Where the battle stops making the player wait.
- **[1714](../../tickets/open/1714-decide-text-size-and-fight-plates.md)** How big the words are.
- **[1702](../../tickets/open/1702-decide-difficulty-curve-and-losses.md)** Act 1's difficulty curve, which is flat today.

## 4. The new tickets

*Nick* marks a ticket that asks him something. *Playtest* marks one the
Act 1 playtest (1064) waits for.

### Speed: CI, builds, tests and sessions

| Ticket | What it gives | Marks |
| --- | --- | --- |
| [1601](../../tickets/open/1601-moved-command-test-builds-nothing.md) The moved-command test stops building trpg-tools in release: it is the longest test on every CI leg | The automatic checks on every change finish minutes sooner, because one small test no longer builds the whole game just to read a help line. |  |
| [1602](../../tickets/open/1602-pr-size-hook-prefilter.md) The pr-size hook reads the command before it starts cargo, and xtask's own checks never wait for a game build | Work sessions on your PC stop starting needless background programs, and the quick checks no longer wait behind a game build. |  |
| [1603](../../tickets/open/1603-ci-jobs-restore-tool-program.md) shuyi-checks, playdate and wasm restore the tool program's cached dependencies instead of building them cold | Three of the automatic checks each start about 2 to 3 minutes sooner, including one that runs on every pull request, even documents-only ones. |  |
| [1604](../../tickets/open/1604-local-gates-reuse-passes.md) cargo xtask gates reuses a gate that already passed on the same files, and runs the tests on nextest if that measures faster | Checks that already passed on the same files are not run again before a push, so sessions finish sooner. |  |
| [1605](../../tickets/open/1605-local-gates-no-false-failures.md) The local gates stop failing on causes outside the branch: a moved private pin and no free commit memory | Sessions stop losing 15-minute check runs to problems that have nothing to do with their change, and say when the PC is simply out of memory. |  |
| [1606](../../tickets/open/1606-mutants-test-own-module-first.md) The mutants baseline tests only the mutated crates, and a mutant's own module's tests run first | The slowest check on most pull requests gets shorter while still testing the same things, so they are ready to merge sooner. |  |
| [1607](../../tickets/open/1607-ci-test-legs-opt-level.md) Measure the CI test legs with the rules, content, bots and tools crates lightly optimized, and keep it if a leg gets shorter | An experiment that may make every pull request's checks finish sooner; it is kept only if a test leg gets about 1.5 minutes shorter or more. |  |
| [1608](../../tickets/open/1608-slow-tests-do-work-once.md) The slowest tests load, render and replay once instead of up to 106 times | The slowest tests stop repeating the same work, so checks finish a little sooner on GitHub and on your machine, with nothing tested less. |  |
| [1609](../../tickets/open/1609-mutants-shards-start-warm.md) A mutation shard builds the game once, and a push that only shifts lines keeps the mutants already caught | The slowest check on a pull request stops building the game twice and stops re-testing code that only moved, so follow-up pushes get ready for you to merge sooner. |  |
| [1610](../../tickets/open/1610-long-run-compares-the-same-moments.md) The weekly long run compares the same moments of its loop and reports its time per frame, and issue 1102 is settled | The weekly hours-long test play tells a real memory leak from chance, so the failure of December 21 is either cleared or traced to its cause. |  |
| [1611](../../tickets/open/1611-fold-workflows-skip-unchanged.md) Private land and the Playtest page skip the pushes that change nothing they build | The playtest page is up about 5 minutes sooner after a merge that brings private files, and changes to documents alone no longer rebuild it. |  |
| [1612](../../tickets/open/1612-ci-run-waits-only-for-what-it-reads.md) SonarCloud waits only for the Linux tests, and main doesn't test again a tree its PR already tested | Pull requests go green a little over a minute sooner, and a merge whose exact files were already tested isn't tested twice, which frees test machines for other pull requests. |  |

### Speed and memory: the game itself

| Ticket | What it gives | Marks |
| --- | --- | --- |
| [1613](../../tickets/open/1613-drift-effects-small-pictures.md) Drifting effects draw from their few real pixels, not 25 MB pictures | Falling leaves, snow and fireflies look exactly the same but use about 1 MB of memory each instead of 25 to 50 MB, so the web build has room to spare. |  |
| [1614](../../tickets/open/1614-title-answers-while-sounds-load.md) The title keeps drawing and takes keys while the sounds load | On the web, the title screen should answer your first key press instead of freezing (probably on black) while the sounds load; the freeze was found by reading the code, so the ticket reproduces it first. |  |
| [1615](../../tickets/open/1615-decide-battle-waiting.md) Decide: where the battle stops making the player wait | Five questions for you on cutting the waiting in battle: enemies that do nothing, skipping the enemy phase, keys pressed during banners, enemies that only walk, and which fights get the close-up. | Nick |
| [1616](../../tickets/open/1616-long-sound-loops-stream.md) Long looped sounds load when first played, not before the title | The web game downloads about 3 MB less before the title (about 1 second at 25 Mbit/s) and every version holds about 21 MB less sound in memory; nothing sounds different. |  |
| [1617](../../tickets/open/1617-web-start-timed-and-smaller.md) The web start is timed again, its wasm tried smaller, and growth warned about | Tries to make the web game's download smaller, measures how long it really takes to reach the title, and warns on any change that makes the download grow. |  |
| [1618](../../tickets/open/1618-web-page-loading-bar.md) The web page shows its download and says what went wrong, not a black screen | Web players see the title and a download bar instead of about 5 seconds of black, and a readable message if loading fails; you pick the look and OK the engine work first. | Nick |
| [1619](../../tickets/open/1619-frame-rate-of-fast-displays.md) Fast displays run at their own frame rate, with a Frame rate row in Options | On a 120 or 144 Hz screen the game moves more smoothly and answers keys sooner, and a laptop player can pick fewer frames to save battery. | Nick |
| [1620](../../tickets/open/1620-battle-screen-repeated-work.md) The battle screen stops repeating path searches and building what is hidden | Battles look the same but do less work: no hitch when you point a unit at another one, and lighter fights and enemy turns, most of all on the Playdate. |  |
| [1621](../../tickets/open/1621-playtest-replays-changed-battles.md) Playtest CI plays a battle only when what it reads changed | The bots replay only the battles a change can affect, so most of these automatic checks finish in about 7 minutes and free machines for the other checks. |  |
| [1622](../../tickets/open/1622-bench-draws-what-players-see.md) The bench draws what players see: the picture look, and the Playdate's changed rows only | The automatic speed check measures the picture look players really see, and counts only the drawing a Playdate really does, so a slowdown gets caught and false alarms stop. |  |
| [1623](../../tickets/open/1623-one-tap-one-step.md) A tap during a slow frame moves the cursor once, and a quick controller tap is never lost | When the game hitches, one tap moves the cursor one tile instead of up to four, and a very quick controller press always counts. |  |
| [1624](../../tickets/open/1624-bots-same-picks-less-work.md) The bots reach the same picks with less repeated work | Balance test runs may finish faster with exactly the same results; it measures first and keeps only the changes that save time. |  |

### Rules bugs

| Ticket | What it gives | Marks |
| --- | --- | --- |
| [1625](../../tickets/open/1625-reaction-deaths-fall-and-pay.md) A unit felled by a hit's own reaction falls properly, and the target counts as a kill | A unit burned down by its own attack's reaction really falls, and finishing an enemy with a blaze or a push pays full kill EXP; four small rule slips around Overwatch, shops and Chain Strike go too. | Playtest |
| [1626](../../tickets/open/1626-forecast-art-strike-reactions.md) The forecast counts and shows element reactions for Line Pierce and the area arts | Before you commit to Line Pierce or an area art, the panel shows the right damage and the element reaction for every unit it strikes, so there are no surprise kills. | Playtest |
| [1627](../../tickets/open/1627-ai-odds-match-the-combat.md) The enemy AI's attack odds count reactions, Deflect and Disarm as the combat does | Enemies judge their attacks by what really happens, element boosts included, so Act 1's balance runs measure the real game. |  |
| [1628](../../tickets/open/1628-roots-charged-tiles-and-lasting-effects.md) Rooted, charged, burnt and disarmed hold in every case the rules name | Freezing, charged tiles, burned houses and Disarm do what the rules and the forecast say every time, so the Act 1 playtest judges the real rules. | Playtest |
| [1629](../../tickets/open/1629-campaign-random-seed.md) Each new campaign gets its own seed for random skirmishes and delve floors | Every new game gets its own random skirmishes and delve floors, instead of the same ones for every player. | Playtest |
| [1630](../../tickets/open/1630-ai-routes-and-hazards.md) Enemies route around kegs and downed units and don't step into a lit keg's blast | Enemies walk around powder kegs and downed units instead of freezing in front of them, and stop stepping into blasts or onto tiles that would kill them. |  |
| [1631](../../tickets/open/1631-decide-element-reaction-gaps.md) Decide: EXP for bystanders felled by a reaction, an action broken by an Overwatch push, and guards beside a lit keg | You settle three gaps in the element rules: what a blaze that fells several enemies pays, whether an enemy shoved out of reach still gets to attack, and whether a guard steps away from a lit keg. | Nick |
| [1632](../../tickets/open/1632-delve-refill-and-lost-rewards.md) A delve party can be refilled at a Way Out floor, and its level-ups and lair rewards aren't dropped | In dungeon delves, a party that lost units can be filled up again at a rest floor, level-ups earned on arrival can be shown, and a hand-made last battle can't silently lose its rewards. |  |

### Bugs in tools, bots, content loading

| Ticket | What it gives | Marks |
| --- | --- | --- |
| [1633](../../tickets/open/1633-army-slots-skirmishes-side-quests.md) Every army member has a slot in Act 1's random skirmishes and side quests | The two army members now left out of Act 1's random skirmishes and side quests can fight and train there, and their already written lines play. |  |
| [1634](../../tickets/open/1634-bots-item-limit-evacuate-and-reference-army.md) The bots know their item limit, weigh Evacuate, and shop at the right chapter | The playtest bots stop making some Act 1 battles look harder or easier than they are, so battles aren't retuned for the wrong reason. |  |
| [1635](../../tickets/open/1635-skirmish-scenes-place-and-joins-check.md) World-map battles' scenes play over their battle map, and joins and deaths are checked where they play | Nine Chapter 4 and 5 conversations that now play on black get their place behind them, and a scene can no longer silently fail to add or remove someone from the army. |  |
| [1636](../../tickets/open/1636-burning-woods-preview-and-steady-trees.md) Fire on Chapter 1's woods: the burning preview shows over the trees, and the other trees stay put | When you aim Fire at the woods you see which tiles will burn, and burning one tile no longer makes other trees jump around. |  |
| [1637](../../tickets/open/1637-dev-tool-fixes-number-checks-pins-and-rebuilds.md) Dev tools: number checks see big PRs whole, the engine-pin issue stays complete and under the size limit, and two smaller fixes | Nothing changes in the game: ticket numbers stop clashing when a pull request is very big, engine updates list everything they bring, and some needless rebuilds go away. |  |
| [1638](../../tickets/open/1638-bots-weigh-tile-reactions.md) The bots weigh tile casts and kegs, and the report counts reaction damage | The test bots use elements on tiles and keep away from lit kegs, so Act 1's difficulty is measured against players who use the element system. |  |
| [1639](../../tickets/open/1639-writer-tools-approved-commit-draft-in-place-and-preview.md) Writer's tools: the import takes only the approved commit, a draft replaces its chapter, and the preview opens a bare file name | The writer's changes come in exactly as you approved them, and a rewritten chapter checks cleanly instead of showing a false error for every scene. |  |
| [1640](../../tickets/open/1640-voice-generate-checks-retakes-and-saves.md) Voice tool: catch a dropped 'not', make real retakes, and keep finished clips when a line fails | Voice clips that say the opposite of the line are caught, a bad clip can really be made again, and one failed line no longer throws away the finished ones. Do it before the voices of chapters 2 to 8 are made. |  |
| [1641](../../tickets/open/1641-loader-refuses-unwinnable-battles-delves-and-places.md) The loader refuses battles won at once, delve floors that can't be built and map places that never open | Mistakes in new battles, delves and world maps are reported when the files load instead of turning up while someone plays. Nothing in today's game is affected. |  |
| [1642](../../tickets/open/1642-one-path-for-tile-casts.md) Casting on a tile goes through the element table alone: the spells' own terrain_effect goes | Nothing changes on screen. Fire and Frost cast on a tile follow one rule table instead of two, so a change to burning is made in one place. |  |
| [1643](../../tickets/open/1643-debuffs-show-text-and-down-arrow.md) Disarmed, marked, off-balance and rooted units show what is wrong with them, and a down arrow | A unit that is disarmed, marked, off balance or frozen in place shows the down arrow of a penalty, and its info screen says what the effect does. Today it shows a bonus arrow and an empty line. |  |

### Code to delete or merge

| Ticket | What it gives | Marks |
| --- | --- | --- |
| [1644](../../tickets/open/1644-engine-pin-changes-noticed.md) The engine watcher reads all the engine's public crates again, and the web package check stops copying the engine's file list | When the engine gains something useful, the game's update check asks about it again. A missing file in the web build shows on the pull request instead of at release. |  |
| [1645](../../tickets/open/1645-core-property-tests.md) Core's random play covers elements, kegs, stances, saves and rewinds, and holds the forecast to its word | Random test battles start using elements, kegs, stances, saves and rewinds, so wrong battle results and wrong forecasts are caught before you play. |  |
| [1646](../../tickets/open/1646-split-core-battle-rs.md) Move the event, error and command types and the shop out of core's 4,346-line battle.rs | Nothing changes in the game; the biggest rules file is split up so later battle tickets are quicker and safer to build. |  |
| [1647](../../tickets/open/1647-next-id-from-shuyi-crew.md) Ticket and ADR numbers are reserved through Shuyi Crew, so two sessions can't take the same one | Two sessions working at once can no longer take the same ticket number, so no more renumbering before you merge. |  |
| [1648](../../tickets/open/1648-one-game-tables.md) A battle holds one GameTables, and test battles and units come from shared fixtures | Nothing changes on screen. New battle content, such as the big beasts, takes a few edits to plug in instead of about thirty, so it is quicker and less error-prone to build. |  |
| [1649](../../tickets/open/1649-delete-unused-code.md) Delete code the game never calls, and the bots' finished migration tests | Nothing changes on screen. Leftover code that the game never runs goes away, so later work is not slowed or misled by it. |  |
| [1650](../../tickets/open/1650-campaign-screens-cancel-panel-music-and-cursor.md) Campaign screens: Cancel on the element question keeps the new game, and the world map's panel, music, town list and Preparations' cursor are right | Pressing Cancel on the first battle's element question no longer throws away the new game, and five small faults on the world map and in Preparations go away (text out of its box, music going silent, shops closing the town, lists with nothing highlighted). | Playtest |
| [1651](../../tickets/open/1651-enemy-action-effects-wait-for-the-walk-and-the-fight.md) The map changes when the enemy gets there: hold an action's effects, burnt houses and heal numbers until its walk and fight are shown | Houses burn, hits flash and heal numbers show when the unit actually gets there or its fight ends, not before it has moved. |  |

### Bugs on screen

| Ticket | What it gives | Marks |
| --- | --- | --- |
| [1652](../../tickets/open/1652-world-map-save-continues-into-next-chapter.md) A world-map save from the end of the content goes on when the next chapter ships | A save made after the last chapter built so far carries on into the next chapter once you release it, instead of being stuck on the map. |  |
| [1653](../../tickets/open/1653-show-damage-and-falls-outside-a-fight.md) Show damage and falls that happen outside a fight: reactions, charged tiles, shoves, collisions and keg blasts | When a shove, an exploding keg or an element reaction hurts or fells someone, you see the number, the explosion and the unit fading, instead of HP dropping or units vanishing with no explanation. |  |
| [1654](../../tickets/open/1654-tile-cast-preview-says-who-is-hurt.md) Aiming a tile cast or a kick shows who it would hurt, the caster included: keg blast, blaze and shock | Before you cast on a tile or kick a keg, the game shows who will be hurt and by how much, your own units included, and where the keg will stop. |  |
| [1655](../../tickets/open/1655-rewind-map-and-dark-floors-from-one-scene-function.md) The rewind map shows tile states, goals and downed units, and dark floors never show unseen enemies | The rewind picture matches the real battle map (puddles, oil, goal tiles, downed units), and dark floors stop giving away enemies you can't see. |  |
| [1656](../../tickets/open/1656-lessons-and-tips-never-stick.md) Lessons and tips: no lesson holds the turn on something the player can't do, and Reset tips works in a battle | A lesson can no longer block End turn over a key you cleared or a unit you can't fight, Reset tips works mid-battle, and a tip you put away never hides the cursor. |  |
| [1657](../../tickets/open/1657-range-tints-and-trees-around-tile-states.md) Tile states on the map: trees near a puddle stop flashing blue, and ranges show over oil, ice and water | You can see whether an oily, icy or wet tile is in move or attack range, and trees beside a puddle stop flashing pale blue. |  |
| [1658](../../tickets/open/1658-dialogue-screen-portraits-auto-advance-and-ambience.md) The dialogue screen: portrait frames with no gap, and auto-advance and sound beds that behave under a question or a scene | Portraits sit whole and centered in their frames at the default window size, the log's help can be read, auto-advance no longer drops voiced lines, and background sound stops when it should. |  |
| [1659](../../tickets/open/1659-decide-title-from-the-map-and-load-game-with-no-saves.md) Decide: how the player leaves the world map for the title, and whether Load Game opens with no saves so that a file can be imported | Two questions for you: how a player gets from the world map back to the title without starting a battle, and whether Load Game opens on a fresh install so a demo save can be brought in. | Nick |
| [1660](../../tickets/open/1660-fight-playback-right-fall-hp-names-and-footsteps.md) Fight playback: the right unit falls, plates start at the real HP, a retreating boss retreats, and footsteps play once | Fights with several exchanges show the right unit falling, the right HP and the right attack name; a boss who gets away is said to retreat; and footsteps no longer play twice or go missing. |  |
| [1661](../../tickets/open/1661-battle-cursor-and-camera-return.md) The battle's cursor and camera come back right after a canceled heal, a deciding enemy blow and a rewind | Confirm works again right after you cancel a heal, the camera no longer jumps just before the blow that ends a battle, and after a rewind your view comes back to where you were. |  |
| [1662](../../tickets/open/1662-battle-menus-forecast-notes-and-unit-info.md) Battle panels: Equip opens on a spent spell, the forecast's notes match the strike, and Unit info stops hiding effects | A mage whose equipped spell has run out can switch to another one and strike back, the forecast says why a hit is effective (and no longer says "0 to 0"), unit info shows the newest effect, and a unit barely alive still shows a sliver of HP. |  |
| [1663](../../tickets/open/1663-map-sprites-show-the-chosen-lead.md) Map shots and conversation openings show the lead the player chose, not always the default one | If your save has the female lead, the title's intro shows her walking on the map too, not the male lead between shots of her portrait. |  |
| [1664](../../tickets/open/1664-suspend-and-import-tell-the-truth.md) Suspend warns before it replaces another battle and is checked before it is deleted, and Import and Export answer truthfully | The game warns you before a new suspend replaces an older suspended battle, tells you if an update changed a suspended battle instead of quietly loading a different one, and shows the real result of an import or export. |  |
| [1665](../../tickets/open/1665-world-map-find-skips-won-battles.md) World map: Find goes to the next battle, not one already won | On the world map, Find jumps to the next battle you can fight instead of staying on the one you just won. |  |
| [1666](../../tickets/open/1666-decide-element-and-keg-sounds.md) Decide: the sounds of water, lightning, wind and oil, of element reactions, and of a keg | You pick by ear what the four newer elements, element reactions and powder kegs sound like; today their casts, reactions and kegs are silent. | Nick |

### Screens: clean-up

| Ticket | What it gives | Marks |
| --- | --- | --- |
| [1667](../../tickets/open/1667-remove-fight-box.md) Remove the old fight box: with combat animations off it only shows by accident | With combat animations off, the old fight window no longer flashes for a frame after enemy fights or sits behind a story line, and about 200 lines of old code go. |  |
| [1668](../../tickets/open/1668-settings-one-nested-record.md) The game's settings are saved as one nested record, before the first public build | One damaged or outdated option no longer resets all your settings (language, volumes and the rest), and adding a new option gets quicker. |  |
| [1669](../../tickets/open/1669-battle-refused-commands-and-random-play.md) A refused command is reported and can't freeze the enemy's turn, and random key presses test the battle's controls | If the enemy ever picks an illegal move, the battle carries on instead of freezing for good, and random key presses now look for bugs in the battle's menus. |  |
| [1670](../../tickets/open/1670-ui-tests-drop-copies-and-close-gaps.md) UI tests: delete the copies and duplicate snapshots, and make three checks catch what they claim | Nothing changes in the game: about 800 lines of duplicate tests go, and three checks that could miss mistakes now catch them. |  |

### Game design and play

| Ticket | What it gives | Marks |
| --- | --- | --- |
| [1681](../../tickets/open/1681-act-1-bosses-and-elements-match-the-design.md) Chapters 1 to 4: bosses use their signature moves, the lead is offered only the chapter's elements, and one track is as loud as the rest | The bosses of Chapters 2 to 4 fight with the moves they were designed around, the first element question offers only that chapter's elements, and Chapter 2's battle music stops being much louder than the rest. |  |
| [1682](../../tickets/open/1682-reaction-damage-in-forecast-and-ai-score.md) A tile reaction's damage counts in the forecast's HP and in the enemy AI's score, its own side included | The forecast shows the kill when burning oil or a shock would finish someone, and enemies stop shocking their own friends for free. |  |
| [1683](../../tickets/open/1683-results-and-level-up-show-every-reward.md) After a battle the player sees and hears everything won: items, house rewards, recruits, weapon ranks and level-ups | After a win you see every item, house reward and recruit you got, hear the level-ups, and are told when a weapon rank teaches a new art and what it does. | Playtest |
| [1684](../../tickets/open/1684-battle-map-goes-to-the-action-arrivals-and-rewind.md) The battle map goes to what happened: reinforcements arriving, the enemy that just attacked, and the action picked in Rewind | You see reinforcements the moment they arrive, the cursor ends on the enemy that just attacked, and Rewind opens on your own last action, shows it on the map and never spends a charge for nothing. | Playtest |
| [1685](../../tickets/open/1685-first-hour-screens-and-battle-words.md) First hour: the lead screen finishes with Confirm, the guide's box lesson ticks at the right press, and battle texts are true and whole | A new player can press Enter straight through the name screen, Vix's hide-my-box lesson works as she says, and skill and battle texts are no longer cut off or wrong. | Playtest |
| [1686](../../tickets/open/1686-picture-look-parchment-portraits-and-plates.md) Picture look: Parchment text is readable, talking portraits face each other, and world map title plates cover nothing | The Parchment color theme becomes readable, characters look at each other when they talk, and the world map's list titles are no longer half covered. |  |
| [1687](../../tickets/open/1687-dev-builds-read-files-from-disk.md) Development builds read the game's files, and the bought art when asked, from disk instead of rebuilding | Changing a number, map or color shows up in test pictures without a rebuild, and those pictures can show the real bought art. |  |
| [1688](../../tickets/open/1688-frame-png-sheets-play-once.md) frame-png plays the game once for a sheet, not once per frame, and decodes the pictures once | Checking an animation frame by frame should take seconds instead of most of a minute (an estimate), so look and motion work goes faster. |  |
| [1689](../../tickets/open/1689-autobalance-armies-once-and-optimized.md) Autobalance builds a battle's armies once per setting and always runs the bots optimized | The bots' automatic battle balancing stops running in slow mode by accident, and later chapters should balance about twice as fast (an estimate). |  |
| [1690](../../tickets/open/1690-picture-look-snapshot-per-screen.md) Every screen has one snapshot in the picture look, the look the game ships | A wrong frame, icon or cursor picture on any screen is caught by a test before you see it, in the look the game ships. |  |
| [1691](../../tickets/open/1691-watch-build-reloads-look-data.md) The watch build reloads every look table while the game runs, with the battle's feel numbers in a data file | In a tuning session, lights, effects, screen text and how hard a hit shakes or flashes change while the game runs, without a restart or rebuild. |  |
| [1692](../../tickets/open/1692-decide-element-gaps-before-act-1-balance.md) Decide: the gaps in the element rules before Act 1 is balanced: a boss's own element, Water on Oil, the healer's Water, and enemies who use the ground | Four choices about how elements work in battle, asked before Act 1 is balanced, so that it is balanced only once. | Nick |
| [1693](../../tickets/open/1693-chapter-1-back-in-its-bands.md) Chapter 1 back in its bands after the boss began to halve the party's fire | The first battle, now harder than your own targets, goes back to the difficulty you chose. | Playtest |
| [1694](../../tickets/open/1694-decide-enemy-orders-and-temperaments.md) Decide: which enemies hold and which come, what wakes them, and whether each army fights in its own way | Three choices about how waiting enemies show it, what makes them come at you, and whether each army fights differently. | Nick |
| [1695](../../tickets/open/1695-decide-mage-and-archer-balance.md) Decide: what holds an attack spell back, what the archer's hits are worth, and what a cast at nobody pays | You choose how to stop the mage snowballing, how to make Aske's hits matter, and whether casting at nothing still earns full EXP. | Nick |
| [1696](../../tickets/open/1696-decide-shop-shows-who-can-use-it.md) Decide: the shop shows who can use an item and what it changes, offers to equip it, and repairs everything at once | You choose how the shop shows who can use an item and whether it helps them, whether you can equip it on the spot, and whether one press repairs everything. | Nick |
| [1697](../../tickets/open/1697-decide-how-act-1-bosses-fight.md) Decide: how Act 1's bosses fight, how long they stand, and how the moment looks | In the bots' wins, bosses often fall in a single turn; you choose how long they last, what changes at half health, what makes each one different, and how the fight looks. | Nick |
| [1698](../../tickets/open/1698-matchup-table-and-pace-report.md) Balance numbers in one command: a matchup table from the real forecast, and the playtest report's enemies and pace | One command shows who hits whom for how much in any battle, and the bots' report says which enemies never fight and how slow a battle is, so balance questions come to you with real numbers. |  |
| [1699](../../tickets/open/1699-decide-brace-inspire-and-pushes.md) Decide: what a unit with no good attack can do: Brace, Inspire, shoving an ally, and a Heavy Blow that knocks back | You choose how to make the Guard's Brace and the lead's Inspire worth a turn, and whether units can shove allies or knock enemies back. | Nick |
| [1700](../../tickets/open/1700-decide-what-gold-buys.md) Decide: what gold buys: one special per town, the Elixir, and the three accessories | You choose what makes each town's shop worth a visit, what an Elixir is for in Act 1, and whether the rings and the charm get better balanced. | Nick |
| [1701](../../tickets/open/1701-unit-info-shows-class-progress.md) Unit info shows the class level, the points to the next one, and the next thing the class teaches | Press the Unit info key on one of your units and see how far it is in its class and what the class will teach it next, once you have picked where that goes from a picture. | Nick |
| [1702](../../tickets/open/1702-decide-difficulty-curve-and-losses.md) Decide: Act 1's difficulty curve, and what helps an army that lost units or left some behind | You choose how hard each Act 1 chapter should be, how many rewinds each gives, and what a player gets after losing units or leaving some behind in levels, before the battles are retuned. | Nick |
| [1703](../../tickets/open/1703-decide-delve-floor-rules.md) Decide: what a delve asks of the player: finding the hole, enemies in the dark, using what you find, and why go deeper | You choose whether players must search for the way down, what enemies do in the dark, whether finds can be used on the way, and what makes deeper floors worth it, before the delve screens are built. | Nick |
| [1704](../../tickets/open/1704-decide-beast-phase.md) Decide: the beast's phase: how many blows, what breaking the glowing part does, and what changes when it is badly hurt | You choose how much a legendary beast does on its turn, what you gain by breaking the glowing part in time, and whether the fight changes near the end, before the beast fight is built. | Nick |
| [1705](../../tickets/open/1705-decide-beast-pictures.md) Decide: the beasts' pictures (drawn animation or a large still), how a broken part looks, and the moment of a break and a fall | You choose, from moving mockups with sound, what a legendary beast looks like, how a broken part shows, and what you see and hear when a part breaks and when the beast falls. | Nick |
| [1706](../../tickets/open/1706-bots-measure-the-real-army.md) The bots play the random-skirmish pool at its real levels and army, and carry the chests players open | The bots test random skirmishes with the army and enemy levels players really meet, so the next balance pass on Act 1 works from true numbers. |  |
| [1707](../../tickets/open/1707-decide-beast-trial-fight.md) Decide: does the beast fight feel right? One tuned lair Nick plays from a debug build | You play one tuned beast fight early and say whether its length, its breakable parts and its turn feel right, before the first real beast is built around it. | Nick |
| [1708](../../tickets/open/1708-decide-random-skirmish-variety.md) Decide: random skirmishes: how often they come, what makes each one different, and who you bring | After you play Act 1, you choose how often training fights appear, whether each place has its own foes and goals, and whether you pick a small team for them. | Nick |
| [1709](../../tickets/open/1709-decide-supports-and-camp.md) Decide: supports and camp: how fast bonds grow, how the player sees them, what camp looks like and what it remembers | Bonds take as long to grow as you asked, and you choose how the player sees them grow, what camp looks like, and how the army remembers its dead and its deeds. | Nick |
| [1710](../../tickets/open/1710-decide-world-map-after-a-win.md) Decide: the world map shows what changed, says what a skirmish holds, walks the army, and lets you turn back | You choose how the map shows what a win opened, what it says about a fight before you go, how the army walks, and whether a player who isn't ready can turn back. | Nick |
| [1711](../../tickets/open/1711-decide-act-1-side-battles.md) Decide: one idea of its own for Act 1's side battles: a three-way fight, loot on the map, people to help | You pick what makes each small side battle different: a real three-way fight at Millhaven Road, loot lying on the map at the cove, a runner on the Salt Road, and people on your side to protect or fight beside. The four side battles still to be made wait for your answer. | Nick |
| [1712](../../tickets/open/1712-decide-daily-battle.md) Decide: the daily battle: one small fight a day, the same for everyone, with no server | After the Act 1 playtest and the run mode decision, you say whether you still want a short daily fight that is the same for everyone, and if so where it comes from, whose army fights, how many tries, and what the result shows. | Nick |
| [1713](../../tickets/open/1713-decide-lent-units.md) Decide: lent units: a borrowed fighter in one seat of a skirmish or delve | After the Act 1 playtest, you decide how borrowing works: a friend's hero, your own from another save, or a hired soldier, where it may fight, what happens when it falls, and what it costs. | Nick |
| [1714](../../tickets/open/1714-decide-text-size-and-fight-plates.md) Decide: how big the words are in menus and on the fight's name-and-HP plates, and where a speaker's name goes | You pick how big the text is in menus and in fights, how the fight's name-and-HP plates look, and whether a speaker's name still shows twice in conversations. | Nick |
| [1715](../../tickets/open/1715-decide-impact-critical-and-kill.md) Decide: how a hit lands, a critical announces itself, and a fighter falls, in picture and sound | You pick from clips with sound how hits, critical hits and deaths feel, and what the music does during an ally's last words. | Nick |
| [1716](../../tickets/open/1716-decide-battle-map-readability.md) Decide: ranges, the danger zone, HP bars and threat arrows that leave the battle map readable | You pick how move and attack ranges, the danger zone, HP bars and threat arrows look, so that trees, houses and faces stay visible under them. | Nick |
| [1717](../../tickets/open/1717-decide-swings-spells-and-arts.md) Decide: what weapon swings, spells and Combat Arts look like in the fight | You pick, from moving clips of real fights, how a sword, spear and axe swing, how each element's spell flies and lands, how strong a Combat Art looks, and whether your own unit's art shows its name. | Nick |
| [1718](../../tickets/open/1718-decide-battle-moments-without-a-sign.md) Decide: how the battle shows arrivals, chests and saved houses, buffs, a new party member, and the turns left | Three short rounds on moments the battle passes over with little or no sign: reinforcements, chests and houses, buffs, someone joining, the turns left, and a reminder that Rewind can bring back a fallen unit. | Nick |
| [1719](../../tickets/open/1719-decide-conversation-places-and-cast.md) Decide: who is on the place while a conversation plays, and how Chapter 1's story places look and are lit | You choose whether the characters stand and act behind the portraits, whether the yard and the study get the battle map's look, and whether their fire and candle light the ground. No dialogue is written. | Nick |
| [1720](../../tickets/open/1720-readable-dim-text-and-item-icons.md) The picture look's dim text is readable on every window, and item icons show in unit info, Loadouts and the Pack | The small gray words in windows and narration become easy to read, the title's help line no longer gets lost on the picture, and weapon and item icons show on the screens still missing them. | Nick |
| [1721](../../tickets/open/1721-decide-combat-and-step-sounds.md) Decide: fresher hits, arts you can hear, hits with combat animations off, and footsteps that match the ground | You pick by ear how hits vary, whether arts get their own sound, what a fight sounds like with animations off, and how footsteps match the ground. | Nick |
| [1722](../../tickets/open/1722-lamps-and-fires-keep-their-light.md) Lamps and fires keep their own light on dusk, dawn and night maps | Lamps, candles, campfires and burning woods stay bright on dusk, dawn and night maps instead of turning a dull gray. |  |
| [1723](../../tickets/open/1723-battle-readouts-name-elements-and-counters.md) Battle readouts: the tile's element state, a unit's mark, each spell's numbers, and the rewind list's counterattacks | The battle screen tells you in words what oily, steaming or charged ground does, which element a unit is marked with, what an enemy's spells can do, and how much a counterattack hurt, and the HP bar no longer covers the text around it. | Playtest |
| [1724](../../tickets/open/1724-decide-forecast-reasons-and-timing.md) Decide: when the forecast shows, and whether it says why the numbers are what they are | You choose whether the attack forecast explains its numbers (forest, aura, speed), whether it shows as soon as you point at an enemy, and what the side panel shows while you move a unit. | Nick |
| [1725](../../tickets/open/1725-decide-first-hour-teaching.md) Decide: the first hour: the element question, the first attack, and how a battle and Preparations introduce themselves | You choose how a new player's first hour goes: whether Chapter 1 asks for an element, how soon the first attack comes, whether a battle opens by showing its target, and how Preparations and the burning houses are explained. | Nick |
| [1726](../../tickets/open/1726-decide-act-1-tileset.md) Decide: which tileset Act 1's battles after Chapter 1 are drawn with | You pick, from pictures of your own maps, which tiles Chapters 2 to 5 and their side battles use, so the look doesn't drop after Chapter 1. The drifting-effects questions for Chapters 2 to 5 now wait for this answer. | Nick |
| [1727](../../tickets/open/1727-decide-preparations-map-and-stats.md) Decide: Preparations shows the battlefield, lets units swap starting places, and shows stats while choosing gear | You decide whether players can look over the map and move their units before a fight, and see what a weapon or armor changes before they put it on. | Nick |
| [1728](../../tickets/open/1728-decide-explaining-stats-and-skill-text.md) Decide: where a player looks up a stat or short word, and how skills and arts describe themselves | You decide how a new player finds out what words like Dex or AS mean, and how skills and arts say what they do and for how long. | Nick |
| [1729](../../tickets/open/1729-decide-color-blind-friendly-sides-and-tiles.md) Decide: colors and marks for color-blind players (enemy outlines, attack tiles) | You choose how color-blind players tell enemies and attack tiles apart, from real frames shown in normal and simulated color-blind vision. | Nick |
| [1730](../../tickets/open/1730-decide-story-length-between-fights-and-recap.md) Decide: how long the story may talk between two fights, and a short 'story so far' | You set how much talk may come between two fights, so the hired writer knows before Chapter 2, and choose whether returning players get a short recap. | Nick |

### Process and launch

| Ticket | What it gives | Marks |
| --- | --- | --- |
| [1741](../../tickets/open/1741-bought-art-tests-on-prs.md) A PR that changes the bought art or its credits runs the bought-art tests | Your web playtest page stops going stale for a day or more: a missing art credit or a broken bought-art file is caught before you merge, not after. |  |
| [1742](../../tickets/open/1742-ask-playtest-questions-first.md) The ask-nick skill and Nick's queue offer the questions the Act 1 playtest waits on first | Sessions bring you the questions that hold up the Act 1 playtest first, each option saying how big the job is and whether the playtest waits longer. |  |
| [1743](../../tickets/open/1743-debug-play-recorder.md) Debug builds keep every battle played, and the F2 menu exports the records | Your one play-through of Act 1 is recorded battle by battle, so the bots can later be compared with how you really play without asking you to play again. | Playtest |
| [1744](../../tickets/open/1744-campaign-runner.md) The bots can play a campaign: chapters in a row, saving and loading at every node | Bots play the finished chapters back to back with the same army, so dead ends and broken saves are found now instead of during your Act 1 playtest. |  |
| [1745](../../tickets/open/1745-prove-how-game-footage-is-captured.md) Prove how the game's footage is captured: one 5-second shot with sound, before the trailer and the clips | One short, sharp video of the game with its sound, plus written steps to make more, so the trailer and the social clips don't stall on how to record them. |  |
| [1746](../../tickets/open/1746-playdate-preparations-one-bit.md) Playdate: Preparations in one bit, every tab with its shop and the lead's element | On the Playdate, the screen before each battle fits the small display, so you can change gear, fill the pack, shop and pick the lead's element instead of seeing it cut off. | Playtest |
| [1747](../../tickets/open/1747-playtest-workflow-on-the-engine-and-old-command-goes.md) The playtest workflow runs the engine's command, and the game's old playtest command goes | The bots' balance runs keep the same results and verdicts, but use the engine's shared command, so about 2,700 lines of the game's own copy can be deleted. |  |
| [1748](../../tickets/open/1748-disenchanting-and-the-trade-shop-at-the-blacksmith.md) Disenchanting and the trade shop at the blacksmith | In town, the blacksmith can move a forged weapon's traits onto a better weapon, and sells parts of beasts you have already slain for the special material. |  |
| [1749](../../tickets/open/1749-act1-battles-name-their-elements.md) Every built Act 1 battle names its chapter's elements, so the lead's first pick follows the ramp | The first element question offers only Fire, Water and Oil, and each later battle offers just the elements you planned for it, instead of all six from the start. |  |
| [1750](../../tickets/open/1750-chapters-6-7-faces-and-art.md) Chapters 6 and 7 art: Oriel's, Crane's and the undercroft warden's faces, and Oriel's and the warden's combat pictures | Three characters of Chapters 6 and 7 stop talking with an empty portrait frame; you build their three faces in the generator from a parts list, in the same sitting as the others. | Nick, Playtest |
| [1751](../../tickets/open/1751-decide-keg-countdown-and-weapon-notices.md) Decide: how the battle shows a lit keg's countdown, and that a weapon broke | You choose how players see how long a lit powder keg has left, how a lit keg looks, and how they learn that a weapon just broke; today the game shows none of it when it happens. | Nick |
| [1752](../../tickets/open/1752-roadmap-only-open-work.md) The ROADMAP holds only what is open, and its history moves to one file | The roadmap shrinks from 841 lines to about 150 that list only work still to do, so you and every session see what stands before the Act 1 playtest; the old text is kept in one history file. |  |
| [1753](../../tickets/open/1753-docs-match-the-game.md) The README, GDD and design docs match the built game, and a full ticket block has a rule | The README and the game design document describe the game as it is built today, and new tickets get a number again when their block is full. |  |
| [1754](../../tickets/open/1754-amended-adrs-say-so.md) An amended ADR says so in its own status line, and the ticket lint warns when it doesn't | Old technical decisions say when a later one changed them, so sessions stop following outdated instructions. |  |
| [1755](../../tickets/open/1755-repo-and-ci-hardening.md) Repository hardening: scanning settings, CI's public output, the SDK download | Turns on GitHub's free secret scanning, keeps the private script and maps out of the public test logs and downloads, and checks the Playdate kit before it is used. It needs a few minutes of your clicks. | Nick |
| [1756](../../tickets/open/1756-credit-missing-artists.md) The credits screen names every artist of the packs the game ships | Adds Inazuma, whose battle pictures are in the game but who is missing from the credits, plus the other makers of the Chinese font and the maker of the face generator. |  |
| [1757](../../tickets/open/1757-decide-store-page-hook.md) Decide: which moment of its own leads the Steam page, and whether the page waits for it | You pick, from short looping mockups, the one eye-catching moment the Steam page opens on, and whether the page waits until it is built. | Nick |
| [1758](../../tickets/open/1758-decide-player-contact-and-buyer-terms.md) Decide: where a player reports a bug or asks for help, and what the packaged text says a buyer may do | Players who hit a crash learn where to send the report, and the text in the download says plainly that a buyer may play the game. | Nick |
| [1759](../../tickets/open/1759-decide-fight-backdrops-by-place.md) Decide: which owned sky and ground each outdoor battle's fights are drawn in front of | Fights in different battles can look like different places, using background pictures you already own, and dawn fights stop showing a grayed noon sky. | Nick |
| [1760](../../tickets/open/1760-store-shots-from-recorded-wins.md) frame-png takes store shots from the recorded wins, with no debug hint in the picture | Trailer, clip and store pictures can be taken from any moment of the recorded battle wins, without the debug label in the corner. |  |
| [1761](../../tickets/open/1761-bench-portrait-stand-ins-64-pixels.md) The Playdate bench draws a portrait of the real size: the public stand-in portraits become 64 x 64 | The Playdate speed check tests a portrait of the size the game really uses, so nobody spends time fixing a slowdown that players never see. Nothing changes in play. |  |

## 5. Work that needs an engine change

Nothing was filed in the engine's repository: each needs Nick's OK first
(the `engine-change` skill). The tickets say what can be done without it.

- [1614](../../tickets/open/1614-title-answers-while-sounds-load.md): The sound player loads its bank in the background while the app keeps stepping, drawing and reading input: browser checks run together, decoding is spread over frames (long files in parts), each file is loaded once, and there is a stated rule for a cue asked for before its file is ready. Nick's OK first.
- [1616](../../tickets/open/1616-long-sound-loops-stream.md): A looped sound cue that streams from a folder beside the game, opened when first played, with the same handle, group, volume, ducking, pause, fade and gapless loop as a decoded one (Nick's OK first).
- [1618](../../tickets/open/1618-web-page-loading-bar.md): engine#3052, already filed: the web page's download progress bar and readable errors, worked now instead of after the engine's MVP (Nick's OK first); looks B and C each need a small extra option.
- [1619](../../tickets/open/1619-frame-rate-of-fast-displays.md): Only if Nick says yes to question 2: amend open engine ticket 3345 so its Rest setting gets a second, optional rate for a game with no input whose picture still animates. The ticket's own work needs no engine change.
- [1623](../../tickets/open/1623-one-tap-one-step.md): A held input's repeat doesn't count the time of the frame its press arrived in, and the native controller reader keeps a press that begins and ends between two reads (Nick's OK first).
- [1705](../../tickets/open/1705-decide-beast-pictures.md): Possibly, for the build ticket that follows and only with Nick's OK first: one sprite drawn over several grid tiles, with a mask to dim and outline part of it.
- [1712](../../tickets/open/1712-decide-daily-battle.md): Only if he says yes: the platform's calendar date, readable by a screen, settable in the headless harness, absent on a device that has none (Nick's OK first)
- [1714](../../tickets/open/1714-decide-text-size-and-fight-plates.md): The engine's ready-made screens (Options, key bindings) drawn in a font size the game picks, and the text box's name plate on either side (only for some answers)
- [1715](../../tickets/open/1715-decide-impact-critical-and-kill.md): Pausing a music track and resuming it from the same place, or lowering the music for a while (only if the music answer changes)
- [1716](../../tickets/open/1716-decide-battle-map-readability.md): A range look that recolors a tile's picture while keeping its light and dark, and letting a game pick where a threat arrow starts and ends (only for some answers)
- [1719](../../tickets/open/1719-decide-conversation-places-and-cast.md): Only for the light: the light per tile of engine#3286, already approved, which arrives through ticket 1458. Nothing new to ask for.
- [1745](../../tickets/open/1745-prove-how-game-footage-is-captured.md): Only if joining short captures and mixing the sound by script isn't good enough (Nick's OK first): a headless run writes its frames as a stream with flat memory, and its mixed sound as a WAV.
- [1747](../../tickets/open/1747-playtest-workflow-on-the-engine-and-old-command-goes.md): Needs engine#3447 (shuyi playtest --merge: join the reports of one stage's run split into seed ranges) in the pin. The deletion half also waits for a shared queue in the engine's thread pool (threads take the next item, answers stay in order) if Nick says yes to it in 1207.

## 6. Amended tickets

Corrected facts, blockers, steps or scope, each with an "Amended
2026-12-22" line. Where a ticket looks finished or doubled, the line
proposes closing or merging it; none was closed. One amendment is held
back: 0766 is being worked in draft PR #696, whose branch conflicts with
`main` in five files and should be landed or split first.

0028, 0031, 0042, 0046, 0047, 0048, 0049, 0050, 0052, 0053, 0054, 0059, 0060, 0063, 0064, 0065, 0072, 0074, 0077, 0079, 0082, 0084, 0086, 0089, 0090, 0091, 0092, 0093, 0094, 0095, 0098, 0134, 0141, 0142, 0143, 0146, 0147, 0148, 0151, 0155, 0172, 0175, 0176, 0177, 0178, 0179, 0180, 0181, 0182, 0183, 0184, 0185, 0187, 0189, 0190, 0258, 0259, 0261, 0262, 0332, 0333, 0336, 0337, 0338, 0427, 0473, 0491, 0508, 0512, 0525, 0533, 0534, 0535, 0536, 0538, 0606, 0718, 0719, 0726, 0735, 0741, 0742, 0755, 0756, 0757, 0759, 0772, 0773, 0774, 0775, 0777, 0781, 0813, 0852, 0853, 0854, 0857, 0860, 0862, 0866, 0867, 0868, 0870, 0876, 0878, 0880, 0881, 0883, 0885, 0901, 0903, 0907, 0927, 0928, 0930, 0932, 0936, 0938, 0939, 0940, 0941, 0942, 0943, 0944, 0945, 0946, 0947, 1001, 1004, 1005, 1006, 1010, 1011, 1012, 1013, 1014, 1015, 1016, 1017, 1019, 1020, 1021, 1022, 1023, 1024, 1046, 1048, 1049, 1051, 1052, 1057, 1058, 1059, 1060, 1062, 1064, 1065, 1067, 1068, 1069, 1074, 1076, 1077, 1078, 1081, 1083, 1084, 1085, 1090, 1092, 1093, 1094, 1096, 1097, 1098, 1099, 1168, 1170, 1172, 1195, 1205, 1207, 1211, 1213, 1215, 1217, 1221, 1223, 1224, 1234, 1235, 1239, 1248, 1250, 1255, 1257, 1258, 1260, 1268, 1274, 1275, 1276, 1279, 1280, 1281, 1287, 1294, 1297, 1300, 1313, 1325, 1326, 1327, 1328, 1329, 1330, 1331, 1342, 1344, 1348, 1363, 1364, 1365, 1366, 1367, 1368, 1369, 1370, 1385, 1386, 1387, 1388, 1398, 1399, 1400, 1401, 1402, 1404, 1406, 1409, 1410, 1411, 1413, 1414, 1415, 1416, 1418, 1419, 1420, 1423, 1427, 1428, 1431, 1432, 1434, 1435, 1444, 1445, 1451, 1453, 1454, 1457, 1458, 1461, 1462, 1472, 1473, 1474, 1477, 1478, 1482, 1483, 1499, 1508, 1512, 1513, 1523, 1529, 1531, 1532, 1533, 1549.

## 7. Left out

- 159 findings were too small, already covered or not convincing.
  Among them, by a skeptic's vote: bracing in place of attacking (0086 decides that
  part of the enemy's turn), auto-battle for skirmishes, footsteps by
  ground, a face that shows how good a level-up was, and cheaper copies
  of the whole battle (a rewrite for little gain today).
- Not audited: the engine's own code beyond what the game calls, the
  Chinese and Japanese text, real devices (Playdate, Steam Deck, phones),
  and how anything sounds.
- The story's scripts: Chapter 1's dialogue is being tried separately and
  is not part of this change.
