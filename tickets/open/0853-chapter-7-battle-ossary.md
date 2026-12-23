---
id: "0853"
title: "Chapter 7 battle: Ossary, map, units, places and balance"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["0852"]
blocks: ["1064"]
nick_input: decision
completed:
---

# 0853 — Chapter 7 battle: Ossary

## Context

**Needs the chapter before it** (0852) for New Game's path and for the army
that arrives. The map and the enemy list can be drafted earlier, but the
ticket isn't ready until then.

**Elements:** the element system is built (1091, 1439, 1441), so this battle
sets its own, by `docs/design/magic.md` (*Element states on tiles*, *Who
carries which element*): the `elements:` list of its battle file (from
Chapter 5 on, all six, written out: left out it also means all six, but
1749's content test asks for the list), the boss's element, and starting
tile states (`states:`) where the map has a reason. 1444 then skips this
chapter. If 1444 has Nick's answers about enemy casters and healers, follow
them.

Act 1, Chapter 7, from `assets-private/story/outline.md`:

- **Story battle:** "The Undercroft": wardens in catacombs and narrow stairs.
- **Objective:** Nick's answer to question 1 below, one of the objectives `core` has. One objective, one stage.
- **Recruits:** none (the runaway Candle of *The Other Cart* is 1083's to decide).
- **Boss (0743):** `undercroft_warden`; sheet `assets-private/story/characters/undercroft_warden.md`.
- **New in this chapter:** nothing new.
- **The army it assumes:** no promoted units. Whether Act 1 promotes is 0184's question (facts in 0606); if Nick has said yes when this is built, balance for what he answered.

0803 built Chapter 1 the same way (map, units, triggers, a winning
replay, a difficulty run); this ticket does it for Chapter 7, from its
beat sheet and script (0749). The balance comes from the bots: 0509's
`cargo shuyi autobalance` tunes the enemies until the persona bots land
in their bands (`docs/design/playtest-bots.md`), and 0013 has settled
the number scale first. As a world-map chapter it needs the world map (1007) and its skirmishes (1008), the new battle rules (0319), and the Act 1 world map's data (1070), whose story-battle node it fills in.

The new faces and combat pictures are 0070's picks; the scene and battle
music is 0071's.

**From 1071 (2026-11-09):** a guarding fixed skirmish on the way to a
story battle is fought by every player, so the chapter tests and the
bots' arrival army fight it first (`crates/bots/src/arrival.rs`, 1071's
Completion notes). If 1090 has built *Pilgrims' Road* by then, Chapter 7's
recorded playthrough is made with the army that won it; if not, 1090 does
that part.

**Since 0160** the game's battles, maps, chapters, scripts and data are
in the private repository's `content/` (`assets-private/content/`,
ADR-0117): this ticket's changes to them go through the
`content-change` skill: a private branch and pull request, and its pin
file in this ticket's PR (`cargo xtask assets-pin --add`); the game's merge
lands both (ADR-0135).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
three questions are asked before the map is drawn, since each shapes it.
Also: it waits for 0852, chooses the boss's class and element, and takes the
private paths and pin file; the faces and pictures moved to 1750.
What was checked for the questions: Chapters 1, 2 and 4 are already "defeat the boss", and so
are both side quests; the beat sheet (sections 7 and 8) has no way back,
wardens on the stair behind the party and the boss on the far stair; its
section 3 leaves open what clearing the optional gate skirmish (*The
Ossuary Gate*, 1090) does for this battle; and no built battle uses
`dark: true`, though the rule is built (1278).

**Not part of this ticket, unless Nick raises it:** an objective with two
stages (no Act 1 battle has one), and a dungeon delve that stands alone on
the world map (0088: delves come after Act 1).

## Nick input

**Decision, before drawing the map** (the `ask-nick` skill, one message,
with a plain sketch of the room: two stairs, the party between them). Check
each game example before sending.

**1. What wins the battle?** Example: the party stands at the near stair,
the boss holds the far one.

- **A. Defeat the boss.** The simplest to read. Downside: the fourth of
  Act 1's eight story battles won this way.
- **B. Defeat the boss while waves press from behind.** The same win line,
  but guards keep coming down the stair the party came by, so waiting is
  dangerous. Many Fire Emblem maps push you on with reinforcements at your
  back. Cost: data only (reinforcements exist). Downside: the win line is
  still the same as in three other chapters.
- **C. Escape by the far stair.** Everyone has to get out past the boss;
  beating her is optional. Fire Emblem: Thracia 776 has many escape maps.
  Cost: data only (0319 built the objective). Downside: two escapes in a
  row, since Chapter 6 is one, and the scenes that expect her defeat must
  be checked; a changed line waits for the writer (0766).
- **Or describe your own.**

*Recommendation:* B.

**2. Does clearing the optional gate skirmish change this battle?**

- **A. No, it pays its reward only** (the default). Downside: the battle
  under the gate ignores that you opened it.
- **B. One enemy group fewer**, or one wave fewer from behind, and
  Preparations says why. In XCOM 2, a won guerrilla mission stops one of the
  enemy's coming advantages. The battle is tuned for a player who skipped
  the skirmish, so it is a help and never needed. Downside: a new rule for
  battle files, for one battle so far. Cost: a condition on an enemy entry,
  a line on Preparations and a second bot run, roughly 300 lines, in a
  ticket of its own.
- **Or describe your own.** (A second way in doesn't fit the scenes
  already written.)

*Recommendation:* A, unless he likes B as something to use again later.

**3. Is the battle dark?** Each unit sees 2 tiles and hidden enemies can't
be attacked (`docs/design/delves.md`, *The dark*). Ask it only with 1457's
question, what happens when a unit walks into an enemy it can't see: if
1457 is still open, ask that in the same sitting and record it there.

- **A. Lit**, with a dim look only. Downside: catacombs that play like any
  other room.
- **B. Dark.** Fire Emblem's fog-of-war maps are the model. The player
  learns the dark in a fixed battle before any delve. Downside: hidden
  archers feel unfair to some players, and nothing has shown yet how the
  bots, the boss's marks and the battle's scenes work on a dark story map.
  Cost: one line of data, then the balance and any fix that shows up.
- **Or describe your own.**

*Recommendation:* A if he picked B or C in question 1 (one new pressure at
a time); otherwise B.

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
- **The map** `assets-private/content/maps/ch07.map` with the bought tilesets
  (ADR-0052 auto-tiling) and its glyph look; the tiles the battle needs.
- **The battle** `assets-private/content/battles/ch07.ron`: player slots
  (Preparations from Chapter 2 on), enemies from templates and named
  units, the objective Nick picked, `dark: true` if he picked it,
  reinforcements and triggers the beat sheet
  calls for (talk, map areas, turn starts, boss and fall lines),
  `music: Cue(..)` from 0071, a seed.
- **The chapter** `assets-private/content/chapters/ch07.ron`: its scenes in order.
  Its `next` stays `None` until 0854: `check_next`
  (`crates/content/src/chapter.rs`) refuses a chapter that doesn't exist.
  Chapter 6's `next` becomes `Some("ch07")`.
- **The world-map chapter** (1007's format): the chapter file says which
  nodes open and that this story battle ends it. In
  `assets-private/content/worldmaps/act1.ron`, the place `undercroft` (today
  `Empty`, with `NotBuilt`) becomes `StoryBattle("ch07")` and loses
  `NotBuilt`; it keeps `Cleared("pilgrims_road")`.
  - **If 1090 (or the ticket it split off for Chapter 7) hasn't built
    `pilgrims_road`,** that place is `NotBuilt` too and the battle couldn't
    be reached. Do as 0851 did for the Salt Road: take `NotBuilt` off
    `pilgrims_road` so that the army passes through it, still `Empty`, and
    open `ossary` and `undercroft` on `Cleared("ashfields")`, because a place
    to pass through can't be cleared. Add a line to the ticket that builds
    `pilgrims_road` to put both back behind it.
  - The other places, towns and skirmishes are 1070's, 1071's and 1090's.
- **New units** in `characters.ron` (class, level, stats, loadout) for
  the named enemies. **The boss's combat picture and the faces are
  1750's**, in either order: until it lands they use the class's art and
  empty portrait frames.
- **The boss's class and element**, which `magic.md` leaves to this ticket:
  pick them from her sheet and the answer to 0852's question on how she
  holds the stair (0852 writes it here), and fill in Chapter 7's row of the
  boss table (*Who carries which element*) and of GDD part 5's as the
  agent's pick. Add no plot.
- **Conversation places**: the place maps the beat sheet names
  (`assets-private/content/maps/<place>.map`, as 0733 did for the yard and the study),
  the `place` directives and the `@music` lines in
  `assets-private/content/dialogue/ch07.dlg`.
- **Battle notes** for the battle, where the design calls for them
  (`magic.md`).
- **The answers**, in Nick's words, in `docs/design/turn-structure.md`
  (what wins Chapter 7, what the gate skirmish does) and, if the battle is
  dark, `delves.md`. The GDD's lines that say it isn't set: part 2 (the
  chapter table and the open questions at its end) and part 3 (the
  objective table).
- **The elements:** the battle's own `elements` list (`magic.md`, *The
  chapter ramp*: all six by now), and its row in the content test
  `act_1_battles_use_only_their_chapters_elements` if 1749 has built it.
- **If the gate skirmish changes the battle:** file the rule's ticket
  (`write-ticket`) and add it to this ticket's `blocked_by`. Either way, if
  1090 is still open, add a line to it saying what the skirmish does for
  this battle (or that it pays its reward only).
- **If the battle is dark** and 1457 isn't done: add "1457" to this
  ticket's `blocked_by`.
- **Balance:** `cargo shuyi autobalance --stage ch07 --apply`, then
  `cargo xtask playtest ch07 --bot all`; the report in the PR.
- A winning-replay test and the content checks, as 0803 had.

**Out (do not do):**
- The script's words (0749); fixed skirmishes and towns (1090, 1070);
  side quests (1072, 1083, 1084); supports and camp events (1073).
- New rules in `core` (file a ticket; 0319 has the Act 1 ones), an
  objective with two stages, and a delve.
- Changing earlier chapters' balance.

## Implementation steps

1. Read the beat sheet and script (0749), 0803 and its files, the
   design docs the extras touch, 0070's and 0071's answers, and 1697's (how
   Act 1's bosses fight) if decided; if not, build the boss like the ones
   before her, and 1697 files what changes. Ask the three questions; record the answers; if a ticket now has to come first, stop
   here.
2. Map first (`ascii-art` skill for the layout), then units and the
   battle file, then the chapter file.
3. Wire the places and music into the script.
   When importing `holy_city` and `scene_dread`, remove each from `RESERVED` in
   `crates/content/src/audio.rs`'s tests (its "drop it from
   RESERVED" assertion fails otherwise; 0252).
4. Autobalance; playtest; fix what the bots show (softlocks, a band
   missed).
5. `cargo shuyi frame-png` pictures of the map and one scene for the PR.

## Acceptance criteria

- [ ] New Game reaches Chapter 7 through the chapters before it
      (harness test), and the battle can be won (winning-replay test).
- [ ] Nick's three answers are recorded (Scope), and the battle's `Win:`
      line, waves and light are what he picked.
- [ ] `turn-structure.md`, and 1090 if it is still open, say what clearing
      the optional gate skirmish does.
- [ ] The Undercroft can be reached on the world map and entered, whether or
      not *Pilgrims' Road* is built (part of the harness test above).
- [ ] The battle file has its `elements:` list, and Chapter 7's row of
      `magic.md`'s boss table has a class and an element.
- [ ] The bots land in their bands (`playtest-bots.md`); the report is
      in the PR.
- [ ] Every scene's place exists and the script passes
      `cargo xtask check-script`.
- [ ] Starting values and anything left to judge by playing are in the
      Completion notes (they go on 1064's checklist).
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the winning replay; New Game → Chapter 7 start; the
  scripted join (in a scene) or join-if-defeated of this chapter's recruit, if any (no recruiting by talking, 0069).
- Content checks: the map, battle and chapter files load and validate.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
