---
id: "1474"
title: "Act 1's battles get barricades, doors and ledges"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0337", "0338"]
blocks: ["1064"] # Nick (0097): Act 1's battles use them, so the Act 1 playtest plays them
nick_input: decision
completed:
---

# 1474 — Act 1's battles get barricades, doors and ledges

## Context

0097 (2026-12-05, `docs/design/terrain.md`, *Barricades, doors and
ledges*) decided the rules, and Nick took every spot offered on Act 1's
maps: "all are fine to add and we can continue to add more to act 1 and
beyond". Each door's kind (through, one-way or locked) is whichever suits
the spot (Nick: "wherever is flavorful"). 0337 builds barricades, 0338
doors and ledges. The spots, from each map's own notes
(`assets-private/content/maps/ch0N.map`):

| Battle | Spot | Gets |
| ------ | ---- | ---- |
| Chapter 3, Greywater Abbey | The breach in the west wall at (15, 11) | A barricade |
| Chapter 3, Greywater Abbey | The reliquary door at (24, 5) | A door |
| Chapter 4, Veyne Hall | The gate (13, 12) Dace shut behind him | A barricade or a door |
| Chapter 4, Veyne Hall | The laundry door (21, 10) that "only looks locked" | A door |
| Chapter 5, The Envoy's House | The barred back door | A barricade |
| Chapter 5, The Envoy's House | The flat roofs above the quay | Ledges down to the quay |

## Nick input

**Decision**, before placing (`ask-nick`, with `frame-png` pictures of
each spot): each door's kind and the Chapter 4 gate's (barricade or
door); and, if any spot gets a locked door, who opens one in Act 1 (a
thief class, a door key item, or a unit Nick names), as Act 1 has no
door keys today. A locked door the party needs to win must have an
opener in the party. Nothing to check after merge: verified by tests,
`frame-png` pictures and the bots; what's left to judge in play goes on
1064's checklist.

## Scope

**In:** the six spots above in the maps and battles (a private content
change, `content-change` skill); each chapter's balance re-checked with
the bots; the bots' winning playthroughs re-recorded where the maps
change them.

**Out (do not do):** the rules (0337, 0338); new spots beyond the table
(a later ticket, or the chapter's own); dialogue (paused, AGENTS.md
rule 3); door keys as items unless Nick's answer asks for them (then a
ticket).

## Implementation steps

1. Ask Nick the decision above; record it in `docs/design/terrain.md`.
2. Place the tiles in `ch03.map`, `ch04.map`, `ch05.map` (private).
3. Run the bots on each chapter (`cargo shuyi playtest`); re-tune or
   re-record per `work-ticket` §1 (balance upstream first).
4. `frame-png` pictures of each spot, cropped (ADR-0118).

## Acceptance criteria

- [ ] Each spot in the table holds its tile, and `docs/design/terrain.md`
      names each door's kind.
- [ ] The bots still win each chapter inside its bands.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Content tests (maps load and validate); the bots' playthroughs.

## Lesser targets

Playdate: the same maps, with 0337's and 0338's one-bit tiles. GBA: no
target.

## Completion notes

