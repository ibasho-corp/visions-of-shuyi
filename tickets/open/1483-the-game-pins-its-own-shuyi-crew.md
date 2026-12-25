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
the engine pins Shuyi Crew, and in what form (since
2026-12-22 `shuyi-crew = "=0.3.0"` in `tools/crew/`, a workspace of its own
outside the engine's lock, engine ADR-0255), is no
longer a promise to the game. So:

- **The game's Shuyi Crew is a crates.io release named in a file of its
  own**, `shuyi-crew.version` at the root (one line, `X.Y.Z`), as the
  root `Cargo.toml` names the engine's release. Nothing in the game reads the
  engine's `tools/crew/` or its `Crew pin:` PRs.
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

**The newest release on 2026-12-22 is 0.3.0**: the session takes the
newest when it works this ticket and says which in its notes. Shuyi Crew
0.3.0 needs Rust 1.100; the game is on 1.100.

**A profile must name four commands.** In 0.3.0 `items`, `footprint`,
`conflicts` and `checks` are required, `footprint` must hold `{id}` and
`conflicts` `{ids}`; a profile without them is a config error, exit 1. The
game has only `checks` today, so this ticket adds small commands for the
other three.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the
three commands are part of this ticket, because the profile doesn't load
without them.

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
  `v<version>` tag), naming the game's own commands:
  - `items: "cargo xtask tickets ready"`, with `items_none: Some(...)`
    holding the exact line that command prints when nothing is ready;
  - `footprint: "cargo xtask tickets footprint {id}"`;
  - `conflicts: "cargo xtask tickets conflicts {ids}"`;
  - `checks: ["cargo xtask gates --fast"]`;
  - `new_id: Some("cargo xtask next-id ticket {block}")` (1647 removes it);
  - and, beside `commands`, `deadlines: (network_git_secs: 300)`: Shuyi Crew
    stops a push after 60 seconds by default, and the game's pre-push hook
    (`cargo xtask gates --fast`) can take longer on a busy machine. It cut
    off three of the engine's landings on 2026-12-23 (engine #1130, engine
    ticket 4088). 0.3.0 reads the field.
- **Three commands in `crates/xtask`**, which read only the checkout (no
  network):
  - **`cargo xtask tickets ready`**: the ready tickets by the rule in
    `tickets/README.md`, *Picking the next ticket* (`status: todo`, every
    `blocked_by` id in `done/`, and no open ticket naming it in `blocks`),
    one a line, the id first, then the title, sorted by id. A ticket with an
    `engine#` blocker counts as not ready, since telling needs the network.
    When there is none it prints one fixed line.
  - **`cargo xtask tickets footprint {id}`**: valid footprint v1 JSON with
    nothing in it, `{"paths": [], "resources": []}`. An id with no open
    ticket is an error.
  - **`cargo xtask tickets conflicts {ids}`**: conflicts v1 JSON with a row
    for every pair of the ids, `together: false`, `trusted: true` and a
    reason saying that the game computes no footprints.

  The last two are a deliberate placeholder, and their `--help` says so:
  Shuyi Crew then never runs two of the game's tickets side by side on a
  footprint nobody computed.
- **CI's `crew` job** in `.github/workflows/ci.yml`, on every PR and on
  `main`, never skipped by the `changes` filter (like `tickets`): `cargo
  xtask crew --version`, `actions/cache` of `target/shuyi-crew/<version>/`
  keyed on it, `cargo xtask crew`, then the program on the game's
  profile: `shuyi-crew items`, `shuyi-crew footprint` on one ready ticket
  and `shuyi-crew conflicts` on two. Not the profile's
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
  its `tools/crew/`, `git show <pin>:…` in `shuyi-engine/`,
  or `gh api` for the engine's files. `D-2026-12-20.1` takes that
  promise away.
- Anything about Shuyi Crew in the engine-pin report, `cargo xtask
  engine-pin --check` or `docs/engine/pins.md`: an engine PR titled
  `Crew pin:` moves the engine's own Shuyi Crew and is *Nothing for the
  game* like any other engine tooling PR.
- No `shuyi-crew` in any game `Cargo.toml` or `Cargo.lock` (the engine's
  `check-siblings` refuses one outside its `tools/crew`), and no git
  revision pin (`shuyi-crew.rev`): the pin is a crates.io release.
- A commit status from the game on a Shuyi Crew commit, and any token or
  environment for one; a dispatch from Shuyi Crew's releases to the
  watcher (a weekly schedule is enough for a development tool).
- Anything in Shuyi Crew or the engine: crew#0006 (its
  `notify-dependents.yml` and `pinned-by`), crew#0005 (its release),
  engine 4062 (the engine's recommendation of Shuyi Crew).
- Real footprints and conflicts, worked out from what a ticket touches: a
  follow-up ticket, filed only if someone wants Shuyi Crew to run the
  game's tickets side by side.
- The profile's optional `graph` command, every open ticket as JSON, which
  `shuyi-crew course` needs to run a whole milestone (the engine's is `cargo
  xtask tickets graph --json`, engine 4063): a follow-up, filed only if
  someone wants to run a course on the game.
- Ranking the ready tickets (0182).
- Keeping an old schema version of a game command answerable for an
  older Shuyi Crew (*Context*).
- Running the game's sessions through Shuyi Crew, or any skill step
  besides the install and the move: Shuyi Crew's own tickets, and the
  game's tickets that follow them.
- A `cargo shuyi doctor` check of the install: `doctor` is the engine's
  (its Shuyi Crew line, engine 4062, is a suggestion and reads no pin).

**Neighbors:**
- **0182** (either order): its `next-tickets` ranks what `tickets ready`
  lists. The readiness rule is one function in `crates/xtask`, written by
  whichever lands first and used by both.
- **1423** (either order): it moves the ticket lint and other process tools
  to the engine's crate and leaves `tickets ready` alone.
- **1647** waits for this ticket, and takes `new_id` out of the profile.

**Estimated size:** about 950 lines by `cargo xtask pr-size`: code 260
(`crew.rs`, the three `tickets` commands, `main.rs`'s wiring), tests 230,
CI 40, the watcher 90, docs 80 (the `crew-pin` skill, `tickets/README.md`,
`AGENTS.md`), the profile and version 20, and this ticket's own file about
230 when it moves to `done/`.

## Implementation steps

1. Read Shuyi Crew's `docs/shuyi-crew-ron.md` (the schema, and the
   footprint and conflicts JSON, version 1) and `CHANGELOG.md` at the
   release you pin, and the engine's `cargo xtask crew` (engine ADR-0232) as the model for the install and
   `--check`.
2. `shuyi-crew.version`.
3. `crates/xtask/src/crew.rs`: the version file's reader and its
   errors; `install(root, version)` with the cargo command built as
   arguments so a test checks it; and `check`. Wire `cargo xtask crew
   [--version | --check]` in `main.rs`, with its `--help` text.
4. The three `cargo xtask tickets` commands, beside the ticket reading in
   `crates/xtask/src/tickets.rs`, then `shuyi-crew.ron`.
5. CI's `crew` job and its cache; `crew` in `ci-result`'s `needs`.
6. `.github/workflows/crew-watch.yml` and the `crew-pin` label (made by
   the workflow if missing, as the `engine-pin` label is).
7. The `crew-pin` skill; `tickets/README.md`'s exceptions; `AGENTS.md`.
8. File a ticket for real footprints and conflicts only if it is wanted;
   otherwise say `none` in `Follow-ups:`.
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
      file reads the engine's `tools/crew/`, `Cargo.lock` or
      `crates/xtask/Cargo.toml` for `shuyi-crew`, and the engine-pin report and its check are
      unchanged.
- [ ] The root `Cargo.toml` and `Cargo.lock` name no Shuyi Crew package.
- [ ] CI's `crew` job runs the installed program's `items`, `footprint`
      and `conflicts` on the game's profile on this ticket's PR, and is in `ci-result`'s `needs`.
- [ ] `crew-watch.yml`, run by hand as a dry run on this ticket's PR
      branch, prints the newest release and what it would do with the
      `crew-pin` issue.
- [ ] zizmor (`--min-severity medium`, as CI runs it) has no findings on
      `ci.yml` and `crew-watch.yml`.
- [ ] `cargo xtask tickets ready` lists exactly the ready tickets by
      `tickets/README.md`'s rule, and `shuyi-crew items` prints the same
      ids.
- [ ] `shuyi-crew footprint <id>` and `shuyi-crew conflicts <id> <id>`
      accept the game's answers, and the pair is `together: false`.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system. (It
      changes none: development tooling.)
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crew.rs`): the version file read (good, missing, blank, a
  range or a leading `=`, each error naming the file); the install path
  for a version; `--check`'s comparison (installed, not installed,
  another version).
- Unit (`tickets ready`): an open blocker, a done one, an `engine#` one,
  an open ticket's `blocks`, a status other than `todo`, and no ready
  ticket at all (the fixed line, equal to the profile's `items_none`).
- Unit (`tickets footprint` and `conflicts`): the JSON's fields; an unknown
  id; three ids give three rows.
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
