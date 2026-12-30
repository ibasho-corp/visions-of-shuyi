---
id: "0876"
title: "Chapters 3 to 5 in their bands: the closing balance pass before the bots play all of Act 1"
type: tuning
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0534", "0333", "1444", "1474", "1634"]
blocks: ["0512", "1064"]
nick_input: answer-first
completed:
---

# 0876 — Chapters 3 to 5 in their bands: the closing balance pass

## Context

The bots measure each battle against the bands of `targets.ron`
(`cargo xtask playtest <battle> --bot all`). Chapters 3 to 5 and their two
guards have left their bands again and again as rules, armies and
recordings changed: this is the fourth back-in-bands ticket (0524, 0855,
0529), and the third one's tuning lasted six days. So this one runs
**once, last**: after every ticket that changes these battles or the army
that fights them, and before the bots play the whole act (0512).

**What it waits for:**

- **1634**: the bots learn their own item limit. Success allows Normal 3
  items and Hardcore 1, the bots don't know it, and a try won with nobody
  dead fails for one Potion too many (Hardcore in CI run 50604723422:
  ch05 won 50 without a loss, 33 counted).
- **0534**: the bots' army repairs and shops at Preparations. Its tables of
  Chapters 3 to 5 are this ticket's starting point.
- **0333**: how armor is got through.
- **1444**: enemy casters, healers and kegs in Act 1's battles. It keeps these
  five winnable and leaves their bands to this ticket.
- **1474**: barricades, doors and ledges on Chapters 3 to 5's maps.

**0332, 0867, 0868 and 0870** also change these battles or their armies.
Each hangs on an answer of Nick's, so none is a blocker, but any that is
done or ready goes first.

**Measure first.** If nothing is left out of band, write the numbers in
`docs/playtesting.md`, tune nothing, and propose to Nick in the PR that
the rest of this ticket is closed (the road skirmishes' question below
still needs its answer).

**The numbers so far are history, not a target.** Every blocker above
changes them. Success, Casual / Normal / Hardcore, seeds 1–100, newest
first; ✗ is out of the band, ⚠ maybe:

| When | ch03 | aldwater | ch04 | salt_road | ch05 |
| --- | --- | --- | --- | --- | --- |
| The bands | 30–55 / 50–75 / 50–75 | 70–100 / 70–95 / 70–95 | 30–55 / 50–75 / 50–75 | 70–100 / 70–95 / 70–95 | 40–70 / 50–75 / 50–75 |
| `main` with the element system (2026-12-19, run 50548287518) | 50 / 61 / 65 | 98 / 84 / 91 | 56 / 48 / 51 | 99 / 78 / 90 | 42 / 40 / 33 |
| `main` just before 0528 (run 46811154181) | 79 ⚠ / 74 / 48 | 98 / 87 / 93 | 57 / 37 ✗ / 45 | 100 / 86 / 95 | 51 / 45 / 31 ✗ |
| After 0864 | 68 ⚠ / 70 / 42 ✗ | 100 / 50 ✗ / 80 | 50 / 32 ✗ / 31 ✗ | 100 / 94 / 96 ⚠ | 51 / 15 ✗ / 11 ✗ |
| Before 0864 (run 44126999009) | 60 ⚠ / 81 ⚠ / 55 | 100 / 89 / 90 | 52 / 50 / 51 | 98 / 94 / 93 | 62 / 52 / 71 |

In the first row, Normal and Hardcore are too hard in ch05, and ch04 is at the
edge. It was played with the element system, since removed (1769), so it is
only a record: run them again. CI's report marks Chapter 5 as a hold; its
median is 9 to 10 turns.

**What moves the armies:** the bots start each battle from their own
recorded wins, 24 lines a battle in `crates/bots/wins/` (0531). The UI's
replay fixtures (`crates/ui/tests/it/fixtures/*_winning.ron`) move no
army (`docs/playtesting.md`, *Recording the lines*).

**How the enemies wait** (0528): a `Guard` on open ground comes at the
party once one of them is within two of its moves; one on good ground
holds, and bodyguards are `Hold`. In Chapter 3 the landing's two, the
courtyard's four and the reliquary's archer close in; the gate's pair
holds.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the closing
pass, with its blockers, and the bots' lines recorded before the
fixtures.

**The two road skirmishes are over in two turns.** In the 24 recorded
wins of each (`crates/bots/wins/aldwater.ron`, `salt_road.ron`) the
median is **2 turns**; only 8 and 7 of 24 reach a third. Both are
required fights with Preparations, 8 of ours against 6 and 5, on 18×12
maps, with the nearest enemy 3 tiles away at Aldwater and 5 on the Salt
Road. The bands judge success only, so a two-turn walkover passes. Those
wins were picked by a search for good wins; the persona bots, which play
more like people, take a median of 3 (run 50548287518), and people take
longer. Random skirmishes have
a target of about 3–6 turns (`world-structure.md`); fixed ones have none.

## Nick input

**Answer first**, for the two road skirmishes only. Ask one question (the
`ask-nick` skill) before retuning `aldwater` and `salt_road`, with a
`frame-png` picture of each map's start (picture look, private) and the
turns above. Tell him that the 2 comes from picked wins and that people
take longer. Chapters 3 to 5 don't wait for it.

**What should the two road skirmishes become?** (It can differ per map.)

- **A. Start farther apart, with a second group on turn 2 or 3.** The
  fight has a second half, as many Fire Emblem maps do with
  reinforcements. Downside: more walking first, and a group that arrives
  behind you can feel unfair. Cost: data only.
- **B. A different goal:** hold the bridge for some turns, or get everyone
  past the post. Both rules exist (Survive; everyone out, one by one).
  Into the Breach keeps its missions short with a fixed number of turns.
  Downside: a hold can't be won faster by playing well; leaving gives no
  EXP, and "everyone out" is planned as Chapter 6's new rule, so it would
  arrive early. Cost: data and the bots' runs; the scenes around the battle must
  still fit (new lines wait for the writer, 0766).
- **C. Fewer places for our units:** 5 of 8, so 5 or 6 enemies are a real
  match. Fire Emblem Heroes makes very small maps work with four a side.
  Downside: three units earn no EXP. Cost: data only.
- **D. Keep them short:** a quick fight between two big ones. Cost: none.
- **Or describe your own.**

**Recommendation:** A for Aldwater and B for the Salt Road, so that the
two don't play alike.

Ask with it: **should each kind of battle have a rough length?** For
example skirmish 3–6 turns, story battle 6–10, finale 10–14. It would only
be *reported* beside the bands, never a failure and never a par for one
map (he turned par numbers down, `playtest-bots.md`).

Nothing else is asked, and nothing is checked after merge: the bots'
reports in the PR (as 0529 and 0855); what is left to judge by playing
goes under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- The question above, and Nick's words and the rule in
  `docs/design/world-structure.md` (*Fixed skirmishes*; the lengths, if he
  wants them, in `playtest-bots.md`).
- `aldwater.ron` and `salt_road.ron` as he answered. If the chapters are
  done and he hasn't answered yet, land them alone and file the two
  skirmishes as their own ticket (`write-ticket`), `blocks: ["1064"]`.
- **First:** measure, and find why Normal and Hardcore fall in Chapters 4
  and 5 (the `try` lines: who falls, to what, on which turn; the items),
  as 0529 did. A bot fault is fixed in the bots, never by changing the bands.
- Then bring whichever of ch03, aldwater, ch04, salt_road and ch05 is still
  out inside its bands, or as near as the levers allow, by the battles' own
  numbers (`cargo shuyi autobalance --stage <battle>`, or by hand).
- Record again, after each battle that changed:
  1. **The bots' lines:** `cargo xtask bot-wins <the earliest battle
     changed>`. It records that battle and every later one. Commit
     `crates/bots/wins/`.
  2. **The UI's replay fixtures**, only where a `*_winnable` test fails
     (`ch03_winnable::record`, `ch04_winnable::record_aldwater`,
     `ch04_winnable::record`, `ch05_winnable::record_salt_road`,
     `ch05_winnable::record`).
- The new numbers in `docs/playtesting.md`.

**Out (do not do):**
- Chapters 1 and 2, and Tamsin (0864, Nick's decisions).
- The bands, the success rules (`targets.ron`) or CI's rule for a blocked
  battle: they stay as they are.
- How the bots build, repair and equip the army (0531, 0534, 1634): tune
  against it.
- The other tickets' own changes to these battles (0333, 1444, 1474, 0332,
  0867, 0868, 0870).
- The report's intervals (0532). Either order: if 0532 is done, a band
  is met when no ✗ or ⚠ shows; if not, check both seed ranges as below.

## Implementation steps

1. Read `docs/playtesting.md` (*The army*, *Recording the lines*, Chapters
   3–5) and the Completion notes of 0529, 0534, 1444 and 1474. If 0332,
   0867, 0868 or 0870 is ready, say so and let it go first. Ask Nick the
   road skirmishes' question. Run the five battles: that day's numbers are
   the start, not the table above.
2. `cargo run --release -q -p xtask -- playtest ch05 --bot hardcore` and
   `… ch04 …`; read the tries that fail.
3. Fix a bot fault if there is one (with a test in `crates/bots`) and
   measure again. Only then tune the battles, earliest first: a change to
   Chapter 3 moves the later armies once `cargo xtask bot-wins ch03` has
   run, so record before judging Chapter 4.
4. Check seeds 101–200 too (`--seed 101`).

## Acceptance criteria

- [ ] The PR has the five battles' numbers from before any change, taken
      with every blocker above in.
- [ ] ch03, aldwater, ch04, salt_road and ch05 inside their bands on seeds
      1–100 and 101–200, or the Completion notes say which lever was
      tried and why it stops short. If all five were in band at the start,
      the numbers are recorded and the PR proposes closing.
- [ ] Why Normal and Hardcore fell in Chapters 4 and 5 is in the Completion
      notes, with the bot fault fixed and tested if there was one.
- [ ] If a battle changed, `crates/bots/wins/` holds new lines from the
      earliest one on.
- [ ] Nick's answer on the road skirmishes is in `world-structure.md`, and
      both play as he said, or their own ticket exists. The PR gives their
      median turns before and after.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system.
- [ ] `ch03_winnable` to `ch05_winnable` pass.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `ch03_winnable` to `ch05_winnable`.
- The bots' playtest runs (reported in the PR).

## Completion notes

*(Filled in by the session that completes the ticket.)*
