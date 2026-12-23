---
id: "1697"
title: "Decide: how Act 1's bosses fight, how long they stand, and how the moment looks"
type: design-decision
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1697 — Decide: how Act 1's bosses fight, how long they stand, and how the moment looks

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Five story battles
are built. Bosses are named here by their ids in `characters.ron`:
`red_captain` (Chapter 1), `hound_lieutenant` (2), `greywater_prior` (3),
`rival` (4, and again in 8), `hound_officer` (5).

**They fall in one turn.** Player attacks and casts aimed at the boss in the
24 recorded bot wins of each chapter (`crates/bots/wins/`):

| | Median attacks | Only one attack | All in a single turn |
| --- | --- | --- | --- |
| Ch 1 | 2 | 7 of 24 | 14 of 24 |
| Ch 2 | 1 | 20 | 21 |
| Ch 3 | 2 | 11 | 18 |
| Ch 4 | 2.5 | 4 | 12 |

These wins were picked by a search for wins, so people will take longer, and
a boss's losses to counters aren't counted. Tell Nick both. Chapter 5 has no
recorded wins, so nothing here measures its officer. 0848 left
"whether he falls too fast to magic" for the playtest; these are the first
numbers.

**Half HP changes nothing.** Each has a scene at half HP (`HalfHp` in
`crates/core/src/battle/triggers.rs`), which can only play a scene, and
doesn't play when the same blow fells him. In Chapters 2 to 5 he gives an
order in it, and nobody on the map obeys. In Chapter 5 the officer is
optional: beating him gives EXP, and the boats still come.

**No rule of their own.** They differ by class, stats and tile. None has a
passive: those come from mastering a class, and `characters.ron` has no field
for one. 1681 makes them use the signature moves they already have.

**They can't answer a shot.** The bosses of Chapters 1 and 2 and of the two
side quests never leave their tile (`Stationary`) and reach only the next one.
Bows and most spells reach two. In 11 of Chapter 2's 24 wins every attack on
the boss came from two tiles away; in Chapter 1, none did. While his
bodyguards live they usually reach the shooter.

**The moment looks like any other.** `Role::Boss` changes no pixel of the
map, side panel or fight.

Of these findings only the one about shots had a second check, so step 1
counts again. Not needed for the Act 1 playtest, which is itself good
evidence.

## Nick input

**Decision** (the `ask-nick` skill), in two sittings: questions 1 to 3, then 4,
5 and the officer (the end of question 2). Show the table, and one staged position per question with its numbers
(picture look, private pictures). Chapter 1's boss is left alone unless he
says otherwise: his fight is the first lesson, and he has played it over
several rounds.

### 1. How long should a boss stand once you reach him?

- **A. About two turns, by numbers:** more HP and Res, set by the bots.
  Chapter 4's boss was made hard to put down this way. Cheapest. Downside: a
  bigger number is not a more interesting fight. Cost: data and a balance run.
- **B. About two turns, by the ground:** he stands on a fort, gate or throne,
  or where only one or two of you can reach him, like Fire Emblem's bosses on
  their thrones. (Our forts and thrones don't heal; that was decided.)
  Downside: missing him over and over is dull. Cost: map data and a balance
  run.
- **C. A second HP bar:** the blow that empties the first stops there, and he
  gets his turn, like Fire Emblem Engage's Revival Stones. Always survives one
  round, and his half-way moment is always seen. Downsides: the biggest build
  (rules, forecast, HP bar, AI, bots: 400 lines or more), and a strong attack
  is partly wasted.
- **D. As now.** Good positioning is paid with a quick kill.
- **Or describe your own.** It can differ per boss.

**Recommendation:** A for Chapter 2's boss, with C kept for one or two late
bosses so that it stays special. 0082's question 3 may set him farther back
instead: if it is answered, start from that.

### 2. Does something real happen on the map when he is half beaten?

- **A. His order is obeyed,** once: some of his men leave their posts, close
  in or go for a house, or a listed group arrives now. Fire Emblem maps often
  bring reinforcements on an event. The scenes already say it. Downside: a
  fight can turn when you thought it won, so it must be fair. Cost: about 400
  lines, then each battle's data and bands.
- **B. He changes:** a stronger attack or a stance from then on, as Hades'
  bosses do. Downside: seen only if he survives to use it, so it needs
  question 1. Cost: about 200 lines.
- **C. As now,** a scene.
- **Or describe your own.**

**Recommendation:** A.

**The officer** (ask in the second sitting): what does beating Chapter 5's
optional officer do? *The boats that haven't come yet don't come* (recommended; a
real choice between sitting tight and going out; about 100 lines); *his men
fight worse*, hit and avoid −10, like the leadership stars of Fire Emblem:
Thracia 776; *he drops something*; or *nothing, as now*. No enemy falls
because another did: this isn't the kill cascade he turned down. Say so.

### 3. Does each boss have one fighting rule, shown on his info screen?

- **A. Yes, one named skill each.** Three Houses' Death Knight is known for
  Counterattack. You read it, then plan. Downside: one more thing to read, and
  each has to be balanced. Cost: about 200 lines and data.
- **B. The same rule for all:** half damage while a bodyguard stands next to
  him. Simple, and it gives his guards a purpose. Downside: every boss is the
  same puzzle. Cost: about 100 lines.
- **C. No:** class, stats and signature moves (1681) are enough.
- **Or describe your own.**

**Recommendation:** A, from Chapter 2 on. Starting ideas to react to, numbers
*tunable*:

| Boss | Idea |
| --- | --- |
| Ch 2 | His men within 2 tiles hit better (+10): clear them or draw them off |
| Ch 3 | Res +5 on his seat: blades do better than spells |
| Ch 4 and 8, the rival | *Strike and step away*: up to 2 tiles after attacking, so corner him; or *duelist*: he strikes first when hit up close, so shoot him |
| Ch 5 | He may move 1 tile after attacking: keep the door plugged |

The rival needs one style for **both** battles, plus what grows in the second:
one more trick, or bigger numbers. Tell Nick that stepping away after an
attack is what he left out for units in general (`turn-structure.md`: only
certain skills allow it). A style should cost him some HP or Def.

### 4. What does a boss who never leaves his tile do when shot from out of reach?

- **A. One or two later bosses carry a weapon that reaches 1 and 2 tiles,**
  like the Hand Axes and Javelins of Fire Emblem's bosses. Downside: the game
  has no throwing axe yet, so it is a new item. Cost: data and a balance run.
- **B. He comes off his tile** after whoever he can reach, then goes back,
  giving up his ground's bonus: luring him out becomes a tactic. Downside: it
  reverses "bosses stay put", and the danger zone must show his walk. Cost:
  about 100 lines and a saved flag.
- **C. As now.** Archers and mages earn their place this way, and it is
  ordinary Fire Emblem play.
- **Or describe your own.**

**Recommendation:** A for Chapter 2's or a side quest's boss. 0082's question 5
asks this about Chapter 2's boss: if it is answered, use that and don't ask
about him again; if not, write this answer into 0082.

### 5. How does the moment look? (short moving mockups)

- **A. A name card at the first clash:** the fight holds for about a second
  with his portrait, name and class, once a battle, skippable. Borderlands
  freezes on a boss with his name. Cost: about 200 lines.
- **B. His own frame:** the fight's window has a different border and a longer
  HP bar whenever he is in it. Always visible, never slows you down. Downside:
  less of an event. Cost: about 150 lines.
- **C. As now.**
- **Or describe your own.**

**Recommendation:** A. Show with it a small sign for the half-HP moment (a
flash on the units that react; a banner would be new text, which waits for the
writer) and, at his fall, his men turning before they run.
The killing blow's own slow motion is 1715's question. In either order, show
both together so that they fit.

## Scope

**In:**
- The re-count, the mockups, both sittings, and the answers with Nick's words
  in a section *Bosses* of `docs/design/turn-structure.md` (1, 2, 4),
  `combat-arts.md` (3) and `look-and-feel.md` (5), each rule with a worked
  example, and the `docs/design/README.md` row. What tells the story (whose
  order it is, what it leads to) goes in the private `story/design/` files
  instead, through the `content-change` skill.
- GDD Part 3 (*Enemy behavior*, the boss rules), Part 5 (a boss's skill) and
  Part 7 (the look), through the `content-change` skill.
- Build tickets (`write-ticket`), and what he picks for Chapters 6 to 8 added
  to 0852, 0853 and 0854. If one of those is already built, a ticket for it.

**Out (do not do):**
- Any code or battle data; new or changed script lines (0766).
- Chapter 3's seat and the enemies around it (0084, 0868): question 1 leaves
  that boss out, and an answer to 2 that moves his men goes to 0868.
- Chapter 1's bands (1693); a boss's own element (1692); ordinary enemies'
  orders (1694); a mark on the map (0091, 0095); beasts (1704).
- Heavy blows warned a turn ahead (too close to showing the enemy's turn). A
  second music track (`audio.md`: one per battle). Drifting effects at his
  fall, which Nick disliked (`look-and-feel.md`). Motion faked on still art.

## Implementation steps

1. Count again: in each `crates/bots/wins/chNN.ron`, the `Attack` and `Cast`
   commands whose target is the boss's unit id (20, 11, 18 and 19 in Chapters
   1 to 4 today), the turns they fall in, and the distance to a boss who
   doesn't move. If 1698 is done, its playtest
   report also gives the turns a boss lasts and the share of damage he took
   from out of his reach; a better number than the wins. Say in the notes
   what changed, and whether 1681 or 1444 landed since. Drop a question the count no longer
   supports.
2. Read `ai.rs`'s module docs, `triggers.rs`, `combat-arts.md` (*Enemies:
   bosses only*) and the five battle files; the half-HP scenes' text only to
   see which orders fit, never to quote them.
3. Mockups, first sitting, record. Second sitting, record.
4. File the build tickets. They must say: orders and stopped reinforcements
   are ordinary events, so rewinds, saves and replays keep them; a boss's
   skill shows in unit info and the forecast like any other; the look is a
   flag in the view, painted by every skin (ADR-0038, ADR-0054); a hold obeys
   skip and fast-forward. Each battle changed goes back to its bands with its
   wins recorded again: one pass with 1444, or with 0876 for Chapters 3 to 5.
5. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] The five answers, and the officer's, are in the design docs in Nick's
      words, per boss where they differ, with every number marked *tunable*.
- [ ] 0082 and this ticket say the same about Chapter 2's boss.
- [ ] The rival's style is written once, for both his battles, and 0854 says
      what grows.
- [ ] The Completion notes hold the new count.
- [ ] A build ticket exists for each answer that changes the game, with step
      4's points; 0852 to 0854 are updated.
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11).
- [ ] No script line is quoted, and no picture of the game is committed here.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build tickets name their own; one of them adds
  to the bots' report how many attacks and turns a boss lasts (1698's pace
  report, if it is done).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
