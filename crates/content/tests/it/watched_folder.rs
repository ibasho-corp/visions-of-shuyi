//! The build script's private checkout folder (ticket 1511): made dated
//! before any build, so the build after the one that made it has nothing
//! to do, and a folder already there is left as it is.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

#[path = "../../src/watched_folder.rs"]
mod build_folder;

use build_folder::{MADE, make_dated};

/// A folder of its own for test `name`, not there yet.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "trpg-content-watched-folder-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// When `folder` was last changed.
fn changed(folder: &std::path::Path) -> SystemTime {
    fs::metadata(folder)
        .and_then(|meta| meta.modified())
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
}

/// A missing folder is made, empty, and dated [`MADE`], before the run
/// that made it started: cargo sees no change from the making.
#[test]
fn a_missing_folder_is_made_empty_and_dated_before_any_build() {
    let root = scratch("missing");
    let folder = root.join("assets-private");
    let started = SystemTime::now();
    make_dated(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    assert!(folder.is_dir(), "{} isn't made", folder.display());
    assert_eq!(
        fs::read_dir(&folder).map(Iterator::count).ok(),
        Some(0),
        "{} isn't empty",
        folder.display()
    );
    let dated = changed(&folder);
    assert_eq!(dated, SystemTime::UNIX_EPOCH + MADE);
    assert!(
        dated < started,
        "{dated:?} isn't before the run, {started:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A folder already there keeps its time: a fetch into it still shows.
#[test]
fn a_folder_already_there_keeps_its_time() {
    let root = scratch("there");
    let folder = root.join("assets-private");
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    let before = changed(&folder);
    make_dated(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    assert_eq!(changed(&folder), before);
    assert!(
        before > SystemTime::UNIX_EPOCH + MADE + Duration::from_secs(1),
        "the folder's own time, {before:?}, is not the made one"
    );
    let _ = fs::remove_dir_all(&root);
}

/// Filling the made folder dates it then, so a watch on it sees a fetch.
#[test]
fn filling_the_made_folder_dates_it_again() {
    let root = scratch("filled");
    let folder = root.join("assets-private");
    make_dated(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    let file = folder.join("README.md");
    fs::write(&file, "fetched").unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    assert!(
        changed(&folder) > SystemTime::UNIX_EPOCH + MADE,
        "{} keeps the made time after a file came in",
        folder.display()
    );
    let _ = fs::remove_dir_all(&root);
}
