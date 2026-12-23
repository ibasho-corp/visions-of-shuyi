---
id: "1659"
title: "Decide: how the player leaves the world map for the title, and whether Load Game opens with no saves so that a file can be imported"
type: design-decision
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: low
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1659 — Decide: how the player leaves the world map for the title, and whether Load Game opens with no saves so that a file can be imported

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Two ways through
the menus end in a place the player can't get on from. Both are about what
the player sees, so both are Nick's.

**1. No way back to the title from the world map.**

- The map's menu is `Save`, `Camp`, `Options` (`MenuEntry::ALL` in
  `crates/ui/src/screens/world_map.rs`), and Cancel only opens it. Options
  has no title or quit row.
- Camp only goes on. Preparations can't be left in the story
  (`can_leave: false` in `crates/ui/src/flow.rs`).
- So the only ways to the title are to start a battle and `Suspend` it, or
  to lose and pick Title. Load a save made after the last chapter there
  is (`AfterSave::TheEnd` in `flow.rs`) and win the fights left on that
  map: then there is no battle to start, and no way back in the game at all.
- On the desktop the window can still be closed. In fullscreen, on a
  controller or on the web that is awkward, and it is the only way to load
  another save or change profile.

**2. Load Game is gray when a save could be imported there.**

- `TitleScreen::build` (`crates/ui/src/screens/title.rs`) grays
  `Load Game` out until a slot holds a save, as
  `docs/design/death-and-difficulty.md` (*Saving*) says. That line was
  written before importing existed.
- `docs/design/options.md` (*Importing*) says a one-save file imported
  through Load Game goes into the profile's first empty slot. With no
  saves, that list can't be opened.
- So a demo player who exports a save, installs the full game and imports
  it can do so only on the Profile screen. That makes a second profile and
  stays on the first (`Report::apply` in
  `crates/ui/src/save_files/import.rs` never switches). Back on the title,
  `Load Game` is still gray until the player switches profile by hand.

## Nick input

**Decision** (the `ask-nick` skill): these two questions in one message.
0928 (what shows while the game is paused for another window) is still
open and its option 4 is a pause menu with `Back to the title`: if it is
answered, read the answer first; if not, tell Nick the two touch. The same
goes for 0092's Question 4 (an autosave on the world map): with one, leaving
loses less, and the warning's words change.

### 1. How does the player go back to the title from the world map?

Example: you win a fight, walk to the next town, and want to stop for the
night, or to load another save.

- **A. `Title` at the end of the map's menu, with a warning.** It asks
  "Return to the title? What you did since your last save is lost.", the
  cursor on No. Like Stardew Valley, where leaving for the title drops
  everything since you last slept. Small and clear, but the player must
  remember to pick Save first. Cost: about 60 lines.
- **B. `Title`, and the question offers to save.** `Save and leave`,
  `Leave without saving`, `Stay`, the cursor on `Stay`. Like Minecraft's
  "Save and Quit to Title", but with a choice. Nobody loses progress by
  forgetting; one more line to read. Cost: about 100 lines.
- **C. A or B, and `Title` on Camp and Preparations too.** The player can
  stop anywhere outside a battle. There it can only warn, not save: those
  screens have no save of their own, so gear changed since the last save
  goes back. Cost: about 60 lines more.
- **Or describe your own.**

**Recommendation:** B on the map, with the plain warning on Camp and
Preparations (C).

### 2. Should Load Game open when there are no saves yet?

Example: you finish the demo, export your save, buy the full game and
start it. `Load Game` is gray.

- **A. It always opens** where files can be imported. The list shows 30
  empty slots and the import key in the help line. Like Stardew Valley,
  whose Load screen opens and says that no saved games were found. The
  demo's save lands in slot 1, ready to load. But a new player who opens
  it finds an empty list. Cost: about 20 lines.
- **B. It stays gray, and Profile asks.** After an import on the Profile
  screen: "Switch to the new profile?". The title keeps its simple rule,
  but the player must guess that Profile is where a save goes, and ends up
  with two profiles. Cost: about 40 lines.
- **C. Both.** Whichever way the player tries works. Cost: about 60 lines.
- **Or describe your own.**

**Recommendation:** C.

The Playdate has no files to import, so `Load Game` stays gray there in
every option. The demo has no `Load Game` and isn't affected.

## Scope

**In:**
- Asking, and recording the answers with Nick's words: question 1 in
  `docs/design/world-structure.md` (*Saving and camp*); question 2 in
  `docs/design/death-and-difficulty.md` (*Saving*, the "greyed out" line)
  and, if Profile changes, `docs/design/options.md` (*Importing*).
- The GDD parts whose text would now be wrong, by the `content-change`
  skill: Part 6 (*Saving, loading and camp on the world map*), Part 3
  (*Saving*), Part 8 (*The title screen*, which says that Load Game is
  grayed, and *Export and import*).
- One build ticket for both answers (`write-ticket`).
- A line in 0928 and in 0092 naming the answer to question 1, for each that
  is still open.

**Out (do not do):**
- Any code.
- Leaving Preparations for the world map (1710), the report and notices of
  an import (1664), what a reload or a closed window does to a battle and
  whether the map autosaves (0092), where the
  demo's exported file went (0930), the save screens' own keys (0259), and
  moving the Profile screen's import to the engine's (1415).

## Implementation steps

1. Read the design sections above, 0928, 0092 and 1710, and check that the
   "today" lines in Context still hold.
2. Ask both questions in one message.
3. Record the answers and update the GDD parts.
4. File the build ticket. Facts it can use:
   - The question is the existing `Ask` widget. When the map pops with no
     result, `FlowScreen::advance` (`Stage::WorldMap`) already ends the
     flow, which returns to the title. The map saves through
     `SlotPickerScreen::save_world`.
   - Load Game: enable the item when a slot has a save **or**
     `ImportScreen::can_open(ctx)`. Confirm on an empty slot already plays
     the "denied" sound.
   - If Profile switches: `Ctx::switch_profile` after `add_profile`. Say
     what to do if 1415 is done first.
   - Tests to ask for: the map, `Title`, yes gives the title screen with
     the campaign's mode cleared in `Ctx`; no stays on the map. A fresh
     profile imports a one-save file through Load Game and loads slot 1.
     On the Playdate the item stays gray.
5. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `world-structure.md` and `death-and-difficulty.md` (and `options.md`,
      if Profile changes) each hold Nick's answer in his words, and the rule: the entries, the question's
      choices and where its cursor starts.
- [ ] The build ticket is in `tickets/open/` and covers both answers, the
      Playdate and the tests above.
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the PR says why their text is still right.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build ticket names its own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
