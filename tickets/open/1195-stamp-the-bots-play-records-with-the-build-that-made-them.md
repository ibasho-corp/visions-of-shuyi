---
id: "1195"
title: Stamp the bots' play records with the build that made them
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1195 — Stamp the bots' play records with the build that made them

## Context

Engine PR #152 (engine ticket 2111), passed by the pin move of
2026-10-28 (`docs/engine/pins.md`, game PR #465), stamps records and
saves with what made them: a `shuyi_core::Made` holding the engine's
version, the game's build and a fingerprint of its content. A game's
tools give their build's stamp in `GameTools::made`. With the stamp,
`shuyi replay` refuses a record made by another engine, another build
or other files (`SH3007`), so a record that replays differently after
a content change is reported as the cause, not as a desync, and
`playtest` keeps the stamp in its history. `--any-stamp` runs it
anyway. The skill pack's `shuyi-debug-replay` explains this.

The game doesn't use it yet. `Trpg` (`crates/tools/src/game_tools.rs`)
has no `made`, and its `PlayRecord` (`crates/tools/src/game_tools/plays.rs`)
carries only a format `version`. A record the bots wrote before a
balance change replays as if the rules broke. The engine's `grid`
template shows the pattern (`made()` in its `game` crate's `lib.rs`).

**One input of a replay is outside the content.** `plays::replay` rebuilds
the army with `stage(...)`, which after the story's first chapter plays the
bots' recorded wins (0531): `crates/bots/wins/*.ron`, compiled into
`trpg-bots`. They are not in the content bundle, so its fingerprint misses
them: after `cargo xtask bot-wins` records Chapter 1 again, an old Chapter 2
record would replay with another army and a matching stamp. So the build part
of the stamp carries a hash of the wins too.

**Any shipped file counts in the content's fingerprint**, art and text
included (`Bundle::fingerprint` hashes every file that ships). So after a
change that can't affect the rules, a new picture for example, `SH3007` is
expected, and `--any-stamp` is the normal way to replay.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the wins' hash, and
the acceptance steps run `playtest`, since the engine has no `bots` command.

The engine support is shipped and already pinned; no further engine
feature is needed. The 2026-11-01 audit retains this as the one owner of
stamp adoption rather than filing a duplicate.

## Nick input

None.

## Scope

**In:**
- `GameTools::made` for `Trpg`.
- A `made` field on `PlayRecord`, written by the bots and passed on by
  `replay`.
- A hash of the bots' recorded wins in the stamp's build part.

**Out (do not do):**
- 0508's human play records in `trpg-ui`. Either order works: if 0508
  is done first and writes this same `PlayRecord`, its records get the
  stamp through this ticket. If 0508 comes later, it fills `made` from
  the same helper.
- Moving where the record is written: done by 1240, which writes it
  from the engine's `playtest` try (`Recorded::record` in
  `crates/tools/src/game_tools/plays.rs`). Fill `made` there, not in
  `plays::bots` (gone), and test it through `playtest`.
- Stamping saves (the engine's save stamps are its own business).
- Baked packs (the game bakes none).

## Implementation steps

1. In `crates/tools/src/game_tools/plays.rs` (or a small `made.rs`
   beside it), add `pub fn made() -> Made`, built once in a `OnceLock`:
   `Made::new(format!("{PACK_STAMP} wins {hash:016x}"),
   trpg_content::bundle::install().fingerprint())`, with
   `trpg_content::bundle::PACK_STAMP` (`visions-of-shuyi <version>`, the
   text the packs use). Mark the string `// check-text: not player text`
   like the engine's template. The hash is a small new function in
   `crates/bots/src/wins.rs` (e.g. `trpg_bots::wins::fingerprint() -> u64`)
   over the compiled-in `FILES`, each battle's id and text in order, with a
   hash that is the same on every machine and build (the engine's FNV,
   `shuyi_assets::fnv`, a crate `trpg-bots` already uses; never the
   standard library's `DefaultHasher`).
   Check that `install()` is the bundle the bots' content is read from.
2. Implement `fn made(&self) -> Option<Made> { Some(plays::made()) }`
   on `Trpg`.
3. Add `#[serde(default)] pub made: Option<Made>` to `PlayRecord`. Older
   records then still parse, and an unstamped record runs, as the
   engine allows. Fill it with `Some(made())` where the bot run writes the
   record (`Recorded::record` in `plays.rs`, 1240). Leave `VERSION` at 1: the field
   is optional.
4. In `replay`, set the returned `ReplayRun`'s `made` to
   `played.made.clone()` (`turns` leaves it `None`).

Expected size: about 40 production lines plus command-level regression
tests; under 700 changed lines including docs and the ticket move.

## Acceptance criteria

- [ ] `cargo shuyi playtest --stage <id> --tries 1 --report <file>` writes
      a report whose try holds a record with a `made` that names this
      engine, `visions-of-shuyi <version>` with the wins' hash, and the
      content's fingerprint.
- [ ] `cargo shuyi replay` on a fresh record (the report's record text,
      saved to a file) runs. On the same record
      with its `content` changed, it fails with `SH3007`. With
      `--any-stamp`, it runs.
- [ ] A record whose wins hash was altered fails with `SH3007`, and
      `--any-stamp` runs it.
- [ ] A record without `made` still replays.
- [ ] Mismatches in engine, game build and content each fail through the
      shared replay command with `SH3007`; `--any-stamp` overrides each.
      Test deliberately altered stamps, not only helper equality.
- [ ] Bot output contains the stamp and `ReplayRun` retains exactly the
      recorded stamp; no game-local comparator or permissive fallback
      bypasses the engine check.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`game_tools/tests.rs`): a bot run's record round-trips with its
  `made`, and `replay` passes it on. A record whose text has no `made`
  parses and replays with `made: None`. `Trpg.made()` is `Some` and its
  content equals `bundle::install().fingerprint()`.
- Unit (`crates/bots/src/wins.rs`): the hash changes when a battle's text
  or id does (test the function on given files, not only on `FILES`).

## Completion notes

*(Filled in by the session that completes the ticket.)*
