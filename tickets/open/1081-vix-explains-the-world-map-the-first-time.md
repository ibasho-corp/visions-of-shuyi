---
id: "1081"
title: "Vix explains the world map the first time the army reaches it"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1007", "1070"]
blocks: ["1064"]
nick_input: decision
completed:
---

# 1081 — Vix explains the world map the first time

## Context

Nick, while ticket 1007 built the world map (2026-10-29): "we can also
have Vix give a small tutorial the first time hitting the world map".
Vix is the tutorial guide (`docs/design/tutorial.md`, ticket 0731); she
speaks through one-time tips (`assets/data/tips.ron`, `crates/ui/src/tips.rs`)
and checklist lessons (`assets/data/lessons.ron`, 0456), each shown by the
player's tutorial level.

The world map's controls (1007, `docs/design/controls.md` *World map*):
the cursor's keys jump place to place, Confirm travels (battles start on
arrival, towns open on arrival unless Options says not), Previous/Next unit
go through the places, Your army and Find, Cancel opens the menu (Save,
Camp, Options). The symbol plates and level markers are in
`docs/design/look-and-feel.md` *The world map*.

**Tips outside battle already exist** (0874, 1291). A screen asks for one
with `TipScreen::once` (`crates/ui/src/tips/screen.rs`), as the Profile
screen does (`screens/profile.rs`, `update`); their triggers are the
`When::Screen` rows of `screens/battle/triggers.rs`. A tip shows **once per
player profile** (ADR-0069), not once per campaign, and only at the
tutorial levels that show tips (`tips::shown_in`). A **lesson** shows once
per campaign, but lessons run only inside a battle today
(`screens/battle/lessons.rs`).

Amended 2026-12-22 (full audit): uses the tips' path outside battle, and
the criteria follow how often a tip and a lesson show ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

**Decision, before building:** what Vix teaches and how, shown as a
rendered mockup of the world map with her tip (`ask-nick`), each option
with its build cost:

- **One tip.** Small (this ticket). Shows once per player profile, so not
  again in a second campaign.
- **A short checklist lesson** (travel, a town, Find, the menu). Larger:
  lessons have to be made to run outside a battle first, so it is a ticket
  of its own. Shows once per campaign.
- **A tip now, and a lesson for the menu later.** This ticket, then that
  one.
- Or describe your own.

Also ask which tutorial levels see it: today tips show only at Full, so
another answer changes that rule for this tip.

The words are a plain instructional tip, which the pause on dialogue
writing allows (the `story-writing` skill, *What the pause still allows*).
Nick checks nothing after merge (2026-10-21): frame-png pictures linked
from the PR, and the feel goes on 1064's checklist.

## Scope

**In:**
- A tip the first time the world map opens, by a new trigger
  (`FirstWorldMap`), shown per the tutorial level like the other tips.
- Its text in the tips file (`tips.ron`, the private content's by the
  `content-change` skill, and its public stand-in in `assets/data/`), keys
  named through `{Action}` placeholders (`keyboard-input` skill), never a
  key.
- If Nick picks a lesson: file its ticket (`write-ticket`), with lessons
  outside battle as its first step, and don't build it here.

**Out (do not do):**
- Changes to the world map's rules or controls (1007, 1008).
- Vix explaining skirmishes (1008 may add its own tip).

## Implementation steps

1. Read `tutorial.md`, `crates/ui/src/tips/screen.rs` (`TipScreen::once`,
   `coming_lines`, `OUT_OF_BATTLE`), the `When::Screen` rows of
   `screens/battle/triggers.rs`, how `screens/profile.rs` pushes its tip,
   and `crates/ui/src/screens/world_map.rs`.
2. Ask Nick (Nick input) with a mockup on 1070's real map.
3. Add `TipTrigger::FirstWorldMap` (`crates/content/src/tip.rs`), its row
   with `When::Screen`, its place in `OUT_OF_BATTLE`, and the text.
4. Preload its clip: `TitleScreen::tip_lines` takes `OUT_OF_BATTLE` apart
   by name and returns nothing where saves can't be exported, so fix both
   for a tip that doesn't depend on exporting; and let
   `WorldMapScreen::keep_voices` keep the tip's `coming_lines` too, for an
   army that arrives from a battle.
5. Push `TipScreen::once` from `WorldMapScreen` on its first update.
6. Tests and frame-png pictures.

Expected size: about 40 production lines (a trigger, its row, the preload
and the push; the box is the existing one).

## Acceptance criteria

- [ ] Nick's answer is in `docs/design/tutorial.md`.
- [ ] The tip shows the first time the world map opens and, as every tip
      does, once per player profile: not on a second visit, nor in a second
      campaign of that profile (Harness tests on the test world map).
- [ ] If Nick picked a lesson, its ticket exists and says once per
      campaign, tested on a second visit and in a second campaign.
- [ ] It names keys only through placeholders (`cargo shuyi check-keys`).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the trigger has a row (`unknown_triggers` finds none missing), and
  the tip's line is among those kept loaded before it shows.
- Integration (Harness): the first world map shows it; a second visit, a
  world-map save loaded later and a second campaign on the same profile
  don't; a new profile does; a tutorial level without tips doesn't.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
