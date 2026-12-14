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

The retro of PRs #616–#735 ([report](../../docs/research/retro-2026-11-17-prs-616-735.md),
T3) found that nothing ranks ready tickets against the Act 1 playtest
(1064). Sessions took whatever was filed last: 47 of 100 PRs went to
privacy, release, legal and writer work, and 2 went to the critical
path. Ready path tickets such as 0852–0854, 1065, 1090 and 0606 sat
idle all week. `work-ticket` §1 says only "prefer the lowest number on
the Act 1 critical path", and picking by hand from 243 open files is
error-prone.

The retro also found the backlog contradicting the ROADMAP: 1068 is on
the path (1064 and 0512 list it) but was blocked by 1170, which
`docs/ROADMAP.md` lists under *Off the path*. Nothing checks that. The
data fix for 1068 (`blocked_by: []`, an either-order note on 1170) is
made when this ticket is filed; if 1068 still lists 1170, step 6 makes
it. This ticket adds the check so it can't come back.

Readiness is already defined (`tickets/README.md`, *Picking the next
ticket*); this ticket uses that rule as is.

2026-11-17 friction sweep ([report](../../docs/research/friction-2026-11-17.md),
bucket B5 with 1180, 1207, 0173, 1170 and 1294):
- **1064's blocker list is kept by hand.** It held 163 ids on `adb04590`
  (more are being added) and 42 commits have edited it, so parallel sessions conflict on one line.
  The ROADMAP's lane lists are hand-kept the same way. Steps 8–9 derive
  both from a `path:` field.
- **Playdate order is a ranking call.** Speed tickets 1057 and 1068 (both
  on 1064) and 1078 land on Playdate code that 1170 disconnects, and
  1170 is listed *Off the path*. Ranking by what a ticket unblocks would
  put 1170 before them, which reverses the retro's choice to take 1170
  off 1068's `blocked_by`. Which comes first on the Act 1 gate is
  Nick's ranking call, not this tool's: the output shows the question
  (step 10) and never reorders it.

**Amended by the [feedback-latency retro](../../docs/research/feedback-latency-2026-11-24.md) (2026-11-24).** Ready work was passed
over for a day to two weeks with no decision in the way (0485, 0488,
0491: about 362 h; 1311: about 46 h; 0528 about a day after it was
unblocked). Rank the newest feedback round's ready tickets first (today
1311, 1320 once its engine ticket lands, 0528, 0610, 0485, 0488, 0491),
then the clean-ups that block a feedback build (0335, which 0334 has
waited on about 160 h since its decision). Tag value-only tweaks when
filing so they go first, in one PR per round.

2026-12-03 (ticket 0877): `cargo xtask act1-coverage` prints what each
Act 1 chapter still lacks (art, voices, seals, supports and the rest).
When this ticket's ranking output is built, add one line to it naming
that command, beside the ranked list.

2026-12-14: Amended by the 2026-12-14 retro (docs/research/retro-2026-12-14-prs-958-1026.md): priority raised to high. Fourth window with the same idle battles: 0852, 0853, 0854, 1065 and 1090 had no commit since #985 (12-04) or earlier. The interim rule 1429 put in `work-ticket` §1 (`.claude/skills/work-ticket/SKILL.md:22–25`) applies only when no ticket is named, so a session started on a named ticket never meets it. 44 tickets in 1064's `blocked_by` are ready; 18 of them are `nick_input: none`. Do the interim first (step 0), then the rest. 0852 hides Nick work, a parts-list face for Oriel (its line 145); building with a placeholder face is fine. Siblings: 1501 asks Nick for the intended Act 1 share, which step 0 then reports against.

## Nick input

None to build it. The tool surfaces one open ranking question (step 10):
does Playdate speed work (1057, 1068, 1078) wait for 1170? It goes to
Nick with his other questions (0184), and this ticket doesn't answer it.

## Scope

**In:**
- The interim (step 0), done before the rest: every
  "what's next" answer leads with the oldest ready `nick_input: none`
  1064 blockers and states the Act 1 share of the last 20 merged PRs,
  and the `work-ticket` rule also reaches a session started on a named
  ticket.
- `cargo xtask ready-tickets`: the ready tickets in 1064's transitive
  `blocked_by`, ranked (steps 2–3). Named so it is not confused with
  0131's `ticket-next` (the next free number).
- `ticket-lint`: an error when a ticket the ROADMAP's *Off the path*
  paragraph names is in 1064's transitive `blocked_by`.
- `work-ticket` §1 and `tickets/README.md` *Picking the next ticket*:
  with no ticket named, take the top of `ready-tickets`.
- A `path:` frontmatter field (`act1`, optional, with an optional
  `lane:` letter), 1064's `blocked_by` derived from it, and the
  ROADMAP's lane lists generated from the same fields (steps 8–9).
- A printed note when a ready chain ticket edits code that a ready
  off-path ticket retires (step 10).

**Out (do not do):**
- Deciding whether Playdate speed work waits for 1170, or whether the
  Playdate is on the 1064 gate at all: Nick's calls (0184).
- `status: blocked` against `blocked_by` (0147 does it). The `parked`
  status (0181): it isn't `todo`, so a parked ticket is never ready.
- Ranking Nick's decisions and stating their cost (0184). Here
  decision tickets are only counted.
- Whether a ready `engine#NNNN` is past the pin (`work-ticket` §1
  keeps that check; this tool never uses the network).
- Rules on which kinds of off-path work may run (adoptions: 1287;
  writer tooling: 0773).
- Changing any ticket's scope or priority.

## Implementation steps

0. **Interim, done first** (2026-12-14 retro). If steps 1–10 won't
   land in the same session, split them into a new ticket
   (`write-ticket`) so this step merges now on its own. In
   `work-ticket` §1 (lines 21–25):
   - Any answer to "what's next" lists first the oldest ready
     `nick_input: none` tickets in 1064's `blocked_by` (the retro
     named 0852, 0853, 0854, 1065, 1090), then anything else, and gives the
     Act 1 share of the last 20 merged PRs (how many closed a ticket on
     1064's chain).
   - When the user names a ticket off the chain, say in one line which
     ready chain ticket it passes over, then work the named one.
   Mirror it in `tickets/README.md` and run
   `pwsh -File scripts/sync-agent-skills.ps1`. Step 7 later replaces
   the hand-picked list with `ready-tickets`' top row.
1. In `crates/xtask/src/tickets.rs`, add `title` and `nick_input`
   reads to `TicketFields` (filled in `parse_ticket`; `completed` is
   read already), and a `pub(crate) fn load(repo_root: &Path) ->
   (Vec<Ticket>, Vec<String>)` (tickets, folder read errors) that does
   the folder loop now at the top of `run`, so `run` and the new module
   share it. Make `Ticket`, `Folder` and `TicketFields` `pub(crate)`.
2. New module `crates/xtask/src/ready.rs`:
   - The chain is `trpg_engine_watch::act1_chain(open: &[OpenTicket])
     -> HashSet<String>` (xtask already depends on the crate): open ids
     reached from `"1064"` through `blocked_by`, skipping `engine#` ids
     (done ids are not in `open`). **Either order with 1287**, which
     needs the same walk for the pin issue: if 1287 is done, call it;
     if not, add it to `crates/engine-watch/src/lib.rs` here, with its
     unit test, and 1287 reuses it.
   - Ready = `status: todo`, and every `blocked_by` id is a done game
     ticket. Any `engine#` id means not ready.
   - Rank the ready chain tickets by, in order: (a) how many open chain
     tickets wait on it, directly or not, most first; (b) ready since:
     the latest `completed` date among its blockers, oldest first (no
     blockers counts as oldest); (c) id.
   - Leave `nick_input: decision` tickets out of the list. Print one
     line under it instead: `N decision tickets on the path wait for
     Nick (ask-nick)`.
   - Print another line naming chain tickets held only by `engine#` ids
     (today that would have shown 1170 under 1068).
3. Output: one row per ticket with rank, id, the count from (a), the
   ready-since date, `setup` when `nick_input: setup`, and the title.
   `--all` adds the ready tickets that are not on the chain, below a
   heading, sorted by id.
4. Wire it in `crates/xtask/src/main.rs`: a `Some("ready-tickets")`
   arm in `dispatch` (beside `code-lines`, line 110) and a line in
   `USAGE`.
5. The lint: in `tickets::run`, read `docs/ROADMAP.md`. Take the text
   from `**Off the path**` to the next `\n## `. Collect bold ids
   `**NNNN**` and bold ranges (`**1211**–**1229**` and `**1203–1206**`
   both occur; en dash or hyphen), and keep those that are game ticket
   ids. Report each one in `act1_chain`: "`<path>`: on the Act 1 path
   (1064 waits on it through `<blocker>`) but listed Off the path in
   docs/ROADMAP.md", where `<blocker>` is 1064 or a chain ticket whose
   `blocked_by` names it.
   A missing ROADMAP or paragraph is an error too.
6. In the same PR, bold every game ticket id in that paragraph that is
   plain today (0042, 0043, 0045, 0054, 0236, 0237, 0239, 0718–0726, 0825,
   0826, 0901, 0903, 0906, 0907, 0908, 1011–1024, 1048, 1049,
   1052–1054, 1183–1187). Leave engine numbers and "after
   1064" plain. If the lint fails on `main`, fix the data, never the
   rule (1068 → 1170 is the one case found when this was written).
7. Edit `.claude/skills/work-ticket/SKILL.md` §1, the "Otherwise list
   candidates" bullet: run `cargo xtask ready-tickets`, take the top
   row, and say in one sentence why. A ticket off the chain is worked
   only when the user names it. Mirror it in `tickets/README.md` and
   run `pwsh -File scripts/sync-agent-skills.ps1 -Check`.
8. **`path: act1`.** Add `path` and `lane` to `TicketFields` (optional;
   `path` is `act1` or absent, `lane` one capital letter). In this PR,
   set `path: act1` on every ticket in 1064's `blocked_by` when this
   ticket starts (163 on `adb04590`), and `lane:` where the ROADMAP's *Act 1 critical path* puts it
   in a lane. `cargo xtask ticket-lint --fix-path` rewrites 1064's
   `blocked_by` as the sorted ids of open and done tickets with
   `path: act1`; plain `ticket-lint` fails when they differ. A new path
   ticket then edits only its own file. Say so in `write-ticket` and
   1064's Context.
9. **ROADMAP lanes.** Between `<!-- lane X: generated -->` and
   `<!-- /lane X -->` markers, the same `--fix-path` writes each lane's
   tickets (bold id, title, ~~struck~~ when done) in `blocked_by` order.
   The prose around a list stays hand-written. The lint fails on a
   stale list. Convert the lanes whose lists are plain ids; leave a lane
   whose order is written in prose for a later pass and name it in the
   completion notes.
10. **Retiring code.** Read an optional `retires:` list of paths on a
    ticket (1170 gets `crates/playdate/src/pd/`; 1204–1206 their
    paths). Under the list, print one line per ready chain ticket whose
    Scope names a retired path: `1068 edits code 1170 retires; which
    goes first is Nick's ranking call (0184)`. Never change the rank.

Expected size: about 180 production lines (`ready.rs` about 130, the
lint about 50) and 200 lines of tests, plus about 120 production and
120 test lines for steps 8–10 and one frontmatter line on each of those tickets.

## Acceptance criteria

- [ ] Step 0's interim lands first (alone, if the rest is split), and `work-ticket` §1
      says what a named-ticket session does and asks for the Act 1
      share of the last 20 PRs.
- [ ] `cargo xtask ready-tickets` on `main` lists only tickets that are
      ready and in 1064's transitive `blocked_by`. The PR body shows
      the output.
- [ ] No `nick_input: decision` ticket is in the list, and the
      decision count line is printed.
- [ ] `cargo xtask ticket-lint` fails on a fixture where an on-path
      ticket is blocked by a ticket in *Off the path* (the 1068/1170
      case), and passes on `main`.
- [ ] `work-ticket` §1 and `tickets/README.md` name the command, and
      `sync-agent-skills.ps1 -Check` passes.
- [ ] 1064's `blocked_by` equals the `path: act1` tickets, `ticket-lint`
      fails on a fixture where they differ or a generated lane list is
      stale, and `--fix-path` makes both pass again.
- [ ] On `main` the output prints the 1170 line for 1057 and 1068 (or
      says why not) and their rank is the same with and without it.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`ready.rs`, and `act1_chain` in engine-watch if added here):
  the chain skips done and `engine#` ids; an
  `engine#` blocker makes a ticket not ready; ranking by count, then
  ready-since, then id; decision tickets left out and counted.
- Unit (`tickets.rs`): bold ids and both kinds of range are read from
  a fixture paragraph; plain numbers and engine numbers are not; the
  off-path error names the chain blocker; a missing paragraph is an
  error; `path`/`lane` read and rejected when malformed; 1064's list
  and a lane block regenerated from fixture tickets.

## Amended by the 2026-11-28 retro

From the [retro of PRs #736–#844](../../docs/research/retro-2026-11-28-prs-736-844.md).

Second window with the same untouched content tickets (0852–0854, 1065, 1090). Add an interim line to work-ticket §1, deleted when `next-tickets` ships: without a named ticket, take the oldest ready ticket with `blocks: ["1064"]` and `nick_input: none` (23 today, led by 0610, 0534 and 0852). The ranking must surface open process tickets that unblock 1064 (0184, 0181) ahead of newly filed ones. Add ROADMAP drift as a lint case: ROADMAP:460–463 says 0531 shipped 8 recorded wins, it shipped 24 (ADR-0130); 13 done tickets are struck by hand.

## Amended by the 2026-12-04 retro

From the [retro of PRs #846–#956](../../docs/research/retro-2026-12-04-prs-846-956.md).

Third window with Chapters 6–8's battles idle (PRIO-1). The interim line above was never applied; it moves to 1429, which lands it in work-ticket §1, so this ticket only deletes it when `next-tickets` ships. More ROADMAP drift for the lint case: lines 215 and 618 still list 0825 (merged #846, 11-26), and lines 510 and 622 still list 0532 (merged #873, 11-27). The chain's open count went 95 → 101 in the window (29 joined, 23 closed): report it in `next-tickets`' summary.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
