# AGENTS.md

2D pixel-art tactical RPG (Fire Emblem-like, in the approachable sprite style
of the Game Boy Advance's tactics games: bought tiles, walking map sprites,
close-up combat pictures, portraits), keyboard-driven with a virtual cursor
and vim-style keys. The colored-glyph look it began with (like Dwarf
Fortress / Rogue) stays as an option in Options; new design work and
mockups use the picture look (`docs/design/look-and-feel.md`, *Which look
the game is*). Rust. Windows exe first, plus web (WASM); itch.io then
Steam; the Playdate is a hoped-for target.

## Shared instructions and skills

`AGENTS.md` is the shared instruction source. `CLAUDE.md` imports it for
Claude Code; Codex reads it directly. Use the same rules with any model.
Each ticket names its Claude/OpenAI model pair on the `model` line
(`tickets/README.md`). Choose the member for the current harness; effort
is separate. Opus pairs with Sol; Fable pairs with Astra.

The portable workflows and their resources live in `.claude/skills/` for
compatibility with existing links and the pinned engine skill-pack updater.
Codex discovers `.agents/skills/` loaders that read those same workflows.
Edit the shared source, then run `pwsh -File scripts/sync-agent-skills.ps1`;
`-Check` verifies that every loader is current. Run it after updating the
engine skill pack too. These are regular tracked files: no symlinks or
Windows administrator rights are needed. A new chat may be needed to
discover newly added skills.

Use the current harness's tools for questions, plans, shell commands and
optional delegation; a named tool in a workflow describes an operation,
not a requirement to change harnesses. If a tool is unavailable, use an
equivalent operation while preserving the checks and authorization rules.
Harness-specific hooks do not run everywhere: execute the workflow's
required checks explicitly. Do not alter another harness's settings to
make a shared instruction work.

`cargo shuyi docs <query>` searches the pinned engine's book, skills,
examples and problem codes (`play a sound`, `MapLook`; the MCP tool
`docs` is the same). Run it before guessing an engine type's or
function's name, and before reading the engine's source. To read a hit
whole, the same MCP server (`.mcp.json`) serves the pinned engine's docs
as resources: a Learn page as `shuyi://learn/<path>`
(`shuyi://learn/book/actions.md`), a skill's file as
`skill://<name>/<path>`, a tool's answer schema as
`shuyi://schema/<tool>.output`. Claude Code reads them (`@shuyi:` or its
resource tools); Codex doesn't, so there read the hit's `path` in the
engine at the pin (`cargo xtask engine`) or the copied skill. The
`shuyi-*` skills stay copied into `.claude/skills/` (ADR-0097's status).

## Who decides what

- **Nick (owner)** decides *game design*: stats, combat, magic, progression,
  story beats, difficulty, look & feel. He does **not** review code and does
  **not** want technical questions. Ask him design questions only via the
  `ask-nick` skill (options drawn from real games + "describe your own").
- **The coding agent** decides everything technical and records significant choices as
  ADRs in `docs/adr/`.
- **Nick merges every pull request**, in this repository and the engine's.
  An agent opens the PR, gets its checks green and tells him it is ready;
  it never runs `gh pr merge` or turns on auto-merge. Every engine step
  (an engine ticket, an engine PR, a change to an open engine ticket)
  waits for his OK first.

## Hard rules

1. **Work one ticket at a time** from `tickets/open/`, using the `work-ticket`
   skill. One ticket = one branch = one PR. The PR moves the ticket to
   `tickets/done/`. Three exceptions: a GitHub issue labelled `sonar` is its
   own ticket, filed weekly from SonarCloud and fixed with the `sonar-fix`
   skill (ADR-0071); so is one labelled `engine-pin`, filed by a
   watcher on the engine's `main` when its public API changes and worked
   with the `engine-pin` skill (ADR-0096); and so is a pull request of the
   writer's mirror that Nick approved, worked with the `story-import`
   skill (ADR-0122). A ticket that needs an engine change follows the
   `engine-change` skill (an engine PR in `ibasho-corp/shuyi-engine` first,
   then the game's PR that moves the pin).
2. **No unticketed work.** Don't write game code "to get a head start". Found
   something else to do? Create a ticket (`write-ticket` skill).
3. **Never invent game-design answers.** They come from `docs/design/` (decided
   by `00xx` tickets), its story parts in the private repository's
   `story/design/`, and `assets-private/story/beats.md` (`cargo shuyi
   private-assets` checks them out). If one is missing, the ticket is
   blocked; say so.
   **Dialogue writing is paused** (Nick, 2026-11-08) until a human writer
   is hired (ticket 0766): no agent writes or rewords script lines; the
   `story-writing` skill says what is still allowed.
4. **Respect crate boundaries** (ADR-0004): `core` is pure and deterministic
   (no I/O, no clock, no macroquad); state changes only via `Command` → `Event`s;
   only `app` touches macroquad, files, clock, keyboard.
5. **Tests are the review** (ADR-0007). Run the `run-gates` skill before
   pushing. Never weaken a gate to pass it.
6. **Licensing** (ADR-0013): the game is proprietary (see `LICENSE`) and will
   be sold. Only ship dependencies and assets under the permissive licenses
   allowed by ADR-0013: no GPL/LGPL/MPL/copyleft, no non-commercial, nothing that
   costs money. Every non-crate asset goes in `THIRD_PARTY_ASSETS.md`. Never
   change `LICENSE`; that is Nick's call.
7. **Never hard-code a key.** Game code reacts to `Action`s and text names
   keys through the player's keymap; players rebind everything. Follow the
   `keyboard-input` skill whenever input or key names are involved.
8. **Graphics are a skin** (ADR-0038): the picture look (sprites from
   image files) and the glyph look are both skins, and swapping them must
   stay a small job. `core`, the bots
   and play records know nothing about the look. A picture is a sprite
   item from an asset file, never per-pixel rectangles or cells. Anything
   shown on the battle map goes in the map scene and is painted by the map
   skins, not drawn straight into the buffer. Tests of what happened read
   the scene or the state; only tests of a look read cells and colours.
   Screens follow the same split (ADR-0054): a screen's logic builds a
   view (plain data) and a skin paints it, as the engine's
   `screens/options.rs` does;
   a new screen never decides its look in `draw`.
9. **Code far bigger than the job is a signal** (ADR-0092): write how
   many lines a change should take before coding, measure it with
   `cargo xtask code-lines`, and at 3× or more run the `engine-friction`
   skill (engine feature, engine ergonomics, game-side structure, or
   accept); the engine never names a game concept, and the game never
   waits on the engine.
10. **A PR stays under about 3,000 changed lines** (ADR-0101): past that a
    session runs out of context. Plan a ticket at about 2,000 or fewer and
    split it with `write-ticket` *before* coding if it won't fit. `cargo
    xtask pr-size` counts code, tests, docs, tickets and hand-written data,
    not snapshots or generated or binary files. It warns and never fails
    (a hook while you work, CI on the PR): when it does, ask whether the
    work can split cleanly. `engine-pin` and `sonar` PRs are exempt.
11. **Keep the game design document current** (ADR-0142, Nick
    2026-12-12). The GDD, `assets-private/gdd/`, sums up the whole design
    in one readable document. A change that adds, removes or reshapes a
    game system (a mechanic, mode, rule set or screen family; a design
    decision that changes one; a change to the story's outline, beats or
    cast; a change of direction) edits the part that describes it in the
    same ticket, as a private pull request with its pin file (the
    `content-change` skill). Tuning a number, a fix, a refactor, engine or
    tooling work, wording, one screen's layout or a color, and content
    inside a system (a map, a battle, a script) don't. The test: would the GDD's text now be wrong about how the game works, not just out of date by a number?
    `assets-private/gdd/README.md` says which part covers what and how to
    write it. It summarizes and never decides: `docs/design/` stays the
    source of truth (rule 3).
12. **Report a harness problem; don't loop on it.** When the
    environment or tooling is broken (missing access, a tool, hook or MCP
    server that fails or hangs, an instruction that contradicts the
    code), work around it if that is safe, add it to a `Harness
    problems:` line in the PR body (what failed, the command, what you
    did instead; never a secret or a file's contents), and carry on with
    the work that doesn't depend on it. If it will recur, or a `Harness
    problems:` line of an earlier PR already names it, file a ticket
    (`write-ticket`).

## Map of the repo

| Path | What |
| ---- | ---- |
| `tickets/` | Backlog. `README.md` explains numbering & lifecycle. `open/` → `done/` |
| `docs/ROADMAP.md` | Milestones and the Act 1 critical path |
| `docs/adr/` | Technical decisions (read the index) |
| `LICENSE`, `THIRD_PARTY_ASSETS.md` | Proprietary source-available license; registry of shipped third-party assets |
| `docs/design/` | Nick's game-design decisions (filled by `00xx` tickets) |
| `docs/story/` | A stub: the story's documents are in the private repository, `assets-private/story/` (below) |
| `.claude/skills/` | `work-ticket`, `write-ticket`, `write-adr`, `ask-nick`, `story-writing`, `ascii-art`, `run-gates`, `keyboard-input`, `sonar-triage`, `sonar-fix`, `engine-friction`, `engine-change`, `engine-pin`, `content-change`, `story-import`, `retro`; and Shuyi Engine's skill pack, `shuyi-*` (`shuyi-input`, `shuyi-gates`, `shuyi-test`, …), copied at the pin by `cargo xtask skill-pack`, never edited here (ADR-0097). `keyboard-input`, `run-gates` and `content-change` hold only this game's rules on top of `shuyi-input`, `shuyi-gates` and `shuyi-private-files` |
| `crates/` | `core` (`trpg-core`), `content` (`trpg-content`), `ui` (`trpg-ui`), `app` (`trpg-app`, binary `visions-of-shuyi`, its only one: `cargo shuyi export` picks it), `story-preview` (`trpg-story-preview`, the writer's script preview: ADR-0125), `bots` (`trpg-bots`, playtest bots: dev tooling, never in the game), `engine-watch` (`trpg-engine-watch`, the watcher on the engine's `main` and the pin ledger's check: dev tooling, ADR-0096), `writer` (`trpg-writer`, the writer's `story-check`, built for the mirror: ADR-0122), `xtask` (the repository's process tool: ticket lint, `pr-size`, `engine-pin`, `check-leaks`; it builds without the game, and runs the game's tool program's commands by their old names: ADR-0129), `tools` (`trpg-tools`, the game's tool program `cargo shuyi` runs, with the bots' `playtest`, `voice`, the importers and the generators) |
| `shuyi.ron` | The project file of Shuyi's tools (`cargo shuyi <command>`: `frame-png`, `font-atlas`, `check-keys`, `check-text`, `lang-status`, `web`, `private-assets`; ADR-0089): the paths each check scans, the targets, the rules crate, the web build, the private repository. `cargo shuyi` is `cargo run -p trpg-tools -- shuyi`: the game's tool program runs the engine's `shuyi-cli` at the pin, with the game's `frame-png` and `lang-status` (`cargo xtask <command>` still works too; ADR-0129) |
| `crates/playdate` | `trpg-playdate`, the Playdate front end (ADR-0070): a second platform crate beside `app`, a `staticlib` linked with `shim/shim.c` by `cargo xtask playdate` into `target/playdate/VisionsOfShuyi.pdx`. Needs the Playdate SDK and MSYS2's ARM compiler (its `README.md`) |
| `assets/` | The public files embedded in the game: fonts, sounds, palettes, terrain, keymap, UI text, credits, the placeholder pictures, each format's `README.md`, and the public stand-ins of the data tables (ADR-0121). The game's own chapters, battles, maps, scripts and data are in `assets-private/content/` (below), laid over it; a build without it starts the test chapter |
| `bench/` | `cargo shuyi bench`'s scenarios (`*.bench.ron`, ticket 1244): the biggest battle, an attack, the fullest menu and a dialogue line, gated in CI against each target's budgets; and `act-loop.long.ron`, the weekly long run's loop of the game (`cargo shuyi bench --long`, `long-run.yml`, ticket 1355); the targets, budgets and numbers are in `docs/targets.md` |
| `assets-test/` | The **test files**: test characters, the test chapter, the debug Quick Battle, test tilesets, the `test` language pack. Laid out like `assets/`, embedded only in debug builds and builds with the debug tools, never in a build that ships (ADR-0057) |
| `tools/story-mirror/` | The writer's private mirror, [`ibasho-corp/visions-of-shuyi-story`](https://github.com/ibasho-corp/visions-of-shuyi-story) (ADR-0122): `files.txt` lists what it holds (the scripts and story documents at the pin, the format, a few design notes), `check.yml` its own check, `README.md` its start page. Synced by `story-mirror.yml`, its `story-check` built by `story-kit.yml` from `crates/writer` (`trpg-writer`); never edit the mirror. A pull request there that Nick approved comes in with `cargo xtask story-import` |
| `tools/sonar-triage/` | Files SonarCloud's backlog as batched `sonar` GitHub issues, weekly (ADR-0071); `policy.jsonc` is where a finding is accepted |
| `assets-src/` | Inputs to asset tools (e.g. the font BDF for `cargo shuyi font-atlas`); not embedded |
| `assets-private/` | **Git-ignored**: the checkout of the private repository (ADR-0040). `content/` is the game's own content kept private, embedded over `assets/` whenever it is checked out, with nothing to turn on (but `content/tests/`, the tests' own data, ADR-0118), and `story/` the story's documents (ADR-0117): beats, bible, characters, outline, ledger (ADR-0011), and in `story/design/` the story parts of `docs/design/` (ticket 0159). `gdd/` is the game design document (rule 11, ADR-0142). Change all three with the `content-change` skill; `game/` is the bought art, embedded over `assets/` and `content/` by the `private-assets` feature; `library/tiny-tales/` is the bought bundle, sorted. `assets-private.rev` (tracked) names the base commit to build with, and `assets-private.d/<branch>.rev` each open change's own (ADR-0135) |
| `shuyi-engine.rev` | The commit of Shuyi Engine the game builds with ([`ibasho-corp/shuyi-engine`](https://github.com/ibasho-corp/shuyi-engine), public, MIT OR Apache-2.0: the engine's code, carved out of the game by tickets 1102–1118 and 1154 and moved there by 1131, with its ADRs, tickets and plans). The game's crates depend on it by git URL and this revision; `cargo xtask engine-pin` moves it (ADR-0063 §8) |
| `shuyi-engine/` | **Git-ignored**: a checkout of the engine, made by `cargo xtask engine`, which also points the build at it (`.cargo/engine-patch.toml`) so one working copy edits both; `cargo xtask engine --off` before committing the game (`docs/engine/README.md`) |
| `voice/` | **Git-ignored**: voice clips by dialogue line id, shipped beside the game, never embedded (ADR-0046, `docs/voice.md`). Copied from the private repository's `voice/` by `cargo shuyi private-assets`. Test clips: `crates/app/tests/voice/` |

## Environment

- Nick's machine: Windows 11, Rust with the **GNU** host toolchain; **no MSVC**.
  Never require MSVC locally. CI builds with MSVC on GitHub runners.
- Local builds need a full MSYS2 mingw-w64 toolchain (`winget install -e --id
  MSYS2.MSYS2` then `pacman -S mingw-w64-x86_64-gcc`): rustup's self-contained
  GNU linker ships without some import libraries (e.g. `imm32`, needed by
  macroquad). `.cargo/config.toml` points the `x86_64-pc-windows-gnu` linker
  at the MSYS2 install.
- Use `cargo install --locked <tool>` (cargo-binstall fails to build here).
- `cargo xtask clean-merged-targets [--dry-run]` deletes the `target/` build
  folder of every worktree whose PR has merged (10+ GB each).
- Once per clone, run `git config core.hooksPath scripts/git-hooks`: its
  `post-checkout` gives every new worktree an NTFS-compressed `target/`
  (about half the disk), and its `pre-push` runs `cargo xtask gates
  --fast` (fmt, typos, the ticket lint, mentions, and the push guard:
  no push to a merged PR's branch or on the local engine checkout),
  refusing a push that fails (tickets 0145, 0197). `cargo shuyi doctor` checks both (`git-hooks`,
  `target-compression`) and prints the `compact` line for a `target/`
  made before it.
- **Bought art** (ADR-0040): the files are never in this repository, and
  neither is a picture that hands the art out (a sheet, a cut-out sprite, a
  mockup pasted together from the files). A screenshot of the running game
  that shows the art may be committed (Nick, 2026-10-05: the README and the
  store pages need them; "we just don't distribute the raw files").
  `cargo shuyi private-assets` checks the private repository out into
  `assets-private/` (`game/`, `test/`, `voice/`, `content/`, `story/`; add
  `--library` for the bought packs in `assets-private/library/`). Gates
  never read the art. To see it in a build:
  `cargo run -p trpg-app --features private-assets`. A change to it, like
  one to `content/` or `story/`, is a branch and a pull request there and
  its pin file in the game's PR (`cargo xtask assets-pin --add`, never an
  edit of `assets-private.rev`); the game's merge lands it (the
  `content-change` skill, ADR-0135). On Nick's machine the full copy
  (with the character generators and the original zips) is
  `D:\tactical-rpg\assets-private\`.
- **The game's content** (ADR-0117): the private repository's `content/`
  is laid over `assets/` by every build that has it checked out, and every
  CI job that loads content checks it out, so the gates read the real
  game. Run `cargo shuyi private-assets` in a new worktree **before the
  first build**, so the local gates read what CI reads. A build without
  access still builds, on the public files.
- Git remote: `https://github.com/ibasho-corp/visions-of-shuyi` (public).
- **Never write a bare `@word` on GitHub** (PR title or body, commit message,
  comment, release notes): GitHub turns it into a mention of that user, and
  the generated release notes then list them as a contributor (it happened
  in v0.1.0 with `@music`, a dialogue directive). Put it in backticks or
  drop the `@`. Only mention a real person on purpose. `cargo xtask
  ticket-lint` checks open tickets' titles and CI checks the PR title
  (`cargo xtask check-mentions`).
