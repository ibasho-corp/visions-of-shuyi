---
id: "1495"
title: "The game's tool program builds from the workspace's test build (shuyi.ron's `workspace`)"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1495 — The game's tool program builds from the workspace's test build (shuyi.ron's `workspace`)

## Context

Found by the engine pin move of 2026-12-13 (`670e4f93` → `c9b95f1a`, issue #1012), reading engine PR #888 (engine ticket 3932).

`shuyi.ron`'s `game` part gains `workspace`: with it, `shuyi` builds the
tool program from that workspace's `Cargo.toml` with no `-p`, so cargo
turns features on as `cargo test --workspace` does and the tools reuse
the test build (in the engine's examples, 0 units rebuilt instead of 60).
The engine uses it only when the program is named (`bin` or `example`),
the name is the only one of its kind in the workspace, the package is a
plain name and the workspace has no root package or `default-members`.
The game's `shuyi.ron` has `game: (package: "trpg-tools", args:
["shuyi"])` with no `bin`, so `workspace` alone would change nothing;
`trpg-tools` is unique among the workspace's binaries and the root
`Cargo.toml` has no root package. Engine follow-up 3943 is the
template's side of the same idea.

## Nick input

None.

## Scope

**In:**
- Set `bin: "trpg-tools"` and `workspace: "."` on `shuyi.ron`'s `game`,
  measured first, kept only if it helps.
- If kept: `docs/engine/README.md`'s note on the first `start`'s build
  time and the comment above `game:` in `shuyi.ron`.

**Out (do not do):**
- Changing the `cargo shuyi` alias (`.cargo/config.toml`).

## Implementation steps

1. In a worktree right after `cargo xtask gates`, count the units the
   MCP server's first `start` compiles, with and without the two fields.
2. Count the units an outer `cargo shuyi …` (the alias is `run -p
   trpg-tools`, whose features may differ) compiles after the inner
   build, with and without, so the two builds don't relink trpg-tools
   back and forth.
3. Keep the fields only if both numbers fall; put the numbers in the PR.

## Acceptance criteria

- [ ] The PR gives both counts with and without `workspace`.
- [ ] `shuyi.ron` has the fields only if both counts fell.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `cargo shuyi check` and the MCP `start` still work
  (`cargo shuyi mcp --ready`).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
