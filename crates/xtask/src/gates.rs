//! `cargo xtask gates` (ticket 0145, ported from Shuyi Engine's `gates.rs`,
//! engine#2054): the local gates a diff needs, run fast to slow, and a
//! summary block naming `HEAD` for the PR's body.
//!
//! Which gates a diff needs comes from CI's own rules: the classifier in
//! `.github/workflows/changes.yml` is read at run time, and its `case` arms
//! decide the `code` and `workflows` outputs and the `doc_crates` list for
//! the diff's paths, as they do on a pull request. Each gate names the job
//! it mirrors and the outputs that job's `if:` reads; a test holds
//! [`GATES`] to the jobs of [`GATE_WORKFLOWS`], so a job CI gains is a gate
//! here, or a CI-only one with its reason.
//!
//! One rule of the classifier is CI's alone: a change to the private
//! content's pins that keeps the effective pin's tree (a re-pin, a `[pin]
//! Land` fold) counts as docs only with the deploy key, so here, as on a
//! fork, it counts as code.
//!
//! The commands are the ones CI runs; the `run-gates` skill says what each
//! gate means and this machine's environment.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_norway::Value;

pub mod push_guard;

/// The workflows whose jobs are gates: every job in them is a gate, CI-only
/// or not, or one of [`NOT_GATES`].
#[cfg(test)]
pub const GATE_WORKFLOWS: &[&str] = &["ci.yml", "security.yml"];

/// The other workflows a pull request runs, each CI's alone, with why.
pub const CI_ONLY_WORKFLOWS: &[(&str, &str)] = &[
    (
        "codeql.yml",
        "CodeQL's analysis of the code and the workflows",
    ),
    (
        "demo.yml",
        "exports the Chapter 1 demo and reads its package for later chapters",
    ),
    (
        "mutants.yml",
        "cargo mutants on the diff: never on Nick's machine (the run-gates skill lists them)",
    ),
    (
        "playtest.yml",
        "the persona bots play every battle 100 times",
    ),
];

/// The jobs of [`GATE_WORKFLOWS`] that are no gate: the classifier and the
/// check that reads the other jobs' results, and the report of that check
/// to the engine on `main` (ticket 1426), which a pull request never runs.
#[cfg(test)]
pub const NOT_GATES: &[&str] = &["changes", "ci-result", "engine-status"];

/// Which of `changes.yml`'s outputs a gate's job runs under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    /// No filter: every pull request runs it.
    Always,
    /// `needs.changes.outputs.<name> == 'true'`.
    Output(&'static str),
    /// Either output is `'true'`.
    Either(&'static str, &'static str),
    /// `code != 'true' && doc_crates != ''`: a docs-only diff that touches a
    /// Markdown file a crate reads (ADR-0098).
    DocCrates,
}

/// `code`: anything but docs-only paths.
const CODE: Filter = Filter::Output("code");

impl Filter {
    /// The outputs the job's `if:` names, sorted.
    #[cfg(test)]
    pub fn outputs(self) -> Vec<&'static str> {
        let mut names = match self {
            Self::Always => vec![],
            Self::Output(name) => vec![name],
            Self::Either(a, b) => vec![a, b],
            Self::DocCrates => vec!["code", "doc_crates"],
        };
        names.sort_unstable();
        names
    }

    /// Whether a diff the classifier gave `classified` for runs the job, or
    /// why not.
    fn applies(self, classified: &Classified) -> Result<(), String> {
        let flag = |name: &str| classified.flags.get(name).copied().unwrap_or(true);
        let not = match self {
            Self::Always => None,
            Self::Output(name) => {
                (!flag(name)).then(|| format!("CI's `{name}` filter is false for this diff"))
            }
            Self::Either(a, b) => (!flag(a) && !flag(b))
                .then(|| format!("CI's `{a}` and `{b}` filters are false for this diff")),
            Self::DocCrates if flag("code") => {
                Some("the diff changes code: `test` runs every crate's tests".into())
            }
            Self::DocCrates => classified
                .doc_crates
                .is_empty()
                .then(|| "no Markdown file a crate reads changed".into()),
        };
        not.map_or(Ok(()), Err)
    }
}

/// One gate: the job it mirrors, when it applies, and its commands, or why
/// it is CI's alone.
#[derive(Debug, Clone, Copy)]
pub struct Gate {
    /// Its name in the summary.
    pub name: &'static str,
    /// The workflow of its job, one of [`GATE_WORKFLOWS`].
    pub workflow: &'static str,
    /// The job it mirrors.
    pub job: &'static str,
    /// The job's filter.
    pub filter: Filter,
    /// Whether `--fast` (the pre-push hook) runs it: it takes seconds.
    pub fast: bool,
    /// Whether only `--fast` runs it: it guards the push itself, not the
    /// code (`push-guard`, ticket 0197).
    pub push_only: bool,
    /// Whether its commands run without `gh`'s login ([`HERMETIC_UNSET`]).
    pub hermetic: bool,
    /// Its commands, in order: `NAME=value` words, then the program and its
    /// arguments. A word may be in double quotes; a word that is a
    /// placeholder of
    /// [`Words`] becomes its words.
    pub steps: &'static [&'static str],
    /// Why CI alone runs it, when it does.
    pub ci_only: Option<&'static str>,
    /// What to say after a failure: how to fix it.
    pub hint: Option<&'static str>,
}

const fn gate(name: &'static str, job: &'static str, filter: Filter) -> Gate {
    Gate {
        name,
        workflow: "ci.yml",
        job,
        filter,
        fast: false,
        push_only: false,
        hermetic: false,
        steps: &[],
        ci_only: None,
        hint: None,
    }
}

impl Gate {
    const fn steps(mut self, steps: &'static [&'static str]) -> Self {
        self.steps = steps;
        self
    }

    const fn fast(mut self) -> Self {
        self.fast = true;
        self
    }

    const fn push_only(mut self) -> Self {
        self.fast = true;
        self.push_only = true;
        self
    }

    const fn hermetic(mut self) -> Self {
        self.hermetic = true;
        self
    }

    const fn security(mut self) -> Self {
        self.workflow = "security.yml";
        self
    }

    const fn hint(mut self, hint: &'static str) -> Self {
        self.hint = Some(hint);
        self
    }

    const fn ci_only(mut self, why: &'static str) -> Self {
        self.ci_only = Some(why);
        self
    }
}

/// What a hermetic gate's tests can't see: `gh` reads its login from
/// `GH_CONFIG_DIR`, which points at an empty folder, and from these.
pub const HERMETIC_UNSET: &[&str] = &["GH_TOKEN", "GITHUB_TOKEN", "GH_ENTERPRISE_TOKEN"];

/// The empty folder a hermetic gate's `GH_CONFIG_DIR` names, from the root.
pub const EMPTY_GH_CONFIG: &str = "target/gates/gh-empty";

const TEST_HINT: &str = "a test that reached the network fails here: it runs `gh` with a fake on PATH, or is marked network-only (the run-gates skill, \"The tests never reach the network\")";

/// Every gate, fast to slow: a run stops at the first failure.
pub const GATES: &[Gate] = &[
    gate("fmt", "fmt", CODE)
        .fast()
        .hint("run `cargo fmt --all`")
        .steps(&["cargo fmt --all --check"]),
    gate("typos", "typos", Filter::Always)
        .security()
        .fast()
        .steps(&["typos"]),
    gate("ticket-lint", "tickets", Filter::Always)
        .fast()
        .steps(&["cargo xtask ticket-lint {pr-branch}"]),
    // CI's `id-check` judges the PR; this, HEAD before the push, against
    // the local `origin/main` (not fetched: the hook stays fast) and the
    // open PRs from `gh`. Offline it passes with a note (ticket 1506).
    gate("id-check", "tickets", Filter::Always)
        .fast()
        .hint("take a free number with `cargo xtask next-id ticket <block>` (or `next-id adr`) and renumber")
        .steps(&["cargo xtask id-check --main origin/main --local {pr-branch}"]),
    // CI checks the PR's title: here, the last commit's subject.
    gate("check-mentions", "tickets", Filter::Always)
        .fast()
        .steps(&["cargo xtask check-mentions {subject}"]),
    // No CI job runs it: a push to a merged PR's branch, or one built on
    // the local engine checkout, would be lost or red (ticket 0197). Its
    // job is the tickets', whose checks it sits with.
    gate("push-guard", "tickets", Filter::Always)
        .push_only()
        .steps(&["cargo xtask push-guard"]),
    gate("skill loaders", "tickets", Filter::Always)
        .steps(&["pwsh -File scripts/sync-agent-skills.ps1 -Check"]),
    gate("tickets' checks", "tickets", Filter::Always).steps(&[
        "cargo xtask check-leaks",
        "cargo xtask engine-pin --check",
        // A sweep due and not filed fails here (ticket 1174, ADR-0092).
        "cargo xtask friction-check",
        "cargo xtask assets-pin --check",
        "cargo xtask pr-size",
    ]),
    gate("deny", "deny", CODE)
        .security()
        .steps(&["cargo deny check"]),
    // `cargo-machete` itself: started by cargo under `cargo xtask`, it
    // reads its subcommand's name as a folder to check.
    gate("machete", "machete", CODE)
        .security()
        .steps(&["cargo-machete"]),
    gate("clippy", "clippy", CODE)
        .steps(&["cargo clippy --workspace --all-targets --locked -- -D warnings"]),
    // CI's seed, so a red proptest reproduces here (ticket 0150).
    gate("test", "test", CODE)
        .hermetic()
        .hint(TEST_HINT)
        .steps(&["PROPTEST_RNG_SEED=150 cargo test --workspace --locked --no-fail-fast"]),
    gate("doc-tests", "doc-tests", Filter::DocCrates)
        .hermetic()
        .hint(TEST_HINT)
        .steps(&["PROPTEST_RNG_SEED=150 cargo test --locked {doc-crates}"]),
    gate("shuyi-checks", "shuyi-checks", Filter::Always).steps(&[
        "cargo shuyi check-keys",
        "cargo xtask skill-pack --check",
        "cargo shuyi check-skills .claude/skills",
        "cargo shuyi check-text",
        // play.ron's scenarios (ticket 1493). CI's step prints only the
        // lines naming them, never the value found or the frame (ADR-0117).
        "cargo shuyi verify",
        "cargo shuyi check --target all",
        "cargo shuyi app-info --check",
        "cargo shuyi lint",
    ]),
    gate("docs", "docs", CODE)
        .steps(&["RUSTDOCFLAGS=\"-D warnings\" cargo doc --workspace --no-deps --locked"]),
    gate("no-std", "no-std", CODE).steps(&[
        "cargo build -p trpg-core --no-default-features --target thumbv7em-none-eabihf --locked",
        "cargo build -p trpg-content --no-default-features --target thumbv7em-none-eabihf --locked",
        "cargo build -p trpg-ui --no-default-features --target thumbv7em-none-eabihf --locked",
    ]),
    // CI's job packages it too (`cargo shuyi web`); the build is what a
    // change breaks.
    gate("wasm", "wasm", CODE)
        .steps(&["cargo build -p trpg-app --target wasm32-unknown-unknown --locked"]),
    // CI's job also links and packs the device game with the ARM compiler.
    gate("playdate", "playdate", CODE).steps(&[
        "cargo clippy -p trpg-playdate --features sdk --target thumbv7em-none-eabihf --locked -- -D warnings",
        "cargo clippy -p trpg-playdate --features sdk,bench --target thumbv7em-none-eabihf --locked -- -D warnings",
    ]),
    // CI's alone, with why.
    gate("export", "export", CODE).ci_only(
        "exports the web package with the crates' licenses report, for the bench's package budget",
    ),
    gate("bench", "bench", CODE).ci_only("counts instructions with Valgrind on a runner"),
    // On a push to main whatever changed; on a pull request only when a
    // workflow did, to check its builds (ticket 0198).
    gate("deps-cache", "deps-cache", Filter::Output("workflows"))
        .ci_only("saves the dependencies' builds to main's Actions cache"),
    gate("sonar", "sonar", Filter::Always)
        .ci_only("the SonarCloud scan of clippy's and the tests' reports"),
    gate("zizmor", "zizmor", Filter::Either("code", "workflows"))
        .security()
        .ci_only("the zizmor action audits the workflows"),
];

/// `gates`' options.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    /// `--base <ref>`: the diff is from where `HEAD` left it.
    pub base: Option<String>,
    /// `--fast`: only the gates that take seconds.
    pub fast: bool,
    /// `--full`: every gate, as CI on a code change, whatever the diff.
    pub full: bool,
    /// `--list`: say what would run, and run nothing.
    pub list: bool,
}

pub const USAGE: &str = "usage: cargo xtask gates [--fast] [--full] [--list] [--base <ref>]";

impl Options {
    /// The options `args` give, or `None` on anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Self::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--base" => options.base = Some(rest.next()?.clone()),
                "--fast" => options.fast = true,
                "--full" => options.full = true,
                "--list" => options.list = true,
                _ => return None,
            }
        }
        Some(options)
    }

    /// The command these options are, for the summary.
    fn command(&self) -> String {
        let mut command = "cargo xtask gates".to_owned();
        for (on, flag) in [
            (self.fast, " --fast"),
            (self.full, " --full"),
            (self.list, " --list"),
        ] {
            if on {
                command.push_str(flag);
            }
        }
        command
    }
}

/// What a diff makes of a gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// It runs.
    Run,
    /// It doesn't apply, and why.
    NotNeeded(String),
    /// CI alone runs it, and why.
    CiOnly(&'static str),
}

/// The classifier's outputs for a diff.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Classified {
    /// Each `<name>=false` output, and whether the diff sets it.
    pub flags: BTreeMap<String, bool>,
    /// The crates whose tests read a changed Markdown file (`doc_crates`).
    pub doc_crates: Vec<String>,
}

impl Classified {
    /// As CI on a code change (`--full`): every flag set.
    fn full(mut self) -> Self {
        self.flags.values_mut().for_each(|value| *value = true);
        self.doc_crates.clear();
        self
    }
}

/// Whether the arm `body` sets `name=true`, as a word of its own.
fn sets(body: &str, name: &str) -> bool {
    body.split([';', ' '])
        .any(|word| word == format!("{name}=true"))
}

/// The words the arm `body` adds to the list `doc_crates`:
/// `doc_crates="$doc_crates <words>"`.
fn appends(body: &str) -> Vec<String> {
    const ADD: &str = "doc_crates=\"$doc_crates ";
    body.split_once(ADD)
        .and_then(|(_, rest)| rest.split_once('"'))
        .map_or_else(Vec::new, |(words, _)| {
            words.split_whitespace().map(str::to_owned).collect()
        })
}

/// The classifier's outputs for `paths`, from the `case` arms of its script
/// (`changes.yml`'s `classify` step), as on a pull request: a flag is set
/// when the first arm a path matches in some `case` block sets it, and the
/// `doc_crates` those arms add are listed.
pub fn classify(script: &str, paths: &[String]) -> Result<Classified, String> {
    let blocks = case_blocks(script);
    if blocks.is_empty() {
        return Err("changes.yml: the classifier has no `case \"$path\" in` block".into());
    }
    let mut classified = Classified {
        flags: script
            .lines()
            .filter_map(|line| line.trim().strip_suffix("=false"))
            .filter(|name| {
                !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            })
            .map(|name| (name.to_owned(), false))
            .collect(),
        doc_crates: Vec::new(),
    };
    if classified.flags.is_empty() {
        return Err("changes.yml: the classifier sets no `<output>=false`".into());
    }
    for path in paths {
        for block in &blocks {
            let Some((_, body)) = block
                .iter()
                .find(|(patterns, _)| patterns.iter().any(|p| case_match(p, path)))
            else {
                continue;
            };
            for (name, value) in &mut classified.flags {
                if sets(body, name) {
                    *value = true;
                }
            }
            classified.doc_crates.extend(appends(body));
        }
    }
    classified.doc_crates.sort();
    classified.doc_crates.dedup();
    Ok(classified)
}

/// An arm of a `case`: its patterns and its body.
type Arm = (Vec<String>, String);

/// The `case "$path" in … esac` blocks of `script`, each a list of arms.
fn case_blocks(script: &str) -> Vec<Vec<Arm>> {
    let mut blocks = Vec::new();
    let mut current: Option<Vec<Arm>> = None;
    for line in script.lines().map(str::trim) {
        if line == "case \"$path\" in" {
            current = Some(Vec::new());
        } else if line == "esac" {
            if let Some(block) = current.take() {
                blocks.push(block);
            }
        } else if let Some(block) = &mut current
            && let Some((patterns, body)) = line.split_once(')')
        {
            let patterns = patterns.split('|').map(|p| p.trim().to_owned()).collect();
            block.push((patterns, body.trim().to_owned()));
        }
    }
    blocks
}

/// Whether `text` matches the shell `case` pattern `pattern`: `*` is any
/// text, `/` included, `?` any one character.
fn case_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    // The classic two-pointer glob match, backtracking to the last `*`.
    let (mut p, mut t) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some((p, t));
            p += 1;
        } else if let Some((sp, st)) = star {
            p = sp + 1;
            t = st + 1;
            star = Some((sp, st + 1));
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

/// The classifier's script in `changes.yml`'s text: the `run` of the
/// `detect` job's step whose `id` is `classify`.
pub fn classifier(changes_yml: &str) -> Result<String, String> {
    let yaml: Value =
        serde_norway::from_str(changes_yml).map_err(|e| format!("changes.yml: {e}"))?;
    yaml["jobs"]["detect"]["steps"]
        .as_sequence()
        .into_iter()
        .flatten()
        .find(|step| step["id"].as_str() == Some("classify"))
        .and_then(|step| step["run"].as_str())
        .map(str::to_owned)
        .ok_or_else(|| "changes.yml: no `classify` step with a `run` in the `detect` job".into())
}

/// Each job of a workflow's text, with the outputs of `changes.yml` its
/// `if:` reads, sorted.
#[cfg(test)]
pub fn workflow_jobs(text: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let yaml: Value = serde_norway::from_str(text).map_err(|e| e.to_string())?;
    let jobs = yaml["jobs"].as_mapping().ok_or("no `jobs` mapping")?;
    let mut found = BTreeMap::new();
    for (name, job) in jobs {
        let name = name.as_str().ok_or("a job's name isn't text")?;
        let mut outputs: Vec<String> = job["if"]
            .as_str()
            .unwrap_or("")
            .split("needs.changes.outputs.")
            .skip(1)
            .map(|rest| {
                rest.chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect()
            })
            .collect();
        outputs.sort();
        outputs.dedup();
        found.insert(name.to_owned(), outputs);
    }
    Ok(found)
}

/// What a diff the classifier gave `classified` for makes of `gate`.
pub fn plan(gate: &Gate, classified: &Classified, fast: bool) -> Plan {
    if let Some(why) = gate.ci_only {
        return Plan::CiOnly(why);
    }
    if let Err(why) = gate.filter.applies(classified) {
        return Plan::NotNeeded(why);
    }
    if fast && !gate.fast {
        return Plan::NotNeeded("not a fast gate (--fast)".into());
    }
    if !fast && gate.push_only {
        return Plan::NotNeeded("guards a push: the pre-push hook's (--fast)".into());
    }
    Plan::Run
}

/// The words a step's placeholders stand for: `{pr-branch}` (ticket-lint's
/// `--pr-branch <branch>`), `{subject}` (the last commit's subject, one
/// word) and `{doc-crates}` (`-p <crate>` for each of `doc_crates`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Words {
    pub pr_branch: Vec<String>,
    pub subject: Vec<String>,
    pub doc_crates: Vec<String>,
}

impl Words {
    /// The words for `branch`, `subject` and `doc_crates`.
    pub fn new(branch: &str, subject: &str, doc_crates: &[String]) -> Self {
        let pr_branch = if branch.is_empty() {
            Vec::new()
        } else {
            vec!["--pr-branch".to_owned(), branch.to_owned()]
        };
        Self {
            pr_branch,
            subject: vec![subject.to_owned()],
            doc_crates: doc_crates
                .iter()
                .flat_map(|name| ["-p".to_owned(), name.clone()])
                .collect(),
        }
    }

    fn get(&self, word: &str) -> Option<&[String]> {
        match word {
            "{pr-branch}" => Some(&self.pr_branch),
            "{subject}" => Some(&self.subject),
            "{doc-crates}" => Some(&self.doc_crates),
            _ => None,
        }
    }
}

/// One command of a gate, parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepCommand {
    /// Its `NAME=value` words.
    pub env: Vec<(String, String)>,
    /// The program and its arguments.
    pub words: Vec<String>,
}

/// Parses a step of [`Gate::steps`], with each placeholder as its [`Words`].
pub fn parse_step(step: &str, placeholders: &Words) -> StepCommand {
    let mut env = Vec::new();
    let mut words = Vec::new();
    for word in split_words(step) {
        if let Some(more) = placeholders.get(&word) {
            words.extend(more.iter().cloned());
        } else if words.is_empty()
            && let Some((name, value)) = word.split_once('=')
            && !name.is_empty()
            && name.chars().all(|c| c.is_ascii_uppercase() || c == '_')
        {
            env.push((name.to_owned(), value.to_owned()));
        } else {
            words.push(word);
        }
    }
    StepCommand { env, words }
}

/// `line`'s words, split at spaces outside double quotes, the quotes
/// dropped.
fn split_words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut any = false;
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            ' ' if !quoted => {
                if any {
                    words.push(std::mem::take(&mut word));
                    any = false;
                }
            }
            _ => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        words.push(word);
    }
    words
}

/// What a run of a gate gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// It passed, in this time.
    Passed(Duration),
    /// A step failed, in this time: the step in backticks, its status and
    /// the hint.
    Failed(Duration, String),
    /// An earlier gate failed first.
    NotRun,
}

/// The facts the summary names.
pub struct Header<'a> {
    pub command: &'a str,
    pub head: &'a str,
    pub base: &'a str,
    pub merge_base: &'a str,
    pub changed: usize,
    pub dirty: bool,
    /// `--list`: each CI-only gate gets its row, with why.
    pub list: bool,
}

/// The summary block, Markdown for the PR's body: the table, the gates and
/// workflows CI alone runs in one line (a row or a line each with `--list`,
/// which gives why), and last the commit it ran on, so "all gates pass"
/// names its tree.
pub fn summary(header: &Header, rows: &[(&Gate, Plan, Option<Outcome>)]) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "**Local gates** (`{}`): {} changed file(s) against `{}` (`{}`).",
        header.command, header.changed, header.base, header.merge_base
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Gate | CI job | Result |");
    let _ = writeln!(out, "| --- | --- | --- |");
    let mut ci_only = Vec::new();
    for (gate, plan, outcome) in rows {
        if matches!(plan, Plan::CiOnly(_)) && !header.list {
            ci_only.push(gate.name);
            continue;
        }
        let result = match (plan, outcome) {
            (Plan::CiOnly(why), _) => format!("CI only: {why}"),
            (Plan::NotNeeded(why), _) => format!("not needed: {why}"),
            (Plan::Run, None) => "would run".to_owned(),
            (Plan::Run, Some(Outcome::Passed(time))) => format!("passed ({})", seconds(*time)),
            (Plan::Run, Some(Outcome::Failed(time, step))) => {
                format!("**failed** ({}): {step}", seconds(*time))
            }
            (Plan::Run, Some(Outcome::NotRun)) => "not run: an earlier gate failed".to_owned(),
        };
        let _ = writeln!(out, "| {} | `{}` | {result} |", gate.name, gate.job);
    }
    let _ = writeln!(out);
    if header.list {
        let _ = writeln!(out, "CI only, in workflows of their own:");
        for (file, why) in CI_ONLY_WORKFLOWS {
            let _ = writeln!(out, "- `{file}`: {why}");
        }
    } else {
        ci_only.extend(CI_ONLY_WORKFLOWS.iter().map(|(file, _)| *file));
        let _ = writeln!(
            out,
            "CI only (`cargo xtask gates --list` gives each reason): {}.",
            ci_only.join(", ")
        );
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "At `HEAD` = `{}`.", header.head);
    if header.dirty {
        let _ = writeln!(
            out,
            "The working tree differs from `HEAD`: its uncommitted changes are in the diff."
        );
    }
    out
}

fn seconds(time: Duration) -> String {
    format!("{} s", time.as_secs())
}

/// The environment a hermetic gate's commands get, under `root`: what is
/// set, then what is removed.
pub fn hermetic_env(root: &Path) -> (Vec<(&'static str, String)>, &'static [&'static str]) {
    let empty = root.join(EMPTY_GH_CONFIG).display().to_string();
    (vec![("GH_CONFIG_DIR", empty)], HERMETIC_UNSET)
}

/// Runs `gates`: what the diff needs, then each in order until one fails.
/// The summary goes to stdout; the gates' own output to stderr.
///
/// Not covered by mutation testing (`#[mutants::skip]`): it only asks git
/// and runs the gates; what it decides is [`classify`]'s, [`plan`]'s and
/// [`summary`]'s, which are tested.
#[mutants::skip]
pub fn run(root: &Path, options: &Options) -> Result<(String, bool), String> {
    let base = match &options.base {
        Some(base) => base.clone(),
        None if git(root, &["rev-parse", "--verify", "-q", "origin/main"]).is_ok() => {
            "origin/main".to_owned()
        }
        None => "main".to_owned(),
    };
    let head = git(root, &["rev-parse", "--short=12", "HEAD"])?;
    let merge_base = git(root, &["merge-base", &base, "HEAD"])?;
    let mut paths = lines(&git(
        root,
        &["diff", "--name-only", "--no-renames", &merge_base, "HEAD"],
    )?);
    let uncommitted = lines(&git(
        root,
        &["diff", "--name-only", "--no-renames", "HEAD"],
    )?);
    let untracked = lines(&git(root, &["ls-files", "--others", "--exclude-standard"])?);
    let dirty = !uncommitted.is_empty() || !untracked.is_empty();
    paths.extend(uncommitted);
    paths.extend(untracked);
    paths.sort();
    paths.dedup();

    let changes_yml = std::fs::read_to_string(root.join(".github/workflows/changes.yml"))
        .map_err(|e| format!(".github/workflows/changes.yml: {e}"))?;
    let mut classified = classify(&classifier(&changes_yml)?, &paths)?;
    if options.full {
        classified = classified.full();
    }
    let branch = git(root, &["branch", "--show-current"]).unwrap_or_default();
    let subject = git(root, &["log", "-1", "--format=%s"]).unwrap_or_default();
    let words = Words::new(&branch, &subject, &classified.doc_crates);

    // `--fast` shows only the fast gates: the others are the full run's.
    let mut rows: Vec<(&Gate, Plan, Option<Outcome>)> = GATES
        .iter()
        .filter(|gate| !options.fast || gate.fast)
        .map(|gate| (gate, plan(gate, &classified, options.fast), None))
        .collect();
    let mut failed = false;
    if !options.list {
        for (gate, plan, outcome) in &mut rows {
            if *plan != Plan::Run {
                continue;
            }
            if failed {
                *outcome = Some(Outcome::NotRun);
                continue;
            }
            eprintln!("== gate: {}", gate.name);
            let ran = run_gate(root, gate, &words);
            failed = matches!(ran, Outcome::Failed(..));
            *outcome = Some(ran);
        }
    }
    let command = options.command();
    let header = Header {
        command: &command,
        head: &head,
        base: &base,
        merge_base: merge_base.get(..12).unwrap_or(&merge_base),
        changed: paths.len(),
        dirty,
        list: options.list,
    };
    Ok((summary(&header, &rows), !failed))
}

/// Runs each step of `gate` until one fails.
///
/// Not covered by mutation testing (`#[mutants::skip]`): it only starts
/// processes; [`parse_step`] is tested.
#[mutants::skip]
fn run_gate(root: &Path, gate: &Gate, words: &Words) -> Outcome {
    let start = Instant::now();
    for step in gate.steps {
        let command = parse_step(step, words);
        eprintln!("$ {step}");
        let status = spawn(root, &command, gate.hermetic)
            .and_then(|mut child| child.wait().map_err(|e| e.to_string()));
        match status {
            Ok(status) if status.success() => {}
            Ok(status) => {
                let hint = gate.hint.map_or_else(String::new, |h| format!("; {h}"));
                return Outcome::Failed(start.elapsed(), format!("`{step}` ({status}){hint}"));
            }
            Err(e) => {
                let shown = command.words.join(" ");
                return Outcome::Failed(start.elapsed(), format!("`{shown}`: {e}"));
            }
        }
    }
    Outcome::Passed(start.elapsed())
}

/// Starts `command` in `root`: `cargo xtask` as this program, its output on
/// stderr so stdout keeps the summary; `hermetic`, without `gh`'s login.
///
/// Not covered by mutation testing (`#[mutants::skip]`): see [`run_gate`].
#[mutants::skip]
fn spawn(
    root: &Path,
    command: &StepCommand,
    hermetic: bool,
) -> Result<std::process::Child, String> {
    let (program, args) = command.words.split_first().ok_or("an empty step")?;
    let mut process = if program == "cargo" && args.first().is_some_and(|a| a == "xtask") {
        let mut process = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
        process.args(&args[1..]);
        process
    } else {
        let mut process = Command::new(program);
        process.args(args);
        process
    };
    process.current_dir(root);
    for (name, value) in &command.env {
        process.env(name, value);
    }
    if hermetic {
        let (set, unset) = hermetic_env(root);
        for (name, value) in set {
            std::fs::create_dir_all(&value).map_err(|e| format!("{value}: {e}"))?;
            process.env(name, value);
        }
        for name in unset {
            process.env_remove(name);
        }
    }
    process
        .stdout(Stdio::from(std::io::stderr()))
        .spawn()
        .map_err(|e| format!("did not start ({e})"))
}

/// Not covered by mutation testing (`#[mutants::skip]`): see [`run`].
#[mutants::skip]
fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git did not run ({e})"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

fn lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;
