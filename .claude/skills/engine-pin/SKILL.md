---
name: engine-pin
description: Use when pointed at a GitHub issue labelled engine-pin, asked to move or bump the engine pin, or when a ticket moves the pin itself (engine-change §3.6 and §7). Covers moving the game's Shuyi Engine pin to a newer release, or to the engine's main with a patch, and reviewing what the engine PRs it passes give the game. Not for making an engine change (engine-change).
metadata:
  version: "1.0"
---

# Move the engine pin

One `engine-pin` GitHub issue is one PR. The issue body **is** the ticket:
the second exception to "work one ticket at a time from `tickets/open/`"
(`AGENTS.md` hard rule 1,
ADR-0096),
like a `sonar` issue. There is no ticket file to write or move.
`.github/workflows/engine-watch.yml` files the issue and keeps it up to
date as the engine's `main` moves and its releases come out.

**The pin is a release** (`=0.2.0` from crates.io), or, between two
releases, **a commit** of the engine's `main` through a committed patch
(ADR-0148). A move goes to the newer release when there is one. It goes to
`main` only when no release holds what makes it due: an engine PR that
breaks the API (fix it now, while its author remembers) or one that
unblocks a game ticket. The next release then ends the patch, in a move of
its own.

**Model:** `opus-5.5 / gpt-6.1-sol`, effort `medium` (`tickets/README.md`).

`work-ticket` still governs everything this skill doesn't change: gates,
never weakening a gate, one PR, then stop. The PR stays **mechanical**:
the pin, the break fixes, the ledger section, the tickets. Adopting an
engine piece is ordinary ticket work, never done in the pin PR, and a
review that needs a design call goes to a ticket (`write-ticket`; the
`ask-nick` skill when it is Nick's), never decided here.

A game ticket that moves the pin itself (`engine-change` §3.6 and §7)
does steps 4 to 7 for the engine PRs its move passes, in its own PR.

A pin move that lands on `main` reports to the engine on its own: CI's
`engine-status` job sets a `visions-of-shuyi` status on the pinned engine
commit, or on the release's (ticket 1426).

**An engine release waits for a green report on its commit** (engine#3551),
which the game can't give from its own `main` while it builds on the last
release. Ask for one, once the commit is on the engine's `main`:

```bash
gh workflow run engine-report.yml -f commit=<the engine's full commit>
```

It runs the game's CI on that commit, commits nothing, and sets the status
green or red. A red one is told, not hidden: read the run, then move the
game onto that commit with this skill, whose PR fixes the break and reports
green when it lands.

## Steps

1. **Read the issue** (`gh issue view <n>`): the four sections, why the
   move is due, the adoption tickets still open (each once, with its age;
   one marked **idle** has had its engine piece in the pin more than 5
   days: name it in the PR body so it gets picked up, the pin PR doesn't
   do it), and the workarounds the pin ends.

2. **Re-run the report.** The engine may have moved since the issue was
   written, so move to the newest:

   ```bash
   git switch main && git pull --ff-only
   cargo xtask engine-pin --report
   ```

   Work from this report, not the issue's. Its last part names what to
   move to: a release's version, or `main`'s commit. Then, still on `main` (the call sites are searched in the code as it
   is, so this runs before the pin moves), read the engine's change feed
   up to there and keep the answer beside the report:

   ```bash
   cargo shuyi changes --to <version, or main's full commit> --json > target/changes.json
   cargo shuyi changes --to <version, or main's full commit>
   ```

   It exits 1 whenever something is new (`ok: false`, no `error`): that
   is the answer, not a failure. Each entry has its PRs, `Breaking:` and
   `Behaviour:` lines and migrations, each migration with the places the
   game holds its `find` strings (ticket 1446). An entry marked
   `Partial` straddles the old pin, so some of it is already in.

   For a commit, the feed is published after the engine's `main` moves, so it can end
   a few commits before the `main` the report pins (the move of
   2026-12-14, `c9b95f1a → 5307ffc5`: the feed ended two PRs short).
   Three answers say so, each with nothing listed:

   - **`SH3022`**: `main`'s commit is past the feed's end (its message
     names the feed's newest commit and date). Run both `changes`
     commands again **without `--to`**: they read to the feed's end,
     which the answer's first limit names (`the feed ends at <12
     digits>, <day>`). Keep that answer. The engine PRs between the
     feed's end and `main` have no entry: read them from the report's
     rows and each PR's body (`gh pr view <n> --repo
     ibasho-corp/shuyi-engine`), and their `Breaking:` and `Behaviour:`
     lines there. The PR body names the feed's end and those PRs. Still
     pin `main`: never wait for the feed, never pin the feed's end.
   - **`SH3023`**: GitHub didn't answer, so the commit couldn't be
     placed. Its help says which failure: a 404 is a wrong sha (copy
     all 40 digits from the report again); a 403, 429 or no network is
     the harness (AGENTS.md rule 12): run it once more with
     `GITHUB_TOKEN` set (`gh auth token`), then read without `--to` as
     for `SH3022` and put a `Harness problems:` line in the PR body.
   - **`SH0001`** (`no commit of the feed`, after GitHub placed it):
     the commit isn't on the engine's `main`. Pin only `main`'s commit
     from the report; re-run step 2.

3. **Branch, pin, build.** The branch is `engine-pin/<version>`, or
   `engine-pin/<8 hex>` with the first eight of the commit:

   ```bash
   git switch -c engine-pin/<version or 8 hex>
   cargo xtask engine --off
   cargo xtask engine-pin <version, or main's full commit>
   cargo xtask skill-pack
   pwsh -File scripts/sync-agent-skills.ps1
   ```

   `engine-pin` writes `Cargo.toml` and `Cargo.lock`, and for a commit the
   patch at the end of `Cargo.toml` and `shuyi-engine.rev`; a version takes
   those two away. Never edit them by hand.

   `skill-pack` builds with the new pin and copies its skill pack into
   `.claude/skills/shuyi-*` (ADR-0097); commit what it changes. When a
   pack skill this game folds into its own changed (`shuyi-input` under
   `keyboard-input`, `shuyi-gates` under `run-gates`), take out of the
   game's skill any rule the pack's now states.

   Fix every *Breaking* row **on the game side, with behaviour
   unchanged**: the row's `Breaking:` lines say what changed (a type
   moved onto `new`, a field added). Start from step 2's `changes`
   answer: each migration's call sites, its code before and after. They
   are a start, not the list: a `find` string matches text, so it names
   unrelated code (2503's `Plan {` found `AttackPlan`) and misses a site
   written another way (2140's `Step::Directive(_) =>` found 2 of the 6
   walks that needed an `IfTest` arm), and a migration with no `find`
   says "Call sites: none in this game" whatever the game holds (3520).
   So run the gates (`run-gates`) and, before the pin PR opens, a build
   with `--all-features` (at least `-p trpg-content --features
   private-assets --tests`): the compiler and tests find the rest. A row's
   `Behaviour:` lines (engine ADR-0108) are changes the game sees without a break: a
   loosened or tightened check, a default, an error text, a label, an
   order or a timing. Take them from the `changes` answer, which lists
   them by entry with their ticket and crate. For each, search the game's
   code, tests and ADRs for the rule it touches (a line that names the
   game's own file or text, as 2140's did `presence.rs`, starts there),
   and keep the game's rule on the game side or take
   the engine's on purpose (the engine's 2350 loosened `.dlg` text, and
   the game kept ADR-0045 with `AsciiDlg`). Its ledger row's `fixed:` says
   which, and names the search when nothing changes. A snapshot that
   changes needs its engine PR named in the PR body as the reason. Then
   `cargo shuyi mcp --ready` (the MCP server builds on the new engine).
   A break that can't be fixed on the game side needs an engine change:
   file the engine ticket (`engine-change`, "ticket and follow-up") and
   say so in the PR; if the game can't build without it, pin the commit
   before the breaking PR instead and say why.

4. **The review of gains**, one decision per *New for games* row. A PR
   that breaks the API and adds to it is in both *Breaking* and *New for
   games*, and gets both decisions. Ask first:
   **what does this let the game do, check or delete?** Name the game's
   files or system that would use it (saves, the Playdate build, the bots
   and playtest, tools and CI, screens).

   Then two questions decide between a new ticket and changing an open one:
   - Does the game already have code doing this job? Search `crates/`,
     the rows of `docs/engine/friction.md` for that area, and
     `docs/engine/boundary.md`. For the engine's side (what the new
     piece is called, how a game uses it), run `cargo shuyi docs <the
     piece>` before reading the engine's source.
   - Does an open ticket plan to write code for it?
     `grep -rln "<the piece's name or job>" tickets/open`.

   Read each *Nothing for the game* title too. A PR that changes behavior
   or adds a suite or check in a crate the game links (storage, saves, the
   renderer, input, the tools) gets a row with a decision even when it's
   labeled `api: none`.

   Then record exactly one of:
   - **`adopt → NNNN`**: a game ticket (`write-ticket`) that puts the
     engine's piece to use, and when the game has its own copy deletes it,
     stating the lines it expects to remove; or an open ticket `NNNN` whose
     text you change to use the engine's piece instead of writing its own.
     Examples: the engine ships threat areas and `crates/bots` computes its
     own danger map → a ticket that switches the bots to the engine's and
     deletes theirs, "about 120 lines removed". With nothing to replace:
     #152's stamped records → the bots' records get stamps (1195); #153's
     power-cut suite → the Playdate's storage runs it (1196).
   - **`not for the game: <why>`**: one line, a reason the game *can't* use
     it: a part of the engine it doesn't use, or a platform it doesn't ship
     on. Example: #95, "the game has no modules". "Nothing to replace" and
     "tooling it gets at the pin" are not reasons. When it's unclear, write
     the ticket: a ticket costs little and a missed gain costs a lot.

   On a row with both decisions, write `fixed: …; adopt → NNNN` or `fixed:
   …; not for the game: …`.

   When adopting needs an engine change first (the engine's piece almost
   fits), file the engine ticket in the engine's repository (its
   `write-ticket`, and the game's `engine-change`, "ticket and
   follow-up"), block the adoption ticket on it (`blocked_by:
   ["engine#MMMM"]`), and write `adopt → NNNN (after engine#MMMM)`.

5. **Unblocks.** Those game tickets are now ready; the pin PR does nothing
   else for them. In each one whose text says its first step moves the
   pin, strike that step ("done by the pin move of YYYY-MM-DD").

   **Workarounds the pin ends.** Each `engine-friction: engine#NNNN`
   marker the report lists names an engine ticket this move passes: the
   workaround under it can go. The pin PR removes it when that is a
   mechanical change (the engine's piece used in its place, behaviour
   unchanged); otherwise the ledger row of that engine PR names the game
   ticket that does (an open one, or a new one from `write-ticket`). An
   open PR the report lists as adding a marker is building a workaround
   for something the pin has or is about to have: name it in the pin PR's
   body with the engine PR that ends it (the 0.08 s-per-character wait of #563 shipped on top of
   a pin that already had engine 2255's end-of-clip report).

6. **The ledger section**, appended to `docs/engine/pins.md` (its header
   says the form; each side of the arrow is a version or 8 hex digits):

   ```markdown
   ## 2026-10-26: 0.1.0 → 6e7f71fd (27 engine PRs), #430

   | Engine PR | Ticket | What | Decision |
   | --- | --- | --- | --- |
   | #88 | 2013 | Public types moved onto constructors | fixed: `Window::new` and `AppConfig::new` in `crates/app` |
   | #102 | 2131 | Threat areas in the tactics kit | unblocks 1180 |
   | #78 | 2511 | Engine defaults, a prelude, `run_game` | adopt → 1191 |
   | #152 | 2111 | Stamped records and saves | fixed: nothing to change; adopt → 1195 |
   | #93 | 2358 | Modules join a running game | not for the game: the game has no modules |

   Nothing for the game: 12 PRs (#75, #79, …)
   ```

   A row for every *Breaking*, *Unblocks* and *New for games* PR (a PR in
   *Breaking* for its `Behaviour:` lines alone included); the game PR's
   number once it exists.

7. **Check:** `cargo xtask engine-pin --check` (the ledger's last
   section is the pin, every row has a decision, every `adopt → NNNN`
   names a ticket, a *Breaking* row that also adds has both decisions,
   every engine PR the move passed with a `Breaking:` or `Behaviour:` line
   has a row; it asks GitHub about the last section's `fixed:`-only rows
   and the PRs without a row), `cargo xtask skill-pack --check` and `cargo xtask
   ticket-lint`.

8. **Commit and PR.** Commit as `Engine pin: <old> → <new>`, each a
   version or 8 hex digits. The PR
   is titled `Engine pin: <old> → <new> (N engine PRs)`, and its body
   has `Closes #<issue>`, the ledger section, the tickets written or
   changed, and an `Engine friction:` line ("none: no game code" when the
   fixes are only call sites), and a `Harness problems:` line when there
   is one (`AGENTS.md` rule 12; step 3's `mcp --ready` failing is one).
   No bare `@word` (`AGENTS.md`): engine PR
   titles can have them, so put them in backticks. Then stop.

## Rules that trip agents up here

- **Pin a release or the engine's `main`**, never a branch commit;
  `--report` names which. `engine-pin` refuses a commit that isn't on
  `main`.
- **Two pin moves open at once:** the second rebases on `main` once the
  first merges, runs the report and pins again, and extends its section
  to cover the PRs since the first's pin.
- **Don't edit the issue body.** The watcher rewrites it; the PR closes
  it.
- **The ledger is the review.** A PR without its section fails CI
  (`engine-pin --check`), whether an issue or a ticket moved the pin.
