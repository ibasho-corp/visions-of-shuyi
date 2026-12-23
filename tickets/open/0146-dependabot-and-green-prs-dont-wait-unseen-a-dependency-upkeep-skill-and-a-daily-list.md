---
id: "0146"
title: "Dependabot and green PRs don't wait unseen: a dependency-upkeep skill and a daily list"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0146 — Dependabot and green PRs don't wait unseen: a dependency-upkeep skill and a daily list

## Context

Pull requests wait with nobody looking:

- **Dependabot's.** #984 (the actions group) was closed as superseded
  after 7 days, #1001 took 5 days, and #1079 (serde) and #1080 (actions)
  have been open since 2026-12-18. The game has no `dependency-upkeep`
  skill, and its `AGENTS.md` has no exception for Dependabot PRs. The
  engine has both (engine ADR-0037).
- **Green ticket PRs** were once skipped in a merge batch with nothing to
  say why (#569, #570).

The engine's twin, engine 2057, is done at the pin. Its
`.github/workflows/dependabot-waiting.yml` already keeps one daily issue:
the 24-hour cutoff, the failing jobs of each PR, and closing the issue
when the list is empty. Start from it.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): copy
the engine's workflow, and current examples.

**Amended by the [feedback-latency retro](../../docs/research/feedback-latency-2026-11-24.md) (2026-11-24).** The retro measured
about 10 h between a PR going green and Nick merging it when it lands
before his quiet stretch. **That wait is on purpose** (Nick,
2026-11-24: "I want to ensure I am actioning on followups"): he merges
when he can act on what a PR leaves. This ticket doesn't try to shorten
it. A PR left red is still a cost; the desktop app's Auto-fix, on by default when a session opens a PR, has the session fix it.

## Nick input

None. Whether green PRs merge themselves is engine#2060's question for
Nick, asked for both repositories.

## Scope

**In:**
- A `dependency-upkeep` skill for the game, from the engine's
  (`github.com/ibasho-corp/shuyi-engine/blob/main/.claude/skills/dependency-upkeep/SKILL.md`),
  with the game's gates. It re-runs a job once when the failure is in a
  step the bump doesn't touch. `AGENTS.md` gets the exception in hard
  rule 1.
- A scheduled workflow (daily) keeping one issue labelled `pr-waiting`,
  with two lists; it closes the issue when both are empty:
  - Dependabot PRs open more than 24 hours, with their failing jobs;
  - **for information only**, ticket PRs green for more than 12 hours that
    aren't drafts and have no `held:` comment, with their merge state. The
    issue says the wait is fine and never asks Nick to merge.
- A PR whose ticket waits on Nick is a draft (as #696 is) or has a
  `held: <why>` comment, so it isn't listed every day.
- `work-ticket`'s "choose the ticket" step reads that issue first.

**Out (do not do):**
- Auto-merge (engine#2060).
- The ARM install fix (0150).

## Implementation steps

1. Copy and adapt the engine's skill into `.claude/skills/dependency-upkeep/`,
   then run `pwsh -File scripts/sync-agent-skills.ps1`.
2. Copy the engine's `dependabot-waiting.yml` at the pin to
   `.github/workflows/pr-waiting.yml`. Rename the workflow, its label and
   its concurrency group to `pr-waiting`; the `gh label create --force`
   step creates the label. Add the second list. Titles stay in backticks,
   so a scoped package's name mentions nobody. Keep the least permissions
   and zizmor clean.
3. Update `AGENTS.md` (rule 1's exceptions) and `work-ticket` (one line,
   0189's budget).

## Acceptance criteria

- [ ] `.claude/skills/dependency-upkeep/SKILL.md` exists, and its loader
      passes `-Check`.
- [ ] A dispatch run writes the issue listing the waiting PRs (link in
      the notes), and the label `pr-waiting` exists.
- [ ] A draft and a PR with a `held:` comment aren't listed (#696 today),
      and the issue's text asks nobody to merge a ticket PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Workflow: one dispatch run. The lists' `jq` filters over a saved
  `gh pr list` answer with a draft, a held, a red and a green PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
