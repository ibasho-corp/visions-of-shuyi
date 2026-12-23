---
id: "0046"
title: "Decide: stars on story battles and fixed skirmishes, Replay, and the \"Move on?\" question"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1064"]
nick_input: decision
completed:
---

# 0046 — Decide: stars, Replay and "Move on?"

## Context

Nick, 2026-10-04 and 2026-10-05
([`docs/design/replayability.md`](../../docs/design/replayability.md),
*Stars* and *Replaying a won map*). Already decided, not asked again:

- **Story battles and fixed skirmishes have fixed stars.** One star is a
  clear; the extra stars are challenges. They never have Visions (random
  skirmishes have Visions instead, 0047).
- After a win the player can **Replay** the map before going on. **A replay
  undoes the whole attempt.**
- **Continue always asks first** ("Move on?" or similar): the player may have
  lost units, used too many consumables or missed stars, and even a
  three-star win can have cost too much.
- **The victory scenes play after Continue.**
- What stars pay is 0048, not this ticket.
- Ironman hides Replay (0049).

Decided and built since: most of Act 1's battles start from the world map
(1007, 1008), and dungeon delves are chains of floors with their own rules
(`docs/design/delves.md`): a defeat offers a retry from the last Way Out
floor, and the 3 rewinds refill every three floors. Questions 10 and 11
cover both.

Where this sits today: a win shows `VICTORY`, then the results screen (0810:
gold, rewinds left, the bonus EXP bars), then the victory scenes, then in the
linear chapters "Save your progress?" (`death-and-difficulty.md`). The
results screen lists units only when a rewind is left, so a player who used
all three sees the gold and `0 of 3` alone. Restart and Retry Battle already
put a battle back at its first turn, or at Preparations if it has one, and
refund the rewind charges (0408). The
Hardcore bot already measures each map's median turns (`playtest-bots.md`),
and Nick didn't want to set turn targets by hand.

What the built game already does, which the questions below use:

- **Some battles already hold a second goal.** As built on 2026-12-22;
  **rebuild this table from the battle files on the day you ask**, since
  0867, 0868, 1444 and 1711 may change them:

  | Battle | Second goal | Today |
  | ------ | ----------- | ----- |
  | `ch02` | Save more houses than the 3 needed | **already pays**: an item for the 4th, another for the 5th |
  | `ch03` | Open the three chests off the main route | **already pays**: what is in them |
  | `millhaven_road` | Beat one named fighter before the leader | **already pays** |
  | `ch04` | Win before the riders arrive on turn 7 | only happens to be hard |
  | `ch05` | Beat the officer while holding out | only happens to be hard; its note says he need not fall |
  | `ch01`, `aldwater`, `salt_road`, `smugglers_cove`, both side quests | none | – |

- **Only Chapter 2's is shown as a goal**: the OBJECTIVE panel's Bonus line
  (`bonus` in `crates/ui/src/screens/battle/objective.rs`) knows only houses.
  `millhaven_road` tells its own in a battle note.
- **A battle's luck is fixed.** Every authored battle file has a constant
  `seed`, so the same army making the same moves gets the same hits, misses
  and level-ups on every retry, and in every playthrough.
- **The losses are known and not shown.** `BattleRewards` (`apply_result`,
  `crates/core/src/campaign.rs`) carries `lost` and `joined`. No screen reads
  `lost`, and a dead unit's gear goes to the stock without a word. 1683 shows
  who joined and the items won.
- **Nothing about how a battle was won is kept**: the campaign stores only
  the won battle's id.

**After the Act 1 playtest** (re-gated 2026-10-21, 0129): this waited
for the Chapter 1 playtest (0804), which was folded into the Act 1
playtest; it now waits for 1064.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
added delves, world-map battles, the facts above and questions 11 to 13.

## Nick input

**Decision.** Run with the `ask-nick` skill, one question at a time, each
with options from real games and "describe your own". Show a rendered
mockup of the end-of-battle screens (results, stars, Replay / Continue,
"Move on?") built from the Chapter 1 map, with no bought art (ADR-0040).

## Scope

**In:** the questions below; the answers written into
`docs/design/replayability.md` (*Stars* and *Replaying a won map*); the
`docs/design/README.md` row; GDD part 6 (*Replayability*, *Open questions*);
the implementation tickets the answers call for.

**Out (do not do):** any game code; the rewards (0048); Visions (0047);
Ironman (0049); the veteran's ghost (0052).

## Implementation steps

1. Read `replayability.md`, `death-and-difficulty.md` (*Results screen*,
   *Rewind*, *Saving*), `delves.md`, `world-structure.md`,
   `playtest-bots.md` and `chapter-1.md`.
2. Render the mockups (PNGs in `assets-private/pictures/docs/screenshots/0046-*.png`).
3. **Ask Nick**, in this order:
   1. **What the extra stars are.** Options: the same challenges on every
      map (Advance Wars DS ranks every map by speed, power and technique);
      written for each map (Into the Breach's bonus objectives, Super Mario
      3D World's hidden stars); a mix: star 2 is the same everywhere, star 3
      is written for the map. Show the table of second goals (Context) with
      the "written for each map" option. And when a feat already pays, like
      Chapter 2's houses, is it also a star? Options: a feat that already
      pays is never also a star (nothing is paid twice, but the map's most
      natural goal is off the list); it is both; the star replaces the item.
   2. **How many stars.** Options: 3 (clear plus two challenges); 4 or more
      on big maps; always 3.
   3. **Which challenges are allowed.** Show a list with an example for
      each: nobody falls; win within N turns, with N taken from the
      Hardcore bot so nobody sets it by hand; no rewinds; at most N
      consumables; visit every village or open every chest; defeat the boss
      with a given character; protect a green unit. Say plainly that
      **every star is checked before a map ships**: a bot must win it, or the
      map doesn't pass (the proven win 0052 can show players).
   4. **One attempt or several.** Options: all stars must come from one
      attempt (Into the Breach's per-run objectives); the best of every
      attempt counts, so star 2 and star 3 can come from different replays
      (most mobile star ratings). Replays undo the whole attempt either way.
   5. **Rewinds and Casual.** Does using a rewind lose a star (or only the
      "no rewinds" star)? Does a Casual retreat count as falling for
      "nobody falls"? And the same two for the mode easier than Casual
      (0098, 0880).
   6. **Where the stars show.** Before the battle (objective screen,
      Preparations, the OBJECTIVE panel's Bonus line), during it (map menu),
      after it only; and on the world map's nodes and the save slots. And at
      the end of an act: a page with every battle and its turns, as the Game
      Boy Advance Fire Emblems show after the ending; a few highlights only;
      nothing.
   7. **The "Move on?" question.** What it lists (the units lost, by name or
      portrait, and which of their gear went to the stock; consumables used
      out of those brought; stars got and missed; rewinds used), and its
      wording. Show it on the mockup.
   8. **Where a replay starts.** Options: at Preparations, like Retry
      Battle; at the first turn. **And its luck.** Tell him that today it is
      always the same (Context), so replaying to undo a bad roll gives the
      same roll unless the player does something else. Options: keep it (a
      replay is a puzzle, and a guide can be followed exactly); new luck on
      each Replay, but the same after a rewind (a bad roll can be replayed
      away, and a star can be fished for); luck fixed for each playthrough
      (friends get different fights, one player's replays don't).
   9. **Replaying later.** Options: only on the end screen (what Nick said);
      also from a menu after moving on (Advance Wars lets you replay a
      cleared campaign map). If later replays exist: what a later replay
      may change (stars only, never the army).
   10. **The order of the screens** in a linear chapter: `VICTORY` →
       results → stars → Replay / Continue → "Move on?" → victory scenes →
       "Save your progress?". Confirm or change it. Then the same for a
       battle entered from the **world map**, and for a battle **in the
       middle of a chapter**, where the story goes on to another battle.
   11. **Side quests and delves.** The rule names story battles and fixed
       skirmishes only.
       - **Do side quests have stars?** Options: yes, like a fixed skirmish;
         no, their own unique reward is enough.
       - **Do delves have stars, Replay and "Move on?"?** Options: none (a
         delve already has its own retry, and its floors are new on every
         visit); once for the whole delve; once for each stretch of three
         floors, at the Way Out. Its floors are generated, so a delve's stars
         could only be general ones ("home without a cave-in").
   12. **Whose stars are they?** Options: the save's (a new playthrough starts
       with none, so each run is its own record); the player profile's (kept
       across playthroughs, but a new run shows stars it didn't earn); both
       (the save shows this run's, the profile the best ever: the most
       screens to explain).
   13. **What the results page says about each unit.** Show a mockup of each:
       - **A. Rows always:** name, class, level at the start and now, enemies
         felled, and the EXP bar when there is a bonus. XCOM's debriefing
         lists each soldier's kills and promotions this way. Downside: a page
         to read after every battle. About 200 lines.
       - **B. A, plus one unit picked out,** with its face and what it did
         best. Downside: it needs a fair rule, or the healer and the guard
         never win it. About 100 lines more.
       - **C. A grade for the whole battle,** as Advance Wars gives. Downside:
         it is the stars under another name, so choose one of the two.
       - **D. As now:** rows only when a rewind is left.

       Recommendation: A, and B if he likes its mockup. Nothing on this page
       pays a reward (0048).
4. Record each answer verbatim and as a rule.
5. Write the implementation tickets (`write-ticket`):
   - **Replay and "Move on?"**, first and on its own: it doesn't wait for the
     stars build or for 0048. `FlowScreen::won` (`crates/ui/src/flow.rs`)
     writes the win into the campaign at once; keep the campaign as it was
     before that until "Move on?" is confirmed. `FlowScreen::restart` already
     starts the fight again.
   - **The results page's unit rows**, if he picks A or B, after 1683 (which
     adds reward rows to the same panel). Count from the battle's final
     history, with a test that a rewound kill isn't counted.
   - **Stars in core** (map data, star checks, saved best). It also stores,
     for every win, the turns, the fallen, the rewinds used and the items used
     (the bots' `BattleMeasures`, in `crates/bots`, shows how to count them;
     `core` can't use that crate) in an optional save field, so that older saves still load. This lands **before the first
     public build**: a win made before it has no record.
   - **The stars on screen**, with the Bonus line learning goals other than
     houses if he picked it.
   - **A bot check** that every star can be reached.
   Name 0048 where rewards are paid.
6. If the screen order changes `death-and-difficulty.md`'s *Results screen*
   or *Saving*, update those sections.

## Acceptance criteria

- [ ] Every question above has Nick's answer, verbatim, in `replayability.md`.
- [ ] The mockups are in `assets-private/pictures/docs/screenshots/` (the private repository, ADR-0146), never in this one.
- [ ] GDD part 6 is updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] The implementation tickets exist; `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
