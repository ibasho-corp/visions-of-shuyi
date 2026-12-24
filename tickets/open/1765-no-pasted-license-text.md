---
id: "1765"
title: A check fails license text pasted outside a notice file
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1765 — A check fails license text pasted outside a notice file

## Context

Found by the engine pin move `702605f1` → `d71b3ed3` (issue #1087), reading
engine PR #1112 (engine ticket 2847, engine ADR-0250).

Coding agents write this repository, and an agent can repeat code it
remembers, sometimes with that code's license notice. The game is
proprietary and will be sold
([ADR-0013](../../docs/adr/0013-licensing-and-third-party-policy.md)), so a pasted
GPL file is worse here than in the engine. Nothing looks for one:

- `cargo deny` reads the licenses of crates, not of our own files.
- `THIRD_PARTY_ASSETS.md` and its tests cover the works somebody listed.
- `cargo xtask check-leaks` (`crates/xtask/src/leaks.rs`) looks for the
  game's own lines, maps and pictures.

The engine's `cargo xtask check-license-text` fails a line that holds license
text outside a notice file. Its xtask isn't published, so the game writes its
own, smaller one. The engine reads only the lines a branch adds. The game can
read every tracked file, which needs no diff: a search on 2026-12-24 for the
engine's phrases found them only in `LICENSE`, the `*-LICENSE.txt` files,
`docs/` and `tickets/`, and a copyright line elsewhere only in
`assets/fonts/README.md` and `crates/playdate/setup.c-LICENSE.md`.

What it can't see: a snippet whose notice was removed, or one repeated from
memory without it. ADR-0013 has to say so, so nobody reads a pass as proof.

## Nick input

None. It enforces ADR-0013 and changes neither `LICENSE` nor the list of
allowed licenses.

## Scope

**In:**
- `cargo xtask check-license-text` in a new
  `crates/xtask/src/license_text.rs`.
- Its step in CI's `tickets` job and in the local "tickets' checks" gate.
- ADR-0013 §3 and the licensing bullet of the `work-ticket` skill.

**Out (do not do):**
- A policy on who the author of agent-written code is. The engine has one for
  the people who adopt it; the game's `LICENSE` is Nick's (AGENTS.md rule 6).
- Comparing our code with a database of open-source code.
- A license header in our own files.
- The files of `assets-private/`: they aren't tracked here.
- The text of `THIRD_PARTY_ASSETS.md` and `assets/NOTICES-game.txt`, which
  0187 rewrites (either order: both are exempt here by their path).
- `leaks.rs`, which 1400 replaces with the engine's check. The new check is a
  file of its own, so either order works.

## Implementation steps

Expected size (ADR-0092): about **90 production lines** and 80 lines of
tests. The model is the engine's `crates/xtask/src/license_text.rs` at the
pin (`cargo xtask engine`), without its allow file and its diff reading.

1. `license_text.rs`: a pure `found(path, text) -> Vec<(usize, &str)>` that
   gives the line numbers and the phrase of each hit, and `command(root)`,
   which reads the files `git ls-files` names (`leaks.rs`'s `tracked` does
   this: make it `pub(crate)`, or move it if 1400 is done), skips one that
   isn't UTF-8, prints `path:line: phrase` for each hit and exits 1 on any.
2. The phrases, in any case: `GNU General Public License`, `GNU Lesser
   General Public`, `GNU Affero`, `Mozilla Public License`, `LGPL-`, `AGPL-`,
   `GPL-2.0`, `GPL-3.0`, `MPL-2.0`, `SPDX-License-Identifier`, `Permission is
   hereby granted`, `Licensed under the Apache License`, `All rights
   reserved`. Also a line that, after its comment marks, starts with
   `Copyright` followed by `(c)`, `©` or a year; prose about copyright
   passes.
3. The exempt paths, a `const` list with a reason beside each: `LICENSE`, any
   file with `LICENSE` or `NOTICES` in its name, `assets/audio/licenses/`,
   `THIRD_PARTY_ASSETS.md`, `assets/fonts/README.md` (it quotes a font's
   notice), `docs/`, `tickets/` and `license_text.rs` itself.
4. Wire it in `main.rs` (`dispatch`, `USAGE`, and the list in
   `the_forwarded_commands_are_not_xtask_s_own`), as a step of the "tickets'
   checks" gate in `gates.rs`, and as a step of `ci.yml`'s `tickets` job
   beside `check-leaks`. That job runs on every pull request, docs-only ones
   too.
5. ADR-0013 §3 gets a bullet: the check, its limit (*Context*), and that code
   copied from a project under a license §2 doesn't allow is refused whether
   or not a notice came with it. The `work-ticket` skill's bullet *Adding a
   dependency or third-party asset* names the command. `run-gates`' list of
   the tickets' checks names it too.

## Acceptance criteria

- [ ] `cargo xtask check-license-text` exits 0 on the repository.
- [ ] It exits 1 and prints the path, the line and the phrase for a GPL line
      and for an SPDX header in a tracked file under `crates/`.
- [ ] The same line in a `foo-LICENSE.txt`, in `docs/` or in `tickets/`
      passes.
- [ ] A comment line `// Copyright (c) 2020 Someone` fails, and a sentence
      about copyright passes.
- [ ] CI's `tickets` job and `cargo xtask gates` run it.
- [ ] ADR-0013 says what it checks and what it can't see.
- [ ] The ticket changes no game system, so no GDD part changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`license_text.rs`): each phrase, in another case too; the copyright
  line with each comment mark the repository uses (`//`, `///`, `#`, `/*`);
  prose that passes; each exempt path; `command` on a temporary repository
  with one hit (exit 1) and with none (exit 0).
- Property and snapshot: none.
- Integration: CI's `tickets` job on the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
