---
id: "1418"
title: "The game's one-question screens and its first-launch language list on the engine's ready-made screens"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3257"]
nick_input: none
completed:
---

# 1418 — Question and language screens from the engine

## Context

The third engine-friction sweep (1397) found that five game screens each
ask one question on a screen of their own:
- the voices question;
- the mode select;
- the familiarity question;
- the save prompt;
- game over.

They share a `pick_one` frame helper (`screens/mod.rs`) and borrow the
save prompt's `SavePromptView` and painter. The first-launch language
list (`language_list.rs`) copies the engine's lookup of the language in
use. It only builds its own names so that a machine-made pack shows its
note, and options builds its own Language row for the same reason.

That is about 220 code lines against about 75. Engine ticket 3257 adds
a full-screen `QuestionScreen<T>`, a `LanguageScreen`, and the note on
the engine's Language row.

**2026-11-29 (1381):** the save prompt's menu (`screens/save/glyph.rs`,
`paint_prompt`, marked for engine#3257) and the mode select's now draw
in 1380's picture frame (`frames::paint_menu`, the `panel` frame) when
*Window look* is on pictures. engine#3257 copies the glyph look only; the
engine's screens take a game's frame by kind (engine#3280, done), so the
engine's question screen should keep the frame through that hook (1433).
The save screens' question over the slots now paints with the engine's
`ask::glyph::paint_in` (the game's hook frames it), after
`frames::sync`, a workaround for engine#3283 that game 1450 deletes.

**2026-12-17 (1441):** a sixth one-question screen,
`screens/element_question.rs` (the lead's element before a battle with
no Preparations), marked for engine#3257 like the voices question: a
`QuestionScreen<Element>` with the element names' keys as answers,
`.without_cancel()`, and a title with no argument. engine#3257's scope
covers it as written.

**What stays the game's.** The engine's question screen shows a title, the
answers and a help line. `mode_select.rs` and `familiarity.rs` also show a
line explaining each answer (`ModeSelectView::lines`), and `game_over.rs`
is an overlay with a two-second animation before its menu. They only share
`pick_one`, so they keep their own screens.

Amended 2026-12-22 (full audit): the mode, familiarity and game over
screens left the scope, and the orders with 0860 and 1046 were added
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- Move the pin past engine 3257 (`engine-change` skill, §7) if it isn't
  there yet.
- `voices_question.rs` and the save prompt in `save.rs` become the
  engine's `QuestionScreen<bool>` with the game's keys, and
  `element_question.rs` its `QuestionScreen<Element>`. Cancel does
  nothing on the save prompt and the element question
  (`.without_cancel()`), and backs out of the voices question. Cancel on
  the element question is a bug that 1650 fixes: if 1650 isn't done, the
  move fixes it, so say so in the PR.
- `language_list.rs` keeps `asks`, or uses the engine's if it is the
  same rule: the game's doesn't count the test pack, engine#3257's as
  written may. Its screen, `names`, `in_use` and `pick` go.
- Its help line is the layout picker's (`LayoutPickerScreen::help`), since
  no layout is picked yet. engine#3257 names no way to pass a help line or
  a painter to `LanguageScreen`. If the pin has none, the game keeps its
  list and says so in the PR: it needs an engine change (Nick's OK first,
  the `engine-change` skill).
- `options.rs`: `Row::Language` uses the engine's `OptionRow::language()`.
- `SavePromptView` and `paint_prompt` go (they stay, for the language list
  alone, if it can't move).
- `pick_one` in `screens/mod.rs` stays while `mode_select.rs`,
  `familiarity.rs` or `game_over.rs` calls it, but loses its
  `engine-friction: engine#3257` marker. If only `game_over.rs` is left
  (0860 is done), move it there.
- The one-bit skins stay the game's, passed with `.painted_by`.
- **Either order with 1046** (the Playdate's saves and prompts). If 1046 is
  done, its Playdate painter of `SavePromptView` paints the engine's
  question view instead, and every question screen moved here (and the
  language list, if the engine's screen takes a painter) gets it with
  `.painted_by`. If not, 1046 writes the painter for the engine's screens.

**Either order with 0860** (the New Game menu), but 0860 first is best: if
it is done, the voices, mode and familiarity screens it took in are gone,
so skip them. If not, move the voices question here, and 0860 deletes it
later.

**Out (do not do):**
- `mode_select.rs`, `familiarity.rs` and `game_over.rs`, beyond their call
  of `pick_one`; asking the engine for a line per answer.
- Any change the player sees: same text, same answers, same focus, same
  look, PC and Playdate.

## Implementation steps

1. Write the engine-friction estimate first: about 150 lines removed and
   40 added (fewer of each if 0860 is done).
2. Move the pin and replace the screens one at a time, each with its
   snapshots unchanged.
3. Delete the marked code (`// engine-friction: engine#3257`), except
   `pick_one`, which only loses the marker.

## Acceptance criteria

- [ ] `grep -rn "engine#3257" crates` finds nothing (or only the language
      list, for the reason above).
- [ ] `SavePromptView` and `paint_prompt` are gone, or only the language list
      uses them, and `pick_one` has a
      caller or is gone.
- [ ] Every snapshot of the screens moved, and of the mode, familiarity
      and game over screens if they are still there, is unchanged, PC and
      Playdate.
- [ ] Each question still pops with the same value for each answer; the
      existing tests prove it.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot/unit: the existing ones.

## Completion notes

*(Filled in by the session that completes the ticket.)*
