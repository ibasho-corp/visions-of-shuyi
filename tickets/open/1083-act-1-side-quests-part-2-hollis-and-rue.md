---
id: "1083"
title: "Act 1's side quests, part 2: Hollis and Rue"
type: content
milestone: Post–Chapter 1
model: fable-5.2 / gpt-6-astra
effort: high
status: blocked
blocked_by: ["1072", "1070", "0018", "0069", "0746", "0748", "0509", "0013", "0323", "0608", "0329", "0766"]
blocks: ["1064"]
nick_input: decision
completed:
---

# 1083 — Act 1's side quests, part 2: Hollis and Rue

## Context

Split from 1072 by ticket 0135 (five quests are about 4,000 changed lines,
past the limit of about 3,000 for one PR; ADR-0101). 1072 holds the context,
the scope per quest and the steps: **read it first**, and build these two the
way it built Tamsin's and Aske's. It comes first so the names and the ledger
stay in order; the stories are independent.

What each quest is about is in the outline
(`assets-private/story/outline.md`, Chapters 5 and 7).

| Quest | Whose | Unlocked |
| --- | --- | --- |
| *The Captain's Oath* | Hollis | after Chapter 4's story battle, Hollis alive |
| *The Other Cart* | Rue | after Chapter 6's story battle, Rue alive |

**Writing is paused** (Nick, 2026-11-08: the dialogue reads robotic
after three or four rewrites, and he is hiring a human writer). No agent
writes this ticket's scenes or words. Its scenes wait for the writer
0766 finds; the code, maps and battle parts may go ahead only if they
need no new lines. Nick unblocks it, once a writer is hired (0766).

**Where the files are.** The maps, battles, scripts, templates and nodes
are in the private repository's `content/` (`assets-private/content/`,
ADR-0117) and the story documents in `assets-private/story/`. Change them
with the `content-change` skill: a pull request there, and its pin file
(`cargo xtask assets-pin --add`) in this ticket's PR. 1072 names the old
places: read its `docs/story/` as `assets-private/story/` and its
`assets/` as `assets-private/content/`.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): where the private
files are, that the questions below need no writer, and question 2, about
personal weapons. A personal weapon can be wielded by one character only
(`can_wield` in `crates/core/src/item.rs`). When that character dies in
Classic, `Campaign::lose` (`crates/core/src/campaign.rs`) moves the weapon to
the stock, where nobody can ever use it: it can only be sold.

## Nick input

**Decision**, two questions asked first, in one message (`ask-nick`). They
need no writer, so they don't wait for 0766 or for this ticket to be
unblocked: they can be asked now, in the order 0184 gives Nick's questions.

**1. The story question** (its answer goes in the outline). The outline
leaves to this ticket whether the character met in *The Other Cart*
(Chapter 7's *Recruit* line) joins the army. Offer: a recruit (with what
that adds to the army), not a recruit (a camp event later), or
describe your own. If it is a recruit and the join happens outside battle,
that is 1009's question (quest recruitment): answer 1009 first, add it
to `blocked_by`, and stop until it is done.

**2. The only character who can use a personal weapon dies in Classic. What
becomes of the weapon?** Asked before another personal weapon is picked as a
reward.
- **A. As now:** it goes to the stock and can only be sold. Many of Fire
  Emblem's personal weapons are useless without their owner too. Downside:
  a quest's reward ends as a line in the sell list. Cost: none.
- **B (recommended). It turns into a plain version** anyone with the weapon
  rank can use, without its special art. In Three Houses, characters without
  the right Crest may use a Relic, at a price. A death is never rewarded,
  because the weapon comes back weaker. Downside: it is no longer only
  theirs. Cost: small, and one plain item per personal weapon.
- Or describe your own.

The answer holds for every personal weapon: these two quests', Maud's
(1084) and the bow already in the game (`tors_bow`). Record it in
`docs/design/world-structure.md` (*Side quest rewards*) and
`docs/design/combat-arts.md` (*Rules for every special weapon*).

Nothing else is asked; no check after merge (Nick, 2026-10-21). Which
reward each quest gives is picked here, inside 0069's kinds, and listed
in the Completion notes for 1064's checklist.

## Scope

**In:** for these two quests, everything 1072's scope lists per quest (beat
sheet, scenes, map and battle, unique reward, node in 1070's map with its
unlock condition, names, ledger, autobalance and playtest). Each battle file names
its `elements`, only ones its chapter has, and its named boss has an element
(`magic.md`, *Who carries which element*): 1444 leaves both to this ticket.
If question 2's answer is B, the plain versions too, the existing bow's included.

**Out (do not do):** Tamsin's and Aske's quests (1072); Maud's (1084);
supports and camp events (1073); fixed skirmishes (1071); changing what the
main story says happened.

## Implementation steps

1. Read 1072 and what it built, the `story-writing` skill, the outline, the
   ledger, Hollis's and Rue's sheets, the scripts of Chapters 4 and 6, 0069's
   and 0018's answers.
2. Ask question 1, unless the outline already holds its answer;
   record the answer in the outline (`assets-private/story/outline.md`).
   Ask question 2 the same way and record it where *Nick input* says. For B:
   the personal weapon's data names its plain item, and `Campaign::lose` puts
   that item in the stock instead, with the durability left; `can_wield`
   stays as it is. `lose` has no item table today: pass one in from its
   three callers (`apply_result`, `dies_in_scene`, which is a scene's death
   in either mode, and the delve's in `delve.rs`). About 50 lines. If he
   picks B while this ticket is still blocked, file B as its own ticket
   (`write-ticket`): the bow is already in the game. Update GDD part 4 (*Special and personal weapons*).
3. Per quest: beat sheet, script, critique pass, map, battle, reward, node.
4. Bots; `frame-png` pictures; ledger.

Expected size: about 1,700 changed lines (0135; `cargo xtask pr-size`).

## Acceptance criteria

- [ ] Each quest unlocks under its condition and not otherwise (tests).
- [ ] Each can be won (winning replays) and gives its reward.
- [ ] Question 2's answer is in both design files; with B, a fallen
      owner's weapon is in the stock as its plain version, which another
      unit can wield and which has no special art (unit test).
- [ ] Scripts pass `cargo xtask check-script`; the critique pass is
      ticked in the PR body.
- [ ] The bots land in their bands for each; reports in the PR.
- [ ] Starting values and the rewards are in the Completion notes
      (1064's checklist).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: unlock conditions (character dead or not recruited →
  locked); winning replays; the reward in the army's stock.
- Content checks for every new file.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
