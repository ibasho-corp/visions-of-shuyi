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
Core today has no terrain with HP; tiles change only by the magic swaps
(0310), through `Command` → `Event` (ADR-0004). The AI (`05xx`), the bots
(`crates/bots`) and the action list (0335: one list of what a unit can do
on a tile) must all see "attack the barricade" as an action.

## Nick input

None: 0097 answered. Nothing to check after merge: verified by tests,
`frame-png` pictures and the bots; what's left to judge in play goes on
1064's checklist.

## Scope

**In:**
- Core: a breakable tile with HP, Def and Res in the battle state; an
  attack command on it (always hits, no crit, no counter, axes and fire
  ×2 after the axe's minimum); a `TerrainBroken` event that swaps the
  tile; no EXP of any kind; replays and the state hash include it.
- Data: the barricade terrain row in `terrain.ron` with what it leaves
  (plain or floor); map placement with an optional HP per tile in the map
  format (0097 allows a map's own HP).
- UI: the forecast against a barricade; its HP in the terrain window;
  the map scene marks it (ADR-0038), every map skin draws it and its
  break.
- AI: enemies break barricades too (0097) when one stands between them
  and their target.
- Bots: the action is in their list (via 0335 if done, else add it where
  they list actions and note it in 0335).

**Out (do not do):** doors and one-way tiles (0338); placing barricades
in Act 1's battles (1474).

## Implementation steps

1. Core state, command, event, tests.
2. Content: terrain row, map format, validation.
3. UI: forecast, info, scene, skins (sprite from the bundle's sets,
   glyph, Playdate).
4. AI and bots.
5. A staged test battle in `assets-test/` with a barricade.

## Acceptance criteria

- [ ] Core tests: attacking a barricade lowers its HP; at 0 it becomes
      plain ground (floor indoors) and paths through it open; an axe
      or a fire spell does double; no EXP is awarded.
- [ ] A replay of the test battle reproduces the same hash.
- [ ] The bots break it when it's the way to the goal (a bot test).
- [ ] `frame-png` pictures of the barricade before and after in all
      skins.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit and property (core); view tests (scene); bot test; snapshot of the
  forecast.

## Lesser targets

Playdate: a one-bit tile and the same rules; no break animation beyond a
still swap if 1314 says `Reduced`. GBA: no target.

## Completion notes

