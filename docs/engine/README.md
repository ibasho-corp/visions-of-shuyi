# The engine: Shuyi Engine

Nick, 2026-10-14: split an open-source, general 2D engine out of this
codebase; the game stays paid and is built on it. He chose plan B and
the name **Shuyi Engine**, and the engine has its own public repository
under MIT OR Apache-2.0: [`ibasho-corp/shuyi-engine`](https://github.com/ibasho-corp/shuyi-engine).

The engine's code was carved out in this repository's `engine/` folder
(tickets 1102–1118 and 1154) and moved to the engine's repository with
its history on 2026-10-19 (ticket 1131). This repository has no engine
code now: the game depends on the engine's crates from crates.io, since
their first release, 0.1.0 (ticket 1766).

## Working with two repositories

- **The pin** is what the game builds the engine from (ADR-0148):
  - normally **a release**: each engine crate in the root `Cargo.toml`'s
    `[workspace.dependencies]` asks for the same exact version, and
    `Cargo.lock` takes it from crates.io. `cargo xtask engine-pin 0.2.0`
    moves it;
  - between two releases, when a ticket needs an engine change that isn't
    out or a break should be fixed now, **a commit** of the engine's
    `main`: a `[patch.crates-io]` at the end of `Cargo.toml` takes the
    crates from git, and `shuyi-engine.rev` names the commit. `cargo xtask
    engine-pin <commit>` writes both (with no argument, for the commit the
    local checkout is at). The next release ends them.

  CI's `cargo xtask engine-pin --check` fails when the files disagree.
- **The report to the engine.** An engine release waits for the game's
  green `visions-of-shuyi` status on its commit (engine#3551). Each push to
  `main` sets it on what `main` builds on. For a commit that isn't out yet,
  `gh workflow run engine-report.yml -f commit=<commit>` runs the game's CI
  on it, commits nothing and sets the status, green or red.
- **The skill pack** (ADR-0097, ticket 1192). The engine's skills
  (`shuyi-*`, its `skills/`) are copied into `.claude/skills/` at the
  pin, beside the game's own: `cargo xtask skill-pack` writes the pack
  the pinned `shuyi-cli` embeds, after a pin move, and CI's `cargo xtask
  skill-pack --check` fails on a copy that isn't the pin's. Never edit a
  `shuyi-*` skill here: a gap in one is an engine ticket.
- **The engine watcher** (ADR-0096, ticket 1190) moves the pin at a pace
  everyone can see. `.github/workflows/engine-watch.yml` runs when the
  engine's `main` moves (the engine dispatches it, engine#2031) and
  hourly, which also sees a release. It lists the engine PRs a move passes
  (`crates/engine-watch`; `cargo xtask engine-pin --report` runs it
  here) and sorts them into *Breaking*, *Unblocks*, *New for games* and
  *Nothing for the game*. **A move is due** when a newer release is on
  crates.io, or when one of the PRs breaks the public API (a `Breaking:`
  line, or the engine's `api: breaking` label, engine#2030) or unblocks a
  game ticket (it moves an engine ticket an open game ticket's
  `blocked_by` or an `// engine-friction:` marker names into the
  engine's `tickets/done/`). It then keeps one open issue labelled `engine-pin`, which is its
  own ticket, worked by the
  [`engine-pin`](../../.claude/skills/engine-pin/SKILL.md) skill: one PR
  that pins the release (or, with none, the engine's `main`), fixes the breaks on the game side,
  decides each *New for games* row (`adopt → NNNN` or `not for the game`)
  and writes the move's section in **the ledger,
  [`pins.md`](pins.md)**. `engine-pin --check` fails when the ledger's
  last section isn't the pin, a row has no decision, or an adoption
  names no ticket, so a ticket's own pin move (`engine-change` §3.6)
  writes its section too.
  The marker has a second use (ticket 0193): code that waits to *move*
  to the engine, not a workaround, is marked
  `// engine-friction: engine#NNNN, moves (game MMMM deletes it)`, MMMM
  the game ticket that deletes it once the engine has it. The watcher
  reads it like any marker (the words after the id change nothing).
  `cargo xtask pr-size` (its hook and the CI step) warns a PR that edits
  a marked item, from the marker's line through the first later line at
  its indentation that is `}` or ends with `;` (on a file's first line,
  the whole file), so the engine ticket
  hears of the change while it is still being written and MMMM gets a
  dated line. It never fails a check.
- **The local checkout.** Over the 30 days before the move, 24 of the 83
  game PRs merged since `engine/` existed changed it (29%; 24 of all 332
  merged PRs in those 30 days), so the engine's API is still moving and
  one working copy should edit both sides (ADR-0063 §8):
  - `cargo xtask engine` clones the engine at the pin (the release's tag or
    the commit) into `shuyi-engine/`
    (git-ignored; a checkout that is there already is fetched and left
    where it is) and writes `.cargo/engine-patch.toml`, a `[patch]` that
    `.cargo/config.toml` includes when it exists. The game then builds on
    the checkout: edit the engine there, commit and push it from there.
  - While the patch is on, `Cargo.lock` names the checkout instead of the
    pin. `cargo xtask engine --off` takes the patch away and writes the lock
    for the pin again: do it before committing the game. CI never has the
    patch, and `engine-pin --check` fails on a lock that names a checkout.
  - The checkout is a workspace of its own (the game's `Cargo.toml`
    excludes it): `cargo test --workspace` inside it runs the engine's
    tests, and the engine's `run-gates` skill is its gates.
- **`cargo shuyi`** is `cargo run -p trpg-tools -- shuyi`: the engine's
  tools (`shuyi-cli`) with this game's `frame-png`, `lang-status` and
  session, in the game's tool program (ADR-0129).
- **The MCP server** (`cargo shuyi mcp`, ticket 1181) is registered in
  `.mcp.json`: its tools are `cargo shuyi`'s operations and a session that
  keeps the game running between calls (`start`, `step`, `scene`,
  `frame_png`, `events`, `reset`, `stop`; the engine's `docs/contract.md`).
  Claude Code runs the main checkout's server, which passes a worktree's
  calls to that worktree's own server. The first `start` in a worktree
  builds its tool program and holds the call until the build ends.
  `start` answers `build_seconds` and `cold_build`: `true` when the build
  compiled crates that aren't the game's own, as a fresh worktree's first
  build does (minutes), `false` when it compiled only what changed
  (seconds). What was seen on 2026-12-14 (Claude Code 2.1.345 in the
  desktop app, ticket 1494):
  - **A cold `start`** in a fresh worktree held the call 4m 6s. The agent
    saw nothing until it answered: Claude Code's MCP log has only its own
    `still running (30s elapsed)` line every 30 seconds, and no progress
    from the server. A `docs` call sent in the same message went out
    only when `start` had answered, so a `step` sent beside a cold
    `start` waits behind it.
  - **That cold `start` failed** with `SH3005`: `failed to remove file
    ...\target\debug\trpg-tools.exe ... Access is denied`. The worktree's
    own server was running from that file. `trpg-content`'s build script
    made the empty `assets-private/` folder it watches during its run, so
    the folder was newer than the run: the session's build, right after
    the server's own, ran the script again and relinked the tool program
    under the server. Since ticket 1511 the script dates that folder
    before any build. A fresh worktree's first `start` then answered with
    the tool program built once: the call held 5m 45s, nearly all of it
    the worktree's server's own build, which `build_seconds` doesn't
    count (it answered `build_seconds` 2, `cold_build` false).
  - **A warm `start`** answered with `build_seconds` 26 after `cargo shuyi
    private-assets` had already built the tool program, and with 3 once
    nothing had changed. Running `private-assets` first in a new worktree,
    as `work-ticket` §2 says, is what makes the first `start` warm.
  - **Codex** was not checked: this machine had no Codex to run (ticket
    1512).
- **The boundary** is the repository wall now: the engine can't name a
  game crate it can't see. `check-engine-boundary` (1102) retired with the
  move.

### The session's scenes

`cargo shuyi scene` and the MCP server's `scene` read the top screen of
the stack that has a scene, skipping screens above it that have none
(Options over the map reads the map), and change nothing: no frame runs
and no random number is drawn (`crates/tools/src/game_tools/scene.rs`,
tickets 1181 and 1202). `screen` is always the top screen. A town's shop
and Camp are found before the world map below them, whose copy of the
campaign is stale while they are open. With none of them on the stack the
answer is an error naming the top screen.

Places, shops, units and events go by their ids, with the shown name
beside them (`name`); nothing comes from cells, glyphs or colours. Every
kind but `grid map` adds `stack`, the screens' names, bottom first.

| `kind` | Screen | `data` |
| ------ | ------ | ------ |
| `grid map` | `battle` (1181) | `turn`, `phase`, `units`, `fallen`, `down`, `escaped`, `outcome`; `story_battles`, the battles of the game's story by id, the test ones left out (1530); `text` is the map scene |
| `world map` | `world_map` | `map`; `at` (the campaign's place) and `army` (where it is drawn, mid-walk too); `cursor`; `walking`; `chapter`; `gold`; `places` (the shown ones in the map's order: `id`, `name`, `kind` `story_battle`/`side_quest`/`fixed_skirmish`/`town`/`capital`/`delve`/`empty`, `open`, `cleared`); `roads` (open ones, `[from, to]`); `random_groups` (the saved groups by place: `battle`, `level`, `size`, `seed`, `reward`); `open` (below) |
| `town shop` | `town_shop` | `town` (the place's id), `shop` (its kind, `Vendor`), `shop_index` (its place in the town's list), `name`, `tab` (`buy`/`sell`/`repair`), `deals` (`item`, `name`, `count`, `gold`, `enabled`), `focus`, `selling` (`count`, `max` of a sale asked about), `asking_special`, `gold`, `stock` |
| `camp` | `camp` | `section` (`supports`/`events`/`leave`), `focus` (`sections` or `list`), `row` (the focused row while in the list), `list` (its title), `rows` (each `unit`, `talk` with `unit`, `partner`, `rank`, `new`, or `event`, by id, with its `name`), `sections` |

The world map's `open` is `null`, or the list open over it: `list` is
`menu`, `find` or `town`, with its `title`, `rows` (the shown text) and
`focus`. A town of several shops lists them over the map before any shop
screen opens: `town` is the town's id and `shops` its shops' kinds, in the
list's order; choosing one opens the `town shop` scene.

**Wait on the scene, not on a guessed `wait`.** `step` takes `until`
(`path`, a JSON Pointer into the scene's `data`, and `equals`) and
`max_frames`. After its script it runs frames until that value equals
`equals`, and it stops at `max_frames` either way. Its answer's `until`
says whether it was `met` and on which `frame`. An unmet `until` is
still `ok`, so read `met`. Always give `max_frames`. The values to wait on:

- grid map: `/phase` (`"Player"`, `"Enemy"`, `"Beast"`, `"Other"`), `/outcome`
  (`null`, then `"Victory"` or `"Defeat"`), `/turn`;
- world map: `/walking` (`false` once the army has arrived).

The enemy's whole turn in the biggest battle, waited on (run 2026-12-14):

```text
start: { "start": [{ "flag": "--battle", "value": "side_company_ledger" }] }
step:  { "script": { "steps": [{ "act": "EndTurn" }, { "act": "Confirm" }] },
         "until": { "path": "/phase", "equals": "Player" },
         "max_frames": 3600, "answer": "new" }
```

It answered `"until": { "met": true, "frame": 964 }`, with `/turn` 2. A
second `step` with `until` on `/outcome` equal to `"Victory"` and
`max_frames` 60 answered `{ "met": false, "frame": 1024 }`. Even with
`answer: "new"`, a met `until` answers the whole frame and scene, because
both changed. To read one value afterward, call `scene` with `path`
(`/turn`). Steps press actions by name (`act`), never keys, as
`bench/`'s scenarios do.

## Changing the engine from the game

A game ticket that needs the engine changed follows the
[`engine-change`](../../.claude/skills/engine-change/SKILL.md) skill: first check it is
really engine work (ADR-0063 §5 and the leak test), then either an engine PR
now (squash-merged) and a game PR that moves the pin, or an
engine ticket, a marked workaround and a game follow-up `blocked_by:
["engine#NNNN"]` (ticket 1152). Engine work never makes the game wait.

| Here | What |
| ---- | ---- |
| [`feasibility.md`](feasibility.md) | The report: can we, what it costs the game, what I recommend (ticket 1101) |
| [`boundary.md`](boundary.md) | Every module of the game: engine, tactics kit, game, or mixed; the couplings to cut (written before the carve; paths under `engine/` are now the engine repository's) |
| [`friction.md`](friction.md) | The engine-friction log: every time game code came out far bigger than the job, and what we did about it ([ADR-0092](../adr/0092-engine-friction-game-code-far-bigger-than-the-job-triggers-a-review.md), the `engine-friction` skill) |
| [ADR-0063](../adr/0063-an-engine-and-a-game-one-boundary-now-two-repositories-later.md) | The split: one boundary here, then the code moves to the engine's repository after the carve (done, 1131) |
| Tickets 1102–1118, 1154, 1131, 1151–1153, 1157–1172 | The carve, the move, then living with two repositories, and what the first friction sweep filed (`tickets/`) |

| In the engine's repository | What |
| -------------------------- | ---- |
| [`README.md`](https://github.com/ibasho-corp/shuyi-engine#readme) | The crates, the first example (Hello, Grid), how a game depends on them |
| [`docs/carve.md`](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/carve.md) | What moved from here, layer by layer, and the ticket that moved it |
| [`docs/decisions.md`](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/decisions.md) | Nick's answers, verbatim: plan B, the name, public, the license, formats as plugins, what is parked |
| [`docs/ROADMAP.md`](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/ROADMAP.md) | The carve, the MVP (parity with the game), after the MVP, parked |
| [`docs/adr/`](https://github.com/ibasho-corp/shuyi-engine/tree/main/docs/adr) | Engine ADRs. This repository's proposals 0064–0067 are its 0003–0006. "engine ADR-NNNN" in this repository means these |
| [`tickets/`](https://github.com/ibasho-corp/shuyi-engine/tree/main/tickets) | 1119–1129, 1132–1135 and 1140–1150 moved there with their numbers; new ones from 2001 |
