---
id: "1485"
title: Nick merges every PR, and an engine ticket or PR waits for his OK, in every skill
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1485 — Nick merges every PR, and an engine ticket or PR waits for his OK, in every skill

## Context

The harness audit of 2026-12-13 (Anthropic's prompt-audit and
harness-audit playbooks; findings F1 and F2 of its merged report) found
two approval rules that the skills state one way in one place and the
opposite way in another:

- **Who merges.** `work-ticket` §6 ends "merge, run the grep again, then
  merge the PR" (`.claude/skills/work-ticket/SKILL.md:382-383`), and
  `sonar-fix` says the triage run closes the issue "after your merge"
  (`.claude/skills/sonar-fix/SKILL.md:84`). But `content-change` step 5
  says "Nick merges the game's pull request" (`:115`) and `story-import`
  says Nick merges it, "don't merge it for him" (`:125-126`). Nick
  confirmed on 2026-12-13 that he merges every PR, always. No loaded
  text may tell an agent to merge.
- **Engine steps.** `engine-change` §2 says "**Do it now, in this
  session**" (`.claude/skills/engine-change/SKILL.md:60-62`) and §3 goes
  straight to `gh pr create --repo ibasho-corp/shuyi-engine` (its step
  5); `engine-friction` §6 says "Do it now, in this session"
  (`.claude/skills/engine-friction/SKILL.md:162-169`). Neither asks
  first, and `engine-change` names no OK from Nick at all. `work-ticket`
  already says "with Nick's OK (ask before an engine PR)" (`:68`,
  `:143-144`), which is Nick's standing rule: ask before an engine
  ticket or an engine PR.

`AGENTS.md`'s *Who decides what* states neither rule, so a session that
loads only one skill can miss both.

## Nick input

None. Both rules are his and already decided (merging: confirmed
2026-12-13; engine steps: his standing rule). This ticket only writes
them where they are missing.

## Scope

**In:**
- `AGENTS.md`, *Who decides what*: one bullet. Proposed text: "**Nick
  merges every pull request**, in this repository and the engine's. An
  agent opens the PR, gets its checks green and tells him it is ready;
  it never runs `gh pr merge` or turns on auto-merge. Every engine step
  (an engine ticket, an engine PR, a change to an open engine ticket)
  waits for his OK first."
- `work-ticket` §6 (`:377-386`): "merge, run the grep again, then merge
  the PR" becomes "merge `main`, run the grep again, then tell Nick the
  PR is ready (he merges it)". Fix any other sentence of §6 that has the
  agent merge a PR the same way.
- `sonar-fix` (`:84`): "after your merge" becomes "after the PR merges".
- `engine-change` §2, added before *Do it now* (proposed text, from the
  audit): "Every engine step (an engine ticket, an engine PR, a change
  to an open engine ticket) waits for Nick's OK: ask him with the
  one-sentence change from step 1. Until he answers, carry on with the
  marked workaround (*Ticket and follow-up*, step 2)." *Do it now* and
  *Ticket and follow-up* step 1 (the engine ticket's own PR) each start
  "With Nick's OK, …".
- `engine-friction` §6, *Fix first*: for an engine change, "Do it now,
  in this session" becomes "With Nick's OK (`engine-change` §2), do it
  now, in this session". A game-side structure (outcome 3) needs no OK.
- `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`.

**Out (do not do):**
- A permission rule in `.claude/settings.json` that denies `gh pr merge`
  (the audit mentions one; that settings change is Nick's to make).
- Nick's memory files (outside the repository).
- `story-import`'s "unless he said to": Nick's own exception, kept.
- `.claude/skills/shuyi-*` (the engine's pack, ADR-0097).
- Any other rewording of these skills: 1490 restructures `work-ticket`
  and trims `engine-friction` after this lands.

## Implementation steps

1. `grep -rn -i "merge" AGENTS.md .claude/skills --include=*.md`,
   skipping `shuyi-*`, and list each sentence where the agent is the one
   merging a PR. Merging `main` into a branch, the squash merge Nick
   does, and "after the merge" stay.
2. Make the edits in *Scope*.
3. Run the sync script and `cargo xtask gates --fast`.

## Acceptance criteria

- [ ] `grep -rn "then merge the PR\|after your merge" .claude/skills`
      finds nothing.
- [ ] `AGENTS.md` *Who decides what* says Nick merges every PR and that
      engine steps wait for his OK.
- [ ] `engine-change` §2 asks for Nick's OK before *Do it now* and
      before the engine ticket's PR in *Ticket and follow-up*;
      `engine-friction` §6 points at it.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates (docs only); the greps above are the check.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
