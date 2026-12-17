---
id: "1490"
title: "work-ticket fits current models: the ticket's contract over its plan, rare procedures in reference files, stale facts fixed"
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["1485", "1489"]
nick_input: none
completed: 2026-12-13
---

# 1490 — work-ticket fits current models: the ticket's contract over its plan, rare procedures in reference files, stale facts fixed

## Context

`work-ticket` (394 lines) is read whole by every ticket session. The
harness audit of 2026-12-13 (Anthropic's prompt-audit playbook; findings
M12-M15, R3 and F4 of its merged report, L2 of its game-skills report,
and for the two sibling skills M14b, M10 and M11) found text written for
older models, procedures most sessions never use, and three stale facts:

- **M14, the plan binds.** `work-ticket:147-148`: "Follow the ticket's
  **Implementation steps** in order. If a step turns out to be wrong,
  deviate minimally"; `write-ticket:47-48` asks for steps "numbered,
  concrete, naming files, types and functions". A plan written weeks
  ahead then binds a session after the code has moved (work-ticket's own
  readiness check exists for this). Scope, Out and Acceptance criteria
  are the contract; the steps are a plan.
- **M15**, `work-ticket:172-174`: "do NOT do it", the only all-caps line,
  with no reason. The rule is right; its reason is AGENTS.md rules 1-2.
- **M12**, `work-ticket:16`: "1. Read `AGENTS.md`." It is already loaded
  (`CLAUDE.md` imports it; Codex reads it directly).
- **M13**, `work-ticket:205-207`: "and reread the Markdown you changed"
  after the build script, which is the real check.
- **L2**, rare procedures read every time: §4b *Settle a color or number
  live with Nick* (`work-ticket:256-301`, tuning tickets only) and the GDD
  procedure in §3 (`:196-212`, only when a ticket reshapes a system).
- **R3**, `work-ticket:330`: "the bots (`cargo xtask playtest`,
  `autobalance`)". There is no `autobalance` in `crates/xtask`; the
  command is `cargo shuyi autobalance`.
- **F4**, `work-ticket:231-241` lists the friction ratios without the
  refactor rule; `engine-friction` §2 (`:75-93`, ticket 1174) says a
  change whose `net` is zero or negative triggers nothing on the ratio,
  and the code agrees (`crates/xtask/src/friction_check.rs:277` counts a
  row only when net is above zero). With only `work-ticket` loaded, a
  refactor at 2.4× writes a log row and one at 3× runs the review.
- **M10, M11**, `engine-friction:68-70` ("If you changed the engine in
  the same PR (fix first, before 1131) …") and `:342` ("**fixed first**
  (in this PR, before 1131)"): the engine has been its own repository
  since 1131; a fix is an engine PR, then the pin move.

What stays, unchanged in meaning (Nick's rules and the gates): every
approval (Nick's OK before an engine step, Nick merges: 1485), every
gate, the estimate before code (AGENTS.md rule 9, ADR-0092), the PR
size estimate and the `PR size:` and `Engine friction:` PR-body lines
(rule 10, ADR-0101), no checks after merge on gameplay tickets (§5b),
the readiness checks of §1, and the design-unknowns step (§1b).

## Nick input

None (process; the rules he set stay).

## Scope

**In:**
- `work-ticket`:
  - M14a, proposed text: "The ticket's **Scope**, **Out** and
    **Acceptance criteria** are the contract. Its **Implementation
    steps** are the plan from when it was written: follow them where they
    still fit the code, and note each real deviation in the Completion
    notes."
  - M15, proposed text: "**Scope creep rule:** something else worth doing
    that you notice (a bug, a refactor, a missing feature) stays out of
    this PR, because every change has its own ticket and each PR is one
    ticket (AGENTS.md rules 1 and 2). Create a new ticket with the
    `write-ticket` skill and mention it in the PR description."
  - M12: §0 drops "Read `AGENTS.md`"; renumber, and fix any reference to
    §0's step numbers.
  - M13: drop "and reread the Markdown you changed".
  - L2: §4b moves to `.claude/skills/work-ticket/references/live-tuning.md`,
    and the GDD procedure (which parts, `build.py`, landing it) to
    `references/gdd.md`. `SKILL.md` keeps, for each, the trigger and the
    rule in a sentence or two and says to read the file when it applies
    ("A `tuning` ticket on a look or a number Nick judges by eye: offer
    him a live session first; read `references/live-tuning.md`"; "A
    ticket that adds, removes or reshapes a game system updates the GDD
    (AGENTS.md rule 11; the test: …); read `references/gdd.md`"). The
    "without access" line points at rule 12 (1489).
  - R3: "`cargo shuyi autobalance`".
  - F4, proposed text replacing the ratio list: "Ratio = measured ÷
    estimate; what each ratio asks, the refactor rule (net ≤ 0) included,
    is the table in `engine-friction` step 2." Keep the measure command
    and "A finding never blocks the ticket".
- `write-ticket`:
  - M14b, proposed text: "**Implementation steps:** the plan as you see
    it now: the files, types and functions the work likely touches,
    numbered where the order matters (a pin move first, a migration
    before its users). Assume the reader knows Rust but not this
    codebase." The expected-size sentences after it stay.
  - Its pointer to "`work-ticket` §4b" (`:137`) names the new file.
- `engine-friction`:
  - M10: delete the "If you changed the engine in the same PR (fix
    first, before 1131) …" sentence.
  - M11: "(in this PR, before 1131)" becomes "(an engine PR, then this
    PR moves the pin)".
- `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check` (the Codex
  loaders must reach the new reference files the same way they reach
  `story-writing/references/`).

**Out (do not do):**
- Any approval, gate, the estimate, the PR size lines or §5b: kept as
  they are (shortened wording is fine; meaning unchanged).
- `engine-friction`'s *Sweep* section: it stays where it is (the audit
  found nothing wrong with it).
- The question-count rule (`work-ticket:84`, "Ask them all at once"):
  ticket 0184 owns it.
- **Either order with 0189** (work-ticket to 150 lines, write-ticket's
  mechanic rule) **and 0181** (rewrites §1, §3 and §5): whichever lands
  second works on the other's text. This ticket's moves count toward
  0189's budget.
- `.claude/skills/shuyi-*`.

## Implementation steps

1. Read `work-ticket`, `write-ticket` and `engine-friction` at `main`
   (1485 and 1489 have changed them).
2. Make the moves first (§4b, the GDD procedure), then the edits.
3. `wc -l` the three skills before and after, in the Completion notes.
4. Run the sync script and `cargo xtask gates --fast`.

## Acceptance criteria

- [ ] `grep -n "do NOT\|Read \`AGENTS.md\`\|reread the Markdown\|before 1131"
      .claude/skills/work-ticket/SKILL.md .claude/skills/engine-friction/SKILL.md`
      finds nothing.
- [ ] `grep -n "autobalance" .claude/skills/work-ticket/SKILL.md` shows
      only `cargo shuyi autobalance`.
- [ ] `work-ticket` has no ratio list of its own; it points at
      `engine-friction` step 2.
- [ ] `references/live-tuning.md` and `references/gdd.md` exist under
      `.claude/skills/work-ticket/`, and `SKILL.md` names each with the
      case that loads it.
- [ ] The PR body lists every rule moved or reworded and where it is
      now; none of the kept items in *Context* is missing.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates (docs only).

## Completion notes

- `work-ticket`: §4b moved whole to `references/live-tuning.md`; the GDD
  procedure (which parts, `build.py`, landing it, the no-access case) to
  `references/gdd.md`. §3 keeps each trigger and rule in a sentence and
  names the file. M14a, M15, M12 (§0 is now two steps; nothing referred
  to its step numbers), M13 (dropped with the move), R3 and F4 as
  proposed. F4 keeps the signals in one sentence, pointing at
  `engine-friction` step 3, so a signal still runs the review with only
  `work-ticket` loaded.
- `write-ticket`: M14b as proposed; its live-session pointer names the
  new file.
- `engine-friction`: M10 deleted, M11 reworded (the worked example).
- Lines (`wc -l`), before → after: `work-ticket` 400 → 343 (+33
  `references/gdd.md`, +49 `references/live-tuning.md`), `write-ticket`
  141 → 144, `engine-friction` 360 → 358.
- The Codex loaders needed no change: they resolve supporting files from
  the source folder (`sync-agent-skills.ps1 -Check` passes).
- Deviation: none of the steps; no follow-up tickets.
- GDD: no system change.
