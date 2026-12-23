---
id: "1603"
title: "shuyi-checks, playdate and wasm restore the tool program's cached dependencies instead of building them cold"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1603 — shuyi-checks, playdate and wasm restore the tool program's cached dependencies

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

Four jobs of `.github/workflows/ci.yml` run the game's tool program,
`trpg-tools`. `bench` restores its dependencies from the `deps-bench`
cache; the other three set `cache-targets: false` and compile everything
from nothing. The time until the tool program runs, in two runs:

| Job | Run 50692723250 | Run 50699945507 |
| --- | --------------- | --------------- |
| `shuyi-checks` | 226 s | 155 s |
| `playdate` | 244 s | 168 s |
| `wasm` | 226 s | not read |
| `bench` (restores) | 26 s | 28 s |

So about 2 to 3.5 minutes a job. `shuyi-checks` runs on every PR, docs-only
ones included.

0198 left these jobs out because each would have needed a small cache of
its own for little gain. Reusing `deps-bench` needs no new cache: its
builds already hold `cargo build -p trpg-tools`, made by `deps-cache` from
a checkout without the private content. ADR-0117 §4 and xtask's
`workflow_guard.rs` allow a job with the private content to restore it as
long as `save-if` is the literal `false`.

Two smaller costs in the same file:

- Nine jobs each save the same registry cache of about 98 MB (`fmt`,
  `clippy`, `docs`, `no-std`, `doc-tests`, `wasm`, `playdate`,
  `shuyi-checks`, `tickets`). The repository holds 10.37 GB of caches,
  over GitHub's 10 GB cap, so useful ones get evicted.
- `deps-cache`'s four legs run on every push to `main`, docs-only ones
  too, which can't change its key: a docs-only push spent 14.9 job-minutes
  mostly on them (1473's Context).

## Nick input

None.

## Scope

**In:**
- `shuyi-checks`, `playdate` and `wasm`: restore `deps-bench`, never save.
- `fmt`: no cache step (`cargo fmt` downloads and builds nothing).
- `clippy`, `docs`, `no-std`, `doc-tests`, `tickets`: one shared registry
  cache, saved by one job.
- `deps-cache` skips a docs-only push.
- ADR-0117 §4's list of the jobs that restore, with why 0198's choice
  changes, and the comments in `ci.yml` that say otherwise (each job's
  "No target/ in the cache", `deps-cache`'s "for `test` and `bench`").
- The `deps-cache` entry of `GATES` in `crates/xtask/src/gates.rs`, which a
  test holds to the job's `if:`.

**Out (do not do):**
- Adding the web (`wasm32`) or Playdate (`thumbv7em`) dependencies to a
  cache: the store is already over its cap.
- `doc-tests`' and the mutants baseline's builds (1601, 1606, 1609), a
  concurrency group, and what waits for what (1612).
- `workflow_guard.rs`: its rules pass unchanged. 1400 replaces it with the
  engine's; either order works.

**Expected size:** about 80 lines, nearly all in `ci.yml`.

## Implementation steps

1. In the three jobs, give the `Swatinem/rust-cache` step `bench`'s two
   lines, `shared-key: deps-bench` and `save-if: false`, in place of
   `save-if: ${{ … }}` and `cache-targets: false`. Copy `bench`'s comment
   (0198's rule). `wasm` and `playdate` still compile their own target's
   dependencies.
2. Delete `fmt`'s rust-cache step.
3. Give the five registry jobs `shared-key: registry` and keep
   `cache-targets: false`. Only `clippy`, which builds the whole workspace,
   keeps `save-if: ${{ github.ref == 'refs/heads/main' }}`; the others get
   `save-if: false`, so a job that downloads less can't save first.
   rust-cache hashes variables whose names start with `RUST` into its key,
   so move `docs`' `RUSTDOCFLAGS` from the job to its `cargo doc` step, or
   its key won't match.
4. Change `deps-cache`'s condition so that a push needs code, and a pull
   request still runs it only when a workflow changed:

   ```yaml
   if: (github.event_name == 'push' && needs.changes.outputs.code == 'true') || needs.changes.outputs.workflows == 'true'
   ```

   The condition now reads two outputs, so in `crates/xtask/src/gates.rs`
   the `deps-cache` gate's filter becomes
   `Filter::Either("code", "workflows")`: the test in `gates/tests.rs` that
   compares each gate with its job's `if:` fails without it. Update the
   comment above that gate ("whatever changed"). If 1473 is still open,
   take its question about docs-only pushes out of its Scope, with a
   pointer here.
5. Read this PR's logs. In the three jobs rust-cache must report a full
   match for the `deps-bench` key, and cargo must compile only this
   repository's `trpg-*` crates before the tool program runs. (`cargo
   xtask`, which `playdate` and `shuyi-checks` call, also compiles xtask's
   own few dependencies: that cache doesn't hold them, and it is seconds.)
   These jobs
   don't install the ALSA and X11 packages `bench` does: if a build script
   runs again because of it, name the crate in the notes. If the key
   differs, find which hashed variable differs before changing anything
   else.
6. The `registry` cache first exists after a `main` push: until then the
   five jobs miss it. Check it on the first PR run after the merge, or
   leave a note that it is unchecked.

## Acceptance criteria

- [ ] In the PR's run, `shuyi-checks`, `playdate` and `wasm` log a full
      match on the `deps-bench` key and compile no third-party crate for
      the tool program (or the notes name each one that does, and why).
- [ ] In each of the three jobs, the time until the tool program runs
      (Context's table: from the start of the first step that calls it to
      its own first line, without the web or device build it then makes)
      is under 90 s, or the notes say what is left.
- [ ] No rust-cache step in a job with the private content can save a
      `target/`: `cargo test -p xtask no_job_with_private_files` passes
      with no change to the guard.
- [ ] `fmt` has no cache step, and only `clippy` can save `registry`.
- [ ] `deps-cache` still runs on this PR (it changes a workflow), and its
      condition is false for a docs-only push.
- [ ] ADR-0117 §4 names the five jobs that restore dependency builds
      (`test`, `bench` and these three).
- [ ] The Completion notes hold each changed job's minutes before and
      after, and the total size of the repository's caches.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: xtask's existing workflow and gate tests pass, unchanged.
- Integration: the PR's own CI run, read as in step 5.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
