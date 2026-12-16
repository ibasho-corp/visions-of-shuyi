//! What the game gives the platform shell: the window, where saves are kept
//! and the voice clips.

use std::future::Future;
use std::path::PathBuf;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use shuyi_app::read_voice_manifest;
use shuyi_app::storage::{DesktopFolder, data_dir, desktop_dir, web_prefix};
use trpg_content::voice::{MANIFEST_FILE, clip_file};
use trpg_content::{LineId, Variant};
use trpg_ui::start::Startup;
use trpg_ui::{Ctx, ShuyiCtx};

use super::{APP, STORAGE_NAME, WINDOW, config, pack_error};

/// Runs a future that never waits on anything external.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

#[test]
fn the_window_has_an_icon() {
    // What the engine checks before it gives the window the icon: each
    // picture decodes to its size's RGBA pixels (16, 32 and 64 square).
    fn pixels(png: &[u8]) -> usize {
        macroquad::texture::Image::from_file_with_format(png, None)
            .expect("the icon's picture decodes")
            .bytes
            .len()
    }
    let icon = WINDOW.icon.expect("the window has an icon");
    assert_eq!(pixels(icon.small), 16 * 16 * 4);
    assert_eq!(pixels(icon.medium), 32 * 32 * 4);
    assert_eq!(pixels(icon.big), 64 * 64 * 4);
    assert_eq!(WINDOW.icon, APP.window_icon);
    assert_eq!(WINDOW.title, "Visions of Shuyi");
}

/// Acceptance (1283): the window, sized by the console, first opens at
/// its picture and a 40-pixel margin: 1320 x 760 for the 1280 x 720
/// console (0267; 1640 x 1064, at 2x, before), inside a 1920 x 1080
/// screen.
#[test]
fn the_window_first_opens_at_1320_by_760() {
    assert_eq!((WINDOW.width, WINDOW.height), (1320, 760));
}

/// Acceptance (1199): the name and the storage name players' saves depend
/// on, as literals, and the version `release.yml` tags.
#[test]
fn who_the_game_is() {
    assert_eq!(APP.name, "Visions of Shuyi");
    assert_eq!(APP.storage, "tactical-rpg");
    assert_eq!(APP.version, env!("CARGO_PKG_VERSION"));
}

/// Acceptance (1245): a crash report names the game's version.
#[test]
fn crash_reports_name_the_games_version() {
    assert_eq!(config().crash.game_version, APP.version);
}

/// Acceptance (1110): saves written before the engine's platform shell
/// are found after it, under the same prefix on the web; on Windows the
/// data folder is the one the saves move out of (0875).
#[test]
fn saves_stay_where_they_were() {
    assert_eq!(config().storage_name, STORAGE_NAME);
    assert_eq!(STORAGE_NAME, "tactical-rpg");
    assert_eq!(web_prefix(STORAGE_NAME), "tactical-rpg/");
    let dir = data_dir(STORAGE_NAME);
    assert!(
        dir.as_ref().is_some_and(|d| d.ends_with("tactical-rpg")),
        "{dir:?}"
    );
    #[cfg(target_os = "windows")]
    assert_eq!(
        dir,
        std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("tactical-rpg"))
    );
    #[cfg(not(target_os = "windows"))]
    let _: Option<PathBuf> = dir;
}

/// Acceptance (0875): a desktop keeps the saves in `Documents\My
/// Games\Visions of Shuyi` on Windows; the move from the old folder is the
/// engine's, tested there (`storage::desktop`, engine ticket 3310). macOS
/// and Linux keep the data folder.
#[test]
fn a_desktop_keeps_saves_in_my_games() {
    assert_eq!(
        config().desktop_folder,
        DesktopFolder::MyGames("Visions of Shuyi")
    );
    let dir = desktop_dir(STORAGE_NAME, config().desktop_folder);
    #[cfg(target_os = "windows")]
    {
        let dir = dir.unwrap();
        let tail = std::path::Path::new("My Games").join("Visions of Shuyi");
        assert!(dir.ends_with(&tail), "{dir:?}");
        assert_ne!(Some(dir), data_dir(STORAGE_NAME));
    }
    #[cfg(not(target_os = "windows"))]
    assert_eq!(dir, data_dir(STORAGE_NAME));
}

/// The three lines of `assets-test/dialogue/test.dlg` that have a test clip
/// (`crates/app/tests/voice/`), and a fourth that doesn't.
const LINES: [&str; 4] = [
    "test_21833604",
    "test_7de7b254",
    "test_01439969",
    "test_5da5d147",
];

/// The test voice folder: laid out as `voice/` is beside the game.
const TEST_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/voice/en");

fn line(i: usize) -> LineId {
    LineId::new(LINES[i])
}

/// Acceptance: with no `voice/` folder the game starts and logs nothing
/// about voices.
#[test]
fn without_a_voice_folder_there_are_no_voices_and_no_warnings() {
    let nowhere = tempfile::tempdir().unwrap();
    let dir = format!("{}/voice/en", nowhere.path().display());
    assert_eq!(block_on(read_voice_manifest(&dir, MANIFEST_FILE)), Ok(None));
    let mut ctx = Ctx::embedded().unwrap();
    assert_eq!(ctx.take_warnings(), [] as [std::string::String; 0]);
    assert!(!ctx.has_voice(&line(0)));
}

/// The test folder is read as the real one is: its manifest is valid,
/// every clip may be played, and every file is where the player looks for
/// it, an OGG the length reader understands.
#[test]
fn the_test_voice_folder_gives_the_game_its_three_clips() {
    let manifest = block_on(read_voice_manifest(TEST_DIR, MANIFEST_FILE));
    let manifest = manifest.unwrap().unwrap();
    let mut ctx = Ctx::embedded().unwrap();
    ctx.set_voice_manifest(&manifest);
    assert_eq!(ctx.take_warnings(), [] as [&str; 0]);
    for (i, id) in LINES.iter().enumerate().take(3) {
        assert!(ctx.has_voice(&line(i)), "{id}");
        let file = format!("{TEST_DIR}/{}", clip_file(&line(i), Variant::None));
        let bytes = std::fs::read(&file).unwrap_or_default();
        let length = trpg_content::audio::ogg_length_ms(&bytes);
        let short = length.is_some_and(|ms| (300..2000).contains(&ms));
        assert!(short, "{file}: {length:?}");
    }
    assert!(!ctx.has_voice(&line(3)));
}

/// The platform shell reads the game's font and images from its content.
#[test]
fn the_font_and_images_are_the_contents() {
    let ctx = Ctx::embedded().unwrap();
    let config = config();
    let content = &ctx.game.content;
    let look = (trpg_ui::start::start(WINDOW.title, Ok(Startup::Title)).look)(&ctx.game);
    assert!(std::ptr::eq(look.font, &raw const content.font));
    assert!(std::ptr::eq(look.images, &raw const content.images));
    assert!((config.files)(config.font_png).is_some());
}

/// The game's folders read from disk under `run --watch` (ticket 1209) are
/// the game this build embeds: one for each layer but the bought art, each
/// named after its own, and the content loads from them as it does from
/// the embedded files.
#[test]
fn the_folders_on_disk_load_the_content_the_build_embeds() {
    use trpg_content::bundle::{self, Bundle, Folder};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folders = super::folders_on_disk(&root);
    let names: Vec<&str> = folders.iter().map(|folder| folder.name).collect();
    assert_eq!(names, bundle::disk_folders());
    let read: Vec<_> = folders.into_iter().filter_map(Folder::new).collect();
    let read: Vec<_> = read.iter().map(|folder| folder.read).collect();
    let embedded = trpg_content::load_embedded().unwrap_or_else(|e| panic!("{e}"));
    let disk = Bundle::new(bundle::with_folders(bundle::layers(), &read));
    let disk: &'static Bundle = Box::leak(Box::new(disk));
    let read = bundle::reading(disk, trpg_content::load_embedded);
    let read = read.unwrap_or_else(|e| panic!("{e}"));
    assert!(read == embedded, "the content read from disk differs");
}

/// The pack's error a player sees (ticket 0929): its first line names the
/// file and says to keep it beside the program, never the developer's
/// "bake it again" with "the game's export".
#[test]
fn a_missing_pack_tells_the_player_to_keep_it_beside_the_program() {
    let e = shuyi_app::PackFileError::Missing {
        file: "trpg-app.pack".to_owned(),
        looked: vec!["C:/Games/Visions of Shuyi".to_owned()],
    };
    let text = pack_error(&e);
    let first = text.lines().next().expect("a first line");
    assert!(first.contains("trpg-app.pack"), "{first}");
    assert!(first.contains("same folder as the program"), "{first}");
    assert!(first.contains("download the game again"), "{first}");
    assert!(
        !first.contains("bake") && !first.contains("export"),
        "{first}"
    );
    assert_eq!(text.lines().nth(1), Some(e.to_string().as_str()));
}

#[test]
fn a_refused_or_unreadable_pack_says_to_download_the_game_again() {
    let unreadable = shuyi_app::PackFileError::Unreadable {
        file: "trpg-app.pack".to_owned(),
        error: "Access is denied.".to_owned(),
    };
    let refused = shuyi_app::PackFileError::Refused {
        file: "trpg-app.pack".to_owned(),
        error: shuyi::assets::pack::PackError::NotAPack,
    };
    for e in [unreadable, refused] {
        let text = pack_error(&e);
        let mut lines = text.lines();
        let first = lines.next().expect("a first line");
        assert!(first.contains("trpg-app.pack"), "{first}");
        assert!(first.contains("Download the game again"), "{first}");
        assert!(!first.contains("bake"), "{first}");
        assert!(
            lines.any(|line| line == e.to_string()),
            "the engine's text follows: {text}"
        );
    }
}
