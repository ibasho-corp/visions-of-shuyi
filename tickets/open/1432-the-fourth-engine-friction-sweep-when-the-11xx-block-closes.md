---
id: "1432"
title: "The fourth engine-friction sweep: measure the game's biggest jobs against what they should take, and file the fixes"
type: research
milestone: "Engine: carve"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1172"]
nick_input: none
completed:
---

# 1432 — The fourth engine-friction sweep

## Context

**Sweep trigger:** milestone `11xx`
**Sweep trigger:** area `tooling`

The `engine-friction` skill's *Sweep* starts a sweep when a milestone of
`docs/ROADMAP.md` closes. 1174 scheduled this one for the `11xx` block
(the engine). It waits only for 1172, the command that measures the tree.
`cargo xtask friction-check` fails once the block has no open ticket left
but sweep tickets and no sweep ticket, open or done, names it; this file is
the one that names it, so keep the milestone line. The `11xx` block is
full, so this ticket is in `14xx`.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
it no longer waits for every other open `11xx` ticket. While a sweep ticket
is open, the check skips its area trigger, and those tickets wait on engine
and Playdate work with no date, so the early warning would have stayed off
as long. The area trigger is due now: since the last sweep, `tooling` has
three rows that count, the limit: 0131 (+187 lines, 2.4×), 0144 (+438,
2.0×) and 0877 (+731, 2.1×). They were counted by hand from the log;
confirm with `cargo xtask friction-check`, which prints the count per area.

The earlier sweeps were 1153 (the 15 largest screens, 2026-10-19),
0506's (the playtest area, 2026-10-22) and 1397 (the whole game, on
Nick's request, 2026-11-27). This one follows 1153's model, with the
whole-game slices of 1397 where they suit better (its section in
`docs/engine/friction.md`, *How this sweep ran*).

## Nick input

None on the game's design. But no engine ticket is filed without his OK:
show him the list of findings that need one, the two map-skin shapes among
them, one plain sentence each. For any he turns down, the row and the
marker say "accepted" and why.

## Scope

**In:**
- **Pick the candidates.** `cargo xtask code-lines --tree` (1172) lists
  the game's screens, skins, scenes and flows by production size. Take
  the 15 largest, plus:
  - the dialogue screen and its skin, the battle map scene and the map
    skins, the combat picture stage, the cinematics' shot kinds, the
    options screen (the reference pattern, the low end) and the Playdate
    front end, as 1153 did;
  - every row the last sweep (1397) filed that is not yet done when this
    starts (on 2026-12-22: 1170, 1207, 1274 and most of 1400–1420), and the
    other open `11xx` tickets (1168, 1178, 1184, 1186, 1195): measure what
    is left of each;
  - the three `tooling` rows above;
  - the map skin's four markers left by finished tickets (below);
  - the log's rows after the last `(sweep)` row, by area
    (`cargo xtask friction-check` prints the count per area).
- **Give the four markers of 1316 and 1356 an owner.** Both tickets are
  done, and the log says of both workarounds that nothing was filed because
  Nick had not been asked. In `crates/ui/src/map_view/`: `scene.rs` (the
  touches, and the critters), `sprite/drift.rs` (the effects) and
  `sprite/trees.rs`. Review the two shapes behind them:
  - a scene carries a list of the game's own painted layers over the whole
    map, each with its place in the draw order (three uses today);
  - the sprite skin has a paint step between the ground's pictures and the
    tint wash (one use, the trees).

  Search the engine's open tickets first. Then each marker names the engine
  ticket that replaces it, or says it is accepted, with the reason.
- **For each candidate:** name its job in one sentence; write the
  estimate as the skill's step 1 says, with a reference; measure; read
  the code for the signals (workarounds, copied engine code, the same
  boilerplate a third time). Do not refactor anything here.
- **Review every candidate at 3× or more, or with a signal,** with the
  `engine-friction` skill. Write a row in `docs/engine/friction.md` for
  every candidate, `(sweep)` after the ticket id, its Area and `—` for
  Net, including the ones under 2× (outcome "under 2×"), so the next
  sweep has a baseline; then a section for this sweep under *Sweeps*,
  the findings ranked by ratio × how many screens would shrink.
- **File the findings**, the engine ones after Nick's OK (`engine-change` skill, *Ticket and follow-up*):
  engine tickets in one ticket-only engine PR, each with its generic
  shape and the leak test passed; a game ticket per engine ticket that
  deletes the workaround, blocked by it; game tickets for game-side
  structures. Group findings that share one engine fix. Mark the code
  each engine ticket replaces (`engine-change` §2, step 3). Check the
  engine's open tickets first: a finding one already holds gets a note.

**Out (do not do):**
- Any refactor or engine change (the filed tickets do them).
- Tickets for candidates under 3× with no signal.
- Putting any filed ticket on the Act 1 critical path (ADR-0063 §7).

## Implementation steps

1. List and measure the candidates; write a scratch table first.
2. Estimate each with a reference, then review the ones that trigger.
3. Write the log rows and the *Sweeps* section.
4. Ask Nick for his OK, then file the engine tickets in the engine
   repository, and the game tickets here. Update the four markers.
5. In `docs/ROADMAP.md`, the *Then the next friction sweep* bullet says
   this sweep waits for the whole `11xx` block and is blocked by its other
   open tickets: correct it.
6. Summarize in the Completion notes: the top five findings with ratio,
   outcome and ticket ids.

## Acceptance criteria

- [ ] `docs/engine/friction.md` has a `(sweep)` row for every candidate
      (15 largest plus the named ones), each with Area, estimate,
      measured, `—` for Net, ratio and outcome.
- [ ] Every candidate at 3× or more, or with a signal, has outcome 1, 2
      or 3 with a filed ticket, or outcome 4 with a reason.
- [ ] Every filed engine ticket passes the leak test, and every
      workaround-removal ticket here has its `engine#NNNN` in
      `blocked_by`.
- [ ] `grep -rnE "engine-friction: (1316|1356)" crates/` finds nothing.
- [ ] ROADMAP no longer says this sweep waits for the `11xx` block.
- [ ] `cargo xtask friction-check` passes (the new `(sweep)` rows start
      the area count again).
- [ ] `cargo xtask ticket-lint` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (research: docs, tickets and four comments only).

## Amended by the 2026-12-04 retro

From the [retro of PRs #846–#956](../../docs/research/retro-2026-12-04-prs-846-956.md).

Two changes (REDUND-2). (1) The sweep checks the game's open tickets as well as the engine's for each finding (1429 puts this into engine-friction step 3): 1421, filed by #892, duplicated 1185, and #913 dropped 4 commits (323 lines) and merged `main` 3 times. (2) Start this sweep only once the tickets of #892's delete list (1400–1425) that are not blocked on the engine are done: on 2026-12-22 that leaves 1400 and 1410. The sweep measures what is left of the others.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
