---
id: "0860"
title: A New Game options menu
type: feature
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"] # every tester's first minute is these black screens, and the first question can start a newcomer on permanent death
nick_input: decision
completed:
---

# 0860 — A New Game options menu

## Context

Nick, 2026-11-01, in 0043: "yes ask at new game. probably this will need engine
support at some point, like NewGameOptions or some struct etc to build out a menu
before new game... lots of games have this new game options menu".

New Game asks its questions one screen at a time, in this order
(`Stage` in `crates/ui/src/flow.rs`):

1. the game mode (`mode_select.rs`, `docs/design/death-and-difficulty.md`);
2. familiarity (`familiarity.rs`, 0835);
3. voices, only when voice clips are installed (`voices_question.rs`, 0826).
   **Leave it out of the menu:** the AI voices are cut (1770) and 1771 deletes
   this question, either order. Wherever this ticket names the voices
   question, there is nothing to ask, draw, move or test;
4. the lead's gender and name (`LeadSelectScreen`).

This gathers them. 1549 (tabs for the Options screen) doesn't cover this
screen.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): going back must keep
the answers, step 3 no longer counts on a shared choice screen (1234 dropped
it), the black screens were counted, and the backdrop, the order and the
starting answers joined Nick's questions.

**Today going back loses the answers.** `advance` in
`crates/ui/src/flow.rs` builds each question anew: pick Casual, press Cancel on the familiarity question, and
the mode screen is focused on Classic again. Going back from the lead's
screen and forward again resets the name and gender
(`LeadSelectScreen::new`). The voices answer is saved as a setting, but its
question opens on `Yes` again.

If this ticket waits, that part can land alone, in its own ticket, in about
40 lines in `flow.rs` and the screens it opens: the mode, familiarity and
voices screens take the answer to focus, and the flow keeps the lead's
name and gender when that screen is left with Cancel. 1418 moves the voices
question to the engine's question screen; if that is done and the engine's
screen takes no starting focus, leave that one question as it is and say so.

**What a new player meets today.** Between choosing New Game and the first
picture of the world there are **7 or 8 screens in a row on plain black**:
the mode, familiarity, the voices question (only when voice clips are
installed), the lead's look and name, the chapter card, and Chapter 1's three
opening captions. They come straight after a painted title with a campfire.
(On a first launch the keyboard layout question comes before the title, and
a language list will too once a second language ships.)

The first question is also the hardest one for a newcomer: whether fallen
units die for good, asked before they have seen a unit. Its cursor starts on
Classic (`ModeSelectScreen::new`), so pressing Confirm through the screens
picks Classic. The mode can't be changed before Chapter 2's Preparations,
and never in the demo (0927).

**Related, either order:** 0098 may add an easier mode, a third row here;
0927 may add a line to the mode's explanation in the demo. If 0927 is done,
keep its line when the mode question moves.

This should land before the Act 1 playtest (1064): every tester goes through
these screens first.

## Nick input

**Decision** (`ask-nick`), asked before building, with rendered mockups in
the picture look. At most three questions in a message.

First message:

1. **What is behind the New Game screens?**
   - A. The title's own picture and campfire stay behind them
     (recommended): one warm scene from the title to the chapter card.
     Downside: the picture must be dimmed enough for the text to read.
   - B. A darkened place from Chapter 1, as behind a conversation. Downside:
     it shows the first place before the story does.
   - C. Black, as today. Free, and the plainest.
   - D. Or describe your own.
2. **Which question comes first?**
   - A. Familiarity, then the mode (recommended): the easy question first,
     and its answer can set where the mode starts.
   - B. The mode first, as today.
   - C. Or describe your own.
3. **Which mode is picked before the player touches it?**
   - A. Classic, as today. Downside: pressing Confirm through the menu
     starts a newcomer on permanent death.
   - B. None: the player must choose. Downside: one more press for everyone.
   - C. "Not familiar" starts it on Casual, the other two answers on Classic
     (recommended). The player can still change it. Downside: an experienced
     player who answers "Not familiar" may not notice. It needs 2A, and it
     stops following familiarity once the player has set the mode.
   - D. Or describe your own.

Second message:

4. **Do the lead's portraits and name join the same screen?**
   - A. They stay on their own screen after it (recommended): more room for
     the lead's picture. Downside: one more screen.
   - B. They join it: one screen for everything. Downside: a crowded screen.
   - C. Or describe your own.
5. **Does any other question stay on its own screen?**
   - A. No, they share the one screen (recommended). Downside: more to read
     at once.
   - B. The mode stays alone, since it matters most. Downside: one more
     screen.
   - C. Or describe your own.
6. **Does each answer keep its line of explanation?** The mode's and
   familiarity's have one today.
   - A. Only the focused answer's line shows (recommended). Downside: the
     player moves the cursor to compare.
   - B. Every answer's line shows, as today. Downside: it takes the most
     room.
   - C. Or describe your own.

The mockups show the answers together, not one at a time. His answers go in
`docs/design/` verbatim: the mode's in `death-and-difficulty.md`,
familiarity's in `tutorial.md`, the voices question's place in
`voices-languages-and-script.md`, the backdrop in `look-and-feel.md`.

## Scope

**In:** one screen listing the New Game choices with their current answers, on
the backdrop, in the order and with the starting answers Nick picks; a data list
of those choices, so that a new question is one entry (leave room for a third
mode, 0098); keeping every
answer when the player goes back, on this screen and on any question that
stays a screen of its own.

**Out (do not do):** new choices; changing what any answer does; the chapter card and
the opening captions (the script's); the first launch's layout and language
questions; a screen for
changing them after New Game (that is Options and the rules on switching mode).

## Implementation steps

Expected size: about 300 production lines with both skins (the three question
screens it replaces are about 320 lines before their skins). Follow
the `shuyi-screen` skill: logic, a view of plain data, and a skin.

1. Ask Nick (above).
2. Read the engine's ready-made screens. If the engine's options screen can carry
   this, use it. If a game-neutral part is missing, follow the `engine-change`
   skill, or the `engine-friction` skill if the code runs far over. The game
   doesn't wait on the engine.
3. Build the screen, and move the voices, familiarity and mode questions onto
   it as Nick answered; delete the file of each question moved
   (`mode_select.rs`, `familiarity.rs`, `voices_question.rs`), with its skins
   and its snapshots. The save prompt and the language list are 1418's.
   **Either order with 1418**, but this ticket first is best: if 1418 is done,
   the voices question is the engine's `QuestionScreen`, and its call goes. If
   not, 1418 skips the questions moved here. 1234 makes no choice screen, so
   there is nothing to wait for or reuse there.
4. Keep the answers in the flow, the lead's name and gender included, and open
   each screen on them.
5. If the title's picture stays behind: `paint_logo` in
   `screens/title/glyph.rs` draws the backdrop, the fire, the embers and the
   logo in one go. Split out the part without the logo, and hand the new
   screen the backdrop the title shows (`TitleScreen`'s `backdrop`, picked
   once by `pick_backdrop`; don't pick again), so the picture
   doesn't change on the way in. The Playdate keeps its own look (`playdate`
   skin).
6. All text through `ctx.text`, keys through the player's keymap, and no key
   hard-coded (`keyboard-input` skill).
7. Update what presses its way through the old screens: the tests that name
   `mode_select`, `familiarity` or `voices_question` (`git grep` them in
   `crates/ui/tests/it/`, about 15 files, `flow.rs`'s `new_game` first) and
   `play.ron`'s scenarios. Give the tests one shared helper for New Game, so
   that the next change of these screens is one edit.

## Acceptance criteria

- [ ] Nick's answers are in the design doc, verbatim.
- [ ] Harness test: each choice can be changed and starts the game with that answer.
- [ ] Going back to any New Game question shows the answer given before,
      focused, and the lead's name and gender survive leaving and
      re-entering their screen.
- [ ] New Game to the chapter card takes only the screens Nick's answers to 4
      and 5 leave: two if he takes the recommended ones (a Harness test counts
      them; three today).
- [ ] The mode's and familiarity's starting answers are the ones Nick picked, for
      each familiarity answer if one sets the other (test).
- [ ] A new choice takes one data entry (a test adds one).
- [ ] Snapshot of the screen, in the picture look too; `cargo shuyi check-keys` passes.
- [ ] The GDD says the new order and starting answers (`assets-private/gdd/parts/`:
      `01-vision.md`, `03-battle-rules.md`,
      `06-campaign-delves-and-replayability.md`, `07-look-sound-and-voice.md`,
      and `08-controls-interface-options-and-platforms.md`, *New Game* and its
      list of open points; AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot and integration: the screen, through the Harness.
- Integration, beside `back_out_of_new_game` (`crates/ui/tests/it/flow.rs`):
  pick Casual, leave the screen, come back, and Casual is focused; type a name and pick the
  other gender, Cancel, come forward, and both are still there.

## Completion notes

### For the Act 1 playtest (1064)

- Whether the way from New Game to the first scene feels short and warm.
