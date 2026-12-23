---
id: "0182"
title: Ready work is ranked by what it unblocks for the Act 1 playtest
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0182 — Ready work is ranked by what it unblocks for the Act 1 playtest

## Context

Nothing ranks ready tickets against the Act 1 playtest (1064), so sessions
take whatever was filed last or is named. Four retros in a row found the
same battles idle
([the first](../../docs/research/retro-2026-11-17-prs-616-735.md), T3;
[the last](../../docs/research/retro-2026-12-14-prs-958-1026.md)). Picking
by hand from almost 500 open files is error-prone.

**1064's chain.** 1064's own `blocked_by` is empty and stays so (ticket
1352). Its blockers say `blocks: ["1064"]` in their own files, and each may
wait on others. The chain is therefore every open ticket reached from 1064
by following `blocked_by` and, the other way round, `blocks`. A walk over
`blocked_by` alone finds nothing. On 2026-12-22 the chain held about 130
open tickets, 103 of them naming 1064 themselves.

`OpenTicket` and `open_ticket()` in `crates/engine-watch/src/lib.rs`, which
this ticket builds on, read only the id and `blocked_by`. The lint's own
`TicketFields` (`crates/xtask/src/tickets.rs`) already reads both.

A ticket is **ready** by the rule of `tickets/README.md`, *Picking the next
ticket*: `status: todo`, every `blocked_by` done, and named in no open
ticket's `blocks`.

What is there today: 1429 put a pick rule in `work-ticket` §1. With no
ticket named, a session takes the oldest ready ticket with
`blocks: ["1064"]` and `nick_input: none`. That rule can't see a ticket
that gates 1064 only through another one, such as 0337 and 0338 (both hold
up 1474), and it says nothing to a session started on a named ticket.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the chain follows
`blocks` too, the `path:` field and the generated lane lists are gone (1352
and 1752 made them pointless), and the command has one name, `next-tickets`.

## Nick input

None to build it. The tool shows one open ranking question: does Playdate
speed work (1057, 1068, 1078) wait for 1170? It is question 9 of 0184, and
this ticket doesn't answer it.

## Scope

**In:**
- The interim rule (step 0), first.
- `cargo xtask next-tickets`: the ready tickets on 1064's chain, ranked.
  (`ticket-next` is another command: the next free number.)
- Two checks in `ticket-lint` over `docs/ROADMAP.md` (step 5).
- `work-ticket` §1 and `tickets/README.md`: with no ticket named, take the
  top row.
- A printed note when a ready chain ticket edits code that another ticket
  retires (step 8).

**Out (do not do):**
- Deciding whether Playdate speed work waits for 1170, or whether the
  Playdate is on the 1064 gate: Nick's (0184).
- Ranking his decisions or stating their cost (0184, 1742): here they are
  only counted. The intended Act 1 share is 1508's.
- `status: blocked` against `blocked_by` (0147). A parked ticket (0181) is
  `blocked`, so it is never ready.
- Whether a ready `engine#NNNN` is past the pin: `work-ticket` §1 keeps
  that check, and this tool never uses the network.
- Writing or generating any part of the ROADMAP (1752).
- Changing a ticket's scope, priority or blockers.

## Implementation steps

0. **Interim, first.** If the rest won't land in the same session, move
   steps 1–8 to a new ticket so that this merges alone. In `work-ticket`
   §1:
   - The pick rule reads: a ready `nick_input: none` ticket that says
     `blocks: ["1064"]`, **or that is in the `blocked_by` of an open ticket
     that does**. Name today's examples after checking them: 0337, 0338 and
     1065.
   - Name the chapter chain, which the rule alone misses because each
     battle now has questions for Nick: **0852** heads it, then 0853, 0854
     and 0512, each needing the one before for its arriving army. 1090's
     skirmishes go beside 0852 (best after 1711's answer, which they don't
     wait for). When 0852 is the
     oldest work left, the session starts by asking its questions.
   - Every answer to "what's next" leads with those tickets and gives the
     Act 1 share of the last 20 merged PRs: how many closed a ticket on
     1064's chain.
   - When the user names a ticket off the chain, say in one line which
     ready chain ticket it passes over, then work the named one.

   Put the pick rule in `tickets/README.md`, *Picking the next ticket*, too.
   Run `pwsh -File scripts/sync-agent-skills.ps1`.
1. In `crates/xtask/src/tickets.rs`, add `title` and `nick_input` to
   `TicketFields` if they aren't read yet, and a `pub(crate) fn load(repo_root)`
   with the folder loop now at the top of `run`, so `run` and the new
   module share it.
2. **The chain**, `act1_chain` in `crates/engine-watch/src/lib.rs`. **Either
   order with 1287**, which needs the same function: if it is there, call
   it; if not, write it here:
   - add `blocks: Vec<String>` to `OpenTicket`, read in `open_ticket()`
     beside `blocked_by` (the line may end in a `#` comment);
   - `pub fn act1_chain(open: &[OpenTicket]) -> Result<HashSet<String>, String>`:
     start at `"1064"` and repeat until nothing new. Add each open id a
     reached ticket names in `blocked_by` (no `engine#` ids), and each open
     ticket that names a reached id in `blocks`;
   - while 1064 is open, a chain with no other ticket is an **error**, so no
     check can pass on an empty list.
3. **New module `crates/xtask/src/ready.rs`.**
   - Ready is the rule above; any `engine#` id in `blocked_by` means not
     ready. **Either order with 1483**, whose `tickets ready` needs the same
     rule: one function, written by whichever lands first.
   - Rank the ready chain tickets by (a) how many open chain tickets wait on
     each, directly or not, most first; (b) ready since: the latest
     `completed` date among its blockers, oldest first (none counts as
     oldest); (c) id.
   - Leave `nick_input: decision` and `answer-first` tickets out, and count
     them in one line: `N questions on the path wait for Nick (ask-nick)`.
   - A second line names the chain tickets held only by `engine#` ids.
   - The summary gives the chain's open count and names
     `cargo xtask act1-coverage`, which prints what each chapter lacks.
4. **Output and wiring.** One row a ticket: rank, id, the count from (a),
   the ready-since date, `setup` when `nick_input: setup`, the title.
   `--all` adds the ready tickets off the chain, by id. A
   `Some("next-tickets")` arm in `dispatch` and a line in `USAGE`
   (`crates/xtask/src/main.rs`).
5. **The lint**, in `tickets::run`, over `docs/ROADMAP.md`:
   - **Off the path** (an error). Take the text from `**Off the path**` to
     the next `## ` heading, and collect the bold ids and bold ranges
     (`**1211**–**1229**`, `**1203–1206**`) that are game tickets. One that
     is in `act1_chain` is reported: "on the Act 1 path (1064 waits on it
     through `<blocker>`) but listed Off the path". `<blocker>` is the chain
     ticket at the other end of the edge: the one that names it in
     `blocked_by`, or the one it names in `blocks`. A missing ROADMAP or
     paragraph is an error.
   - **Finished work** (a warning). A bold id under *Act 1 critical path*
     that is in `done/` and not struck through.
6. In the same PR, bold every plain game ticket id in the *Off the path*
   paragraph, but not engine numbers or "after 1064" (1752 does this if it
   lands first). If the lint fails on `main`, fix the data, never the rule.
7. **The skill.** `work-ticket` §1 replaces step 0's hand-picked names with:
   run `cargo xtask next-tickets`, take the top row and say in one sentence
   why. A ready ticket from Nick's newest feedback round goes before it,
   value-only tweaks first and together in one PR. A ticket off the chain is
   worked only when the user names it. The same in `tickets/README.md`; sync
   the skills.
8. **Retiring code.** Read an optional `retires:` list of paths on a ticket
   (1170 gets `crates/playdate/src/pd/`; 1204–1206 their paths). Print one
   line for each ready chain ticket whose Scope names such a path:
   `1068 edits code 1170 retires; which goes first is Nick's ranking call
   (0184)`. Never change the rank for it.

**Estimated size:** about 200 production lines and 200 of tests.

## Acceptance criteria

- [ ] Step 0 has landed, first or in the same PR, in `work-ticket` §1 and
      `tickets/README.md`.
- [ ] On a fixture where 1064 has `blocked_by: []` and one ticket says
      `blocks: ["1064"]`, the chain holds that ticket and its own blockers.
      An empty chain while 1064 is open is an error.
- [ ] A ticket that an open ticket names in `blocks` is not listed as ready.
- [ ] `cargo xtask next-tickets` on `main` lists only ready tickets on
      1064's chain, with no question for Nick among them, and prints the
      count of those. The PR shows the output.
- [ ] `cargo xtask ticket-lint` fails on a fixture where a chain ticket is
      in *Off the path*, whichever key put it on the chain, warns on a done
      ticket named as open, and passes on `main`.
- [ ] A ticket named by step 8's line ranks the same with and without it.
- [ ] `work-ticket` §1 and `tickets/README.md` name the command, and
      `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The ticket changes no game system (no GDD part to update).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`engine-watch`): `blocks` read with and without a comment; the chain
  over both keys; done and `engine#` ids skipped; the empty-chain error.
- Unit (`ready.rs`): readiness with an `engine#` blocker and with a
  `blocks`-only blocker; the ranking by count, date and id; questions left
  out and counted; the retiring line.
- Unit (`tickets.rs`): bold ids and both forms of range; plain and engine
  numbers ignored; the error names the blocker for each key; a missing
  paragraph; the finished-work warning.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
