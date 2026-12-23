---
id: "1020"
title: "Map editor, part 2: units, the battle file and playing the battle"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1019"]
nick_input: none
completed:
---

# 1020 — Map editor: units, the battle file and play

## Context

1019 paints terrain and saves a `.map`. A playable battle also needs a
battle file (`assets/battles/README.md`): player slots, enemies (template
or character, level, AI, boss), reinforcements by turn, the objective and
turn limit, dialogue triggers and talk pairs (ADR-0030, ADR-0035). This
ticket edits the units on top of the painted map, saves the battle file and
lets the modder play the battle straight from the editor. 1085 adds
reinforcements, the objective and turn limit, triggers and talk pairs (split
by ticket 0135: the two together are about 3,500 changed lines, past the
limit of about 3,000 for one PR; ADR-0101).

The battle file has many more fields than the editor edits (rewards, a
village, kegs, tile states, light, music, critters and others: `RawBattle`
in `crates/content/src/battle.rs`), and no writer exists yet: `RawBattle`
only reads. The public `assets/battles/` holds only a README; the battles
are in `assets-private/content/battles/` and `assets-test/battles/`.

Amended 2026-12-22 (full audit): the writer keeps every field, and is
tested on the battles the content loads.
Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None. Verified by tests and `cargo shuyi frame-png` pictures in the PR.
What is left to judge by playing goes on 1023's list for the next playtest
after 1064: build a small battle, play it from the editor, and say what
was hard to find.

## Scope

**In:**
- Placing and removing player slots and enemies on the map; picking a
  template or character, level, AI kind and boss flag from lists built from
  the loaded content (so mod-added classes appear).
- Saving the battle file next to the map (the mod's `battles/`), with a
  battle-file writer in `trpg-content` that writes every field of the
  format.
- A new battle gets defaults for the required fields the editor doesn't
  edit: `difficulty: Normal`, `music: Pool("skirmish")`, `seed: 1`. They
  are in one place in the code, and the modder can change them in the file.
- Saving an existing battle keeps every field the editor can't edit
  unchanged.
- `Play`: validates and starts the battle in the normal battle screen with
  a temporary roster of the slotted characters; quitting returns to the
  editor.
- Everything on the map goes through the map scene and skins (ADR-0038).

**Out (do not do):** reinforcements, the objective and turn limit, triggers
and talk pairs (1085; until then a saved battle has the default Rout);
writing dialogue (0723's tools cover writing); the bots' balance report (1021); chapters and
campaigns (1022).

## Implementation steps

1. Read 1019's editor, ADR-0030, ADR-0035, `crates/content/src/battle*`,
   the flow screen that starts battles (`crates/ui/src/flow*`) and the
   Quick Battle path (which starts a battle without a campaign).
2. Add the battle-file writer over `RawBattle`, with the round trip of the
   first criterion. Compare the raw files, not only `BattleDef`: the light,
   ambience, effects and critters are never put in the `BattleDef`.
3. Add the editing modes to the editor state (unit tests first), then the
   screen.
4. `Play` reuses the Quick Battle start path with the edited battle.
5. Snapshot tests of each mode.

Expected size: about 1,900 changed lines (0135; `cargo xtask pr-size`).

## Acceptance criteria

- [ ] Every battle file the loaded content has, the test files included,
      prints and parses back to the same battle, every field kept (test).
      The test asserts `test_beast` and `quick` are among them, so an empty
      listing fails.
- [ ] A battle holding a village, kegs and critters, opened, given one more
      enemy and saved, loses nothing else (test; no test file holds all
      three, so write its source in the test).
- [ ] A new battle saved from the editor has the stated defaults (test).
- [ ] A battle built in the editor (Harness test) saves, loads with no
      content errors, and can be played to a Rout win by a scripted list of
      commands.
- [ ] Enemies and slots are in the map scene (tests read the scene).
- [ ] No hard-coded keys or literal screen text.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md
      rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: editor modes.
- Integration: the battle-file writer's round trip over the loaded battles.
- Snapshot / integration: each mode; the build-and-play Harness test.

## Completion notes
