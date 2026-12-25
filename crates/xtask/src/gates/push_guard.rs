//! `cargo xtask push-guard` (ticket 0197), the `push-guard` gate of
//! `gates --fast`, so the pre-push hook runs it: it refuses a push that
//! would be lost or red for a reason no fix on the branch can mend.
//!
//! - **Lost**: the branch's pull request has merged, so a commit pushed to
//!   it never reaches `main` (#841, #823). A stacked PR whose base PR has
//!   merged only warns: it lands once it is retargeted to `main`.
//! - **Red for want of the pin**: while `.cargo/engine-patch.toml` is on,
//!   or `Cargo.lock` names the local engine checkout, the build reads an
//!   engine CI doesn't have (`cargo xtask engine --off` turns it off).
//!
//! The pull requests come from `gh`; without `gh` or the network the
//! check warns in one line and passes, so a push never needs the network.

use std::path::Path;
use std::process::Command;

use serde_norway::Value;

use crate::engine;

/// A pull request, as `gh pr view --json number,state,mergedAt,baseRefName`
/// gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pr {
    pub number: u64,
    /// `OPEN`, `MERGED` or `CLOSED`.
    pub state: String,
    pub merged_at: Option<String>,
    pub base: String,
}

impl Pr {
    fn merged(&self) -> bool {
        self.state == "MERGED" || self.merged_at.is_some()
    }
}

/// Where the pull requests come from: `gh`, or a test's answers.
pub trait Prs {
    /// The pull request whose head is `branch`: `Ok(None)` when it has
    /// none, `Err` when nobody could say (no `gh`, no network).
    fn pr(&self, branch: &str) -> Result<Option<Pr>, String>;
}

/// What the guard decided: warnings never refuse; any refusal does.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    pub warnings: Vec<String>,
    pub refusals: Vec<String>,
}

/// The guard's decision for a push of `branch` (`None`: a detached `HEAD`,
/// no PR to ask about), with the engine patch file `patched` or not and the
/// lock file's text `lock`.
pub fn decide(prs: &dyn Prs, branch: Option<&str>, patched: bool, lock: &str) -> Verdict {
    let mut verdict = Verdict::default();
    if patched {
        verdict.refusals.push(format!(
            "{} is on: the build reads the local engine checkout, which CI doesn't have. Run `cargo xtask engine --off` and push again",
            engine::PATCH_FILE
        ));
    } else if engine::lock_sources(lock)
        .iter()
        .any(|l| l.source.is_none())
    {
        verdict.refusals.push(
            "Cargo.lock names the local engine checkout: run `cargo xtask engine --off` and commit the lock it writes".into(),
        );
    }
    let Some(branch) = branch.filter(|b| *b != "main") else {
        return verdict;
    };
    let pr = match prs.pr(branch) {
        Ok(Some(pr)) => pr,
        Ok(None) => return verdict,
        Err(e) => {
            verdict.warnings.push(offline(&e));
            return verdict;
        }
    };
    if pr.merged() {
        verdict.refusals.push(format!(
            "PR #{} of `{branch}` has merged: a commit pushed to it never reaches `main`. Open a new PR from a branch off `main` for it",
            pr.number
        ));
        return verdict;
    }
    if pr.base == "main" {
        return verdict;
    }
    match prs.pr(&pr.base) {
        Ok(Some(base)) if base.merged() => verdict.warnings.push(format!(
            "PR #{} is stacked on `{}`, whose PR #{} has merged: retarget #{} to `main` (`gh pr edit {} --base main`), or it merges into a branch that never lands",
            pr.number, pr.base, base.number, pr.number, pr.number
        )),
        Ok(_) => {}
        Err(e) => verdict.warnings.push(offline(&e)),
    }
    verdict
}

fn offline(e: &str) -> String {
    format!("couldn't ask GitHub about the branch's PR ({e}): not checked")
}

/// Reads `gh pr view --json number,state,mergedAt,baseRefName`'s answer.
pub fn parse_pr(json: &str) -> Result<Pr, String> {
    let value: Value = serde_norway::from_str(json).map_err(|e| format!("gh pr view: {e}"))?;
    let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
    Ok(Pr {
        number: value
            .get("number")
            .and_then(Value::as_u64)
            .ok_or("gh pr view: no number")?,
        state: text("state").ok_or("gh pr view: no state")?,
        merged_at: text("mergedAt").filter(|t| !t.is_empty()),
        base: text("baseRefName").ok_or("gh pr view: no baseRefName")?,
    })
}

/// The PRs as `gh` sees them.
pub struct Gh;

impl Prs for Gh {
    /// Not covered by mutation testing (`#[mutants::skip]`): it only runs
    /// `gh`; [`parse_pr`] and [`decide`] are tested.
    #[mutants::skip]
    fn pr(&self, branch: &str) -> Result<Option<Pr>, String> {
        let output = Command::new("gh")
            .args([
                "pr",
                "view",
                branch,
                "--json",
                "number,state,mergedAt,baseRefName",
            ])
            .output()
            .map_err(|e| format!("gh did not run: {e}"))?;
        if output.status.success() {
            return parse_pr(&String::from_utf8_lossy(&output.stdout)).map(Some);
        }
        let said = String::from_utf8_lossy(&output.stderr);
        if said.contains("no pull requests found") {
            return Ok(None);
        }
        Err(said.lines().next().unwrap_or("gh failed").trim().to_owned())
    }
}

/// Runs the guard in `root`: its warnings and refusals on stderr, 1 when it
/// refuses.
///
/// Not covered by mutation testing (`#[mutants::skip]`): it only reads the
/// files and asks git; [`decide`] is tested.
#[mutants::skip]
pub fn command(root: &Path) -> u8 {
    let branch = Command::new("git")
        .args(["branch", "--show-current"])
        .current_dir(root)
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|b| !b.is_empty());
    let patched = root.join(engine::PATCH_FILE).exists();
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap_or_default();
    let verdict = decide(&Gh, branch.as_deref(), patched, &lock);
    for warning in &verdict.warnings {
        eprintln!("push-guard: warning: {warning}");
    }
    for refusal in &verdict.refusals {
        eprintln!("push-guard: refused: {refusal}");
    }
    u8::from(!verdict.refusals.is_empty())
}
