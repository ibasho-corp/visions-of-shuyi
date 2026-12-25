//! What the game builds Shuyi Engine from, read from the root `Cargo.toml`
//! (ADR-0148): a release on crates.io, or, between two releases, a commit of
//! the engine's `main` through a committed `[patch.crates-io]`. `cargo xtask
//! engine-pin` writes it.

use std::collections::HashSet;

/// The engine's repository.
pub const URL: &str = "https://github.com/ibasho-corp/shuyi-engine";
/// The file that names the patch's commit, there only while the patch is.
pub const REV_FILE: &str = "shuyi-engine.rev";
/// The engine's crates the game uses, with their folders in its repository.
pub const CRATES: [(&str, &str); 8] = [
    ("shuyi", "crates/shuyi"),
    ("shuyi-core", "crates/core"),
    ("shuyi-assets", "crates/assets"),
    ("shuyi-ui", "crates/ui"),
    ("shuyi-platform", "crates/platform"),
    ("shuyi-app", "crates/app"),
    ("shuyi-cli", "crates/cli"),
    ("shuyi-embed", "crates/embed"),
];

/// A released version, `X.Y.Z`.
pub type Version = (u64, u64, u64);

/// What the game builds the engine from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pin {
    /// This version, from crates.io.
    Release(String),
    /// This commit of the engine's `main`.
    Commit {
        /// The commit, 40 hex digits.
        rev: String,
        /// Its workspace's version, which the game's requirement names.
        version: String,
    },
}

impl Pin {
    /// The version the game's requirement names.
    pub fn version(&self) -> &str {
        match self {
            Self::Release(version) | Self::Commit { version, .. } => version,
        }
    }

    /// The pin as git names it in the engine's repository: the release's tag
    /// or the commit.
    pub fn git_ref(&self) -> String {
        match self {
            Self::Release(version) => tag(version),
            Self::Commit { rev, .. } => rev.clone(),
        }
    }

    /// The pin's own name: the version, or the commit.
    pub fn name(&self) -> &str {
        match self {
            Self::Release(name) | Self::Commit { rev: name, .. } => name,
        }
    }
}

/// The engine's tag of a release.
pub fn tag(version: &str) -> String {
    format!("v{version}")
}

/// `text` as a released version. A pre-release (`0.2.0-rc.1`) isn't one.
pub fn parse_version(text: &str) -> Option<Version> {
    let mut parts = text.split('.').map(|part| {
        let digits = !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
        digits.then(|| part.parse::<u64>().ok()).flatten()
    });
    let version = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

/// The commit `text` names: 40 lower-case hex digits.
pub fn parse_rev(text: &str) -> Result<String, String> {
    let rev = text.trim();
    let is_hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
    if rev.len() == 40 && rev.chars().all(is_hex) {
        Ok(rev.to_owned())
    } else {
        Err(format!("expected a 40-character commit id, found `{rev}`"))
    }
}

/// The key a manifest's line sets.
fn key(line: &str) -> &str {
    line.split([' ', '=', '.']).next().unwrap_or("")
}

/// Whether a line sets one of [`CRATES`].
pub fn is_engine_line(line: &str) -> bool {
    CRATES.iter().any(|(name, _)| *name == key(line))
}

/// The text of `field = "…"` in a line, `field` a whole word.
fn field<'a>(line: &'a str, field: &str) -> Option<&'a str> {
    let start = format!("{field} = \"");
    line.match_indices(&start)
        .find(|(at, _)| line[..*at].ends_with([' ', '{', ',']) || *at == 0)
        .and_then(|(at, _)| line[at + start.len()..].split('"').next())
}

/// The lines of a manifest's `[section]`.
fn section<'a>(manifest: &'a str, name: &str) -> impl Iterator<Item = &'a str> {
    let head = format!("[{name}]");
    manifest
        .lines()
        .skip_while(move |line| line.trim_end() != head)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
}

/// The version in a manifest's `[workspace.package]`.
pub fn workspace_version(manifest: &str) -> Option<&str> {
    section(manifest, "workspace.package").find_map(|line| {
        (key(line) == "version")
            .then(|| field(line, "version"))
            .flatten()
    })
}

/// One value for all of [`CRATES`] from `lines`, read by `value`; `what` says
/// what a crate lacks without one. Every problem otherwise.
fn one_for_all<'a>(
    lines: &[&'a str],
    value: impl Fn(&'a str) -> Option<&'a str>,
    what: &str,
) -> Result<&'a str, Vec<String>> {
    let mut problems = Vec::new();
    let mut first: Option<(&str, &str)> = None;
    for (name, _) in CRATES {
        let mut found = lines.iter().filter(|line| key(line) == name);
        let Some(at) = found.next().and_then(|line| value(line)) else {
            problems.push(format!("Cargo.toml: no `{name}` {what}"));
            continue;
        };
        match first {
            None => first = Some((name, at)),
            Some((other, wanted)) if at != wanted => problems.push(format!(
                "Cargo.toml: `{name}` is at {at} and `{other}` at {wanted}: run `cargo xtask engine-pin`"
            )),
            Some(_) => {}
        }
    }
    match first {
        Some((_, at)) if problems.is_empty() => Ok(at),
        _ => Err(problems),
    }
}

/// The pin of a root manifest, or everything wrong with how it names the
/// engine: a crate without an exact version, two versions, a patch that
/// misses a crate or names two commits.
pub fn of_manifest(manifest: &str) -> Result<Pin, Vec<String>> {
    let wanted: Vec<&str> = section(manifest, "workspace.dependencies").collect();
    let exact = |line| {
        field(line, "version")
            .and_then(|v| v.strip_prefix('='))
            .filter(|v| parse_version(v).is_some())
    };
    let version = one_for_all(
        &wanted,
        exact,
        "at an exact version (`version = \"=X.Y.Z\"`)",
    );
    let patch: Vec<&str> = section(manifest, "patch.crates-io")
        .filter(|line| is_engine_line(line))
        .collect();
    if patch.is_empty() {
        return version.map(|v| Pin::Release(v.to_owned()));
    }
    let git = format!("git = \"{URL}\"");
    let rev = one_for_all(
        &patch,
        |line| field(line, "rev").filter(|rev| line.contains(&git) && parse_rev(rev).is_ok()),
        &format!("in `[patch.crates-io]` at a commit of {URL}"),
    );
    match (version, rev) {
        (Ok(version), Ok(rev)) => Ok(Pin::Commit {
            rev: rev.to_owned(),
            version: version.to_owned(),
        }),
        (version, rev) => Err([version.err(), rev.err()]
            .into_iter()
            .flatten()
            .flatten()
            .collect()),
    }
}

/// The released versions in a crate's file of the crates.io index (one JSON
/// object a line), without the yanked and the pre-releases.
fn released(index: &str) -> HashSet<Version> {
    index
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|entry| entry["yanked"] == false)
        .filter_map(|entry| parse_version(entry["vers"].as_str()?))
        .collect()
}

/// The newest version every one of `indexes` has (a release that stopped
/// part way is in some alone).
pub fn newest_release(indexes: &[String]) -> Option<String> {
    let mut all = indexes.iter().map(|index| released(index));
    let first = all.next()?;
    let (major, minor, patch) = all
        .fold(first, |both, next| &both & &next)
        .into_iter()
        .max()?;
    Some(format!("{major}.{minor}.{patch}"))
}

/// The release a move goes to, given the `newest` on crates.io: one newer
/// than the game's, or, for a commit, one that holds it (`holds`).
pub fn next_release(pin: &Pin, newest: &str, holds: bool) -> Option<String> {
    let due = match pin {
        Pin::Release(version) => parse_version(newest) > parse_version(version),
        Pin::Commit { .. } => holds,
    };
    due.then(|| newest.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const REV: &str = "5aa0f666216b05db22b90776a60e608abc3c31ad";

    fn versions(version: &str) -> String {
        let lines = CRATES.map(|(name, _)| {
            format!("{name} = {{ version = \"={version}\", default-features = false }}\n")
        });
        format!(
            "[workspace.package]\nversion = \"0.9.0\"\n\n[workspace.dependencies]\nserde = \"1\"\n{}\n[profile.dev]\ndebug = 1\n",
            lines.concat()
        )
    }

    fn patched(version: &str, rev: &str) -> String {
        let lines =
            CRATES.map(|(name, _)| format!("{name} = {{ git = \"{URL}\", rev = \"{rev}\" }}\n"));
        format!(
            "{}\n[patch.crates-io]\n{}",
            versions(version),
            lines.concat()
        )
    }

    #[test]
    fn a_manifest_names_a_release_or_a_commit() {
        let release = of_manifest(&versions("0.1.0")).unwrap();
        assert_eq!(release, Pin::Release("0.1.0".to_owned()));
        assert_eq!(release.version(), "0.1.0");
        assert_eq!(release.git_ref(), "v0.1.0");
        assert_eq!(release.name(), "0.1.0");
        let commit = of_manifest(&patched("0.1.0", REV)).unwrap();
        assert_eq!(
            commit,
            Pin::Commit {
                rev: REV.to_owned(),
                version: "0.1.0".to_owned()
            }
        );
        assert_eq!(commit.version(), "0.1.0");
        assert_eq!(commit.git_ref(), REV);
        assert_eq!(commit.name(), REV);
        // Another crate's patch doesn't make it a commit.
        let other = format!(
            "{}\n[patch.crates-io]\nserde = {{ path = \"x\" }}\n",
            versions("0.1.0")
        );
        assert_eq!(of_manifest(&other).unwrap(), release);
    }

    #[test]
    fn every_crate_needs_the_one_exact_version() {
        let line = "shuyi-ui = { version = \"=0.1.0\"";
        let two = versions("0.1.0").replace(line, "shuyi-ui = { version = \"=0.2.0\"");
        assert_eq!(
            of_manifest(&two).unwrap_err(),
            [
                "Cargo.toml: `shuyi-ui` is at 0.2.0 and `shuyi` at 0.1.0: run `cargo xtask engine-pin`"
            ]
        );
        for loose in [
            "shuyi-ui = { version = \"0.1.0\"",
            "shuyi-ui = { version = \"=0.1\"",
            "shuyi-ui = { rust-version = \"=0.1.0\"",
            "unrelated = { version = \"=0.1.0\"",
        ] {
            assert_eq!(
                of_manifest(&versions("0.1.0").replace(line, loose)).unwrap_err(),
                ["Cargo.toml: no `shuyi-ui` at an exact version (`version = \"=X.Y.Z\"`)"],
                "{loose}"
            );
        }
        // Only the dependencies count, not a line of another section.
        let elsewhere = versions("0.1.0").replace("[workspace.dependencies]", "[other]");
        assert_eq!(of_manifest(&elsewhere).unwrap_err().len(), CRATES.len());
    }

    #[test]
    fn a_patch_needs_every_crate_at_the_one_commit() {
        let line = format!("shuyi-cli = {{ git = \"{URL}\", rev = \"{REV}\" }}\n");
        let good = patched("0.1.0", REV);
        assert!(good.contains(&line));
        let missing = of_manifest(&good.replace(&line, "")).unwrap_err();
        assert_eq!(missing.len(), 1, "{missing:?}");
        assert!(
            missing[0].contains("no `shuyi-cli` in `[patch.crates-io]`"),
            "{missing:?}"
        );
        let other = line.replace(REV, "0123456789abcdef0123456789abcdef01234567");
        let two = of_manifest(&good.replace(&line, &other)).unwrap_err();
        assert!(two[0].contains("`shuyi-cli` is at 0123456789"), "{two:?}");
        for wrong in [
            line.replace(REV, "main"),
            line.replace(URL, "https://github.com/someone/else"),
        ] {
            assert_eq!(
                of_manifest(&good.replace(&line, &wrong)).unwrap_err(),
                missing
            );
        }
        // What is wrong with both is said at once.
        let both = good.replace(&line, "").replace(
            "shuyi-ui = { version = \"=0.1.0\"",
            "shuyi-ui = { version = \"0.1.0\"",
        );
        assert_eq!(of_manifest(&both).unwrap_err().len(), 2);
    }

    #[test]
    fn the_workspace_s_version_is_its_own_not_a_dependency_s() {
        assert_eq!(workspace_version(&versions("0.1.0")), Some("0.9.0"));
        assert_eq!(
            workspace_version("[workspace.package]\nrust-version = \"1.98\"\n"),
            None
        );
        assert_eq!(workspace_version("[package]\nversion = \"1.0.0\"\n"), None);
    }

    #[test]
    fn a_rev_is_forty_lower_case_hex_digits() {
        assert_eq!(parse_rev(&format!(" {REV}\n")), Ok(REV.to_owned()));
        assert!(parse_rev(&REV[..39]).is_err());
        assert!(parse_rev(&REV.to_uppercase()).is_err());
        assert!(parse_rev(&format!("{}g", &REV[..39])).is_err());
        assert!(parse_rev("").is_err());
    }

    #[test]
    fn a_released_version_is_three_numbers() {
        assert_eq!(parse_version("0.12.3"), Some((0, 12, 3)));
        for not in [
            "0.2.0-rc.1",
            "0.2",
            "0.2.0.1",
            "",
            "a.b.c",
            "0..1",
            "+1.0.0",
        ] {
            assert_eq!(parse_version(not), None, "{not}");
        }
    }

    fn index(versions: &[(&str, bool)]) -> String {
        let line = |(vers, yanked): &(&str, bool)| {
            format!("{{\"name\":\"shuyi\",\"vers\":\"{vers}\",\"yanked\":{yanked}}}")
        };
        versions.iter().map(line).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn the_newest_release_skips_the_yanked_and_the_pre_releases() {
        let full = index(&[
            ("0.9.0", false),
            ("0.10.0", false),
            ("0.11.0", true),
            ("0.12.0-rc.1", false),
        ]);
        // By number, not by letter.
        assert_eq!(
            newest_release(std::slice::from_ref(&full)).as_deref(),
            Some("0.10.0")
        );
        // A release some crates don't have yet isn't out.
        let behind = index(&[("0.9.0", false)]);
        assert_eq!(newest_release(&[full, behind]).as_deref(), Some("0.9.0"));
        assert_eq!(newest_release(&[index(&[("0.1.0", true)])]), None);
        assert_eq!(newest_release(&[]), None);
    }

    #[test]
    fn a_move_goes_to_a_newer_release_or_one_that_holds_the_commit() {
        let release = Pin::Release("0.9.0".to_owned());
        assert_eq!(
            next_release(&release, "0.10.0", false).as_deref(),
            Some("0.10.0")
        );
        assert_eq!(next_release(&release, "0.9.0", true), None);
        assert_eq!(next_release(&release, "0.8.9", true), None);
        // A commit's version says nothing: the engine changes it only as it
        // releases.
        let commit = Pin::Commit {
            rev: REV.to_owned(),
            version: "0.10.0".to_owned(),
        };
        assert_eq!(
            next_release(&commit, "0.10.0", true).as_deref(),
            Some("0.10.0")
        );
        assert_eq!(next_release(&commit, "0.10.0", false), None);
    }
}
