---
id: "0183"
title: The Act 1 playtest's starting rules are sorted by area and by whether play shows them
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1256"]
blocks: ["1064"]
nick_input: none
completed:
---

# 0183 — The Act 1 playtest's starting rules are sorted by area and by whether play shows them

## Context

From the retro of PRs #616–#735
([T23](../../docs/research/retro-2026-11-17-prs-616-735.md#t23-a-starting-rules-ledger-triaged-before-the-act-1-playtest)).
Gameplay tickets have no check after merge. Each leaves its *agent's
starting rules* for the Act 1 playtest (1064), which builds Nick's
checklist from them. They are recorded; the problem is how many there are.
On 2026-12-22, 329 done tickets had such a section, with 668 items over
about 3,000 lines. Many can't be noticed in play: a log line, a file's name,
a key shared by two screens that never meet. A checklist of hundreds of
items, many of them invisible, won't get real answers.

1256 (done) put every ticket's notes under one heading, `### For the Act 1
playtest (1064)`, and added `cargo xtask playtest-notes`
(`crates/xtask/src/playtest_notes.rs`: `section`, `collect`, `render`),
which prints them all in ticket order and takes no arguments. This ticket
lets the command sort them.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): one label instead
of two, and the pass over the done tickets is a ticket of its own, worked as
late as possible.

## Nick input

None. He still sees every rule on 1064's page; this only orders them.

## Scope

**In:**
- **One label**, `Not seen in play:`, on a line of its own inside the
  playtest section, last. What stands under it, to the section's end, can't
  be noticed by playing. Everything else is seen in play, with no label.
- An optional `Area: docs/design/<doc>.md` line in the section. Without it,
  the area is the first `docs/design/*.md` the ticket names, else `other`.
- `cargo xtask playtest-notes --by-area`: a table of counts for each area
  (seen, not seen), then each area's items with their ticket id, the unseen
  ones last.
- `work-ticket` §5 and `write-ticket` name the label.
- A new ticket for the labeling pass (step 5).

**Out (do not do):**
- Labeling the done tickets (the new ticket).
- A `ticket-lint` warning: with one label there is no unlabeled state.
- A generated list checked into the repository: every gameplay PR would
  edit it, and parallel PRs would conflict on it.
- A "settled" mark: 1064 records Nick's answers in the design doc that holds
  the rule.
- Changing or deciding any rule, or running the playtest (1064, whose text
  already names this command and label).
- Lean completion notes (0181). Either order: the label goes inside the
  playtest heading, and whichever lands second keeps the other's lines.

## Implementation steps

1. In `playtest_notes.rs`, split a section into its seen and unseen text at
   the label's line, and read its area: the `Area:` line, else the first
   match of `docs/design/[a-z0-9-]+\.md` in the whole ticket, else `other`.
   Group by the file's stem (`options`, `controls`). `Area:` lines are not
   items.
2. An item is a top-level list entry with everything indented under it. A
   section with no list is one item.
3. `playtest_notes::command` takes `--by-area`; without it the output stays
   as it is. Add it to `USAGE` in `crates/xtask/src/main.rs`.
4. Update `.claude/skills/work-ticket/SKILL.md` (§5, where it asks for the
   starting rules) and `.claude/skills/write-ticket/SKILL.md`: put what play
   can't show under the label; when unsure, leave it unlabeled. Run
   `pwsh -File scripts/sync-agent-skills.ps1`.
5. **File the labeling pass** (`write-ticket`): one pass over the sections of
   `tickets/done/` that moves what a player can't see, hear or feel under
   the label, and adds `Area:` where the guessed one is wrong.
   `blocked_by` this ticket, `blocks: ["1064"]`, `nick_input: none`. It is
   worked as late as possible before the playtest, so that sections added
   meanwhile are read once. Judge its size by a sample of 30 sections, and
   split it by ticket block if it would pass 2,000 changed lines. Give it
   two criteria: the PR shows the table, and 0498's rule on which weapon
   name the Playdate cuts stays seen in play.

**Estimated size:** about 350 changed lines: 120 production, 120 of tests,
the skills and the new ticket.

## Acceptance criteria

- [ ] `cargo xtask playtest-notes --by-area` prints counts of seen and
      unseen items for each area, then the items; without the flag the
      output is unchanged.
- [ ] A section with no label counts as seen in play.
- [ ] The labeling ticket is in `tickets/open/` with `blocks: ["1064"]`.
- [ ] `work-ticket` and `write-ticket` name the label, and
      `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The ticket changes no game system (no GDD part to update).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the area (an `Area:` line, a named design doc, neither); a section
  with the label, without it, and with only unseen items; an item with
  nested bullets counted once.
- Integration: `--by-area` over a fixture folder of three done tickets
  prints the expected table.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
