---
id: "1495"
title: "The game's tool program builds from the workspace's test build (shuyi.ron's `workspace`)"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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

- [x] The PR gives both counts with and without `workspace`.
- [x] `shuyi.ron` has the fields only if both counts fell.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `cargo shuyi check` and the MCP `start` still work
  (`cargo shuyi mcp --ready`).

## Completion notes

Measured and dropped: `shuyi.ron` is unchanged. The inner build's count
fell but the outer one rose, so the ticket's rule (keep the fields only if
both fall) leaves them out.

Each way had a clean target folder of its own given the test gate's
build first (`PROPTEST_RNG_SEED=150 cargo test --workspace --locked
--no-run`), then the MCP `start`'s build (`cargo build` with `-p
trpg-tools`, or `--manifest-path ./Cargo.toml --bin trpg-tools` as the
engine makes it with `bin` and `workspace: "."`), then the outer `cargo
shuyi`'s (`-p trpg-tools`, the alias). Units are cargo's
`compiler-artifact`s with `fresh: false`:

| | Inner (`start`) | Outer (`cargo shuyi`) | Inner again |
| --- | --- | --- | --- |
| Without `workspace` | 16 of 161 (147 s) | 0 of 161 (2 s) | 0 |
| With `workspace` | 3 of 150 (28 s) | 13 of 160 (122 s) | 1 (`skrifa`) |

With the fields the work moves from the first `start` to the first `cargo
shuyi` after it, and the two builds then trade `skrifa` back and forth.
The test build already holds almost all of the workspace build (3 units
left), so the saving would come from the alias building from the
workspace too, which this ticket leaves out (`.cargo/config.toml`). A
worktree also runs `cargo shuyi private-assets` before its first build
(`work-ticket` §2), so in practice the outer build comes first and the
`start` after the gates compiles nothing without the fields.

Deviation: a first measurement in the worktree's own `target/` was thrown
away, since cargo reported another build holding the folder's lock while
the test build ran.

`docs/engine/README.md` and the comment above `game:` are unchanged (the
ticket changes them only if the fields are kept).

GDD: no system change.

Nothing for the playtest: tooling only.
