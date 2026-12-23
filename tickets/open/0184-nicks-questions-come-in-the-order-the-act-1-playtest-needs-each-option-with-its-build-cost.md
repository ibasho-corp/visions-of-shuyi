---
id: "0184"
title: "Nick's questions come in the order the Act 1 playtest needs, each option with its build cost"
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"] # its first three questions decide which tickets the playtest waits for
nick_input: decision
completed:
---

# 0184 — Nick's questions come in the order the Act 1 playtest needs, each option with its build cost

## Context

Many tickets on the way to the Act 1 playtest (1064) wait for an answer from
Nick, and he answers fast once asked: 0080 and 0081 waited about 314 hours
and took minutes. 0079, 0082 and 0084, filed on 2026-11-08, are still
unasked. Five retros said so
([the first](../../docs/research/retro-2026-11-17-prs-616-735.md), T4;
[the last](../../docs/research/retro-2026-12-14-prs-958-1026.md)).

This ticket is the sitting with him. Three questions come first because each
can take tickets off the playtest: the writer hire, the Playdate, and how
many chapters need their ambience (1398). On 2026-12-22 about 130 open
tickets were on 1064's chain (every open ticket reached from 1064 through
`blocked_by` and, read the other way, `blocks`), and these three decide
about 45 of them.

No option says what it takes to build either: his key-cap pick (0250) became
about 6,400 engine lines and a ticket the playtest waited on. He takes no
technical questions, so a cost is said in design terms: how big the job is,
and whether the playtest waits longer.

Nick, 2026-11-24: ask the waiting ones "later", in a session of their own;
no fixed cap on questions, but don't flood him: group what belongs together
and use judgment.

1742 owns the parts that need no answer: the first four rules in the
`ask-nick` skill, *Nick's queue* in `docs/ROADMAP.md`, and a stale number in
`terrain.md`. **Either order.** If 1742 is done, keep its queue and change
it only to match his answers; if not, 1742 writes the queue from them.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): rewritten as the
sitting alone, with today's facts and the exact edits for each answer. The
numbers of questions 1–10 are unchanged, because other tickets name them.

## Nick input

**Decision** (`ask-nick`), each question with options plus "describe your
own".

- **Message 1, what the playtest includes:** question 1, question 4 and
  1398's own question (asked from 1398, recorded there). With question 1 go
  0773's two questions about the writer's tools, if the message stays short;
  else in the next one.
- **Message 2:** the bundles below in plain words, and one question: "Take
  them in this order, or your own?" Recommend this order. It is an order
  and not a cap: he may stop, skip or reorder at any point. List the
  setup steps that are ready too, each with a time estimate, and propose
  that 0090 (the script preview and the demo's settings) becomes a technical
  decision of ours. He may say no.

Questions 2, 3 and 5–10 go with the bundle or time each names. All ten carry
their facts and costs and **no recommendation**: they are his calls. Check
every id, count and "open" below against `tickets/open` on the day it is
asked. The scale for a cost: *small* is data or ticket edits only; *medium*
a new rule or menu line in one ticket; *large* a new screen, engine work or a
new ticket the playtest waits on. Say it in design words. Quote his words,
dated, in the home ticket named; the design write-up stays with that ticket.

### The questions

1. **The writer hire (0766): a date, or a playtest without it?** Facts: he
   answered 0766's six questions on 2026-11-14 and has posted the ad. What
   is left is sending the packets (0774 lands before the first one), the
   entries that come back, and his pick. Eight open tickets list it in `blocked_by` (0077,
   0719, 0726, 0757, 0772, 1073, 1083, 1084), and 0755 and 0756 wait through
   0719 and 0726. 1073, 1083 and 1084 hold up the playtest, so today the
   playtest waits for the hire. Act 1's support pairs and camp events are
   empty tables until then. Options:
   - **Set a date** for 0766's packets and pick. Small to start; waits: yes,
     until the writer delivers the scenes of 1073, 1083 and 1084.
   - **Play without the new scenes:** Act 1 on the current script, without
     supports, camp events or the Hollis, Rue and Maud side quests, which
     follow the hire. Small (ticket edits); waits: no.

   **Askable now, whatever he says:** the questions in 1083's own *Nick
   input*. They need no writer. Depending on his answers, 1009 (recruiting
   by quests) comes before 1083. Home: 0766 (the date) or 1064 (the blockers); 1083.
2. **Voices after Chapter 1 for the playtest?** Facts: 120 clips (96
   Chapter 1, 24 the guide), about 8% of about 1,140 voiceable lines;
   Chapters 2–8 and both side scripts have none, and a missing clip is
   silence (`docs/voice.md`). Neither 0077 (the voices after Chapter 1)
   nor 0757 (making them) is on 1064. Options:
   - **Chapter 1 voiced, the rest silent.** Small; waits: no.
   - **Voice Chapters 2–8 on the current script**: 0077's listening
     round, then 0757; lines the writer rewords are made again later by
     the same tool. Large; waits: yes.
   - **Voice them after the writer's rewrite**: waits on question 1.
   Home: 0077, then 0757.
3. **Does Act 1 have promotion, and if so where do seals come from?**
   Facts: promote and reclass are built (the rules and the screen,
   touched by 18 tickets) but open only from the debug menu. Three seals
   exist (tier 2, tier 3, reclass), and no shop, battle, chest, world map
   node or chapter gives one. 0606 adds the menu entry but leaves seal
   sources out. `docs/design/progression.md` has "a separate seal per
   tier, rarer at higher tiers" and no source.
   What "no promotion" means for the player, worked out from the rules,
   not from a recorded campaign:
   - A fighter's main weapon starts at rank D and reaches C after about 9
     or 10 combats. A first-tier class stops there (Mage and Cleric stop
     at D).
   - A class is mastered in about 6 battles, and its points stop there.
   - Act 1 has 12 battles everyone must fight and about 21 with the
     optional ones. So for someone who fights in every battle, both bars
     are full for roughly half of the act; character levels go on.
   - Out of reach without a promotion: the 15 Combat Arts of ranks B, A
     and S (of 30 with a rank), 30 of the 48 class skills, and all 33
     classes of tiers 2 and 3. (An enemy may still have them, and so may a
     recruit who joins in a tier-2 class.)

   Options:
   - **A few seals placed by hand from Chapter 5 on**, as rewards of
     chests, side quests and skirmishes, one unit at a time, as Fire
     Emblem: The Blazing Blade hands out its promotion items. Who goes
     first is a choice, but the rest wait. Medium (0606 plus the seals in
     the data); waits: yes, a little (0606 is already on 1064).
   - **One promotion for everyone at a story beat** late in the act. One
     big moment, and nobody is left behind; less to choose, and a unit
     that hasn't mastered its class needs a rule. Medium; waits: yes.
   - **No promotion, but a small further reward:** a mastered class keeps
     paying something small, or first-tier classes may reach rank B, which
     opens five more arts. It changes a cap he already decided. Small to
     medium; waits: yes, a little.
   - **No promotion and no change:** the bars stay full, and 0606 and
     1067 drop promotion. Small; waits: no.

   Tell the build ticket: the bots' reference army promotes itself at
   level 13 (`PROMOTES_AT`, `crates/bots/src/army.rs`). No built battle
   fields it above level 12, but Chapters 6 and 7's skirmishes and side
   quests (1083, 1084, 1090) may, and would then be balanced for an army
   the player can't have. Until he answers, their `bots_army` stays at
   level 12 or lower, or must not promote; if the answer is no, the bots
   need a switch that turns promotion off for Act 1.
   Show 0606's facts with these (its *Context*: what a promotion is worth,
   who can reach it, the missing art). Home: 0606 (its *answer-first*
   question).
4. **Is the Playdate part of the 1064 gate, or a later pass?** Facts, with
   both of his decisions side by side: on 2026-10-21 (ticket 0129) he put
   the Playdate on the gate. On 2026-12-12 (ticket 1480,
   `docs/design/look-and-feel.md`, *Which look the game is*) he said:
   "playdate is a hopeful target but should not make up a huge portion of
   the GDD". That entry is about how the game is described and keeps the
   Playdate's tickets open; it doesn't say whether they gate the playtest.
   Show it as context, not as an answer.

   Fifteen tickets gate 1064 for the Playdate: 1046, 1051, 1057, 1058, 1059,
   1060, 1062, 1067, 1068, 1069, 1075, 1076, 1178, 1260 and 1746 (1077 no
   longer does). 1051 changes shared code, but the PC and the web gain next
   to nothing from it. 0512, mostly PC work, also has a run on the device.
   Options:
   - **Keep it on the gate** (as now). Cost to him: the measuring runs
     on his Playdate (1057's, which can serve 1051 too, then 1059's, 1068's
     and 0512's) and three decisions (1062, 1075, 1178). Waits: yes, for
     those 15.
   - **Web first, the Playdate after:** he plays Act 1 in the browser, and a
     later play-through on the Playdate gets a ticket of its own. Small
     (ticket edits); waits: no.

   Home: 1064.
5. **Art for the Swordsman, the Shadowblade and indoor, fort and bridge
   battle backdrops.** Facts: of about 250 placed units, 32 Swordsmen, 9
   Brawlers and 1 Shadowblade (Dace) draw the fallback figure in the
   default Pictures look. The Brawler's art was decided (`martial03`) and
   0878 imports it; the Swordsman is missing from look-and-feel's
   *Fighters with no Tiny Tales art* table. Backdrops exist only for
   mountains, so fights indoors show an open field: Chapter 4's hall and
   kitchen have the most, then Chapter 3's abbey rooms, the tithe barn of
   Tamsin's side quest and the inside of Chapter 5's house. So does every
   fight on a fort or a bridge tile, Chapter 1's boss fight included
   (Harl stands on the fort). 2 of the 8 bought backdrop sets are imported
   and none is indoors. The indoor, fort and bridge backdrops are asked as one
   question. Options for each (picks from art already owned, a new
   free or bought pack, or the fallback for the playtest; for the
   Shadowblade, also Dace's own art): small for owned art, medium for a
   new pack search; waits: no for the fallback. An interior picture
   takes one more job, whichever art it is: the game picks a backdrop by
   the kind of ground, and rooms, Chapter 5's rooftops and boat decks are
   the same kind today, so one picture for "floor" would put a room
   behind fights on roofs and boats too. Telling them apart (their own
   kind of ground, or a backdrop chosen per map) makes the interior
   picture medium, not small; fort and bridge pictures don't need it.
   Home: 0878.
6. **The portraits left, as one batch** (setup, not a decision, but for
   0881). Steps, each with a time estimate (the session times the first and
   corrects the rest): 0881, a second look at Hendry's combat picture, then
   buy one pack if he picks one and build his face; 0862, buy one $3 pack
   and build Gil's face; 0866, download one free pack and build Hedda's and
   Ragna's faces; 1750, build Oriel's and Crane's faces, and the
   undercroft warden's if he wants one. Six faces, or seven. Home: the four
   tickets.
7. **Park the post-launch decision tickets?** Facts: 0046–0054 and 0086
   are 10 tickets and gate nothing on 1064. Two are much smaller to build
   than the rest: Replay with "Move on?" (0046's first half; the game can
   already start a battle over) and the harder modes (0049, Ironman).
   Options, all small, waits: no:
   - **Keep those two ready** for the first session after 1064 and
     **park the rest** (marked so ticket sessions skip them until Nick
     reopens one; 0181 defines the marker).
   - **Park all ten.**
   - **Leave them** as now.

   Home: each ticket, through 0181's marker.
8. **0042 (the Japanese font, names, the title), after 0766.** Facts:
   0042 has no blockers and gates 0718 only; the Japanese translation (0719)
   waits on the writer anyway. Options: ask it right after question 1, or
   later. Small; waits: no (not on 1064's chain). Home: 0042.
9. **Does the Playdate speed work (1057, 1068, 1078) wait for 1170?**
   **Skip it if question 4's answer is web first.** Facts: 1170 moves the
   game onto the engine's Playdate backend and deletes much of
   `crates/playdate`, the code those three tickets would speed up. Options:
   **1170 first** (no speed work lost; the device runs wait one ticket) or
   **speed work first** (part of it redone after 1170). A ranking call, not
   a design one; asked only if Nick wants a say. Home: 0182's order.
10. **The save screens' own keys (0259).** Rebinding End turn also moves
    Import today. 0259 asks which default keys the save screens' file
    actions get. Low: it gates nothing on 1064. Home: 0259.

### If he says X, edit exactly this

| Answer | Edits |
| --- | --- |
| **Question 1: a date** | 0766 gets the date and his words. Nothing leaves 1064. |
| **Question 1: without the new scenes** | Remove `blocks: ["1064"]` from 1073, 1083, 1084 and 1067. Remove those four from 0512's `blocked_by`. 1067 stays parked behind 1073, with no stand-in content (Preparations is 1746's and doesn't wait). If Act 1 promotes (question 3) and the Playdate stays on the gate, move 1067's promote and reclass paint to a ticket of its own that blocks 1064. In 1064, replace the sentence on the writer question with his answer, and put supports, camp events and the three side quests on its "known to be unfinished" list. Check that the quests' places stay hidden on the world map (`NotBuilt`). |
| **Question 2: Chapters 2–8 on today's script** | Take 0766 out of `blocked_by` in 0077 and 0757, and give 0757 `blocks: ["1064"]`. |
| **Question 3: any promotion** | The answer in 0606, which builds it, and a content ticket for the seals if he wants them (`write-ticket`). |
| **Question 3: no promotion** | 0606 and 1067 drop promotion; 1001 says so. |
| **Question 4: web first** | File "Nick plays Act 1 on his Playdate" (type playtest): the `.pdx` build, the sideload steps, 1050's two questions (the enemy's pauses, start-up) and 1064's Playdate acceptance box, all moved out of 1064. On the 15 tickets, change `blocks` from 1064 to the new id (1746 also drops 0512). Remove 1051, 1067, 1068 and 1069 from 0512's `blocked_by`. Move 0512's Playdate run to a ticket of its own that blocks the new one, and set 0512's title and `nick_input` to match. Retitle 1064 "Nick plays Act 1 on the web; feedback becomes tickets" and reword its Nick input, build steps and criteria. Skip question 9. |
| **Question 4: on the gate** | File nothing. Ask only whether 1059 (50 frames a second, past 1057's steady 30) can come after the playtest. |
| **Question 5: art picks** | 0878's exceptions, or an import ticket if 0878 is done. |
| **Question 7: park** | 0181's marker on the tickets he parks. |
| **Question 9: an order** | 0182's order. |
| **1398: any answer** | 1398's own Scope lists the tickets for each of its three answers. |

If both question 1's second option and web first are picked, 1067 gets the
new playtest's id in `blocks` and leaves 0512 once.

### The bundles, in order

Each question is asked and recorded in its own ticket's session; a bundle
shares one setup. Tickets marked * were filed by the full audit and sit
where they fit.

1. **Battles.** 0084, then 0082 with 0094 (0082 asks for the same pictures
   of the same village), 0079 and 0074, and 0870 once 0333 is done. The
   element rules and the act's difficulty before the balance passes: 1692*,
   1702*. The next chapter's own questions: 0852, and 1711* for the side
   battles; 0853 and 0854 ask theirs when each is ready. 0876's question on
   the two road skirmishes, any time before it retunes them. 1474's door
   kinds once 0337 and 0338 are done, and after 0084. Releases 0332, 0867
   and 0868, and 1444.
2. **Flow and teaching.** 0098 with 0927; question 3 with 0606; 0860, 1074
   and 1081; 1709* if question 1 keeps supports and camp events in;
   1725*, then 1478 once 1444 is done; 0847. Releases 0880 and 0536.
3. **One picture page.** 1726* (the tileset, which 1363 to 1366 wait for);
   0091, then 0095 (both are about telling units apart); 1716*; 0741, 1082,
   0881 and question 6; question 5 with 0878's picks and 0735. Releases 1313.
   If he keeps the drifting effects on the gate (1398), 1363 to 1366 follow
   1726.
4. **One listening page,** with a volume slider for each layer: 0742 and
   1385, and 0028 (it gates only 0473, off the playtest's chain, but shares
   the page). Question 2 goes here. If he keeps ambience on the gate, 1325
   to 1328 join it.
5. **After the playtest's questions:** windows, on one mockup rig (1386,
   1387, 1388); then questions 7, 8 and 10.

## Scope

**In:**
- The two messages above, his answers in the home tickets, and the table's
  edits.
- A cost line under each option of 0079, 0082, 0084, 0091, 0094, 0095 and
  0098.
- Two more rules in the `ask-nick` skill, and one sentence in `AGENTS.md`
  (step 5).
- *Nick's queue* and *Act 1 critical path* in `docs/ROADMAP.md`, only where
  an answer changes them.

**Out (do not do):**
- Answering for Nick, or recording a design answer beyond his words in the
  home ticket.
- 1742's four rules of the `ask-nick` skill, the queue's rewrite and the
  `terrain.md` number (1742).
- Ranking ready work or a command for it (0182); the intended Act 1 share
  (1508).
- Asking the bundles' questions here: each has its own ticket.

## Implementation steps

1. **Refresh.** With a throwaway script (not committed), or 0182's command
   if it is done, list the open questions on 1064's chain, following
   `blocked_by` and `blocks`. Correct every id, count and fact above; drop
   what is decided; put a question filed since in the bundle it fits.
2. **Cost lines.** Under each option of the seven tickets in Scope, one
   line: `What it takes: small | medium | large; the playtest waits longer:
   yes | no`. Judge it from the ticket that builds it (0332, 0867, 0868,
   1313, 0880; 0091 and 0094 say their own) and the code it names. Where an
   option already gives a cost in other words, make it this line.
3. **Message 1.** Then make the table's edits for each answer in the same
   PR, record his words, and run `cargo xtask ticket-lint`.
4. **Message 2.** Record the order he picks in *Nick's queue*.
5. **Two more rules in `ask-nick`,** beside 1742's:
   - *Feedback rounds:* the session that files a round of Nick's feedback
     asks that round's decisions in the same sitting or the next.
   - *Small gaps:* a session that fills a small gap in a way that changes
     gameplay doesn't ask; it tells Nick plainly what it chose and where. Say
     the same in one sentence of `AGENTS.md`, rule 3.

   Then run `pwsh -File scripts/sync-agent-skills.ps1`.
6. If he answers only some questions, finish with those and file the rest as
   one follow-up ticket that keeps the question numbers.

Expected size: about 200–350 changed lines, most of them one-line ticket
edits.

## Acceptance criteria

- [ ] His answers to questions 1 and 4 and to 1398 are quoted, dated, in
      their home tickets.
- [ ] The table's edits for those answers are made. After "without the new
      scenes", nothing 1064 waits on waits for 0766. After "web first", none
      of the 15 Playdate tickets is on 1064's chain. The PR shows the
      chain's count before and after.
- [ ] Each option of 0079, 0082, 0084, 0091, 0094, 0095 and 0098 has a
      *What it takes* line.
- [ ] *Nick's queue* has the order he picked.
- [ ] `ask-nick` has the two new rules, `AGENTS.md` rule 3 has its sentence,
      and `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] A design rule he changed is in the GDD (`assets-private/gdd/`,
      AGENTS.md rule 11), or the PR says none changed.
- [ ] No question is answered that he didn't answer.
- [ ] `cargo xtask ticket-lint` passes. All gates in the `run-gates` skill
      pass.

## Tests required

None (process and docs): `cargo xtask ticket-lint` and the skill sync check.

## Completion notes

*(Filled in by the session that completes the ticket.)*
