//! The repository's process tool (ADR-0129): the ticket lint, `pr-size`
//! and the other checks every commit, push and pull request runs. It
//! depends on no crate of the game and none of the engine's, so it builds
//! in seconds in a fresh worktree.
//!
//! The game's tool program is `trpg-tools` (`crates/tools`): `cargo shuyi`,
//! the bots, the voice, the importers and the generators. Each of its
//! commands still answers here by its old name ([`FORWARDED`]): xtask runs
//! it there, which builds the game.
//!
//! A CLI tool prints to stdout by design, so `print_stdout` is allowed here.
#![allow(clippy::print_stdout)]

mod assets_pin;
#[cfg(test)]
mod ci_rules;
mod clean_targets;
mod code_lines;
mod engine;
mod friction_check;
mod gates;
mod ids;
mod leaks;
mod mentions;
#[cfg(test)]
mod mutants_rules;
mod playtest_notes;
mod pr_size;
mod tickets;
#[cfg(test)]
mod workflow_guard;

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::SystemTime;

use xtask::FORWARDED;

const USAGE: &str = "usage: cargo xtask <command>\n\n\
available commands:\n  \
gates [--fast] [--full] [--list] [--base <ref>]\n                                     \
the local gates the diff needs, fast to slow, and a summary naming HEAD (0145)\n  \
ticket-lint [--pr-branch <name>]   check tickets/{open,done} against tickets/README.md\n    \
[--check-engine]                 and look up each engine#NNNN in the engine's tickets\n  \
next-id ticket <block> | adr [--pr-list <file>]\n                                     \
the next ticket or ADR number free on origin/main, here and in open PRs (0144)\n  \
ticket-next <block> [--pr-list <file>] the same as `next-id ticket <block>` (0131)\n  \
id-check --main <rev> [--pr <n>] [--post-status] [--pr-list <file>]\n                                     \
fail a PR adding a ticket or ADR number an earlier open PR or main holds (0144)\n  \
id-check --main <rev> --local [--pr-branch <name>] [--pr-list <file>]\n                                     \
the same for HEAD before a push, as its branch's PR or one opened now (1506)\n  \
check-mentions <text>              find what GitHub would read as a mention of a user, in a PR title\n  \
push-guard                         refuse a push to a merged PR's branch or on the local engine (0197)
  check-leaks                        find a tracked file that quotes the game's lines or map rows, or a picture of the game (ADR-0118, ADR-0146)\n  \
friction-check                     fail when an engine-friction sweep is due and no sweep ticket is filed (1174)\n  \
engine [--off]                    build the game on Shuyi Engine checked out in shuyi-engine/\n  \
engine-pin [<version> | <commit>]  build on a release of the engine, or on a commit between two (ADR-0148)\n  \
engine-pin --check [--offline]     fail when the pin's files or its ledger disagree\n  \
engine-pin --report                the engine PRs past the pin, sorted, and whether a move is due (ADR-0096)\n  \
assets-pin --check [--base <ref>]  fail when assets-private.rev moves back or a pin file is wrong (0194, 0195)\n  \
assets-pin --add | --resolve       write this change's pin file, or put assets-private/ at the effective pin (ADR-0135)\n  \
playtest-notes                     every done ticket's notes for the Act 1 playtest (1064)\n  \
clean-merged-targets [--dry-run]   delete target/ in worktrees whose PR has merged\n  \
code-lines [--base <ref>]          production Rust lines added and removed per crate (ADR-0092)\n  \
pr-size [--base <ref>] [--branch <name>] [--hook]\n                                     \
the PR's changed lines against the ~3,000 limit; warns, never fails (ADR-0101)\n\n\
the game's tool program, trpg-tools, runs these (they build the game; cargo xtask <command>\n\
still runs each, and `cargo run -p trpg-tools -- --help` lists them):\n  \
skill-pack, sfx, test-tileset, lettering, title-art,\n  \
map-sprite-import, battler-import, tileset-import, ui-import, playtest, bot-wins, skirmish, portrait-import,\n  \
lines, act1-coverage, voices, check-script, story-import, voice, voice-test-clips, icon, playdate, playdate-images,\n  \
and Shuyi's tools: shuyi (`cargo shuyi`), check-keys, check-text,\n  \
lang-status, font-atlas, frame-png, web, private-assets (ADR-0129)";

fn main() -> ExitCode {
    ExitCode::from(dispatch(env::args().skip(1)))
}

/// The actual command dispatch, as a plain exit code (0 success) rather than
/// `ExitCode` so it's directly comparable in tests.
fn dispatch(mut args: impl Iterator<Item = String>) -> u8 {
    match args.next().as_deref() {
        Some("gates") => gates_command(&args.collect::<Vec<_>>()),
        Some("push-guard") => gates::push_guard::command(&repo_root()),
        Some("ticket-lint") => ticket_lint(&args.collect::<Vec<_>>()),
        Some("ticket-next") => ticket_next(&args.collect::<Vec<_>>()),
        Some("next-id") => next_id(&args.collect::<Vec<_>>()),
        Some("id-check") => ids::check_command(&repo_root(), &args.collect::<Vec<_>>()),
        Some("check-mentions") => check_mentions(&args.collect::<Vec<_>>()),
        Some("friction-check") => friction_check::command(&repo_root()),
        Some("check-leaks") => leaks::command(&repo_root(), &args.collect::<Vec<_>>()),
        Some("engine") => engine(&args.collect::<Vec<_>>()),
        Some("engine-pin") => engine_pin(&args.collect::<Vec<_>>()),
        Some("assets-pin") => assets_pin(&args.collect::<Vec<_>>()),
        Some("playtest-notes") => playtest_notes::command(&repo_root(), &args.collect::<Vec<_>>()),
        Some("clean-merged-targets") => clean_merged_targets(&args.collect::<Vec<_>>()),
        Some("code-lines") => code_lines(&args.collect::<Vec<_>>()),
        Some("pr-size") => pr_size(&args.collect::<Vec<_>>(), || {
            std::io::read_to_string(std::io::stdin()).unwrap_or_default()
        }),
        Some(command) if FORWARDED.contains(&command) => forward(command, args),
        Some(command) => {
            eprintln!("unknown command: {command}");
            eprintln!("{USAGE}");
            2
        }
        None => {
            println!("{USAGE}");
            2
        }
    }
}

/// Runs `command` with `args` in the game's tool program, `trpg-tools`
/// (ADR-0129), and answers its exit code: `cargo xtask playtest …` keeps
/// working, and builds the game as it always did.
// Not mutation-tested: it runs cargo, so a test of it would build
// trpg-tools; `forward_args` and `build_note` are its logic, tested.
#[mutants::skip]
fn forward(command: &str, args: impl Iterator<Item = String>) -> u8 {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let release = cfg!(not(debug_assertions));
    let private_assets = cfg!(feature = "private-assets");
    let target =
        env::var_os("CARGO_TARGET_DIR").map_or_else(|| repo_root().join("target"), PathBuf::from);
    let stale = || release_tools_stale(&repo_root(), &target);
    if let Some(note) = build_note(command, release, stale) {
        eprintln!("{note}");
    }
    let run = Command::new(cargo)
        .args(forward_args(command, args, release, private_assets))
        .current_dir(repo_root())
        .status();
    match run {
        Ok(status) => status
            .code()
            .and_then(|code| u8::try_from(code).ok())
            .unwrap_or(1),
        Err(e) => {
            eprintln!("{command}: can't run cargo for trpg-tools: {e}");
            1
        }
    }
}

/// The forwarded commands that run the bots: always optimised, whatever
/// profile xtask was built in. Unoptimised, a try takes 8 to 10 times as
/// long (ticket 0537: `bot-wins --all` used 50 CPU-hours in debug).
const OPTIMISED: &[&str] = &["playtest", "bot-wins"];

/// What [`forward`] says before running `command` from an xtask built
/// `release` or not: that it builds `trpg-tools` optimised first, for a
/// command of [`OPTIMISED`] from a debug xtask when that build is `stale`,
/// so nobody thinks it hangs.
fn build_note(command: &str, release: bool, stale: impl FnOnce() -> bool) -> Option<String> {
    (OPTIMISED.contains(&command) && !release && stale()).then(|| {
        format!(
            "{command}: building trpg-tools optimised (--release) first, as the bots always \
             run: a few minutes when the sources changed"
        )
    })
}

/// Whether `trpg-tools`' release build in `target` is missing or older
/// than a source file of the repository at `root`, so that the next
/// optimised run builds it first.
fn release_tools_stale(root: &Path, target: &Path) -> bool {
    let binary = target.join(format!("release/trpg-tools{}", env::consts::EXE_SUFFIX));
    let modified = |path: &Path| path.metadata().and_then(|m| m.modified()).ok();
    let Some(built) = modified(&binary) else {
        return true;
    };
    let roots = ["crates", "assets", "Cargo.lock"];
    roots
        .iter()
        .any(|r| newer_than(&root.join(r), built, &modified))
}

/// Whether `path`, or a file under it (`target/` and hidden folders
/// skipped), changed after `built`.
fn newer_than(
    path: &Path,
    built: SystemTime,
    modified: &dyn Fn(&Path) -> Option<SystemTime>,
) -> bool {
    if !path.is_dir() {
        return modified(path).is_some_and(|m| m > built);
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name();
        let skip = name == "target" || name.to_string_lossy().starts_with('.');
        !skip && newer_than(&entry.path(), built, modified)
    })
}

/// The arguments to `cargo` that run `command` with `args` in
/// `trpg-tools`: in the profile xtask was built in, or optimised for
/// [`OPTIMISED`]'s, with the bought art when xtask was built with it.
fn forward_args(
    command: &str,
    args: impl Iterator<Item = String>,
    release: bool,
    private_assets: bool,
) -> Vec<String> {
    let mut out: Vec<String> = ["run", "-q", "-p", "trpg-tools"].map(str::to_owned).into();
    if release || OPTIMISED.contains(&command) {
        out.push("--release".to_owned());
    }
    if private_assets {
        out.extend(["--features", "private-assets"].map(str::to_owned));
    }
    out.extend(["--".to_owned(), command.to_owned()]);
    out.extend(args);
    out
}

fn ticket_lint(args: &[String]) -> u8 {
    let (pr_branch, check_engine) = match parse_ticket_lint_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };

    let repo_root = repo_root();
    let tickets::Findings { errors, warnings } =
        tickets::lint(&repo_root, pr_branch.as_deref(), check_engine);

    for warning in &warnings {
        eprintln!("ticket-lint: warning: {warning}");
    }
    if errors.is_empty() {
        println!("ticket-lint: OK");
        return 0;
    }

    eprintln!("ticket-lint: {} error(s)", errors.len());
    for error in &errors {
        eprintln!("  {error}");
    }
    1
}

/// `ticket-next <block> [--pr-list <file>]`: the next free ticket number in
/// the block, past the ticket files open PRs add (ticket 0131). The number
/// alone goes to stdout; which PR holds a number, or the warning that open
/// PRs weren't read, to stderr. The PR of this checkout's branch is left
/// out: its tickets are local. `--pr-list` reads `gh`'s answer from a file.
fn ticket_next(args: &[String]) -> u8 {
    let (block, pr_list) = match args {
        [block] => (block, None),
        [block, flag, file] if flag == "--pr-list" => (block, Some(file)),
        _ => {
            eprintln!("{}", tickets::NEXT_USAGE);
            return 2;
        }
    };
    let root = repo_root();
    let prs = read_prs(&root, pr_list);
    let branch = Command::new("git")
        .current_dir(&root)
        .args(["branch", "--show-current"])
        .output()
        .ok()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .filter(|name| !name.is_empty());
    let on_main: Vec<String> = ids::held(&ids::tree_paths(&root, "origin/main"))
        .into_keys()
        .filter(|(kind, _)| *kind == ids::Kind::Ticket)
        .map(|(_, id)| id)
        .collect();
    match tickets::ticket_next(&root, block, prs, branch.as_deref(), &on_main) {
        Ok(next) => {
            println!("{}", next.number);
            for note in next.notes {
                eprintln!("{note}");
            }
            0
        }
        Err(e) => {
            eprintln!("ticket-next: {e}");
            1
        }
    }
}

/// The open PRs' files: `gh`'s answer, or `--pr-list`'s file.
fn read_prs(root: &Path, pr_list: Option<&String>) -> Result<String, String> {
    match pr_list {
        Some(file) => std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}")),
        None => ids::open_prs(root),
    }
}

/// `next-id ticket <block> | adr [--pr-list <file>]` (ticket 0144): the
/// next number free on `origin/main`, here and in the files open PRs add.
/// `ticket` is `ticket-next`; `adr` reads `docs/adr/` the same way.
fn next_id(args: &[String]) -> u8 {
    match args.split_first() {
        Some((kind, rest)) if kind == "ticket" => ticket_next(rest),
        Some((kind, rest)) if kind == "adr" => {
            let pr_list = match rest {
                [] => None,
                [flag, file] if flag == "--pr-list" => Some(file),
                _ => {
                    eprintln!("usage: cargo xtask next-id adr [--pr-list <file>]");
                    return 2;
                }
            };
            let root = repo_root();
            let local: Vec<String> = std::fs::read_dir(root.join("docs/adr"))
                .into_iter()
                .flatten()
                .flatten()
                .map(|entry| format!("docs/adr/{}", entry.file_name().to_string_lossy()))
                .collect();
            let main = ids::held(&ids::tree_paths(&root, "origin/main"));
            let (number, notes) = ids::next_adr(&local, &main, read_prs(&root, pr_list));
            println!("{number}");
            for note in notes {
                eprintln!("{note}");
            }
            0
        }
        _ => {
            eprintln!("usage: cargo xtask next-id ticket <block> | adr [--pr-list <file>]");
            2
        }
    }
}

/// `check-mentions <text>`: no accidental mention of a GitHub user in a PR
/// title, which the release notes are generated from (ticket 0124).
/// `cargo xtask gates`: the summary on stdout, 1 when a gate failed.
fn gates_command(args: &[String]) -> u8 {
    let Some(options) = gates::Options::parse(args) else {
        eprintln!("{}", gates::USAGE);
        return 2;
    };
    match gates::run(&repo_root(), &options) {
        Ok((summary, passed)) => {
            println!("{summary}");
            u8::from(!passed)
        }
        Err(e) => {
            eprintln!("gates: {e}");
            1
        }
    }
}

fn check_mentions(args: &[String]) -> u8 {
    let [text] = args else {
        eprintln!("usage: cargo xtask check-mentions <text>");
        return 2;
    };
    let found = mentions::bare_mentions(text);
    if found.is_empty() {
        println!("check-mentions: OK");
        return 0;
    }
    eprintln!("check-mentions: {} bare mention(s)", found.len());
    for mention in &found {
        eprintln!("  {mention}");
    }
    eprintln!(
        "put it in backticks or drop the at sign: GitHub reads it as a mention of that user, \
         and the release notes list them as a contributor"
    );
    1
}

/// `engine [--off]`: the local checkout of Shuyi Engine (ticket 1131).
fn engine(args: &[String]) -> u8 {
    let off = match args {
        [] => false,
        [flag] if flag == "--off" => true,
        _ => {
            eprintln!("{}", engine::USAGE);
            return 2;
        }
    };
    report(engine::checkout(&repo_root(), off))
}

/// Prints what `engine-pin --check` found: its exit code.
fn check_report(found: Result<String, Vec<String>>) -> u8 {
    match found {
        Ok(said) => {
            println!("{said}");
            0
        }
        Err(problems) => {
            eprintln!("engine-pin: {} problem(s)", problems.len());
            for problem in &problems {
                eprintln!("  {problem}");
            }
            1
        }
    }
}

/// What `engine-pin` was asked for.
#[derive(Debug, PartialEq, Eq)]
enum PinJob<'a> {
    Check,
    CheckOffline,
    Report,
    /// To a version, a commit, or the local checkout's commit.
    Move(Option<&'a str>),
}

fn pin_job(args: &[String]) -> Option<PinJob<'_>> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["--check"] => Some(PinJob::Check),
        ["--check", "--offline"] => Some(PinJob::CheckOffline),
        ["--report"] => Some(PinJob::Report),
        [wanted] if !wanted.starts_with('-') => Some(PinJob::Move(Some(wanted))),
        [] => Some(PinJob::Move(None)),
        _ => None,
    }
}

/// `engine-pin [<version> | <commit> | --check [--offline] | --report]`:
/// what the game builds the engine from.
fn engine_pin(args: &[String]) -> u8 {
    let root = repo_root();
    match pin_job(args) {
        Some(PinJob::Check) => check_report(engine::check_with_gains(&root)),
        Some(PinJob::CheckOffline) => check_report(engine::check(&root)),
        Some(PinJob::Report) => report(engine::watch_report(&root)),
        Some(PinJob::Move(wanted)) => report(engine::pin(&root, wanted)),
        None => {
            eprintln!("{}", engine::USAGE);
            2
        }
    }
}

fn assets_pin(args: &[String]) -> u8 {
    let root = repo_root();
    match args {
        [flag] if flag == "--check" => report(assets_pin::check(&root, "origin/main")),
        [flag, option, base] if flag == "--check" && option == "--base" => {
            report(assets_pin::check(&root, base))
        }
        [flag] if flag == "--add" => report(assets_pin::add(&root)),
        [flag] if flag == "--resolve" => report(assets_pin::resolve(&root)),
        _ => {
            eprintln!("{}", assets_pin::USAGE);
            2
        }
    }
}

/// Prints what a command did, or why it failed.
fn report(outcome: Result<String, String>) -> u8 {
    match outcome {
        Ok(said) => {
            println!("{said}");
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

fn clean_merged_targets(args: &[String]) -> u8 {
    let dry_run = match clean_targets::parse_args(args) {
        Ok(dry_run) => dry_run,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let repo_root = repo_root();
    let tools = clean_targets::RealTools {
        repo_root: &repo_root,
    };
    let print = |line| println!("{line}");
    match clean_targets::run(&tools, &repo_root, SystemTime::now(), dry_run, print) {
        Ok(outcome) => u8::from(outcome.failed),
        Err(e) => {
            eprintln!("clean-merged-targets: {e}");
            1
        }
    }
}

/// `ticket-lint`'s arguments: the `--pr-branch` value, and whether
/// `--check-engine` was given.
fn parse_ticket_lint_args(args: &[String]) -> Result<(Option<String>, bool), String> {
    let mut pr_branch = None;
    let mut check_engine = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--pr-branch" => match iter.next() {
                Some(branch) => pr_branch = Some(branch.clone()),
                None => return Err("--pr-branch requires a value".to_string()),
            },
            "--check-engine" => check_engine = true,
            other => return Err(format!("unknown argument to ticket-lint: {other}")),
        }
    }
    Ok((pr_branch, check_engine))
}

fn code_lines(args: &[String]) -> u8 {
    let base = match args {
        [] => "origin/main",
        [flag, base] if flag == "--base" => base.as_str(),
        [help] if help == "--help" => {
            println!("{}", code_lines::USAGE);
            return 0;
        }
        _ => {
            eprintln!("{}", code_lines::USAGE);
            return 2;
        }
    };
    match code_lines::run(&repo_root(), base) {
        Ok(report) => {
            print!("{report}");
            0
        }
        Err(e) => {
            eprintln!("code-lines: {e}");
            1
        }
    }
}

/// `pr-size`'s arguments: the base, the branch (if given), and `--hook`.
fn parse_pr_size_args(args: &[String]) -> Result<(String, Option<String>, bool), String> {
    let (mut base, mut branch, mut hook) = ("origin/main".to_owned(), None, false);
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--base" => base.clone_from(iter.next().ok_or("--base requires a value")?),
            "--branch" => branch = Some(iter.next().ok_or("--branch requires a value")?.clone()),
            "--hook" => hook = true,
            other => return Err(format!("unknown argument to pr-size: {other}")),
        }
    }
    Ok((base, branch, hook))
}

/// `pr-size`; `hook_stdin` reads the hook's input, only with `--hook`.
fn pr_size(args: &[String], hook_stdin: impl FnOnce() -> String) -> u8 {
    if args.iter().any(|a| a == "--help") {
        println!("{}", pr_size::USAGE);
        return 0;
    }
    let (base, branch, hook) = match parse_pr_size_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("pr-size: {e}\n{}", pr_size::USAGE);
            return 2;
        }
    };
    let root = repo_root();
    if hook {
        let answer = pr_size::hook_answer(&hook_stdin(), &root, &base, branch.as_deref());
        print!("{answer}");
        return 0;
    }
    let measured = pr_size::changed_files(&root, &base).and_then(|changes| {
        let branch = branch.map_or_else(|| pr_size::current_branch(&root), Ok)?;
        let moved = pr_size::moved_markers(&root, &base)?;
        Ok((changes, branch, moved))
    });
    let (changes, branch, moved) = match measured {
        Ok(measured) => measured,
        Err(e) => {
            eprintln!("pr-size: {e}");
            return 1;
        }
    };
    print!(
        "{}",
        pr_size::output(
            &changes.files,
            changes.moved_once,
            &branch,
            &format!("{base} (from {})", changes.from),
            false,
            env::var("GITHUB_ACTIONS").ok().as_deref(),
            &moved,
        )
    );
    0
}

/// `xtask` always runs via `cargo xtask`, so `CARGO_MANIFEST_DIR` (this
/// crate's directory, `<repo>/crates/xtask`) locates the repo root.
#[allow(clippy::expect_used)] // CARGO_MANIFEST_DIR is baked in at compile time; the two
// `parent()` calls can only fail if xtask's own manifest ever moves.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("xtask is at <repo>/crates/xtask")
        .to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    /// The lines of `manifest`'s `[header]` table, without comments and
    /// blank lines.
    fn table<'a>(manifest: &'a str, header: &str) -> Vec<&'a str> {
        let lines = manifest.lines().skip_while(|l| l.trim() != header).skip(1);
        lines
            .take_while(|l| !l.starts_with('['))
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .collect()
    }

    /// The platform crate here, `trpg-playdate`, copies the workspace lints
    /// because one of them differs (`unsafe_code`, ADR-0070 §4); the copy
    /// must not drift.
    #[test]
    fn platform_lints_are_the_workspace_lints_except_unsafe_code() {
        let root = repo_root();
        let workspace = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
        let clippy = table(&workspace, "[workspace.lints.clippy]");
        assert!(clippy.len() > 5, "{clippy:?}");
        let rust: Vec<String> = table(&workspace, "[workspace.lints.rust]")
            .iter()
            .map(|l| l.replace("unsafe_code = \"forbid\"", "unsafe_code = \"deny\""))
            .collect();
        assert!(
            rust.contains(&"unsafe_code = \"deny\"".to_owned()),
            "{rust:?}"
        );
        // `shuyi-app`'s copy is checked by a test in the engine's
        // repository (ticket 1131).
        let manifest = std::fs::read_to_string(root.join("crates/playdate/Cargo.toml")).unwrap();
        assert_eq!(table(&manifest, "[lints.clippy]"), clippy);
        assert_eq!(table(&manifest, "[lints.rust]"), rust);
        // Every other crate inherits the workspace's `forbid`, the game's
        // binary too: its platform code is the engine's (ticket 1110).
        for other in ["app", "bots", "core", "content", "ui", "tools", "xtask"] {
            let manifest =
                std::fs::read_to_string(root.join(format!("crates/{other}/Cargo.toml"))).unwrap();
            assert_eq!(table(&manifest, "[lints]"), ["workspace = true"], "{other}");
        }
    }

    /// The playtest bots are dev tooling (ADR-0033): nothing the game is
    /// built from may depend on them, and they may not depend on the game's
    /// look (ADR-0038). Every way to a crate of this workspace is a
    /// manifest here, so reading the manifests covers indirect ones too.
    #[test]
    fn bots_stay_out_of_the_game() {
        // A manifest without its comments.
        let manifest = |name: &str| {
            let path = repo_root().join(format!("crates/{name}/Cargo.toml"));
            let text = std::fs::read_to_string(path).unwrap();
            let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
            lines.join("\n")
        };
        for game in ["core", "content", "ui", "app"] {
            assert!(!manifest(game).contains("trpg-bots"), "{game}");
        }
        for bots in ["bots", "core", "content"] {
            let manifest = manifest(bots);
            assert!(!manifest.contains("trpg-ui"), "{bots}");
            assert!(!manifest.contains("trpg-app"), "{bots}");
        }
        assert!(manifest("tools").contains("trpg-bots"));
    }

    /// The names of the `.rs` files directly in `dir` (not in its subfolders).
    fn top_level_rs_files(dir: &std::path::Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_file() && path.extension().is_some_and(|e| e == "rs"))
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// The workflow and action files under `.github`.
    fn workflow_files() -> Vec<PathBuf> {
        let github = repo_root().join(".github");
        let mut files = Vec::new();
        for entry in std::fs::read_dir(github.join("workflows")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "yml" || e == "yaml") {
                files.push(path);
            }
        }
        for entry in std::fs::read_dir(github.join("actions")).unwrap() {
            let action = entry.unwrap().path().join("action.yml");
            if action.is_file() {
                files.push(action);
            }
        }
        files.sort();
        files
    }

    /// GitHub runs no job of a workflow file that is not valid YAML, and only
    /// says so after the merge: an unquoted `run:` line ending in `::`
    /// stopped every Pages deploy (ticket 0118).
    #[test]
    fn every_workflow_file_parses() {
        let files = workflow_files();
        assert!(files.len() >= 9, "{files:?}");
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap();
            if let Err(e) = serde_norway::from_str::<serde_norway::Value>(&text) {
                panic!("{} is not valid YAML: {e}", file.display());
            }
        }

        // The check sees the mistake.
        let broken = "steps:
  - run: cargo test private_assets::
";
        assert!(serde_norway::from_str::<serde_norway::Value>(broken).is_err());
    }

    /// The `curl` commands of `text` that call GitHub's API without a token
    /// or without retries, lines continued with `\` joined into one.
    fn bare_api_curls(text: &str) -> Vec<String> {
        let joined = text.replace("\\\r\n", " ").replace("\\\n", " ");
        joined
            .lines()
            .filter(|line| line.contains("curl ") && line.contains("api.github.com"))
            .filter(|line| !line.contains("Authorization:") || !line.contains("--retry"))
            .map(|line| line.trim().to_string())
            .collect()
    }

    /// GitHub limits API calls without a token by the runner's address,
    /// which shared runners share: two jobs of PR #875 failed on a 403 from
    /// the private-assets action's host keys (ticket 0196).
    #[test]
    fn every_github_api_curl_sends_a_token_and_retries() {
        for file in workflow_files() {
            let text = std::fs::read_to_string(&file).unwrap();
            let bare = bare_api_curls(&text);
            assert_eq!(bare, Vec::<String>::new(), "{}", file.display());
        }

        // The check sees the old line, and passes the fixed one.
        let old = "  curl -fsSL https://api.github.com/meta | jq -r '.ssh_keys[]'\n";
        assert_eq!(bare_api_curls(old).len(), 1);
        let fixed = "  curl -fsSL --retry 4 \\\n    -H \"Authorization: Bearer $T\" https://api.github.com/meta\n";
        assert_eq!(bare_api_curls(fixed), Vec::<String>::new());
    }

    /// The `.rs` files under `dir`, at any depth.
    fn rs_files_under(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                rs_files_under(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    /// Which crates read each Markdown file of the repository, from the
    /// string literals that name it (`"../../docs/design/audio.md"`,
    /// `"dialogue/README.md"` in the embedded assets): the file's path
    /// from the root, to the packages whose sources name it.
    fn markdown_the_code_reads() -> BTreeMap<String, BTreeSet<String>> {
        let root = repo_root();
        let mut read: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for krate in std::fs::read_dir(root.join("crates")).unwrap() {
            let krate = krate.unwrap().path();
            // `crates/README.md` sits beside the crates.
            if !krate.is_dir() {
                continue;
            }
            let manifest = std::fs::read_to_string(krate.join("Cargo.toml")).unwrap();
            let package = manifest
                .lines()
                .find_map(|l| l.strip_prefix("name = \""))
                .and_then(|n| n.strip_suffix('"'))
                .expect("a package name")
                .to_string();
            let mut files = Vec::new();
            rs_files_under(&krate, &mut files);
            for file in files {
                let text = std::fs::read_to_string(&file).unwrap();
                // Every other piece between quotes is a literal; a comment
                // names a file without reading it.
                let code = text.lines().filter(|l| !l.trim_start().starts_with("//"));
                for literal in code.flat_map(|l| l.split('"').skip(1).step_by(2)) {
                    let markdown = Path::new(literal).extension().is_some_and(|e| e == "md");
                    if !markdown || !literal.contains('/') {
                        continue;
                    }
                    let path = literal.trim_start_matches("../");
                    for base in ["", "assets/", "assets-test/"] {
                        let path = format!("{base}{path}");
                        if root.join(&path).is_file() {
                            read.entry(path).or_default().insert(package.clone());
                        }
                    }
                }
            }
        }
        read
    }

    /// CI skips its build and tests on a pull request that changes only
    /// docs, Markdown among them (ADR-0014), so PR #464 changed only
    /// `docs/design/audio.md`, merged green and broke `main`. Each Markdown
    /// file the code reads has a `read by` line in `changes.yml` naming the
    /// crates that read it, whose tests CI's `doc-tests` job runs (ticket
    /// 0252, ADR-0098).
    #[test]
    fn every_markdown_file_the_code_reads_is_tested() {
        let changes =
            std::fs::read_to_string(repo_root().join(".github/workflows/changes.yml")).unwrap();
        let mut listed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for line in changes.lines().filter(|l| l.contains("echo \"read by ")) {
            let (paths, rest) = line.trim().split_once(')').unwrap();
            let crates = rest
                .split_once("read by ")
                .unwrap()
                .1
                .split_once(':')
                .unwrap()
                .0;
            assert!(
                rest.contains(&format!("doc_crates=\"$doc_crates {crates}\"")),
                "{line}"
            );
            let crates: BTreeSet<String> = crates.split(' ').map(str::to_string).collect();
            for path in paths.split('|') {
                assert!(
                    listed.insert(path.to_string(), crates.clone()).is_none(),
                    "{path}"
                );
            }
        }
        let mut read = markdown_the_code_reads();
        // A file name in playdate_images' test of a made-up bundle, not read.
        assert!(read.remove("assets/battlers/README.md").is_some());
        assert_eq!(listed, read, "changes.yml's `read by` lines");
    }

    /// No workflow job that checks out the private files keeps a build of
    /// them in the Actions cache or an artifact, which a fork's pull request
    /// can read (ADR-0117 §4, ticket 0171).
    #[test]
    fn no_job_with_private_files_caches_or_uploads_a_build() {
        let dir = repo_root().join(".github/workflows");
        let mut problems = Vec::new();
        let mut guarded = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "yml") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            guarded += text.matches("Swatinem/rust-cache@").count();
            problems.extend(workflow_guard::check(&file, &text));
        }
        assert!(guarded >= 10, "{guarded}");
        assert!(
            problems.is_empty(),
            "{}",
            problems.join(
                "
"
            )
        );
        // Each upload the check allows is still there.
        for (file, job, upload) in workflow_guard::ALLOWED_UPLOADS {
            let text = std::fs::read_to_string(dir.join(file)).unwrap();
            assert!(
                text.contains(&format!(
                    "
  {job}:
"
                )),
                "{file}: {job}"
            );
            assert!(
                text.contains(&format!(
                    "path: {upload}
"
                )),
                "{file}: {upload}"
            );
        }
    }

    /// The cache of caught mutants is keyed by the PR and the run, not the
    /// merge base, so a merge of main keeps it (ticket 1466).
    #[test]
    fn mutants_iterate_cache_is_keyed_by_pr() {
        let text =
            std::fs::read_to_string(repo_root().join(".github/workflows/mutants.yml")).unwrap();
        let problems = workflow_guard::iterate_key_problems(&text);
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// A pull request's caches evicted `main`'s, past the 10 GB cap: every
    /// rust-cache step saves only on `main` and restores everywhere (ticket
    /// 0174).
    #[test]
    fn every_rust_cache_step_saves_only_on_main() {
        let mut problems = Vec::new();
        let mut steps = 0;
        for file in workflow_files() {
            let text = std::fs::read_to_string(&file).unwrap();
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            steps += text.matches("uses: Swatinem/rust-cache@").count();
            problems.extend(ci_rules::caches_saving_off_main(&name, &text));
        }
        assert!(steps >= 20, "{steps}");
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// A third-party apt source that fails stops no CI step: every
    /// `apt-get update` in `.github/` and `scripts/` has a `||` after it
    /// (ticket 1500).
    #[test]
    fn every_apt_update_in_ci_lets_the_install_run() {
        fn walk(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, out);
                } else {
                    out.push(path);
                }
            }
        }
        let root = repo_root();
        let mut files = Vec::new();
        walk(&root.join(".github"), &mut files);
        walk(&root.join("scripts"), &mut files);
        let mut problems = Vec::new();
        let mut updates = 0;
        for file in files {
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            let name = file
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            updates += text.matches("apt-get update").count();
            problems.extend(ci_rules::apt_updates_without_fallback(&name, &text));
        }
        assert!(updates >= 18, "{updates}");
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// A runner's network blip fails no download: every workflow that runs
    /// cargo or rustup retries ([`ci_rules::NET_RETRIES`]), and every job
    /// installs Rust, and every action or workflow makes each rustup
    /// download, through `scripts/install-rust.sh` (ticket 1543).
    #[test]
    fn every_rustup_download_in_ci_retries() {
        let mut problems = Vec::new();
        let mut installs = 0;
        for file in workflow_files() {
            let text = std::fs::read_to_string(&file).unwrap();
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            installs += text.matches(ci_rules::INSTALL_RUST).count();
            problems.extend(ci_rules::bare_rustup_downloads(&name, &text));
            if !name.ends_with("action.yml") {
                problems.extend(ci_rules::net_retry_problems(&name, &text));
            }
        }
        assert!(installs >= 15, "{installs}");
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// The runner images preinstall different toolchains, which rust-cache
    /// hashes into its key: every rust-cache step comes after the step that
    /// keeps only the pinned one (ticket 1465).
    #[test]
    fn every_rust_cache_step_follows_the_pinned_toolchain() {
        let mut problems = Vec::new();
        let mut steps = 0;
        for file in workflow_files() {
            let text = std::fs::read_to_string(&file).unwrap();
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            steps += text.matches("uses: Swatinem/rust-cache@").count();
            problems.extend(workflow_guard::cache_without_pinned_toolchain(&name, &text));
        }
        assert!(steps >= 20, "{steps}");
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// Every module file behind a compound `cfg(all(test, …))`, which
    /// `cargo mutants` still mutates, is in `mutants.toml`'s
    /// `exclude_globs` (ticket 0199).
    #[test]
    fn every_compound_cfg_test_module_is_excluded_from_mutants() {
        let root = repo_root();
        let toml = std::fs::read_to_string(root.join(".cargo/mutants.toml")).unwrap();
        let globs = mutants_rules::exclude_globs(&toml);
        let mut modules = Vec::new();
        let mut folders = vec![root.join("crates")];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                let name = path.file_name().unwrap().to_string_lossy();
                // xtask's own tests hold such modules as text.
                if path.is_dir() && name != "target" && name != "xtask" {
                    folders.push(path);
                } else if name.ends_with(".rs") {
                    let rel = path
                        .strip_prefix(&root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    let text = std::fs::read_to_string(&path).unwrap();
                    modules.extend(mutants_rules::compound_test_modules(&rel, &text));
                }
            }
        }
        let range = "crates/ui/src/map_view/range_contrast_tests.rs".to_owned();
        assert!(modules.contains(&range), "{modules:?}");
        for module in &modules {
            assert!(root.join(module).is_file(), "{module}");
        }
        let missing = mutants_rules::not_excluded(&modules, &globs);
        assert!(missing.is_empty(), "add to exclude_globs: {missing:?}");
    }

    /// `changes.yml` counts a change to the workflows on [`ci_rules::LIGHT`]
    /// as docs, so none may run in, or be called by, a pull request's
    /// checks (ticket 0174); its case line lists the same paths.
    #[test]
    fn light_workflows_are_called_by_no_pull_request_workflow() {
        let root = repo_root();
        let mut files: Vec<(String, String)> = workflow_files()
            .into_iter()
            .map(|path| {
                let text = std::fs::read_to_string(&path).unwrap();
                let rel = path
                    .strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                (rel, text)
            })
            .collect();
        files.push((
            ".github/dependabot.yml".to_string(),
            std::fs::read_to_string(root.join(".github/dependabot.yml")).unwrap(),
        ));
        for light in ci_rules::LIGHT {
            let path = light.trim_end_matches('*');
            assert!(root.join(path).exists(), "{light}");
        }
        let problems = ci_rules::light_problems(ci_rules::LIGHT, &files);
        assert!(problems.is_empty(), "{}", problems.join("\n"));
        let changes = std::fs::read_to_string(root.join(".github/workflows/changes.yml")).unwrap();
        assert_eq!(ci_rules::changes_light_line(&changes), ci_rules::LIGHT);
    }

    /// The writer trial's preview goes to itch.io only from a run by hand
    /// (ticket 0778), and the check sees it if the condition goes.
    #[test]
    fn story_kit_pushes_to_itch_only_by_hand() {
        let dir = repo_root().join(".github/workflows");
        for file in workflow_guard::PUSH_BY_HAND_ONLY {
            let text = std::fs::read_to_string(dir.join(file)).unwrap();
            let problems = workflow_guard::pushes_not_by_hand(file, &text);
            assert!(
                problems.is_empty(),
                "{}",
                problems.join(
                    "
"
                )
            );
            let nightly = text.replace(" && github.event_name == 'workflow_dispatch'", "");
            let problems = workflow_guard::pushes_not_by_hand(file, &nightly);
            assert!(problems.len() >= 2, "{file}: {problems:#?}");
        }
    }

    /// Cargo links every file directly under a crate's `tests/` as its own
    /// program (about 100 MB each), so each crate keeps one: new integration
    /// tests are modules of `tests/it/main.rs` (ticket 0114).
    #[test]
    fn each_crate_has_at_most_one_integration_test_program() {
        let crates = std::fs::read_dir(repo_root().join("crates")).unwrap();
        let mut checked = 0;
        for krate in crates {
            let tests = krate.unwrap().path().join("tests");
            if !tests.is_dir() {
                continue;
            }
            checked += 1;
            let files = top_level_rs_files(&tests);
            assert!(
                files.len() <= 1,
                "{} has {files:?}: put new integration tests in tests/it/ \
                 as a module listed in tests/it/main.rs",
                tests.display()
            );
        }
        assert!(checked >= 4, "{checked}");

        // The check sees a second file.
        let dir = std::env::temp_dir().join(format!("xtask-tests-dir-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("it")).unwrap();
        std::fs::write(dir.join("it/main.rs"), "").unwrap();
        std::fs::write(dir.join("a.rs"), "").unwrap();
        std::fs::write(dir.join("notes.md"), "").unwrap();
        assert_eq!(top_level_rs_files(&dir), ["a.rs"]);
        std::fs::write(dir.join("b.rs"), "").unwrap();
        assert_eq!(top_level_rs_files(&dir), ["a.rs", "b.rs"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn code_lines_reports_and_rejects_bad_arguments() {
        assert_eq!(
            dispatch(args(&["code-lines", "--base", "HEAD"]).into_iter()),
            0
        );
        assert_eq!(code_lines(&args(&["--help"])), 0);
        assert_eq!(code_lines(&args(&["--base"])), 2);
        assert_eq!(code_lines(&args(&["--base", "no-such-ref-1151"])), 1);
    }

    #[test]
    fn pr_size_reports_hooks_and_rejects_bad_arguments() {
        assert_eq!(
            dispatch(args(&["pr-size", "--base", "HEAD"]).into_iter()),
            0
        );
        let pr_size = |a: &[&str]| {
            pr_size(&args(a), || {
                r#"{"tool_input":{"command":"git push"}}"#.to_owned()
            })
        };
        assert_eq!(
            pr_size(&["--base", "HEAD", "--branch", "sonar/x", "--hook"]),
            0
        );
        assert_eq!(pr_size(&["--base", "no-such-ref-0135", "--hook"]), 0);
        assert_eq!(pr_size(&["--help"]), 0);
        assert_eq!(pr_size(&["--base"]), 2);
        assert_eq!(pr_size(&["--branch"]), 2);
        assert_eq!(pr_size(&["--size"]), 2);
        assert_eq!(pr_size(&["--base", "no-such-ref-0135"]), 1);
        assert_eq!(
            parse_pr_size_args(&args(&["--hook", "--branch", "t1-a", "--base", "HEAD^1"])),
            Ok(("HEAD^1".to_owned(), Some("t1-a".to_owned()), true))
        );
        assert_eq!(
            parse_pr_size_args(&[]),
            Ok(("origin/main".to_owned(), None, false))
        );
    }

    #[test]
    fn repo_root_points_at_the_workspace_root() {
        let root = repo_root();
        assert!(root.join("Cargo.toml").is_file());
        assert!(root.join("tickets/README.md").is_file());
    }

    #[test]
    fn parse_ticket_lint_args_with_no_args_is_none() {
        assert_eq!(parse_ticket_lint_args(&[]), Ok((None, false)));
    }

    #[test]
    fn parse_ticket_lint_args_reads_the_pr_branch_value() {
        assert_eq!(
            parse_ticket_lint_args(&args(&["--pr-branch", "t0106-x"])),
            Ok((Some("t0106-x".to_string()), false))
        );
    }

    #[test]
    fn parse_ticket_lint_args_reads_check_engine_in_any_order() {
        let want = Ok((Some("t0106-x".to_string()), true));
        assert_eq!(
            parse_ticket_lint_args(&args(&["--check-engine", "--pr-branch", "t0106-x"])),
            want
        );
        assert_eq!(
            parse_ticket_lint_args(&args(&["--pr-branch", "t0106-x", "--check-engine"])),
            want
        );
    }

    #[test]
    fn parse_ticket_lint_args_requires_a_pr_branch_value() {
        assert_eq!(
            parse_ticket_lint_args(&args(&["--pr-branch"])),
            Err("--pr-branch requires a value".to_string())
        );
    }

    #[test]
    fn parse_ticket_lint_args_rejects_unknown_flags() {
        assert_eq!(
            parse_ticket_lint_args(&args(&["--bogus"])),
            Err("unknown argument to ticket-lint: --bogus".to_string())
        );
    }

    #[test]
    fn ticket_lint_fails_fast_on_bad_args() {
        assert_eq!(ticket_lint(&args(&["--pr-branch"])), 2);
    }

    #[test]
    fn ticket_lint_succeeds_on_the_real_repo() {
        assert_eq!(ticket_lint(&[]), 0);
    }

    #[test]
    fn ticket_lint_fails_when_pr_branch_names_an_unknown_ticket() {
        // Ticket 9999 will never exist (see tickets/README.md's numbering),
        // unlike a real open/done ticket id, whose status changes as tickets
        // are worked — this exercises the wrapper's non-zero exit path
        // without depending on the repo's current ticket state.
        assert_eq!(ticket_lint(&args(&["--pr-branch", "t9999-ghost"])), 1);
    }

    #[test]
    fn check_mentions_fails_on_a_bare_mention() {
        let title = "[0710] Dialogue scripts choose the music: @music";
        assert_eq!(dispatch(args(&["check-mentions", title]).into_iter()), 1);
    }

    #[test]
    fn check_mentions_passes_on_backticks_and_an_email_address() {
        for title in [
            "[0710] Dialogue scripts choose the music: `@music`",
            "Mail noreply@anthropic.com about [0001]",
        ] {
            assert_eq!(dispatch(args(&["check-mentions", title]).into_iter()), 0);
        }
    }

    #[test]
    fn check_mentions_takes_exactly_one_argument() {
        assert_eq!(dispatch(args(&["check-mentions"]).into_iter()), 2);
        assert_eq!(dispatch(args(&["check-mentions", "a", "b"]).into_iter()), 2);
    }

    #[test]
    fn dispatch_with_no_command_prints_usage_and_fails() {
        assert_eq!(dispatch(std::iter::empty()), 2);
    }

    #[test]
    fn gates_refuses_an_unknown_option() {
        assert_eq!(dispatch(args(&["gates", "--quick"]).into_iter()), 2);
    }

    /// `--list` runs no gate, so it passes; against `HEAD` it needs no
    /// `origin/main`.
    #[test]
    fn gates_list_passes() {
        let list = ["gates", "--list", "--base", "HEAD"];
        assert_eq!(dispatch(args(&list).into_iter()), 0);
    }

    #[test]
    fn dispatch_with_unknown_command_fails() {
        assert_eq!(dispatch(args(&["bogus"]).into_iter()), 2);
    }

    #[test]
    fn engine_pin_check_passes_on_the_real_repo() {
        assert_eq!(check_report(engine::check(&repo_root())), 0);
        assert_eq!(check_report(Err(vec!["a problem".to_owned()])), 1);
        assert_eq!(engine_pin(&args(&["--check", "--offline"])), 0);
        assert_eq!(engine_pin(&args(&["main"])), 1);
        assert_eq!(engine_pin(&args(&["--bogus"])), 2);
        assert_eq!(engine_pin(&args(&["a", "b"])), 2);
        for (given, job) in [
            (&["--check"][..], PinJob::Check),
            (&["--check", "--offline"], PinJob::CheckOffline),
            (&["--report"], PinJob::Report),
            (&["0.2.0"], PinJob::Move(Some("0.2.0"))),
            (&[], PinJob::Move(None)),
        ] {
            assert_eq!(pin_job(&args(given)), Some(job), "{given:?}");
        }
        assert_eq!(engine(&args(&["--bogus"])), 2);
        assert_eq!(engine(&args(&["--off", "x"])), 2);
    }

    #[test]
    fn assets_pin_takes_check_and_a_base_add_or_resolve() {
        assert_eq!(assets_pin(&args(&[])), 2);
        assert_eq!(assets_pin(&args(&["--check", "--bogus"])), 2);
        assert_eq!(assets_pin(&args(&["--add", "x"])), 2);
        assert_eq!(assets_pin(&args(&["--resolve", "--check"])), 2);
        // HEAD's pin is the working tree's unless this worktree moved it.
        assert_eq!(assets_pin(&args(&["--check", "--base", "HEAD"])), 0);
    }

    #[test]
    fn clean_merged_targets_rejects_unknown_args() {
        // Only the argument check: a real run needs `gh` and would delete
        // build folders.
        assert_eq!(clean_merged_targets(&args(&["--bogus"])), 2);
        assert_eq!(
            dispatch(args(&["clean-merged-targets", "--dry-run", "x"]).into_iter()),
            2
        );
    }

    #[test]
    fn dispatch_runs_ticket_lint() {
        assert_eq!(dispatch(args(&["ticket-lint"]).into_iter()), 0);
    }

    /// What `.github/playtest-levers.sh BASE HEAD` prints for a commit that
    /// writes `changes` (path, text; `None` deletes) over `files`, in a
    /// fresh git repository named `name`.
    #[cfg(unix)]
    fn levers_output(
        name: &str,
        files: &[(&str, &str)],
        changes: &[(&str, Option<&str>)],
    ) -> String {
        use std::process::Command;
        let dir = std::env::temp_dir().join(format!("xtask-levers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap()
        };
        let write = |path: &str, text: Option<&str>| {
            let file = dir.join(path);
            match text {
                Some(text) => {
                    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                    std::fs::write(file, text).unwrap();
                }
                None => std::fs::remove_file(file).unwrap(),
            }
        };
        git(&["init", "-q"]);
        for (path, text) in files {
            write(path, Some(text));
        }
        git(&["add", "-A"]);
        git(&["commit", "-qm", "base"]);
        for (path, text) in changes {
            write(path, *text);
        }
        git(&["add", "-A"]);
        git(&["commit", "-qm", "head"]);
        let diffed_paths = git(&["diff", "--name-only", "--no-renames", "HEAD^", "HEAD"]);
        let script = repo_root().join(".github/playtest-levers.sh");
        let mut child = Command::new("bash")
            .arg(script)
            .args(["HEAD^", "HEAD"])
            .current_dir(&dir)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), diffed_paths.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{out:?}");
        std::fs::remove_dir_all(&dir).unwrap();
        String::from_utf8(out.stdout).unwrap()
    }

    /// Ticket 0173: comments, in-file tests and the content no battle reads
    /// don't play; code, a new file and the bots' recorded wins do, the UI's
    /// replay fixtures don't (0531).
    #[cfg(unix)]
    #[test]
    fn playtest_levers_skip_comments_tests_and_presentation() {
        const COMBAT: &str = "\
//! Combat.
pub fn hit(a: u32) -> u32 {
    // The base.
    a + 1
}

#[cfg(test)]
mod tests {
    #[test]
    fn hits() {
        assert_eq!(super::hit(1), 2);
    }
}
";
        const TERRAIN: &str = "// Terrain.\n(\n    plains: 1,\n)\n";
        const WINNING: &str = "(\n    moves: [1],\n)\n";
        let files = [
            ("crates/core/src/combat.rs", COMBAT),
            ("crates/content/src/credits.rs", "pub fn credits() {}\n"),
            ("crates/content/src/lang/data_tests.rs", "fn a() {}\n"),
            ("assets/data/terrain.ron", TERRAIN),
            ("crates/bots/wins/ch01.ron", WINNING),
        ];
        let plays = |name, changes: &[(&str, Option<&str>)]| {
            let out = levers_output(name, &files, changes);
            assert!(
                out.ends_with("play=true\n") || out.ends_with("play=false\n"),
                "{out}"
            );
            out.ends_with("play=true\n")
        };
        // Skipped.
        let comment = COMBAT.replace("// The base.", "// The base, plus one.\n\n    // More.");
        assert!(!plays(
            "comment",
            &[("crates/core/src/combat.rs", Some(&comment))]
        ));
        let test = COMBAT.replace("hit(1), 2", "hit(2), 3");
        assert!(!plays(
            "test",
            &[("crates/core/src/combat.rs", Some(&test))]
        ));
        let credits = "// Who made it.\npub fn credits() {}\n";
        assert!(!plays(
            "credits",
            &[("crates/content/src/credits.rs", Some(credits))]
        ));
        let terrain = TERRAIN.replace("plains: 1,", "// Open ground.\n    plains: 1,");
        assert!(!plays(
            "terrain",
            &[("assets/data/terrain.ron", Some(&terrain))]
        ));
        let data_tests = ("crates/content/src/lang/data_tests.rs", Some("fn b() {}\n"));
        assert!(!plays("data-tests", &[data_tests]));
        // Played.
        let code = COMBAT.replace("a + 1", "a + 2");
        assert!(plays("code", &[("crates/core/src/combat.rs", Some(&code))]));
        assert!(plays(
            "new",
            &[("crates/core/src/new.rs", Some("// New.\n"))]
        ));
        assert!(plays("deleted", &[("crates/core/src/combat.rs", None)]));
        let winning = WINNING.replace("[1]", "[2]");
        let fixture = "crates/bots/wins/ch01.ron";
        assert!(plays("winning", &[(fixture, Some(&winning))]));
        // trpg-ui's replay fixtures are no army's (0531).
        let replay = (
            "crates/ui/tests/it/fixtures/ch01_winning.ron",
            Some(
                "[]
",
            ),
        );
        assert!(!plays("replay", &[replay]));
        // The engine in the lock file is a lever, another crate there isn't.
        let locks = |engine: &str, serde: &str| {
            format!(
                "version = 4\n\n[[package]]\nname = \"serde\"\nversion = \"{serde}\"\n\n\
                 [[package]]\nname = \"shuyi-core\"\nversion = \"{engine}\"\n"
            )
        };
        let lock = locks("0.1.0", "1.0.0");
        let files = [&files[..], &[("Cargo.lock", lock.as_str())]].concat();
        let locked = |name, lock: &str| {
            levers_output(name, &files, &[("Cargo.lock", Some(lock))]).ends_with("play=true\n")
        };
        assert!(locked("engine", &locks("0.2.0", "1.0.0")));
        assert!(!locked("serde", &locks("0.1.0", "1.0.1")));
        // A test module that isn't at column 0 is code.
        let nested = COMBAT.replace("a + 1\n}", "a + 1\n    #[cfg(test)]\n    mod x {\n    }\n}");
        assert!(plays(
            "nested",
            &[("crates/core/src/combat.rs", Some(&nested))]
        ));
        let out = levers_output(
            "message",
            &files,
            &[("crates/core/src/combat.rs", Some(&test))],
        );
        assert!(
            out.contains("skips: crates/core/src/combat.rs (comments or tests only)"),
            "{out}"
        );
    }

    /// A moved command runs in `trpg-tools`, in xtask's profile, with the
    /// bought art when xtask has it (ADR-0129).
    #[test]
    fn a_moved_command_runs_in_the_game_s_tool_program() {
        let forwarded = |release, private| {
            forward_args(
                "check-script",
                args(&["ch01"]).into_iter(),
                release,
                private,
            )
        };
        assert_eq!(
            forwarded(false, false),
            args(&[
                "run",
                "-q",
                "-p",
                "trpg-tools",
                "--",
                "check-script",
                "ch01"
            ])
        );
        assert_eq!(
            forwarded(true, true),
            args(&[
                "run",
                "-q",
                "-p",
                "trpg-tools",
                "--release",
                "--features",
                "private-assets",
                "--",
                "check-script",
                "ch01",
            ])
        );
    }

    /// The bots' commands run optimised from a debug xtask too (ticket
    /// 0537): `bot-wins` and `playtest`, `--merge` included.
    #[test]
    fn the_bots_commands_always_run_optimised() {
        for (command, rest) in [
            ("playtest", vec!["ch01", "--bot", "all"]),
            ("playtest", vec!["--merge", "a.json", "b.json"]),
            ("bot-wins", vec!["--all"]),
        ] {
            let mut want = args(&["run", "-q", "-p", "trpg-tools", "--release", "--", command]);
            want.extend(args(&rest));
            let got = forward_args(command, args(&rest).into_iter(), false, false);
            assert_eq!(got, want, "{command}");
        }
        for command in OPTIMISED {
            assert!(FORWARDED.contains(command), "{command}");
        }
    }

    /// The note says the optimised build comes first only for the bots'
    /// commands from a debug xtask, and only when that build is stale.
    #[test]
    fn the_build_note_is_for_a_stale_bots_build_from_a_debug_xtask() {
        let note = build_note("playtest", false, || true);
        assert!(note.is_some_and(|n| n.contains("--release")));
        assert!(build_note("bot-wins", false, || true).is_some());
        assert_eq!(build_note("bot-wins", false, || false), None);
        assert_eq!(build_note("playtest", true, || true), None);
        assert_eq!(build_note("check-script", false, || true), None);
    }

    /// The release build is stale when it is missing or a source is newer.
    #[test]
    fn a_release_build_older_than_a_source_is_stale() {
        let dir = std::env::temp_dir().join(format!("xtask-0537-{}", std::process::id()));
        let source = dir.join("crates/a/src");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(source.join("lib.rs"), "").unwrap();
        let file = source.join("lib.rs");
        let modified = |path: &Path| path.metadata().and_then(|m| m.modified()).ok();
        let at = modified(&file).unwrap();
        let earlier = at - std::time::Duration::from_secs(60);
        assert!(newer_than(&dir.join("crates"), earlier, &modified));
        assert!(!newer_than(&dir.join("crates"), at, &modified));
        // A file under `target/` or a hidden folder isn't a source.
        for skipped in ["target", ".git"] {
            let other = dir.join(format!("other/{skipped}"));
            std::fs::create_dir_all(&other).unwrap();
            std::fs::write(other.join("x.rs"), "").unwrap();
        }
        assert!(!newer_than(&dir.join("other"), earlier, &modified));
        let target = dir.join("target");
        assert!(release_tools_stale(&dir, &target), "no build yet");
        let release = target.join("release");
        std::fs::create_dir_all(&release).unwrap();
        let binary = release.join(format!("trpg-tools{}", env::consts::EXE_SUFFIX));
        std::fs::write(&binary, "").unwrap();
        assert!(
            !release_tools_stale(&dir, &target),
            "built after the sources"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// xtask builds without the game (ADR-0129): no crate of the game and
    /// none of the engine's in its manifest, so none in its build.
    #[test]
    fn xtask_depends_on_no_crate_of_the_game_or_the_engine() {
        let manifest =
            std::fs::read_to_string(repo_root().join("crates/xtask/Cargo.toml")).unwrap();
        let dependencies = manifest
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| l.split_once('=').map(|(name, _)| name.trim()));
        for name in dependencies {
            let allowed = name == "trpg-engine-watch"
                || !(name.starts_with("trpg-") || name.starts_with("shuyi-"));
            assert!(allowed, "{name}");
        }
        assert!(manifest.contains("trpg-engine-watch"));
    }

    /// No command is both xtask's own and forwarded.
    #[test]
    fn the_forwarded_commands_are_not_xtask_s_own() {
        for own in [
            "ticket-lint",
            "ticket-next",
            "next-id",
            "id-check",
            "check-mentions",
            "check-leaks",
            "friction-check",
            "engine",
            "engine-pin",
            "clean-merged-targets",
            "code-lines",
            "pr-size",
        ] {
            assert!(!FORWARDED.contains(&own), "{own}");
            assert!(USAGE.contains(own), "{own}");
        }
        for moved in FORWARDED {
            assert!(USAGE.contains(moved), "{moved}");
        }
    }
}
