---
id: "0189"
title: The rules a session must read fit a line budget, and a linted rule loses its prose
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["0148"]
nick_input: none
completed:
---

# 0189 — The rules a session must read fit a line budget, and a linted rule loses its prose

## Context

The [friction sweep of 2026-11-17](../../docs/research/friction-2026-11-17.md)
(*Processes that slow us down*, "Required rules text doubled in seven
weeks"; *Recommended order* item 5) counted the rules a ticket session
reads before code, 851 lines in all. Today (2026-12-22, `wc -lc`):

| File | Lines, 11-17 | Lines now | Bytes now |
| --- | --- | --- | --- |
| `AGENTS.md` | 173 | 231 | 15,979 |
| `tickets/README.md` | 152 | 176 | 9,367 |
| `work-ticket` | 267 | 365 | 20,898 |
| `run-gates` | 131 | 192 | 10,269 |
| `shuyi-gates` | 128 | 161 | 6,897 |
| Together | 851 | 1,125 | 63,410 |

That is about 16,000 tokens (bytes ÷ 4, not a tokenizer's count), carried
on every later turn of a session. 1429, 1490 and 1507 each promised no net
growth, and the files still grew by a third in five weeks. Several rules
patch one incident, and some are now enforced by a lint and still written
out in full (the bare-mention rule in `work-ticket` §6 and `write-ticket`
step 3, which `ticket-lint` and `check-mentions` check).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): unblocked,
today's counts, budgets in bytes too, reference files for both skills, the
warning built first and also shown by `cargo xtask gates --fast`, and the
finished siblings marked done.

The same sweep found chapter-battle PRs that also carried a new
mechanic (#554, #588), which makes a battle PR bigger and its test
harder to read (*Too many touchpoints*, the chapter-battle row). That
rule goes into `write-ticket`, and one rule comes out to make room.

**Budgets**, in lines and in bytes, since long lines hide growth:

| File | Lines | Bytes |
| --- | --- | --- |
| `work-ticket/SKILL.md` | 150 | 10,000 |
| `run-gates/SKILL.md` | 60 | 4,000 |
| `AGENTS.md` | – | 14,000 |

They count `SKILL.md` only, not its reference files. Passing one only warns.
`AGENTS.md` isn't trimmed here, so its warning
shows until a later retro trims it. The retro skill (0186) already says a
retro that adds a rule removes or shortens one, and that a rule which
becomes a lint loses its prose; this ticket does the first cleanup and
keeps the budget visible. `cargo xtask gates` (0145) already replaces the
hand-typed command list `run-gates` once needed.

**This goes before 0148**, which adds rules to `work-ticket` and
`write-ticket`: its new rules must land inside these budgets (hence the
`blocks` line above).

What makes `run-gates` long now is *Environment facts* and *Mutation
testing*, about 50 lines each. 1490 (done) showed the way: rarely needed
text goes in a file under `references/`, with one line saying when to read
it.

Either order, though best before 0181, whose new text must fit too:

- 0181 rewrites `work-ticket` §1, §3 and §5 (parked tickets, the
  estimate, lean notes). If it lands first, trim its text with the rest.
  If this lands first, 0181 keeps within the budget (0181 says so).
- 0151's closing-line check now folds into 0181, which may shorten §6.
- 1604 (gates reuse a pass) also edits `crates/xtask/src/gates.rs`. The
  size warning is worked out on every run, never reused from a pass.

The sweep's other process tickets: 0145, 0186, 0188, 0191 and 1174 are done;
0190 (retire the Sonar issue lane), 0147, 0181, 0151, 1257 and 1239 are open.

## Nick input

None. Process rules are technical, so the agent's (`AGENTS.md`, *Who
decides what*); a rule that came from Nick
(for example the estimate before code, ADR-0092, or no checks after merge
on gameplay tickets) stays, shortened if it can be, never removed.

## Scope

**In:**
- Trim `.claude/skills/work-ticket/SKILL.md` and
  `.claude/skills/run-gates/SKILL.md` to their budgets, with no rule lost
  that no tool enforces:
  - a rule a lint or hook checks (`ticket-lint`, `check-mentions`,
    `pr-size --hook`, `cargo xtask gates`) becomes a one-line pointer to
    that tool;
  - a rule another skill holds (`shuyi-gates`, `engine-change`,
    `content-change`) becomes a link;
  - incident histories (PR numbers, what happened) move to the ADR or
    ticket they came from, or go.
- Move the parts of `work-ticket` most tickets never use to files in
  `.claude/skills/work-ticket/references/` (beside `gdd.md` and
  `live-tuning.md`). Each leaves one line saying when to open it:
  - §1's engine-blocker checks (the two bash blocks and their text):
    `engine-blockers.md`, for a ticket with an `engine#NNNN` in
    `blocked_by`;
  - §1b (design unknowns first) and §5b (no checks after merge): each rule
    stays in two or three lines, the detail goes to `nick-and-playtests.md`,
    for a gameplay ticket;
  - the rare parts of §3 (`pr-size` naming a marker) and §6 (a merge of
    `main`, a renumbered id): `rare-cases.md`, when one comes up;
  - §4's MCP cold-build history: `mcp-session.md`, before a worktree's
    first `start`;
  - §3's license, credit and bought-art rules: `third-party-assets.md`,
    when adding a dependency or an asset.
- Move two sections of `run-gates` to `.claude/skills/run-gates/references/`,
  each leaving one line that says when to read it:
  - *Environment facts*: `environment.md`, on a new machine or worktree, or
    when a build fails outside the code. The facts every push needs stay
    (step 3);
  - *Mutation testing*: `mutants.md`, before the first push of a change to
    Rust code, and when `mutants (diff)` is red. The rule never to run it
    locally stays in `SKILL.md`.
- `write-ticket`: add "A chapter's new mechanic is its own ticket,
  before the chapter's battle ticket, which is `blocked_by` it." Remove
  one rule to make room: step 3's bare-mention sentences become a
  pointer to `ticket-lint` (which fails on one in an open ticket's
  title). `write-ticket` ends no longer than when the ticket started (156 lines and
  9,316 bytes on 2026-12-22).
- The retro skill (`.claude/skills/retro/SKILL.md`, *A rule out for each
  rule in*): name the budgets and the file that holds them.
- A warning, never a failure, when a budgeted file passes its budget,
  from one table, `scripts/rules-budget.txt` (path, lines or `-`, bytes),
  read by both:
  - `scripts/sync-agent-skills.ps1 -Check`;
  - the summary `cargo xtask gates` prints, with `--fast` (so the
    pre-push hook shows it) and without.

**Out (do not do):**
- Changing what any rule requires. This is a rewrite for length.
- Trimming `AGENTS.md` (it gets the warning only) and
  `tickets/README.md` (no budget yet; a later retro may set one).
- The engine's skill pack (`shuyi-*`), copied at the pin and never
  edited here (ADR-0097).
- What the gates check, or any gate's result: the warning never changes
  the exit code.
- 0148's new rules.

## Implementation steps

1. **The warning first**, so that growth shows while the trim is under way.
   Add `scripts/rules-budget.txt` and have `sync-agent-skills.ps1 -Check`
   warn from it. In `crates/xtask/src/gates.rs`, a pure function from the
   table's text and each file's text to warning lines
   (`work-ticket/SKILL.md: 372 lines of 150, 21,300 bytes of 10,000`), which
   `summary` prints after its table (`run` reads the files and hands
   `summary` the lines, so both functions stay pure). Count bytes with `\r\n` read as `\n`,
   in both programs, so a Windows checkout and CI agree. A missing table or
   file is a warning line too.
2. List every rule in `work-ticket` and `run-gates` (one line each) in
   the PR body, marked *kept*, *pointer* (with the tool) or *moved*
   (with where, a reference file included). This is the review: a rule
   marked *pointer* names the check that enforces it.
3. Rewrite the two skills and write their reference files from that
   list. `run-gates` keeps the facts every push on this machine needs
   (MSYS2 on `PATH`, one cargo at a time, no local mutants, no local
   release web export) and names `cargo xtask gates --fast` before a push
   and `--full` to reproduce CI.
4. Edit `write-ticket` and the retro skill as in *Scope*.
5. Run `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`.
6. `wc -lc` the five files in the Completion notes, before and after.

Expected size: about 600 changed lines of skills (mostly deletions and
moves), 25 of PowerShell, 60 of Rust and 50 of its tests.

## Acceptance criteria

- [ ] `wc -lc` gives `work-ticket/SKILL.md` at most 150 lines and 10,000
      bytes, and `run-gates/SKILL.md` at most 60 and 4,000.
- [ ] `work-ticket` and `run-gates` have one line for each of their new
      reference files, saying when to open it.
- [ ] `write-ticket` has the mechanic-before-battle rule and is no
      longer than when the ticket started (156 lines and 9,316 bytes on
      2026-12-22).
- [ ] Every rule removed from the two skills is listed in the PR body
      with the tool or file that now holds it.
- [ ] `sync-agent-skills.ps1 -Check` and `cargo xtask gates --fast` both
      warn on a skill made one line over its budget (tried by hand,
      noted) and still exit 0; as committed, only `AGENTS.md` warns.
- [ ] The GDD needs no change: the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/xtask/src/gates/tests.rs`): over in lines, over in bytes
  only, exactly at the budget (no warning), a `-` line limit, `\r\n` text
  counted as `\n`, and the real `scripts/rules-budget.txt` parses and
  names files that exist.
- Manual: the budget warning, by adding a line to `run-gates` locally
  and running `-Check`, recorded in the notes.
- The existing `-Check` (loaders current) still passes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
