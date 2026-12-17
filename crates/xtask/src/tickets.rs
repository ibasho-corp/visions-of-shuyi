//! `cargo xtask ticket-lint`: validates ticket files under `tickets/{open,done}`
//! against the conventions in `tickets/README.md`.
//!
//! A `blocked_by` id of the form `engine#NNNN` is a ticket of Shuyi Engine's
//! repository (ticket 1152). Only its form is checked by default, so the
//! gates never reach the network; `--check-engine` also looks it up.
//!
//! The optional `blocks` key is the other side of `blocked_by`: a ticket that
//! says `blocks: ["1064"]` is one of 1064's blockers (ticket 1352). A PR that
//! files a blocker then edits only its own ticket's file, so two such PRs
//! never touch the same line.
//!
//! A gameplay ticket done from [`PLAYTEST_RULE_START`] on leaves its notes
//! for the Act 1 playtest under one heading (ticket 1256): without it, or a
//! line `Nothing for the playtest: <why>`, the lint warns and still passes.
//!
//! `cargo xtask ticket-next <block>` picks a new ticket's number from both
//! folders and the ticket files of open pull requests (ticket 0131), so two
//! sessions building side by side don't file the same one.

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_norway::Value;

use crate::engine;
use crate::mentions;
use crate::playtest_notes;

/// The first `completed:` date the playtest heading is asked of (ticket
/// 1256): the done tickets before it had their notes moved under it, or none.
const PLAYTEST_RULE_START: &str = "2026-11-28";

/// The prefix of an engine ticket's id in `blocked_by`: `engine#2007`.
const ENGINE_PREFIX: &str = "engine#";

const REQUIRED_KEYS: &[&str] = &[
    "id",
    "title",
    "type",
    "milestone",
    "model",
    "effort",
    "status",
    "blocked_by",
    "nick_input",
];

const VALID_TYPES: &[&str] = &[
    "feature",
    "infra",
    "design-decision",
    "content",
    "bug",
    "tuning",
    "research",
    "playtest",
];
const VALID_MODELS: &[&str] = &[
    "haiku-4.5 / gpt-6-luna",
    "sonnet-5 / gpt-6.1-terra",
    "opus-5.5 / gpt-6.1-sol",
    "fable-5.2 / gpt-6-astra",
];
/// Pairs a newer model replaced: still valid in `done/`, where they record
/// what a ticket was routed to, refused in `open/` (ticket 1484).
const RETIRED_MODELS: &[&str] = &["fable-5.1 / gpt-6-astra"];
const VALID_EFFORTS: &[&str] = &["low", "medium", "high", "xhigh", "max"];
const VALID_STATUSES: &[&str] = &["todo", "in-progress", "blocked", "done"];
const VALID_NICK_INPUTS: &[&str] = &["none", "decision", "answer-first", "setup", "sign-off"];

/// Which of the two ticket folders a file lives in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Folder {
    Open,
    Done,
}

impl Folder {
    const fn dirname(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Done => "done",
        }
    }
}

/// The fields pulled out of a ticket's frontmatter that later checks need.
#[derive(Default)]
struct TicketFields {
    id: Option<String>,
    status: Option<String>,
    completed: Option<String>,
    blocked_by: Option<Vec<String>>,
    /// The tickets this one blocks (its optional `blocks` key).
    blocks: Option<Vec<String>>,
}

/// One ticket file: where it is, what it says, and every problem found in
/// isolation (i.e. not requiring knowledge of other tickets).
struct Ticket {
    /// Path relative to the repo root, for error messages.
    display_path: String,
    folder: Folder,
    fields: TicketFields,
    errors: Vec<String>,
    /// Problems that never fail the lint.
    warnings: Vec<String>,
}

/// What the lint found: errors fail it, warnings never do.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Findings {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Runs every ticket-lint rule against `repo_root` and returns every error
/// found (empty means clean). `pr_branch` is the `--pr-branch` value, if any;
/// `check_engine` is `--check-engine`.
#[cfg(test)]
pub fn run(repo_root: &Path, pr_branch: Option<&str>, check_engine: bool) -> Vec<String> {
    lint(repo_root, pr_branch, check_engine).errors
}

/// [`run`], with the warnings beside the errors.
pub fn lint(repo_root: &Path, pr_branch: Option<&str>, check_engine: bool) -> Findings {
    let mut tickets = Vec::new();
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    for folder in [Folder::Open, Folder::Done] {
        let dir = repo_root.join("tickets").join(folder.dirname());
        match read_ticket_files(&dir) {
            Ok(files) => {
                for (filename, content) in files {
                    let display_path = format!("tickets/{}/{filename}", folder.dirname());
                    tickets.push(parse_ticket(display_path, folder, &filename, &content));
                }
            }
            Err(e) => errors.push(format!("{}: {e}", dir.display())),
        }
    }

    for ticket in &tickets {
        for err in &ticket.errors {
            errors.push(format!("{}: {err}", ticket.display_path));
        }
        for warning in &ticket.warnings {
            warnings.push(format!("{}: {warning}", ticket.display_path));
        }
    }

    errors.extend(check_skills_old_owner(
        &repo_root.join(".claude").join("skills"),
        repo_root,
    ));
    errors.extend(check_unique_ids(&tickets));
    errors.extend(check_blocked_by_exists(&tickets));
    errors.extend(check_blocks(&tickets));
    errors.extend(check_done_blockers(&tickets));

    if let Some(branch) = pr_branch {
        errors.extend(check_pr_branch(&tickets, branch));
    }

    if check_engine {
        match engine_ticket_ids(repo_root) {
            Ok((ids, source)) => errors.extend(check_engine_ids(&tickets, &ids, &source)),
            Err(e) => errors.push(format!("--check-engine: {e}")),
        }
    }

    Findings { errors, warnings }
}

/// The ticket numbers in the engine's `tickets/open` and `tickets/done`, and
/// where they were read: the local checkout's working tree when there is one
/// (`cargo xtask engine`), else the engine's `main` through `gh api`.
fn engine_ticket_ids(repo_root: &Path) -> Result<(HashSet<String>, String), String> {
    let checkout = repo_root.join(engine::CHECKOUT).join("tickets");
    let mut names = Vec::new();
    if checkout.is_dir() {
        for folder in [Folder::Open, Folder::Done] {
            let dir = checkout.join(folder.dirname());
            let files = read_ticket_files(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            names.extend(files.into_iter().map(|(name, _)| name));
        }
        let source = format!("the local checkout's {}/tickets/", engine::CHECKOUT);
        return Ok((ticket_numbers(&names), source));
    }
    let repo = engine::URL.trim_start_matches("https://github.com/");
    for folder in [Folder::Open, Folder::Done] {
        let path = format!("repos/{repo}/contents/tickets/{}", folder.dirname());
        let output = Command::new("gh")
            .args(["api", &path, "--jq", ".[].name"])
            .output()
            .map_err(|e| format!("spawn gh: {e}"))?;
        if !output.status.success() {
            let said = String::from_utf8_lossy(&output.stderr);
            return Err(format!("gh api {path}: {}", said.trim()));
        }
        names.extend(
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(str::to_owned),
        );
    }
    Ok((ticket_numbers(&names), format!("{}'s main", engine::URL)))
}

/// The ids of the ticket files among `names`.
fn ticket_numbers(names: &[String]) -> HashSet<String> {
    names
        .iter()
        .filter(|name| is_valid_ticket_filename(name))
        .map(|name| name[..4].to_owned())
        .collect()
}

/// With `--check-engine`: each `engine#NNNN` in a `blocked_by` must be one of
/// the engine's tickets, `engine_ids`, read from `source`.
fn check_engine_ids(tickets: &[Ticket], engine_ids: &HashSet<String>, source: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for ticket in tickets {
        for dep in ticket.fields.blocked_by.iter().flatten() {
            let Some(number) = dep.strip_prefix(ENGINE_PREFIX) else {
                continue;
            };
            if is_ticket_number(number) && !engine_ids.contains(number) {
                errors.push(format!(
                    "{}: `blocked_by` names `{dep}`, which is not an engine ticket (looked in {source})",
                    ticket.display_path
                ));
            }
        }
    }
    errors
}

/// Exactly four ASCII digits.
fn is_ticket_number(text: &str) -> bool {
    text.len() == 4 && text.bytes().all(|b| b.is_ascii_digit())
}

fn read_ticket_files(dir: &Path) -> std::io::Result<Vec<(String, String)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if Path::new(name).extension().is_none_or(|ext| ext != "md") || name == "README.md" {
            continue;
        }
        let content = fs::read_to_string(entry.path())?;
        files.push((name.to_string(), content));
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

fn parse_ticket(display_path: String, folder: Folder, filename: &str, content: &str) -> Ticket {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    if !is_valid_ticket_filename(filename) {
        errors.push(format!(
            "filename `{filename}` must match `^\\d{{4}}-[a-z0-9-]+\\.md$`"
        ));
    }

    let mut fields = TicketFields::default();

    match extract_frontmatter(content) {
        None => errors.push("missing or malformed frontmatter (no `---` delimiters)".to_string()),
        Some(fm_text) => match serde_norway::from_str::<Value>(fm_text) {
            Err(e) => errors.push(format!("frontmatter is not valid YAML: {e}")),
            Ok(value) => {
                let Value::Mapping(map) = &value else {
                    errors.push("frontmatter must be a YAML mapping".to_string());
                    return Ticket {
                        display_path,
                        folder,
                        fields,
                        errors,
                        warnings,
                    };
                };

                for key in REQUIRED_KEYS {
                    if !map.contains_key(Value::from(*key)) {
                        errors.push(format!("frontmatter is missing required key `{key}`"));
                    }
                }

                fields.id = scalar_string(map, "id");
                fields.status = scalar_string(map, "status");
                fields.completed = scalar_string(map, "completed");
                fields.blocked_by = string_list(map, "blocked_by");

                if map.contains_key(Value::from("blocked_by"))
                    && fields.blocked_by.is_none()
                    && !matches!(
                        map.get(Value::from("blocked_by")),
                        Some(Value::Sequence(seq)) if seq.is_empty()
                    )
                {
                    errors.push("`blocked_by` must be a list of ticket id strings".to_string());
                }

                fields.blocks = string_list(map, "blocks");
                if map.contains_key(Value::from("blocks")) && fields.blocks.is_none() {
                    errors.push("`blocks` must be a list of ticket id strings".to_string());
                }

                if let Some(id) = &fields.id {
                    if let Some(stem) = filename.strip_suffix(".md") {
                        let prefix = stem.split('-').next().unwrap_or(stem);
                        if prefix != id {
                            errors.push(format!(
                                "`id: \"{id}\"` does not match filename prefix `{prefix}`"
                            ));
                        }
                    }
                } else if map.contains_key(Value::from("id")) {
                    errors.push("`id` must be a string".to_string());
                }

                check_enum(map, "type", VALID_TYPES, &mut errors);
                let models: Vec<&str> = match folder {
                    Folder::Done => VALID_MODELS.iter().chain(RETIRED_MODELS).copied().collect(),
                    Folder::Open => VALID_MODELS.to_vec(),
                };
                check_enum(map, "model", &models, &mut errors);
                check_enum(map, "effort", VALID_EFFORTS, &mut errors);
                check_enum(map, "status", VALID_STATUSES, &mut errors);
                check_enum(map, "nick_input", VALID_NICK_INPUTS, &mut errors);

                match folder {
                    Folder::Done => {
                        let kind = scalar_string(map, "type").unwrap_or_default();
                        check_done(&fields, &kind, content, &mut errors, &mut warnings);
                    }
                    Folder::Open => {
                        if fields.status.as_deref() == Some("done") {
                            errors.push(
                                "tickets in `tickets/open/` must not have `status: done`"
                                    .to_string(),
                            );
                        }
                        let title = scalar_string(map, "title").unwrap_or_default();
                        for mention in mentions::bare_mentions(&title) {
                            errors.push(format!(
                                "title has the bare mention {mention}; GitHub would read the PR \
                                 title as a mention of that user (put it in backticks or drop \
                                 the at sign)"
                            ));
                        }
                        errors.extend(old_owner_errors(content));
                    }
                }
            }
        },
    }

    Ticket {
        display_path,
        folder,
        fields,
        errors,
        warnings,
    }
}

/// The repositories' names under their old owner (ticket 1467). They moved
/// to `ibasho-corp`; SSH doesn't follow the transfer's redirect, so a command
/// copied from an open ticket or a skill with the old name fails.
const OLD_OWNER_NAMES: &[&str] = &["Zafnok/visions-of-shuyi", "Zafnok/shuyi-engine"];

/// An error for each old-owner repository name in `content`, for an open
/// ticket or a skill (done tickets and reports are history and keep them).
fn old_owner_errors(content: &str) -> Vec<String> {
    OLD_OWNER_NAMES
        .iter()
        .filter(|name| content.contains(*name))
        .map(|name| {
            format!(
                "names the old repository owner `{name}`; the repositories moved to \
                 `ibasho-corp` (ticket 1467)"
            )
        })
        .collect()
}

/// [`old_owner_errors`] for every file under `.claude/skills/` (a missing
/// folder is fine), each prefixed with its path relative to `repo_root`.
fn check_skills_old_owner(dir: &Path, repo_root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return errors;
    };
    let mut paths: Vec<_> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            errors.extend(check_skills_old_owner(&path, repo_root));
        } else if let Ok(content) = fs::read_to_string(&path) {
            let shown = path.strip_prefix(repo_root).unwrap_or(&path);
            let shown = shown.to_string_lossy().replace('\\', "/");
            for err in old_owner_errors(&content) {
                errors.push(format!("{shown}: {err}"));
            }
        }
    }
    errors
}

/// The rules of a ticket in `tickets/done/`, of type `kind`.
fn check_done(
    fields: &TicketFields,
    kind: &str,
    content: &str,
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
) {
    if fields.status.as_deref() != Some("done") {
        errors.push("tickets in `tickets/done/` must have `status: done`".to_string());
    }
    if fields.completed.as_deref().is_none_or(str::is_empty) {
        errors.push("tickets in `tickets/done/` must have a `completed:` date".to_string());
    }
    warnings.extend(playtest_warning(kind, fields.completed.as_deref(), content));
}

/// The warning for a gameplay ticket done from [`PLAYTEST_RULE_START`] on
/// that leaves no notes for the Act 1 playtest and doesn't say why not.
fn playtest_warning(kind: &str, completed: Option<&str>, content: &str) -> Option<String> {
    let recent = completed.is_some_and(|date| date >= PLAYTEST_RULE_START);
    (recent && playtest_notes::missing(kind, content)).then(|| {
        format!(
            "a done `{kind}` ticket leaves what is left to judge by playing under `{}` in its \
             `## Completion notes`, or says `{} <why>` (ticket 1256)",
            playtest_notes::HEADING,
            playtest_notes::NOTHING
        )
    })
}

fn check_enum(map: &serde_norway::Mapping, key: &str, valid: &[&str], errors: &mut Vec<String>) {
    let Some(value) = scalar_string(map, key) else {
        return;
    };
    if !valid.contains(&value.as_str()) {
        errors.push(format!(
            "`{key}: {value}` is not one of {valid:?} (see tickets/README.md)"
        ));
    }
}

/// Reads `map[key]` as a plain scalar string, if present and scalar.
fn scalar_string(map: &serde_norway::Mapping, key: &str) -> Option<String> {
    match map.get(Value::from(key))? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// Reads `map[key]` as a list of plain strings, if present and every element
/// is a string.
fn string_list(map: &serde_norway::Mapping, key: &str) -> Option<Vec<String>> {
    let Value::Sequence(seq) = map.get(Value::from(key))? else {
        return None;
    };
    seq.iter()
        .map(|v| match v {
            Value::String(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

/// `NNNN-slug.md`: exactly four ASCII digits, a hyphen, then one or more
/// lowercase-kebab characters.
pub(crate) fn is_valid_ticket_filename(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    let bytes = stem.as_bytes();
    if bytes.len() < 6 || bytes[4] != b'-' || !bytes[..4].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let slug = &stem[5..];
    !slug.is_empty()
        && slug
            .chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase() || c == '-')
}

/// Pulls the YAML text between the first `---` line and the next line that
/// starts with `---`.
fn extract_frontmatter(content: &str) -> Option<&str> {
    let after_open = content.strip_prefix("---\n")?;
    let end = after_open.find("\n---")?;
    Some(&after_open[..end])
}

fn check_unique_ids(tickets: &[Ticket]) -> Vec<String> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut errors = Vec::new();
    for ticket in tickets {
        let Some(id) = &ticket.fields.id else {
            continue;
        };
        if !seen.insert(id.as_str()) {
            errors.push(format!(
                "{}: duplicate ticket id `{id}`",
                ticket.display_path
            ));
        }
    }
    errors
}

fn check_blocked_by_exists(tickets: &[Ticket]) -> Vec<String> {
    let known_ids: HashSet<&str> = tickets
        .iter()
        .filter_map(|t| t.fields.id.as_deref())
        .collect();

    let mut errors = Vec::new();
    for ticket in tickets {
        let Some(blocked_by) = &ticket.fields.blocked_by else {
            continue;
        };
        for dep in blocked_by {
            if let Some(number) = dep.strip_prefix(ENGINE_PREFIX) {
                if !is_ticket_number(number) {
                    errors.push(format!(
                        "{}: `blocked_by` id `{dep}` is not of the form `engine#NNNN` (four digits)",
                        ticket.display_path
                    ));
                }
            } else if !known_ids.contains(dep.as_str()) {
                errors.push(format!(
                    "{}: `blocked_by` references unknown ticket id `{dep}`",
                    ticket.display_path
                ));
            }
        }
    }
    errors
}

/// Each id in a `blocks` list must be a ticket of this repository (an engine
/// ticket can't wait on the game's) other than the ticket itself, and must not
/// also name the ticket in its own `blocked_by`: one place per pair.
fn check_blocks(tickets: &[Ticket]) -> Vec<String> {
    let mut errors = Vec::new();
    for ticket in tickets {
        let Some(blocks) = &ticket.fields.blocks else {
            continue;
        };
        let own_id = ticket.fields.id.as_deref();
        for target_id in blocks {
            let path = &ticket.display_path;
            if Some(target_id.as_str()) == own_id {
                errors.push(format!("{path}: `blocks` names the ticket itself"));
                continue;
            }
            let target = tickets
                .iter()
                .find(|t| t.fields.id.as_deref() == Some(target_id.as_str()));
            let Some(target) = target else {
                errors.push(format!(
                    "{path}: `blocks` references unknown ticket id `{target_id}`"
                ));
                continue;
            };
            let listed_twice = own_id.is_some_and(|id| {
                target
                    .fields
                    .blocked_by
                    .iter()
                    .flatten()
                    .any(|dep| dep == id)
            });
            if listed_twice {
                errors.push(format!(
                    "{path}: `blocks: [\"{target_id}\"]` is also in {}'s `blocked_by`; keep one",
                    target.display_path
                ));
            }
        }
    }
    errors
}

/// A ticket in `tickets/done/` whose blockers are still in `tickets/open/`
/// (ticket 0131): 0740 merged while its blocker 1177 was open. Its blockers
/// are its `blocked_by` and every open ticket that names it in `blocks`.
fn check_done_blockers(tickets: &[Ticket]) -> Vec<String> {
    let open: Vec<&Ticket> = tickets
        .iter()
        .filter(|t| t.folder == Folder::Open)
        .collect();
    let is_open = |id: &str| open.iter().any(|t| t.fields.id.as_deref() == Some(id));
    let mut errors = Vec::new();
    for ticket in tickets.iter().filter(|t| t.folder == Folder::Done) {
        let path = &ticket.display_path;
        for dep in ticket.fields.blocked_by.iter().flatten() {
            if is_open(dep) {
                errors.push(format!(
                    "{path}: done, but its blocker `{dep}` is still open; drop it from \
                     `blocked_by` if it was not needed, or finish it first"
                ));
            }
        }
        let Some(own_id) = ticket.fields.id.as_deref() else {
            continue;
        };
        for blocker in &open {
            if blocker
                .fields
                .blocks
                .iter()
                .flatten()
                .any(|id| id == own_id)
            {
                errors.push(format!(
                    "{path}: done, but {} (`blocks: [\"{own_id}\"]`) is still open; drop \
                     it from that `blocks` if it was not needed, or finish it first",
                    blocker.display_path
                ));
            }
        }
    }
    errors
}

/// `cargo xtask ticket-next <block>`'s usage.
pub const NEXT_USAGE: &str = "usage: cargo xtask ticket-next <block> [--pr-list <file>]\n\
  <block> is the hundreds of the number, two digits (`03` for 03xx); --pr-list reads\n\
  `gh pr list --json number,headRefName,files` from a file instead of asking GitHub";

/// The next free ticket number in `block` (two digits, `"03"`): the one
/// after the highest of `taken` in the block (`BB01` in an empty block),
/// `None` when the block is full. Numbers are never reused, so a gap below
/// the highest is not free.
pub fn next_free(block: &str, taken: &BTreeSet<String>) -> Option<String> {
    let highest = taken
        .iter()
        .filter(|id| is_ticket_number(id) && id.starts_with(block))
        .filter_map(|id| id[2..].parse::<u8>().ok())
        .max()
        .unwrap_or(0);
    (highest < 99).then(|| format!("{block}{:02}", highest + 1))
}

/// The new tickets that open pull requests add, as (number, PR), from `gh
/// pr list --json number,headRefName,files`: each `NNNN-*.md` a PR adds
/// under `tickets/open/` or `tickets/done/`, unless it also deletes that
/// number (a ticket moving to `done/`, or renamed). The PR from
/// `own_branch`, this checkout's, is skipped: its tickets are local.
pub fn pr_ticket_numbers(
    json: &str,
    own_branch: Option<&str>,
) -> Result<Vec<(String, u64)>, String> {
    let prs: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("not gh's JSON: {e}"))?;
    let prs = prs.as_array().ok_or("not a list of pull requests")?;
    let mut found = Vec::new();
    for pr in prs {
        let number = pr["number"]
            .as_u64()
            .ok_or("a pull request with no number")?;
        if own_branch.is_some() && pr["headRefName"].as_str() == own_branch {
            continue;
        }
        let mut added = Vec::new();
        let mut deleted = Vec::new();
        for file in pr["files"].as_array().into_iter().flatten() {
            let path = file["path"].as_str().unwrap_or_default();
            let name = path
                .strip_prefix("tickets/open/")
                .or_else(|| path.strip_prefix("tickets/done/"));
            let Some(name) = name.filter(|n| is_valid_ticket_filename(n)) else {
                continue;
            };
            match file["changeType"].as_str() {
                Some("ADDED") => added.push(name[..4].to_owned()),
                Some("DELETED") => deleted.push(name[..4].to_owned()),
                _ => {}
            }
        }
        added.retain(|id| !deleted.contains(id));
        found.extend(added.into_iter().map(|id| (id, number)));
    }
    Ok(found)
}

/// What `ticket-next` says: the number, then the notes (which open PR holds
/// a number past the local highest or one of the local ones, or the
/// warning that PRs weren't read).
pub struct Next {
    pub number: String,
    pub notes: Vec<String>,
}

/// `ticket-next <block>` over the ticket files in `repo_root` and the open
/// PRs' files, `prs` (`gh`'s JSON, or why it couldn't be read), less the PR
/// of `own_branch`, and the numbers `on_main` holds (`origin/main`'s, ticket
/// 0144). An open PR's new ticket that has a number of this checkout too is
/// reported: one of the two must be renumbered.
pub fn ticket_next(
    repo_root: &Path,
    block: &str,
    prs: Result<String, String>,
    own_branch: Option<&str>,
    on_main: &[String],
) -> Result<Next, String> {
    if block.len() != 2 || !block.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!(
            "the block is two digits (`03` for 03xx), not `{block}`"
        ));
    }
    let mut names = Vec::new();
    for folder in [Folder::Open, Folder::Done] {
        let dir = repo_root.join("tickets").join(folder.dirname());
        let files = read_ticket_files(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        names.extend(files.into_iter().map(|(name, _)| name));
    }
    let mut taken: BTreeSet<String> = ticket_numbers(&names).into_iter().collect();
    taken.extend(on_main.iter().cloned());
    let full = || format!("block {block}xx is full");
    let local = next_free(block, &taken).ok_or_else(full)?;

    let mut notes = Vec::new();
    match prs.and_then(|json| pr_ticket_numbers(&json, own_branch)) {
        Ok(held) => {
            let mut held: Vec<_> = held
                .into_iter()
                .filter(|(id, _)| id.starts_with(block))
                .collect();
            held.sort();
            held.dedup();
            for (id, pr) in held {
                if id >= local {
                    notes.push(format!("{id} is taken by PR #{pr}"));
                } else if taken.contains(&id) {
                    notes.push(format!(
                        "{id} is taken by PR #{pr} and by a ticket here: renumber the new one"
                    ));
                }
                taken.insert(id);
            }
        }
        Err(reason) => notes.push(format!("warning: open PRs not checked ({reason})")),
    }
    let number = next_free(block, &taken).ok_or_else(full)?;
    Ok(Next { number, notes })
}

/// With `--pr-branch t<NNNN>-<slug>`, ticket `NNNN` must be in `tickets/done/`
/// (that PR is expected to be the one archiving it). Branches that don't
/// follow the `t<NNNN>-` convention (e.g. `main`, `dependabot/...`) are
/// ignored.
fn check_pr_branch(tickets: &[Ticket], branch: &str) -> Vec<String> {
    let Some(id) = ticket_id_from_branch(branch) else {
        return Vec::new();
    };

    let ticket = tickets.iter().find(|t| t.fields.id.as_deref() == Some(id));
    match ticket {
        None => vec![format!(
            "branch `{branch}` names ticket `{id}`, but no ticket with that id exists"
        )],
        Some(t) if t.folder != Folder::Done => vec![format!(
            "branch `{branch}` names ticket `{id}`, which is not in tickets/done/ \
             (the PR for a ticket must move it to done/)"
        )],
        Some(_) => Vec::new(),
    }
}

fn ticket_id_from_branch(branch: &str) -> Option<&str> {
    let rest = branch.strip_prefix('t')?;
    let (id, _slug) = rest.split_once('-')?;
    is_ticket_number(id).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticket(id: &str, folder: Folder, status: &str, blocked_by: &[&str]) -> Ticket {
        Ticket {
            display_path: format!("tickets/{}/{id}-x.md", folder.dirname()),
            folder,
            fields: TicketFields {
                id: Some(id.to_string()),
                status: Some(status.to_string()),
                completed: None,
                blocked_by: Some(blocked_by.iter().map(|s| (*s).to_string()).collect()),
                blocks: None,
            },
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    // -- filename --

    #[test]
    fn accepts_valid_filenames() {
        assert!(is_valid_ticket_filename("0106-branch-protection.md"));
        assert!(is_valid_ticket_filename("0001-a.md"));
        assert!(is_valid_ticket_filename("0001-a1-b2.md"));
    }

    #[test]
    fn rejects_bad_filenames() {
        assert!(!is_valid_ticket_filename("106-branch-protection.md")); // 3 digits
        assert!(!is_valid_ticket_filename("01006-branch-protection.md")); // 5 digits
        assert!(!is_valid_ticket_filename("0106_branch_protection.md")); // underscores
        assert!(!is_valid_ticket_filename("0106-Branch.md")); // uppercase
        assert!(!is_valid_ticket_filename("0106-.md")); // empty slug
        assert!(!is_valid_ticket_filename("0106-branch-protection.txt")); // wrong ext
        assert!(!is_valid_ticket_filename("readme.md"));
    }

    // -- frontmatter extraction --

    #[test]
    fn extracts_frontmatter_between_delimiters() {
        let content = "---\nid: \"1\"\nfoo: bar\n---\n\n# body\n";
        assert_eq!(extract_frontmatter(content), Some("id: \"1\"\nfoo: bar"));
    }

    #[test]
    fn missing_delimiters_returns_none() {
        assert_eq!(extract_frontmatter("# no frontmatter here\n"), None);
        assert_eq!(extract_frontmatter("id: \"1\"\n---\n"), None);
    }

    // -- full parse_ticket: required keys / values --

    const VALID_FRONTMATTER: &str = "\
---
id: \"0106\"
title: \"Test ticket\"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: [\"0102\"]
nick_input: none
completed:
---

# body
";

    #[test]
    fn routes_by_exact_provider_pairs_and_rejects_ambiguous_or_mismatched_models() {
        for model in [
            "haiku-4.5 / gpt-6-luna",
            "sonnet-5 / gpt-6.1-terra",
            "opus-5.5 / gpt-6.1-sol",
            "fable-5.2 / gpt-6-astra",
        ] {
            let fm = VALID_FRONTMATTER.replace(
                "model: sonnet-5 / gpt-6.1-terra",
                &format!("model: {model}"),
            );
            let ticket = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", &fm);
            assert!(ticket.errors.is_empty(), "{model}: {:?}", ticket.errors);
        }
        for model in [
            "mechanical",
            "implementation",
            "reasoning",
            "creative",
            "opus-5.5",
            "gpt-6.1-sol",
            "opus-5.5 / gpt-6-astra",
            "sonnet-5 / gpt-6.1-sol",
            "fable-5.2 / gpt-6.1-sol",
            "fable-5.1 / gpt-6-astra",
            "haiku-4.5 / gpt-6.1-terra",
            "unknown",
        ] {
            let fm = VALID_FRONTMATTER.replace(
                "model: sonnet-5 / gpt-6.1-terra",
                &format!("model: {model}"),
            );
            let ticket = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", &fm);
            assert!(
                ticket.errors.iter().any(|e| e.contains("`model:")),
                "{model}: {:?}",
                ticket.errors
            );
        }
    }

    #[test]
    fn accepts_well_formed_open_ticket() {
        let t = parse_ticket(
            "tickets/open/0106-x.md".to_string(),
            Folder::Open,
            "0106-x.md",
            VALID_FRONTMATTER,
        );
        assert!(t.errors.is_empty(), "unexpected errors: {:?}", t.errors);
        assert_eq!(t.fields.id.as_deref(), Some("0106"));
        assert_eq!(
            t.fields.blocked_by.as_deref(),
            Some(["0102".to_string()].as_slice())
        );
    }

    #[test]
    fn flags_missing_required_key() {
        let fm = "---\nid: \"0106\"\ntitle: x\n---\n";
        let t = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("missing required key `type`"))
        );
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("missing required key `blocked_by`"))
        );
    }

    #[test]
    fn flags_malformed_yaml() {
        let fm = "---\nid: \"0106\n---\n";
        let t = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", fm);
        assert!(t.errors.iter().any(|e| e.contains("not valid YAML")));
    }

    #[test]
    fn flags_bad_enum_value() {
        let fm = VALID_FRONTMATTER.replace("type: infra", "type: sidequest");
        let t = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", &fm);
        assert!(t.errors.iter().any(|e| e.contains("`type: sidequest`")));
    }

    #[test]
    fn flags_blocked_by_that_is_not_a_list() {
        let fm = VALID_FRONTMATTER.replace("blocked_by: [\"0102\"]", "blocked_by: \"0102\"");
        let t = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", &fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("must be a list of ticket id strings"))
        );
    }

    #[test]
    fn flags_id_filename_mismatch() {
        let t = parse_ticket(
            "tickets/open/0107-x.md".to_string(),
            Folder::Open,
            "0107-x.md",
            VALID_FRONTMATTER,
        );
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("does not match filename prefix"))
        );
    }

    #[test]
    fn open_ticket_with_a_mention_in_its_title_is_an_error() {
        let fm = VALID_FRONTMATTER.replace("Test ticket", "The music: @music");
        let t = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", &fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("title has the bare mention @music")),
            "{:?}",
            t.errors
        );
    }

    #[test]
    fn done_ticket_with_a_mention_in_its_title_is_not_an_error() {
        let fm = VALID_FRONTMATTER
            .replace("Test ticket", "The music: @music")
            .replace("status: todo", "status: done")
            .replace("completed:", "completed: 2026-11-01");
        let t = parse_ticket("p".to_string(), Folder::Done, "0106-x.md", &fm);
        assert_eq!(t.errors, Vec::<String>::new());
    }

    #[test]
    fn done_ticket_may_keep_a_retired_model_pair() {
        let fm = VALID_FRONTMATTER
            .replace(
                "model: sonnet-5 / gpt-6.1-terra",
                "model: fable-5.1 / gpt-6-astra",
            )
            .replace("status: todo", "status: done")
            .replace("completed:", "completed: 2026-11-01");
        let t = parse_ticket("p".to_string(), Folder::Done, "0106-x.md", &fm);
        assert_eq!(t.errors, Vec::<String>::new());
    }

    #[test]
    fn open_ticket_naming_the_old_owner_is_an_error() {
        let fm = format!(
            "{VALID_FRONTMATTER}
Run `gh pr view 1 -R Zafnok/visions-of-shuyi`.
"
        );
        let t = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", &fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("old repository owner `Zafnok/visions-of-shuyi`")),
            "{:?}",
            t.errors
        );
    }

    #[test]
    fn done_ticket_naming_the_old_owner_is_not_an_error() {
        let fm = VALID_FRONTMATTER
            .replace("status: todo", "status: done")
            .replace("completed:", "completed: 2026-11-01");
        let fm = format!(
            "{fm}
See `repos/Zafnok/shuyi-engine/commits`.
"
        );
        let t = parse_ticket("p".to_string(), Folder::Done, "0106-x.md", &fm);
        assert_eq!(t.errors, Vec::<String>::new());
    }

    #[test]
    fn skill_naming_the_old_owner_is_an_error() {
        let root = std::env::temp_dir().join(format!("xtask-old-owner-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let skill = root.join(".claude/skills/demo");
        fs::create_dir_all(&skill).unwrap();
        fs::write(
            skill.join("SKILL.md"),
            "Clone Zafnok/shuyi-engine.
",
        )
        .unwrap();
        fs::write(
            skill.join("ok.md"),
            "Clone ibasho-corp/shuyi-engine.
",
        )
        .unwrap();
        let errors = check_skills_old_owner(&root.join(".claude/skills"), &root);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].starts_with(".claude/skills/demo/SKILL.md: "),
            "{errors:?}"
        );
    }

    #[test]
    fn open_ticket_cannot_be_status_done() {
        let fm = VALID_FRONTMATTER.replace("status: todo", "status: done");
        let t = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", &fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("must not have `status: done`"))
        );
    }

    #[test]
    fn done_ticket_requires_status_done_and_completed_date() {
        let fm = VALID_FRONTMATTER.replace("status: todo", "status: done");
        let t = parse_ticket("p".to_string(), Folder::Done, "0106-x.md", &fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("must have a `completed:` date"))
        );

        let fm_ok = fm.replace("completed:", "completed: 2026-09-25");
        let t_ok = parse_ticket("p".to_string(), Folder::Done, "0106-x.md", &fm_ok);
        assert!(
            t_ok.errors.is_empty(),
            "unexpected errors: {:?}",
            t_ok.errors
        );
    }

    #[test]
    fn done_ticket_wrong_status_is_flagged() {
        let t = parse_ticket(
            "p".to_string(),
            Folder::Done,
            "0106-x.md",
            VALID_FRONTMATTER, // status: todo
        );
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("must have `status: done`"))
        );
    }

    // -- cross-file checks --

    #[test]
    fn detects_duplicate_ids() {
        let tickets = vec![
            ticket("0100", Folder::Open, "todo", &[]),
            ticket("0100", Folder::Open, "todo", &[]),
        ];
        let errors = check_unique_ids(&tickets);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("duplicate ticket id `0100`"));
    }

    #[test]
    fn detects_unknown_blocked_by() {
        let tickets = vec![ticket("0100", Folder::Open, "todo", &["0099"])];
        let errors = check_blocked_by_exists(&tickets);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("unknown ticket id `0099`"));
    }

    #[test]
    fn allows_blocked_by_that_exists() {
        let tickets = vec![
            ticket("0100", Folder::Done, "done", &[]),
            ticket("0101", Folder::Open, "todo", &["0100"]),
        ];
        assert_eq!(
            check_blocked_by_exists(&tickets),
            [] as [std::string::String; 0]
        );
    }

    #[test]
    fn an_engine_id_is_accepted_without_a_lookup() {
        let tickets = vec![ticket("0101", Folder::Open, "todo", &["engine#1234"])];
        assert_eq!(
            check_blocked_by_exists(&tickets),
            [] as [std::string::String; 0]
        );
    }

    #[test]
    fn a_malformed_engine_id_is_rejected() {
        for bad in ["engine#12", "engine#abcd", "engine#12345", "engine#"] {
            let tickets = vec![ticket("0101", Folder::Open, "todo", &[bad])];
            let errors = check_blocked_by_exists(&tickets);
            assert_eq!(errors.len(), 1, "{bad}: {errors:?}");
            assert!(
                errors[0].contains("not of the form `engine#NNNN`"),
                "{errors:?}"
            );
        }
    }

    #[test]
    fn an_unknown_plain_id_is_still_rejected_beside_an_engine_id() {
        let tickets = vec![ticket(
            "0101",
            Folder::Open,
            "todo",
            &["engine#1234", "0099"],
        )];
        let errors = check_blocked_by_exists(&tickets);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("unknown ticket id `0099`"));
    }

    #[test]
    fn ticket_numbers_come_from_ticket_file_names_only() {
        let names = [
            "2001-set-up.md",
            "README.md",
            "TEMPLATE.md",
            "1119-tick.md",
            "2002.md",
        ]
        .map(str::to_owned);
        let mut found: Vec<_> = ticket_numbers(&names).into_iter().collect();
        found.sort();
        assert_eq!(found, ["1119", "2001"]);
    }

    #[test]
    fn check_engine_reports_an_engine_id_the_engine_does_not_have() {
        let tickets = vec![
            ticket(
                "0101",
                Folder::Open,
                "todo",
                &["engine#2001", "engine#2999", "0100"],
            ),
            ticket("0100", Folder::Done, "done", &[]),
        ];
        let engine_ids = HashSet::from(["2001".to_owned()]);
        let errors = check_engine_ids(&tickets, &engine_ids, "a fake listing");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("`engine#2999`"), "{errors:?}");
        assert!(errors[0].contains("a fake listing"), "{errors:?}");
    }

    // -- pr-branch --

    #[test]
    fn pr_branch_ok_when_ticket_is_done() {
        let tickets = vec![ticket("0304", Folder::Done, "done", &[])];
        assert_eq!(
            check_pr_branch(&tickets, "t0304-pathfinding"),
            [] as [std::string::String; 0]
        );
    }

    #[test]
    fn pr_branch_fails_when_ticket_still_open() {
        let tickets = vec![ticket("0304", Folder::Open, "todo", &[])];
        let errors = check_pr_branch(&tickets, "t0304-pathfinding");
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("not in tickets/done/"));
    }

    #[test]
    fn pr_branch_fails_when_ticket_unknown() {
        let tickets: Vec<Ticket> = Vec::new();
        let errors = check_pr_branch(&tickets, "t9999-ghost");
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("no ticket with that id exists"));
    }

    #[test]
    fn pr_branch_ignores_non_ticket_branches() {
        let tickets: Vec<Ticket> = Vec::new();
        assert_eq!(
            check_pr_branch(&tickets, "main"),
            [] as [std::string::String; 0]
        );
        assert_eq!(
            check_pr_branch(&tickets, "dependabot/cargo/foo-1.2.3"),
            [] as [std::string::String; 0]
        );
    }

    #[test]
    fn ticket_id_from_branch_parses_prefix() {
        assert_eq!(ticket_id_from_branch("t0304-pathfinding"), Some("0304"));
        assert_eq!(ticket_id_from_branch("t304-pathfinding"), None);
        assert_eq!(ticket_id_from_branch("main"), None);
        assert_eq!(ticket_id_from_branch("t0304"), None);
    }

    // -- blocks: the other side of blocked_by (ticket 1352) --

    fn blocking(id: &str, folder: Folder, blocks: &[&str]) -> Ticket {
        let mut t = ticket(id, folder, "todo", &[]);
        t.fields.blocks = Some(blocks.iter().map(|s| (*s).to_string()).collect());
        t
    }

    #[test]
    fn parses_an_optional_blocks_list() {
        let fm = VALID_FRONTMATTER.replace(
            "blocked_by: [\"0102\"]\n",
            "blocked_by: [\"0102\"]\nblocks: [\"1064\"] # a reason\n",
        );
        let t = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", &fm);
        assert!(t.errors.is_empty(), "{:?}", t.errors);
        assert_eq!(t.fields.blocks, Some(vec!["1064".to_string()]));
        let without = parse_ticket(
            "p".to_string(),
            Folder::Open,
            "0106-x.md",
            VALID_FRONTMATTER,
        );
        assert_eq!(without.fields.blocks, None);
    }

    #[test]
    fn flags_blocks_that_is_not_a_list() {
        let fm = VALID_FRONTMATTER.replace(
            "blocked_by: [\"0102\"]\n",
            "blocked_by: [\"0102\"]\nblocks: \"1064\"\n",
        );
        let t = parse_ticket("p".to_string(), Folder::Open, "0106-x.md", &fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("`blocks` must be a list of ticket id strings")),
            "{:?}",
            t.errors
        );
    }

    #[test]
    fn blocks_naming_an_existing_ticket_is_clean_from_open_or_done() {
        let tickets = vec![
            ticket("1064", Folder::Open, "todo", &[]),
            blocking("0100", Folder::Open, &["1064"]),
            blocking("0101", Folder::Done, &["1064"]),
        ];
        assert_eq!(check_blocks(&tickets), Vec::<String>::new());
    }

    #[test]
    fn blocks_naming_a_ticket_that_does_not_exist_is_reported() {
        let tickets = vec![blocking("0100", Folder::Open, &["1064", "engine#2001"])];
        let errors = check_blocks(&tickets);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors[0].contains("unknown ticket id `1064`"), "{errors:?}");
        assert!(
            errors[1].contains("unknown ticket id `engine#2001`"),
            "{errors:?}"
        );
    }

    #[test]
    fn blocks_naming_the_ticket_itself_is_reported() {
        let tickets = vec![blocking("0100", Folder::Open, &["0100"])];
        let errors = check_blocks(&tickets);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("names the ticket itself"), "{errors:?}");
    }

    #[test]
    fn a_pair_in_both_blocks_and_blocked_by_is_reported() {
        let tickets = vec![
            ticket("1064", Folder::Open, "todo", &["0100"]),
            blocking("0100", Folder::Open, &["1064"]),
        ];
        let errors = check_blocks(&tickets);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("keep one"), "{errors:?}");
    }

    // -- done tickets with open blockers (ticket 0131) --

    #[test]
    fn a_done_ticket_blocked_by_an_open_one_is_an_error() {
        let tickets = vec![
            ticket("1177", Folder::Open, "todo", &[]),
            ticket("0100", Folder::Done, "done", &[]),
            ticket(
                "0740",
                Folder::Done,
                "done",
                &["0100", "1177", "engine#2304"],
            ),
        ];
        let errors = check_done_blockers(&tickets);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0]
                .contains("tickets/done/0740-x.md: done, but its blocker `1177` is still open"),
            "{errors:?}"
        );
    }

    #[test]
    fn a_done_ticket_named_in_an_open_ticket_s_blocks_is_an_error() {
        let tickets = vec![
            blocking("1177", Folder::Open, &["0740"]),
            blocking("0101", Folder::Done, &["0740"]),
            ticket("0740", Folder::Done, "done", &[]),
        ];
        let errors = check_done_blockers(&tickets);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("tickets/open/1177-x.md"), "{errors:?}");
    }

    #[test]
    fn an_open_ticket_may_wait_on_open_ones() {
        let tickets = vec![
            ticket("1177", Folder::Open, "todo", &[]),
            ticket("0740", Folder::Open, "todo", &["1177"]),
        ];
        assert_eq!(check_done_blockers(&tickets), Vec::<String>::new());
    }

    // -- ticket-next (ticket 0131) --

    fn taken(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn next_free_is_the_one_after_the_highest_in_the_block() {
        let ids = taken(&["0301", "0305", "0399x", "0401", "0298", "engine#0399"]);
        assert_eq!(next_free("03", &ids).as_deref(), Some("0306"));
        assert_eq!(next_free("04", &ids).as_deref(), Some("0402"));
        assert_eq!(next_free("05", &ids).as_deref(), Some("0501"));
    }

    #[test]
    fn next_free_is_none_for_a_full_block() {
        assert_eq!(next_free("00", &taken(&["0012", "0099"])), None);
    }

    const PR_LIST: &str = r#"[
      {"number": 402, "files": [
        {"path": "crates/xtask/src/tickets.rs", "changeType": "MODIFIED"},
        {"path": "tickets/open/0855-x.md", "changeType": "ADDED"},
        {"path": "tickets/done/0321-y.md", "changeType": "ADDED"},
        {"path": "tickets/open/0321-y.md", "changeType": "DELETED"},
        {"path": "tickets/open/README.md", "changeType": "MODIFIED"},
        {"path": "tickets/open/0131-z.md", "changeType": "MODIFIED"},
        {"path": "tickets/done/0130-z.md", "changeType": "RENAMED"},
        {"path": "docs/tickets/open/0999-z.md", "changeType": "ADDED"}
      ]},
      {"number": 401, "files": []},
      {"number": 410, "headRefName": "t0131-mine", "files": [
        {"path": "tickets/open/0857-mine.md", "changeType": "ADDED"}
      ]}
    ]"#;

    #[test]
    fn pr_list_keeps_the_new_tickets_each_pr_adds() {
        assert_eq!(
            pr_ticket_numbers(PR_LIST, Some("t0131-mine")),
            Ok(vec![("0855".to_owned(), 402)])
        );
        assert_eq!(
            pr_ticket_numbers(PR_LIST, None),
            Ok(vec![("0855".to_owned(), 402), ("0857".to_owned(), 410)])
        );
        assert!(pr_ticket_numbers("not json", None).is_err());
        assert!(pr_ticket_numbers("{}", None).is_err());
    }

    fn repo_with(files: &[&str], unique: &str) -> std::path::PathBuf {
        let root = make_temp_tickets_dir(unique);
        for file in files {
            fs::write(root.join("tickets").join(file), "a ticket").unwrap();
        }
        root
    }

    #[test]
    fn ticket_next_skips_a_number_an_open_pr_holds() {
        let root = repo_with(&["open/0854-a.md", "done/0801-b.md"], "next-pr");
        let next =
            ticket_next(&root, "08", Ok(PR_LIST.to_owned()), Some("t0131-mine"), &[]).unwrap();
        assert_eq!(next.number, "0856");
        assert_eq!(next.notes, ["0855 is taken by PR #402"]);
        let _ = fs::remove_dir_all(&root);
    }

    /// A number `origin/main` holds and this checkout lacks is taken (0144).
    #[test]
    fn ticket_next_skips_a_number_on_main() {
        let root = repo_with(&["open/0854-a.md"], "next-main");
        let next =
            ticket_next(&root, "08", Ok("[]".to_owned()), None, &["0860".to_owned()]).unwrap();
        assert_eq!(next.number, "0861");
        let _ = fs::remove_dir_all(&root);
    }

    /// The check before opening a PR (ticket 0131): this branch's new ticket
    /// is local, so an open PR adding the same number is a collision.
    #[test]
    fn ticket_next_reports_a_pr_holding_a_number_this_branch_has() {
        let root = repo_with(
            &["open/0855-mine.md", "open/0856-mine-too.md"],
            "next-clash",
        );
        let next = ticket_next(&root, "08", Ok(PR_LIST.to_owned()), None, &[]).unwrap();
        assert_eq!(next.number, "0858");
        assert_eq!(
            next.notes,
            [
                "0855 is taken by PR #402 and by a ticket here: renumber the new one",
                "0857 is taken by PR #410",
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ticket_next_without_gh_answers_locally_with_a_warning() {
        let root = repo_with(&["open/0854-a.md"], "next-no-gh");
        let next = ticket_next(&root, "08", Err("can't run gh".to_owned()), None, &[]).unwrap();
        assert_eq!(next.number, "0855");
        assert_eq!(next.notes, ["warning: open PRs not checked (can't run gh)"]);
        let bad = ticket_next(&root, "08", Ok("[{]".to_owned()), None, &[]).unwrap();
        assert!(bad.notes[0].starts_with("warning: open PRs not checked (not gh's JSON"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ticket_next_refuses_a_block_that_is_not_two_digits() {
        let root = repo_with(&[], "next-bad-block");
        for block in ["3", "003", "0x", ""] {
            assert!(
                ticket_next(&root, block, Ok("[]".to_owned()), None, &[]).is_err(),
                "{block}"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// Runs `git` in `dir` with a fixed author and no user config, and
    /// returns whether it succeeded.
    fn git(dir: &Path, args: &[&str]) -> bool {
        Command::new("git")
            .current_dir(dir)
            .env(
                "GIT_CONFIG_GLOBAL",
                if cfg!(windows) { "NUL" } else { "/dev/null" },
            )
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .output()
            .expect("run git")
            .status
            .success()
    }

    fn write_ticket(root: &Path, file: &str, frontmatter_line: &str) {
        let id = &file[..4];
        let fm = VALID_FRONTMATTER
            .replace("\"0106\"", &format!("\"{id}\""))
            .replace("blocked_by: [\"0102\"]", frontmatter_line);
        fs::write(root.join("tickets/open").join(file), fm).unwrap();
    }

    #[test]
    fn two_branches_filing_different_blockers_merge_without_a_conflict() {
        let root = make_temp_tickets_dir("blocks-merge");
        write_ticket(&root, "1064-playtest.md", "blocked_by: []");
        assert!(git(&root, &["init", "-q", "-b", "main"]));
        assert!(git(&root, &["add", "-A"]));
        assert!(git(&root, &["commit", "-q", "-m", "base"]));

        for (branch, file) in [("a", "1400-one.md"), ("b", "1401-two.md")] {
            assert!(git(&root, &["switch", "-q", "-c", branch, "main"]));
            write_ticket(&root, file, "blocked_by: []\nblocks: [\"1064\"]");
            assert!(git(&root, &["add", "-A"]));
            assert!(git(&root, &["commit", "-q", "-m", branch]));
        }
        assert!(git(&root, &["switch", "-q", "a"]));
        assert!(
            git(&root, &["merge", "-q", "--no-edit", "b"]),
            "the second filing branch conflicted"
        );

        assert_eq!(run(&root, None, false), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn run_reports_a_blocks_id_that_is_not_a_ticket() {
        let root = make_temp_tickets_dir("blocks-unknown");
        write_ticket(&root, "1400-one.md", "blocked_by: []\nblocks: [\"1064\"]");
        let errors = run(&root, None, false);
        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert!(
            errors[0].contains("tickets/open/1400-one.md"),
            "{errors:#?}"
        );
        assert!(
            errors[0].contains("unknown ticket id `1064`"),
            "{errors:#?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    // -- the playtest heading (ticket 1256) --

    fn done_frontmatter(kind: &str, completed: &str) -> String {
        VALID_FRONTMATTER
            .replace("status: todo", "status: done")
            .replace("type: infra", &format!("type: {kind}"))
            .replace("completed:", &format!("completed: {completed}"))
    }

    fn done_ticket(kind: &str, completed: &str, notes: &str) -> Ticket {
        let fm = done_frontmatter(kind, completed);
        let content = format!("{fm}\n## Completion notes\n\n{notes}\n");
        parse_ticket("p".to_string(), Folder::Done, "0106-x.md", &content)
    }

    #[test]
    fn a_done_gameplay_ticket_without_the_heading_warns() {
        for kind in ["feature", "content", "tuning", "bug"] {
            let t = done_ticket(kind, "2026-11-28", "- Did it.");
            assert!(t.errors.is_empty(), "{:#?}", t.errors);
            assert_eq!(t.warnings.len(), 1, "{kind}");
            assert!(
                t.warnings[0].contains(playtest_notes::HEADING),
                "{:#?}",
                t.warnings
            );
        }
    }

    #[test]
    fn the_heading_or_a_nothing_line_is_enough() {
        let section = "### For the Act 1 playtest (1064)\n\n- A feel to judge.";
        let nothing = "- Nothing for the playtest: the bots' order only.";
        assert_eq!(
            done_ticket("feature", "2026-11-28", section).warnings,
            Vec::<String>::new()
        );
        assert_eq!(
            done_ticket("bug", "2026-12-01", nothing).warnings,
            Vec::<String>::new()
        );
    }

    #[test]
    fn older_or_non_gameplay_tickets_do_not_warn() {
        assert_eq!(
            done_ticket("feature", "2026-11-27", "- Did it.").warnings,
            Vec::<String>::new()
        );
        assert_eq!(
            done_ticket("infra", "2026-11-28", "- Did it.").warnings,
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_warning_does_not_fail_the_lint() {
        let root = make_temp_tickets_dir("playtest-warning");
        let fm = done_frontmatter("feature", "2026-11-28");
        fs::write(
            root.join("tickets/done/0106-x.md"),
            format!("{fm}\n## Completion notes\n\nDone.\n"),
        )
        .unwrap();
        fs::write(
            root.join("tickets/done/0102-y.md"),
            done_frontmatter("infra", "2026-01-01")
                .replace("\"0106\"", "\"0102\"")
                .replace("blocked_by: [\"0102\"]", "blocked_by: []"),
        )
        .unwrap();

        let found = lint(&root, None, false);

        assert_eq!(found.errors, Vec::<String>::new());
        assert_eq!(found.warnings.len(), 1, "{:#?}", found.warnings);
        assert!(found.warnings[0].starts_with("tickets/done/0106-x.md: "));
        let _ = fs::remove_dir_all(&root);
    }

    // -- end to end over the real repo --

    #[test]
    fn real_repo_tickets_pass() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let errors = run(repo_root, None, false);
        assert!(errors.is_empty(), "ticket-lint errors: {errors:#?}");
    }

    // -- reading a directory for real (not just in-memory frontmatter) --

    fn make_temp_tickets_dir(unique: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "xtask-ticket-lint-test-{unique}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tickets/open")).unwrap();
        fs::create_dir_all(root.join("tickets/done")).unwrap();
        root
    }

    #[test]
    fn read_ticket_files_skips_non_md_and_readme() {
        let root = make_temp_tickets_dir("read-skips");
        let dir = root.join("tickets/open");
        fs::write(dir.join("0100-a.md"), "a").unwrap();
        fs::write(dir.join("notes.txt"), "not a ticket").unwrap();
        fs::write(dir.join("README.md"), "not a ticket either").unwrap();

        let files = read_ticket_files(&dir).unwrap();

        assert_eq!(
            files.into_iter().map(|(name, _)| name).collect::<Vec<_>>(),
            vec!["0100-a.md".to_string()]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn run_reports_real_errors_from_a_directory_tree() {
        let root = make_temp_tickets_dir("run-real-errors");
        let open_dir = root.join("tickets/open");
        fs::write(open_dir.join("notes.txt"), "ignored, wrong extension").unwrap();
        fs::write(
            open_dir.join("0200-bad.md"),
            "---\nid: \"0200\"\n---\n\n# body\n",
        )
        .unwrap();

        let errors = run(&root, None, false);

        assert_ne!(errors, [] as [std::string::String; 0]);
        assert!(
            errors
                .iter()
                .any(|e| e.contains("missing required key `title`")),
            "errors: {errors:#?}"
        );
        assert!(
            !errors.iter().any(|e| e.contains("notes.txt")),
            "notes.txt should have been skipped, not linted: {errors:#?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_engine_looks_in_the_local_checkout() {
        let root = make_temp_tickets_dir("check-engine-checkout");
        let blocked = r#"blocked_by: ["engine#2001", "engine#2999"]"#;
        fs::write(
            root.join("tickets/open/0106-x.md"),
            VALID_FRONTMATTER.replace(r#"blocked_by: ["0102"]"#, blocked),
        )
        .unwrap();
        let engine_tickets = root.join(engine::CHECKOUT).join("tickets");
        for (folder, file) in [("open", "2002-gates.md"), ("done", "2001-set-up.md")] {
            fs::create_dir_all(engine_tickets.join(folder)).unwrap();
            fs::write(engine_tickets.join(folder).join(file), "an engine ticket").unwrap();
        }

        assert_eq!(run(&root, None, false), Vec::<String>::new());
        let errors = run(&root, None, true);

        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert!(errors[0].contains("`engine#2999`"), "{errors:#?}");
        assert!(errors[0].contains("local checkout"), "{errors:#?}");
        let _ = fs::remove_dir_all(&root);
    }

    // -- scalar_string / string_list on raw YAML values --

    fn mapping_from(yaml: &str) -> serde_norway::Mapping {
        match serde_norway::from_str::<Value>(yaml).unwrap() {
            Value::Mapping(m) => m,
            other => panic!("expected a mapping, got {other:?}"),
        }
    }

    #[test]
    fn scalar_string_reads_every_scalar_kind() {
        let map = mapping_from("s: hello\nn: 42\nb: true\nl: [1, 2]\n");
        assert_eq!(scalar_string(&map, "s"), Some("hello".to_string()));
        assert_eq!(scalar_string(&map, "n"), Some("42".to_string()));
        assert_eq!(scalar_string(&map, "b"), Some("true".to_string()));
        assert_eq!(scalar_string(&map, "l"), None);
        assert_eq!(scalar_string(&map, "missing"), None);
    }

    #[test]
    fn string_list_requires_a_sequence_of_strings() {
        let map = mapping_from("l: [\"a\", \"b\"]\nmixed: [\"a\", 1]\nnot_a_list: x\n");
        assert_eq!(
            string_list(&map, "l"),
            Some(vec!["a".to_string(), "b".to_string()])
        );
        assert_eq!(string_list(&map, "mixed"), None);
        assert_eq!(string_list(&map, "not_a_list"), None);
        assert_eq!(string_list(&map, "missing"), None);
    }
}
