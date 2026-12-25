---
id: "1255"
title: One PR moves the pin at a time, and a pin PR pushes once
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1255 — One PR moves the pin at a time, and a pin PR pushes once

## Context

The retro of 2026-11-08 found four things in the game's pin moves:

- **Every pin PR pushes twice.** All 8 of the last 8 (#513, #524, #529,
  #537, #547, #557, #572, #574) pushed a second commit only to write
  their own PR number into the `docs/engine/pins.md` heading. Each
  second push cancels a full CI run (24–140 minutes) and causes the
  false `codeql-result` reds. #547 guessed #541 and had to correct it.
  It still happens: #1043, #1061 and #1071 each have a commit only for it.
- **Two PRs moved the pin at once.** Ticket 1240's PR #574 moved it in
  its first commit (8af6ff08), 11 minutes after engine-pin PR #572
  opened. It redid all 17 engine PRs: the same bots fold, the same break
  fixes and a ledger of its own. A 99-file merge threw that away. The
  two also wrote the same new ticket as 1252 and 1251.
- **"Unblocks NNNN" without the status change.** #547 wrote "unblocks
  1170" in the ledger and left `status: blocked`. #557 struck 1228's pin
  step and left it blocked. A `blocked` ticket is never picked as
  ready, and the skill's step 5 doesn't ask for the change.
- **A failure that happens at either pin was hidden in a pin PR.** #557's
  commit b8e413d0 narrowed the proptest generator with `prop_filter` to
  get past a flaky print/parse failure "at either pin". Open ticket
  0759's Out forbids exactly that, and 0759 wasn't named.

The retro of PRs #616–#735 (2026-11-17,
`docs/research/retro-2026-11-17-prs-616-735.md`, T6) found the second push
still there (#624, #638, #641, #700, #706, #732: 6 of 10 pin PRs in 7
days) and one more cost:

- **Pins move about once a day.** `engine-watch.yml` runs hourly (`cron:
  "17 * * * *"`) and on every engine `main` push, and files an issue as
  soon as any PR changes the public API. 10 pin PRs in 7 days, each a
  full CI and Playtest run; issue #733 opened 4 minutes after #732
  merged.

Amended 2026-12-22 (full audit): `--check` already accepts a heading with no
PR number, so only the texts that ask for one change; the ledger's
compaction leaves this ticket (see *Out*); the playtest measurement is
dropped, because 1621 gives a battle a key that a pin move changes only when
the engine's `crates/core` changed
([report](../../docs/research/2026-12-22-full-audit.md)).

**Amended by the [feedback-latency retro](../../docs/research/feedback-latency-2026-11-24.md) (2026-11-24).** When a feedback item's
engine PR merges, the game PR of that item moves the pin to that merge
commit at once, ahead of the next batched pin PR: about 30–40 h over
five items in two weeks went to waiting for the batch (0254 about 14 h,
0908 about 12 h, 1314 about 7 h, 1343 about 5 h). Reconcile this with
"one PR moves the pin at a time": the item's own PR is that one.

**Amended 2026-12-25 (1766, ADR-0148).** The pin is a release from crates.io
or, between two, a commit in `shuyi-engine.rev`. A public API change alone
and the 48-hour wait no longer make a move due: a release, a break or an
unblocked ticket does. So the two-PRs check compares what the root
`Cargo.toml` builds on (`trpg_engine_watch::pin::of_manifest`), not only
`shuyi-engine.rev`; the once-a-day batch is about breaks alone, and may not
be worth its code any more: count the issues filed since 1766 first; and the
ADR to amend is 0148 §6.

## Nick input

None.

## Scope

**In:**
- **No PR number in the ledger's heading**, so the first push is the only
  one. The check needs no change: `heading()` in
  `crates/engine-watch/src/ledger.rs` reads only the day and the two
  commits. The `engine-pin` skill's step 6 and the header of
  `docs/engine/pins.md` stop asking for the number (the squash commit's
  title has it), and a unit test keeps such a heading parsing.
- A CI check that fails a PR changing `shuyi-engine.rev` while another
  open PR also changes it, unless it is based on that PR's branch.
  `work-ticket` and `engine-change` §7 say to stack on an open pin PR,
  never pin again, and the `engine-pin` skill's *Two pin moves open at
  once* says the same.
- **A feedback item's PR goes first** (the 2026-11-24 amendment): when the
  engine PR of a feedback item merges, that item's game PR moves the pin to
  its merge commit at once. It is then the one PR that pins, and an open
  batched pin PR stacks on it. The check's message names the PR that pins
  and says which one stacks on which. `engine-change` §7 and the
  `engine-pin` skill say how a PR shows it is a feedback item's (a line in
  its body, which the check reads).
- `engine-pin --check` fails a ledger "unblocks NNNN" whose ticket is
  still `status: blocked` with no other open blocker, and the skill's step
  5 asks for `status: todo`.
- The `engine-pin` skill: a failure that also happens at the old pin is
  not a break. Name its ticket and leave it; never narrow a generator or
  a test in the pin PR. A diff adding `prop_filter` or `prop_assume`
  names a ticket in its commit (a check in the tickets job).
- The watcher batches pins: it files (or reopens) at most one
  `engine-pin` issue a day, sooner only when an engine PR unblocks a
  game ticket. A public API change alone waits for the day's batch. The
  rule goes in `classify` (`crates/engine-watch/src/lib.rs`) beside the
  48-hour wait, whichever trigger ran; the hourly cron stays a backstop.
  ADR-0096 §2 amended (`write-adr`).

**Out (do not do):**
- The watcher's report (1254): its sections and wording. Only the rule
  for when an issue is filed changes here.
- Undoing #557's `prop_filter` (0759 does it; engine#2256, the parser's
  fix, is done at the pin).
- **A compact ledger.** `docs/engine/pins.md` is 200 KB (877 lines), and 175
  of the 199 rows in its last 9 sections are over 200 characters. 1287
  changes the forms a row may take, so shortening it is filed as its own
  ticket once 1287 is done. A likely way: move the older sections to an
  archive file instead of rewriting them, after checking that the report of
  adoption ages, which reads old sections, still finds them.

## Implementation steps

1. Take the PR number out of the skill's step 6 (its example and its last
   sentence) and out of the form in `pins.md`'s header, and add the unit
   test to `ledger.rs`. Old headings keep theirs.
2. Add the two-PRs-move-the-pin check to the tickets job (`gh pr list
   --state open --json number,files,baseRefName,headRefName,body`), with the
   feedback item's rule. Its judgment is a pure function over that JSON.
3. Add the "unblocks" check over `pins.md`'s newest section, and the status
   change to the skill's step 5.
4. Add the `prop_filter`/`prop_assume` check.
5. Update `engine-pin`, `work-ticket` and `engine-change`, then run
   `pwsh -File scripts/sync-agent-skills.ps1`.
6. Add the once-a-day batch to `classify` (an unblock still files at
   once), with unit tests in `crates/engine-watch/src/tests.rs`, and
   amend ADR-0096 §2.

## Acceptance criteria

- [ ] A pin PR's ledger section without its number passes `--check` on
      the first push.
- [ ] A second open PR moving the pin, to a release or a commit, not
      stacked, fails.
- [ ] "Unblocks 1228" with 1228 still `blocked` fails `--check`.
- [ ] A second public API change within a day of the last `engine-pin`
      issue files nothing; an engine PR that unblocks a game ticket
      files at once (unit tests).
- [ ] With a feedback item's PR and a batched pin PR both open, the check
      names the feedback item's PR as the one that pins, and passes the
      batched one once it is based on that PR's branch (unit test).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each check over fixtures.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
