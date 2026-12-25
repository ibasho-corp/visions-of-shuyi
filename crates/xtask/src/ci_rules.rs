//! Two rules of the workflows that keep CI's minutes on runs a change can
//! fail (ticket 0174), read from the workflows as text, as
//! `workflow_guard` reads them:
//!
//! - every `Swatinem/rust-cache` step saves only on `main`, so a pull
//!   request's caches never evict `main`'s (10.52 GB against the 10 GB cap);
//! - the workflows `changes.yml` counts as docs ([`LIGHT`]) are called by
//!   no pull-request workflow, so a change to one can't break a pull
//!   request's checks;
//! - a workflow that runs cargo or rustup retries a network blip
//!   ([`NET_RETRIES`]), and installs Rust and makes every rustup download
//!   through [`INSTALL_RUST`] (ticket 1543).

use std::collections::BTreeSet;

/// The `save-if:` every rust-cache step carries.
pub const SAVE_IF: &str = "save-if: ${{ github.ref == 'refs/heads/main' }}";

/// The same in a workflow that can build on another engine commit (one that
/// sets `ENGINE_COMMIT`, ADR-0148): that build is no cache for `main`.
pub const SAVE_IF_PINNED: &str =
    "save-if: ${{ github.ref == 'refs/heads/main' && !inputs.engine }}";

/// The workflows and actions no pull-request workflow calls, and that are
/// no pull request's check: `changes.yml`'s `workflow, tested by xtask`
/// line lists the same paths. A path ending in `/*` is every file of that
/// folder. Not the butler action: `demo.yml` runs it on pull requests.
pub const LIGHT: &[&str] = &[
    ".github/workflows/release.yml",
    ".github/workflows/story-kit.yml",
    ".github/workflows/story-mirror.yml",
    ".github/workflows/playtest-itch.yml",
    ".github/workflows/engine-watch.yml",
    ".github/workflows/engine-report.yml",
    ".github/workflows/sonar-triage.yml",
    ".github/workflows/scorecard.yml",
    ".github/dependabot.yml",
];

/// `line` without a trailing comment (` #`) or a whole-line one.
fn uncomment(line: &str) -> &str {
    if line.trim_start().starts_with('#') {
        return "";
    }
    line.find(" #").map_or(line, |at| &line[..at])
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The rust-cache steps of the workflow `file` with text `text` that carry
/// neither [`SAVE_IF`] (in one that sets `ENGINE_COMMIT`,
/// [`SAVE_IF_PINNED`]) nor `save-if: false` (restore only, ticket 0198):
/// one line each, naming the file and the line.
pub fn caches_saving_off_main(file: &str, text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let on_main = if lines.iter().any(|l| l.starts_with("  ENGINE_COMMIT:")) {
        SAVE_IF_PINNED
    } else {
        SAVE_IF
    };
    let mut problems = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let code = uncomment(line).trim_start();
        let dashed = code.starts_with("- ");
        if !code
            .trim_start_matches("- ")
            .starts_with("uses: Swatinem/rust-cache@")
        {
            continue;
        }
        // The step's keys sit at the `uses:` key's indent; the step ends at
        // a line indented less, or at the next `- ` item at the dash's.
        let keys = indent(line) + if dashed { 2 } else { 0 };
        let item = keys - 2;
        let step = lines[at + 1..].iter().take_while(|l| {
            let text = uncomment(l);
            text.trim().is_empty()
                || (indent(text) >= keys
                    && !(indent(text) == item && text.trim_start().starts_with("- ")))
        });
        let saves_on_main = step
            .into_iter()
            .any(|l| [on_main, "save-if: false"].contains(&uncomment(l).trim()));
        if !saves_on_main {
            problems.push(format!(
                "{file}:{}: a rust-cache step without `{on_main}` saves a cache from every \
                 pull request (ticket 0174)",
                at + 1
            ));
        }
    }
    problems
}

/// The lines of the top-level block `key:` (`on:`), without the key.
fn block<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let top = !line.starts_with(' ') && !uncomment(line).trim().is_empty();
        if top {
            inside = uncomment(line).trim_end() == format!("{key}:");
            continue;
        }
        if inside {
            out.push(line);
        }
    }
    out
}

/// The `on:` lines of the `pull_request` (or `pull_request_target`)
/// trigger, `None` when the workflow has none. A one-line `on: [...]` with
/// it gives an empty block.
fn pull_request_trigger(text: &str) -> Option<Vec<&str>> {
    let inline = text.lines().find(|l| l.starts_with("on:")).map(uncomment)?;
    let inline = inline.trim_start_matches("on:").trim();
    if !inline.is_empty() {
        return inline.contains("pull_request").then(Vec::new);
    }
    let on = block(text, "on");
    let start = on.iter().position(|l| {
        let t = uncomment(l);
        indent(t) == 2
            && matches!(
                t.trim().trim_end_matches(':'),
                "pull_request" | "pull_request_target"
            )
    })?;
    Some(
        on[start + 1..]
            .iter()
            .take_while(|l| uncomment(l).trim().is_empty() || indent(uncomment(l)) > 2)
            .copied()
            .collect(),
    )
}

/// The `paths:` of a trigger's lines, as a list or one line `[a, b]`.
fn trigger_paths(trigger: &[&str]) -> Option<Vec<String>> {
    let at = trigger
        .iter()
        .position(|l| uncomment(l).trim_start().starts_with("paths:"))?;
    let unquote = |s: &str| s.trim().trim_matches('"').trim_matches('\'').to_string();
    let rest = uncomment(trigger[at]).trim_start()["paths:".len()..].trim();
    if let Some(list) = rest.strip_prefix('[') {
        return Some(list.trim_end_matches(']').split(',').map(unquote).collect());
    }
    Some(
        trigger[at + 1..]
            .iter()
            .map(|l| uncomment(l).trim())
            .take_while(|l| l.is_empty() || l.starts_with("- "))
            .filter(|l| !l.is_empty())
            .map(|l| unquote(&l[2..]))
            .collect(),
    )
}

/// The local files a workflow or action `uses:`: `./.github/…` with no
/// version, as paths from the root (an action's folder ends in `/`).
fn local_uses(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| {
            let code = uncomment(l).trim().trim_start_matches("- ");
            let target = code.strip_prefix("uses:")?.trim().trim_matches('"');
            let path = target.strip_prefix("./")?;
            let workflow = std::path::Path::new(path)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("yml") || e.eq_ignore_ascii_case("yaml"));
            Some(if workflow {
                path.to_string()
            } else {
                format!("{}/", path.trim_end_matches('/'))
            })
        })
        .collect()
}

/// Whether `path` (a workflow's, or an action folder's ending in `/`) is on
/// the list `light`.
fn is_light(light: &[&str], path: &str) -> bool {
    light.iter().any(|&l| match l.strip_suffix('*') {
        Some(folder) => path.starts_with(folder),
        None => l == path,
    })
}

/// What breaks the [`LIGHT`] rule among `files`, each (path from the root,
/// text): a pull-request workflow that reaches a light workflow or action
/// through `uses:` (directly or through a workflow or action it calls),
/// and a light workflow whose own `pull_request` trigger has no `paths`, or
/// names a path that is neither its own file nor light.
pub fn light_problems(light: &[&str], files: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    let text_of = |path: &str| {
        files.iter().find_map(|(p, t)| {
            let action = format!("{path}action.yml");
            (p == path || p == &action).then_some(t.as_str())
        })
    };
    for (path, text) in files {
        let Some(trigger) = pull_request_trigger(text) else {
            continue;
        };
        if is_light(light, path) {
            match trigger_paths(&trigger) {
                None => problems.push(format!(
                    "{path}: a light workflow runs on every pull request: give its \
                     `pull_request` trigger `paths` naming only its own files"
                )),
                Some(paths) => {
                    for p in paths.iter().filter(|p| *p != path && !is_light(light, p)) {
                        problems.push(format!(
                            "{path}: its `pull_request` trigger's `paths` names `{p}`, \
                             not one of its own files"
                        ));
                    }
                }
            }
            continue;
        }
        // Every local file it reaches, through calls of calls.
        let mut seen = BTreeSet::new();
        let mut todo: Vec<String> = local_uses(text).into_iter().collect();
        while let Some(used) = todo.pop() {
            if !seen.insert(used.clone()) {
                continue;
            }
            if is_light(light, &used) {
                problems.push(format!(
                    "{path}: a pull-request workflow uses `{used}`, which changes.yml counts \
                     as docs (ticket 0174): take it off the list, or the call out"
                ));
            }
            if let Some(text) = text_of(&used) {
                todo.extend(local_uses(text));
            }
        }
    }
    problems
}

/// The paths of `changes.yml`'s `workflow, tested by xtask` case line.
pub fn changes_light_line(changes: &str) -> Vec<String> {
    changes
        .lines()
        .find(|l| l.contains("echo \"workflow, tested by xtask: "))
        .and_then(|l| l.trim().split_once(')'))
        .map_or_else(Vec::new, |(paths, _)| {
            paths.split('|').map(str::to_string).collect()
        })
}

/// The `apt-get update` lines of `text` (a workflow or a script, `file`)
/// with no `||` after them on the same line, one line each naming the file
/// and the line (ticket 1500). A runner image can carry a third-party apt
/// source that answers 403, so the update exits 100 after it refreshed
/// every Ubuntu list; written `apt-get update || echo "::warning::..."`
/// with the install on its own line, the step's status is the install's.
/// An `&&` or `;` between the update and the `||` doesn't count: the `||`
/// then guards a different command.
pub fn apt_updates_without_fallback(file: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let code = uncomment(line);
        let Some(start) = code.find("apt-get update") else {
            continue;
        };
        let after = &code[start + "apt-get update".len()..];
        let guarded = after
            .find("||")
            .is_some_and(|or| !after[..or].contains("&&") && !after[..or].contains(';'));
        if !guarded {
            problems.push(format!(
                "{file}:{}: `apt-get update` with no `|| echo \"::warning::...\"` after it: \
                 a failing third-party apt source would stop the step (ticket 1500)",
                at + 1
            ));
        }
    }
    problems
}

/// The retries a workflow that runs cargo or rustup sets at its top `env:`,
/// at the engine's values (ticket 1543, engine ticket 4226): cargo's waits
/// grow to 10 s, so 40 tries outlast a few minutes without a network.
pub const NET_RETRIES: &[(&str, u32)] = &[("CARGO_NET_RETRY", 40), ("RUSTUP_MAX_RETRIES", 10)];

/// The script that installs Rust and makes every other rustup download,
/// trying again over a few minutes (ticket 1543).
pub const INSTALL_RUST: &str = "scripts/install-rust.sh";

/// The shell commands of one line, each its words: the line's code without
/// a `- `, a `run:` and quoted text, cut at `( ) | ; & ! { } < >` and
/// backticks, with `if`, `then` and the like and `NAME=value` before a
/// command skipped. Prose cut at a `(` can read as a command; quoted
/// messages and comments can't.
fn shell_commands(line: &str) -> Vec<Vec<String>> {
    let code = uncomment(line).trim().trim_start_matches("- ");
    let code = code.strip_prefix("run:").unwrap_or(code);
    let mut plain = String::new();
    let mut quote = None;
    for c in code.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if "()|;&!{}<>`".contains(c) => plain.push_str(" ; "),
            None => plain.push(c),
        }
    }
    let mut commands: Vec<Vec<String>> = Vec::new();
    let mut start = true;
    for word in plain.split_whitespace() {
        if word == ";" {
            start = true;
        } else if start {
            let keyword = matches!(
                word,
                "if" | "then" | "do" | "else" | "elif" | "while" | "until" | "time" | "exec"
            );
            let assignment = word.contains('=') && !word.starts_with('-');
            if !(keyword || assignment) {
                commands.push(vec![word.to_string()]);
                start = false;
            }
        } else if let Some(command) = commands.last_mut() {
            command.push(word.to_string());
        }
    }
    commands
}

/// What a command does with Rust: installs the pinned Rust through
/// [`INSTALL_RUST`], downloads with rustup outside it, or only runs cargo
/// or rustup.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rust {
    Install,
    BareDownload,
    Runs,
}

fn rust_use(command: &[String]) -> Option<Rust> {
    if let Some(at) = command.iter().position(|w| w.ends_with(INSTALL_RUST)) {
        let rest: Vec<&str> = command[at + 1..].iter().map(String::as_str).collect();
        return Some(match rest.as_slice() {
            [] | ["toolchain", "install", ..] => Rust::Install,
            _ => Rust::Runs,
        });
    }
    match command[0].as_str() {
        "cargo" | "rustc" => Some(Rust::Runs),
        "rustup" => {
            let words: Vec<&str> = command[1..]
                .iter()
                .map(String::as_str)
                .filter(|w| !w.starts_with('-'))
                .collect();
            let download = matches!(
                words.as_slice(),
                ["install" | "update", ..]
                    | ["toolchain" | "target", "install" | "add", ..]
                    | ["component", "add", ..]
                    | ["show"]
            );
            Some(if download {
                Rust::BareDownload
            } else {
                Rust::Runs
            })
        }
        _ => None,
    }
}

/// Each line of `text` that uses Rust, with its line number from 1: the
/// rust-toolchain action counts as an install.
fn rust_lines(text: &str) -> Vec<(usize, Rust)> {
    let mut out = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let code = uncomment(line).trim().trim_start_matches("- ");
        if code.trim_end_matches('/') == "uses: ./.github/actions/rust-toolchain" {
            out.push((at + 1, Rust::Install));
            continue;
        }
        out.extend(
            shell_commands(line)
                .iter()
                .filter_map(|c| rust_use(c))
                .map(|r| (at + 1, r)),
        );
    }
    out
}

/// The rustup downloads of `text` (a workflow or an action, `file`) that
/// don't go through [`INSTALL_RUST`], one line each (ticket 1543): rustup
/// fetches a channel's manifest once, with no retry.
pub fn bare_rustup_downloads(file: &str, text: &str) -> Vec<String> {
    rust_lines(text)
        .into_iter()
        .filter(|(_, r)| *r == Rust::BareDownload)
        .map(|(line, _)| {
            format!(
                "{file}:{line}: a rustup download outside `bash {INSTALL_RUST}`: a network \
                 blip fails it (ticket 1543)"
            )
        })
        .collect()
}

/// What breaks the network-retry rules in the workflow `file` with text
/// `text` (ticket 1543): one that runs cargo or rustup without both
/// [`NET_RETRIES`] at its top `env:`, and a job whose first use of cargo
/// or rustup comes before it installs the pinned Rust through
/// [`INSTALL_RUST`] (rustup's proxy would download it unretried).
pub fn net_retry_problems(file: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if rust_lines(text).is_empty() {
        return problems;
    }
    let env = block(text, "env");
    for (name, least) in NET_RETRIES {
        let value = env.iter().find_map(|l| {
            let (key, value) = uncomment(l).trim().split_once(':')?;
            (key == *name).then(|| {
                value
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .parse::<u32>()
            })
        });
        if !matches!(value, Some(Ok(v)) if v >= *least) {
            problems.push(format!(
                "{file}: runs cargo or rustup without `{name}: {least}` (or more) at its top \
                 `env:` (ticket 1543)"
            ));
        }
    }
    // The jobs: keys at indent 2 under the top-level `jobs:`.
    let lines: Vec<&str> = text.lines().collect();
    let mut jobs: Vec<(&str, usize, usize)> = Vec::new();
    let mut inside = false;
    for (at, line) in lines.iter().enumerate() {
        let code = uncomment(line);
        if code.trim().is_empty() {
            continue;
        }
        if !line.starts_with(' ') {
            inside = code.trim_end() == "jobs:";
            if let Some(job) = jobs.last_mut() {
                job.2 = job.2.min(at);
            }
            continue;
        }
        if inside && indent(code) == 2 {
            if let Some(job) = jobs.last_mut() {
                job.2 = at;
            }
            jobs.push((code.trim().trim_end_matches(':'), at, lines.len()));
        }
    }
    for (job, from, to) in jobs {
        let first = rust_lines(&lines[from..to].join("\n"))
            .into_iter()
            .find(|(_, r)| *r != Rust::BareDownload);
        if let Some((line, Rust::Runs)) = first {
            problems.push(format!(
                "{file}:{}: job `{job}` runs cargo or rustup before `bash {INSTALL_RUST}` (or \
                 the rust-toolchain action) installs the pinned Rust (ticket 1543)",
                from + line
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const RETRYING: &str = "name: Made up

on:
  push:

env:
  CARGO_TERM_COLOR: always
  CARGO_NET_RETRY: 40
  RUSTUP_MAX_RETRIES: \"10\"

jobs:
  docs:
    runs-on: ubuntu-latest
    steps:
      - run: echo \"no cargo (cargo xtask) here\" # cargo test
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@abc # v1
      - uses: ./.github/actions/rust-toolchain
      - run: bash scripts/install-rust.sh target add thumbv7em-none-eabihf
      - run: |
          version=$(cargo metadata --format-version 1)
          rustup show active-toolchain > /dev/null
  web:
    runs-on: windows-latest
    steps:
      - run: bash scripts/install-rust.sh
      - run: if cargo test; then rustup toolchain list; fi
";

    #[test]
    fn a_workflow_that_retries_and_installs_through_the_script_passes() {
        assert_eq!(net_retry_problems("x.yml", RETRYING), Vec::<String>::new());
        assert_eq!(
            bare_rustup_downloads("x.yml", RETRYING),
            Vec::<String>::new()
        );
        // A workflow with no cargo needs no retries.
        let no_rust = "on: push\njobs:\n  a:\n    steps:\n      - run: echo cargo\n      - uses: taiki-e/install-action@abc\n        with:\n          tool: cargo-about\n";
        assert_eq!(net_retry_problems("y.yml", no_rust), Vec::<String>::new());
    }

    #[test]
    fn a_workflow_without_the_retries_fails() {
        let without = RETRYING.replace("  CARGO_NET_RETRY: 40\n", "");
        let problems = net_retry_problems("x.yml", &without);
        assert_eq!(problems.len(), 1, "{problems:#?}");
        assert!(problems[0].contains("`CARGO_NET_RETRY: 40`"));
        let fewer = RETRYING.replace("\"10\"", "3");
        assert!(net_retry_problems("x.yml", &fewer)[0].contains("RUSTUP_MAX_RETRIES"));
        // In a job's `env:`, not the top one.
        let in_job = without.replace(
            "    runs-on: windows-latest\n",
            "    runs-on: windows-latest\n    env:\n      CARGO_NET_RETRY: 40\n",
        );
        assert_eq!(net_retry_problems("x.yml", &in_job).len(), 1);
    }

    #[test]
    fn a_bare_rustup_download_fails() {
        let bare = RETRYING
            .replace(
                "bash scripts/install-rust.sh target add",
                "rustup target add",
            )
            .replace("rustup toolchain list", "rustup component add llvm-tools")
            .replace(
                "      - run: bash scripts/install-rust.sh\n",
                "      - run: rustup show > /dev/null\n",
            );
        let problems = bare_rustup_downloads("x.yml", &bare);
        assert_eq!(problems.len(), 3, "{problems:#?}");
        for (problem, line) in problems.iter().zip([21, 28, 29]) {
            assert!(
                problem.starts_with(&format!("x.yml:{line}: a rustup download")),
                "{problem}"
            );
        }
        // And the web job now runs cargo with no install before it.
        let problems = net_retry_problems("x.yml", &bare);
        assert_eq!(problems.len(), 1, "{problems:#?}");
        assert!(
            problems[0].starts_with("x.yml:29: job `web` runs cargo"),
            "{}",
            problems[0]
        );
        for (line, download) in [
            ("rustup toolchain install --no-self-update", true),
            ("rustup update stable", true),
            ("rustup show home", false),
            ("rustup toolchain list --quiet", false),
            ("curl -sSf https://sh.rustup.rs | sh -s -- -y", false),
        ] {
            assert_eq!(
                bare_rustup_downloads("a", line).len(),
                usize::from(download),
                "{line}"
            );
        }
    }

    #[test]
    fn a_job_running_cargo_before_the_install_fails() {
        let late = RETRYING.replace(
            "      - uses: ./.github/actions/rust-toolchain\n      - run: bash scripts/install-rust.sh target add thumbv7em-none-eabihf\n",
            "      - run: bash scripts/install-rust.sh target add thumbv7em-none-eabihf\n      - uses: ./.github/actions/rust-toolchain\n",
        );
        let problems = net_retry_problems("x.yml", &late);
        assert_eq!(problems.len(), 1, "{problems:#?}");
        assert!(
            problems[0].starts_with("x.yml:20: job `build`"),
            "{}",
            problems[0]
        );
    }

    const CACHED: &str = "name: Made up

on:
  push:

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@abc # v1
      - uses: Swatinem/rust-cache@abc # v2
        with:
          cache-targets: false
          save-if: ${{ github.ref == 'refs/heads/main' }}
      - name: Cache again
        uses: Swatinem/rust-cache@abc # v2
        with:
          # a comment
          save-if: ${{ github.ref == 'refs/heads/main' }}
      - run: cargo test
";

    #[test]
    fn a_rust_cache_saving_only_on_main_passes_and_one_without_fails() {
        assert_eq!(
            caches_saving_off_main("x.yml", CACHED),
            Vec::<String>::new()
        );
        // Without it, or with it on the next step only.
        let bare = CACHED.replacen(
            "          save-if: ${{ github.ref == 'refs/heads/main' }}\n",
            "",
            1,
        );
        let problems = caches_saving_off_main("x.yml", &bare);
        assert_eq!(problems.len(), 1, "{problems:#?}");
        assert!(problems[0].starts_with("x.yml:11: a rust-cache step"));
        let commented = CACHED.replace(
            "          save-if: ${{ github.ref == 'refs/heads/main' }}",
            "          # save-if: ${{ github.ref == 'refs/heads/main' }}",
        );
        assert_eq!(caches_saving_off_main("x.yml", &commented).len(), 2);
        let next_step = "      - uses: Swatinem/rust-cache@abc\n      - uses: x/y@abc\n        with:\n          save-if: ${{ github.ref == 'refs/heads/main' }}\n";
        assert_eq!(caches_saving_off_main("x.yml", next_step).len(), 1);
        // Restore only passes; `save-if: true` doesn't.
        let restore_only = CACHED.replacen(
            "save-if: ${{ github.ref == 'refs/heads/main' }}",
            "save-if: false",
            1,
        );
        assert_eq!(
            caches_saving_off_main("x.yml", &restore_only),
            Vec::<String>::new()
        );
        let always = CACHED.replacen(
            "save-if: ${{ github.ref == 'refs/heads/main' }}",
            "save-if: true",
            1,
        );
        assert_eq!(caches_saving_off_main("x.yml", &always).len(), 1);
        // A workflow that builds on another engine commit saves none of it.
        let pinned = format!("env:\n  ENGINE_COMMIT: ${{{{ inputs.engine }}}}\n{CACHED}");
        assert_eq!(caches_saving_off_main("x.yml", &pinned).len(), 2);
        let pinned = pinned.replace(SAVE_IF, SAVE_IF_PINNED);
        assert_eq!(caches_saving_off_main("x.yml", &pinned), [] as [String; 0]);
    }

    fn files(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(p, t)| ((*p).to_string(), (*t).to_string()))
            .collect()
    }

    const LIGHT_LIST: &[&str] = &[".github/workflows/release.yml", ".github/actions/butler/*"];

    const RELEASE: &str = "on:\n  push:\n    tags: ['v*']\n  pull_request:\n    paths: [.github/workflows/release.yml]\njobs:\n  a:\n    steps:\n      - uses: ./.github/actions/butler\n";
    const CI: &str = "on:\n  pull_request:\n    types: [opened]\n  push:\njobs:\n  changes:\n    uses: ./.github/workflows/changes.yml\n  a:\n    steps:\n      - uses: ./.github/actions/private-assets\n";
    const CHANGES: &str =
        "on:\n  workflow_call:\njobs:\n  d:\n    steps:\n      - uses: actions/checkout@abc\n";
    const PRIVATE: &str = "runs:\n  using: composite\n  steps:\n    - uses: actions/checkout@abc\n";

    #[test]
    fn a_light_workflow_no_pull_request_workflow_calls_passes() {
        let all = files(&[
            (".github/workflows/release.yml", RELEASE),
            (".github/workflows/ci.yml", CI),
            (".github/workflows/changes.yml", CHANGES),
            (".github/actions/private-assets/action.yml", PRIVATE),
            (".github/actions/butler/action.yml", PRIVATE),
        ]);
        assert_eq!(light_problems(LIGHT_LIST, &all), Vec::<String>::new());
    }

    #[test]
    fn a_light_workflow_a_pull_request_workflow_reaches_fails() {
        // Called by a workflow ci.yml calls, and an action used directly.
        let changes = CHANGES.replace(
            "actions/checkout@abc",
            "./.github/actions/butler # through a call",
        );
        let ci = CI.replace(
            "./.github/actions/private-assets",
            "./.github/workflows/release.yml",
        );
        let all = files(&[
            (".github/workflows/ci.yml", &ci),
            (".github/workflows/changes.yml", &changes),
        ]);
        let problems = light_problems(LIGHT_LIST, &all);
        assert_eq!(problems.len(), 2, "{problems:#?}");
        assert!(
            problems
                .iter()
                .all(|p| p.starts_with(".github/workflows/ci.yml: a pull-request"))
        );
        assert!(
            problems
                .iter()
                .any(|p| p.contains("`.github/actions/butler/`"))
        );
        assert!(
            problems
                .iter()
                .any(|p| p.contains("`.github/workflows/release.yml`"))
        );
    }

    #[test]
    fn a_light_workflow_on_every_pull_request_fails() {
        let everywhere = RELEASE.replace("    paths: [.github/workflows/release.yml]\n", "");
        let wider = RELEASE.replace(
            "[.github/workflows/release.yml]",
            "[.github/workflows/release.yml, \"crates/**\"]",
        );
        let listed = RELEASE.replace(
            "    paths: [.github/workflows/release.yml]\n",
            "    paths:\n      - .github/workflows/release.yml\n      - .github/actions/butler/action.yml\n",
        );
        let check =
            |t: &str| light_problems(LIGHT_LIST, &files(&[(".github/workflows/release.yml", t)]));
        assert!(check(&everywhere)[0].contains("runs on every pull request"));
        assert!(check(&wider)[0].contains("names `crates/**`"));
        assert_eq!(check(&listed), Vec::<String>::new());
    }

    #[test]
    fn the_pull_request_trigger_is_found_in_each_spelling() {
        assert!(pull_request_trigger("on: [push, pull_request]\n").is_some());
        assert!(pull_request_trigger("on: push\n").is_none());
        assert!(pull_request_trigger("on:\n  pull_request_target:\n").is_some());
        assert!(pull_request_trigger("on:\n  push:\n    branches: [pull_request]\n").is_none());
        assert_eq!(
            changes_light_line("  a|b/*) echo \"workflow, tested by xtask: $path\"; x ;;\n"),
            ["a", "b/*"]
        );
    }

    #[test]
    fn an_apt_update_is_followed_by_or_alone() {
        let passing = "      - run: |\n          sudo apt-get update || echo \"::warning::x\"\n          \
                       sudo apt-get install -y libx11-dev\n          # apt-get update in a comment\n";
        assert_eq!(
            apt_updates_without_fallback("ok.yml", passing),
            Vec::<String>::new()
        );
        let failing = "steps:\n  - run: sudo apt-get update && sudo apt-get install -y x\n  \
                       - run: |\n      apt-get update\n      apt-get update -q && x || echo y\n      \
                       apt-get update; true || echo y\n";
        let problems = apt_updates_without_fallback("bad.yml", failing);
        assert_eq!(problems.len(), 4, "{problems:?}");
        for (problem, line) in problems.iter().zip([2, 4, 5, 6]) {
            assert!(
                problem.starts_with(&format!("bad.yml:{line}: ")),
                "{problem}"
            );
        }
    }
}
