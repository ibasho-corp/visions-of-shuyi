---
id: "1402"
title: "Each change's private pin file through the engine's private-assets: assets-pin goes, CI keeps a resolver without Rust"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3445"]
nick_input: none
completed:
---

# 1402 — Each change's private pin file through the engine's `private-assets`

## Context

The third engine-friction sweep (1397, row C3) found that ADR-0135's
scheme names nothing of the game. Under it, a base pin moves only
forward, each change has its own pin file
`assets-private.d/<branch>.rev`, and the effective pin is the base
merged with each pin file. ADR-0135 itself names "pin files read by the
engine's `private-assets` itself" as the general form, to follow as an
engine ticket.

The game has it in three places:

- `crates/xtask/src/assets_pin.rs`, about 430 lines and as many again of
  tests (tickets 0194 and 0195): `--check`, `--add` and `--resolve`;
- `.github/actions/private-assets/resolve.sh`, 87 lines, which merges the
  pins;
- the fold in `private-land.yml`.

Engine ticket 3445 adds `pin_dir`, `--add`, `--resolve`, `--check` and
`--fold` to `shuyi private-assets`. The files are marked
`engine-friction: engine#3445, moves (game 1402 deletes it)`.

**CI's checkout can't use the command.** `cargo shuyi` builds
`trpg-tools`, which embeds the very files this step checks out. All 28 jobs
that use the private-assets action run it before they build anything, and
three have no Rust at all (`playtest.yml`'s `detect` and `play`,
`story-mirror.yml`'s `sync`). `changes.yml` runs `same-tree.sh`, which
calls `resolve.sh`, to decide whether CI is needed at all. So CI keeps a
resolver that is a shell script, and only the local commands and the
check move to the engine.

**The packed tileset** (1468, ADR-0141): `--add` ignores the two files of
`PACKED` (`game/tilesets/tiny_tales.png` and `.ron`) when they are
uncommitted, and refuses a private branch that commits them. `resolve.sh`
puts them back before it switches. The engine needn't know this rule: it
names game files.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
CI keeps the shell resolver (this ticket had CI call the engine's
command), and the Scope names every place that uses `assets_pin.rs`.

## Nick input

None for the move. One engine step waits for Nick's OK (the
`engine-change` skill): engine#3445, still open, says that the template's
action resolves "through the command, so there is no shell script". That
fails in any game whose tool program embeds its private files. It should
resolve in CI without building the game's tool program: a script in the
template's action, or a small program of its own.

## Scope

**In:**
- Move the pin past engine 3445 if it is behind (`engine-change` §7).
- Set `pin_dir: Some("assets-private.d")` in `shuyi.ron`'s
  `private_assets`. `pin_file` stays `assets-private.rev`.
- **CI's resolver stays a script that needs no Rust.** If engine#3445
  ships one in the template's action, the private-assets action and
  `same-tree.sh` run that one in place of `resolve.sh`. It must still put
  the two packed files back, or the game's action does that before it. If
  the engine ships none, `resolve.sh` stays, without its marker and with
  the new command in its messages.
- **The local commands are the engine's**: `cargo shuyi private-assets
  --add` and `--resolve`.
- **The check** is `cargo shuyi private-assets --check`. It builds
  `trpg-tools`, so it moves from `ci.yml`'s `tickets` job to
  `shuyi-checks`, and in `crates/xtask/src/gates.rs` from "tickets'
  checks" to the `shuyi-checks` gate. In CI it keeps `--base HEAD^1`: give
  `shuyi-checks` the `fetch-depth: 2` and the action's `history: "true"`
  that `tickets` has for it.
- **The fold** in `private-land.yml` moves to `--fold` only if that covers
  what it does today: it also drops a pin file whose private pull request
  was just landed (`LANDED`), and tries again when `main` moved. It must
  not need a build of the game either. Otherwise it stays as it is.
- **The packed files' rule** stays as a small game check, `cargo xtask
  check-packed`, that the `content-change` skill runs right before
  `--add`. It refuses a private branch whose commits hold a file of
  `PACKED`, with today's message, and puts back an uncommitted one, so
  the engine's `--add` doesn't see a change. If engine#3445 has a list of
  generated files in `shuyi.ron` by then, use that instead. The pack step
  in `private-land.yml` stays.
- **`assets_pin.rs` goes**, with its lines and its test in `main.rs`:
  - `bash()` moves to a test helper of `gates/tests.rs`, whose two tests
    of `changes.yml` run scripts with it;
  - the script's own test,
    `resolve_merges_the_pin_files_and_fails_on_a_conflict`, moves there
    too, with `run_resolve`, and runs whichever script CI uses;
  - `add`'s test of the packed files moves to `check-packed`.
- **The messages and docs** name the new commands:
  - the importers `battler_import.rs`, `map_sprite_import.rs`,
    `title_art.rs` and `ui_import.rs`;
  - the action's `history` input and `private-land.yml`'s failure messages;
  - the skills `content-change`, `story-import`, `story-writing`,
    `work-ticket` and `run-gates`, and `AGENTS.md`;
  - ADR-0135's "How" section, with a line saying the engine now holds the
    scheme, and ADR-0141 for `check-packed`.

**Out (do not do):**
- Changing the scheme: the same files, order and checks.
- Building the game, or any cargo step, before a CI job's private
  checkout.
- Touching the private repository.

## Implementation steps

1. Write the engine-friction estimate: about 80 lines added (config,
   `check-packed`, the test helper), about 700 removed with the tests that
   go. `resolve.sh` counts as removed only if the engine ships a script.
2. Move the pin, if needed. Set the config.
3. On a branch with two pin files, compare the engine's `--resolve` with
   the script CI runs, before deleting anything: the same commit, or the
   same root tree if the merge commit's author differs (say which).
4. Switch the check, then the local commands, then the fold if it moves.
5. Delete the old code; update the messages and docs. Leave the generated
   `.agents/skills/` loaders to `scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] `grep -rnE "xtask assets-pin|assets_pin" crates .github
      .claude/skills AGENTS.md` finds nothing, also where the command is
      broken over two lines (`grep -rn "assets-pin --"`).
- [ ] No CI job gains a cargo or rustup step before its private checkout,
      and `changes.yml` still needs no Rust.
- [ ] CI's private-assets checkout on the PR resolves to the same
      commit as before (the job's log line, quoted in the completion
      notes).
- [ ] CI's `shuyi-checks` job runs the pin check, and it fails for a base
      pin moved back (tried locally with `--base`, said in the notes).
- [ ] `cargo xtask check-packed` refuses a private branch that commits a
      packed file, and `--add` works with an uncommitted one in the
      checkout.
- [ ] No `engine-friction: engine#3445` marker is left, `resolve.sh`
      included.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `check-packed` on a scratch repository: a committed packed file is
  refused, an uncommitted one is put back.
- Moved, unchanged in what they check: the script's merge, conflict and
  packed-file test; `gates/tests.rs`'s tests of `changes.yml`.
- The scheme itself is the engine's to test. The PR's CI is the proof.

## Completion notes

*(Filled in by the session that completes the ticket.)*
