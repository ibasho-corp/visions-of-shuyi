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

Today the Options screen (`crates/ui/src/screens/options/`, rules in
`docs/design/options.md`, decided by 0805) is one long list. Its rows
include the speeds, map zoom, threat arrows, range look, intro, opening
towns on arrival, unseen enemies, characters' elements, the volumes,
voices in the dialogue log, auto-advance, asking first, the game mode,
the window look, the big-screen and window settings, and the debug
rows. More are coming: 0261's Chinese font, 0860's New Game options,
1550's switch for the cloud shade over the units, and 0093's idle-motion switch if it
is decided.

This ticket decides how the screen splits into tabs. It is a look and
layout decision, so it is Nick's (`ask-nick`). Building the tabs is a
separate ticket that this one files.

## Nick input

**Decision** (`ask-nick`, picture look, rendered mockups of the real
screen; two rounds expected). The questions:

1. **Which tabs, and which row goes in each.** Show every current row
   placed in a proposed set of tabs. Nick named Graphics,
   Accessibility and Sound; the rest are proposals, for example Game
   (speeds, game mode, asking first), Controls (the key-binding screen
   that is already reached from Options) and Display. Include rows that
   could fit two tabs (map zoom: Graphics or Accessibility?) as questions.
2. **How the tabs look and move:** a row of tabs across the top moved
   with the page keys the game already has (`keyboard-input`: never a
   hard-coded key; the actions and their default keys come from the
   keymap), or a list of tabs down the left. Real games to compare are
   checked before they are named (Fire Emblem Engage's and Three Houses'
   settings, Triangle Strategy, Unicorn Overlord).
3. **Where a new row's tab is decided:** a rule for later tickets (for
   example "a row that changes only how the map looks goes in
   Graphics").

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
  `write-ticket` lists.
- Each open ticket that adds an Options row (0261, 0860, 0093, 1550, and any others found by `grep -rln
  "Options" tickets/open`) gets a line naming its tab.

**Out (do not do):**
- Building the tabs (the build ticket).
- 1168 (the rows on the engine's enum rows) and 1463 (the title plate):
  either order works. If one lands first, the build ticket keeps what
  it did.
- Changing what any row does or its default.

## Implementation steps

1. Read `docs/design/options.md` and the screen
   (`crates/ui/src/screens/options/`) to list every row as the game
   shows it today, with its condition (the debug rows, the Playdate's
   rows).
2. Propose a tab set and draw the mockups.
3. Ask Nick with `ask-nick` on an artifact page.
4. Record the answer, file the build ticket, update the tickets above.

## Acceptance criteria

- [ ] `docs/design/options.md` says which tabs the screen has, which row
      goes in each, how the tabs are moved between, and the rule for new
      rows, with Nick's words quoted.
- [ ] A build ticket exists, and each open ticket that adds a row names
      its tab.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system (a screen's
      layout is not one: rule 11).
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
