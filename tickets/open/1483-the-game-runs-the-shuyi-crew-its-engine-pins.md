---
id: "1483"
title: "The game runs the Shuyi Crew its pinned engine pins: cargo xtask crew installs it, a profile of the game's commands, a CI job that runs it, and Crew pin moves reviewed in the engine-pin report"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1483 — The game runs the Shuyi Crew its engine pins

## Context

Shuyi Crew ([`ibasho-corp/shuyi-crew`](https://github.com/ibasho-corp/shuyi-crew),
public, MIT OR Apache-2.0) is Nick's orchestrator of coding sessions: it
reads a project's `shuyi-crew.ron` to learn which of the project's own
commands list its work, plan it and check it. The engine's decision of
2026-12-12 (`docs/decisions.md` in `ibasho-corp/shuyi-engine`, *Shuyi
Crew is required to develop the engine and the game, and optional to use
the engine*): developing the engine requires Shuyi Crew, and so does
developing Visions of Shuyi; using the engine never requires it.

**The engine pins Shuyi Crew, and the game takes the engine's.** engine#3772
(`tickets/open/3772-the-engine-pins-shuyi-crew.md` in the engine, engine
PR #917) gives the engine a `shuyi-crew.rev`, a
watcher Shuyi Crew's releases wake, a ledger and pin PRs titled `Crew
pin: <from 8 hex> → <to 8 hex>`, and says that projects pinning the
engine read that file, so its path and form stay stable. Nick, on
2026-12-12, on whether the game needs a pin of its own: "probably the
game will just use the ver of shuyi crew the pinned engine distributes..?
so why is game even needed to have a separate pinning ticket". So:

- **The game keeps no Shuyi Crew pin of its own.** Its Shuyi Crew is the
  commit named by `shuyi-crew.rev` in the engine, at the commit
  `shuyi-engine.rev` pins.
- **A Shuyi Crew change reaches the game only when the game moves its
  engine pin** (the `engine-pin` skill, ADR-0096). The engine's `Crew
  pin:` PRs the move passes are in the `engine-pin` report, and each gets
  a row and a decision in `docs/engine/pins.md`, as any engine PR that
  matters to the game does.
- **The pins lag on purpose** (Nick, 2026-12-12: "game on crew v1 engine
  on crew v50 crew on v100 at head"): the game's Shuyi Crew is as old as
  its engine pin, and no Shuyi Crew release waits for the game.
- **Each commit speaks only the schema it knows.** A game PR that changes
  the output of a command the game's Shuyi Crew reads must stay readable
  by that Shuyi Crew, or wait for an engine pin that brings one that
  reads it. No game command keeps an old schema version answerable.
- **The game keeps its own profile**, `shuyi-crew.ron`, for its own
  commands: Shuyi Crew knows no project, and the engine's profile names
  the engine's commands.

The model for the install is the engine's own: engine#3772's `cargo
xtask crew` installs the pinned `shuyi-crew` into `target/` with no Cargo
edge, so Shuyi Crew's dependencies never enter the lock. The game's
reads the revision one step further away. At the game's pin the model is
the engine's `shuyi-crew.rev` (`92715055`), its `shuyi-crew.ron`, and
`cargo xtask crew [--check]`, which installs into
`target/shuyi-crew/<rev>/` and whose `--check` reads cargo's
`.crates.toml`.

**engine#3772 first:** the file this ticket reads is 3772's, and the
game's engine pin must reach the commit that adds it (done by the pin
move of 2026-12-13, which passes engine PR #917).

**Either order with crew#0002** (Shuyi Crew reads `shuyi-crew.ron` and
runs its commands; not done when this was written). The CI job runs what
the game's Shuyi Crew offers. If 0002 isn't in it, the job installs the
program and runs `shuyi-crew --version` (or its nearest), so the install
and the cache are proved and the job grows with a later engine pin move.

## Nick input

None.

## Scope

**In:**
- **`cargo xtask crew`** (`crates/xtask/src/crew.rs`):
  - **finds the revision**: `shuyi-crew.rev` in the engine at the
    game's pin (`engine::parse_rev` on `shuyi-engine.rev`, then the same
    on the engine's file). With the local engine checkout that `cargo
    xtask engine` makes, `shuyi-engine/`, it reads `git show
    <pin>:shuyi-crew.rev` there (fetching the pin if the checkout lacks
    it), never the working tree, which may be ahead of the pin. Without
    the checkout (CI, or a clone that never ran `cargo xtask engine`), it
    asks GitHub for the file at the pin (`gh api -H "Accept:
    application/vnd.github.raw"
    repos/ibasho-corp/shuyi-engine/contents/shuyi-crew.rev?ref=<pin>`),
    as the `engine-status` job reads `shuyi-engine.rev`. It never makes
    the checkout itself: that also writes the build's `[patch]`.
  - **installs it** into `target/shuyi-crew/<rev>/` with `cargo install
    --locked --git https://github.com/ibasho-corp/shuyi-crew --rev <rev>
    --root target/shuyi-crew/<rev> shuyi-crew`, once per revision, and
    prints the program's path;
  - `cargo xtask crew --rev` prints only the revision (CI's cache key);
    `cargo xtask crew --check` exits 1, naming the revision, when its
    program isn't installed.
  - **No Cargo edge:** Shuyi Crew never enters the root `Cargo.toml` or
    `Cargo.lock`, so `cargo deny` never sees it and no build of the
    game, the web build or the Playdate build needs it. It is a
    development tool and never ships, so it gets no line in
    `THIRD_PARTY_ASSETS.md` (ADR-0013 covers what ships).
- **`shuyi-crew.ron`** at the root: the game's profile, in the schema of
  Shuyi Crew's `docs/shuyi-crew-ron.md` at the game's Shuyi Crew
  revision, naming the game's own commands: `new_id: Some("cargo xtask
  next-id ticket {block}")` and `checks: ["cargo xtask gates --fast"]`
  exist today. The game has no command today for the schema's `items`
  (the ready tickets, one a line, id first), `footprint` and `conflicts`
  (JSON). The session writes the profile with the commands the game has,
  files one game ticket for the ones it lacks (`write-ticket`; `items`
  from the rule in `tickets/README.md`, *Picking the next ticket*), and
  names it in `Follow-ups:`. Until it lands the CI job asks nothing of
  those three.
- **CI's `crew` job** in `.github/workflows/ci.yml`, on every PR and on
  `main`, never skipped by the `changes` filter (like `tickets`): `cargo
  xtask crew --rev` (with `GH_TOKEN`), `actions/cache` of
  `target/shuyi-crew/<rev>/` keyed on it, `cargo xtask crew`, then the
  program on the game's profile: what the game's Shuyi Crew offers
  (crew#0002's reading of the file and its commands, when it is there;
  above). Not the profile's `checks`, which CI already runs as its own
  jobs. It joins `ci-result`'s `needs`. Red here is the game's to fix:
  by the profile, by keeping a command's output readable, or by an
  engine pin move that brings a Shuyi Crew that reads it.
- **Crew pin moves in the engine-pin report** (`crates/engine-watch`):
  the report (`cargo xtask engine-pin --report`, and the `engine-pin`
  issue) lists each engine PR the move passes whose title starts `Crew
  pin:` under a section of its own, *Shuyi Crew*, whatever else it
  changed. `cargo xtask engine-pin --check` wants a row in the last
  ledger section for each such PR (asked of GitHub as it asks about the
  `Breaking:` PRs, ticket 1254), with a decision: `fixed: <what the game
  changed>` (its profile, a command's output) or `not for the game:
  <why>` (the commands the game offers didn't change, named). Older
  sections aren't asked about.
- **The `engine-pin` skill**: after moving the pin, `cargo xtask crew`
  and the `crew` job's commands, locally; and the *Shuyi Crew* rows.
  `docs/engine/pins.md`'s head gains the *Shuyi Crew* decision forms.
- **The words around it:** `AGENTS.md`'s *Environment* says that
  developing the game needs Shuyi Crew, the one the game's engine pin
  pins, and to run `cargo xtask crew` once per clone and after each
  engine pin move; its map gains a row for `shuyi-crew.ron`.

**Out (do not do):**
- A Shuyi Crew pin of the game's own: no `shuyi-crew.rev` in the game, no
  `crew-watch.yml`, no `docs/crew-pins.md`, no `crew-pin` issue or skill.
- A commit status from the game on a Shuyi Crew commit, and any token or
  environment for one.
- Anything in Shuyi Crew or the engine: crew#0006 (its
  `notify-dependents.yml` and `pinned-by`), crew#0005 (its release),
  engine#3772 (the engine's pin).
- The game's `items`, `footprint` and `conflicts` commands for the
  profile: the follow-up ticket above.
- Keeping an old schema version of a game command answerable for an
  older Shuyi Crew (*Context*).
- Running the game's sessions through Shuyi Crew, or any skill step
  besides the install and the pin review: Shuyi Crew's own tickets, and
  the game's tickets that follow them.
- A `cargo shuyi doctor` check of the install: `doctor` is the engine's.

**Estimated size:** about 750 lines by `cargo xtask pr-size`: code 250
(`crew.rs`, `main.rs`'s commands, the report's *Shuyi Crew* section and
its ledger check), tests 200, CI 40, docs 60 (the `engine-pin` skill,
`docs/engine/pins.md`'s head, `AGENTS.md`), the profile 20, and this
ticket's own file about 250 when it moves to `done/`.

## Implementation steps

1. Read engine#3772 at the game's engine pin (its `cargo xtask crew` is
   the model for the install), crew#0002 if it is done, and Shuyi Crew's
   `docs/shuyi-crew-ron.md` at the game's Shuyi Crew revision. (Moving
   the pin past 3772 was done by the pin move of 2026-12-13.)
2. `crates/xtask/src/crew.rs`: the revision's two readers (the checkout
   by `git show`, GitHub by `gh api`) behind one function that takes the
   root, `install(root, url, rev)` with the repository URL a parameter
   so a test passes a `file://` one, and `check`. Wire `cargo xtask crew
   [--rev | --check]` in `main.rs`, with its `--help` text.
3. `shuyi-crew.ron`.
4. CI's `crew` job and its cache; `crew` in `ci-result`'s `needs`.
5. `crates/engine-watch`: the *Shuyi Crew* section of the report and the
   ledger check of its rows; `docs/engine/pins.md`'s head.
6. The `engine-pin` skill; `AGENTS.md`.
7. File the follow-up ticket for the profile's missing commands.
8. The `run-gates` skill; zizmor on `ci.yml`.

## Acceptance criteria

- [ ] `cargo xtask crew --rev` prints the `shuyi-crew.rev` of the engine
      commit `shuyi-engine.rev` pins, both with `shuyi-engine/` checked
      out (its working tree moved past the pin) and without it.
- [ ] `cargo xtask crew` installs that revision into
      `target/shuyi-crew/<rev>/` and prints its path; a second run
      installs nothing; `--check` fails when the revision isn't
      installed.
- [ ] The root `Cargo.toml` and `Cargo.lock` name no Shuyi Crew package,
      and the game has no `shuyi-crew.rev` of its own.
- [ ] CI's `crew` job runs the installed program on the game's profile on
      this ticket's PR, and is in `ci-result`'s `needs`.
- [ ] `cargo xtask engine-pin --report` lists an engine PR titled `Crew
      pin: …` under *Shuyi Crew*, and `--check` fails a last ledger
      section without its row, and one whose row has no decision (tests
      with fed PRs).
- [ ] zizmor (`--min-severity medium`, as CI runs it) has no findings on
      `ci.yml`.
- [ ] The follow-up ticket for `items`, `footprint` and `conflicts` is
      in `tickets/open/` and named in `Follow-ups:`.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system. (It
      changes none: development tooling.)
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crew.rs`): the revision from a checkout whose working tree is
  past the pin (a local repository made in the test); the install path
  for a revision; `--check`'s comparison (installed, not installed); a
  bad `shuyi-crew.rev` in the engine (named in the error).
- Unit (`engine-watch`): a `Crew pin:` PR sorted under *Shuyi Crew*; the
  ledger check with its row, without it, and with a row and no decision.
- Integration: `cargo xtask crew`'s install against a local bare
  repository holding a tiny binary crate named `shuyi-crew`, through a
  `file://` URL, so the test needs no network; a second install is a
  no-op.
- The GitHub path of the revision's reader is proved by the CI job on
  the PR (no network in the tests). Nothing of the game's rules or
  screens changes, so no snapshot.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A criterion that wasn't
done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not
done: dropped, <why>)`. Nothing for the playtest: CI and tooling only.)*
