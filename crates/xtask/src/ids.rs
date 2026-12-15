//! Ticket and ADR numbers across open pull requests (ticket 0144).
//!
//! `cargo xtask next-id ticket <block>` and `next-id adr` pick a number no
//! one holds: not on `origin/main`, not here, not added by an open PR.
//! `cargo xtask id-check` is CI's side: a PR that adds a ticket id or an ADR
//! number another open PR also adds fails, naming it, and the PR opened
//! later is the one that renumbers. A PR that adds a number `main` already
//! holds under another file fails too. On a push to `main` it runs over
//! every open PR and posts each one's verdict as the commit status `ids`, so
//! a PR whose number a merge just took turns red without a push of its own.
//!
//! It also warns when a PR edits `tickets/open/NNNN-*` while another open PR
//! is working NNNN (its branch is `tNNNN-…`, or it moves the ticket out of
//! `open/`): the edit is lost or conflicts when that PR archives the ticket.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use crate::tickets;

/// What a number numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Ticket,
    Adr,
}

impl Kind {
    fn noun(self) -> &'static str {
        match self {
            Kind::Ticket => "ticket",
            Kind::Adr => "ADR",
        }
    }
}

/// The number a repository path holds: `tickets/{open,done}/NNNN-*.md` a
/// ticket's, `docs/adr/NNNN-*.md` an ADR's (the template, 0000, none).
pub fn number_of(path: &str) -> Option<(Kind, String)> {
    if let Some(name) = path
        .strip_prefix("tickets/open/")
        .or_else(|| path.strip_prefix("tickets/done/"))
    {
        return tickets::is_valid_ticket_filename(name)
            .then(|| (Kind::Ticket, name[..4].to_owned()));
    }
    let name = path.strip_prefix("docs/adr/")?;
    let digits = name.get(..4)?;
    let valid = digits.bytes().all(|b| b.is_ascii_digit())
        && name[4..].starts_with('-')
        && Path::new(name).extension().is_some_and(|e| e == "md")
        && !name.contains('/')
        && digits != "0000";
    valid.then(|| (Kind::Adr, digits.to_owned()))
}

/// An open pull request, from `gh pr list --json
/// number,createdAt,headRefName,headRefOid,files`.
#[derive(Debug, Default)]
pub struct Pr {
    pub number: u64,
    pub created: String,
    pub head_ref: String,
    pub head_sha: String,
    /// (path, GitHub's change type: `ADDED`, `DELETED`, `RENAMED`, …).
    pub files: Vec<(String, String)>,
}

/// The `gh` fields [`parse_prs`] reads.
pub const PR_FIELDS: &str = "number,createdAt,headRefName,headRefOid,files";

/// Parses `gh pr list --json` [`PR_FIELDS`]; a missing field is empty.
pub fn parse_prs(json: &str) -> Result<Vec<Pr>, String> {
    let prs: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("not gh's JSON: {e}"))?;
    let prs = prs.as_array().ok_or("not a list of pull requests")?;
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    prs.iter()
        .map(|pr| {
            Ok(Pr {
                number: pr["number"]
                    .as_u64()
                    .ok_or("a pull request with no number")?,
                created: text(&pr["createdAt"]),
                head_ref: text(&pr["headRefName"]),
                head_sha: text(&pr["headRefOid"]),
                files: pr["files"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|f| (text(&f["path"]), text(&f["changeType"])))
                    .collect(),
            })
        })
        .collect()
}

/// The numbers on `main`: each (kind, number) with the paths holding it.
pub type Held = BTreeMap<(Kind, String), BTreeSet<String>>;

/// The numbers `paths` (a tree's file list) hold.
pub fn held(paths: &[String]) -> Held {
    let mut held = Held::new();
    for path in paths {
        if let Some(key) = number_of(path) {
            held.entry(key).or_default().insert(path.clone());
        }
    }
    held
}

impl Pr {
    /// The numbers this PR takes, as (kind, number, path): a file it adds,
    /// unless it also deletes that number (a ticket moved to `done/`), and a
    /// file it renames to a number `main` doesn't hold (a renumbering; an
    /// archive's rename keeps its number).
    pub fn new_numbers(&self, main: &Held) -> Vec<(Kind, String, String)> {
        let deleted: BTreeSet<_> = self
            .files
            .iter()
            .filter(|(_, change)| change == "DELETED")
            .filter_map(|(path, _)| number_of(path))
            .collect();
        let mut found: Vec<_> = self
            .files
            .iter()
            .filter_map(|(path, change)| {
                let key = number_of(path)?;
                let new = match change.as_str() {
                    "ADDED" => !deleted.contains(&key),
                    "RENAMED" => !main.contains_key(&key),
                    _ => false,
                };
                new.then(|| (key.0, key.1, path.clone()))
            })
            .collect();
        found.sort();
        found.dedup();
        found
    }

    /// The order PRs were opened in: by `createdAt`, then by number.
    fn order(&self) -> (&str, u64) {
        (&self.created, self.number)
    }

    /// The ticket this PR works, from its branch `tNNNN-…`.
    fn branch_ticket(&self) -> Option<&str> {
        let (id, _) = self.head_ref.strip_prefix('t')?.split_once('-')?;
        (id.len() == 4 && id.bytes().all(|b| b.is_ascii_digit())).then_some(id)
    }

    /// Whether this PR is working ticket `id`: its branch names it, or it
    /// moves `tickets/open/<id>-*` out of `open/`.
    fn works(&self, id: &str) -> bool {
        self.branch_ticket() == Some(id)
            || self.files.iter().any(|(path, change)| {
                let moved_out = (change == "DELETED" && path.starts_with("tickets/open/"))
                    || (change == "RENAMED" && path.starts_with("tickets/done/"));
                moved_out && number_of(path) == Some((Kind::Ticket, id.to_owned()))
            })
    }
}

/// Who else holds a number.
#[derive(Debug, PartialEq, Eq)]
pub enum Other {
    /// An open PR opened before this one.
    Pr(u64),
    /// `main`, at this path.
    Main(String),
}

/// A number `pr` must change: `other` holds it too, under another file.
#[derive(Debug, PartialEq, Eq)]
pub struct Collision {
    pub pr: u64,
    pub kind: Kind,
    pub id: String,
    pub other: Other,
}

impl Collision {
    /// The line CI prints and posts; the local mode's branch with no PR is
    /// [`LOCAL_PR`].
    pub fn message(&self) -> String {
        let whose = if self.pr == LOCAL_PR {
            "this branch".to_owned()
        } else {
            format!("PR #{}", self.pr)
        };
        let fix = match self.kind {
            Kind::Ticket => format!("cargo xtask next-id ticket {}", &self.id[..2]),
            Kind::Adr => "cargo xtask next-id adr".to_owned(),
        };
        let who = match &self.other {
            Other::Pr(n) => format!("PR #{n}, opened first, adds it too"),
            Other::Main(path) => format!("main has it already ({path})"),
        };
        format!(
            "{} {} of {whose}: {who}; renumber this PR's (`{fix}`)",
            self.kind.noun(),
            self.id,
        )
    }
}

/// The number the local mode gives a branch no open PR has.
pub const LOCAL_PR: u64 = 0;

/// The local mode's record of `HEAD` (ticket 1506): the files it changes
/// over the main tree (`git diff --name-status --no-renames`, so a move is
/// a delete and an add). When an open PR's head is `branch`, the record is
/// that PR, with HEAD's files (what is about to be pushed); otherwise it is
/// a PR opened now, later than every open one.
pub fn local_pr(name_status: &str, branch: Option<&str>, prs: &[Pr]) -> Pr {
    let files = name_status
        .lines()
        .filter_map(|line| {
            let (status, path) = line.split_once('\t')?;
            let change = match status {
                "A" => "ADDED",
                "D" => "DELETED",
                _ => "MODIFIED",
            };
            Some((path.to_owned(), change.to_owned()))
        })
        .collect();
    let own = branch.and_then(|b| prs.iter().find(|pr| !b.is_empty() && pr.head_ref == b));
    Pr {
        number: own.map_or(LOCAL_PR, |pr| pr.number),
        // `~` sorts after every `createdAt` timestamp.
        created: own.map_or_else(|| "~".to_owned(), |pr| pr.created.clone()),
        head_ref: branch.unwrap_or_default().to_owned(),
        head_sha: String::new(),
        files,
    }
}

/// The local mode's verdict: the error lines, empty when HEAD may be
/// pushed, or the warning when the open PRs couldn't be read.
pub fn local_verdict(
    name_status: &str,
    branch: Option<&str>,
    json: Result<String, String>,
    main: &Held,
) -> Result<Vec<String>, String> {
    let mut prs = json.and_then(|j| parse_prs(&j)).map_err(|reason| {
        format!("open PRs not checked ({reason}); ticket-lint still checks this tree")
    })?;
    let mine = local_pr(name_status, branch, &prs);
    let own = mine.number;
    prs.retain(|pr| pr.number != own);
    prs.push(mine);
    Ok(collisions(&prs, main)
        .iter()
        .filter(|c| c.pr == own)
        .map(Collision::message)
        .collect())
}

/// `git diff --name-status --no-renames <main_rev>...HEAD` over the
/// numbered folders.
fn head_changes(repo_root: &Path, main_rev: &str) -> Result<String, String> {
    let range = format!("{main_rev}...HEAD");
    let output = Command::new("git")
        .current_dir(repo_root)
        .args(["diff", "--name-status", "--no-renames", &range, "--"])
        .args(["tickets", "docs/adr"])
        .output()
        .map_err(|e| format!("can't run git: {e}"))?;
    if !output.status.success() {
        let said = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git diff {range} failed: {}", said.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Every number an open PR must change. A file of the same path elsewhere
/// is the same file (a stacked PR's base, say), never a collision.
pub fn collisions(prs: &[Pr], main: &Held) -> Vec<Collision> {
    let taken: Vec<_> = prs.iter().map(|pr| (pr, pr.new_numbers(main))).collect();
    let mut found = Vec::new();
    for (pr, numbers) in &taken {
        for (kind, id, path) in numbers {
            let key = (*kind, id.clone());
            let collision = |other| Collision {
                pr: pr.number,
                kind: *kind,
                id: id.clone(),
                other,
            };
            if let Some(on_main) = main
                .get(&key)
                .and_then(|paths| paths.iter().find(|p| *p != path))
            {
                found.push(collision(Other::Main(on_main.clone())));
                continue;
            }
            // The number is the earliest PR's that takes it; a PR taking it
            // under that same file is no collision (a stacked PR).
            let owner = taken
                .iter()
                .filter_map(|(other, theirs)| {
                    let theirs = theirs.iter().find(|(k, i, _)| (k, i) == (kind, id))?;
                    Some((*other, &theirs.2))
                })
                .min_by(|a, b| a.0.order().cmp(&b.0.order()));
            let first = owner.filter(|(owner, owned)| owner.number != pr.number && *owned != path);
            if let Some((owner, _)) = first {
                found.push(collision(Other::Pr(owner.number)));
            }
        }
    }
    found
}

/// The warnings for PR `own`: each `tickets/open/NNNN-*` it changes while
/// another open PR works NNNN. A PR working NNNN itself is not warned.
pub fn worked_ticket_edits(prs: &[Pr], own: u64) -> Vec<String> {
    let Some(mine) = prs.iter().find(|pr| pr.number == own) else {
        return Vec::new();
    };
    let mut warnings = Vec::new();
    for (path, change) in &mine.files {
        let Some((Kind::Ticket, id)) = number_of(path) else {
            continue;
        };
        if !path.starts_with("tickets/open/") || change == "ADDED" || mine.works(&id) {
            continue;
        }
        for other in prs.iter().filter(|pr| pr.number != own && pr.works(&id)) {
            warnings.push(format!(
                "PR #{own} edits {path} while PR #{} is working ticket {id}: \
                 hold the edit until #{} merges, or it is lost when that PR archives the ticket",
                other.number, other.number
            ));
        }
    }
    warnings
}

/// What `next-id adr` says: the number, then which PR holds a number
/// past the highest here and on `main`, or why PRs weren't read.
pub fn next_adr(
    local: &[String],
    main: &Held,
    prs: Result<String, String>,
) -> (String, Vec<String>) {
    let mut taken: BTreeSet<u16> = held(local)
        .keys()
        .chain(main.keys())
        .filter(|(kind, _)| *kind == Kind::Adr)
        .filter_map(|(_, id)| id.parse().ok())
        .collect();
    let highest = taken.last().copied().unwrap_or(0);
    let mut notes = Vec::new();
    match prs.and_then(|json| parse_prs(&json)) {
        Ok(prs) => {
            let mut held_by: Vec<_> = prs
                .iter()
                .flat_map(|pr| {
                    pr.new_numbers(main)
                        .into_iter()
                        .map(move |n| (n, pr.number))
                })
                .filter(|((kind, _, _), _)| *kind == Kind::Adr)
                .filter_map(|((_, id, _), pr)| Some((id.parse::<u16>().ok()?, pr)))
                .collect();
            held_by.sort_unstable();
            held_by.dedup();
            for (id, pr) in held_by {
                if id > highest {
                    notes.push(format!("{id:04} is taken by PR #{pr}"));
                }
                taken.insert(id);
            }
        }
        Err(reason) => notes.push(format!("warning: open PRs not checked ({reason})")),
    }
    let next = taken.last().copied().unwrap_or(0) + 1;
    (format!("{next:04}"), notes)
}

/// The files of `rev`'s tree under `tickets/` and `docs/adr/`, empty when
/// the revision can't be read (no `origin/main` in a fresh clone, say).
pub fn tree_paths(repo_root: &Path, rev: &str) -> Vec<String> {
    Command::new("git")
        .current_dir(repo_root)
        .args([
            "ls-tree",
            "-r",
            "--name-only",
            rev,
            "--",
            "tickets",
            "docs/adr",
        ])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map_or_else(Vec::new, |out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(str::to_owned)
                .collect()
        })
}

/// Asks `gh` for the open pull requests' [`PR_FIELDS`].
pub fn open_prs(repo_root: &Path) -> Result<String, String> {
    let output = Command::new("gh")
        .current_dir(repo_root)
        .args([
            "pr", "list", "--state", "open", "--json", PR_FIELDS, "--limit", "100",
        ])
        .output()
        .map_err(|e| format!("can't run gh: {e}"))?;
    if !output.status.success() {
        let said = String::from_utf8_lossy(&output.stderr);
        return Err(format!("gh pr list failed: {}", said.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Posts `pr`'s verdict as the commit status `ids` on its head.
fn post_status(repo_root: &Path, pr: &Pr, failures: &[&Collision]) -> Result<(), String> {
    let (state, description) = match failures.first() {
        None => (
            "success".to_owned(),
            "No ticket or ADR number another PR or main holds".to_owned(),
        ),
        Some(first) => {
            let mut said = first.message();
            if failures.len() > 1 {
                said = format!("{said} (and {} more)", failures.len() - 1);
            }
            // GitHub keeps 140 characters of a status's description.
            ("failure".to_owned(), said.chars().take(140).collect())
        }
    };
    let output = Command::new("gh")
        .current_dir(repo_root)
        .arg("api")
        .arg(format!("repos/{{owner}}/{{repo}}/statuses/{}", pr.head_sha))
        .args(["-f", &format!("state={state}")])
        .args(["-f", "context=ids"])
        .args(["-f", &format!("description={description}")])
        .output()
        .map_err(|e| format!("can't run gh: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

/// `id-check`'s usage.
pub const CHECK_USAGE: &str = "usage: cargo xtask id-check --main <rev> [--pr <number>] [--post-status] [--pr-list <file>]\n\
       cargo xtask id-check --main <rev> --local [--pr-branch <name>] [--pr-list <file>]\n\
  --main is the tree whose numbers are taken (HEAD^1 on a PR's merge commit, HEAD on main);\n\
  --local checks the numbers HEAD adds over --main before a push: as branch <name>'s open PR,\n\
  or as a PR opened now when it has none (the pre-push hook's gate, ticket 1506);\n\
  --pr fails when that PR must renumber, without it every open PR is reported and it passes;\n\
  --post-status posts each verdict as the commit status `ids`; --pr-list reads gh's JSON from a file";

/// `id-check --local`: HEAD before a push (ticket 1506). It passes with a
/// warning when the open PRs or the main tree can't be read.
fn local_command(
    repo_root: &Path,
    main_rev: &str,
    branch: Option<&str>,
    json: Result<String, String>,
) -> u8 {
    let main = held(&tree_paths(repo_root, main_rev));
    let verdict = head_changes(repo_root, main_rev)
        .and_then(|changes| local_verdict(&changes, branch, json, &main));
    match verdict {
        Err(note) => {
            eprintln!("warning: {note}");
            0
        }
        Ok(errors) if errors.is_empty() => {
            println!("id-check: OK");
            0
        }
        Ok(errors) => {
            for text in errors {
                eprintln!("error: {text}");
            }
            1
        }
    }
}

/// `id-check`'s arguments.
#[derive(Debug, Default)]
struct CheckArgs {
    main_rev: String,
    own: Option<u64>,
    post: bool,
    pr_list: Option<String>,
    local: bool,
    branch: Option<String>,
}

impl CheckArgs {
    /// The arguments, or `None` on an unknown one or no `--main`.
    fn parse(args: &[String]) -> Option<Self> {
        let mut parsed = Self::default();
        let mut main_rev = None;
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--main" => main_rev = Some(args.next()?.clone()),
                "--pr" => parsed.own = Some(args.next()?.parse().ok()?),
                "--local" => parsed.local = true,
                "--pr-branch" => parsed.branch = Some(args.next()?.clone()),
                "--post-status" => parsed.post = true,
                "--pr-list" => parsed.pr_list = Some(args.next()?.clone()),
                _ => return None,
            }
        }
        parsed.main_rev = main_rev?;
        Some(parsed)
    }
}

/// `cargo xtask id-check`.
pub fn check_command(repo_root: &Path, args: &[String]) -> u8 {
    let Some(CheckArgs {
        main_rev,
        own,
        post,
        pr_list,
        local,
        branch,
    }) = CheckArgs::parse(args)
    else {
        eprintln!("{CHECK_USAGE}");
        return 2;
    };
    let annotate = std::env::var_os("GITHUB_ACTIONS").is_some();
    let warn = |text: &str| {
        let prefix = if annotate { "::warning::" } else { "warning: " };
        eprintln!("{prefix}{text}");
    };
    let json = match pr_list {
        Some(file) => std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}")),
        None => open_prs(repo_root),
    };
    if local {
        return local_command(repo_root, &main_rev, branch.as_deref(), json);
    }
    let prs = match json.and_then(|j| parse_prs(&j)) {
        Ok(prs) => prs,
        Err(reason) => {
            warn(&format!(
                "open PRs not checked ({reason}); ticket-lint still checks this tree"
            ));
            return 0;
        }
    };
    let main = held(&tree_paths(repo_root, &main_rev));
    let found = collisions(&prs, &main);
    let mut failed = false;
    for pr in prs.iter().filter(|pr| own.is_none_or(|n| n == pr.number)) {
        let mine: Vec<_> = found.iter().filter(|c| c.pr == pr.number).collect();
        for collision in &mine {
            let text = collision.message();
            if own.is_some() {
                let prefix = if annotate { "::error::" } else { "error: " };
                eprintln!("{prefix}{text}");
                failed = true;
            } else {
                println!("{text}");
            }
        }
        if post && let Err(e) = post_status(repo_root, pr, &mine) {
            warn(&format!(
                "PR #{}: the `ids` status wasn't posted ({e})",
                pr.number
            ));
        }
    }
    if let Some(own) = own {
        for text in worked_ticket_edits(&prs, own) {
            warn(&text);
        }
        if !prs.iter().any(|pr| pr.number == own) {
            warn(&format!("PR #{own} is not among the open PRs gh listed"));
        }
    }
    if failed {
        1
    } else {
        println!("id-check: OK");
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pr(number: u64, created: &str, head_ref: &str, files: &[(&str, &str)]) -> Pr {
        Pr {
            number,
            created: created.to_owned(),
            head_ref: head_ref.to_owned(),
            head_sha: format!("sha{number}"),
            files: files
                .iter()
                .map(|(p, c)| ((*p).to_owned(), (*c).to_owned()))
                .collect(),
        }
    }

    fn main_with(paths: &[&str]) -> Held {
        held(&paths.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn numbers_come_from_ticket_and_adr_paths_only() {
        assert_eq!(
            number_of("tickets/open/0855-x.md"),
            Some((Kind::Ticket, "0855".into()))
        );
        assert_eq!(
            number_of("tickets/done/0855-x.md"),
            Some((Kind::Ticket, "0855".into()))
        );
        assert_eq!(
            number_of("docs/adr/0112-a-b.md"),
            Some((Kind::Adr, "0112".into()))
        );
        assert_eq!(number_of("docs/adr/0000-blank.md"), None);
        assert_eq!(number_of("docs/adr/INDEX.md"), None);
        assert_eq!(number_of("tickets/open/README.md"), None);
        assert_eq!(number_of("docs/tickets/open/0855-x.md"), None);
        assert_eq!(number_of("docs/adr/old/0112-x.md"), None);
    }

    #[test]
    fn gh_s_list_parses_and_bad_json_is_an_error() {
        let json = r#"[{"number": 7, "createdAt": "2026-11-01T00:00:00Z", "headRefName": "t0144-x",
            "headRefOid": "abc", "files": [{"path": "docs/adr/0140-x.md", "changeType": "ADDED"}]}]"#;
        let prs = parse_prs(json).unwrap();
        assert_eq!(prs[0].number, 7);
        assert_eq!(prs[0].head_sha, "abc");
        assert_eq!(
            prs[0].files,
            vec![("docs/adr/0140-x.md".to_owned(), "ADDED".to_owned())]
        );
        assert!(parse_prs("{}").is_err());
        assert!(parse_prs("[{}]").is_err());
    }

    #[test]
    fn a_pr_takes_what_it_adds_and_renumbers_not_what_it_archives() {
        let main = main_with(&[
            "tickets/open/0321-y.md",
            "tickets/open/0130-z.md",
            "tickets/open/0855-old.md",
        ]);
        let p = pr(
            1,
            "a",
            "b",
            &[
                ("tickets/open/0901-new.md", "ADDED"),
                ("docs/adr/0140-new.md", "ADDED"),
                ("tickets/done/0321-y.md", "ADDED"),
                ("tickets/open/0321-y.md", "DELETED"),
                ("tickets/done/0130-z.md", "RENAMED"),
                ("tickets/open/0856-old.md", "RENAMED"),
                ("tickets/open/0131-z.md", "MODIFIED"),
            ],
        );
        let numbers: Vec<_> = p
            .new_numbers(&main)
            .into_iter()
            .map(|(k, id, _)| (k, id))
            .collect();
        assert_eq!(
            numbers,
            vec![
                (Kind::Ticket, "0856".to_owned()),
                (Kind::Ticket, "0901".to_owned()),
                (Kind::Adr, "0140".to_owned()),
            ]
        );
    }

    /// The collision check over two fixture lists: the PR opened later is
    /// the one that renumbers, naming the one opened first.
    #[test]
    fn the_pr_opened_later_must_renumber() {
        let main = main_with(&["tickets/open/0854-a.md", "docs/adr/0111-a.md"]);
        let first = pr(
            533,
            "2026-11-08T10:00:00Z",
            "t0001-a",
            &[
                ("tickets/open/0759-flake.md", "ADDED"),
                ("docs/adr/0112-first.md", "ADDED"),
            ],
        );
        let later = pr(
            532,
            "2026-11-08T11:00:00Z",
            "t0002-b",
            &[
                ("tickets/open/0759-same-flake.md", "ADDED"),
                ("docs/adr/0112-second.md", "ADDED"),
                ("tickets/open/0760-own.md", "ADDED"),
            ],
        );
        let found = collisions(&[first, later], &main);
        assert_eq!(
            found,
            vec![
                Collision {
                    pr: 532,
                    kind: Kind::Ticket,
                    id: "0759".into(),
                    other: Other::Pr(533)
                },
                Collision {
                    pr: 532,
                    kind: Kind::Adr,
                    id: "0112".into(),
                    other: Other::Pr(533)
                },
            ]
        );
        assert!(
            found[0].message().contains("PR #533, opened first"),
            "{}",
            found[0].message()
        );
        assert!(
            found[0].message().contains("next-id ticket 07"),
            "{}",
            found[0].message()
        );
    }

    #[test]
    fn a_number_main_holds_under_another_file_fails_and_the_same_file_does_not() {
        let main = main_with(&["tickets/open/1251-merged.md", "tickets/open/1260-base.md"]);
        let prs = [pr(
            567,
            "a",
            "t0001-x",
            &[
                ("tickets/open/1251-mine.md", "ADDED"),
                ("tickets/open/1260-base.md", "ADDED"),
            ],
        )];
        assert_eq!(
            collisions(&prs, &main),
            vec![Collision {
                pr: 567,
                kind: Kind::Ticket,
                id: "1251".into(),
                other: Other::Main("tickets/open/1251-merged.md".into()),
            }]
        );
    }

    #[test]
    fn same_time_ties_go_to_the_lower_number_and_a_shared_path_is_no_collision() {
        let a = pr(10, "t", "x", &[("docs/adr/0140-a.md", "ADDED")]);
        let b = pr(11, "t", "y", &[("docs/adr/0140-b.md", "ADDED")]);
        let stacked = pr(12, "u", "z", &[("docs/adr/0140-a.md", "ADDED")]);
        let found = collisions(&[a, b, stacked], &Held::new());
        assert_eq!(
            found,
            vec![Collision {
                pr: 11,
                kind: Kind::Adr,
                id: "0140".into(),
                other: Other::Pr(10)
            }]
        );
    }

    #[test]
    fn editing_a_ticket_another_pr_works_warns() {
        let prs = [
            pr(748, "a", "t0257-work", &[("crates/x.rs", "MODIFIED")]),
            pr(
                751,
                "b",
                "retro-2026-11-28",
                &[
                    ("tickets/open/0257-scope.md", "MODIFIED"),
                    ("tickets/open/0300-free.md", "MODIFIED"),
                    ("tickets/open/0400-gone.md", "MODIFIED"),
                ],
            ),
            pr(
                752,
                "c",
                "t0258-other",
                &[
                    ("tickets/open/0400-gone.md", "DELETED"),
                    ("tickets/done/0400-gone.md", "ADDED"),
                ],
            ),
        ];
        let warnings = worked_ticket_edits(&prs, 751);
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(
            warnings[0].contains("PR #748 is working ticket 0257"),
            "{}",
            warnings[0]
        );
        assert!(
            warnings[1].contains("PR #752 is working ticket 0400"),
            "{}",
            warnings[1]
        );
        assert_eq!(worked_ticket_edits(&prs, 748), Vec::<String>::new());
        assert_eq!(worked_ticket_edits(&prs, 999), Vec::<String>::new());
    }

    /// gh's list for the local mode's tests: #900 opened at 10:00 adds
    /// ticket 1506 and ADR 0150; #901, branch `t1600-mine`, opened at 09:00,
    /// has pushed only code so far.
    fn local_prs() -> String {
        r#"[
            {"number": 900, "createdAt": "2026-12-15T10:00:00Z", "headRefName": "t1599-other",
             "files": [{"path": "tickets/open/1506-theirs.md", "changeType": "ADDED"},
                       {"path": "docs/adr/0150-theirs.md", "changeType": "ADDED"}]},
            {"number": 901, "createdAt": "2026-12-15T09:00:00Z", "headRefName": "t1600-mine",
             "files": [{"path": "crates/x.rs", "changeType": "MODIFIED"}]}
        ]"#
        .to_owned()
    }

    /// HEAD's diff over main: it adds ticket 1506 and archives 1600.
    const HEAD_ADDS_1506: &str = "A\ttickets/open/1506-mine.md\n\
        D\ttickets/open/1600-x.md\nA\ttickets/done/1600-x.md\nM\ttickets/open/1601-y.md\n";

    #[test]
    fn a_branch_with_no_pr_is_later_than_every_open_pr() {
        let main = main_with(&["tickets/open/1600-x.md", "tickets/open/1601-y.md"]);
        let errors =
            local_verdict(HEAD_ADDS_1506, Some("t1602-new"), Ok(local_prs()), &main).unwrap();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].starts_with("ticket 1506 of this branch: PR #900, opened first"),
            "{}",
            errors[0]
        );
        assert!(errors[0].contains("cargo xtask next-id ticket 15"));
        // No branch (a detached HEAD) is a PR opened now too.
        assert_eq!(
            local_verdict(HEAD_ADDS_1506, None, Ok(local_prs()), &main)
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn a_branch_whose_own_pr_is_older_passes() {
        let main = main_with(&["tickets/open/1600-x.md"]);
        let errors = local_verdict(HEAD_ADDS_1506, Some("t1600-mine"), Ok(local_prs()), &main);
        // HEAD's files, not the ones #901 pushed, judged as #901.
        assert_eq!(errors, Ok(Vec::new()));
        let prs = parse_prs(&local_prs()).unwrap();
        let mine = local_pr(HEAD_ADDS_1506, Some("t1600-mine"), &prs);
        assert_eq!((mine.number, mine.files.len()), (901, 4));
    }

    #[test]
    fn a_branch_with_no_clash_passes_and_main_s_number_fails() {
        let main = main_with(&["tickets/done/1507-merged.md"]);
        let own = "A\ttickets/open/1508-free.md\nM\tdocs/adr/0150-theirs.md\n";
        assert_eq!(
            local_verdict(own, Some("t1508-x"), Ok(local_prs()), &main),
            Ok(Vec::new())
        );
        let taken = "A\ttickets/open/1507-mine.md\n";
        let errors = local_verdict(taken, Some("t1507-x"), Ok(local_prs()), &main).unwrap();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("main has it already (tickets/done/1507-merged.md)"),
            "{}",
            errors[0]
        );
    }

    #[test]
    fn gh_failing_leaves_the_local_mode_a_note() {
        let note = local_verdict(
            HEAD_ADDS_1506,
            Some("t1602-new"),
            Err("can't run gh: not found".to_owned()),
            &Held::new(),
        )
        .unwrap_err();
        assert_eq!(
            note,
            "open PRs not checked (can't run gh: not found); ticket-lint still checks this tree"
        );
    }

    #[test]
    fn id_check_s_arguments_parse_and_a_bad_one_is_refused() {
        let args = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
        let parsed = CheckArgs::parse(&args(&[
            "--main",
            "origin/main",
            "--local",
            "--pr-branch",
            "t1506-x",
            "--pr-list",
            "f.json",
        ]))
        .unwrap();
        assert_eq!(parsed.main_rev, "origin/main");
        assert!(parsed.local && !parsed.post && parsed.own.is_none());
        assert_eq!(parsed.branch.as_deref(), Some("t1506-x"));
        assert_eq!(parsed.pr_list.as_deref(), Some("f.json"));
        let ci =
            CheckArgs::parse(&args(&["--main", "HEAD^1", "--pr", "7", "--post-status"])).unwrap();
        assert_eq!((ci.own, ci.post, ci.local), (Some(7), true, false));
        for bad in [
            &["--local"][..],
            &["--main"],
            &["--main", "m", "--pr", "x"],
            &["--main", "m", "--pr-branch"],
            &["--main", "m", "--quick"],
        ] {
            assert!(CheckArgs::parse(&args(bad)).is_none(), "{bad:?}");
        }
        assert_eq!(check_command(Path::new("."), &args(&["--quick"])), 2);
    }

    /// A scratch git repository, deleted when the test ends.
    struct Repo(std::path::PathBuf);

    impl Repo {
        fn new(name: &str) -> Repo {
            let dir = std::env::temp_dir().join(format!("xtask-ids-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let repo = Repo(dir);
            repo.git(&["init", "-q"]);
            repo
        }

        fn git(&self, args: &[&str]) {
            let ok = Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args([
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "init.defaultBranch=main",
                ])
                .args(args)
                .current_dir(&self.0)
                .status()
                .unwrap()
                .success();
            assert!(ok, "git {args:?}");
        }

        /// Adds `path` and commits it.
        fn commit(&self, path: &str) {
            let file = self.0.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "x\n").unwrap();
            self.git(&["add", "."]);
            self.git(&["commit", "-q", "-m", path]);
        }
    }

    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The local mode end to end on a real repository: HEAD adds ticket
    /// 1506 over the `main` branch.
    #[test]
    fn the_local_mode_reads_head_s_diff_over_main() {
        let repo = Repo::new("local");
        repo.commit("tickets/open/1500-on-main.md");
        repo.git(&["switch", "-q", "-c", "t1506-x"]);
        repo.commit("tickets/open/1506-mine.md");
        let clash = r#"[{"number": 9, "createdAt": "2026-12-15T10:00:00Z", "headRefName": "y",
            "files": [{"path": "tickets/open/1506-theirs.md", "changeType": "ADDED"}]}]"#;
        let free = r#"[{"number": 9, "createdAt": "2026-12-15T10:00:00Z", "headRefName": "y",
            "files": [{"path": "tickets/open/1507-theirs.md", "changeType": "ADDED"}]}]"#;
        let run = |json: Result<&str, &str>| {
            let json = json.map(str::to_owned).map_err(str::to_owned);
            local_command(&repo.0, "main", Some("t1506-x"), json)
        };
        assert_eq!(run(Ok(clash)), 1);
        assert_eq!(run(Ok(free)), 0);
        assert_eq!(run(Err("can't run gh")), 0);
        // No such main tree: a note and a pass, never a refused push.
        assert_eq!(
            local_command(&repo.0, "no-such-rev", None, Ok(clash.to_owned())),
            0
        );
        let list = repo.0.join("prs.json");
        std::fs::write(&list, clash).unwrap();
        let args: Vec<String> = ["--main", "main", "--local", "--pr-list"]
            .iter()
            .map(|w| (*w).to_owned())
            .chain([list.display().to_string()])
            .collect();
        assert_eq!(check_command(&repo.0, &args), 1);
    }

    #[test]
    fn next_adr_skips_numbers_on_main_and_in_open_prs() {
        let local = vec![
            "docs/adr/0137-x.md".to_owned(),
            "docs/adr/0000-blank.md".to_owned(),
        ];
        let main = main_with(&["docs/adr/0138-on-main.md"]);
        let prs = r#"[{"number": 540, "files": [{"path": "docs/adr/0140-x.md", "changeType": "ADDED"}]}]"#;
        let (next, notes) = next_adr(&local, &main, Ok(prs.to_owned()));
        assert_eq!(next, "0141");
        assert_eq!(notes, vec!["0140 is taken by PR #540".to_owned()]);
        let (next, notes) = next_adr(&local, &main, Err("can't run gh".to_owned()));
        assert_eq!(next, "0139");
        assert!(
            notes[0].starts_with("warning: open PRs not checked"),
            "{notes:?}"
        );
        assert_eq!(next_adr(&[], &Held::new(), Ok("[]".to_owned())).0, "0001");
    }
}
