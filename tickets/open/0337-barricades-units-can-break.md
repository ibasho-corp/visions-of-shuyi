---
id: "0337"
title: "Barricades that units can break"
type: feature
milestone: M2 Core rules
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0097"]
nick_input: none
completed:
---

# 0337 — Barricades that units can break

## Context

Nick (2026-11-22) wants breakable terrain such as barricades for some
battles; 0097 decided the rules (2026-12-05, `docs/design/terrain.md`,
*Barricades, doors and ledges*): 20 HP, Def 0, Res 0 (tunable, a map may
set its own HP); anyone breaks it, enemies too, with any weapon or spell
from its normal range; **axes and fire spells do double**; no unit or
weapon EXP; shots pass over it; never dodges, never crit; it never hits
back; broken, it becomes plain ground (floor indoors); fliers can't
cross a standing one. Act 1 uses it (Chapters 3 and 5, maybe 4), placed
by 1474, so this is on the Act 1 critical path.
Core today has no terrain with HP. The AI (`crates/core/src/ai.rs`), the bots
(`crates/bots`) and the action lists must all see "attack the barricade" as
an action: the action menu's (`BattleState::actions_at`,
`crates/core/src/battle/actions.rs`, from 0335) and the bots'
(`legal_commands`, `crates/core/src/legal.rs`).

**The powder kegs of 1443 are the pattern to copy**
(`crates/core/src/battle/kegs.rs`): an object the battle file places, its
state on `BattleMap` (`kegs`), its tile closed by `BattleMap::blocks`, its own
events, and a mark in the map scene that every skin draws.

**Kegs and barricades meet.** `magic.md` (*Powder kegs*) decided that a blast
"breaks fences". 1443 left that out because no barricade existed. Today
`stops_blast` ends an arm **before** any tile no movement type can enter, so
a barricade on such a terrain would stop the blast like a wall and stay
whole.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the keg pattern, the blast, the starting rules below and the size.

## Nick input

None: 0097 answered. List the starting rules under *In* in the PR and the
Completion notes, in plain words, so that Nick can veto one. Nothing to check after merge: verified by tests,
`frame-png` pictures and the bots; what's left to judge in play goes on
1064's checklist.

## Scope

**In:**
- Core: a breakable tile with HP, Def and Res in the battle state; an
  attack command on it, by weapon or spell (always hits, no crit, no
  counter, axes and fire ×2 after the axe's minimum); a `TerrainBroken`
  event that swaps the tile; no EXP of any kind; replays and the state hash
  include it.
- **A keg's blast that reaches a barricade breaks it** (decided:
  `magic.md`), whatever HP it has left, and the arm stops there: change
  `blast_tiles` in `battle/kegs.rs`, whose list then holds the barricade's
  tile and nothing past it.
- **Starting rules**, where the design is silent. Write each in
  `terrain.md`, *Barricades, doors and ledges*, marked *the agent's starting
  rule*:
  - Any strike whose element is Fire counts as a fire spell for the double
    damage, a named character's Combat Art included.
  - A Fire tile cast on a barricade counts as a fire spell's hit on it, and
    leaves no tile state.
  - The ground left when it breaks is ordinary open ground: tile states work
    on it from then on.
  - The minimum damage of bows and spears (0333) applies before any
    doubling, as the axe's does. Either order with 0333: if it isn't done,
    add a line there to test it on a barricade.
- A kicked keg stops against a barricade. `kick_end` probably does this
  already, so it needs only a test.
- Data: the barricade terrain row in `terrain.ron` with what it leaves
  (plain or floor); map placement with an optional HP per tile in the map
  format (0097 allows a map's own HP).
- UI: the forecast against a barricade; its HP in the terrain window;
  the map scene marks it (ADR-0038), every map skin draws it and its
  break.
- AI: enemies break barricades too (0097) when one stands between them
  and their target.
- The attack is in `actions_at` and in `legal_commands`, so the menu and the
  bots offer it.
- `terrain.md`, `magic.md` (*Powder kegs*), and GDD part 5
  (`assets-private/gdd/`, the kegs' blast), plus part 3 if its barricades
  text would now be wrong.

**Out (do not do):** doors and one-way tiles (0338); placing barricades
in Act 1's battles (1474).

## Implementation steps

**Expected size** (ADR-0101): the kegs (1443) took about 1,800 added lines
for the same layers, so plan for about 2,000. Estimate again before coding.
If it passes about 2,000, split first with `write-ticket`: this ticket keeps
core, content, AI and bots, with a plain mark in the scene; a second one,
blocked by this, takes the forecast, the info window and the skins, and is
added to 1474's `blocked_by`.

1. Core state, command, event, the blast, tests.
2. Content: terrain row, map format, validation.
3. UI: forecast, info, scene, skins (a sprite from the bundle's sets, the
   glyph look, the Playdate).
4. AI, `actions_at`, `legal_commands` and the bots.
5. A staged test battle in `assets-test/` with a barricade and a keg beside
   it.

## Acceptance criteria

- [ ] Core tests: attacking a barricade lowers its HP; at 0 it becomes
      plain ground (floor indoors) and paths through it open; an axe
      or a fire spell does double; no EXP is awarded.
- [ ] Core tests: a keg's blast breaks a barricade it reaches and touches
      nothing past it; a Combat Art that strikes with Fire does double; a
      Fire tile cast on a barricade damages it, doubled, and leaves no tile
      state; a kicked keg stops against it.
- [ ] `legal_commands` lists the attack on a barricade in range, and
      `actions_at` agrees with `apply` (`actions_at_agrees_with_apply` in
      `crates/bots/src/record/tests.rs` still passes).
- [ ] `terrain.md` has the starting rules, marked as the agent's, and the PR
      lists them for Nick.
- [ ] A replay of the test battle reproduces the same hash.
- [ ] The bots break it when it's the way to the goal (a bot test).
- [ ] `frame-png` pictures of the barricade before and after, in the picture
      look and the Playdate skin, are in the private repository's
      `pictures/`, linked from the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit and property (core); view tests (scene); bot test; snapshot of the
  forecast.

## Lesser targets

Playdate: a one-bit tile and the same rules; no break animation beyond a
still swap if 1314 says `Reduced`. GBA: no target.

## Completion notes

