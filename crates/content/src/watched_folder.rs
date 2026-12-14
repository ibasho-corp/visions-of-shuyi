//! A folder `build.rs` watches before it exists (ticket 1511), for
//! `build.rs` and for the test of it. Not a module of the crate: both
//! include it by path.
//!
//! Cargo rebuilds a build script's crate on every build while a path it
//! watches is missing, so the script makes the folder. Cargo then compares
//! the folder's time with when the script's run started, and a folder made
//! during the run is newer: the next build runs the script again and
//! relinks everything on the crate, the game's tool program too, which a
//! worktree's MCP server may be running then. A folder [`make_dated`]
//! makes is dated before any build, so the next build has nothing to do.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

/// The time a folder [`make_dated`] makes carries, since the Unix epoch:
/// 2000-01-01, before any build.
pub const MADE: Duration = Duration::from_secs(946_684_800);

/// Makes `folder`, empty, if it isn't there, dated [`MADE`]. A folder
/// already there is left as it is. Something filling it later (a clone)
/// dates it then, so a watch on it still sees that.
pub fn make_dated(folder: &Path) -> io::Result<()> {
    if folder.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(folder)?;
    open_folder(folder)?.set_modified(SystemTime::UNIX_EPOCH + MADE)
}

/// `folder`, open to set its times.
#[cfg(windows)]
fn open_folder(folder: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    /// `FILE_WRITE_ATTRIBUTES`: the right to set a file's times.
    const WRITE_ATTRIBUTES: u32 = 0x0100;
    /// `FILE_FLAG_BACKUP_SEMANTICS`: what opens a folder as a file.
    const BACKUP_SEMANTICS: u32 = 0x0200_0000;
    OpenOptions::new()
        .access_mode(WRITE_ATTRIBUTES)
        .custom_flags(BACKUP_SEMANTICS)
        .open(folder)
}

/// `folder`, open to set its times.
#[cfg(not(windows))]
fn open_folder(folder: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).open(folder)
}
