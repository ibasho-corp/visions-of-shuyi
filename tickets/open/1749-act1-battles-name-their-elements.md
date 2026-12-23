---
id: "1749"
title: "Every built Act 1 battle names its chapter's elements, so the lead's first pick follows the ramp"
type: content
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1749 — Every built Act 1 battle names its chapter's elements, so the lead's first pick follows the ramp

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code and data.

The lead picks an element before each battle, from the ones that battle
has (`docs/design/magic.md`, *The lead picks one*), so that the elements
arrive a chapter at a time (*The chapter ramp*). A battle file names them
with `elements: [...]` (1441). None of the 14 built battles does, and
`BattleDef::lead_choices` (`crates/core/src/campaign.rs`) reads an empty
list as all six. So the game's first element question, before Chapter 1,
offers Ice, Lightning and Wind too, which the ramp holds back.

1444, the rebalance of these battles, waits for this ticket and for much
more (the flasks, 1477, among it). The lists need none of that.

**1681 writes the lists of `ch01`, `ch02` and `ch03`**, with this
ticket's test for those three, among larger changes. Either order works:
- 1681 done first: keep its three lists, add the other 11, and widen its
  test.
- This ticket first: write all 14 and the whole test. 1681 already says to
  skip its `elements:` item and that test then.

## Nick input

None. The ramp is decided (1442). Two rows are the agent's starting rule,
since `magic.md`'s Chapter 4 table leaves them out: the two side quests
have all six. List them under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- The `elements` list of every battle in `assets-private/content/battles/`:

| Battle file | `elements` |
| ----------- | ---------- |
| `ch01` | Fire, Water, Oil |
| `ch02` | Fire, Water, Oil, Wind |
| `ch03` | Fire, Water, Oil, Wind, Ice |
| `aldwater` | Water, Ice, Wind |
| `millhaven_road` | Lightning, Fire, Oil |
| `ch04` | all six, written out |
| `act1_random_ash` | Fire, Wind |
| `act1_random_ford` | Water, Ice, Lightning |
| `act1_random_road` | Fire, Oil, Wind |
| `ch05`, `salt_road`, `smugglers_cove` | all six, written out |
| `side_company_ledger`, `side_letters_home` | all six, written out |

- The content test `act_1_battles_use_only_their_chapters_elements`. It also
  fails on an empty list.
- The recordings the change breaks, if any.
- A row for `elements` in the field table of `assets/battles/README.md`
  (it has none), and the two side quests in `magic.md`'s Chapter 4 table.
- The comment on `elements` in `crates/content/src/battle.rs` ("ticket 1444
  fills them"): 1749 did.

**Out (do not do):**
- Enemy casters, starting tile states and kegs (1444), and bringing a battle
  back into its bots' band: 1444, 0876 for Chapters 3 to 5 and their two
  guards, 1693 for Chapter 1, 0538 for the side quests.
- What the element question says or whether Chapter 1 asks it (1725).
- Which spells and arts bosses use (1681).
- `lead_choices`' rule that an empty list means all six: test battles use it.
- Battles not built yet (0852, 0853, 0854, 1090): each writes its own list,
  and the test makes it.

## Implementation steps

Expected size: 14 data lines, about 80 lines of test, no game code but one
comment.

1. `cargo shuyi private-assets`, then read the `content-change` skill (a
   private branch and pull request, and a pin file here).
2. **The test first**, in `crates/content/tests/it/` beside `arts.rs`, with
   the same guard that skips without the private content. Hold the table
   above as data. For every battle whose file is in the private content (not
   one from `assets-test/`), read `def.elements`, never `lead_choices()`:
   - an empty list fails, naming the battle;
   - a list that isn't the table's set fails;
   - a battle with no row in the table fails, and the message says to add
     one from `magic.md`'s ramp.
3. Add the lists with the `patch` tool as the skill says, then
   `cargo shuyi check`. Their order doesn't matter: `lead_choices` answers
   in `Element::SIX`'s order (Fire, Ice, Water, Lightning, Wind, Oil).
4. **What moves.** `Campaign::battle_setup` gives a lead without one of the
   battle's elements the first choice in that order. That stays Fire in
   every battle but `aldwater` and `act1_random_ford`, where it becomes
   **Ice**. The lead then **keeps** Ice: `apply_result` puts the unit back
   in the army, and the later battles offer Ice too. So the recorded
   playthroughs of `aldwater`, `ch04`, `salt_road` and `ch05`, which follow
   each other, now have an Ice lead. In those recordings he uses a Combat
   Art in all but `aldwater`, and an art strikes with his element.
5. Run the playthrough tests (`crates/ui/tests/it/ch0*_winnable.rs`,
   `side_quests.rs`). Record again only one that no longer wins, in story
   order, with the command in that file's header.
6. Run `cargo xtask playtest` before and after for `aldwater`,
   `act1_random_ford`, `ch04`, `salt_road` and `ch05`. If the bots' own
   recorded wins no longer play, run `cargo xtask bot-wins aldwater`, which
   also records the battles after it. Put the bands in the PR, and the
   new numbers of a battle that leaves its band in its ticket: 1444 for
   `act1_random_ford`, 0876 for the other four.

## Acceptance criteria

- [ ] A new game's first element question offers exactly Fire, Water and
      Oil (a harness test, or the screen's snapshot).
- [ ] `aldwater`'s Preparations offers exactly Ice, Water and Wind.
- [ ] `act_1_battles_use_only_their_chapters_elements` passes on all 14
      battles, and fails when one list is removed or gains an element.
- [ ] Every recorded playthrough wins, and the PR has the before and after
      bands of the five battles in step 6.
- [ ] The README's `elements` row and `magic.md`'s two side-quest rows are
      there.
- [ ] The private pull request is linked and its pin file is in this PR.
- [ ] The ticket changes no game system, so the GDD needs no edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Content: the test above.
- Integration: the winning playthroughs; Chapter 1's question.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
