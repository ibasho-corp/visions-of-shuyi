---
id: "0854"
title: "Chapter 8 battle: The Last Watch, map, units, places and balance"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["0853"]
blocks: ["1064"]
nick_input: decision
completed:
---

# 0854 — Chapter 8 battle: The Last Watch

## Context

**Needs the chapter before it** (0853) for New Game's path and for the army
that arrives. The map and the enemy list can be drafted earlier, but the
ticket isn't ready until then.

**Elements:** the element system is built (1091, 1439, 1441), so this battle
sets its own, by `docs/design/magic.md` (*Element states on tiles*, *Who
carries which element*): the `elements:` list of its battle file (from
Chapter 5 on, all six, written out: left out it also means all six, but
1749's content test asks for the list), the boss's Lightning (the boss
table), and starting tile states (`states:`) where the map has a reason.
1444 then skips this chapter. If 1444 has Nick's answers about enemy casters
and healers, follow them.

Act 1, Chapter 8, from `assets-private/story/outline.md`:

- **Story battle:** "Saltmere Docks": hold the dock for a number of turns against enemies from three streets. The boss is `rival`, the Shadowblade of Chapter 4.
- **Objective:** Survive for a number of turns, with the boss unkillable by 0319's rule (at 0 HP he is down: grayed out, no actions, untargetable, blocking his tile). `retainer` is deployed and fights; what the scenes after the battle do with him is the beat sheet's (0069, `turn-structure.md` and `death-and-difficulty.md`).
- **Recruits:** none.
- **New in this chapter:** nothing new.
- **The army it assumes:** no promoted units. Whether Act 1 promotes is 0184's question (facts in 0606); if Nick has said yes when this is built, balance for what he answered.

0803 built Chapter 1 the same way (map, units, triggers, a winning
replay, a difficulty run); this ticket does it for Chapter 8, from its
beat sheet and script (0750). The balance comes from the bots: 0509's
`cargo shuyi autobalance` tunes the enemies until the persona bots land
in their bands (`docs/design/playtest-bots.md`), and 0013 has settled
the number scale first. As a world-map chapter it needs the world map (1007) and its skirmishes (1008), the new battle rules (0319), and the Act 1 world map's data (1070), whose story-battle node it fills in.

The new faces and combat pictures are 0070's picks; the scene and battle
music is 0071's.
0753 (done) made the finale's scenes right for every state the army can be
in after earlier deaths. Keep its rendered-path fixtures passing when the
scenes are attached to the actual battle and victory flow.

**Since 0160** the game's battles, maps, chapters, scripts and data are
in the private repository's `content/` (`assets-private/content/`,
ADR-0117): this ticket's changes to them go through the
`content-change` skill: a private branch and pull request, and its pin
file in this ticket's PR (`cargo xtask assets-pin --add`); the game's merge
lands both (ADR-0135).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
a question about how a hold ends, shared with Chapter 5, Act 1's other hold
battle. Also: it waits for 0853, sets its own elements, shares the act's
closing scene with 1065, and takes the private paths and pin file. What was
checked for the question: a Survive battle is won only when its last turn
ends (`judge` returns false for `Survive`, and `end_of_turn` wins it,
`crates/core/src/battle.rs`), even on an empty map. In Chapter 5 the hold is
10 turns and the last arrivals come on turn 4; in the recorded win
(`crates/ui/tests/it/fixtures/ch05_winning.ron`) turns 9 and 10 are nothing
but Waits. That is one win. How often it happens isn't known: the bots
often lose units late in that battle. A delve floor already ends when no
enemy is left (`Objective::WayDown` in `judge`).

**This battle's own shape, whatever he answers:** its hardest wave comes in
its last two turns, so the call the beat sheet has at the start of the last
turn lands under pressure. The hold stays one stage: when it is won the
battle ends, and the boarding is the scene after it, as written.

## Nick input

**Decision, before the battle file, if the numbers call for it.**

First measure Chapter 5, with a throwaway count in the bots (never
committed): in each try that is won, the turn after which no enemy is left
on the map and none is still to come. Run `cargo xtask playtest ch05 --bot
all`, and note for each bot the median and the share before turn 9. If
1698 is done, start from its table of the enemies. If fewer than about a
quarter of each bot's wins are clear by then, don't ask: leave the rule as
it is and write the numbers in the Completion notes. Otherwise ask one
question (the `ask-nick` skill), with those numbers, saying that a bot isn't
a player. Quote what he said about holds (`playtest-bots.md`, *Holds have
their own Casual band*): "lower band by a bit but also make harder".

**What happens in a hold when nobody is left to fight?** Example: in
Chapter 5 you beat the last enemy on turn 7, and none is coming.

- **A. It is won at once** when no enemy is left and none is to come. The
  win line says so ("Survive 10 turns, or defeat them all"). Cost: one rule
  in `core`, the win line and tests, under 150 lines. Downside: alone it
  makes a hold shorter for a strong player, not harder.
- **B. Later arrivals, so that the last turns are the hardest.** Many Fire
  Emblem defense maps keep enemies coming until late. Cost: data and bot
  runs. Downside: Chapter 5 was first built with a later wave, which came
  out when the bots lost too many companions, so other enemies would get
  weaker to pay for it.
- **C. Both.** The end is the peak, and a player who beats even that isn't
  made to wait.
- **D. As now.** Downside: strong players press End Turn on an empty map.
- **Or describe your own.**

*Recommendation:* C. With this battle's late wave, A can only end it early
in its last two turns. The boss here goes down and stays on his tile, and a
unit that is down doesn't count as an enemy left: say so in the question,
because A then lets the battle end before the last turn's scene.

No check after merge (Nick, 2026-10-21: he checks only design and
the full Act 1 playtest, 1064). Verification is by tests, `cargo shuyi
frame-png` pictures of the map in the PR and the bots' reports. Levels,
enemy counts, map size and turn counts are *the agent's starting values*
("for the chapter tickets", the outline), tuned by the bots; list them
in the Completion notes for 1064's checklist. A design question the
docs don't answer (a rule, not a number) goes to Nick with `ask-nick`
before building.

## Scope

**In:**
- **The map** `assets-private/content/maps/ch08.map` with the bought tilesets
  (ADR-0052 auto-tiling) and its glyph look; the tiles the battle needs.
- **The battle** `assets-private/content/battles/ch08.ron`: player slots
  (Preparations from Chapter 2 on), enemies from templates and named
  units, the objective, reinforcements (the hardest wave in the last two
  turns) and triggers the beat sheet
  calls for (talk, map areas, turn starts, boss and fall lines),
  `music: Cue(..)` from 0071, a seed.
- **The chapter** `assets-private/content/chapters/ch08.ron`: its scenes in order,
  `next: None` (1065 ends the act after it). Chapter 7's `next` becomes
  `Some("ch08")`.
- **The act's closing scene, in either order with 1065**, which adds the
  chapter file's `closing_scenes` list: whichever lands second sets
  `closing_scenes: ["ch08_closing"]` in `ch08.ron` and tests that the scene
  plays. If 1065 is still open, leave the list out (the field doesn't exist
  yet) and say so in the Completion notes.
- **The world-map chapter** (1007's format): the chapter file says which
  nodes open and that this story battle ends it. In
  `assets-private/content/worldmaps/act1.ron`, the place `saltmere_docks`
  (the map's `final_node`; today `Empty`, with `NotBuilt`) becomes
  `StoryBattle("ch08")` and loses `NotBuilt`; it keeps
  `Cleared("undercroft")`. The other places, towns and skirmishes are
  1070's and 1071's.
- **New units** in `characters.ron` (class, level, stats, loadout) for
  the named enemies. No new art is planned here: the boss's combat
  picture is 0878's and `envoy`'s face is 0866's, in either order.
- **Conversation places**: the place maps the beat sheet names
  (`assets-private/content/maps/<place>.map`, as 0733 did for the yard and the study),
  the `place` directives and the `@music` lines in
  `assets-private/content/dialogue/ch08.dlg`.
- **Battle notes** for the battle, where the design calls for them
  (`magic.md`).
- **The hold question** above: the measurement, and Nick's answer in his
  words in `docs/design/turn-structure.md` (*Turn limits and objectives*).
  - *A or C:* file the rule's ticket (`write-ticket`), covering `judge`,
    the win line, `turn-structure.md`, GDD part 3's objective table and
    Chapter 5's bands (an early win makes it easier), and add it to this
    ticket's `blocked_by`. That ticket also reads Chapter 5's closing scene
    against an early win: it is set at first light. A changed line waits for
    the writer (0766).
  - *B or C:* Chapter 5's later arrivals belong to its retune in 1444: add
    a line there with the answer. If 1444 is done, file a ticket.
- **The elements:** the battle's own `elements` list (`magic.md`, *The
  chapter ramp*: all six by now), and its row in the content test
  `act_1_battles_use_only_their_chapters_elements` if 1749 has built it.
- **The GDD:** Chapter 8's row in part 3's objective table (the number of
  turns, the tier, the pack cap).
- **Balance:** `cargo shuyi autobalance --stage ch08 --apply`, then
  `cargo xtask playtest ch08 --bot all`; the report in the PR.
- A winning-replay test and the content checks, as 0803 had.

**Out (do not do):**
- The script's words (0750); fixed skirmishes and towns (1071, 1070);
  side quests (1072, 1083, 1084); supports and camp events (1073).
- New rules in `core` (file a ticket; 0319 has the Act 1 ones), and a
  second stage after the hold.
- Changing earlier chapters' balance or data, Chapter 5's hold included
  (1444).

## Implementation steps

1. Read the beat sheet and script (0750), 0753's corrected knowledge
   paths and regressions, 0803 and its files, the
   design docs the extras touch, 0070's and 0071's answers, and 1697's (how
   Act 1's bosses fight, the rival's style for both his battles) if decided.
   Measure
   Chapter 5's hold and ask the question if the numbers call for it.
2. Map first (`ascii-art` skill for the layout), then units and the
   battle file, then the chapter file.
3. Wire the places and music into the script.
   When importing `battle_finale` and `scene_departure` and `scene_lamplight`, remove each from `RESERVED` in
   `crates/content/src/audio.rs`'s tests (its "drop it from
   RESERVED" assertion fails otherwise; 0252).
4. Autobalance; playtest; fix what the bots show (softlocks, a band
   missed).
5. `cargo shuyi frame-png` pictures of the map and one scene for the PR.

## Acceptance criteria

- [ ] New Game reaches Chapter 8 through the chapters before it
      (harness test), and the battle can be won (winning-replay test).
- [ ] The turn on which Chapter 5's map empties, per bot, is in the
      Completion notes; if Nick was asked, his answer is in
      `turn-structure.md` and the tickets it needs exist.
- [ ] The last two turns have this battle's hardest wave, and the scene at
      the start of the last turn plays in the winning replay.
- [ ] The bots land in their bands (`playtest-bots.md`); the report is
      in the PR.
- [ ] Every scene's place exists and the script passes
      `cargo xtask check-script`.
- [ ] The wired finale renders in every army state 0753's fixtures cover
      (`heretic` lost before Chapter 6, or after it; `retainer` present or
      gone), and no speaker uses a fact that path never gave. Its two
      versions both still play.
- [ ] If 1065 is done, `ch08.ron` names `ch08_closing` in `closing_scenes`
      and a test plays it; if not, the Completion notes say that 1065 sets
      it.
- [ ] The battle file has its `elements:` list, and the boss his element.
- [ ] Starting values and anything left to judge by playing are in the
      Completion notes (they go on 1064's checklist).
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the winning replay; New Game → Chapter 8 start; the
  scripted join (in a scene) or join-if-defeated of this chapter's recruit, if any (no recruiting by talking, 0069).
- Content checks: the map, battle and chapter files load and validate.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
