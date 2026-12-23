---
id: "1604"
title: "cargo xtask gates reuses a gate that already passed on the same files, and runs the tests on nextest if that measures faster"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1601"]
nick_input: none
completed:
---

# 1604 — `cargo xtask gates` reuses a gate that already passed on the same files, and runs the tests on nextest if that measures faster

## Context

`gates::run` (`crates/xtask/src/gates.rs`, ticket 0145) keeps no record of
what passed. The `run-gates` skill asks for the summary of the last commit
pushed, so a run on uncommitted work is repeated after the commit, and a
run that stopped at a late gate starts again from the first one. The full
run took a median of about 15 minutes in the tables of recent PR bodies,
with 8 to 15 in the `test` gate alone. Several of those runs failed on causes
outside the code (the network, `gh`, memory) and paid for everything twice.

CI already has the matching rule: a docs-only push on a green head runs no
code job (ticket 1505, [ADR-0143](../../docs/adr/0143-a-push-on-a-green-head-is-classified-by-its-own-diff.md)).

The `test` gate also runs `cargo test --workspace`, one test program after
another, while CI's `test` legs run nextest (ticket 0174). Whether nextest
is faster on Nick's 24-thread Windows PC is not known: 0174 found CI's
Windows leg "not measurably faster", because a process per test (about
6,100) eats what the overlap saves. So it is measured first. 1601 comes
before, because its slow test would hide the difference.

Found by the full audit of 2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- Records of passed gates for `clippy`, `test`, `docs`, `no-std`, `wasm`
  and `playdate`, and a `--fresh` flag.
- The nextest measurement, and the switch of the `test` gate only if it
  wins by 1.3x or more.
- The `run-gates` skill, and a dated line in 1423's Context.

**Out (do not do):**
- Any change to CI: it runs everything as today and stays the net for a
  wrong record.
- Records for the other gates. They take seconds, or read GitHub, the
  network or `origin/main` (`deny`, `id-check`, the pins, `push-guard`).
- Low memory and the assets pin's check (1605; either order).
- The engine's gates runner. **If 1423 is done first**, the runner is the
  engine's: records there need an engine change (Nick's OK first, the
  `engine-change` skill): a generic record of passed gates keyed by their
  inputs. Stop and ask.

## Implementation steps

Expected size: about 200 production lines, in a new module
`crates/xtask/src/gates/passed.rs`, plus tests.

1. **The key** of a gate, a pure function over plain inputs, joined as text
   and hashed (or compared as text; no new dependency):
   - every tracked and untracked, non-ignored file as `path + blob id`,
     without the paths `classify` gives neither `code` nor a `doc_crates`
     entry when it is given that path alone. A Markdown file a crate's
     tests read therefore stays in the key. Use the classifier `run`
     already reads from `changes.yml`, and parse it once, not per file;
   - the commit of `assets-private/`, or `none` without the checkout;
   - `rustc -vV` and the `RUSTFLAGS` variable;
   - the gate's name and its steps' text.

   The engine pin (`shuyi-engine.rev`, `Cargo.lock`) is in the tree. To list
   the files, copy the git index (its path is `git rev-parse --git-path
   index`: in a worktree `.git` is a file) to `target/gates/index`, run
   `git add -A` with `GIT_INDEX_FILE` naming the copy, then
   `git ls-files -s`. The real index must not change.
2. **No key at all** (the gate runs and nothing is recorded) when
   `assets-private/` has changes other than `assets_pin::PACKED`, or the
   local engine checkout is on (`.cargo/engine-patch.toml` exists).
3. **Record.** Mark the six gates in `GATES` with a builder like
   `.reusable()`. Take the key before the gate starts and again after it
   passes, and record it only when both are equal: a file edited during the
   run must not count as tested. Write `target/gates/passed.json` (gate,
   key, commit, seconds) right after each gate, so a later failure keeps
   the earlier passes. A missing or unreadable file means no records.
4. **Reuse.** With an equal key the gate is skipped and its row reads
   `passed earlier (552 s, at <commit>)`: a new `Outcome`, since the row is
   pasted in PRs. `--list` says `would reuse`. `--full` and `--fresh`
   ignore the records and still write new ones. A failed gate never leaves
   a record.
5. **Measure nextest**, on a warm build (`--no-run` first) with nothing else
   running, three runs each: `cargo test --workspace --locked
   --no-fail-fast` against `cargo nextest run --workspace --locked
   --profile ci` plus `cargo test --doc --workspace --locked`, all with
   `PROPTEST_RNG_SEED=150` and the hermetic environment. Compare medians
   and note the lowest free commit memory of each.
   - **1.3x or better:** the two nextest commands become the `test` gate's
     steps (still `.hermetic()`), its hint names `cargo install --locked
     cargo-nextest`, and the notes in ADR-0073 and the head comment of
     `.config/nextest.toml` that say the local gates use `cargo test` are
     corrected.
   - **Otherwise:** keep `cargo test` and add the numbers to ADR-0073 in
     one dated note, so nobody measures it again.
6. In the `run-gates` skill, say what is reused, what `--fresh` does and
   that the reused row is fine to paste. Add a line to 1423's Context: the
   engine's runner must keep the records and the `test` gate's runner.

## Acceptance criteria

- [ ] After a green `cargo xtask gates`, a commit that only changes the
      ticket file and a second run print `passed earlier` for the six gates
      and take under 3 minutes (both tables in the PR; the gates that still
      run took about 2 in recent ones).
- [ ] A changed `.rs` file, a new untracked file under `crates/`, another
      private commit and another toolchain each run the gates again.
- [ ] `--full` and `--fresh` run every gate their plan names.
- [ ] `git status` and the staged files are the same before and after.
- [ ] The six nextest and `cargo test` times are in the Completion notes,
      and the `test` gate matches the 1.3x rule.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`gates/passed.rs`): the key is the same after a docs-only change
  and differs for each input of step 1, a Markdown file a crate reads
  included; no key for a dirty private checkout or a local engine; a key
  that changed during the run is not recorded; a broken `passed.json` reads
  as empty.
- Unit (`gates/tests.rs`): only the six gates are reusable; `--fresh`
  parses; the summary's `passed earlier` and `would reuse` rows.
- Integration: a scratch git repository with a staged and an untracked
  file: the listing names both and leaves the real index alone.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
