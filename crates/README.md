# The game's crates

Each folder here is one crate of the workspace. The crate boundaries are
ADR-0004's: `core` is pure and deterministic, and only `app` touches
macroquad, files, the clock and the keyboard.

| Folder | Package | What |
| ------ | ------- | ---- |
| `core` | `trpg-core` | The rules: state changes only by `Command` → `Event`s |
| `content` | `trpg-content` | The content's schemas, parsers and validation, over the embedded files (ADR-0005) |
| `ui` | `trpg-ui` | The screens, their skins and input handling, without macroquad (its `README.md`) |
| `app` | `trpg-app` | The game's entry point and what the engine's platform shell (`shuyi-app`) needs. Its binary, `visions-of-shuyi`, is its only one, and the one `cargo shuyi export` picks. Its library, `trpg_app`, holds `run`, the engine's loop named once for the game and the story preview, so a debug rebuild after an edit of `main.rs` skips it (ticket 1540) |
| `playdate` | `trpg-playdate` | The Playdate front end (ADR-0070, its `README.md`) |
| `story-preview` | `trpg-story-preview` | The writer's script preview, a package of its own (ADR-0125) |
| `bots` | `trpg-bots` | The playtest bots. Dev tooling, never in the game |
| `engine-watch` | `trpg-engine-watch` | The watcher on the engine's `main` and the pin ledger's check. Dev tooling (ADR-0096) |
| `writer` | `trpg-writer` | The writer's `story-check`, built for the mirror (ADR-0122) |
| `xtask` | `xtask` | The repository's process tool (ADR-0129) |
| `tools` | `trpg-tools` | The game's tool program (ADR-0129) |

## Which tool runs which command

- **`cargo xtask`** runs `xtask`, the process tool: ticket lint,
  `check-mentions`, `pr-size`, `code-lines`, `engine`, `engine-pin`,
  `check-leaks`, `clean-merged-targets`. **It builds without the game**:
  no other `trpg-*` crate and no `shuyi-*` crate (a test in xtask keeps
  it so).
- **`cargo shuyi`** is `cargo run -p trpg-tools -- shuyi`: the game's tool
  program runs the engine's `shuyi-cli` at the pin (the commands of
  `shuyi.ron`, ADR-0089), with the game's own `frame-png` and
  `lang-status`.
- **`trpg-tools`** also holds the bots' `playtest`, `voice`, the
  importers and the generators. `cargo xtask <command>` still runs these
  by their old names: xtask forwards them to `trpg-tools`, which builds
  the game (ADR-0129).
