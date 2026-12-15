//! The game's binary: its entry point, and what the engine's platform
//! shell (`shuyi-app`) needs to know about the game.
//! See ADR-0004.

// A release build on Windows is a GUI program: no console window (ticket 0902).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app_info;
mod args;
#[cfg(test)]
mod tests;

use shuyi_app::storage::DesktopFolder;
use shuyi_app::{AppConfig, CrashReports, VoiceFiles, Window};
use trpg_content::{bundle, font, voice};
use trpg_ui::console::{ConsoleSizes, ConsoleSpec};

use crate::app_info::APP;

// A build that ships has none of the test files (ADR-0057): only a debug
// build and a `debug-tools` build embed them. Features are shared across a
// build, so a release build of the whole workspace (or of this crate's
// tests) would bring them in through `xtask` or the test Harness.
#[cfg(not(any(debug_assertions, feature = "debug-tools")))]
const _: () = assert!(
    !trpg_content::bundle::TEST_FILES,
    "this release build would embed the test files (assets-test/): build the game \
     alone, with `-p trpg-app` (ADR-0057)"
);

/// The window: the console at 1x (1280 x 720, ticket 0267) plus a margin
/// of 40 pixels, since the framebuffer can come out a pixel smaller than
/// asked, which would shrink it (ticket 1283). Its title and icon are
/// `shuyi.ron`'s `app` (tickets 1199, 1201).
const WINDOW: Window = Window::console(APP.name, ConsoleSpec::PC, 1, 40).with_icon(APP.window_icon);

/// The storage's name: never change it, or every player's saves are lost
/// (`localStorage` keys under `tactical-rpg/` on the web, the folder
/// `tactical-rpg` in the OS's data folder on macOS and Linux, and the
/// Windows folder the saves move out of, `%APPDATA%/tactical-rpg`).
const STORAGE_NAME: &str = APP.storage;

/// Where a desktop keeps saves and settings: `Documents\My Games\Visions of
/// Shuyi` on Windows, the old `%APPDATA%` folder moved there on the first
/// launch (ticket 0875, ADR-0116). A literal, not the window's title: a
/// rename of the game must not move the saves again.
const DESKTOP_FOLDER: DesktopFolder = DesktopFolder::MyGames("Visions of Shuyi");

/// What the platform shell needs to know about the game.
fn config() -> AppConfig {
    let mut config = AppConfig::new(
        WINDOW,
        STORAGE_NAME,
        bundle::bytes,
        font::ATLAS_PNG_PATH,
        trpg_content::audio::files(None),
    );
    config.desktop_folder = DESKTOP_FOLDER;
    config.voices = Some(VoiceFiles::new(
        voice::VOICE_DIR,
        voice::SOURCE_LANG,
        voice::MANIFEST_FILE,
    ));
    // Each crash report names the game's version and holds the open
    // battle's record, in a release build too (ticket 1245; engine #331
    // keeps it to debug builds unless asked).
    config.crash = CrashReports::new(APP.version).with_record_in_release();
    config
}

/// Where the game starts (the command line's), once a packed build has
/// its files: the pack beside the program, laid in the bundle before
/// anything reads a file (ADR-0120). A pack that is missing, of another
/// version or broken is the start's error, which the game shows in place
/// of its title, in a player's words (`pack_error`).
fn startup() -> Result<args::Startup, String> {
    #[cfg(not(target_arch = "wasm32"))]
    read_from_disk();
    #[cfg(feature = "packed")]
    {
        let pack = shuyi_app::pack_beside_program(env!("CARGO_PKG_NAME"), bundle::PACK_STAMP)
            .map_err(|e| pack_error(&e))?;
        bundle::use_pack(pack.into_layer(bundle::DISPLAY_ROOT));
    }
    args::startup()
}

/// What a player is told when the pack can't be read (ticket 0929): which
/// file, and to keep it next to the program or download the game again,
/// then the engine's own message as a detail line. A constant of the
/// program, not a line of the UI text: the text tables are in the pack.
#[cfg(any(feature = "packed", test))]
fn pack_error(e: &shuyi_app::PackFileError) -> String {
    use shuyi_app::PackFileError;
    let first = match e {
        PackFileError::Missing { file, .. } => format!(
            // check-text: not a data name (the start's error, before the text tables)
            "The game's files ({file}) aren't in the program's folder. Keep {file} in the \
             same folder as the program, or download the game again."
        ),
        PackFileError::Unreadable { file, .. } | PackFileError::Refused { file, .. } => format!(
            // check-text: not a data name (the start's error, before the text tables)
            "The game's files ({file}) are damaged or from another version. Download the \
             game again."
        ),
        // check-text: not a data name (the start's error, before the text tables)
        _ => "The game's files can't be read. Download the game again.".to_owned(),
    };
    format!("{first}\n{e}")
}

/// Under `cargo shuyi run --watch`, in a build with debug tools (ticket
/// 1209, ADR-0124): the game's folders on disk in place of its embedded
/// files, so the platform sees them change. `SHUYI_WATCH` names
/// `assets/` (`shuyi.ron`'s `assets`); the others are beside it, at the
/// paths they are shown with. A folder that can't be read logs why and
/// stays embedded.
#[cfg(not(target_arch = "wasm32"))]
fn read_from_disk() {
    if !trpg_ui::screen::DEBUG_TOOLS {
        return;
    }
    let Some(assets) = std::env::var_os(shuyi::platform::WATCH_VAR) else {
        return;
    };
    if let Some(root) = std::path::Path::new(&assets).parent() {
        bundle::read_from_disk(folders_on_disk(root));
    }
}

/// Each of the game's folders on disk ([`bundle::disk_folders`]) under the
/// repository's `root`, read as a layer named after it.
#[cfg(not(target_arch = "wasm32"))]
fn folders_on_disk(root: &std::path::Path) -> Vec<shuyi::assets::bundle::Layer> {
    let limit = u64::try_from(shuyi::assets::format::DEFAULT_MAX_BYTES).unwrap_or(u64::MAX);
    let read = |name: &str| match shuyi_app::read_folder(&root.join(name), name, limit) {
        Ok(layer) => Some(layer),
        Err(e) => {
            // On stderr, as macroquad's `warn!` printed it: this runs before
            // `run_app` installs the engine's log sinks, so a `log` line
            // here would go nowhere (engine PR 522).
            eprintln!("{name}: {e}");
            None
        }
    };
    bundle::disk_folders()
        .into_iter()
        .filter_map(read)
        .collect()
}

fn main() {
    // The game's name in white on black while it loads, as on the
    // Playdate (ticket 1036).
    let start = trpg_ui::start::start(WINDOW.title, startup());
    shuyi_app::run_app(config(), start);
}
