//! What the game builds Shuyi Engine from, and its local checkout
//! (ADR-0063 §8, ADR-0148).
//!
//! The game builds on a **release** of the engine: each engine crate in the
//! root `Cargo.toml`'s `[workspace.dependencies]` asks for the one exact
//! version, and `Cargo.lock` takes it from crates.io. Between two releases
//! it may build on a **commit** of the engine's `main`: a committed
//! `[patch.crates-io]` at the end of `Cargo.toml` takes the same crates from
//! git, and `shuyi-engine.rev` names the commit for as long as the patch is
//! there. `cargo xtask engine-pin` writes either, and `--check` (in CI)
//! fails when the files disagree or when the pin ledger,
//! `docs/engine/pins.md`, has no section for the pin (ADR-0096). `--report`
//! runs the engine watcher (`trpg-engine-watch`) here: what the
//! `engine-pin` issue says.
//!
//! `cargo xtask engine` clones the engine into `shuyi-engine/` and writes
//! `.cargo/engine-patch.toml`, a `[patch]` that `.cargo/config.toml`
//! includes when it is there, and that wins over `Cargo.toml`'s: the game
//! then builds on the checkout, so one working copy edits both. Both are
//! git-ignored, so CI never uses the patch. While it is on, `Cargo.lock`
//! names the checkout; `cargo xtask engine --off` takes it away before a
//! commit.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

use trpg_engine_watch::pin::{self, Pin, is_engine_line, parse_version};
use trpg_engine_watch::{Run, fetch, ledger, markdown, render};

pub use trpg_engine_watch::pin::{CRATES, REV_FILE, URL, parse_rev};

/// The checkout's folder, from the repository's root.
pub const CHECKOUT: &str = "shuyi-engine";
/// The `[patch]` that points the build at the checkout.
pub const PATCH_FILE: &str = ".cargo/engine-patch.toml";
/// Where a crate of a release comes from, in `Cargo.lock`.
const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";
/// How the block starts that builds the game on a commit. It is the last
/// thing in `Cargo.toml`.
const PATCH_HEAD: &str = "\n# The engine between two releases (ADR-0148): `cargo xtask engine-pin` writes\n\
# this block and takes it away. Don't edit it.\n[patch.crates-io]\n";

pub const USAGE: &str = "usage: cargo xtask engine [--off]\n       \
cargo xtask engine-pin [<version> | <commit> | --check [--offline] | --report]\n\n\
engine        clone Shuyi Engine at the pinned release or commit into shuyi-engine/ (a checkout\n              \
that is there already is fetched and left where it is) and build the game on it\n\
engine --off  build the game on the pin again; do this before committing\n\
engine-pin <version>  build on that release from crates.io (0.2.0), without a patch\n\
engine-pin <commit>   build on that commit of the engine's main, with a patch\n\
engine-pin    the same, for the commit the checkout is at\n\
engine-pin --check  fail when Cargo.toml, Cargo.lock and shuyi-engine.rev disagree, or when\n              \
docs/engine/pins.md lacks this pin's section or a decision (ADR-0096)\n\
engine-pin --report the engine PRs a move would pass, sorted, and whether one is due: what the\n              \
engine-pin issue says (ADR-0096)";

/// `manifest` without the block that builds on a commit.
fn without_patch(manifest: &str) -> Result<&str, String> {
    let Some((before, block)) = manifest.split_once(PATCH_HEAD) else {
        return Ok(manifest);
    };
    match block.lines().find(|line| !is_engine_line(line)) {
        None => Ok(before),
        Some(line) => Err(format!(
            "Cargo.toml: `{line}` is after the engine's patch, which must end the file: move it up"
        )),
    }
}

/// `manifest` with the game building on `pin`: each engine crate's version,
/// and the patch for a commit. Fails when what is there isn't as this
/// writes it.
pub fn pinned(manifest: &str, pin: &Pin) -> Result<String, String> {
    let mut out = String::with_capacity(manifest.len());
    for line in without_patch(manifest)?.split_inclusive('\n') {
        let asked = line
            .split_once("version = \"=")
            .filter(|_| is_engine_line(line))
            .and_then(|(before, after)| Some((before, after.split_once('"')?.1)));
        match asked {
            // Writing to a `String` can't fail.
            Some((before, rest)) => {
                let _ = write!(out, "{before}version = \"={}\"{rest}", pin.version());
            }
            None => out.push_str(line),
        }
    }
    if let Pin::Commit { rev, .. } = pin {
        out.push_str(PATCH_HEAD);
        for (name, _) in CRATES {
            let _ = writeln!(out, "{name} = {{ git = \"{URL}\", rev = \"{rev}\" }}");
        }
    }
    match pin::of_manifest(&out) {
        Ok(at) if at == *pin => Ok(out),
        Ok(at) => Err(format!(
            "Cargo.toml: an engine line this command didn't write keeps the game on {}",
            at.name()
        )),
        Err(problems) => Err(problems.join("\n")),
    }
}

/// An engine package in `Cargo.lock`.
#[derive(Debug, PartialEq, Eq)]
pub struct Locked {
    pub name: String,
    pub version: String,
    /// `None` for a path, which is what the local checkout's patch makes.
    pub source: Option<String>,
}

/// Every engine package in `lock`: [`CRATES`] and the engine's others they
/// bring (`shuyi-ecs`).
pub fn lock_sources(lock: &str) -> Vec<Locked> {
    lock.split("[[package]]")
        .filter_map(|block| {
            let field = |key: &str| {
                block.lines().find_map(|line| {
                    let value = line.strip_prefix(key)?.strip_prefix(" = \"")?;
                    value.strip_suffix('"').map(str::to_owned)
                })
            };
            let name = field("name").filter(|n| n == "shuyi" || n.starts_with("shuyi-"))?;
            Some(Locked {
                name,
                version: field("version")?,
                source: field("source"),
            })
        })
        .collect()
}

/// What disagrees between the root manifest, the pin file's text (`None`
/// without the file) and the lock file. With the local checkout on
/// (`local`), the lock names the checkout and isn't checked.
pub fn problems(rev_file: Option<&str>, manifest: &str, lock: &str, local: bool) -> Vec<String> {
    let pin = match pin::of_manifest(manifest) {
        Ok(pin) => pin,
        Err(found) => return found,
    };
    let mut out = Vec::new();
    let again = format!("run `cargo xtask engine-pin {}`", pin.name());
    match (&pin, rev_file.map(str::trim)) {
        (Pin::Release(version), Some(_)) => out.push(format!(
            "{REV_FILE}: the game builds on the release {version}, without a patch, so there is no commit to name: {again}"
        )),
        (Pin::Commit { rev, .. }, file) if file != Some(rev) => out.push(format!(
            "{REV_FILE}: names {}, and Cargo.toml's patch {rev}: {again}",
            file.unwrap_or("nothing (no file)")
        )),
        _ => {}
    }
    if local {
        return out;
    }
    let want = match &pin {
        Pin::Release(_) => REGISTRY.to_owned(),
        Pin::Commit { rev, .. } => format!("git+{URL}?rev={rev}#{rev}"),
    };
    let locked = lock_sources(lock);
    for (name, _) in CRATES {
        if !locked.iter().any(|l| l.name == name) {
            out.push(format!("Cargo.lock: no `{name}`"));
        }
    }
    for Locked {
        name,
        version,
        source,
    } in &locked
    {
        match source {
            None => out.push(format!(
                "Cargo.lock: `{name}` is the local checkout's: run `cargo xtask engine --off` and commit the lock it writes"
            )),
            Some(source) if *source != want || version != pin.version() => out.push(format!(
                "Cargo.lock: `{name}` is {version} from {source}, not {} from {want}: {again}",
                pin.version()
            )),
            Some(_) => {}
        }
    }
    out
}

/// The `[patch]` that builds the game on the checkout.
pub fn patch_file() -> String {
    let mut out = format!(
        "# Written by `cargo xtask engine` (ticket 1131): build the game on the\n\
         # checkout in {CHECKOUT}/. `cargo xtask engine --off` removes it.\n\
         [patch.crates-io]\n"
    );
    for (name, dir) in CRATES {
        // Writing to a `String` can't fail.
        let _ = writeln!(out, "{name} = {{ path = \"{CHECKOUT}/{dir}\" }}");
    }
    out
}

/// Runs `git <args>` in `dir`: its output, or what it printed as the error.
/// It never stops to ask for a password on the terminal.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|e| format!("spawn git: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// Lets Cargo write `Cargo.lock` again for the manifests as they are.
fn relock(root: &Path) -> Result<(), String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--quiet"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("spawn cargo: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

fn read(root: &Path, file: &str) -> Result<String, String> {
    fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))
}

/// What is wrong with the pin ledger, `docs/engine/pins.md` (ADR-0096 §6):
/// its last section isn't `pin`, a row has no decision, or an
/// `adopt → NNNN` names no ticket.
fn ledger_problems(root: &Path, pin: &Pin) -> Vec<String> {
    let found = fetch::ledger(root).and_then(|sections| {
        let ids = fetch::ticket_ids(root)?;
        Ok(ledger::problems(&sections, pin, &ids))
    });
    found.unwrap_or_else(|e| vec![e])
}

/// What GitHub says is wrong with the ledger's last section: a row with only
/// a `fixed:` for an engine PR that also adds public items, or no row for an
/// engine PR the move passed with a `Breaking:` or `Behaviour:` line (ticket
/// 1254). Apart from [`check`] because it asks `gh`, and no test reaches the
/// network.
fn gain_problems(root: &Path) -> Vec<String> {
    let found = fetch::ledger(root).and_then(|sections| {
        let Some(last) = sections.last() else {
            return Ok(Vec::new());
        };
        let at = fetch::pin(root)?.git_ref();
        let both = fetch::breaking_and_new(&ledger::fixed_only(last), &at)?;
        let mut found = ledger::gains_undecided(last, &both);
        found.extend(ledger::missing_rows(last, &fetch::unrowed_marked(last)?));
        Ok(found)
    });
    found.unwrap_or_else(|e| vec![e])
}

/// `engine-pin --check` as CI runs it: [`check`], then [`gain_problems`].
pub fn check_with_gains(root: &Path) -> Result<String, Vec<String>> {
    let said = check(root)?;
    let found = gain_problems(root);
    if found.is_empty() {
        Ok(said)
    } else {
        Err(found)
    }
}

/// `engine-pin --report`: the engine watcher's report (ADR-0096), as the
/// `engine-pin` issue would say it.
///
/// Not covered by mutation testing (`#[mutants::skip]`): it only joins the
/// watcher's `gh` calls to its renderer, which `trpg-engine-watch` tests.
#[mutants::skip]
pub fn watch_report(root: &Path) -> Result<String, String> {
    let watch = fetch::watch(root, fetch::now())?;
    let run = Run {
        trigger: "manual".to_owned(),
        ..Run::default()
    };
    let rendered = render(&watch.report, &watch.ledger, &watch.open_ids, &run);
    Ok(markdown(&watch.report, rendered.as_ref()))
}

/// `engine-pin --check`, without what needs the network.
pub fn check(root: &Path) -> Result<String, Vec<String>> {
    let local = root.join(PATCH_FILE).exists();
    let mut found = files_problems(root, local);
    let pin = fetch::pin(root).map_err(|_| found.clone())?;
    found.extend(ledger_problems(root, &pin));
    if !found.is_empty() {
        return Err(found);
    }
    Ok(format!(
        "engine-pin: OK, at {}, and {} has its section{}",
        pin.name(),
        ledger::PATH,
        if local {
            " (the local checkout is on: Cargo.lock not checked)"
        } else {
            ""
        }
    ))
}

/// [`problems`] of the files at `root`.
fn files_problems(root: &Path, local: bool) -> Vec<String> {
    let files = read(root, "Cargo.toml").and_then(|m| Ok((m, read(root, "Cargo.lock")?)));
    match files {
        Ok((manifest, lock)) => {
            let rev = fs::read_to_string(root.join(REV_FILE)).ok();
            problems(rev.as_deref(), &manifest, &lock, local)
        }
        Err(e) => vec![e],
    }
}

/// The commit the checkout is at, with nothing left to commit.
fn checkout_head(root: &Path) -> Result<String, String> {
    let checkout = root.join(CHECKOUT);
    if !checkout.join(".git").exists() {
        return Err(format!(
            "{CHECKOUT}/ isn't there: give a version or a commit, or run `cargo xtask engine` first"
        ));
    }
    let changes = git(&checkout, &["status", "--porcelain"])?;
    if !changes.is_empty() {
        return Err(format!(
            "{CHECKOUT}/ has changes that aren't committed:\n{changes}\ncommit and push them, then run this again"
        ));
    }
    git(&checkout, &["rev-parse", "HEAD"])
}

/// The pin of the engine commit `rev`, whose root manifest is `manifest`:
/// the game asks for the version that commit's crates have, or Cargo leaves
/// the patch unused.
fn commit_pin(rev: String, manifest: &str) -> Result<Pin, String> {
    let version = pin::workspace_version(manifest)
        .ok_or_else(|| format!("the engine's Cargo.toml at {rev} names no workspace version"))?;
    Ok(Pin::Commit {
        version: version.to_owned(),
        rev,
    })
}

/// What `engine-pin <wanted>` moves to. `on_main` says whether the engine's
/// `main` holds a commit, `manifest_at` gives its root manifest there.
fn wanted_pin(
    root: &Path,
    wanted: Option<&str>,
    on_main: impl Fn(&str) -> Result<bool, String>,
    manifest_at: impl Fn(&str) -> Result<String, String>,
) -> Result<Pin, String> {
    let rev = match wanted {
        Some(version) if parse_version(version).is_some() => {
            return Ok(Pin::Release(version.to_owned()));
        }
        Some(commit) => {
            parse_rev(commit).map_err(|e| format!("{e}; a release is `X.Y.Z`, as in 0.1.0"))?
        }
        None => checkout_head(root)?,
    };
    // A squash merge leaves the PR branch's commits off `main`, and the
    // branch may be deleted: only a commit on `main` stays fetchable.
    if !on_main(&rev)? {
        return Err(format!(
            "commit {rev} isn't on the engine's main: merge its PR and pin the commit that leaves on main"
        ));
    }
    let manifest = manifest_at(&rev)?;
    commit_pin(rev, &manifest)
}

/// Writes `text` to `file`, or removes the file for `None`.
fn put(root: &Path, file: &str, text: Option<&str>) -> Result<(), String> {
    let path = root.join(file);
    match text {
        Some(text) => fs::write(path, text),
        None if path.exists() => fs::remove_file(path),
        None => Ok(()),
    }
    .map_err(|e| format!("{file}: {e}"))
}

/// Puts the three files at `to`, or leaves them all as they were. `relock`
/// writes `Cargo.lock` for the new manifest.
fn move_to(
    root: &Path,
    to: &Pin,
    relock: impl Fn(&Path) -> Result<(), String>,
) -> Result<(), String> {
    const FILES: [&str; 3] = ["Cargo.toml", "Cargo.lock", REV_FILE];
    let old = FILES.map(|file| fs::read_to_string(root.join(file)).ok());
    let manifest = pinned(&read(root, "Cargo.toml")?, to)?;
    let rev = match to {
        Pin::Release(_) => None,
        Pin::Commit { rev, .. } => Some(format!("{rev}\n")),
    };
    let moved = put(root, "Cargo.toml", Some(&manifest))
        .and_then(|()| put(root, REV_FILE, rev.as_deref()))
        .and_then(|()| relock(root))
        .and_then(|()| match files_problems(root, false) {
            found if found.is_empty() => Ok(()),
            found => Err(found.join("\n")),
        });
    if let Err(e) = moved {
        for (file, text) in FILES.iter().zip(&old) {
            put(root, file, text.as_deref())?;
        }
        return Err(format!(
            "Cargo can't build on {}; nothing changed\n  {e}",
            to.name()
        ));
    }
    Ok(())
}

/// `engine-pin [<version> | <commit>]`: that release, that commit, or the
/// commit the checkout is at.
pub fn pin(root: &Path, wanted: Option<&str>) -> Result<String, String> {
    if root.join(PATCH_FILE).exists() {
        return Err(
            "the local checkout is on, so Cargo.lock can't name the pin: run `cargo xtask engine --off` first"
                .to_owned(),
        );
    }
    let to = wanted_pin(
        root,
        wanted,
        |rev| fetch::holds("main", rev),
        |rev| fetch::engine_file("Cargo.toml", rev),
    )?;
    move_to(root, &to, relock)?;
    Ok(format!(
        "the game builds on Shuyi Engine {}: run `cargo xtask skill-pack` (it builds with the new \
         pin) and commit Cargo.toml, Cargo.lock and {REV_FILE} (there only for a commit) with what \
         it writes and your change",
        match &to {
            Pin::Release(version) => format!("{version} from crates.io"),
            Pin::Commit { rev, version } => format!("{rev} (version {version}, with a patch)"),
        }
    ))
}

/// Why the game can't build on a checkout whose root manifest is `engine`,
/// if it can't: Cargo takes a patch only for the version the game asks for.
fn other_version(engine: &str, pin: &Pin) -> Option<String> {
    let version = pin::workspace_version(engine).unwrap_or("none");
    (version != pin.version()).then(|| {
        format!(
            "{CHECKOUT}/ is the engine's version {version} and the game asks for {}, so Cargo wouldn't \
             build on it: check out a commit of {} there, or move the game first (`cargo xtask engine-pin`)",
            pin.version(),
            pin.version()
        )
    })
}

/// `engine [--off]`.
pub fn checkout(root: &Path, off: bool) -> Result<String, String> {
    let patch = root.join(PATCH_FILE);
    if off {
        if patch.exists() {
            fs::remove_file(&patch).map_err(|e| format!("{PATCH_FILE}: {e}"))?;
        }
        relock(root)?;
        return Ok(format!(
            "the game builds on its pin again (Cargo.lock names it); {CHECKOUT}/ is kept"
        ));
    }
    let pin = fetch::pin(root)?;
    let (name, git_ref) = (pin.name(), pin.git_ref());
    let dir = root.join(CHECKOUT);
    let at = if dir.join(".git").exists() {
        git(&dir, &["fetch", "--quiet", "--tags", "origin"])?;
        let head = git(&dir, &["rev-parse", "HEAD"])?;
        if head == git(&dir, &["rev-parse", &format!("{git_ref}^{{commit}}")])? {
            format!("{CHECKOUT}/ is at the pin, {name}")
        } else {
            format!("{CHECKOUT}/ is at {head}, left as it is (the pin is {name})")
        }
    } else {
        if fs::read_dir(&dir).is_ok_and(|mut entries| entries.next().is_some()) {
            return Err(format!(
                "{CHECKOUT}/ has files but isn't a git checkout: move it away first"
            ));
        }
        git(
            root,
            &[
                "clone",
                "--quiet",
                "--config",
                "core.longpaths=true",
                URL,
                CHECKOUT,
            ],
        )?;
        git(&dir, &["checkout", "--quiet", "--detach", &git_ref])?;
        format!("{CHECKOUT}/ is a new clone at the pin, {name}")
    };
    if let Some(problem) = other_version(&read(&dir, "Cargo.toml")?, &pin) {
        return Err(problem);
    }
    fs::write(&patch, patch_file()).map_err(|e| format!("{PATCH_FILE}: {e}"))?;
    relock(root)?;
    Ok(format!(
        "{at}; the game builds on it now. Cargo.lock names the checkout while this is on: \
         `cargo xtask engine --off` before committing the game"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const REV: &str = "5aa0f666216b05db22b90776a60e608abc3c31ad";
    const OTHER: &str = "0123456789abcdef0123456789abcdef01234567";

    fn release(version: &str) -> Pin {
        Pin::Release(version.to_owned())
    }

    fn commit(rev: &str, version: &str) -> Pin {
        Pin::Commit {
            rev: rev.to_owned(),
            version: version.to_owned(),
        }
    }

    /// A root manifest whose engine lines ask for 0.1.0, without a patch.
    fn manifest() -> String {
        let mut out = String::from("[workspace.dependencies]\nserde = \"1\"\n");
        for (name, _) in CRATES {
            let _ = writeln!(
                out,
                "{name} = {{ version = \"=0.1.0\", default-features = false }}"
            );
        }
        out.push_str("other = { version = \"=0.1.0\" }\n\n[profile.dev]\ndebug = 1\n");
        out
    }

    fn on(pin: &Pin) -> String {
        pinned(&manifest(), pin).unwrap()
    }

    /// A lock with [`CRATES`] and one more engine crate at `version` from
    /// `source`.
    fn lock(version: &str, source: Option<&str>) -> String {
        let mut out = format!(
            "version = 4\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.0\"\nsource = \"{REGISTRY}\"\n"
        );
        for name in CRATES.map(|(name, _)| name).iter().chain(&["shuyi-ecs"]) {
            let _ = write!(
                out,
                "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n"
            );
            if let Some(source) = source {
                let _ = writeln!(out, "source = \"{source}\"");
            }
            out.push_str("dependencies = [\n \"serde\",\n]\n");
        }
        out
    }

    fn git_source(rev: &str) -> String {
        format!("git+{URL}?rev={rev}#{rev}")
    }

    /// An empty folder for one test.
    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("engine-pin-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_move_writes_the_versions_and_a_commit_s_patch_and_nothing_else() {
        // Another version than the game's: a commit the engine's release left.
        let there = on(&commit(REV, "0.2.0"));
        assert_eq!(pin::of_manifest(&there), Ok(commit(REV, "0.2.0")));
        assert!(there.contains("shuyi-ui = { version = \"=0.2.0\", default-features = false }\n"));
        assert!(there.contains("other = { version = \"=0.1.0\" }\n"));
        assert!(there.ends_with(&format!(
            "[patch.crates-io]\n{}",
            CRATES
                .map(|(name, _)| format!("{name} = {{ git = \"{URL}\", rev = \"{REV}\" }}\n"))
                .concat()
        )));
        // From one commit to the next there is still one patch.
        let next = pinned(&there, &commit(OTHER, "0.2.0")).unwrap();
        assert_eq!(next, there.replace(REV, OTHER));
        // And back to a release the file is as it was.
        assert_eq!(pinned(&next, &release("0.1.0")).unwrap(), manifest());
        assert_eq!(
            pinned(&next, &release("0.2.0")).unwrap(),
            on(&release("0.2.0"))
        );
    }

    #[test]
    fn a_move_refuses_a_manifest_it_did_not_write() {
        let to = release("0.2.0");
        let missing = manifest().replace("shuyi-cli = ", "unrelated = ");
        let err = pinned(&missing, &to).unwrap_err();
        assert!(err.contains("no `shuyi-cli`"), "{err}");
        // Something after the patch would go with it.
        let after = format!("{}\n[profile.x]\n", on(&commit(REV, "0.1.0")));
        let err = pinned(&after, &to).unwrap_err();
        assert!(err.contains("must end the file"), "{err}");
        // A patch by hand would stay, and win.
        let by_hand = on(&commit(REV, "0.1.0")).replace("Don't edit it.", "Mine.");
        let err = pinned(&by_hand, &to).unwrap_err();
        assert!(err.contains(&format!("keeps the game on {REV}")), "{err}");
    }

    #[test]
    fn a_commit_asks_for_the_version_its_workspace_has() {
        let engine = "[workspace.package]\nversion = \"0.3.1\"\n\n[workspace.dependencies]\nserde = { version = \"1\" }\n";
        assert_eq!(commit_pin(REV.to_owned(), engine), Ok(commit(REV, "0.3.1")));
        assert!(commit_pin(REV.to_owned(), "[workspace]\n").is_err());
        assert_eq!(other_version(engine, &commit(REV, "0.3.1")), None);
        let said = other_version(engine, &release("0.1.0")).unwrap();
        assert!(
            said.contains("version 0.3.1 and the game asks for 0.1.0"),
            "{said}"
        );
    }

    #[test]
    fn the_lock_gives_each_engine_package_its_version_and_source() {
        let sources = lock_sources(&lock("0.1.0", Some(REGISTRY)));
        assert_eq!(sources.len(), CRATES.len() + 1);
        assert_eq!(
            sources.last(),
            Some(&Locked {
                name: "shuyi-ecs".to_owned(),
                version: "0.1.0".to_owned(),
                source: Some(REGISTRY.to_owned()),
            })
        );
        assert!(
            lock_sources(&lock("0.1.0", None))
                .iter()
                .all(|l| l.source.is_none())
        );
    }

    #[test]
    fn a_release_or_a_patch_that_agrees_everywhere_is_no_problem() {
        let released = problems(
            None,
            &on(&release("0.2.0")),
            &lock("0.2.0", Some(REGISTRY)),
            false,
        );
        assert_eq!(released, Vec::<String>::new());
        let patched = problems(
            Some(&format!("{REV}\n")),
            &on(&commit(REV, "0.2.0")),
            &lock("0.2.0", Some(&git_source(REV))),
            false,
        );
        assert_eq!(patched, Vec::<String>::new());
    }

    #[test]
    fn the_rev_file_is_there_for_a_patch_alone_and_names_its_commit() {
        let released = lock("0.1.0", Some(REGISTRY));
        let found = problems(Some(REV), &manifest(), &released, false);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("without a patch"), "{found:?}");
        assert!(found[0].ends_with("engine-pin 0.1.0`"), "{found:?}");
        let patched = on(&commit(REV, "0.1.0"));
        let from_git = lock("0.1.0", Some(&git_source(REV)));
        for (file, said) in [(None, "names nothing"), (Some(OTHER), OTHER)] {
            let found = problems(file, &patched, &from_git, false);
            assert_eq!(found.len(), 1, "{found:?}");
            assert!(found[0].contains(said), "{found:?}");
            assert!(found[0].contains(REV), "{found:?}");
        }
    }

    #[test]
    fn a_manifest_with_two_versions_or_half_a_patch_is_a_problem() {
        let released = lock("0.1.0", Some(REGISTRY));
        let two = manifest().replace(
            "shuyi-ui = { version = \"=0.1.0\"",
            "shuyi-ui = { version = \"=0.2.0\"",
        );
        let found = problems(None, &two, &released, false);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("`shuyi-ui` is at 0.2.0"), "{found:?}");
        let line = format!("shuyi-ui = {{ git = \"{URL}\", rev = \"{REV}\" }}\n");
        let half = on(&commit(REV, "0.1.0")).replace(&line, "");
        let found = problems(Some(REV), &half, &released, false);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("no `shuyi-ui` in `[patch.crates-io]`"),
            "{found:?}"
        );
    }

    #[test]
    fn the_lock_must_name_the_pin_and_not_the_checkout() {
        let all = CRATES.len() + 1;
        let patched = on(&commit(REV, "0.1.0"));
        // Every engine package counts, not only the ones the game names.
        for (manifest, file, lock) in [
            (&patched, Some(REV), lock("0.1.0", Some(REGISTRY))),
            (&patched, Some(REV), lock("0.1.0", Some(&git_source(OTHER)))),
            (&manifest(), None, lock("0.1.0", Some(&git_source(REV)))),
            (&manifest(), None, lock("0.2.0", Some(REGISTRY))),
        ] {
            let found = problems(file, manifest, &lock, false);
            assert_eq!(found.len(), all, "{found:?}");
            assert!(found[0].contains("engine-pin"), "{found:?}");
        }
        let found = problems(None, &manifest(), &lock("0.1.0", None), false);
        assert_eq!(found.len(), all, "{found:?}");
        assert!(found[0].contains("engine --off"), "{found:?}");
        let found = problems(None, &manifest(), "version = 4\n", false);
        assert_eq!(found.len(), CRATES.len(), "{found:?}");
        assert!(found[0].starts_with("Cargo.lock: no `"), "{found:?}");
    }

    #[test]
    fn with_the_checkout_on_the_lock_is_not_checked() {
        let checkout = lock("0.1.0", None);
        assert_eq!(
            problems(None, &manifest(), &checkout, true),
            Vec::<String>::new()
        );
        assert_eq!(problems(Some(REV), &manifest(), &checkout, true).len(), 1);
    }

    #[test]
    fn the_patch_points_each_crate_at_the_checkout() {
        let patch = patch_file();
        assert!(patch.contains("[patch.crates-io]\n"));
        for (name, dir) in CRATES {
            let line = format!("{name} = {{ path = \"shuyi-engine/{dir}\" }}\n");
            assert!(patch.contains(&line), "{patch}");
        }
    }

    #[test]
    fn the_checkout_and_its_patch_are_never_committed() {
        let root = crate::repo_root();
        let ignore = fs::read_to_string(root.join(".gitignore")).unwrap();
        assert!(ignore.lines().any(|l| l == format!("/{CHECKOUT}/")));
        assert!(ignore.lines().any(|l| l == format!("/{PATCH_FILE}")));
        // `.cargo/config.toml` takes the patch only when it is there.
        let config = fs::read_to_string(root.join(".cargo/config.toml")).unwrap();
        assert!(config.contains("include = [{ path = \"engine-patch.toml\", optional = true }]"));
        // And the checkout is a workspace of its own, not one of the game's.
        let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
        assert!(manifest.contains(&format!("exclude = [\"{CHECKOUT}\"]")));
    }

    #[test]
    fn the_real_repo_agrees_with_itself_and_can_move() {
        let root = crate::repo_root();
        assert!(check(&root).is_ok(), "{:?}", check(&root));
        // Each engine crate it names is one the pin moves: none keeps 0.0.9.
        let real = fs::read_to_string(root.join("Cargo.toml")).unwrap();
        let moved = pinned(&real, &release("0.0.9")).unwrap();
        let named = |text: &str| {
            text.lines()
                .filter(|l| l.starts_with("shuyi") && l.contains("version = "))
                .count()
        };
        assert_eq!(named(&moved), CRATES.len());
        assert_eq!(moved.matches("version = \"=0.0.9\"").count(), CRATES.len());
    }

    #[test]
    fn a_move_writes_three_files_or_leaves_them_all() {
        let dir = temp("move");
        let read_all = || ["Cargo.toml", "Cargo.lock", REV_FILE].map(|f| read(&dir, f).ok());
        fs::write(dir.join("Cargo.toml"), manifest()).unwrap();
        fs::write(dir.join("Cargo.lock"), lock("0.1.0", Some(REGISTRY))).unwrap();
        let start = read_all();
        let relocked = |source: String| {
            move |root: &Path| {
                fs::write(root.join("Cargo.lock"), lock("0.2.0", Some(&source))).unwrap();
                Ok(())
            }
        };
        let there = commit(REV, "0.2.0");
        // Cargo fails, or its lock isn't on the commit: as if never run.
        let err = move_to(&dir, &there, |_| Err("no such commit".to_owned())).unwrap_err();
        assert!(err.contains("no such commit"), "{err}");
        assert_eq!(read_all(), start);
        let err = move_to(&dir, &there, relocked(git_source(OTHER))).unwrap_err();
        assert!(err.contains("nothing changed"), "{err}");
        assert_eq!(read_all(), start);
        // To the commit, and on to its release.
        move_to(&dir, &there, relocked(git_source(REV))).unwrap();
        assert_eq!(read(&dir, REV_FILE).unwrap(), format!("{REV}\n"));
        assert_eq!(fetch::pin(&dir), Ok(there));
        move_to(&dir, &release("0.2.0"), relocked(REGISTRY.to_owned())).unwrap();
        assert!(!dir.join(REV_FILE).exists());
        assert_eq!(fetch::pin(&dir), Ok(release("0.2.0")));
        // From a release there is no rev file to take away.
        move_to(&dir, &release("0.2.0"), relocked(REGISTRY.to_owned())).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_check_fails_on_each_ledger_problem() {
        let dir = temp("ledger");
        for folder in ["docs/engine", "tickets/open", "tickets/done"] {
            fs::create_dir_all(dir.join(folder)).unwrap();
        }
        fs::write(dir.join(REV_FILE), format!("{REV}\n")).unwrap();
        fs::write(dir.join("Cargo.toml"), on(&commit(REV, "0.1.0"))).unwrap();
        fs::write(
            dir.join("Cargo.lock"),
            lock("0.1.0", Some(&git_source(REV))),
        )
        .unwrap();
        fs::write(dir.join("tickets/done/1191-x.md"), "").unwrap();
        let check_with = |ledger: &str| {
            fs::write(dir.join(ledger::PATH), ledger).unwrap();
            check(&dir)
        };
        let good =
            "## 2026-10-25: baseline → 5aa0f666\n| #78 | 2511 | A prelude | adopt → 1191 |\n";
        assert!(check_with(good).unwrap().contains("has its section"));
        let stale = check_with(&good.replace("5aa0f666", "0.1.0")).unwrap_err();
        assert!(
            stale[0].contains("the last section pins 0.1.0"),
            "{stale:?}"
        );
        let undecided = check_with(&good.replace("adopt → 1191", "")).unwrap_err();
        assert!(
            undecided[0].contains("the row of #78 has no decision"),
            "{undecided:?}"
        );
        let unknown = check_with(&good.replace("1191", "1192")).unwrap_err();
        assert!(
            unknown[0].contains("`adopt → 1192` names no ticket"),
            "{unknown:?}"
        );
        fs::remove_file(dir.join(ledger::PATH)).unwrap();
        assert!(check(&dir).unwrap_err()[0].contains("pins.md"));
        // A manifest that names no pin is said once, without the ledger's.
        fs::write(dir.join("Cargo.toml"), "[workspace]\n").unwrap();
        assert_eq!(check(&dir).unwrap_err().len(), CRATES.len());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Answers `scripts/engine-status.sh`'s `gh api` calls: a tag's commit
    /// (`STUB_TAG`, none fails) and the status it sets, unless `STUB_REFUSED`.
    const GH: &str = r#"gh() {
  case "$*" in
    *repos/ibasho-corp/shuyi-engine/commits/v0.2.0*) [ -n "$STUB_TAG" ] && echo "$STUB_TAG" ;;
    *statuses/*) echo "posted with $GH_TOKEN: $*" >> posted; [ -z "$STUB_REFUSED" ] || { echo "HTTP 403"; return 1; } ;;
    *) return 1 ;;
  esac
}
"#;

    /// Runs `scripts/engine-status.sh` in a folder whose root manifest is
    /// `manifest`: whether it passed, what it said and what it posted.
    fn status(name: &str, manifest: &str, env: &[(&str, &str)]) -> (bool, String, String) {
        let dir = temp(name);
        let script =
            fs::read_to_string(crate::repo_root().join("scripts/engine-status.sh")).unwrap();
        fs::write(dir.join("status.sh"), format!("{GH}{script}")).unwrap();
        fs::write(dir.join("Cargo.toml"), manifest).unwrap();
        let out = crate::assets_pin::bash()
            .arg("status.sh")
            .current_dir(&dir)
            .envs([
                ("ENGINE_COMMIT", ""),
                ("MUST_REPORT", ""),
                ("STATUS_TOKEN", "writer"),
                ("GH_TOKEN", "reader"),
                ("RESULT", "success"),
                ("SHA", OTHER),
                ("RUN_URL", "https://run"),
                ("STUB_TAG", REV),
                ("STUB_REFUSED", ""),
            ])
            .envs(env.iter().copied())
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        let posted = fs::read_to_string(dir.join("posted")).unwrap_or_default();
        let _ = fs::remove_dir_all(&dir);
        (out.status.success(), said, posted)
    }

    #[test]
    fn the_status_goes_to_the_release_s_tag_the_patch_s_commit_or_the_one_given() {
        let to = |sha: &str| {
            format!(
                "posted with writer: api --method POST repos/ibasho-corp/shuyi-engine/statuses/{sha} -f state=success -f context=visions-of-shuyi "
            )
        };
        let (ok, said, posted) = status("tag", &on(&release("0.2.0")), &[]);
        assert!(ok && posted.starts_with(&to(REV)), "{said}{posted}");
        let patched = on(&commit(OTHER, "0.2.0"));
        let (ok, said, posted) = status("patch", &patched, &[("STUB_TAG", "")]);
        assert!(ok && posted.starts_with(&to(OTHER)), "{said}{posted}");
        let (ok, said, posted) = status("given", &patched, &[("ENGINE_COMMIT", REV)]);
        assert!(ok && posted.starts_with(&to(REV)), "{said}{posted}");
        // Anything but a success is red, and told.
        let (ok, said, posted) = status("red", &patched, &[("RESULT", "failure")]);
        assert!(ok && posted.contains("-f state=failure "), "{said}{posted}");
        assert!(posted.contains("on main is red (failure)"), "{posted}");
    }

    #[test]
    fn a_status_that_can_t_be_set_warns_on_main_and_fails_a_run_by_hand() {
        let released = on(&release("0.2.0"));
        for (name, manifest, env) in [
            ("no-token", &*released, ("STATUS_TOKEN", "")),
            ("no-tag", &*released, ("STUB_TAG", "")),
            ("refused", &*released, ("STUB_REFUSED", "yes")),
            ("no-pin", "[workspace]\n", ("RESULT", "success")),
            ("half-commit", &*released, ("ENGINE_COMMIT", "5aa0f666")),
        ] {
            let (ok, said, posted) = status(name, manifest, &[env]);
            assert!(ok && said.starts_with("::warning::"), "{name}: {said}");
            assert_eq!(posted.is_empty(), name != "refused", "{name}: {posted}");
            let (ok, said, _) = status(name, manifest, &[env, ("MUST_REPORT", "true")]);
            assert!(!ok && said.starts_with("::error::"), "{name}: {said}");
        }
    }

    #[test]
    fn pinning_is_refused_while_the_checkout_is_on() {
        let dir = temp("local");
        fs::create_dir_all(dir.join(".cargo")).unwrap();
        fs::write(dir.join(PATCH_FILE), patch_file()).unwrap();
        for wanted in [Some(REV), Some("0.1.0"), None] {
            let err = pin(&dir, wanted).unwrap_err();
            assert!(err.contains("engine --off"), "{err}");
        }
        fs::remove_file(dir.join(PATCH_FILE)).unwrap();
        // Without the checkout, a version or a commit there is nothing to pin.
        let err = pin(&dir, None).unwrap_err();
        assert!(err.contains("isn't there"), "{err}");
        let err = pin(&dir, Some("main")).unwrap_err();
        assert!(
            err.contains("40-character") && err.contains("X.Y.Z"),
            "{err}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// An engine checkout at `root`'s [`CHECKOUT`], its own `origin`, whose
    /// one commit has the version 0.1.0 and its tag.
    fn engine_at(root: &Path) -> impl Fn(&[&str]) -> String {
        let dir = root.join(CHECKOUT);
        fs::create_dir_all(&dir).unwrap();
        let run = move |args: &[&str]| git(&dir, args).unwrap();
        run(&["init", "--quiet"]);
        for (key, value) in [
            ("user.name", "test"),
            ("user.email", "test"),
            ("commit.gpgsign", "false"),
            ("core.hooksPath", "none"),
            ("remote.origin.url", "."),
        ] {
            run(&["config", key, value]);
        }
        engine_version(root, "0.1.0");
        run(&["add", "Cargo.toml"]);
        run(&["commit", "--quiet", "-m", "one"]);
        run(&["tag", "v0.1.0"]);
        run
    }

    fn engine_version(root: &Path, version: &str) {
        let manifest = format!("[workspace.package]\nversion = \"{version}\"\n");
        fs::write(root.join(CHECKOUT).join("Cargo.toml"), manifest).unwrap();
    }

    #[test]
    fn a_move_goes_to_a_version_a_commit_on_main_or_the_checkout_s() {
        let dir = temp("wanted");
        let engine = engine_at(&dir);
        let head = engine(&["rev-parse", "HEAD"]);
        let to = |wanted, on_main| {
            wanted_pin(
                &dir,
                wanted,
                |_| Ok(on_main),
                |_| Ok("[workspace.package]\nversion = \"0.3.0\"\n".to_owned()),
            )
        };
        assert_eq!(to(Some("0.2.0"), false), Ok(release("0.2.0")));
        assert_eq!(to(Some(REV), true), Ok(commit(REV, "0.3.0")));
        assert_eq!(to(None, true), Ok(commit(&head, "0.3.0")));
        let err = to(Some(REV), false).unwrap_err();
        assert!(err.contains("isn't on the engine's main"), "{err}");
        engine_version(&dir, "0.2.0");
        let err = to(None, true).unwrap_err();
        assert!(err.contains("aren't committed"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_checkout_builds_the_game_only_at_the_version_it_asks_for() {
        let dir = temp("checkout");
        fs::create_dir_all(dir.join(".cargo")).unwrap();
        // Cargo writes a lock only for a workspace with a package.
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        let package = "[package]\nname = \"game\"\nedition = \"2024\"\n\n";
        fs::write(dir.join("Cargo.toml"), package.to_owned() + &manifest()).unwrap();
        let engine = engine_at(&dir);
        let patch = dir.join(PATCH_FILE);
        let said = checkout(&dir, false).unwrap();
        assert!(said.contains("is at the pin, 0.1.0"), "{said}");
        assert_eq!(fs::read_to_string(&patch).unwrap(), patch_file());
        assert!(checkout(&dir, true).unwrap().contains("on its pin again"));
        assert!(!patch.exists());
        // Work past the pin stays where it is.
        engine(&["commit", "--quiet", "--allow-empty", "-m", "two"]);
        let said = checkout(&dir, false).unwrap();
        assert!(said.contains("left as it is (the pin is 0.1.0)"), "{said}");
        fs::remove_file(&patch).unwrap();
        // Another version's checkout would be left unused by Cargo.
        engine_version(&dir, "0.2.0");
        let err = checkout(&dir, false).unwrap_err();
        assert!(
            err.contains("version 0.2.0 and the game asks for 0.1.0"),
            "{err}"
        );
        assert!(!patch.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
