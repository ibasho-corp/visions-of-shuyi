---
id: "1287"
title: "Small engine adoptions land in the pin PR, and the rest get a ticket only when the game needs them"
type: infra
milestone: M1 Engine
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1287 — Small engine adoptions land in the pin PR, and the rest get a ticket only when the game needs them

## Context

The retro of PRs #616–#735 ([report](../../docs/research/retro-2026-11-17-prs-616-735.md),
T5) found that the pin review's adoption tickets cost more than they
give:

- **Tiny adoptions get a full ticket.** 1283 was estimated at 5 and
  measured 4 production lines. It still got a 72-line ticket and its own
  PR (#734, 32 changed lines) with a full CI run. ADR-0096 §5 and the
  `engine-pin` skill forbid adopting in the pin PR.
- **New adoptions jump the queue; old ones sit idle.** About 12 were
  done within days, none on the Act 1 path. The same idle list (11
  tickets in #700, 12 in #706 and #732) is copied into every pin PR, and
  nothing acts on it. 1282 (#735) rewrote keys #726 had added that day.
- **A stopgap ported removed engine code.** #638 copied ink into
  `crates/content/src/ink.rs` (+187/−25) and #639 deleted it (−278)
  about 2 hours later.

The skill also says "When it's unclear, write the ticket", so every
*New for games* row with any use becomes a ticket.

This ticket supersedes ADR-0096 §5 and its *Adopt in the pin PR*
alternative. Related: 0182 ranks ready work by 1064's chain, and with it
a ticket off that chain is worked only when someone names it. Either
order works (step 5). 1255 also edits the `engine-pin` skill and
`pins.md`'s header: merge the text. 1255's ledger compaction waits for the
row forms set here, so its step 7 comes after this ticket.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the chain follows `blocks` too, because 1064's own `blocked_by` is empty
since 1352 and a walk over `blocked_by` alone finds nothing; the triage names
today's adoption tickets, not the 12 of November.

**The adoption tickets today:** 38 open tickets (about 10% of the backlog's
lines) only move the game onto an engine piece that isn't at the pin yet.
None is on 1064's chain. Their steps quote line numbers that move under them.

## Nick input

None to start. The PR body proposes dropping four tickets too small to be
tickets (step 6). They are closed only after Nick says yes; without an answer
they stay, parked like the rest.

## Scope

**In:**
- A new ADR that supersedes ADR-0096 §5 with three rules:
  1. An adoption under about 50 production lines is done in the pin PR.
     Its row says `adopted here: <files changed>`.
  2. `adopt → NNNN` is only for an adoption that is on 1064's chain (or
     shrinks a ticket on it), deletes game code a later engine change
     will break, or fixes a named game problem (a friction row, an open
     bug, a missed budget). The ticket's Context says which.
  3. Any other gain gets `available: <what it would let the game do>`
     and no ticket.
- The `engine-pin` skill: those rules, and never copy code the engine
  removed into the game.
- `engine-pin --check` accepts `adopted here:` and `available:`.
- The issue's adoption list shows only tickets on 1064's chain (with
  age and *idle*). The others become one count line.
- One triage of the 38 tickets that wait on engine work not at the pin, in
  the PR body: each parked, or proposed for dropping (step 6).

**Out (do not do):**
- Stale `engine#` blockers such as 1228 on engine#2109, and a lint for
  them (0147). "Unblocks NNNN" left `blocked` (1255).
- The watcher's cadence and the pin PR's single push (1255).
- Ranking ready tickets, and `work-ticket` §1's pick rule (0182).
- Doing any of the 38 adoptions.
- The lint for `Parked:` tickets and the stub rule (0181). Only its form is
  used here.

## Implementation steps

1. **ADR.** Write it with `write-adr` (next free number; 0144 explains
   why to check open PRs). Set ADR-0096's `Status:` line to "Accepted;
   §5 superseded by ADR-NNNN", and update both rows of
   `docs/adr/README.md`. Cite #734, #638/#639 and the idle lists.
2. **Ledger check** (`crates/engine-watch/src/ledger.rs`).
   `is_fixed_only` (about line 207) also returns false for a decision
   with `adopted here:` or `available:`. `gains_undecided`'s message
   (line 233) names all four forms. `adopted` (line 122) must keep
   ignoring `adopted here:`. Add a test for that.
3. **Chain** (`crates/engine-watch/src/lib.rs`). 0182 needs the same
   function: whichever lands first writes it, the other calls it. If 0182 is
   not done, add `blocks: Vec<String>` to `OpenTicket`, read in
   `open_ticket` beside `blocked_by` (the line may end in a `#` comment), and
   `pub fn act1_chain(open: &[OpenTicket]) -> Result<HashSet<String>, String>`:
   start at `"1064"` and repeat until nothing new: add each open id a reached
   ticket names in `blocked_by` (no `engine#` ids), and each open ticket that
   names a reached id in `blocks`. While 1064 is open, a chain with no ticket
   but 1064 is an error ("the Act 1 chain is empty: is `blocks` read?"), so
   nothing passes on an empty list. In `fetch::watch` (`fetch.rs`), store it
   in a new `Watch` field. Pass it to `render` (`render.rs`) beside
   `open_ids`, and update both callers (`main.rs` and `watch_report` in
   `crates/xtask/src/engine.rs`).
4. **The issue** (`render.rs`). In `adoptions` (line 218), list only
   chain tickets as now. End with `N more off the Act 1 path, worked
   when someone names them: <ids>`, or nothing when N is 0. Update the
   section's intro (line 152) and the *New for games* text and
   checklist line (lines 148 and 161) with the four forms.
5. **Skill and ledger header.** In `.claude/skills/engine-pin/SKILL.md`:
   - the intro (lines 21–25) and step 4's decisions (lines 101–115) get
     the new rules. Replace "When it's unclear, write the ticket" with
     `available:`. An adoption done here is measured with `cargo xtask
     code-lines --base <the pin commit>`.
   - step 1 (lines 32–36): name only on-chain idle tickets.
   - step 3: if an engine PR removed code the game uses, fix the break
     with its replacement here, or pin the commit before it. Never copy
     the removed code into the game.

   Update the decision list in `docs/engine/pins.md`'s header (lines
   12–22) the same way. If 0182 is not done, add one sentence to
   `work-ticket` §1: "an adoption ticket off 1064's chain is worked
   only when someone names it." Run
   `pwsh -File scripts/sync-agent-skills.ps1`.
6. **Triage, once.** Check the list again first: open tickets whose
   `blocked_by` names an engine ticket that is not in the engine's
   `tickets/done/` at the pin, and that only move the game onto that piece.
   On 2026-12-22:
   - 1168, 1184, 1186, 1211, 1212, 1213, 1214, 1217, 1218, 1221, 1223, 1224,
     1226, 1401, 1402, 1404, 1406, 1407, 1409, 1411, 1412, 1413, 1414, 1415,
     1416, 1417, 1418, 1419, 1420, 1423, 1425, 1450, 1451, 1458;
   - and four small ones: 1215, 1225, 1227, 1552.

   Write one line for each in the PR body: on 1064's chain or not, still
   wanted or not.
   - **Kept ones are parked** in 0181's form: a `Parked:` title prefix (front
     matter and heading), `status: blocked`, and under the heading
     `> **Parked** (who, date): waits for engine#N`.
   - **Then cut to stubs:** what the engine piece replaces, the marked files,
     the estimate, and any decision about the look. The steps are written
     when the engine ticket reaches the pin; git keeps the old text. Cutting
     34 tickets is about 2,800 changed lines, so file it as a docs-only
     ticket of its own (`write-ticket`) and do only the parking here.
   - **The four small ones are a proposal to Nick to drop them.** By rule 1
     each is a pin PR's own work: 1215 removes about 45 production lines and
     adds 10; 1227 removes about 20; 1552 removes about 35 and adds 15; 1225
     changes about 15, not none as it says, because the `draw` of
     `profile.rs` (two paints) and of `chapter_card.rs` (paints a stored
     view) break the planned lint. On his yes, for each: change its code
     markers from `engine#N, moves (game NNNN deletes it)` to plain
     `engine#N`, add "adopt in the pin PR: `<files>`, about N lines" to its
     row in `docs/engine/friction.md`, and move it to `done/` with a note
     saying so.
   - **1239 comes before that drop:** its check fails the pin PR that passes
     engine#N while a marker is left, which is the reminder the ticket gave.
     If 1239 isn't done, leave the four parked and say so in the PR body.

Expected size: about 85 production lines (ledger about 10, chain and
render about 75), 120 lines of tests, about 150 lines of ADR, skill
and header text, and about 150 lines of parking.

## Acceptance criteria

- [ ] A last-section row `fixed: …; adopted here: …` or `available: …`
      for a PR in both *Breaking* and *New for games* passes
      `gains_undecided` (unit test).
- [ ] `adopted("adopted here: x")` is empty (unit test).
- [ ] `act1_chain` follows `blocked_by` and the reverse of `blocks`, and
      skips `engine#` ids: a fixture where 1064 has `blocked_by: []` and one
      ticket says `blocks: ["1064"]` gives that ticket and its own blockers
      (unit test; 0182's, if it added the function).
- [ ] An empty chain while 1064 is open is an error (unit test).
- [ ] The adoption list over a fixture names an on-chain idle ticket
      with its age, and puts an off-chain one only in the count line
      (unit test in `crates/engine-watch/src/tests.rs`).
- [ ] `cargo xtask engine-pin --check` passes on `main`'s ledger.
- [ ] The ADR exists, ADR-0096's status line and the index name it, and
      the skill and `pins.md` header give the four decision forms.
      `sync-agent-skills.ps1 -Check` passes.
- [ ] The PR body has one triage line for each ticket of step 6, each kept
      one is parked, and the ticket that cuts them to stubs is filed.
- [ ] None of the four small tickets is closed without Nick's yes and 1239
      done; each closed one left a plain marker and a friction row.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `ledger.rs` (the two new forms, `adopted` ignoring `adopted
  here:`), `lib.rs` (`act1_chain`), `tests.rs` (the split adoption list).

## Amended by the 2026-11-28 retro

From the [retro of PRs #736–#844](../../docs/research/retro-2026-11-28-prs-736-844.md).

Raise it to the next process ticket: 4 adoption tickets (1345–1347, 1349) were filed and done inside the window while this stayed open. Engine-side estimates ran high: 1347 was estimated at about 150 lines removed and removed 9 net (#812), 1346 at 10 with 2 measured (#814).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
