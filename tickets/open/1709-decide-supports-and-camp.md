---
id: "1709"
title: "Decide: supports and camp: how fast bonds grow, how the player sees them, what camp looks like and what it remembers"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1709 — Decide: supports and camp: how fast bonds grow, how the player sees them, what camp looks like and what it remembers

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The rules are in
[`supports.md`](../../docs/design/supports.md); 1002 built them and 1003
built the Camp screen. The game has no real pairs yet (`supports.ron` has
an empty list; 1073 fills it, and waits for the writer, 0766), so nobody
has seen any of this in play.

**The pace doesn't match the design.** Nick: "C is ok to reach early but A
should really take a long time." `supports.md` turned that into 8 to 12
points in a story battle, 2 to 5 in a skirmish, and A (180 points) after 15
to 20 story battles. But the points have no cap
(`crates/core/src/battle/supports.rs`): ten turns ended side by side already
give 10, and every fight beside the partner adds 3. One staged round in
`crates/content/tests/it/supports.rs` gives each of two pairs 7. That is a
best case; at that rate A takes about 26 turns, or 3 to 4 battles, and
stalling a won battle pays. A pair that never thinks about it gets about 1
to 2 points a battle (a rough count from the bots' recorded wins, player
phase only, so probably low).

**The player can't see it.** Nothing shows when a pair gains points
(`Event::SupportPoints` has no reader in `crates/ui`). Unit info lists only
partners with a rank already gained (`supports` in
`crates/ui/src/screens/battle/info.rs`), Camp lists only conversations
already unlocked, and the results screen doesn't say one is waiting. While
one waits, further points are lost.

**Camp is a list on black.** `crates/ui/src/screens/camp/glyph.rs` paints a
heading, a menu and a text panel; there is no picture skin. Nick was never
asked how it should look.

**Nothing is remembered.** In Classic a dead unit leaves the roster
(`Campaign::lose` in `crates/core/src/campaign.rs`) and no record stays.
Nor does the game count what a unit has done. The planned epilogue lines
will want both, and a save made before the record exists can't be filled in
later.

1073 doesn't wait for this: it goes ahead on today's rules, and follows the
answer if that comes first.

## Nick input

**Decision** (the `ask-nick` skill), two messages. The first is best asked
before 1073's pairs ship; the second may be asked in another sitting.

### First message: bonds

**The fix, told and not asked:** a pair gains at most about 12 points in a
story battle and 5 in a skirmish (tunable). Two units kept together then
reach C after 2 story battles and A after about 15, which is the design's
own table. He may veto it.

**1. Do pairs that never stand together also grow a little?**
- **A. No.** Bonds are earned by fighting together, as he decided. A player
  who never notices the system sees few conversations. Cost: none.
- **B. A little:** 1 or 2 points for each battle both finish. Over Act 1's
  21 planned battles that gives most pairs C and nothing more. Cost: small.
- **C. Enough for C, never more:** about 4 a battle, stopping at C.
  Everyone meets the first conversations, B and A stay earned; but C stops
  meaning "they fought side by side". Cost: small.

Path of Radiance counts battles fought together; the Game Boy Advance games
count turns ended side by side.

**2. Does growth show during the battle?**
- **A. No:** the results screen lists the pairs that grew. The battle stays
  quiet, but the link to standing together is easy to miss.
- **B. A small mark over both units** each time, as Fire Emblem Awakening
  shows hearts. Teaches itself, but it appears many times a battle.
- **C. A, and a mark only when a conversation unlocks.**

Cost: small to medium.

**3. While moving a unit, are the partners marked who would help from there?**
- **A. No.** The forecast's numbers include the bonus and that is all.
- **B. Yes,** while a tile is being picked, as Three Houses draws lines to
  the allies who will support an attack. The bonus becomes a choice about
  where to stand, on a map that already carries ranges, element marks and
  threat arrows. Cost: medium. Show it as a mockup on a busy turn.

**Recommendation:** 1C, 2C, and 3B if the mockup reads clearly.

**Told, not asked:** unit info lists every possible partner in the army, with
the rank or a dash, and the results screen says when a conversation waits.

### Second message: camp (picture-look mockups for each)

**4. What does camp look like?** It stays a menu in every option.
- **A. A backdrop:** the title's night meadow and campfire behind smaller
  windows. Cheapest. Cost: small.
- **B. The army around the fire:** the map sprites stand round it, the
  cursor goes from one to the next, and a mark floats over whoever has
  something new; the list is in a window beside them. Darkest Dungeon seats
  its party round the fire like this. Feels like a place; a big army is a
  crowd, and units stand unless a drawn sitting frame exists. Cost: medium.

**5. In Classic, how does the army remember its dead?**
- **A. Not until the ending.** Cost: none beyond the record.
- **B. A list at camp, "The fallen",** as XCOM's memorial wall and Darkest
  Dungeon's graveyard do: portrait, name, level, the battle. It appears only
  once someone has fallen. Cost: small (the turn and who struck the blow
  cost a little more: the battle doesn't note them today).
- **C. B, and a sign in the camp picture.** Needs 4A or 4B.

Ask with it whether someone who dies in a story scene is listed too.

**6. Does each unit keep a record of what it did?**
- **A. No.**
- **B. Three numbers in unit info:** battles, kills, times fallen. The GBA
  Fire Emblems keep battles, wins and losses for each unit.
- **C. B and a few facts:** the battle it joined in, the toughest foe it
  beat, bosses felled. More of a story, and more to fit on the page.

Cost: small to medium. It never gives stats.

**Recommendation:** 4B, 5B (5C if the picture is made), 6C.

**Or describe your own**, for each.

## Scope

**In:**
- The questions, and Nick's answers, his words verbatim: in `supports.md`
  (pace table, points, display), `look-and-feel.md` (a section for camp),
  `death-and-difficulty.md` (the fallen) and `progression.md` (the record).
  The table in `docs/design/README.md` names the ticket.
- GDD part 4 (*Supports and relationships*), part 7 (*Screens and panels*),
  part 8 (*Unit info*, the results screen) and, for 5B or 5C, part 3 (what
  happens to a fallen unit in Classic).
- The build tickets: the cap and floor; the display; the camp picture; the
  record. Other open tickets updated: 1073's *Out* line on support numbers
  (the cap comes first, further tuning after the playtest), and 1067's camp
  paint if 4 changes what the one-bit screen must show.

**Out (do not do):**
- Building any of it, or writing any line, tip or title: writing is paused
  (0766). A tip that explains supports goes on the writer's list.
- Reopening which events give points, the ranks or the bonus.
- Things to do at camp (1004), walking around in it (0060), keepsakes, any
  reward for a death, and bonuses from pairs' elements (1005).
- Whether the forecast explains its numbers, partners included: 1724.

## Implementation steps

1. Read `supports.md`, `look-and-feel.md` (*The campfire*), the Camp
   screen's code and 1073.
2. For message one, mock up questions 2 and 3 on a real battle frame
   (`cargo shuyi frame-png`; the debug Quick Battle has the test pairs of
   `assets-test/data/supports.ron`). If 1716 is done, draw over its ranges.
3. For message two, check first that every Act 1 member's bought map sprite
   has a standing frame that reads well by a fire, and that the campfire's
   pixels match the sprites' scale. Drawn frames only. Mockups go in
   `assets-private/pictures/`, never here.
4. Ask, record, update the documents.
5. Write the build tickets. Tell them:
   - the cap is counted per pair in the battle state, so a rewind takes it
     back; the numbers live in `supports.ron`. It is its own small ticket
     with `blocks: ["1073"]` if 1073 is still open. It says whether question 1's points count
     toward the cap;
   - one save change holds both the fallen and the units' counts, optional
     (`#[serde(default, skip_serializing_if = …)]`, as `battles_won` is) so
     version 2 saves still load. Three places lose a unit: the battle's
     result and `dies_in_scene` (`campaign.rs`), and a delve's loss
     (`delve.rs`). It lands before the first build that gives players a
     saved campaign (0901), so give it `blocks: ["0901"]`. Even with 5A it
     is built, for the epilogues;
   - camp's picture is a skin over `CampView` (ADR-0038, ADR-0054).

## Acceptance criteria

- [ ] All six answers, with Nick's words, are in the design files named
      above, and `supports.md`'s point table and pace table agree.
- [ ] Each answer that changes the game has an open build ticket; the cap's
      blocks 1073 (if still open) and the save record's blocks 0901.
- [ ] 1073 and 1067 say what the answers change for them.
- [ ] `cargo xtask ticket-lint` passes.
- [ ] GDD parts 4, 7 and 8 (and 3, if 5 changes it) are updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
