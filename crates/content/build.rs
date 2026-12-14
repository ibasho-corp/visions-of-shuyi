//! Rebuild when anything under `assets/` or `assets-test/` (the test files,
//! ADR-0057) changes. The same for `assets-private/game/` and
//! `assets-private/test/` when the `private-assets` feature embeds them
//! (ADR-0040), after checking that the first is there, and for
//! `assets-private/content/`, the game's content from the private
//! repository, embedded over `assets/` whenever it is there (ADR-0117).
//!
//! Also writes, into `OUT_DIR`, the tables of files that are the bundle's
//! layers (`shuyi_assets::Layer::table`), each every file of its folder but
//! the `README.md`s, which no build embeds (ADR-0105), sorted:
//! `bundle_files.rs` of `assets/`, `test_files.rs` of `assets-test/`,
//! `private_files.rs` and `private_test_files.rs` of the private folders
//! (empty without the feature), `content_files.rs` of the content (empty
//! without it, and without its `tests/`, the tests' own data, ADR-0118);
//! `playdate_files.rs`, `assets/` without the files
//! `playdate-bundle.txt` leaves out (ticket 1036), and
//! `playdate_left_out.rs`, the paths of those, in `assets/` or the content.
//!
//! Every list here is read by one parser, `src/demo_bundle.rs`'s `Plan`
//! (ticket 1288). The Playdate's, the writer's preview's and the trial's
//! only leave files out, so a `keep` or `swap` line in them stops the
//! build (`Plan::only_leaves_out`).
//!
//! The Playdate's table holds a one-bit picture in place of each PNG it
//! draws one-bit (ticket 1040, ADR-0085): `src/playdate_images.rs` says
//! which and how, and this converts them into `OUT_DIR/onebit/`.
//!
//! With the `private-assets` feature, `playdate_private_files.rs` is the
//! Playdate's private layer (ticket 1061): `assets-private/game/` the same
//! way, its pictures in `OUT_DIR/onebit-private/`, a touched-up `.1bit`
//! beside a PNG taken as it is. Without the feature it is empty.
//! `playdate_content_files.rs` is the content's the same way, its pictures
//! in `OUT_DIR/onebit-content/`.
//!
//! `demo_files.rs` and `demo_private_files.rs` are the Chapter 1 demo's
//! (ticket 0914, ADR-0119): `assets/` with the content over it, and
//! `assets-private/game/`, without
//! what `demo/bundle.txt` leaves out, cut as it says
//! (`src/demo_bundle.rs`), the cut copies in `OUT_DIR/demo/`. When an
//! export of the `demo` edition names `demo/` as `SHUYI_CONTENT`, the
//! build gets the `demo_edition` cfg and the bundle is those tables
//! instead of the whole of `assets/` and the content.
//! The demo is Chapter 1 of the content: without the checkout its tables
//! are empty and the `demo` edition doesn't build (ADR-0121).
//!
//! When an export of the `story-preview` edition (the writer's script
//! preview, ticket 0764) names `story-preview/` as `SHUYI_CONTENT`, every
//! table leaves out what `story-preview/bundle.txt` lists (the scripts):
//! the program holds no scene but the ones in the folder it reads.
//!
//! The writer trial's web preview (ticket 0771, ADR-0126) is the demo's
//! tables with what `story-trial/bundle.txt` lists (the scripts) left out:
//! its export names `story-trial/`, the build gets the `demo_edition` cfg
//! as the demo's does, and every table leaves out that list's paths, so
//! it holds only Chapter 1's names and characters and no script.
//!
//! The three editions are the table `EDITIONS`: each one's content root,
//! whether it gets the `demo_edition` cfg, and its list of what every
//! table leaves out, handed down to each table.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use shuyi_assets::bitmap::EXTENSION;
use shuyi_assets::bitmap::convert::png_pixels;

use demo_bundle::Plan;

/// The Playdate's one-bit pictures: which and how (the game's table, also
/// `trpg_content::playdate_images`).
#[path = "src/playdate_images.rs"]
#[allow(dead_code)] // the build uses only part of it
mod playdate_images;

/// The files of a layer's folder, on the engine's walk (ticket 1347).
#[path = "src/layer_files.rs"]
mod layer_files;

/// The private checkout's folder, made dated before any build (ticket
/// 1511).
#[path = "src/watched_folder.rs"]
mod watched_folder;

/// The demo's edition file (ticket 0914).
#[path = "src/edition.rs"]
mod edition;

/// What the demo embeds and how it is cut (ticket 0914), relative to this
/// crate.
#[path = "src/demo_bundle.rs"]
#[allow(dead_code)] // the build uses only part of it
mod demo_bundle;

/// The demo edition's content root, relative to this crate (ticket 0914).
const DEMO: &str = "demo";

/// Its list of what it leaves out and cuts.
const DEMO_LIST: &str = "demo/bundle.txt";

/// The writer's preview's content root, relative to this crate (ticket
/// 0764).
const PREVIEW: &str = "story-preview";

/// Its list of what it leaves out.
const PREVIEW_LIST: &str = "story-preview/bundle.txt";

/// The writer trial's web preview's content root, relative to this crate
/// (ticket 0771): the demo's tables, less its list.
const TRIAL: &str = "story-trial";

/// Its list of what it leaves out.
const TRIAL_LIST: &str = "story-trial/bundle.txt";

/// An edition this game's content build cuts (`shuyi.ron`'s `editions`),
/// picked by its content root, which its export names as `SHUYI_CONTENT`:
/// that root (relative to this crate), whether its build is the demo's
/// tables (the `demo_edition` cfg), and its list of what every table
/// leaves out, if any.
struct Edition(&'static str, bool, Option<&'static str>);

/// The editions (tickets 0914, 0764, 0771).
const EDITIONS: &[Edition] = &[
    Edition(DEMO, true, None),
    Edition(PREVIEW, false, Some(PREVIEW_LIST)),
    Edition(TRIAL, true, Some(TRIAL_LIST)),
];

/// The bought art, relative to this crate (ADR-0040).
const PRIVATE: &str = "../../assets-private/game";

/// The bought art of the test files, relative to this crate (ADR-0057).
const PRIVATE_TEST: &str = "../../assets-private/test";

/// The game's content from the private repository, relative to this crate
/// (ADR-0117): embedded over `assets/` whenever it is there.
const CONTENT: &str = "../../assets-private/content";

/// The private repository's checkout, relative to this crate (ADR-0040).
const CHECKOUT: &str = "../../assets-private";

/// The story's files, relative to this crate.
const ASSETS: &str = "../../assets";

/// The test files, relative to this crate (ADR-0057).
const TEST: &str = "../../assets-test";

/// The content's own test data (ADR-0118): what the tests of the real
/// content check it against, read from disk by them, never embedded.
const CONTENT_TESTS: &str = "tests";

/// What the Playdate build leaves out of `assets/` (ticket 1036).
const PLAYDATE_LIST: &str = "playdate-bundle.txt";

fn main() {
    println!("cargo:rerun-if-changed={ASSETS}");
    println!("cargo:rerun-if-changed={TEST}");
    println!("cargo:rerun-if-changed={PLAYDATE_LIST}");
    println!("cargo:rerun-if-changed={DEMO}");
    println!("cargo:rerun-if-changed={PREVIEW}");
    println!("cargo:rerun-if-changed={TRIAL}");
    println!("cargo:rerun-if-env-changed=SHUYI_CONTENT");
    println!("cargo::rustc-check-cfg=cfg(demo_edition)");
    let edition = std::env::var_os("SHUYI_CONTENT").map(|root| edition_of(&root));
    let demo = edition.is_some_and(|e| e.1);
    if demo {
        println!("cargo:rustc-cfg=demo_edition");
    }
    let left_out = edition.and_then(|e| e.2).map(read_leave_out);
    let private = std::env::var_os("CARGO_FEATURE_PRIVATE_ASSETS").is_some();
    if private {
        assert!(
            Path::new(PRIVATE).is_dir(),
            "the `private-assets` feature needs the bought art in assets-private/game/, \
             which isn't there. Fetch it with `cargo shuyi private-assets` (it needs \
             access to the private repository), or build without the feature to use \
             the public placeholders."
        );
        println!("cargo:rerun-if-changed={PRIVATE}");
        println!("cargo:rerun-if-changed={PRIVATE_TEST}");
    }
    let content = Path::new(CONTENT).is_dir();
    watch_content(content);
    write_file_tables(private, content, demo, left_out.as_ref());
}

/// The edition whose content root is `root`, of [`EDITIONS`].
fn edition_of(root: &std::ffi::OsStr) -> &'static Edition {
    let named = Path::new(root).canonicalize().ok();
    let is = |dir: &str| named.is_some() && named == Path::new(dir).canonicalize().ok();
    EDITIONS.iter().find(|e| is(e.0)).unwrap_or_else(|| {
        panic!(
            "SHUYI_CONTENT is {}, which is no edition's content root this game has: \
             crates/content/demo is the demo's, crates/content/story-preview the \
             writer's preview's, crates/content/story-trial the trial's web \
             preview's (shuyi.ron's `editions`)",
            Path::new(root).display()
        )
    })
}

/// The list at `path` (`demo_bundle::Plan::parse`).
fn read_plan(path: &str) -> Plan {
    let list = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {path}: {e}"));
    Plan::parse(&list).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The list at `path`, one that only leaves files out (the Playdate's, the
/// writer's preview's, the trial's): a `keep` or `swap` line in it stops
/// the build.
fn read_leave_out(path: &str) -> Plan {
    let plan = read_plan(path);
    plan.only_leaves_out()
        .unwrap_or_else(|e| panic!("{path}: {e}"));
    plan
}

/// Tells cargo when the content layer changes (ADR-0117): the content when
/// it is there. Else what a fetch that brings it changes, so the build that
/// follows has it: the checkout's git index, or the checkout's folder. A
/// path cargo watches must be there (while one is missing, cargo rebuilds
/// this crate on every build), so with no checkout at all this makes the
/// folder, empty and git-ignored, for `cargo shuyi private-assets` to clone
/// into, dated before any build: one made now would be newer than this
/// run, and the next build would run this again and relink the game's tool
/// program under a server running it (ticket 1511). The test that every
/// layer is its folder (`bundle.rs`) catches a build that still missed one.
fn watch_content(content: bool) {
    if content {
        println!("cargo:rerun-if-changed={CONTENT}");
        return;
    }
    let checkout = Path::new(CHECKOUT);
    // A read-only tree can't have it: then nothing is watched. A folder
    // made but not dated costs one more build, as before 1511.
    let _ = watched_folder::make_dated(checkout);
    let index = checkout.join(".git/index");
    if index.is_file() {
        println!("cargo:rerun-if-changed={CHECKOUT}/.git/index");
    } else if checkout.is_dir() {
        println!("cargo:rerun-if-changed={CHECKOUT}");
    }
}

/// Writes the tables (see the top of this file). Each is a `&[(path,
/// bytes)]` expression with one `(path, include_bytes!(…))` per file,
/// sorted by path (`/`-separated, relative to its folder), so the bundle can
/// binary-search it (`shuyi_embed::table_source`). With `private`, the private layers too
/// ([`playdate_table`], [`whole_table`]); with `content`, the content's;
/// without, they are empty. Every table leaves out what `out`, the list of
/// the writer's preview or the trial's, leaves out.
fn write_file_tables(private: bool, content: bool, demo: bool, out: Option<&Plan>) {
    let files = files_of(ASSETS);
    let content_files = if content {
        files_of(CONTENT)
    } else {
        Vec::new()
    };
    let mut both: Vec<String> = files.iter().chain(&content_files).cloned().collect();
    both.sort_unstable();
    both.dedup();
    if let (Some(plan), true) = (out, content) {
        plan.left_out(&both, None)
            .unwrap_or_else(|e| panic!("the edition's list of what it leaves out: {e}"));
    }
    let list = read_leave_out(PLAYDATE_LIST);
    let left_out = list
        .left_out(&both, None)
        .unwrap_or_else(|e| panic!("{PLAYDATE_LIST}: {e}"));
    let kept: Vec<String> = files
        .iter()
        .filter(|f| !left_out.contains(f))
        .cloned()
        .collect();
    let read = |path: &str| std::fs::read_to_string(Path::new(ASSETS).join(path)).ok();
    let one_bit = convert_pictures(ASSETS, "onebit", &kept, read);
    let as_is = |path: &String| as_is(ASSETS, path);
    let playdate = |path: &String| -> PathBuf {
        if one_bit.contains(path) {
            out_dir().join(one_bit_file("onebit", path))
        } else {
            as_is(path)
        }
    };
    write_out("bundle_files.rs", &table(files.iter(), as_is, out));
    write_out("playdate_files.rs", &table(kept.iter(), playdate, out));
    write_out("test_files.rs", &whole_table(TEST, out));
    let empty = || String::from("&[]\n");
    let (playdate_content, own) = if content {
        let below = Below {
            folders: &[ASSETS],
            files: &files,
        };
        (
            playdate_table(CONTENT, "onebit-content", &list, &below, out),
            whole_table(CONTENT, out),
        )
    } else {
        (empty(), empty())
    };
    write_out("playdate_content_files.rs", &playdate_content);
    write_out("content_files.rs", &own);
    let (playdate_private, game, test) = if private {
        let below = Below {
            folders: &[CONTENT, ASSETS],
            files: &both,
        };
        (
            playdate_table(PRIVATE, "onebit-private", &list, &below, out),
            whole_table(PRIVATE, out),
            whole_table(PRIVATE_TEST, out),
        )
    } else {
        (empty(), empty(), empty())
    };
    write_out("playdate_private_files.rs", &playdate_private);
    write_out("private_files.rs", &game);
    write_out("private_test_files.rs", &test);
    write_out(
        "playdate_left_out.rs",
        &shuyi_embed::paths_source(&left_out),
    );
    if content {
        write_demo(&both, &content_files, private, out);
    } else {
        write_no_demo(demo);
    }
}

/// The demo's tables without the content (ADR-0117): empty. The demo is
/// Chapter 1 of the game's content, so a build without the checkout (a
/// fork) has none, and an export of the demo edition needs the checkout.
fn write_no_demo(demo: bool) {
    assert!(
        !demo,
        "the demo edition is Chapter 1 of the game's content, which isn't in          assets-private/content/. Fetch it with `cargo shuyi private-assets` (it needs          access to the private repository)."
    );
    write_out(
        "demo_files.rs",
        "&[]
",
    );
    write_out(
        "demo_private_files.rs",
        "&[]
",
    );
}

/// Writes the demo's tables (ticket 0914): `demo_files.rs` of `assets/`
/// with the content over it (`files`, both sorted; `content`, those the
/// content has, sorted, each read from there) and the edition's file,
/// `demo_private_files.rs` of `assets-private/game/` with `private` (empty
/// without), each without what `demo/bundle.txt` leaves out, the files it
/// cuts written cut into `OUT_DIR/demo/` and `OUT_DIR/demo-private/`, and
/// without what `out` (the trial's list) leaves out.
fn write_demo(files: &[String], content: &[String], private: bool, out: Option<&Plan>) {
    let mut plan = read_plan(DEMO_LIST);
    let mut art = if private {
        files_of(PRIVATE)
    } else {
        Vec::new()
    };
    plan.left_out(files, private.then_some(&art[..]))
        .unwrap_or_else(|e| panic!("{DEMO_LIST}: {e}"));
    let folder = |path: &str| {
        if content.binary_search_by(|f| f.as_str().cmp(path)).is_ok() {
            CONTENT
        } else {
            ASSETS
        }
    };
    plan.hold(files, |path| {
        std::fs::read_to_string(Path::new(folder(path)).join(path)).ok()
    });
    let edition = edition::EDITION_FILE.to_owned();
    let mut kept: Vec<String> = files
        .iter()
        .filter(|f| !plan.leaves_out(f))
        .cloned()
        .collect();
    kept.push(edition.clone());
    kept.sort_unstable();
    write_out(&format!("demo/{edition}"), edition::DEMO);
    let source = |path: &String| -> PathBuf {
        if *path == edition {
            out_dir().join(format!("demo/{edition}"))
        } else {
            demo_copy(&plan, folder(path), "demo", path)
        }
    };
    write_out("demo_files.rs", &table(kept.iter(), source, out));
    art.retain(|f| !plan.leaves_out(f));
    let source = |path: &String| demo_copy(&plan, PRIVATE, "demo-private", path);
    write_out("demo_private_files.rs", &table(art.iter(), source, out));
}

/// Where the demo's table reads the file at `path` in `folder`: the file,
/// or its cut copy (`Plan::rewrite`), written into `OUT_DIR`'s
/// folder `dir`.
fn demo_copy(plan: &Plan, folder: &str, dir: &str, path: &String) -> PathBuf {
    let Ok(text) = std::fs::read_to_string(Path::new(folder).join(path)) else {
        return as_is(folder, path);
    };
    let shown = folder.trim_start_matches("../../");
    match plan.rewrite(path, &text) {
        Ok(Some(cut)) => {
            write_out(&format!("{dir}/{path}"), &cut);
            out_dir().join(format!("{dir}/{path}"))
        }
        Ok(None) => as_is(folder, path),
        Err(e) => panic!("{DEMO_LIST}: {shown}/{e}"),
    }
}

/// The file at `path` in `folder`, as it is.
fn as_is(folder: &str, path: &String) -> PathBuf {
    crate_dir().join(folder).join(path)
}

/// The table of every file in `folder`; empty if it isn't there, as
/// `assets-private/test/` may not be, without what `out` leaves out.
fn whole_table(folder: &str, out: Option<&Plan>) -> String {
    let files = if Path::new(folder).is_dir() {
        files_of(folder)
    } else {
        Vec::new()
    };
    table(files.iter(), |path| as_is(folder, path), out)
}

/// The layers a Playdate layer lies over, for the battler sidecars it
/// doesn't have: their folders, in the order they are read, and their
/// files (sorted).
struct Below<'a> {
    folders: &'a [&'static str],
    files: &'a [String],
}

/// The Playdate's table of a layer over `assets/`, the folder `layer`: the
/// bought art in `assets-private/game/` (ticket 1061) or the content in
/// `assets-private/content/` (ADR-0117). Every file but those `list` (the
/// Playdate's) and `out` leave out, each picture the Playdate draws one-bit converted into `OUT_DIR`'s
/// folder `dir`, or, when a touched-up `<stem>.1bit` lies beside the PNG
/// (ticket 1042), that file as it is. A fighter's scale is its sidecar's
/// here, else the one in the layers `below`, as the layered bundle reads it.
fn playdate_table(
    layer: &'static str,
    dir: &str,
    list: &Plan,
    below: &Below<'_>,
    out: Option<&Plan>,
) -> String {
    let mut files = files_of(layer);
    files.retain(|path| !list.leaves_out(path));
    let touched = playdate_images::touch_ups(&files);
    files.retain(|path| !touched.values().any(|file| file == path));
    let mut to_convert: Vec<String> = files
        .iter()
        .filter(|path| !touched.contains_key(*path))
        .cloned()
        .collect();
    to_convert.extend(
        below
            .files
            .iter()
            .filter(|path| is_sidecar(path) && files.binary_search(path).is_err())
            .cloned(),
    );
    let read = |path: &str| {
        std::iter::once(layer)
            .chain(below.folders.iter().copied())
            .find_map(|folder| std::fs::read_to_string(Path::new(folder).join(path)).ok())
    };
    let one_bit = convert_pictures(layer, dir, &to_convert, read);
    let source = |path: &String| -> PathBuf {
        if let Some(file) = touched.get(path) {
            as_is(layer, file)
        } else if one_bit.contains(path) {
            out_dir().join(one_bit_file(dir, path))
        } else {
            as_is(layer, path)
        }
    };
    table(files.iter(), source, out)
}

/// Whether `path` is a battler sidecar (`battlers/<name>.ron`), which sets
/// a fighter's scale.
fn is_sidecar(path: &str) -> bool {
    path.strip_prefix("battlers/")
        .and_then(|name| name.rsplit_once('.'))
        .is_some_and(|(name, ext)| !name.contains('/') && ext.eq_ignore_ascii_case("ron"))
}

/// The table expression of `files`, each read from its `source`, but those
/// `out` (the writer's preview's list or the trial's, in its build) leaves
/// out.
fn table<'a>(
    files: impl Iterator<Item = &'a String>,
    source: impl Fn(&String) -> PathBuf,
    out: Option<&Plan>,
) -> String {
    let entries: Vec<shuyi_embed::Entry> = files
        .filter(|path| !out.is_some_and(|plan| plan.leaves_out(path)))
        .map(|path| shuyi_embed::Entry {
            path: path.clone(),
            file: source(path),
        })
        .collect();
    shuyi_embed::table_source(&entries)
}

/// Where in `OUT_DIR`, below its folder `dir`, the one-bit picture of the
/// PNG at `path` goes.
fn one_bit_file(dir: &str, path: &str) -> String {
    let stem = path.rsplit_once('.').map_or(path, |(stem, _)| stem);
    format!("{dir}/{stem}.{EXTENSION}")
}

/// Converts each picture of `files` (in the folder `folder`) the Playdate
/// draws one-bit into `OUT_DIR`'s folder `dir` ([`one_bit_file`]),
/// returning their paths. `read` gives a battler sidecar's text.
fn convert_pictures(
    folder: &str,
    dir: &str,
    files: &[String],
    read: impl Fn(&str) -> Option<String>,
) -> BTreeSet<String> {
    let shown = folder.trim_start_matches("../../");
    let jobs = playdate_images::jobs(files, read).unwrap_or_else(|e| panic!("{shown}/{e}"));
    for job in &jobs {
        let fail = |e: String| -> ! { panic!("{shown}/{}: {e}", job.path) };
        let png =
            std::fs::read(Path::new(folder).join(job.path)).unwrap_or_else(|e| fail(e.to_string()));
        let (width, height, rgba) = png_pixels(&png).unwrap_or_else(|e| fail(e));
        let file = playdate_images::make(width, height, &rgba, job).unwrap_or_else(|e| fail(e));
        let out = out_dir().join(one_bit_file(dir, job.path));
        if let Some(folder) = out.parent() {
            std::fs::create_dir_all(folder)
                .unwrap_or_else(|e| panic!("making {}: {e}", folder.display()));
        }
        std::fs::write(&out, file).unwrap_or_else(|e| panic!("writing {}: {e}", out.display()));
    }
    jobs.iter().map(|job| job.path.to_string()).collect()
}

/// Cargo's `OUT_DIR`.
fn out_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_else(|| panic!("cargo sets OUT_DIR")))
}

/// This crate's folder, absolute, as an `include_bytes!` in `OUT_DIR` needs.
fn crate_dir() -> PathBuf {
    PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|| panic!("cargo sets CARGO_MANIFEST_DIR")),
    )
}

/// Writes `contents` to the file `name` in `OUT_DIR`, making its folder.
fn write_out(name: &str, contents: &str) {
    let out = out_dir().join(name);
    if let Some(folder) = out.parent() {
        std::fs::create_dir_all(folder)
            .unwrap_or_else(|e| panic!("making {}: {e}", folder.display()));
    }
    std::fs::write(&out, contents).unwrap_or_else(|e| panic!("writing {}: {e}", out.display()));
}

/// The paths of the files of the layer `folder`, sorted, but the
/// `README.md`s and the content's [`CONTENT_TESTS`]
/// ([`layer_files::layer_files`]): the build fails on a name that isn't
/// UTF-8 or two that differ only by case.
fn files_of(folder: &str) -> Vec<String> {
    let tests = format!("{CONTENT_TESTS}/**");
    let skip: &[&str] = if folder == CONTENT { &[&tests] } else { &[] };
    layer_files::layer_files(Path::new(folder), skip)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.trim_start_matches("../../")))
}
