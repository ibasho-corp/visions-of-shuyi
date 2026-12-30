---
id: "0852"
title: "Chapter 6 battle: The Ashfields, map, units, places and balance"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: decision
completed:
---

# 0852 — Chapter 6 battle: The Ashfields

## Context

1444 skips this chapter. If 1444 has Nick's answers about enemy casters and
healers, follow them.

Act 1, Chapter 6, from `assets-private/story/outline.md`:

- **Story battle:** "The Ashfields": crossing a burnt plain between two
  armies, with echoes and battle notes. **What an echo is in battle is
  undecided** (*Nick input*): it was the Fire Elemental class, removed with
  the element system (1768), and the outline's note ("Echoes of Vael: weak to
  frost, drink fire") no longer says anything true.
- **Objective:** get everyone to the Brennish lines, one by one, by 0319's escape objective, its exit named on the objective line (0324, `exit_name`); no turn limit, the pressure comes from reinforcement waves (0069, `turn-structure.md`, *Escape*).
- **Recruits:** Oriel Mast (`battlemage`, Sorcerer, tier 2); the beat sheet
  says how he joins.
- **New in this chapter:** echoes and battle notes (`magic.md`).
- **Boss:** `crown_knight` (`assets-private/story/chapters/ch06.md`), **optional**: in an Escape nobody has to beat him. Today he is only a speaker in `characters.ron`. His scenes are written: `ch06_boss_engage`, `ch06_boss_engage_battlemage`, `ch06_boss_half` and `ch06_boss_fell` (the list at the top of `ch06.dlg` gives each trigger).
- **The army it assumes:** no promoted units. Whether Act 1 promotes is 0184's question (facts in 0606); if Nick has said yes when this is built, balance for what he answered.

0803 built Chapter 1 the same way (map, units, triggers, a winning
replay, a difficulty run); this ticket does it for Chapter 6, from its
beat sheet and script (0748). The balance comes from the bots: 0509's
`cargo shuyi autobalance` tunes the enemies until the persona bots land
in their bands (`docs/design/playtest-bots.md`), and 0013 has settled
the number scale first. It is the first escape map the personas play, for
which 0516 made their scoring prefer leaving by the exit to standing on it,
and 0517 keeps Casual from wandering once the enemies are gone. As a world-map chapter it needs the world map (1007) and its skirmishes (1008), the new battle rules (0319), and the Act 1 world map's data (1070), whose story-battle node it fills in.

The new faces and combat pictures are 0070's picks; the scene and battle
music is 0071's.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the chapter's boss,
and the question on how he is met; what `next` and the world map can name
before 0853 and 1090; the private paths and pin file; Oriel's art moved to
1750.

**From 1071 (2026-11-09):** a guarding fixed skirmish on the way to a
story battle is fought by every player, so the chapter tests and the
bots' arrival army fight it first (`crates/bots/src/arrival.rs`, 1071's
Completion notes). If 1090 has built *The Burnt Mill* by then, Chapter 6's
recorded playthrough is made with the army that won it; if not, 1090 does
that part.

**Since 0160** the game's battles, maps, chapters, scripts and data are
in the private repository's `content/` (`assets-private/content/`,
ADR-0117): this ticket's changes to them go through the
`content-change` skill: a private branch and pull request, and its pin
file in this ticket's PR (`cargo xtask assets-pin --add`); the game's merge
lands both (ADR-0135).

## Nick input

**Decision, before the map is drawn** (the `ask-nick` skill), in one
message.

**1. How is Chapter 6's boss met,** since nobody has to beat him?
- **A. He hunts from the rear:** he comes with the first wave after your
  slowest unit, so someone has to guard the back. The strongest escape
  feeling. Downside: a slow party may be forced to fight him. *Recommended:*
  an escape is about pressure from behind.
- **B. He stands across the short way** to the exit, and a longer way goes
  round him: fight or detour. Downside: once you go round, he is out of the
  battle. Costs a map with two real routes.
- **C. He arrives late, near the exit,** as the last obstacle. Downside: a
  strong enemy appearing where you were about to be safe can feel unfair
  unless the map warns you.
- Or describe your own. Each is about the same work now, and much more once
  the map is drawn.

**Script lines to change after the answer:** `ch06.dlg` lines 164, 175 and
437 warn that an echo gains from fire, which no unit does now. The writer
changes them (dialogue is paused, 0766).

**2. What is an echo in battle?** The echoes were the Fire Elemental class,
which went with the element system (1768). Ask what they are now: which class
or creature, what makes fighting one different from fighting a soldier, its
picture, and what the battle note says in place of "weak to frost, drink
fire". Spells have no type, so no answer may rest on one. Read *Echoes* in
`assets-private/story/bible.md` first, and draw the options from what the game
can already do. Write the answer in 1090 too, whose *The Burnt Mill* has the
first echo.

**2. How does Chapter 7's boss (`undercroft_warden`, 0853) hold her narrow
stair?** Asked here because it is the same kind of question; 0853 builds it.
This battle doesn't wait for the answer. 0853 has three questions of its own,
and its first (what wins that battle) comes before this one: if 0853 is
worked first, or its first question is still open, leave this one to 0853's
sitting and write it there (*Scope*).
- **A. She is a wall:** high Def, and she braces when enemies are near, so you
  need magic, a piercing art or a push to move her. The rules exist, but
  *Brace* (Def and Res +5 until her next phase) works 3 times a battle and
  takes her action; bracing every turn would be a new skill. Downside: slow
  if you brought none of those. *Recommended,* with one archer behind her.
- **B. She fights in the doorway with ranged support behind her,** so your
  own archers and mages decide it. Downside: sword and axe units wait.
- **C. She gives ground landing by landing:** hurt badly, she falls back to
  the next one, three stands in all. The most memorable. Downside: a new
  rule to build and balance.
- Or describe your own.

If `look-and-feel.md` (*Who uses what*) has no row for `crown_knight`, show
two or three pictures we own with question 1.

Read 1697's answers first (how long bosses stand, what changes at half HP, a
rule of their own). If it is still open, build him like the five bosses
before him; 1697 then files what changes.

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
- **The map** `assets-private/content/maps/ch06.map` with the bought tilesets
  (ADR-0052 auto-tiling) and its glyph look; the tiles the battle needs.
- **The battle** `assets-private/content/battles/ch06.ron`: player slots
  (Preparations from Chapter 2 on), enemies from templates and named
  units, the objective, reinforcements and triggers the beat sheet
  calls for (talk, map areas, turn starts, boss and fall lines),
  `music: Cue(..)` from 0071, a seed.
- **The chapter** `assets-private/content/chapters/ch06.ron`: its scenes in order.
  Its `next` stays `None` until 0853: `check_next`
  (`crates/content/src/chapter.rs`) refuses a chapter that doesn't exist.
  Chapter 5's `next` becomes `Some("ch06")`.
- **The world-map chapter** (1007's format): the chapter file says which
  nodes open and that this story battle ends it. In
  `assets-private/content/worldmaps/act1.ron`, the place `ashfields` (today
  `Empty`, with `NotBuilt`) becomes `StoryBattle("ch06")` and loses
  `NotBuilt`; it keeps `Cleared("burnt_mill")`.
  - **If 1090 hasn't built `burnt_mill`,** that place is `NotBuilt` too and
    the battle couldn't be reached. Do as 0851 did for the Salt Road: take
    `NotBuilt` off `burnt_mill` so that the army passes through it, still
    `Empty`, and open `ashfields` on `Cleared("envoys_house")`, because a
    place to pass through can't be cleared. 1090's scope already puts it
    back behind `burnt_mill`; add a line there that this was done.
  - The other places, towns and skirmishes are 1070's, 1071's and 1090's.
- **New units** in `characters.ron` (class, level, stats, loadout) for
  the recruit and named enemies. **Oriel's face and combat picture are
  1750's**, in either order: until it lands he uses his class's art and an
  empty portrait frame. The boss's pictures are this ticket's (next item):
  import them with `cargo xtask battler-import` / `map-sprite-import`, with
  their credits' `private` lists (CLAUDE.md, *Bought art*).
- **The boss as a unit**, `crown_knight`: out of `speakers` into `characters`
  (class, level, stats, loadout), his combat picture and map sprite, his place
  and orders by Nick's answer, and his four scenes wired by id. A test that
  the battle is won with him standing, and one that his engage, half-HP and
  fall scenes play.
- **Nick's answers**, recorded in `docs/design/turn-structure.md`, and the
  answer to question 2 written into 0853 (Context and Scope, so that it
  doesn't ask again), or the question itself added to 0853's *Nick input* if
  it wasn't asked here.
- **Conversation places**: the place maps the beat sheet names
  (`assets-private/content/maps/<place>.map`, as 0733 did for the yard and the study),
  the `place` directives and the `@music` lines in
  `assets-private/content/dialogue/ch06.dlg`.
- **Battle notes** for the battle, where the design calls for them
  (`magic.md`).
- **Balance:** `cargo shuyi autobalance --stage ch06 --apply`, then
  `cargo xtask playtest ch06 --bot all`; the report in the PR.
- A winning-replay test and the content checks, as 0803 had.

**Out (do not do):**
- The script's words (0748); fixed skirmishes and towns (1090, 1070);
  side quests (1072, 1083, 1084); supports and camp events (1073).
- New rules in `core` (file a ticket; 0319 has the Act 1 ones).
- Changing earlier chapters' balance.

## Implementation steps

1. Read the beat sheet and script (0748), 0803 and its files, the
   design docs the extras touch, 0070's and 0071's answers, and 1697's,
   1702's and 1711's if decided. Ask Nick the two questions above.
2. Map first (`ascii-art` skill for the layout), then units and the
   battle file, then the chapter file.
3. Import the boss's art; wire the places and music into the script.
   When importing `battle_war`, remove it from `RESERVED` in
   `crates/content/src/audio.rs`'s tests (its "drop it from
   RESERVED" assertion fails otherwise; 0252).
4. Autobalance; playtest; fix what the bots show (softlocks, a band
   missed).
5. `cargo shuyi frame-png` pictures of the map and one scene for the PR.

## Acceptance criteria

- [ ] New Game reaches Chapter 6 through the chapters before it
      (harness test), and the battle can be won (winning-replay test).
- [ ] Nick's answers are in the design doc, 0853 holds question 2 or its
      answer, and `crown_knight` is met the way he picked.
- [ ] The battle can be won without beating the boss (a test), and his
      scenes play when he is fought (a test).
- [ ] The Ashfields can be reached on the world map and entered, whether or
      not 1090 is done (part of the harness test above).
- [ ] Echoes are what Nick answered (class, numbers, picture, battle note).
- [ ] The bots land in their bands (`playtest-bots.md`); the report is in the
      PR.
- [ ] GDD part 2's row for Chapter 6 (its boss and how he is met) is still
      right, or updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] Every scene's place exists and the script passes
      `cargo xtask check-script`.
- [ ] Starting values and anything left to judge by playing are in the
      Completion notes (they go on 1064's checklist).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the winning replay; New Game → Chapter 6 start; the
  scripted join (in a scene) or join-if-defeated of this chapter's recruit, if any (no recruiting by talking, 0069).
- Content checks: the map, battle and chapter files load and validate.

## Amended by the 2026-12-04 retro

From the [retro of PRs #846–#956](../../docs/research/retro-2026-12-04-prs-846-956.md).

Ready since 11-10 and idle for three windows (PRIO-1). Oriel's generator face needs Nick to build it; 1750 has the parts list and lands the face. Build the battle without it, and don't skip this ticket for it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
