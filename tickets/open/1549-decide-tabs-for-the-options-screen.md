---
id: "1549"
title: "Decide: tabs for the Options screen (Graphics, Accessibility, Sound, ...)"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1549 — Decide: tabs for the Options screen (Graphics, Accessibility, Sound, ...)

## Context

Nick, 2026-12-19, during ticket 1521 (cloud shadows; he asked for a
switch in Options to keep the shade off the units): "options menu should
ideally have a rework to split into tabs like Graphics, Accessibility,
Sound, etc."

Today the Options screen (`crates/ui/src/screens/options.rs`, rules in
`docs/design/options.md`, decided by 0805) is one long list of 33 rows
(`Row::ALL`; some show only on some platforms). Its rows include the
speeds, map zoom, threat arrows, range look, intro, opening towns on
arrival, unseen enemies, characters' elements, the volumes,
voices in the dialogue log, auto-advance, asking first, the game mode,
the window look, the big-screen and window settings, and the debug
rows. More are coming: 0261's Chinese font, 1093's Timed presses, 1094's
reduced flash if 0086 decides it, 0093's idle-motion switch if it is
decided, 1619's *Frame rate* row, and a color-blind row if 1729 decides
one. 1714 decides the text size, which sets how many rows fit: read its
answer before drawing the mockups. The engine at the pin also has
ready-made rows for reduced motion, shake strength and flashing (engine
2340; 0093 decides whether the game shows them) and for the picture, sharp
pixels or fill the screen (engine 3240; 0886 decides).

This ticket decides how the screen splits into tabs. It is a look and
layout decision, so it is Nick's (`ask-nick`). Building the tabs is a
separate ticket that this one files.

Amended 2026-12-22 (full audit): the coming rows, the engine's part, the
*Frame rate* row's place and the build ticket's order after 1168's part A
([report](../../docs/research/2026-12-22-full-audit.md)).

**The screen is the engine's.** The game only gives rows to the engine's
`OptionsScreen` (its `crates/ui/src/screens/options.rs`), which shows one
flat list with blank rows between groups. The engine's `TabBar` widget is
engine 3234, open and not scheduled. So tabs need either an engine change
(rows given in named pages, and an action that changes page) or a screen of
the game's own. Show Nick only tabs that one of the two can build.

**The Frame rate row.** The engine caps the game at 60 frames a second
and ships a ready row for it (`OptionRow::frame_cap()`: 30, 60, 120, 144,
165, 240 FPS, Unlimited). The game shows no such row and doesn't save the
choice. 1619 asks Nick whether to show it and builds it, so this ticket
doesn't ask that again unless 1619 is still open and unanswered: then ask
it here, in the same message (question 4), and write the answer into
1619.

## Nick input

**Decision** (`ask-nick`, picture look, rendered mockups of the real
screen; two rounds expected). The questions:

1. **Which tabs, and which row goes in each.** Show every current row
   placed in a proposed set of tabs. Nick named Graphics,
   Accessibility and Sound; the rest are proposals, for example Game
   (speeds, game mode, asking first), Controls (the key-binding screen
   that is already reached from Options) and Display. Include rows that
   could fit two tabs (map zoom: Graphics or Accessibility?) as questions.
2. **How the tabs look and move:** a row of tabs across the top, or a
   list of tabs down the left. With it, **which action moves between
   tabs**: the existing `PrevUnit` and `NextUnit` (the shoulder buttons on
   a controller), or a new action with its own default key. The game has no
   page action today (`keyboard-input`: never a hard-coded key; the actions
   and their default keys come from the keymap). Real games to compare are
   checked before they are named (Fire Emblem Engage's and Three Houses'
   settings, Triangle Strategy, Unicorn Overlord).
3. **Where a new row's tab is decided:** a rule for later tickets (for
   example "a row that changes only how the map looks goes in
   Graphics").
4. **The Frame rate row** (only if 1619 has no answer yet; else show it
   in question 1's tabs like any other row). In plain words: "a row that
   sets the most frames drawn a second, so a fast display can be
   smoother and a laptop can save battery." Yes or no; if yes, in which
   tab, and whether the browser build shows it too. Proposal: yes,
   beside `Fullscreen` in the display settings' tab, on the PC only. Its
   downside: one more row, which most players on a 60 Hz display never
   need. The default rate is technical: 1619 settles it by measuring.

At most three questions go in one message, so with question 4, ask
question 3 in the second round.

## Scope

**In:**
- Mockups of the tabbed screen in the picture look, with today's rows
  (a throwaway skin or a pasted frame-png; never committed, ADR-0146).
- Nick's answer in `docs/design/options.md` (a new section, *Tabs*,
  with his words), and a row in `docs/design/README.md` if the section
  is its own file.
- A build ticket filed with `write-ticket`, which moves each row into its
  tab and adds the tab bar. Search its callers for the shared painters it
  touches (the panels, the hints and key caps) and name the four places
  `write-ticket` lists. It is worked **after part A of 1168** (one
  ordered list of rows, each entry with its condition): the tab is then
  a field of each entry, not one more table. If part A has become its own
  ticket by then, that one goes in `blocked_by`, else 1168. It also names
  the engine's half, if the answer needs one: an engine change (Nick's OK
  first, the `engine-change` skill), with its `engine#NNNN` in
  `blocked_by` once that engine ticket exists.
- The *Frame rate* row's answer in 1619: its tab, and whether the browser
  shows it. If the browser doesn't, say there that `PC_ONLY` isn't enough:
  it means "not on the Playdate", so it includes the web build. 1619
  adds the row, saves `frame_cap` (today `SettingsFile` neither writes nor
  reads it), writes the rule in `options.md` and checks that nothing
  counts frames instead of time before more than 60 is offered.
- Each open ticket that adds an Options row (0261, 1093, 1094, 0093, 1619,
  1729, and any others found by `grep -rln "Options" tickets/open`) gets a
  line naming its tab.
- In the mockups and the build ticket, 1453's two states: the word with
  the cursor has the red bar and the hand; a tab that is only open has
  highlighted text with a thin underline, never a filled bar.

**Out (do not do):**
- Building the tabs (the build ticket) and the *Frame rate* row (1619).
- 1168 (the rows as one list, on the engine's enum rows) and 1463 (the
  title plate): this decision can come before or after either. Only the
  build ticket waits for 1168's part A; it keeps what 1463 did if that
  landed first.
- Changing what any row does or its default.

## Implementation steps

1. Read `docs/design/options.md` and the screen
   (`crates/ui/src/screens/options.rs`, `Row::ALL` and `shown_rows`) to
   list every row as the game
   shows it today, with its condition (the debug rows, the Playdate's
   rows). Read the engine's `options.rs` at the pin and engine 3234 (`gh`,
   or the engine's `tickets/`) for what a tabbed screen would need.
2. Propose a tab set and draw the mockups.
3. Ask Nick with `ask-nick` on an artifact page.
4. Record the answer, file the build ticket, update the tickets above.

## Acceptance criteria

- [ ] `docs/design/options.md` says which tabs the screen has, which row
      goes in each, how the tabs are moved between, and the rule for new
      rows, with Nick's words quoted.
- [ ] A build ticket exists, with 1168's part A in its `blocked_by`
      unless that is done, and each open ticket that adds a row names its
      tab.
- [ ] 1619 has Nick's answer on the *Frame rate* row: shown or not, its
      tab, and whether the browser build shows it.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system (a screen's
      layout is not one: rule 11).
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
