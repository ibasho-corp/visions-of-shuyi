---
id: "1483"
title: "The game pins its own Shuyi Crew: a version file, cargo xtask crew installs it, a profile of the game's commands, a CI job that runs it, and a weekly watcher that asks for a move"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1483 — The game pins its own Shuyi Crew

## Context

Shuyi Crew ([`ibasho-corp/shuyi-crew`](https://github.com/ibasho-corp/shuyi-crew),
public, MIT OR Apache-2.0, on crates.io as `shuyi-crew`) is Nick's
orchestrator of coding sessions: it reads a project's `shuyi-crew.ron`
to learn which of the project's own commands list its work, plan it and
check it. Developing Visions of Shuyi requires it (engine decision of
2026-12-12, `D-2026-12-12.1`).

**The game pins its own Shuyi Crew.** Nick's engine decision of
2026-12-20 (`docs/decisions.md` in `ibasho-corp/shuyi-engine`, *Shuyi
Crew and Shuyi Studio are a sidecar install the engine recommends, never
one it hands on*), `D-2026-12-20.2`:

> **Visions of Shuyi pins its own Shuyi Crew.** A release of its own
> choosing, moved by its own PRs, not the one its engine pin brings.

It revises `D-2026-12-12.4` (*The game runs the Shuyi Crew its pinned
engine pins*), which this ticket was first written for. Under
`D-2026-12-20.1` the engine hands its Shuyi Crew on to no project: where
the engine pins Shuyi Crew, and in what form (today `shuyi-crew =
"=0.2.0"` in its `crates/xtask/Cargo.toml` and `Cargo.lock`), is no
longer a promise to the game. So:

- **The game's Shuyi Crew is a crates.io release named in a file of its
  own**, `shuyi-crew.version` at the root (one line, `X.Y.Z`), as
  `shuyi-engine.rev` names the engine. Nothing in the game reads the
  engine's `Cargo.lock`, its `crates/xtask/Cargo.toml` or its
  `Crew pin:` PRs.
- **A move is a game PR** that changes `shuyi-crew.version`, titled
  `Crew pin: <from> → <to>`, and changes whatever the new release needs
  of the game (its profile, a command's output). An engine pin move
  never moves it.
- **Each commit speaks only the schema it knows.** A game PR that
  changes the output of a command the game's Shuyi Crew reads keeps it
  readable by that release, or moves the Crew pin in the same PR. No
  game command keeps an old schema version answerable.
- **The game keeps its own profile**, `shuyi-crew.ron`, for its own
  commands: Shuyi Crew knows no project, and the engine's profile names
  the engine's commands.

The install follows the engine's (`cargo xtask crew`, engine ADR-0232)
without its Cargo edge: the game's `Cargo.lock` never holds Shuyi Crew,
so the game installs the release with `cargo install --locked
shuyi-crew --version =X.Y.Z --root target/shuyi-crew/X.Y.Z`. The
engine's `shuyi-crew.ron` is the model for the profile.

**The first pin is 0.2.0**, the newest release on 2026-12-20 (the
session takes the newest when it works this ticket and says which in its
notes). Shuyi Crew 0.2.0 needs Rust 1.100; the game is on 1.100.

**Either order with crew#0002** (Shuyi Crew reads `shuyi-crew.ron` and
runs its commands). The CI job runs what the pinned release offers. If
0002 isn't in it, the job installs the program and runs `shuyi-crew
--version` (or its nearest), so the install and the cache are proved,
and the job grows when a Crew pin move brings 0002.

## Nick input

None.

## Scope

**In:**
- **`shuyi-crew.version`** at the root: one line, the release, `X.Y.Z`
  with no `=` and no range.
- **`cargo xtask crew`** (`crates/xtask/src/crew.rs`):
  - **reads the version** from `shuyi-crew.version` (a missing file, a
    blank one or one that isn't `X.Y.Z` is an error naming the file);
  - **installs it** into `target/shuyi-crew/<version>/` with `cargo
    install --locked shuyi-crew --version =<version> --root
    target/shuyi-crew/<version>`, once per version, and prints the
    program's path;
  - `cargo xtask crew --version` prints only the version (CI's cache
    key); `cargo xtask crew --check` exits 1, naming the version, when
    `target/shuyi-crew/<version>/bin/shuyi-crew --version` is missing or
    prints another.
  - **No Cargo edge:** Shuyi Crew never enters the root `Cargo.toml` or
    `Cargo.lock`, so `cargo deny` never sees it and no build of the
    game, the web build or the Playdate build needs it. It is a
    development tool and never ships, so it gets no line in
    `THIRD_PARTY_ASSETS.md` (ADR-0013 covers what ships).
- **`shuyi-crew.ron`** at the root: the game's profile, in the schema of
  Shuyi Crew's `docs/shuyi-crew-ron.md` at the pinned release (its
  `v<version>` tag), naming the game's own commands: `new_id:
  Some("cargo xtask next-id ticket {block}")` and `checks: ["cargo xtask
  gates --fast"]` exist today. The game has no command today for the
  schema's `items` (the ready tickets, one a line, id first),
  `footprint` and `conflicts` (JSON). The session writes the profile
  with the commands the game has, files one game ticket for the ones it
  lacks (`write-ticket`; `items` from the rule in `tickets/README.md`,
  *Picking the next ticket*), and names it in `Follow-ups:`. Until it
  lands the CI job asks nothing of those three.
- **CI's `crew` job** in `.github/workflows/ci.yml`, on every PR and on
  `main`, never skipped by the `changes` filter (like `tickets`): `cargo
  xtask crew --version`, `actions/cache` of `target/shuyi-crew/<version>/`
  keyed on it, `cargo xtask crew`, then the program on the game's
  profile: what the pinned release offers (crew#0002's reading of the
  file and its commands, when it is there; above). Not the profile's
  `checks`, which CI already runs as its own jobs. It joins
  `ci-result`'s `needs`. Red here is the game's to fix: by the profile,
  by keeping a command's output readable, or by a Crew pin move.
- **How a move arrives: a weekly watcher**,
  `.github/workflows/crew-watch.yml`, on a schedule (weekly, off the
  hour) and by hand from the Actions tab (a dry run unless unticked).
  It asks crates.io for `shuyi-crew`'s newest release that isn't yanked
  or a pre-release (`https://crates.io/api/v1/crates/shuyi-crew`, with
  a `User-Agent` naming the repository, no account), compares it with
  `shuyi-crew.version`, and keeps at most one open issue labelled
  `crew-pin`, titled `Crew pin: <pinned> → <newest>`, its body linking
  Shuyi Crew's `CHANGELOG.md` at the newest tag. A newer release than
  the issue's: it edits the issue. The pin caught up: it closes it.
  `issues: write` only, no Rust and no checkout beyond
  `shuyi-crew.version` (as `engine-watch.yml`'s first stage). A move may
  still be made by hand with no issue open.
- **The move's steps**, in a short `crew-pin` skill
  (`.claude/skills/crew-pin/SKILL.md`): change `shuyi-crew.version`,
  run `cargo xtask crew` and the `crew` job's commands locally, read the
  release's changelog for profile schema changes and fix
  `shuyi-crew.ron` or a command's output in the same PR, title it `Crew
  pin: <from> → <to>`, and close the `crew-pin` issue with it. Like an
  `engine-pin` issue, a `crew-pin` issue is its own ticket, worked in one
  PR with no ticket file: `tickets/README.md`'s *The two exceptions*
  (and `AGENTS.md`'s rule that lists them) gain it.
- **The words around it:** `AGENTS.md`'s *Environment* says that
  developing the game needs Shuyi Crew, the release `shuyi-crew.version`
  names, and to run `cargo xtask crew` once per clone and after each
  Crew pin move; its map gains rows for `shuyi-crew.version`,
  `shuyi-crew.ron` and `crew-watch.yml`.

**Out (do not do):**
- Reading the engine's Shuyi Crew pin in any form: its `Cargo.lock`,
  its `crates/xtask/Cargo.toml`, `git show <pin>:…` in `shuyi-engine/`,
  or `gh api` for the engine's files. `D-2026-12-20.1` takes that
  promise away.
- Anything about Shuyi Crew in the engine-pin report, `cargo xtask
  engine-pin --check` or `docs/engine/pins.md`: an engine PR titled
  `Crew pin:` moves the engine's own Shuyi Crew and is *Nothing for the
  game* like any other engine tooling PR.
- No `shuyi-crew` in any game `Cargo.toml` or `Cargo.lock` (the engine's
  `check-siblings` refuses one outside its own xtask), and no git
  revision pin (`shuyi-crew.rev`): the pin is a crates.io release.
- A commit status from the game on a Shuyi Crew commit, and any token or
  environment for one; a dispatch from Shuyi Crew's releases to the
  watcher (a weekly schedule is enough for a development tool).
- Anything in Shuyi Crew or the engine: crew#0006 (its
  `notify-dependents.yml` and `pinned-by`), crew#0005 (its release),
  engine 4062 (the engine's recommendation of Shuyi Crew).
- The game's `items`, `footprint` and `conflicts` commands for the
  profile: the follow-up ticket above.
- Keeping an old schema version of a game command answerable for an
  older Shuyi Crew (*Context*).
- Running the game's sessions through Shuyi Crew, or any skill step
  besides the install and the move: Shuyi Crew's own tickets, and the
  game's tickets that follow them.
- A `cargo shuyi doctor` check of the install: `doctor` is the engine's
  (its Shuyi Crew line, engine 4062, is a suggestion and reads no pin).

**Estimated size:** about 750 lines by `cargo xtask pr-size`: code 150
(`crew.rs`, `main.rs`'s commands), tests 150, CI 40, the watcher 90,
docs 80 (the `crew-pin` skill, `tickets/README.md`, `AGENTS.md`), the
profile and version 20, and this ticket's own file about 230 when it
moves to `done/`.

## Implementation steps

1. Read crew#0002 if it is done, Shuyi Crew's `docs/shuyi-crew-ron.md`
   and `CHANGELOG.md` at the release you pin, and the engine's `cargo
   xtask crew` (engine ADR-0232) as the model for the install and
   `--check`.
2. `shuyi-crew.version`.
3. `crates/xtask/src/crew.rs`: the version file's reader and its
   errors; `install(root, version)` with the cargo command built as
   arguments so a test checks it; and `check`. Wire `cargo xtask crew
   [--version | --check]` in `main.rs`, with its `--help` text.
4. `shuyi-crew.ron`.
5. CI's `crew` job and its cache; `crew` in `ci-result`'s `needs`.
6. `.github/workflows/crew-watch.yml` and the `crew-pin` label (made by
   the workflow if missing, as the `engine-pin` label is).
7. The `crew-pin` skill; `tickets/README.md`'s exceptions; `AGENTS.md`.
8. File the follow-up ticket for the profile's missing commands.
9. The `run-gates` skill; zizmor on `ci.yml` and `crew-watch.yml`.

## Acceptance criteria

- [ ] `shuyi-crew.version` names one release; `cargo xtask crew
      --version` prints it, and fails naming the file when it is
      missing, blank or not `X.Y.Z`.
- [ ] `cargo xtask crew` installs that version into
      `target/shuyi-crew/<version>/` and prints its path; a second run
      installs nothing; `--check` fails when that version isn't
      installed.
- [ ] Nothing in the game reads the engine's Shuyi Crew pin: no game
      file reads the engine's `Cargo.lock` or `crates/xtask/Cargo.toml`
      for `shuyi-crew`, and the engine-pin report and its check are
      unchanged.
- [ ] The root `Cargo.toml` and `Cargo.lock` name no Shuyi Crew package.
- [ ] CI's `crew` job runs the installed program on the game's profile on
      this ticket's PR, and is in `ci-result`'s `needs`.
- [ ] `crew-watch.yml`, run by hand as a dry run on this ticket's PR
      branch, prints the newest release and what it would do with the
      `crew-pin` issue.
- [ ] zizmor (`--min-severity medium`, as CI runs it) has no findings on
      `ci.yml` and `crew-watch.yml`.
- [ ] The follow-up ticket for `items`, `footprint` and `conflicts` is
      in `tickets/open/` and named in `Follow-ups:`.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system. (It
      changes none: development tooling.)
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crew.rs`): the version file read (good, missing, blank, a
  range or a leading `=`, each error naming the file); the install path
  for a version; `--check`'s comparison (installed, not installed,
  another version).
- Unit (the watcher's decision, if it is Rust; otherwise a test of the
  script on fed crates.io answers): newest equal to the pin (close any
  issue), newer (open or edit), a yanked or pre-release newest skipped.
- Integration: the install's cargo arguments, and a second run doing
  nothing when the program's `--version` matches (a fake program in a
  temp `--root`), with no network.
- The crates.io path is proved by the watcher's dry run on the PR (no
  network in the tests). Nothing of the game's rules or screens
  changes, so no snapshot.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A criterion that wasn't
done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not
done: dropped, <why>)`. Nothing for the playtest: CI and tooling only.)*
