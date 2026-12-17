---
id: "1514"
title: "The game's own skills lead their descriptions with when to use them, in 350 characters or fewer"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 1514 — The game's own skills lead their descriptions with when to use them

## Context

The engine's #950 (engine ticket 3791, in the pin since the move of
2026-12-14, `docs/engine/pins.md`) rewrote every skill of its pack so
that its `description:` opens with `Use when …` and keeps to 350
characters, and taught `cargo shuyi check-skills` to warn on a
description that doesn't (it never fails). The game gates
`.claude/skills` with `check-skills` (`crates/xtask/src/gates.rs`,
`.github/workflows/ci.yml`, ticket 1194), so the pack's skills pass it
quietly and the game's own 17 print a warning each.

The reason is the agents', not the check's: a harness lists every
skill's description to pick one, and shortens the list when it is long
(Claude Code's listing cut a description off with `…` in the session
that moved this pin). A description that leads with its task's name
("Author visual content…", "This game's rules on top of…") hides the
trigger the agent matches on; one of 1,024 characters
(`content-change`) is cut long before its *Use when* part. Measured at
the pin: `content-change` 1,024, `run-gates` 660, `engine-friction` 645,
`retro` 614, `engine-change` 569, `keyboard-input` 523, `story-import`
519, `ascii-art` 444, `engine-pin` 435, `write-ticket` 359,
`work-ticket` 354, `story-writing` 347, `ask-nick` 318, `sonar-fix` 260,
`write-adr` 251, `sonar-triage` 222; none opens with `Use when`.

## Nick input

None. Verified by `check-skills` printing no warning; nothing to judge
by playing.

## Scope

**In:**
- Every skill of the game's own in `.claude/skills/` (not `shuyi-*`,
  which are the pack's, ADR-0097): its `description:` opens with `Use
  when`, keeps its *Not for …* pointer to the neighboring skill, and is
  350 characters or fewer. What the description drops moves into the
  skill's body if it isn't there already.
- `pwsh -File scripts/sync-agent-skills.ps1` after the edits, so the
  `.agents/skills/` loaders carry the new descriptions.

**Out (do not do):**
- Editing a `shuyi-*` skill (the pack's; `cargo xtask skill-pack` copies
  it at the pin).
- Changing a skill's steps or rules: the body changes only to keep what a
  description drops.
- Making `check-skills`' warning fail the gate (engine 3791 keeps it a
  warning, as the game's `pr-size` is, ADR-0101).

## Implementation steps

1. `cargo shuyi check-skills .claude/skills` lists the 17 warnings.
2. Rewrite each description, the engine's pack as the model (its
   `shuyi-gates`: "Use when committing or pushing a game's change, when
   its CI fails, … Covers …. Not for …"). Keep the words agents already
   match on (`sonar`, `engine-pin`, `ticket`, `.dlg`, `Nick`).
3. Run the loader sync and `cargo xtask gates`.

## Acceptance criteria

- [x] `cargo shuyi check-skills .claude/skills` prints no warning.
- [x] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [x] No `shuyi-*` file changes.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none.
- Property: none.
- Snapshot / integration: the `check-skills` gate.

## Completion notes

Rewrote the `description:` of the game's own 16 skills (the Context's
count of 17 was one high: its list names 16, and `check-skills` warned on
16) to open with `Use when …`, then one *Covers …* clause, then the *Not
for …* pointer to the neighboring skill, each 350 characters or fewer
(the longest, `engine-friction`, is 350). The words agents match on stay
(`sonar`, `engine-pin`, `ticket`, `.dlg`, `Nick`, `engine#NNNN`, `00xx`,
`07xx`). Every detail a description dropped (content-change's
`check-leaks`, `patch` then `check` and the dialogue pause; run-gates'
WASM, Playdate, no-std, pin and skill-pack gates; engine-friction's
sweep triggers; story-import's writing pause) was already in its skill's
body, so no body changed. `scripts/sync-agent-skills.ps1` carried the
new descriptions into `.agents/skills/`. No `shuyi-*` file changed.

No follow-up tickets.

GDD: no system change.

