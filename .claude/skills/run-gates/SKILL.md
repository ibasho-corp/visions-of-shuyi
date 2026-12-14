---
name: run-gates
description: This game's local quality gates before pushing — `cargo xtask gates`, which runs the gates the diff needs as CI's own filter decides (`--full` every one, to reproduce a CI failure), its summary naming HEAD for the PR body, the pre-push hook, what each gate means here (content, the WASM, Playdate and no-std builds, the pins, the skill pack), hermetic tests and the private-assets tests — and its CI's mutation testing. Use before every commit you intend to push, and whenever CI fails and you need to reproduce it. Not for what the gates every Shuyi game runs mean, lint's findings or snapshots in general (shuyi-gates), or for writing tests (shuyi-test).
metadata:
  version: "2.0"
---

# Run the local gates

**Read [`shuyi-gates`](../shuyi-gates/SKILL.md) first.** It holds what a
game on Shuyi Engine's gates are and mean: the order (fast to slow, stop
at the first failure), never weakening a gate, `lint`'s findings and
problem codes, the rules crate's fence, snapshots, and a CI failure this
machine doesn't reproduce. This skill holds this game's: its one command,
what each gate means here (ADR-0014) and this machine's environment.

## The command

```bash
cargo xtask gates            # the gates this diff needs, fast to slow; stops at the first failure
cargo xtask gates --full     # every gate, as CI on a code change: to reproduce a CI failure
cargo xtask gates --list     # what would run and why, running nothing
```

It diffs against `origin/main` (`--base <ref>`), uncommitted files
included, and picks the gates CI's own classifier (`changes.yml`) runs
for that diff (0145, from engine#2054). Its closing summary names `HEAD`:
**paste it into the PR body** after the last commit you push. The
pre-push hook (`git config core.hooksPath scripts/git-hooks`) runs
`--fast`: fmt, typos, `ticket-lint --pr-branch` (archive the ticket
before pushing its branch), `check-mentions` on the last subject and
`push-guard` (ticket 0197): it refuses a push to a branch whose PR has
merged or with the local engine checkout on (`cargo xtask engine
--off`), warns when a stacked PR's base has merged (retarget it to
`main`), and only warns without `gh` or the network.

## What the gates mean here

- **test, doc-tests**: CI's seed, `PROPTEST_RNG_SEED=150` (0150), and no
  `gh` login (below); `doc-tests` alone on a docs-only diff touching a
  Markdown file a crate reads (ADR-0098).
- **typos**: never allow a commit hash's fragment (the middle of
  `c1ba9ec8`) as a word in `_typos.toml`; fix `extend-ignore-re` or write
  the hash in full (0149).
- **tickets' checks**: no tracked file quotes the content (`check-leaks`,
  ADR-0118); the pins agree and move forward (`engine-pin`, ADR-0063 §8;
  `assets-pin`, 0194, 0195); no engine-friction sweep is due unfiled
  (`friction-check`, ticket 1174: write the sweep ticket in the PR that
  trips it, the `engine-friction` skill's *Sweep*); `pr-size` warns past
  ~3,000 (ADR-0101).
- **shuyi-checks**: no hard-coded key (keyboard-input skill) or literal
  screen text (ADR-0045); the skill pack is the pin's (ADR-0097);
  `play.ron`'s scenarios pass (`cargo shuyi verify`, 1493: a failure
  names the scenario, the value found and the frame; CI's log shows only
  the scenario and the expectation, ADR-0117, so run it here for the
  rest); every target fits (0138, 0140); `app-info` (1199); the rules
  crate's fence.
- **no-std, playdate, wasm**: the Playdate builds (ADR-0070, 1031, 1055)
  and the web build; CI also packs the device game and the web package.
- **CI only** (`--list` says why): export, bench, SonarCloud, zizmor, and
  the CodeQL, demo, mutants and playtest workflows.

A change to the engine pin also runs `cargo xtask skill-pack` (after the
pin has moved) and commits what it writes in `.claude/skills/`, then
`pwsh -File scripts/sync-agent-skills.ps1` (the `engine-pin` skill).

## The tests never reach the network

`gates` runs `test` and `doc-tests` with `GH_CONFIG_DIR` at an empty
folder and no `GH_TOKEN`, as CI does: a test that passed only because
`gh` was logged in here failed CI on every system (#513). By hand:

```powershell
New-Item -ItemType Directory -Force target/gates/gh-empty | Out-Null; $env:GH_CONFIG_DIR = "$PWD/target/gates/gh-empty"; Remove-Item Env:GH_TOKEN -ErrorAction SilentlyContinue; cargo test --workspace --no-fail-fast
```

A test that needs `gh` puts a fake `gh` on `PATH`, or tests the parsing
of its answer and leaves the call to a `#[mutants::skip]` function
(`crates/engine-watch/src/fetch.rs`). One that must reach the network is
`#[ignore = "network: <why>"]`, run apart with `cargo test -- --ignored`.

## Environment facts

- Nick's Windows machine uses the **GNU** Rust host toolchain
  (`x86_64-pc-windows-gnu`); **MSVC is not installed**. Don't add anything
  that needs MSVC locally. CI builds MSVC. Put MSYS2's `mingw64/bin` on
  `PATH` for the tests.
- The gates need `typos`, `cargo-deny`, `cargo-machete`, `pwsh` and,
  for `playdate`, the Playdate SDK (`crates/playdate/README.md`).
- `cargo-binstall` doesn't build on this machine; use `cargo install
  --locked <tool>`.
- The `no_std` build needs the Playdate's target once:
  `rustup target add thumbv7em-none-eabihf`.
- `cargo shuyi <command>` is Shuyi Engine's tools (`shuyi-cli`, ADR-0089,
  run by the game's tool program `trpg-tools` with this game's), on this
  repository's `shuyi.ron`; `cargo xtask` keeps the repository's own
  commands, builds without the game and runs `trpg-tools`' by their old
  names (ADR-0129).
- The engine is pinned by revision (`docs/engine/README.md`). With the
  local checkout on (`cargo xtask engine`), the gates build on
  `shuyi-engine/` and `--locked` fails because `Cargo.lock` names the
  checkout: run `cargo xtask engine --off` before the gates you push on.
  The engine's own gates are its repository's `run-gates` skill, run
  inside `shuyi-engine/`.

**The gates read the game's content** (ADR-0117): every build lays
`assets-private/content/` over `assets/` when it is there, and every CI job
that loads content checks it out. Run `cargo shuyi private-assets` in the
worktree before the first build, so the gates read what CI reads. If it was
fetched after a build, `bundle.rs`'s test that every layer is its folder
fails and says to run `cargo clean -p trpg-content`. Without access the
gates run on the public files; say so in the PR. A change to the content
follows the `content-change` skill.

**The gates never read the bought art** (ADR-0040): run them exactly as
above, without `--features private-assets`, whether or not
`assets-private/` is on the machine. A ticket that changes files in
`assets-private/game/` also runs the tests that opt in, and looks at
the result in a build:

```bash
cargo test -p trpg-content --features private-assets --test it private_assets::
cargo test -p trpg-tools --features private-assets the_readme_s_shots
cargo run -p trpg-app --features private-assets
```

The second checks the README's stills, `shuyi.ron`'s shots (ticket
1389): run it too after a change they show (the title, the lead select,
Chapter 1's battle and scene, Options, Key bindings), and when it fails
remake them as `docs/img/README.md` says.

## Snapshots (insta)

`shuyi-gates` *Snapshots* holds the rule. Here a snapshot shows its
test's region (`Harness::snapshot_of`), never the help bar unless it is
the help bar's own look test (`Harness::snapshot` leaves it out), a
behavior test asserts the view, motion is still in tests
(`idle_motion` off) and a private snapshot shows only the private part
(ADR-0007, rule 5). A failing snapshot test
writes `*.snap.new`: read it, then `cargo insta accept` if the change was
meant. `cargo insta review` is interactive and won't work in this
environment.

## Mutation testing (CI only)

CI's `mutants (diff)` check (`.github/workflows/mutants.yml`, ADR-0073,
ADR-0100) runs `cargo mutants` on every PR's diff, split over up to 20
`mutants (diff, shard N)` jobs of at most about 60 mutants each. Every
`MISSED` mutant (file, line, replacement) is listed in the summary of
the `mutants (diff)` job, and in the log of its red shard. `mutants
(diff, baseline)` runs the tests once on the unmutated tree; when it is
red, the tests fail under nextest without any mutant. The shards start
only once it and `mutants (diff, gate)` (fmt, clippy) pass, so a push
whose tests fail runs no shard (ticket 0150). A later push of the same
PR tests only the mutants no earlier push caught (`--iterate`); after a
merge of `main` or a rebase, the mutants in files the base move changed
are tested again, and the rest stay caught (ticket 1466).

**Before the first push of a change to Rust code**, list its mutants.
`--list` only reads the sources: it builds and runs nothing, so it is
allowed on Nick's machine (bash shown; on PowerShell write the diff to
`$env:TEMP\pr.diff`):

```bash
git diff origin/main... -- '*.rs' > "$TEMP/pr.diff"
cargo mutants --in-diff "$TEMP/pr.diff" --list
```

For each mutant in code this change added, name the test assertion that
fails under it (`replace f -> bool with true`: the assert that `f` is
false for some input). One you can't name is a missed mutant in CI: add
the assertion before pushing. A new guard, negation or comparison in
`crates/ui/src/screens/battle/mod.rs` or `battle/glyph.rs` (9 of about 30
misses in the 2026-11-28 retro) gets a unit test in that module's tests.
Push tests for misses only after `mutants (diff)` has reported every
shard, fixing every `MISSED` line in one push (tickets 0199, 1429).
CI runs the tests with `cargo-nextest`, which does not run doc tests: a
mutant only a doc test would catch counts as missed, so cover it with a
unit test. A new test that takes 5 s or more goes in the slow list of
`.config/nextest.toml` (ADR-0073), so caught mutants don't wait for it.

Don't run it locally (Nick's machine): run the gates above, push, open
the PR and watch CI. Only to reproduce a CI mutants failure, scope it to
the mutants in question, diffing against `origin/main` (the local `main`
may be stale). On PowerShell, write the diff to a file first:
`git diff origin/main > $env:TEMP\pr.diff; cargo mutants --in-diff $env:TEMP\pr.diff -f <file>`.

- `MISSED` mutants in code you wrote = your tests don't check that
  behaviour. Add an assertion that would fail under that mutant.
- `#[mutants::skip]` only with a comment explaining why the code is
  untestable (e.g. `Debug` formatting), never to make the gate pass.
