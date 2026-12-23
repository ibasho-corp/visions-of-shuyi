---
id: "1692"
title: "Decide: the gaps in the element rules before Act 1 is balanced: a boss's own element, Water on Oil, the healer's Water, and enemies who use the ground"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1444"] # 1444 balances every Act 1 battle around these rules; answered later, it is balanced twice
nick_input: decision
completed:
---

# 1692 — Decide: the gaps in the element rules before Act 1 is balanced

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The element system
is built (1091, 1439, 1440, 1441, 1443) and 1444 is about to put it into
Act 1's battles and balance them. Four things in the rules decide how those
battles play, and each is either an agent's starting rule or not written
down (`docs/design/magic.md`, *Element states on tiles* and *Who carries
which element*).

**What the game does today:**

1. **A boss's own element.** Chapter 1's boss has Fire
   (`red_captain` in the private `characters.ron`). Nick decided that a hit
   of a unit's own element does half and leaves no mark. The agent added
   "and never reacts with a mark already there" (`BattleState::absorbs`,
   `crates/core/src/battle/marks.rs`). Chapter 1 is to have only Fire, Water
   and Oil (1681 stops the lead from picking the other three there), so the
   only pair left on him is Water + Oil, which does nothing. The
   first boss is the one enemy on whom no useful pair works. What still
   works is the ground: oil his tile, then hit him with Fire, and it blazes.
2. **Water + Oil** is `washed_off` in `assets/data/elements.ron`: both marks
   are lost and nothing else happens (an agent's rule). Chapter 1's five
   companions are Water, Water, Fire, Fire and Oil, so it is one of the
   three pairs they can make. The forecast does name it. A unit in the river
   counts as marked with Water, so an Oil hit there is always washed off.
3. **The healer.** An innate element strikes only through Combat Arts. Maud
   has Water, Str 1 and only gauntlet arts, so in Chapter 1 her element does
   almost nothing but halve Water hits on her. Healing spells are written as
   having no element (`magic.md`, *White magic*). From Chapter 2, Water
   flasks (1477) let anyone wash and douse.
4. **Enemies and the ground.** The enemy AI never casts on a tile and never
   kicks a keg (module doc of `crates/core/src/ai.rs`). Tile reactions
   happen only as a side effect of its hits. Yet Wind was picked for
   Chapter 2 because it "carries a fire onward" (`magic.md`, *The chapter
   ramp*). A Wind hit still pushes units and moves a fire under its target;
   what never happens is an enemy fanning a fire on purpose.

**Built without asking** (plain AI competence, in every option of question
4): counting the damage a reaction does, and sparing their own side, is
1682; not ending a move on charged ground without need goes in this ticket's
build ticket, unless 1682 or 1630 already did it.

## Nick input

**Decision** (the `ask-nick` skill). Questions 1 to 3 in one message, 4 in
the next. Check the numbers against the data first.

### 1. Can a pair still react on a boss who has his own element?

His half damage and "no mark" are Nick's rule and stay in every option.
Example: Rue on Chapter 1's boss, on his fort. Her Fire does 7, halved to
3; her Cinder Oath 11, halved to 5.

- **A. His element counts as a mark that is always on.** Every Water hit
  vaporizes (×1.5) and every Oil hit ignites (+5), with no set-up. Like
  Genshin Impact's Pyro slimes, always covered in fire, so Water always
  vaporizes on them. Easy to learn, and every later boss gets a weak spot.
  Downside: it comes close to the "no magic triangle" rule, and no set-up
  means less teamwork. Cost: about 40 lines.
- **B. Marks others leave on him still react with his own element.** Aske
  leaves Oil on him, then Rue's Fire ignites: 3 + 5 = 8, and Cinder Oath
  5 + 5 = 10. Like Pokémon, where a resisted move does less damage but its
  side effect can still happen. Teaches "set up, then strike" on the first
  boss. Downside: Water then Fire pays little (3 becomes 4). Cost: about 10
  lines.
- **C. As now.** The lesson is "don't use his own element". Downside: the
  new system switches off in the first boss fight. Cost: none.
- **D. This boss has no element.** Like the bosses of the GBA Fire Emblems,
  who teach with weapons only. Downside: it takes back an element Nick
  approved, and says nothing about later bosses. Cost: data only.
- **Or describe your own.**

**Recommendation:** B; it changes only the agent's part of the rule. If he
picks A or B, ask next whether it also holds for the party's own characters
when enemies hit them (recommend yes: one rule for both sides). Elementals
stay out: they absorb their element and have their own weakness.

### 2. What does Water on Oil do?

- **A. The oil floats and spreads.** Both marks go, and the open ground on
  the 4 tiles around turns oily, so the next Fire makes a bigger blaze. Like
  the oil barrels of Divinity: Original Sin 2, whose puddle someone lights
  afterward. Good to look at. Downsides: oily ground slows your own people
  and burns them too, washing an ally clean now dirties the ground, and in
  the river there is no open ground to turn oily. Cost: about 20 lines.
- **B. Washed off, as now.** Water is simply how you clean someone. Easy to
  guess and safe. Downside: one of the first three combos a new party can
  make gives nothing. Cost: none.
- **Or describe your own.**

**Recommendation:** A. (Not asked: Ice and Lightning with Oil, which wait
for the chapters that bring them.)

### 3. Does a heal also clean the ally?

- **A. A heal also clears the ally's mark and puts out a fire under them.**
  Like Fire Emblem's Restore staff, which clears what is wrong with an ally.
  Always good, any healer can do it, and healing keeps its "no element"
  rule. Downside: in Chapter 1 only the boss leaves marks, so it matters
  mostly later. Cost: about 40 lines.
- **B. A, and Maud's Water also wets the ground there.** The ally then
  counts as marked with Water, so Fire on them hurts ×1.5 and Lightning
  spreads. Like Genshin Impact's Barbara, whose healing song leaves her own
  character wet, for good and ill. More to think about. Downsides: a new
  player can be punished for healing, and it changes the written rule that
  healing has no element. Cost: about 90 lines.
- **C. As now.** Her Water is a defense only, and flasks do the cleaning.
  Downside: a named character's element goes nearly unused. Cost: none.
- **Or describe your own.**

**Recommendation:** A. *The agent's starting rule* to state in the message:
a heal still needs an ally who is missing HP.

### 4. Do enemies use the ground on purpose?

Not spreading wildfire: each is one aimed act with a visible source.

- **A. One marked specialist per chapter.** One enemy type has one trick
  with a plain rule, for example a caster who sets fire to the oil or
  forest under someone he can't reach himself. Like Into the Breach, where some enemies
  change the ground and you learn which. You can kill him first. Downside:
  one more thing to learn per chapter. Cost: about 200 lines.
- **B. Only bosses.** They already are the only enemies with arts. Like Fire
  Emblem, where bosses carry the special tools. Downside: it happens once a
  battle, often late. Cost: about 150 lines.
- **C. Every enemy caster**, whenever it hurts or blocks the party. Like
  Divinity: Original Sin 2, whose enemies light the oil you stand in.
  Downsides: the hardest to read, and the slowest enemy turn, most of all on
  the Playdate. Cost: about 350 lines.
- **D. Nobody.** Only side effects of their hits, as now. Downside: the
  ground is almost only the player's tool. Cost: none.
- **Or describe your own.**

**Recommendation:** A, starting with one specialist in one battle. In A, B
and C the tiles such a cast can reach **must** count in the danger zone and
the threat arrows, or red tiles stop meaning "what can hurt you". Ask with
it, as a yes or no: may an enemy beside a keg kick it when the blast would
reach the party and none of his own (about 80 lines)?

How many enemy casters there are, and whether Chapter 2's may cast Wind at
all, is 1444's question 1, asked after this one: don't promise a Wind
specialist here. If he picks A or C, tell him it needs at least one
ordinary enemy who can cast, and today there is none.

## Scope

**In:**
- Asking the questions and recording the answers in `docs/design/magic.md`:
  1 in *Who carries one*, 2 in *An element left on a unit*, 3 in *White
  magic*, 4 as a new part after *Powder kegs*. Nick's words quoted, the
  agent's replaced starting rules removed, a worked example each.
- GDD Part 5 (elements, healing) and, for question 4, Part 3 (*Enemy
  behavior*), through the `content-change` skill.
- One build ticket for answers 1 to 3 and, unless he picks D, one for
  answer 4 (`write-ticket`), each `blocks: ["1444"]`.
- 1444, 1478 (Vix's element lessons) and 1477: the lines an answer changes.

**Out (do not do):**
- Any code, and any battle file.
- The half damage and "no mark" of a unit's own element: decided.
- Ice + Oil, Lightning + Oil, and the steam rule.
- A Water attack spell for the healer: who learns the new vows is the
  writer's (0766).
- How many enemies cast, with which element, and weapons that set off a
  keg (1444's own questions).
- Reaction EXP and guards beside kegs (1631); what the forecast shows of
  reactions (1682, 1626); Chapter 1's numbers (1693).

## Implementation steps

1. Read the sections above, `marks.rs`, `elements.ron` and the finished
   tickets among 1625, 1626, 1628, 1630, 1631 and 1682; correct "today".
2. Ask questions 1 to 3, then 4 with the keg line.
3. Record the answers, update the GDD parts and the README's row for
   elements if its summary is now wrong.
4. File the build tickets. A changed rule needs its forecast words, the
   bots' bands re-run and any recorded win it breaks re-recorded.
5. Update 1444: which answers it must wait for, and for question 4 which
   battles get a specialist.
6. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `magic.md` holds the four answers in Nick's words, each with its rule
      and a worked example, numbers marked *tunable*.
- [ ] The build tickets are in `tickets/open/`, block 1444, and name a
      failing test per rule; question 4's puts the cast's reach in the
      danger zone and the arrows.
- [ ] 1444's text matches the answers.
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the PR says why their text is still right.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build tickets name their own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
