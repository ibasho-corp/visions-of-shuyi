---
id: "0092"
title: "Decide: what is saved when the game closes or crashes, in a battle and on the world map, and what the player may do on the enemy's turn"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0092 — Decide: what is saved when the game closes or crashes, and what the player may do on the enemy's turn

## Context

Nick picked Fire Emblem's saving rules (`docs/design/death-and-difficulty.md`, *Saving*): chapter saves, plus one `Suspend` in the map menu that saves the whole battle and is deleted when the player continues it, then "No other saving mid-battle."

The writer trial's test audit (0766) found what that means in the Chapter 1 web demo:
- **A battle that isn't suspended is lost to anything that ends the page:** F5, Ctrl+W, a browser crash, or a background tab the browser discards to save memory.
- **In the demo the loss is the whole run.** It has no Load Game and makes no chapter save (`crates/ui/src/screens/title.rs:324-332`; `docs/design/demo.md`, rule 2), so after a reload the player starts again from New Game, Chapter 1's opening scenes included.
- **Closing the window on Windows loses the battle the same way.** The game's system hook (`crates/ui/src/save_files.rs`, `hear`) saves nothing on `Suspend` or `QuitRequested`.
- **The public Steam demo (0945) is a Windows build with the same loss:** closing its window in Chapter 1's battle loses the whole run. A game enters Next Fest once, so this is settled and the Windows part built before that demo goes out.

On the web the game doesn't even hear the page going. Engine ticket engine#3043 (open) says the engine's web build never sends `Suspend` or `QuitRequested`. That ticket adds a save inside the browser's own event when the tab is hidden or the page closes.

A suspend save made by `Suspend` already survives a reload (it is kept in the browser's storage, and the title then shows `Continue`). 0766's START-HERE tells writers to suspend before they stop, which covers the trial. This ticket asks whether the game should protect the player itself. That would change a rule Nick decided, so it is his call.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): an option that survives a crash, the world map, and the enemy's turn; the Steam demo, and Windows and the web as separate build tickets.
- **After `Continue` nothing is saved.** `resume` (`crates/ui/src/flow.rs`) deletes the suspend save as the battle opens. A player who suspended on turn 8, came back and crashed on turn 9 has lost both the battle and the suspend.
- **The world map saves only when the player does it from the menu.** Nick chose no question after a win there ("Straight to the map", `docs/design/world-structure.md`), and the game has no autosave. A crash, a closed tab or a power cut after three unsaved wins loses all three.
- **On the enemy's turn the player can't rewind or suspend.** `can_open_rewind` (`crates/ui/src/screens/battle/mod.rs`) needs the player's phase, and `update_frame` drops every key but Confirm (faster), Cancel (skip a fight) and two display toggles. A player whose unit just fell, and who already means to rewind, watches the rest of the phase first. This was 0502's starting rule, not Nick's words. A rewind may already go back to an enemy's action (`death-and-difficulty.md`).

Not a blocker for 0766: START-HERE already tells writers to Suspend before a reload.

## Nick input

**Decision** (`ask-nick`), in two messages.

### First message: a battle

**Question 1.** When the page reloads or closes, or the game's window is closed, in the middle of a battle the player didn't suspend, what happens? Options, from real games:

1. **As now (Fire Emblem on the Game Boy Advance and 3DS):** only `Suspend` keeps a battle, and anything else loses it. In the demo, that means back to New Game.
2. **A warning first.** On the web this is the browser's own "Leave site? Changes you made may not be saved" dialog, which web apps like Google Docs show. On Windows it is a yes/no question before the window closes. Either one shows only while a battle is running and isn't suspended. It catches F5, Ctrl+W and the close button, but not a crash or a tab the browser discards. The browser writes the dialog's words, not the game.
3. **The game suspends by itself** when the page is hidden or closes, or the window closes, and the next start shows `Continue`. XCOM 2's Ironman mode keeps saving as the battle goes, and Into the Breach saves at the start of each turn, so quitting there loses little or nothing. The save is the battle exactly as it is when the page goes, and `Continue` still deletes it, so it can't be used to undo a turn. It also catches a discarded tab, but not a crash while the game is in front.
4. **Both 2 and 3.**
5. **The game saves the battle at the start of each of your turns**, in the suspend's place, as Into the Breach does. After a crash the title shows `Continue`, and at most one turn is lost. The save goes away when the battle ends or restarts. It is the only option that survives a crash or a power cut. It is hard to abuse: luck is part of the saved battle, so the same moves give the same results, and rewinds already let the player go back. The downside to tell him: a player who kills the game after a mistake gets that one turn again without paying a rewind charge. With option 3 beside it, closing the game the normal way saves the exact moment, so only a forced stop does this. Tell him too, for options 3 and 5: there is one suspended battle at a time, so an automatic save in another campaign's battle would replace a battle he suspended by hand. Ask whether that is fine, or the automatic save gets a place of its own.
6. **Describe your own.**

*Recommended:* 3 and 5 together. *Build:* 60 to 100 lines with tests for option 5, since the suspend save already holds the whole battle. How long the write takes late in a long battle, on the web, isn't known: measure it first (step 2) and tell him if it would be felt.

**Question 2.** After `Continue`, is the save deleted at once, as today, or kept until the next save replaces it? At once keeps his rule that it "can't be reloaded to undo a turn", but a crash soon after loses the battle. Kept closes that gap; the turn can then be played again from the save. *Recommended:* kept, if he picks option 5.

**Question 3.** Is the answer the same for the demo and the full game? The full game has chapter saves and Load Game, so it loses only the current battle.

### Second message: the world map and the enemy's turn

**Question 4.** You win three battles on the world map, never open the menu, and the game crashes. What is left?

1. **What you saved yourself**, as now.
2. **One autosave, apart from the 30 slots**, written when the army comes back to the map after a win, with a small sign while it writes. Tactics Ogre: Reborn and Unicorn Overlord autosave beside the player's own saves. Load Game lists it first, with a label.
3. **The same, plus one on arrival at a battle**, before its scenes, so that a player who arrives too weak can load and turn back. 1710 asks about a way back to the map; if he wants one there, this adds little.
4. **Only a reminder** when quitting to the title ("not saved since ..."). It doesn't help in a crash.
5. **Describe your own.**

*Recommended:* 2. *Build:* small: a reserved save beside the slots, a write after a win, a row in the load list on PC and Playdate. Whatever he picks, **an autosave never overwrites a slot the player made.** Ask in the same question whether the linear chapters autosave too: today they ask "Save your progress?" after a victory, and `No` keeps nothing.

**Question 5.** May the player do anything during the enemy's turn beyond speeding it up?

1. **Rewind between two enemy actions**, with a hint naming the key right after one of your units falls.
2. **Rewind, and the map menu too** (Options, Suspend) once the current action ends, on an Action of its own. Not on Cancel: Cancel skips a fight, and a press a moment too late would open the menu.
3. **As today:** wait for the phase to end.
4. **Describe your own.**

*Recommended:* 2. *Build:* about 120 lines, less for option 1. A battle suspended in the middle of the enemy's phase must be shown to continue the same, by a test. Skipping the rest of the phase isn't asked here: 1615 asks it.

## Scope

**In:** the question, Nick's words recorded in `docs/design/death-and-difficulty.md` (*Saving*, which loses or qualifies "No other saving mid-battle") and, if it differs for the demo, in `docs/design/demo.md`. The build ticket(s) for his answer, in the block of the system they touch:
- For option 5, a game ticket for the save at the start of the player's turn, with the write time measured in step 2. If he also picks option 3, one ticket for both.
- For Question 4, a game ticket for the world map's autosave; his rule goes in `docs/design/world-structure.md` (*Saving and camp*).
- For Question 5, a game ticket; the rule goes in `turn-structure.md` and `controls.md`, and a new Action follows the `keyboard-input` skill.
- A line in 0049 (Ironman) with the answers to Questions 1 and 4: its own questions on saving and Suspend build on them. 0049 needs a save the player can't go back to, so say whether option 5 is enough for it.
- For options 2, 3 and 4, **two tickets, so that Windows doesn't wait for the web**:
  - **Windows.** Option 3's part is ready at once, with no engine work: the engine already sends `QuitRequested` on native builds, and the game's system hook (`hear`) saves the suspend on it (and on `Suspend`). Option 2's part, a yes/no question before the window closes, needs an engine change (Nick's OK first, the `engine-change` skill): the engine's `App` marks the game as quitting before the hook runs, so a game can't hold the window open. The generic feature is a game that may refuse or delay a quit.
  - **Web.** Option 3's part is `blocked_by` engine#3043. Option 2's part is the browser's `beforeunload` warning, which 3043 doesn't cover: it needs an engine change (Nick's OK first, the `engine-change` skill), a leave warning in the web page that a game turns on and off. Option 4 needs both.
- Any ticket that keeps the demo's run when its Windows window closes goes in 0945's `blocked_by` (the Windows ticket above, or option 5's if he picks only that).

**Out (do not do):**
- Building any of it.
- The pause while the game has no focus (1246, and 0928, the pause sign).
- What the player is told when the browser refuses storage (0932). Either order: if storage is refused, option 3's automatic suspend saves nothing either, and 0932 covers telling the player. If 0932 is done, put its answer into the question.
- 0766's packet text.
- Skipping or shortening the enemy's phase (1615).
- The Playdate, which has its own suspend.

## Implementation steps

1. Read `death-and-difficulty.md` (*Saving*), `world-structure.md` (*Saving and camp*), `demo.md`, 0049, `title.rs`'s `build`, `flow.rs`'s `resume` and `suspend`, `save_files.rs`'s `hear`, and engine#3043 in ibasho-corp/shuyi-engine.
2. Measure the size of a suspend save late in a long battle and the time it takes to write in the web build (`save::write` with `SUSPEND_KEY`), with scratch code that is thrown away. If it can't be measured, tell Nick so.
3. Ask Nick with the `ask-nick` skill, in plain player situations ("you press F5 on turn 6 of the bandit fight: what happens?"), with each option's consequence spelled out.
4. Record his words and the rules in the design docs.
5. Write the build ticket(s) for his answer, with their `blocked_by` (engine#3043 for the web save), and add the Windows one to 0945's `blocked_by`. If the Act 1 playtest needs one, it says `blocks: ["1064"]` in its own file. Ask Nick before filing any engine ticket (option 2's warning, on Windows and on the web), and file it through the `engine-change` skill only after he says yes.

## Acceptance criteria

- [ ] `docs/design/death-and-difficulty.md` (and `demo.md` if the demo differs) records Nick's answer with his words, and says whether `Continue` still deletes the save at once.
- [ ] `world-structure.md` records the answer for the world map, and `turn-structure.md` the one for the enemy's turn.
- [ ] 0049 has the line on what these answers give it.
- [ ] Each part of his answer that needs building has an open ticket naming its `blocked_by`, or the completion notes say nothing is to be built. Windows and the web are separate tickets, and 0945's `blocked_by` names the Windows one.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11: part 3, *Saving* and its open list, and part 6), or the ticket changes no game system.
- [ ] `cargo xtask ticket-lint` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None here: a design decision. The build tickets list theirs (Harness tests that the suspend save exists after `Suspend` or `QuitRequested` mid-battle, and that `Continue` restores it and deletes it when the answer says; that a player's own slots are untouched by an autosave; that a rewind and a suspend in the middle of the enemy's phase lead to the same battle).

## Completion notes

*(Filled in by the session that completes the ticket: Nick's answer, the tickets filed, notes for Nick.)*
