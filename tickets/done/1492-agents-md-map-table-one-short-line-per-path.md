---
id: "1492"
title: "AGENTS.md's map table: one short line per path, with its history in the folders' READMEs"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 1492 — AGENTS.md's map table: one short line per path, with its history in the folders' READMEs

## Context

Every session in every harness reads `AGENTS.md` whole. Its *Map of the
repo* table (`AGENTS.md:135-156`) has grown rows of 250 to 870
characters: `crates/` (866), `assets-private/` (841), `.claude/skills/`
(575), `tools/story-mirror/` (542), `shuyi.ron` (497),
`shuyi-engine.rev` (419), `assets/` (379), `bench/` (369). They mix three
things: what the path is, the boundary a session must not cross, and how
it came to be (ticket numbers, which command moved where). The harness
audit of 2026-12-13 flagged the history in one row (finding M7 of its
merged report: "carved out of the game by tickets 1102–1118 and 1154 and
moved there by 1131" in the `shuyi-engine.rev` row; "history is not
needed to use the pin") and the pattern generally (prompt-audit Group 2,
*History narratives*).

A session needs, per path: what it is, its boundary words, and where to
read more. The rest belongs in the folder's own `README.md` or the ADR
the row already names.

## Nick input

None (layout of the agents' instructions; no rule changes).

## Scope

**In:**
- Each row of the table becomes one short line, about 200 characters at
  most: what the path is, its boundary words, a pointer (its
  `README.md`, an ADR or a skill).
- **Every boundary stays**, word for word where it is a rule:
  `shuyi-*` copied at the pin and never edited here (ADR-0097); the
  binary `visions-of-shuyi` is `app`'s only one; `bots` and
  `engine-watch` are dev tooling, never in the game; `xtask` builds
  without the game; `assets-test/` never in a build that ships
  (ADR-0057); never edit the mirror; **Git-ignored** on
  `assets-private/`, `shuyi-engine/` and `voice/`; `voice/` never
  embedded; `cargo xtask engine --off` before committing the game; change
  `content/`, `story/` and `gdd/` with `content-change`; `assets-private.rev`
  plus `assets-private.d/<branch>.rev` (ADR-0135); `assets-src/` not
  embedded.
- What leaves a row goes to the folder's `README.md` when one exists
  (`crates/playdate/`, `tools/story-mirror/`, `tools/sonar-triage/`,
  `assets-test/`, `assets-src/`, `docs/engine/`), or to a new short
  `crates/README.md` (the crates and their package names, which tool
  runs which command), or is dropped when the named ADR already says it.
  The `bench/` row points at `docs/targets.md`.
- `shuyi-engine.rev`, proposed text (audit hunk M7): "The commit of
  Shuyi Engine the game builds with
  ([`ibasho-corp/shuyi-engine`](https://github.com/ibasho-corp/shuyi-engine),
  public, MIT OR Apache-2.0: the engine's code with its ADRs, tickets
  and plans). The game's crates depend on it by git URL and this
  revision; `cargo xtask engine-pin` moves it (ADR-0063 §8)", shortened
  further if it fits the line.
- The `.claude/skills/` row names the skill folders without listing
  every skill (the harness lists them), and keeps the ADR-0097 boundary
  and which skills sit on top of which `shuyi-*` skill.

**Out (do not do):**
- Any other part of `AGENTS.md`: the hard rules (1485 edits *Who decides
  what*, 1486 rule 8, 1489 adds rule 12; either order, they don't touch
  the table), *Environment*, *Shared instructions and skills*.
- Changing a rule, a path or a boundary.
- `tickets/README.md` (1487).

## Implementation steps

1. List each row's boundary words before editing (in the PR body: row,
   boundary, where it is now).
2. Rewrite the rows; move what leaves them into the READMEs above.
3. Check every link and path in the new table resolves
   (`cargo xtask gates --fast`; the links check if the gates run one).

## Acceptance criteria

- [x] No row of the table is longer than about 200 characters
      (`awk -F'|' '/^\| `/{print length($0)}' AGENTS.md`, noted in the
      Completion notes).
- [x] The PR body lists every boundary of the old table and where it is
      in the new one; none is missing.
- [x] `grep -n "1102–1118\|carved out" AGENTS.md` finds nothing.
- [x] Every fact removed from a row is in a README, an ADR the row
      names, or listed in the PR body as dropped because the ADR says it.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates (docs only).

## Completion notes

Rewrote the twelve long rows of AGENTS.md's *Map of the repo*. Row
lengths now (`awk -F'|' '/^\| `/{print length($0)}' AGENTS.md`): 89 62
54 117 76 112 214 182 189 179 172 181 180 199 153 104 218 189 190 174
(were up to 866). The two rows a little over 200 (`.claude/skills/` at
214, `assets-private/` at 218) carry only boundary words and pointers.

- New `crates/README.md`: each crate and its package name, the boundary
  words of each, and which tool runs which command (`cargo xtask`,
  `cargo shuyi`, the old names forwarded to `trpg-tools`).
- Everything else that left a row was already in the folder's README,
  `docs/targets.md`, `docs/engine/README.md`, `docs/voice.md`,
  `tools/story-mirror/files.txt` or an ADR; the PR body lists each.
- Deviation: nothing moved into `tools/story-mirror/README.md`. It is the
  mirror's start page for the writer (`files.txt` copies it there), so
  the game-side facts stay in `files.txt`'s header and ADR-0122.
- No row keeps ticket numbers; `grep -n "1102–1118\|carved out" AGENTS.md`
  finds nothing.

GDD: no system change.
