---
id: "1684"
title: "The battle map goes to what happened: reinforcements arriving, the enemy that just attacked, and the action picked in Rewind"
type: bug
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1655", "1661"]
blocks: ["1064"] # reinforcements appear unseen in Chapters 4 and 5, so the playtest would judge them unfair
nick_input: none
completed:
---

# 1684 — The battle map goes to what happened

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Four faults of the
battle screen's camera and cursor, in `crates/ui/src/screens/battle/`:

1. **Arrivals are never shown.** The core sends `Event::UnitsArrived`
   (`start_phase` in `crates/core/src/battle.rs`), and nothing in `ui`,
   `app` or `playdate` reads it. `ch04`, `ch05`, `side_company_ledger` and
   `side_letters_home` have reinforcements, and no scene announces them.
   Off the view, the player learns of them when they hit.
   `turn-structure.md` (*Reinforcements*) has them arrive already done so
   that the player can react, and names a camera pan to them.
2. **The cursor stops short of an enemy that walks and attacks.**
   `Mode::tick` replaces a finished `AiAction` with its fight in the same
   tick, so `follow_ai_action`, called next in `animate`, returns early and
   the walk's last tile never gets the camera or the cursor. While the EXP
   bar plays, the side panel describes the empty tile beside the attacker.
3. **Rewind can take a charge for nothing.** `RewindScreen::new` puts the
   highlight on the newest entry. After an enemy phase that is an AI
   command, and the AI and the luck replay the same way, so Confirm, Confirm
   spends a charge and gives back the same battle (seen on `ch01`: 3
   charges became 2). From Game Over it replays the same defeat. The
   player's own last action was the 16th entry in that run.
4. **The rewind map doesn't show the action.** `RewindScreen::scene` keeps
   the camera the battle had and draws no cursor, so an action off the view
   can't be found, and "Archer waited" may be any of several archers. A
   unit that walked and stopped also reads `waited`.

## Nick input

None. His rule is that a rewind goes back to any earlier action, the
enemy's included (`death-and-difficulty.md`, *Rewind*). Step 4 keeps every
one that can change something and refuses only the rest, as a starting rule:
say so in the PR.

## Scope

**In:** the four fixes, for the PC and the Playdate (same screen logic).

**Out (do not do):**
- Folding the enemies' `waited` lines into one, and rewinding during the
  enemy's turn: Nick's questions.
- A sound, words or a fade-in for arrivals (1718).
- The engine's move playback (1417) and viewport (1217). Either order: keep
  this ticket's tests, and add a line to each if it is still open.
- The rewind map's tile states and the dark (1655), and what a counterattack
  says in the list (1723).

## Implementation steps

Expected size: about 250 production lines, 350 of tests. If it grows past
twice that, split arrivals (steps 1 and 2) from Rewind (3 to 6) with
`write-ticket`. Write each failing test first.

1. **Arrivals.** Add `Queued::Arrival`, made from `Event::UnitsArrived` in
   `BattleScreen::apply`, and in `start` for units due on turn 1. The event comes before `PhaseStarted`; queue the
   arrival **after** that phase's banner.
   - Split the arrived units into groups that each fit one view. Per group:
     pan (`PACING.pan`), then hold 0.5 s (a constant, tunable) with the
     cursor on one of them. One pan and one hold a group, no more.
   - Reuse `AiAction`'s pan and speed: Confirm held is ×4, and *Enemy phase
     speed* applies in an AI phase. A press of Confirm doesn't drop it, as it
     does a `Flight`.
   - While it is on screen it holds what a `Flight` holds: input, tips, the
     AI's next action, auto-end and scenes queued behind it. Update
     `moment()`, `update_frame` and `playing`'s callers where `Flight` is
     named.
   - On a dark floor keep only units `dark::shown` allows; with none left,
     queue nothing.
   - An arrival in the player's own phase plays the same way. `apply` has
     by then taken `player_view` and put the cursor and camera there: note
     that place as the arrival starts, and go back to it when it ends.
   - The zoom key during the pan re-aims it, as `AiAction::repan` does.
2. **The attacker's real tile.** In `animate`, note the end of the
   `AiAction`'s path before the tick. If the mode was an `AiAction` and no
   longer is, `follow` that tile and `cursor.jump` to it. After 1655 use the
   path it shows (cut to the lit part). About 8 lines.
3. **Where Rewind opens.** In `RewindScreen::new`, highlight the newest
   entry the player gave: the newest whose `before.phase()` is
   `Phase::Player`, `Player phase ended` included. The same from Game Over.
   Put the test for "the player gave it" in one function, with a comment:
   timed presses (1092) and Steal the Turn (1094) will add player commands
   inside an enemy phase, and add that line to both tickets.
4. **No charge for nothing.** An entry newer than that one has no player
   command at or after it. `can_rewind` is false on it, Confirm asks
   nothing, and the help line says why in a few words (new key in `ui.ron`,
   `battle.rewind.help.same`). Entries of older enemy phases stay pickable.
   With no player command in the list at all, no entry can be picked.
5. **The map follows the highlight.** As the screen opens and whenever the
   highlight moves, follow the acting
   unit's tile in that entry's `before` state and set the scene's cursor on
   it. The unit is the one `Act`, `MoveAfter`, `Equip`, `SetMount`, `Talk`
   or `PickElement` names. A phase-end line keeps the view and shows no
   cursor. On a dark floor don't move to, or mark, a unit out of the
   player's sight in that state. After a rewind to a unit's action in the
   player's phase, the battle's cursor and camera are on that unit; in every
   other case 1661's rule stands.
6. **Words and jumps.** (The jumps are a small addition of ours, needed now
   that the list opens further down: name them in the PR.) `describe` words a `Wait` whose events hold a
   `UnitMoved` as `{who} moved` (new key `battle.rewind.moved`). Left and
   Right (`Action::CursorLeft`, `CursorRight`, unused in this list) jump to
   the newest entry of the previous and the next turn: follow the
   `keyboard-input` skill, `actions::REWIND`, the help line and
   `docs/design/controls.md`. No new action and no key by name.
7. Record steps 3 to 6 in `death-and-difficulty.md` and the arrival's hold
   in `turn-structure.md`, as *Claude's starting rules*.

## Acceptance criteria

- [ ] An arrival off the view: the camera reaches it after the banner and
      before the AI's first action; the battle ends the phase in the same
      state as the commands applied directly; the player's view comes back.
- [ ] Two groups far apart give two pans; an arrival in the dark gives none;
      Confirm held shortens it.
- [ ] After an enemy's walk and attack the cursor is on its tile and
      `panel_view` names it, also with Confirm held and with a one-tile walk.
- [ ] After an enemy phase, Rewind, Confirm, Confirm lands just before the
      player's own last command; a defeat in the enemy phase opens there too.
- [ ] Confirm on an entry with nothing of the player's at or after it asks
      nothing, and `charges_left` doesn't change.
- [ ] Highlighting an action off the view puts its unit's tile in the
      scene, with the cursor on it.
- [ ] The GDD's rewind and reinforcement lines
      (`assets-private/gdd/parts/03-battle-rules.md`) say what the game now
      does, step 4's exception to "any earlier action" included (AGENTS.md rule 11, the `content-change` skill).
- [ ] `cargo shuyi frame-png` pictures of an arrival and of the rewind map,
      shown with the PR and never committed (ADR-0146).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: grouping of arrivals; `describe` of a moved-then-waited unit; the
  jump by turn at both ends of the list.
- Integration (`ai_phase_tests.rs`, `rewind_tests.rs`): the criteria above,
  on a map larger than the view, with one dark-floor case each.
- Snapshot: the rewind screen's.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick. Put how long the hold on arrivals
feels, and where Rewind opens, under `### For the Act 1 playtest (1064)`.)*
