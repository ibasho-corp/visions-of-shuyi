---
id: "1046"
title: "Playdate: the question prompts, results, saving, game over and the end screens in one bit"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["1037", "1035", "1040"]
blocks: ["1064"]
nick_input: none
completed:
---

# 1046 — The Playdate's other Chapter 1 screens

## Context

Second batch of Playdate screen paints (ADR-0054; 1045 did New Game and
Options). Chapter 1's flow (`crates/ui/src/flow.rs`, `Stage`) also goes
through:

| Screen | View today |
| ------ | ---------- |
| Save prompt (`screens/save.rs`) | `SavePromptView` |
| Element question, before a battle with no Preparations (`screens/element_question.rs`, 1441) | `SavePromptView` |
| Voices question (`screens/voices_question.rs`) | `SavePromptView` |
| First-launch language list (`screens/language_list.rs`, 0825) | `SavePromptView` |
| Results (`screens/results*`) | `ResultsView` |
| Game over (`screens/game_over*`) | `GameOverView` |
| Slot picker (`screens/save*`) | `SlotPickerView` |
| To be continued (`screens/game_over*`) | view |
| Credits (`screens/credits*`) | `CreditsView` |

**The question is blank today.** The first four screens call one painter,
`paint_prompt` in `screens/save/glyph.rs`. It puts the question at
`QUESTION_ROW` and the menu three rows lower, places worked out for the PC's
console, below the Playdate's 15 rows. Chapter 1's battle has no
Preparations, so the game asks for the lead's element there, and the
Playdate shows only the help line: the player picks blind. To see it:
`cargo shuyi frame-png --playdate`, New Game to the end of the opening
scenes. The harness test
`chapter_ones_scenes_play_to_their_end_on_the_playdates_skins` passes all
the same, because it checks only the screen's name and that the renderers
agree.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the
prompts come first, and Preparations moved to 1746.

## Nick input

None. Nick no longer checks gameplay tickets after merge (Nick,
2026-10-21: "I will save all my checking for either design (i.e. 00
tickets) or for the full act 1 playtest itself"). Verification is by
tests, `cargo shuyi frame-png` pictures in the PR and the playtest bots
(0506, 0509). What the old sign-off asked goes on the checklist of
Nick's next playtest (1064, the Act 1 playtest, if this lands before
it):

> Nick finishes (or loses) Chapter 1's battle and saves, in
> the Simulator or on his Playdate, and comments.

## Scope

**In:**
- **First: one Playdate painter for `SavePromptView`**, chosen by `SkinSet`
  as `mode_select.rs`'s `SKINS` are, used by all four `paint_prompt`
  callers: the save prompt, the element question, the voices question and
  the first-launch language list. The question is wrapped to the 50-cell
  width, the menu sits in 1045's window (`screens/playdate.rs`: `wrap`,
  `window`, `menu`), scrolling if its choices don't fit, and the help is on
  the bottom row. **Either order with 1418:** if 1418 is done, these
  screens are the engine's and the painter is passed with `painted_by`; if
  not, 1418 passes it.
- A Playdate paint for each other screen above, one-bit, 50 × 15, in the
  window style 1038 set, chosen by `SkinSet`.
- Game over's picture (`assets/title/game_over.png`) in one bit with
  1040's tool, if the game over screen shows it on the PC.
- Credits: every credit as on the PC, scrolled to fit, plus the
  Playdate SDK if 1031's row says it needs a credit (it is a tool, not
  an asset: probably not). **Either order with 1211:** if 1211 is
  done, the credits screen is the engine's (`shuyi_ui::screens::credits`):
  use engine#2371's one-bit painter if it exists, else give
  `CreditsScreen::painted_by` a one-bit painter of the engine's
  `CreditsView` with a `CreditsLayout` for 50 × 15; if not, paint the
  game's `CreditsView`, and 1211 moves the painter onto `painted_by`.
- Look tests with each skin; behaviour tests read the views.

**Out (do not do):**
- Screens 1044 and 1045 cover.
- Preparations, its shop and its lead's element line (1746).
- Class change (not in Chapter 1; 0246).
- Any PC change.

**Carve (1112):** either order works.

## Implementation steps

1. Read each screen's view; `flow.rs`; the one-bit kit in
   `screens/playdate.rs`.
2. Make the harness test above fail: assert that the element question's
   text and every choice are on `screen_rows`. Then write the prompts'
   painter.
3. One paint at a time with its look test.
4. `frame-png --playdate` pictures for the PR.
5. Simulator: New Game, the element question, the battle, results, save; lose once
   for game over; load the save from the title.

## Acceptance criteria

- [ ] On the Playdate skins, the question, every choice and the help line
      of the save prompt, the element question and the voices question are
      inside the 50 × 15 buffer; so are the language list's title, focused
      language and help line, and every language can be reached (a look test
      for each of the four).
- [ ] `chapter_ones_scenes_play_to_their_end_on_the_playdates_skins`
      (`crates/ui/tests/it/playdate.rs`) asserts the element question's
      text and choices.
- [ ] In the Simulator, Chapter 1 can be finished, saved and loaded, and
      lost, with every screen readable.
- [ ] Pictures of each screen in the PR.
- [ ] No PC snapshot changes.
- [ ] Starting rules and anything left to judge by playing are in the
      Completion notes (they go on 1064's checklist).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (look, with each skin).
- Integration (harness, Playdate skin set): the opening scenes → the element
  question → the battle; win → results → save; lose →
  game over → rewind or retry.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
