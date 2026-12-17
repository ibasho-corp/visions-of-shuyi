//! The game's loop, compiled once in this library rather than in each
//! program that runs it (ticket 1540).
//!
//! The engine's `run_app` is generic over the game, so the crate that first
//! names it for `Shuyi` compiles the whole frame loop. Named here, an
//! unoptimized build of `visions-of-shuyi` (`main.rs`) and of the writer's
//! preview reuse this library's copy, and an edit of `main.rs` no longer
//! compiles the loop again (engine ticket 4221). Release builds don't share
//! generics between crates and gain nothing.

use shuyi::platform::prelude::Start;
use shuyi_app::AppConfig;
use trpg_ui::screen::Shuyi;

/// Runs the game from `start` in the window and with the files `config`
/// names: the only place the game names `shuyi_app::run_app`.
pub fn run(config: AppConfig, start: Start<Shuyi>) {
    shuyi_app::run_app(config, start);
}
