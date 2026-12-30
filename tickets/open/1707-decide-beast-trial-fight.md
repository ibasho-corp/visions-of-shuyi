---
id: "1707"
title: "Decide: does the beast fight feel right? One tuned lair Nick plays from a debug build"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1096", "1097", "1098", "1704", "1705"]
blocks: ["1280"] # it reuses this lair and is built on the answers
nick_input: decision
completed:
---

# 1707 — Decide: does the beast fight feel right?

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The legendary beasts
(`docs/design/beasts.md`) are the game's chosen hook, and the first time Nick
could play one is 1280, the frost wyrm. 1280 waits for the hunt, the forge, the
grinder bot and Steal the Turn, and rules out "any new rule or screen". 1096,
1097 and 1098 all leave how the fight feels to that same playtest. A dull fight
would be found after everything was built around it.

The fight itself needs only 1096 (parts), 1097 (aiming and the glow) and 1098
(breaks that change the ground). 1096 already makes `test_beast` a fight
against a beast with parts, and the bots play it. That is a rules test: test
art, a small open map, untuned numbers. This ticket makes one real lair of it,
with the picture chosen in 1705 and the rules of 1704, and asks Nick to play
it. Falling terrain is part of the trial on purpose: his condition for it was
that a lair is "very carefully constructed" so that a break does something.
**What a break leaves is undecided since the element system went (1768):** his
example was an ice claw freezing a river, and nothing freezes any more. So ask
him before drawing the map (`ask-nick`, one short question with two or three
mockups): what the broken claw leaves, and whether a fallen part may lie
across water as a way over. Then take the answer to 1098 and 1280.

This is a question answered by playing, asked before the first beast is built.
It is not a check after merge of a gameplay ticket.

## Nick input

**Decision** (the `ask-nick` skill). Give him the exact steps to start the
trial, about how long one fight takes, and what to know first:

- **Not in it yet:** whichever of timed presses and Steal the Turn (1092–1094)
  isn't done, so the beast's turn is one he watches; judge how hard and how
  readable it is, not whether he has something to do in it. The same for the
  effects and sounds of a break and the fall (the build ticket 1705 files), if
  they aren't in.
- The party, the hunt, the names and the drops are stand-ins. Every number is a
  starting value.

After he has played, three short questions in one message:

1. **Length.** Was one fight **A.** too short for a beast met once in the game,
   **B.** about right, or **C.** too long? Give his own turn count beside the
   bots'. *Then:* the total HP moves (numbers only).
2. **Breaking parts.** Did it **A.** decide how you fought, **B.** help a little,
   or **C.** hardly matter, so that hitting the nearest tile was as good? In
   Monster Hunter you go for the tail for its material and to shorten its reach;
   here a break also changes the ground. *Then:* for B or C, offer in a second
   message what could change: weaker totals against stronger parts, a break that
   opens more ground, or a rule of 1704 (each with its cost, about 0 to 100
   lines).
3. **Its turn.** Was the glow and the blow **A.** scary, and you moved because of
   it, **B.** fair but mild, or **C.** unfair or unclear? *Then:* its damage, its
   reach, or how the glow is shown.

Each also takes "or describe your own". There is no recommendation: only his play
answers these. If he wants a change, make it when it is a number, and offer one
more round; a new rule is a new ticket.

## Scope

**In:**
- **The lair**, in the private repository's `content/` (`content-change`): one
  hand-built map and one battle file. At least two breaks open or close a
  path, by his answer above. A beast of 0087's four parts (Head, Back, Ice
  Claw, Tail) in 1705's picture (imported here, with its credit, as 1280's
  step 2 says, if the one-picture ticket didn't). Five player slots and a
  `bots_army` at one set level. Objective: the beast falls. No column, no turn
  limit.
- **A debug menu entry**, "Beast trial", in builds with the test files only.
- The bots' runs, and the numbers tuned by them.
- Nick's play, the three questions, the answers in `docs/design/beasts.md`, and
  the tickets they change.
- GDD Part 5, if an answer changes a rule.

**Out (do not do):**
- Anything a player can reach: no chapter, world map or delve names this battle.
  1280 gives the lair its delve, its hunt and its final numbers.
- The hunt, delve, forge, trade shop, materials' names, music picks, dialogue.
- Promising it for the trailer or the clips (0942, 0944).
- New rules or screens. If the trial can't work without one, stop and say so.

## Implementation steps

**Size:** about 80 production lines (the menu entry, the army, one measure), 250
lines of map and data, and tests; about 700 changed lines in all, plus what
moves in step 4 (`army.rs` is about 460 lines with its tests).

1. Read `beasts.md` with 1704's and 1705's answers, the code of 1096–1098 and
   their Completion notes, and 1280. Two tickets split off from those must be
   done too: 1096's (the beast table, a battle file's beasts) and 1097's or
   1705's (the beast as one picture). Add either to `blocked_by` if it isn't
   there.
2. Draw the map and write the battle. Say in a comment in the file what each
   break changes on the ground. Validate the content.
3. **The menu entry** (`crates/ui/src/debug.rs`, `TOOLS`): it opens the battle by
   its id through a small sibling of `FlowScreen::quick_battle`
   (`crates/ui/src/flow.rs`). Leave the entry out when the content lacks the
   battle (a build with no private content) or the build has no test files
   (`TEST_FILES`). `TOOLS` is a fixed list whose indices the code and tests
   name, so add it after the last one.
4. **The same army for Nick and the bots.** `field_army` and `reference_pack`
   (`crates/bots/src/army.rs`) raise a party to a level, but the game must not
   depend on `trpg-bots`. They need only `trpg-content` and `trpg-core`, so move
   them to `trpg-content` and have the bots call them there. Don't compile them
   only with the test files: CI plays the bots in a release build without those
   (`TEST_FILES`, `crates/content/src/bundle.rs`). If the move turns out big,
   write the army out in the test data instead.
5. **The bots.** Report parts broken as a measure (`crates/bots/src/measures.rs`)
   if 1096 didn't. Run `cargo xtask playtest <id> --bot all`, seeds 1–200, and
   tune the beast's HP and damage until Casual is well over the 20% floor and the
   others neither always win nor always lose. The PR gives, per bot: wins, median
   turns, parts broken in a win and damage taken. No band exists for a beast:
   don't set one.
6. Look at the fight yourself in `cargo shuyi frame-png` pictures at both
   zooms: the aim, the glow, a break changing the ground, the fall.
7. Push with checks green, then ask Nick to play the branch: `cargo run -p
   trpg-app --features private-assets`, the debug key, "Beast trial".
8. Ask the questions. Record the answers; change **1280** (it starts from this
   lair and these numbers), and file or change tickets for anything else. Then
   move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] In a debug build with the private content the menu entry starts the trial
      with the five units at the set level. Without that content there is no
      entry, and the build and its tests pass.
- [ ] What a break leaves is Nick's answer, recorded in `beasts.md`. Breaking
      the claw changes the ground, and a path opens or closes by it (a content
      test, skipped without the private content).
- [ ] The bots' table (wins, turns, breaks, damage) is in the PR.
- [ ] Nick has played it. `beasts.md` holds his answers in his words and what
      follows from each.
- [ ] 1280 names the lair's files and no longer builds one from nothing.
- [ ] No chapter, world map or delve refers to the battle (the same content
      test).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule
      11), or the PR says why its text is still right.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the menu entry is there with the battle and absent without it; the party
  the entry fields equals the bots'.
- Content: the crossing opens at the break; nothing refers to the battle.
- The bots' runs, reported in the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
