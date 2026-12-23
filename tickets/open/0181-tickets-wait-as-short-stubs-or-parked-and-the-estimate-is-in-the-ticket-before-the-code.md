---
id: "0181"
title: Tickets wait as short stubs or parked, and the estimate is in the ticket before the code
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0181 — Tickets wait as short stubs or parked, and the estimate is in the ticket before the code

## Context

Several retros found the tickets too heavy for what they carry
([#616–#735](../../docs/research/retro-2026-11-17-prs-616-735.md) T22,
[#736–#844](../../docs/research/retro-2026-11-28-prs-736-844.md),
[#846–#956](../../docs/research/retro-2026-12-04-prs-846-956.md),
[#958–#1026](../../docs/research/retro-2026-12-14-prs-958-1026.md)):

- 1.53 changed lines of tickets for each line of production Rust in one
  window, and more tickets filed than closed (about 104 to 84).
- Tickets written in full on a decision still open are written again when
  it is made. Of the build tickets filed on 0085–0088, only those behind
  **0086** still wait on an open decision: 1092, 1093, 1094 and what waits
  on them.
- Completion notes repeat the PR's text: about 31% of the lines of the
  tickets closed in the last window.
- The estimate ADR-0092 asks for is often written after the code. Rules
  features ran 1.4 to 1.9 times over theirs, mostly in tests.
- Tickets that can only start after the Act 1 playtest (1064) look like any
  other open ticket. On 2026-12-22, 18 named 1064 in `blocked_by` and about
  23 more waited behind those.

So: a ticket that waits on an open decision is a stub; one that waits on
the playtest is parked; the notes hold only what the PR's text doesn't; and
the estimate is in the ticket before the first line of code.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): cut to one PR. The
lint for parked tickets and sizes left it (1423), the checks of a PR's text
only warn and run in a workflow file of their own, and the decided tickets
are no longer counted as waiting.

## Nick input

None.

## Scope

**In:**
- **Stubs** (`write-ticket`). A ticket whose `blocked_by` chain reaches an
  open decision is a stub of about 15–40 lines: front matter, Context (what
  it builds, which decision shapes it), what no answer can change, and
  "Steps: written when 00xx is decided". So is a ticket filed by a batch PR
  (a retro, playtest notes, an audit) unless a session could start on it
  today. If Nick asks for full tickets, write them.
- **Parked** (`tickets/README.md`, `work-ticket` §1). A `Parked:` title
  prefix, `status: blocked`, and under the heading
  `> **Parked** (date): why, and who or what unparks it.` It keeps its
  `blocked_by`. This is the engine's form; the game's lint has no `parked`
  status. Parking takes a ticket out of the ready list, never out of the
  plan.
- **Lean notes** (`TEMPLATE.md`, `work-ticket` §5): deviations from the
  steps, follow-up ticket ids, the GDD line and the playtest heading. What
  was done is in the PR.
- **Estimate first** (`TEMPLATE.md`, `write-ticket`, `work-ticket` §3). A
  line `**Estimated size:** about N production lines and M of tests, judged
  by <comparable code>`, written in the branch's first commit. For a rules
  feature, tests are about as long as the code unless the ticket says why
  not.
- **Short form for docs tickets** (`write-ticket`): under about 100 changed
  lines, a docs-only ticket has front matter, Context, Scope **In** and
  acceptance criteria.
- **Tweaks and feedback** (`write-ticket`): a value-only change is 15–30
  lines, and several from one feedback round go in one PR. When Nick's
  feedback states the fix, the build PR carries its own new ticket, with no
  filing PR first.
- **Process tickets** (`write-ticket`): one names the lines or steps it
  removes, or says why none can go.
- **The retro's headline** (`retro`, *4. Report*): tickets filed against
  closed, changed ticket lines against production Rust, and the line count
  of `crates/xtask/src`.
- **Parking** the tickets behind 1064, and 0075 (step 2); 1092–1094 cut to
  stubs.
- **`cargo xtask check-pr`** and its workflow (steps 3 and 4).

**Out (do not do):**
- Any lint for `Parked:` or `**Estimated size:**`, `ticket-lint --base` and
  the pr-size hook's nudge. 1423 replaces the game's `tickets.rs`, and its
  follow-up `pr_size.rs`, with the engine's crate; it owns the port, which
  is made here in the game only if Nick says no to that crate.
- Checks that already gate: `friction-check` and `engine-pin --check` keep
  their steps in `ci.yml`'s `tickets` job.
- The PR template (0148, which 0151 closes into if Nick agrees), the stale friction markers (1239), stale
  `status: blocked` (0147), the ticket a PR is for (0143), ranking ready
  work (0182).
- Dropping or closing any ticket.

**Either order with 0189** (the line budget of `work-ticket`), though best
after it: whichever lands second stays within the budget.

## Implementation steps

1. Edit the skills, `TEMPLATE.md` and `tickets/README.md` (a *Parked
   tickets* section, and one clause in *Picking the next ticket*). Add an
   amendment line to ADR-0010's status list. Run
   `pwsh -File scripts/sync-agent-skills.ps1`.
2. **Park.** With a throwaway script, list again on the day every open
   ticket that waits on 1064 through `blocked_by`, or that another such
   ticket names in `blocks`. 1064 itself is not parked. Give each the
   form above; quote a title that has a colon.
   - If Nick has answered question 7 of 0184, leave the tickets he keeps
     ready unparked, and park 0086 if he said so.
   - **0075** is not behind 1064 but waits all the same: park it with
     "asked when Act 2's outline is being written". Its record path
     `docs/story/outline.md` becomes `assets-private/story/outline.md`,
     changed with the `content-change` skill.
   - Cut 1092–1094 to stubs. Keep Nick's words and whatever 0086's answer
     can't change.
3. **`crates/xtask/src/check_pr.rs`**, wired into `main.rs`. Pure functions
   over the PR's text (`$PR_BODY`), its title, the friction log, the diff's
   paths and the open tickets. Each finding is a `::warning::`, and the
   command still passes: process rules warn (Nick). On a PR titled
   `[NNNN] …` it warns when:
   - `PR size:` is missing, or its measured number is more than 10% off
     what `pr-size` counts;
   - `Nick input:` is missing;
   - `Engine friction:` has no `estimate N` though `code-lines` counts
     production Rust. The line may be left out when it counts none;
   - a row of `docs/engine/friction.md` has an empty estimate or measured
     number. `not estimated` and the `—` of a `(sweep)` or `(area review)`
     row pass;
   - the diff touches a file that an open ticket blocked by an `engine#`
     ticket names as code it replaces.
4. **`.github/workflows/pr-checks.yml`**, a file of its own: on
   `pull_request` types `opened, edited, synchronize, reopened,
   ready_for_review`, with `contents: read` and the title and text passed
   through `env:`. Never add `edited` to `ci.yml`: a run there cancels the
   one before it, so each edit of a PR's text would restart every job. Pin
   the actions by commit, as the other workflows do.
5. `work-ticket` §6: leave out `Engine friction:` when the PR changes no
   production Rust (drop "none: no code").
6. **1257:** if Nick has agreed to close it, do its two edits here too: the
   empty cells of the 0760 and 0510 rows, and the sentence in
   `docs/engine/boundary.md`'s header on when the map is refreshed. Then
   move it to `done/`. If he hasn't said, leave it.

**Estimated size:** about 150 production lines and 150 of tests, 120 lines
of docs and skills, and about four lines on each of some 40 parked tickets.
Under 800 in all.

## Acceptance criteria

- [ ] `TEMPLATE.md` has the estimate line, with tests, and the lean notes;
      `write-ticket` has the stub rule, the docs short form and the tweak
      rule; the `retro` skill names the three headline counts.
- [ ] Every open ticket whose chain reaches 1064, and 0075, is parked, or
      the notes say that Nick keeps it ready. The PR lists them.
- [ ] `cargo xtask check-pr` warns on a ticket PR's text without `PR size:`,
      on one 30% off `pr-size`'s count, and on a friction row with no
      measured number. It says nothing about a docs-only PR without
      `Engine friction:`. It exits 0 in each case.
- [ ] Editing a PR's text runs `pr-checks` and starts no `ci.yml` run.
- [ ] `friction-check` and `engine-pin --check` still run in `ci.yml`.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The ticket changes no game system (no GDD part to update).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each `check-pr` check, both ways, over fixture texts, friction
  tables and path lists.

## Completion notes

*(Filled in by the session that completes the ticket: deviations,
follow-up ticket ids, and the tickets it parked.)*
