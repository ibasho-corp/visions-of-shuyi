---
id: "1483"
title: "The game pins a Shuyi Crew revision as the engine does: a pin file, a CI job that runs it, a watcher Shuyi Crew's releases wake, a ledger of pin moves, and a green status back on the pinned commit"
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: setup
completed:
---

# 1483 — The game pins Shuyi Crew

## Context

Shuyi Crew ([`ibasho-corp/shuyi-crew`](https://github.com/ibasho-corp/shuyi-crew),
public, MIT OR Apache-2.0) is Nick's orchestrator of coding sessions: it
reads a project's `shuyi-crew.ron` to learn which of the project's own
commands list its work, plan it and check it. The engine's decision of
2026-12-12 (`docs/decisions.md` in `ibasho-corp/shuyi-engine`, *Shuyi
Crew is required to develop the engine and the game, and optional to use
the engine*) makes it part of how the game is developed:

- **Developing the engine requires Shuyi Crew, and so does developing
  Visions of Shuyi**, at a version each pins, as the game pins the
  engine.
- **Using the engine never requires it**: nothing a game gets from the
  engine depends on it. The game's players never see it, and nothing in
  the game's build does.
- A new release reaches a project as a pin PR the project's CI checks,
  never as Shuyi Crew's `main`.

Three pieces make the pins. Two are written:

- **engine#3772** (`tickets/open/3772-the-engine-pins-shuyi-crew.md` in
  the engine, in engine PR #894 when this was written): the engine pins
  Shuyi Crew.
- **crew#0006** (`tickets/open/0006-releases-reach-the-engine-and-the-game.md`
  in Shuyi Crew, its PR #3): a Shuyi Crew release wakes the dependents'
  watchers with its own dispatch token, and `shuyi-crew pinned-by`
  reports, per project, the newest Shuyi Crew release it is green on
  (the engine's `shuyi-engine` status, and the game's `visions-of-shuyi`
  once the game pins it) and how far behind the head that is. It reports
  only; it fails nothing.
- **This ticket**, the third: the game pins Shuyi Crew.

**The pins lag on purpose** (Nick, 2026-12-12: "game on crew v1 engine
on crew v50 crew on v100 at head"). The game may sit many Shuyi Crew
releases behind its head, and behind the engine's pin too, and moves its
pin when it chooses. So:

- the game's `visions-of-shuyi` status on its pinned Shuyi Crew commit is
  **a record, not a gate**: no Shuyi Crew release waits for the game to
  pin it or to be green at it;
- the `crew-pin` issue may list many Shuyi Crew releases, and is a
  reminder, not a deadline;
- **each commit speaks only the schema it knows**, paired with the Shuyi
  Crew it pins, and CI runs the two together: the `crew` job is what
  catches a game change that breaks what the pinned Shuyi Crew reads.
  Such a game PR moves the game's Shuyi Crew pin, in that same PR, to a
  Shuyi Crew commit that reads the new output (Shuyi Crew lands that
  first). No game command keeps an old schema version answerable for an
  older Shuyi Crew.

The model is the game's own pin of the engine, turned around:

- **a pin file**, `shuyi-engine.rev`, and `cargo xtask engine`, which
  checks the engine out at it (`crates/xtask/src/engine.rs`);
- **a watcher**, `.github/workflows/engine-watch.yml`, hourly and started
  by the engine's `notify-dependents.yml` with `-f engine_sha=<sha>`,
  that keeps one `engine-pin` issue (ADR-0096);
- **a ledger**, `docs/engine/pins.md`, one section per pin move with a
  decision per engine PR, held by `cargo xtask engine-pin --check` in
  CI's `tickets` job;
- **a green status back** (ticket 1426): CI's `engine-status` job on
  `main` sets a `visions-of-shuyi` commit status on the engine commit the
  game pins, with `ENGINE_STATUS_TOKEN` in the `engine-status`
  environment that only `main` may use.

Two rules of GitHub shape it, as they shaped the engine's pin. A
workflow's own `GITHUB_TOKEN` reaches only its own repository, so Shuyi
Crew wakes the game's watcher with a token of its own (crew#0006), and
the game tells Shuyi Crew it is green with a token of the game's (this
ticket). A pull request opened by a workflow's `GITHUB_TOKEN` starts no
CI, so the watcher files an issue and a session moves the pin, as with
`engine-pin`.

Before Shuyi Crew's first release (crew#0005) the pin is a commit of its
`main`; after, a release's tagged commit.

**Either order with engine#3772.** If it is done, copy its pieces
(`cargo xtask crew`, the ledger's reader, `crew-watch.yml`, the status
job) and change only the names (the status's context, the profile's
commands, the game's paths), so the two pins read alike. If it isn't,
build them from this ticket; the engine's session copies the game's.
The game's `blocked_by` doesn't name it: this ticket needs nothing it
builds, and `engine#NNNN` in `blocked_by` also waits for the game's
engine pin to pass it, which is irrelevant here.

**Either order with crew#0002** (Shuyi Crew reads `shuyi-crew.ron` and
runs its commands; not done when this was written). The CI job runs what
the pinned revision offers. If 0002 isn't in the pin, the job installs
the program and runs `shuyi-crew --version` (or its nearest), so the
install and the cache are proved and the job grows with the next pin
move.

**Either order with crew#0006.** Until it is done, nothing but the
hourly schedule starts the watcher, and nothing reads the game's status
(`pinned-by` is crew#0006's). Neither stops this ticket.

## Nick input

**Setup** (Nick's own clicks; an agent never makes a token or changes a
setting). The session writes these steps in its PR body, checked against
GitHub's pages on the day, and checks the result read-only after:

1. At `https://github.com/settings/personal-access-tokens/new`, make a
   fine-grained token: *Token name* `visions-of-shuyi crew-status`;
   *Resource owner* `ibasho-corp`; *Expiration* a year; *Repository
   access*: *Only select repositories*, `ibasho-corp/shuyi-crew` alone;
   *Repository permissions*: *Commit statuses*: *Read and write*, and
   nothing else (GitHub adds *Metadata: Read-only* by itself). *Generate
   token*, and copy it.
2. At `https://github.com/ibasho-corp/visions-of-shuyi/settings/environments`,
   *New environment*, name `crew-status`, *Configure environment*. Under
   *Deployment branches and tags*, pick *Selected branches and tags*,
   *Add deployment branch or tag rule*, *Ref type* Branch, name pattern
   `main`, *Add rule*. Under *Environment secrets*, *Add environment
   secret*: name `CREW_STATUS_TOKEN`, value the token, *Add secret*.
3. At `https://github.com/ibasho-corp/shuyi-crew/settings/variables/actions`,
   the repository variable `DEPENDENT_WORKFLOWS` (crew#0006's setup):
   check it has the line `ibasho-corp/visions-of-shuyi crew-watch.yml`,
   and if not, *Edit*, add it on a line of its own, *Update variable*.
   If crew#0006 isn't done yet and the variable doesn't exist, skip this
   step: crew#0006's own setup lists the line. Its token,
   `DEPENDENTS_DISPATCH_TOKEN`, already reaches this repository
   (crew#0006's setup, step 1), so nothing more is needed here.
4. Before the token expires, make a new one the same way and replace the
   secret.

Until the secret exists, the status job prints a notice and passes, as
`engine-status` does without its token. After Nick says done, the
session checks, read-only, and pastes in the completion notes:
`gh api repos/ibasho-corp/visions-of-shuyi/environments/crew-status`,
its `deployment-branch-policies` and its `secrets` (names only), as 1426
did.

## Scope

**In:**
- **`shuyi-crew.rev`** at the root: one full commit of
  `ibasho-corp/shuyi-crew` and a newline. `engine::parse_rev`'s rules
  (40 lower-case hex) apply; reuse it.
- **`cargo xtask crew`** (`crates/xtask/src/crew.rs`): installs the
  pinned `shuyi-crew` into `target/shuyi-crew/<rev>/` with `cargo install
  --locked --git https://github.com/ibasho-corp/shuyi-crew --rev <rev>
  --root target/shuyi-crew/<rev> shuyi-crew`, once per revision, and
  prints the program's path. `cargo xtask crew --check` exits 1, naming
  the pin, when that path doesn't exist. **No Cargo edge:** Shuyi Crew
  never enters the root `Cargo.toml` or `Cargo.lock`, so `cargo deny`
  never sees it and no build of the game, the web build or the Playdate
  build needs it. It is a development tool and never ships, so it gets
  no line in `THIRD_PARTY_ASSETS.md` (ADR-0013 covers what ships).
- **`shuyi-crew.ron`** at the root: the game's profile, in the schema of
  Shuyi Crew's `docs/shuyi-crew-ron.md` at the pinned revision, naming
  the game's own commands: `new_id: Some("cargo xtask next-id ticket
  {block}")` and `checks: ["cargo xtask gates --fast"]` exist today. The
  game has no command today for the schema's `items` (the ready tickets,
  one a line, id first), `footprint` and `conflicts` (JSON). The session
  writes the profile with the commands the game has, files one game
  ticket for the ones it lacks (`write-ticket`; `items` from the rule in
  `tickets/README.md`, *Picking the next ticket*), and names it in
  `Follow-ups:`. Until it lands the CI job asks nothing of those three.
- **CI's `crew` job** in `.github/workflows/ci.yml`, on every PR and on
  `main`, never skipped by the `changes` filter (like `tickets`):
  restores `target/shuyi-crew/<rev>/` from `actions/cache`, keyed on the
  pin, runs `cargo xtask crew`, then runs the program on the game's
  profile: what the pinned revision offers (crew#0002's reading of the
  file and its commands, when it is there; above). Not the profile's
  `checks`, which CI already runs as its own jobs. It joins
  `ci-result`'s `needs`. Red here is the game's to fix, by moving the pin
  or the profile. Since the pin lags on purpose, this job is what catches
  a game PR that changes a command's output the pinned Shuyi Crew reads:
  that PR moves `shuyi-crew.rev`, in the same PR, to a Shuyi Crew commit
  that reads the new output, and adds the ledger's section for the move
  (*Context*, *The pins lag on purpose*).
- **`crew-pin --check`**: `cargo xtask crew-pin --check`, a step of CI's
  `tickets` job after *Check the engine's pin*, fails when
  `docs/crew-pins.md`'s last section's `to` isn't the pin in
  `shuyi-crew.rev`, when a row has no decision, or when an `adopt → NNNN`
  names no ticket in `tickets/open/` or `tickets/done/`. It reads only
  files: no network.
- **The ledger**, `docs/crew-pins.md`: a head saying how a pin moves (the
  `crew-pin` skill, below), then one section per pin move, newest last,
  a baseline section first (`## YYYY-MM-DD: baseline → <8 hex>`).
  A section is headed `## YYYY-MM-DD: <from 8 hex> → <to 8 hex> (N Shuyi
  Crew PRs), #<game PR>`, with a table of the Shuyi Crew PRs the move
  passed (`| Shuyi Crew PR | What | Decision |`), each with a decision:
  `fixed: <what the game changed>`, `adopt → NNNN` (a game ticket that
  takes it up), or `nothing for the game: <why>`.
- **The watcher**, `.github/workflows/crew-watch.yml`, after
  `engine-watch.yml`'s form with no Rust: hourly (off the hour; the
  backstop) and by `workflow_dispatch` with a `crew_sha` input, which
  Shuyi Crew's `notify-dependents.yml` sends (crew#0006), and a
  `dry_run` input (default true) for a run from the Actions tab without
  `crew_sha`. `permissions: {}` at the top; the job has `contents: read`
  and `issues: write`, and uses `GITHUB_TOKEN` alone (Shuyi Crew is
  public). It compares Shuyi Crew's newest release, or its `main` before
  the first release, with the pin, through `gh api
  repos/ibasho-corp/shuyi-crew/compare/<pin>...<target>`, and keeps
  exactly one open issue labelled `crew-pin` (creating the label if it
  is missing), titled `Crew pin: <pin 8 hex> → <target 8 hex>` and
  listing the Shuyi Crew releases and PRs between them (it may list many:
  the pin lags on purpose, and the game moves it when it chooses); it
  edits that issue when the target moves, and closes it when the pin
  reaches the target. Everything
  goes in through `env`, never interpolated into a script; actions pinned
  by hash; `concurrency: crew-watch`.
- **The pin PR's form**: worked from the `crew-pin` issue on a branch
  `crew-pin/<8 hex>`, titled `Crew pin: <from 8 hex> → <to 8 hex> (N
  Shuyi Crew PRs)`, changing `shuyi-crew.rev`, `shuyi-crew.ron` when the
  schema moved, a new section of `docs/crew-pins.md`, and the code a
  `fixed:` row names. It has no ticket file, as an `engine-pin` PR
  hasn't: the issue is its ticket. `ticket-lint --pr-branch` already
  passes a branch with no ticket id; check that it passes
  `crew-pin/1234abcd`, and add a test that says so. The other way a pin
  moves is inside a ticket's PR whose change to a command's output needs
  a newer Shuyi Crew (the `crew` job above): that PR's ledger section
  names it, and closes the issue if the pin reaches its target.
- **A short `crew-pin` skill**, `.claude/skills/crew-pin/SKILL.md`, after
  the `engine-pin` skill's form but far shorter: read the issue, move
  `shuyi-crew.rev` to the target, `cargo xtask crew`, run the `crew`
  job's commands locally, update the profile if the schema changed,
  write the ledger's section, `cargo xtask crew-pin --check`, the
  `run-gates` skill, the PR (closing the issue). It says the pin lags on
  purpose, so a session moves it only when the issue's work is picked, and
  that a ticket whose command output changes moves it in its own PR. Its
  Codex loader is
  written by `pwsh -File scripts/sync-agent-skills.ps1`.
- **The green status back**, a job `crew-status` of
  `.github/workflows/ci.yml`, next to `engine-status` and copied from it:
  after `ci-result`, `if: always() && github.event_name == 'push' &&
  github.ref == 'refs/heads/main'`, `environment: crew-status`,
  `permissions: {}`, no checkout. It reads `shuyi-crew.rev` at
  `github.sha` with `gh api`, and sets a commit status on
  `ibasho-corp/shuyi-crew` at that commit with `CREW_STATUS_TOKEN`:
  `context: visions-of-shuyi` (the context crew#0006's `pinned-by`
  reads; a comment says so and links crew#0006, and that the status is a
  record of which Shuyi Crew commit the game is green on, never a gate on
  a Shuyi Crew release), `state` `success` when
  `ci-result` passed and `failure` otherwise, `target_url` the run's
  URL, `description` `visions-of-shuyi <12 hex> on main is green at this
  pin` (or `red (ci-result: <result>)`). With no token, a `::notice::`
  and exit 0; a pin it can't read or a status call that fails, a
  `::warning::` naming this ticket's setup and exit 0, never a red
  `main`.
- **The words around it:**
  - `AGENTS.md`: rule 1's exceptions gain a GitHub issue labelled
    `crew-pin`, worked with the `crew-pin` skill; the skills row gains
    `crew-pin`; the map gains rows for `shuyi-crew.rev`, `shuyi-crew.ron`
    and `docs/crew-pins.md`; *Environment* says that developing the game
    needs Shuyi Crew at the pin, and to run `cargo xtask crew` once per
    clone and after each pin move.
  - `tickets/README.md`: *The two exceptions* becomes three, with
    `crew-pin`.
  - The `engine-status` job's comment and 1426 stay as they are.

**Out (do not do):**
- Anything in Shuyi Crew or the engine: crew#0006 (its
  `notify-dependents.yml`, and `pinned-by`'s report of the
  `visions-of-shuyi` status), crew#0005 (its release), engine#3772 (the
  engine's pin).
- Keeping an old schema version of a game command answerable for an
  older Shuyi Crew: each commit speaks only the schema it knows, and the
  pin moves with the change (*Context*).
- Moving the pin to Shuyi Crew's head as a rule: it lags on purpose.
- The game's `items`, `footprint` and `conflicts` commands for the
  profile: the follow-up ticket above.
- Running the game's sessions through Shuyi Crew, or any skill step
  besides the pin's procedure: Shuyi Crew's own tickets, and the game's
  tickets that follow them.
- A `cargo shuyi doctor` check of the install: `doctor` is the engine's.
- A pin PR opened by the watcher itself: it would start no CI.
- The `pr-size` exemption of `engine-pin/` and `sonar/` branches: a pin
  move of Shuyi Crew is small.
- A status from a PR's run, or on any commit but the pinned one.

**Estimated size:** about 1,300 lines by `cargo xtask pr-size`: code 300
(`crew.rs` with the ledger's reader, `main.rs`'s two commands), tests 250,
workflows 200 (`crew-watch.yml` about 130, the two CI jobs about 70), docs
250 (the ledger's head, the skill, `AGENTS.md`, `tickets/README.md`), and
this ticket's own file about 300 when it moves to `done/`.

**Split:** past 2,000 lines, the green status back and its setup go to a
new ticket, `blocked_by` this one.

## Implementation steps

1. Read engine#3772 and, if it is done, its PR; read crew#0006 and
   Shuyi Crew's `docs/shuyi-crew-ron.md` at its `main`. Note which
   pieces you copy.
2. `shuyi-crew.rev` at Shuyi Crew's newest release, or its `main`'s head
   before the first; `docs/crew-pins.md` with its head and the baseline
   section; `shuyi-crew.ron`.
3. `crates/xtask/src/crew.rs`: the pin's reader (through
   `engine::parse_rev`), the install path, `install(root, url, rev)` with
   the repository URL a parameter so a test passes a `file://` one, the
   ledger's reader and its `check`. Wire `cargo xtask crew [--check]` and
   `cargo xtask crew-pin --check` in `main.rs`, with their `--help` text.
4. Tests (below).
5. CI: the `crew` job and its cache, `crew-pin --check` in `tickets`,
   `crew` in `ci-result`'s `needs`.
6. `crew-watch.yml`. After the merge, one run from the Actions tab with
   `dry_run` off, and one more: the first files the `crew-pin` issue (or
   finds nothing to do, at the pin), the second edits or leaves it. Link
   both runs in the completion notes.
7. The `crew-status` job; Nick's setup (*Nick input*) in the PR body,
   checked against GitHub's pages on the day.
8. The `crew-pin` skill and its loader; `AGENTS.md`; `tickets/README.md`.
9. File the follow-up ticket for the profile's missing commands.
10. The `run-gates` skill; zizmor on the changed and new workflows.

## Acceptance criteria

- [ ] `cargo xtask crew` installs the pinned program into
      `target/shuyi-crew/<rev>/` and prints its path; a second run
      installs nothing; `cargo xtask crew --check` fails after
      `shuyi-crew.rev` moves to a revision not installed.
- [ ] The root `Cargo.toml` and `Cargo.lock` name no Shuyi Crew package.
- [ ] CI's `crew` job runs the pinned program on the game's profile on
      this ticket's PR, and is in `ci-result`'s `needs`.
- [ ] `cargo xtask crew-pin --check` passes on the baseline ledger and
      fails on a last `to` that isn't the pin, a row with no decision,
      and an `adopt → NNNN` with no such ticket.
- [ ] A run of `crew-watch.yml` with `dry_run` off keeps exactly one
      open `crew-pin` issue, and a second run edits it rather than
      filing another (both runs linked in the completion notes; or, if
      the pin is already Shuyi Crew's target, both runs say so and file
      nothing).
- [ ] `cargo xtask ticket-lint --pr-branch crew-pin/1234abcd` passes
      with no ticket file, by a test.
- [ ] After the merge, with the secret set, the pinned Shuyi Crew commit
      carries a `visions-of-shuyi` status (`gh api
      repos/ibasho-corp/shuyi-crew/commits/<pin>/statuses`, read-only,
      in the completion notes); without the secret, the job passes with
      a notice.
- [ ] zizmor (`--min-severity medium`, as CI runs it) has no findings on
      `ci.yml` and `crew-watch.yml`.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes with the
      `crew-pin` skill.
- [ ] The follow-up ticket for `items`, `footprint` and `conflicts` is
      in `tickets/open/` and named in `Follow-ups:`.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system. (It
      changes none: development tooling.)
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crew.rs`): the pin file's reader (good, short, upper-case, no
  newline); the install path for a revision; `crew --check`'s comparison
  (installed, not installed); the ledger's reader (the baseline alone, a
  good section, a stale `to`, a row with no decision, an `adopt → NNNN`
  with no ticket, no section at all).
- Unit (`tickets.rs`): `check_pr_branch` passes `crew-pin/1234abcd`.
- Integration: `cargo xtask crew`'s install against a local bare
  repository holding a tiny binary crate named `shuyi-crew`, through a
  `file://` URL, so the test needs no network; a second install is a
  no-op.
- The watcher and the status: one run each by hand after the merge, in
  the completion notes. Nothing of the game's rules or screens changes,
  so no snapshot.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A criterion that wasn't
done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not
done: dropped, <why>)`. Nothing for the playtest: CI and tooling only.)*
