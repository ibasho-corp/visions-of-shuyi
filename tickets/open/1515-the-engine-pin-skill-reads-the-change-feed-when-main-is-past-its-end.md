---
id: "1515"
title: "The engine-pin skill reads the change feed when the engine's main is past its end (SH3022)"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1515 — The engine-pin skill reads the change feed when `main` is past its end

## Context

The `engine-pin` skill's step 2 runs `cargo shuyi changes --to <main's
full commit>` and keeps its answer beside the report. The change feed
(`https://shuyi.dev/changes/changes.json`) is published after the
engine's `main` moves, so it can end a few commits before the `main` the
report pins. The pin move of 2026-12-14 (issue #1030, `c9b95f1a →
5307ffc5`) met it: the feed ended at `72b39ce9`, `main` was `5307ffc5`
(two engine PRs later: #958, #965), and `changes --to` answered
`SH0001: --to …: no commit of the feed` with nothing else. The session
ran `changes` without `--to` and read the two PRs' bodies by hand.

The engine's #951 (engine ticket 3796, in the pin since that move) gives
that case its own answer: `changes --to <sha>` past the feed's end on
`main` answers `SH3022` (its limits name the feed's newest commit), off
`main` `SH0001`, and with no answer from GitHub `SH3023`; without `--to`
the answer's first limit is `the feed ends at <12 digits>, <day>`. The
skill doesn't say what to do with any of them.

## Nick input

None. A skill's text; nothing to judge by playing.

## Scope

**In:**
- `.claude/skills/engine-pin/SKILL.md` step 2: on `SH3022`, run
  `changes` again without `--to` (to the feed's end, which its first
  limit names) and keep that answer; the engine PRs between the feed's
  end and `main` are read from the report's rows and each PR's body
  (`gh pr view <n> --repo ibasho-corp/shuyi-engine`), and the PR body
  names the feed's end. `SH3023` (GitHub didn't answer) is a harness
  problem (AGENTS.md rule 12); `SH0001` means the commit isn't on the
  engine's `main`, which the skill already forbids pinning.
- `pwsh -File scripts/sync-agent-skills.ps1` after the edit.

**Out (do not do):**
- Waiting for the feed to catch up before pinning: the skill pins the
  engine's `main` as the report finds it.
- Pinning the feed's end instead of `main`.
- Changes to `crates/xtask`'s `engine-pin`: the report already lists
  every PR the move passes.

## Implementation steps

1. Read `cargo shuyi explain SH3022` and `SH3023` at the pin.
2. Edit step 2 of the skill as in *Scope*, in the skill's own voice.
3. Sync the loaders; run `cargo xtask gates`.

## Acceptance criteria

- [ ] The skill's step 2 names `SH3022` and `SH3023` and what to do on
      each.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none.
- Property: none.
- Snapshot / integration: none; the next pin move is the check.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
