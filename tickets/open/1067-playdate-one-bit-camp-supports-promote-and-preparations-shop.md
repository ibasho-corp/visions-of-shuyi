---
id: "1067"
title: "Playdate: camp, supports and promotion in one bit"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: blocked
blocked_by: ["0606", "1046", "1073"]
blocks: ["1064"]
nick_input: none
completed:
---

# 1067 — Playdate: camp, supports and promotion

## Context

Between Act 1's battles the PC game gets screens Chapter 1 never had:

- **1003**: Supports (the list of pairs and their conversations) and
  Camp (camp events), offered between chapters and from the world map
  menu.
- **0606**: promote and reclass from the between-battle menu (where it
  lives is 0606's question to Nick).

Nick plays Act 1 on his Playdate in 1064, so each needs a one-bit paint
(ADR-0054, ADR-0070), at 50 × 15 cells, in 1038's window style, as
1046 does for results, saves and the ending screens. The
support and camp conversations themselves play on the dialogue screen
(1043).

2026-11-17 friction sweep
([`docs/research/friction-2026-11-17.md`](../../docs/research/friction-2026-11-17.md),
bucket B1): these screens have no content yet, so their one-bit
paints wait until it exists. `supports.ron` has
`pairs: []` and `camp.ron` `events: []` (the game skips camp when it
has nothing, `flow.rs`), and their content is 1073, which waits on the
writer (0766). No seal is given anywhere in
Act 1, so the promote screen can't be reached; whether Act 1 promotes is
asked in 0184 (see 0606). If Nick answers that it doesn't, drop the
promote and reclass paint from the Scope and 0606 from `blocked_by`.
If 0184's writer answer takes 1073 off 1064, this ticket comes off 1064
and off 0512's `blocked_by` with it.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): Preparations, its
shop tab included, is 1746's, so it doesn't wait for the writer.

## Nick input

None. No check after merge (Nick, 2026-10-21): `cargo shuyi frame-png
--playdate` pictures go in the PR, and the rest goes on 1064's
checklist.

## Scope

**In:**
- One-bit paints for Supports, Camp and the promote / reclass screens,
  chosen by `SkinSet`.
- "What's new" marks (1003) told apart without colour (`playdate.md`,
  *Telling things apart without colour*).
- Look tests with the Playdate skin; behaviour tests read the views.

**Out (do not do):**
- Preparations and its shop tab (1746).
- The world map, towns and their shop (1066).
- The conversations' dialogue screen (1043).
- Any PC change.

## Implementation steps

1. Read the screens' views and PC skins, 1046's paints and
   `playdate.md`.
2. Estimate first (ADR-0092): about 200 production lines, by
   comparison with 1046.
3. One paint at a time with its look test.
4. `frame-png --playdate` pictures of each for the PR.
5. Simulator: open Camp and Supports, read a conversation, promote a
   unit (with the debug tools' class change unit if needed).

## Acceptance criteria

- [ ] In the Simulator each screen opens, reads and works.
- [ ] Pictures of each screen in the PR.
- [ ] No PC snapshot changes.
- [ ] Starting rules and anything left to judge by playing are in the
      Completion notes (they go on 1064's checklist).
- [ ] All gates in the `run-gates` skill pass, and the CI `playdate` job.

## Tests required

- Unit (look, Playdate skin): each screen.
- Integration (harness, Playdate skin set): camp → supports → a
  conversation; promote.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
