use std::path::PathBuf;

use super::*;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo().join(path)).unwrap()
}

fn classified(paths: &[&str]) -> Classified {
    let script = classifier(&read(".github/workflows/changes.yml")).unwrap();
    let paths: Vec<String> = paths.iter().map(|p| (*p).to_owned()).collect();
    classify(&script, &paths).unwrap()
}

/// The gates that would run for `classified`, by name.
fn running_for(classified: &Classified, fast: bool) -> Vec<&'static str> {
    GATES
        .iter()
        .filter(|g| plan(g, classified, fast) == Plan::Run)
        .map(|g| g.name)
        .collect()
}

fn running(paths: &[&str], fast: bool) -> Vec<&'static str> {
    running_for(&classified(paths), fast)
}

/// The gates every pull request runs, whatever it changes.
const ALWAYS: [&str; 7] = [
    "typos",
    "ticket-lint",
    "id-check",
    "check-mentions",
    "skill loaders",
    "tickets' checks",
    "shuyi-checks",
];

#[test]
fn a_tickets_only_diff_runs_only_what_ci_runs_for_it() {
    let paths = [
        "tickets/open/0145-a.md",
        "tickets/done/0144-b.md",
        "docs/no-such-page.md",
    ];
    assert_eq!(running(&paths, false), ALWAYS);
    assert_eq!(
        running(&paths, true),
        [
            "typos",
            "ticket-lint",
            "id-check",
            "check-mentions",
            "push-guard"
        ]
    );
}

#[test]
fn a_code_diff_runs_every_gate_but_the_doc_tests() {
    let gates = running(&["crates/core/src/lib.rs"], false);
    let expected: Vec<&str> = GATES
        .iter()
        .filter(|g| g.ci_only.is_none() && !g.push_only && g.name != "doc-tests")
        .map(|g| g.name)
        .collect();
    assert_eq!(gates, expected);
    assert!(gates.contains(&"clippy") && gates.contains(&"test"));
}

#[test]
fn full_runs_every_gate_as_ci_on_a_code_change() {
    let docs = classified(&["tickets/open/0145-a.md", "tickets/README.md"]);
    assert_eq!(docs.doc_crates, ["xtask"]);
    let full = docs.full();
    assert_eq!(full.flags.keys().collect::<Vec<_>>(), ["code", "workflows"]);
    assert!(full.flags.values().all(|set| *set), "{full:?}");
    assert_eq!(full.doc_crates, Vec::<String>::new());
    assert_eq!(
        running_for(&full, false),
        running(&["crates/core/src/lib.rs"], false)
    );
}

#[test]
fn a_markdown_file_a_crate_reads_runs_its_tests_alone() {
    // Built, so the test that every Markdown file a crate reads is in
    // changes.yml doesn't count it as read by xtask.
    let audio = concat!("docs/design/audio", ".md");
    let docs = classified(&["tickets/README.md", audio]);
    assert_eq!(docs.doc_crates, ["trpg-content", "xtask"]);
    let gates = running_for(&docs, false);
    assert!(gates.contains(&"doc-tests"), "{gates:?}");
    assert!(!gates.contains(&"test"), "{gates:?}");
    let words = Words::new("", "", &docs.doc_crates);
    let doc_tests = GATES.iter().find(|g| g.name == "doc-tests").unwrap();
    let command = parse_step(doc_tests.steps[0], &words);
    assert_eq!(
        command.words,
        [
            "cargo",
            "test",
            "--locked",
            "-p",
            "trpg-content",
            "-p",
            "xtask"
        ]
    );
}

#[test]
fn fast_runs_the_six_gates_of_the_pre_push_hook() {
    let six = [
        "fmt",
        "typos",
        "ticket-lint",
        "id-check",
        "check-mentions",
        "push-guard",
    ];
    let fast: Vec<&str> = GATES.iter().filter(|g| g.fast).map(|g| g.name).collect();
    assert_eq!(fast, six);
    assert_eq!(running(&["crates/core/src/lib.rs"], true), six);
    // The hook's id-check is HEAD's local mode, on the branch's own PR
    // (ticket 1506).
    let id_check = GATES.iter().find(|g| g.name == "id-check").unwrap();
    let words = Words::new("t1506-x", "", &[]);
    assert_eq!(
        parse_step(id_check.steps[0], &words).words,
        [
            "cargo",
            "xtask",
            "id-check",
            "--main",
            "origin/main",
            "--local",
            "--pr-branch",
            "t1506-x"
        ]
    );
    assert!(id_check.hint.unwrap().contains("cargo xtask next-id"));
    // The push guard is the hook's alone: a full run may build on the
    // local engine checkout.
    assert!(!running(&["crates/core/src/lib.rs"], false).contains(&"push-guard"));
    let hook = read("scripts/git-hooks/pre-push");
    assert!(hook.contains("cargo xtask gates --fast"), "{hook}");
}

#[test]
fn the_tests_run_hermetic() {
    for name in ["test", "doc-tests"] {
        let gate = GATES.iter().find(|g| g.name == name).unwrap();
        assert!(gate.hermetic, "{name}");
        assert_eq!(parse_step(gate.steps[0], &Words::default()).env[0].1, "150");
    }
    assert!(!GATES.iter().find(|g| g.name == "clippy").unwrap().hermetic);
    let (set, unset) = hermetic_env(Path::new("/r"));
    assert_eq!(set.len(), 1);
    assert_eq!(set[0].0, "GH_CONFIG_DIR");
    assert!(
        set[0]
            .1
            .replace('\\', "/")
            .ends_with("/r/target/gates/gh-empty"),
        "{set:?}"
    );
    assert!(unset.contains(&"GH_TOKEN") && unset.contains(&"GITHUB_TOKEN"));
}

/// `play.ron`'s scenarios run in the shuyi-checks gate and in its CI job,
/// whose step keeps the found value and the frame out of the public log
/// (ticket 1493, ADR-0117).
#[test]
fn the_shuyi_checks_gate_and_job_play_the_scenarios() {
    let gate = GATES.iter().find(|g| g.name == "shuyi-checks").unwrap();
    assert!(
        gate.steps.contains(&"cargo shuyi verify"),
        "{:?}",
        gate.steps
    );
    let ci = read(".github/workflows/ci.yml");
    let yaml: Value = serde_norway::from_str(&ci).unwrap();
    let steps = yaml["jobs"]["shuyi-checks"]["steps"].as_sequence().unwrap();
    let verify = steps
        .iter()
        .filter_map(|step| step["run"].as_str())
        .find(|run| run.contains("cargo shuyi verify"))
        .expect("a shuyi-checks step runs `cargo shuyi verify`");
    assert!(verify.contains("> \"$RUNNER_TEMP/verify.txt\""), "{verify}");
}

/// CI's `test` job runs with the same empty login as the local gate.
#[test]
fn cis_test_jobs_run_without_a_gh_login() {
    let ci = read(".github/workflows/ci.yml");
    let yaml: Value = serde_norway::from_str(&ci).unwrap();
    for job in ["test", "doc-tests"] {
        let env = &yaml["jobs"][job]["env"];
        assert_eq!(env["GH_TOKEN"].as_str(), Some(""), "{job}");
        assert_eq!(
            env["GH_CONFIG_DIR"].as_str(),
            Some(format!("${{{{ github.workspace }}}}/{EMPTY_GH_CONFIG}").as_str()),
            "{job}"
        );
    }
}

#[test]
fn the_classifier_reads_each_output() {
    let docs = classified(&["docs/x.md", "AGENTS.md", ".claude/skills/a/SKILL.md"]);
    assert_eq!(docs.flags.values().filter(|v| **v).count(), 0, "{docs:?}");
    assert_eq!(docs.doc_crates, Vec::<String>::new());
    let code = classified(&["crates/core/src/lib.rs"]);
    assert_eq!((code.flags["code"], code.flags["workflows"]), (true, false));
    let light = classified(&[".github/workflows/release.yml"]);
    assert_eq!(
        (light.flags["code"], light.flags["workflows"]),
        (false, true)
    );
    assert_eq!(light.doc_crates, ["xtask"]);
    let hook = classified(&["scripts/git-hooks/pre-push"]);
    assert!(hook.flags["code"]);
}

#[test]
fn the_first_arm_a_path_matches_decides_each_block() {
    let script = "code=false
narrow=false
my_flag=false
echo x=false
list=\"\"
while read path; do
  case \"$path\" in
    lib/a*|x.toml) narrow=true ;;
  esac
  case \"$path\" in
    lib/*) code=true; my_flag=true ;;
    read.md) echo read; doc_crates=\"$doc_crates one two\" ;;
    *.md|docs/*) echo docs; xcode=true ;;
    *) code=true ;;
  esac
done
";
    let classify = |paths: &[&str]| {
        let paths: Vec<String> = paths.iter().map(|p| (*p).to_owned()).collect();
        let found = classify(script, &paths).unwrap();
        (found.flags["code"], found.flags["narrow"], found.doc_crates)
    };
    assert_eq!(classify(&["docs/a.md", "b.md"]), (false, false, vec![]));
    assert_eq!(classify(&["lib/a.md"]), (true, true, vec![]));
    assert_eq!(classify(&["x.toml"]), (true, true, vec![]));
    assert_eq!(classify(&["lib/b.rs"]), (true, false, vec![]));
    assert_eq!(
        classify(&["read.md", "read.md"]),
        (false, false, vec!["one".to_owned(), "two".to_owned()])
    );
    let flags = super::classify(script, &["lib/b.rs".to_owned()])
        .unwrap()
        .flags;
    assert_eq!(
        flags.into_iter().collect::<Vec<_>>(),
        [
            ("code".to_owned(), true),
            ("my_flag".to_owned(), true),
            ("narrow".to_owned(), false)
        ]
    );
    assert!(super::classify("echo no case", &[]).is_err());
    assert!(super::classify("case \"$path\" in\n*) x ;;\nesac", &[]).is_err());
}

#[test]
fn an_arm_sets_an_output_only_by_its_own_name() {
    assert!(sets("echo x; code=true; y=1", "code"));
    assert!(sets("code=true", "code"));
    assert!(!sets("xcode=true", "code"));
    assert!(!sets("code=truex", "code"));
    assert_eq!(appends("doc_crates=\"$doc_crates a\""), ["a"]);
    assert_eq!(appends("other=\"$other a\""), Vec::<String>::new());
}

#[test]
fn a_case_pattern_matches_as_the_shell_does() {
    assert!(case_match("crates/*", "crates/a/b.rs"));
    assert!(case_match("*.md", "docs/a.md"));
    assert!(case_match("Cargo.toml", "Cargo.toml"));
    assert!(!case_match("Cargo.toml", "crates/a/Cargo.toml"));
    assert!(!case_match("*.md", "docs/a.mdx"));
    assert!(case_match("a?c", "abc"));
    assert!(!case_match("a?c", "ac"));
    assert!(case_match("*", ""));
    assert!(case_match("a*b*c", "axxbyyc"));
    assert!(!case_match("a*b*c", "axxbyy"));
}

#[test]
fn a_filter_applies_as_its_jobs_if_reads() {
    let with = |code: bool, workflows: bool, doc_crates: &[&str]| Classified {
        flags: [("code", code), ("workflows", workflows)]
            .map(|(name, set)| (name.to_owned(), set))
            .into(),
        doc_crates: doc_crates.iter().map(|c| (*c).to_owned()).collect(),
    };
    let either = Filter::Either("code", "workflows");
    assert!(either.applies(&with(false, true, &[])).is_ok());
    assert!(either.applies(&with(true, false, &[])).is_ok());
    assert!(either.applies(&with(false, false, &[])).is_err());
    assert!(CODE.applies(&with(false, true, &[])).is_err());
    assert!(
        Filter::DocCrates
            .applies(&with(false, false, &["a"]))
            .is_ok()
    );
    assert!(
        Filter::DocCrates
            .applies(&with(true, false, &["a"]))
            .is_err()
    );
    assert!(Filter::DocCrates.applies(&with(false, false, &[])).is_err());
    assert_eq!(either.outputs(), ["code", "workflows"]);
    assert_eq!(Filter::Either("b", "a").outputs(), ["a", "b"]);
    assert_eq!(Filter::DocCrates.outputs(), ["code", "doc_crates"]);
}

/// What is wrong between `gates` and the workflows `texts` (name, text):
/// a job that is no gate, a gate whose filter isn't its job's, a gate whose
/// job is missing.
fn drift(texts: &[(&str, String)], gates: &[Gate]) -> Vec<String> {
    let outputs = classified(&[]);
    let mut errors = Vec::new();
    let mut all = BTreeMap::new();
    for (file, text) in texts {
        let jobs = workflow_jobs(text).unwrap_or_else(|e| panic!("{file}: {e}"));
        for (job, read) in &jobs {
            for output in read {
                if !outputs.flags.contains_key(output) && output != "doc_crates" {
                    errors.push(format!(
                        "{file}: job `{job}` reads `{output}`, no output of changes.yml"
                    ));
                }
            }
            if NOT_GATES.contains(&job.as_str()) {
                continue;
            }
            let mine: Vec<&Gate> = gates
                .iter()
                .filter(|g| g.workflow == *file && g.job == job)
                .collect();
            if mine.is_empty() {
                errors.push(format!(
                    "{file}: job `{job}` is in no gate of gates.rs (a gate, or CI-only with its reason)"
                ));
            }
            for gate in mine {
                if gate.filter.outputs() != *read {
                    errors.push(format!(
                        "gate `{}`: filter {:?}, but its job `{job}` reads {read:?}",
                        gate.name, gate.filter
                    ));
                }
            }
        }
        all.insert(*file, jobs);
    }
    for gate in gates {
        if !all
            .get(gate.workflow)
            .is_some_and(|jobs| jobs.contains_key(gate.job))
        {
            errors.push(format!(
                "gate `{}` names job `{}`, not in {}",
                gate.name, gate.job, gate.workflow
            ));
        }
    }
    errors
}

fn gate_workflows() -> Vec<(&'static str, String)> {
    GATE_WORKFLOWS
        .iter()
        .map(|file| (*file, read(&format!(".github/workflows/{file}"))))
        .collect()
}

/// Every job of the gate workflows is a gate, CI-only with its reason, or
/// one of the checks that are none; each gate's filter is its job's.
#[test]
fn every_ci_job_is_a_gate_with_its_filter() {
    let errors = drift(&gate_workflows(), GATES);
    assert_eq!(errors, Vec::<String>::new());
    for gate in GATES {
        assert_eq!(
            gate.ci_only.is_some(),
            gate.steps.is_empty(),
            "{}: steps or ci_only",
            gate.name
        );
        assert!(GATE_WORKFLOWS.contains(&gate.workflow), "{}", gate.name);
    }
}

/// A job added to a copy of `ci.yml` fails until it is a gate.
#[test]
fn a_new_job_in_ci_yml_fails_until_it_is_a_gate() {
    let mut texts = gate_workflows();
    let ci = &mut texts.iter_mut().find(|(f, _)| *f == "ci.yml").unwrap().1;
    if !ci.ends_with('\n') {
        ci.push('\n');
    }
    ci.push_str(
        "\n  shiny:\n    needs: changes\n    if: needs.changes.outputs.code == 'true'\n    runs-on: ubuntu-latest\n    steps:\n      - run: true\n",
    );
    let errors = drift(&texts, GATES);
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert!(errors[0].contains("`shiny` is in no gate"), "{errors:#?}");
    let mut gates = GATES.to_vec();
    gates.push(gate("shiny", "shiny", CODE).ci_only("a reason"));
    assert_eq!(drift(&texts, &gates), Vec::<String>::new());
    let last = gates.len() - 1;
    gates[last] = gate("shiny", "shiny", Filter::Always).ci_only("a reason");
    assert_eq!(drift(&texts, &gates).len(), 1);
    gates[last] = gate("shiny", "gone", CODE).ci_only("a reason");
    assert_eq!(drift(&texts, &gates).len(), 2);
}

#[test]
fn a_jobs_if_names_each_output_it_reads() {
    let jobs = workflow_jobs(
        "jobs:\n  a:\n    if: needs.changes.outputs.code == 'true' || needs.changes.outputs.workflows == 'true'\n  b:\n    runs-on: x\n",
    )
    .unwrap();
    assert_eq!(jobs["a"], ["code", "workflows"]);
    assert_eq!(jobs["b"], Vec::<String>::new());
    assert!(workflow_jobs("name: x\n").is_err());
}

/// Every workflow a pull request runs is a gate workflow, or CI's alone
/// with why: a new one fails here.
#[test]
fn every_pull_request_workflow_is_a_gate_workflow_or_ci_only() {
    let mut unnamed = Vec::new();
    for entry in std::fs::read_dir(repo().join(".github/workflows")).unwrap() {
        let file = entry.unwrap().file_name().to_string_lossy().into_owned();
        let yaml: Value =
            serde_norway::from_str(&read(&format!(".github/workflows/{file}"))).unwrap();
        let on_pull_requests = yaml["on"]
            .as_mapping()
            .is_some_and(|on| on.contains_key("pull_request"));
        let named = GATE_WORKFLOWS.contains(&file.as_str())
            || CI_ONLY_WORKFLOWS.iter().any(|(f, _)| *f == file);
        if on_pull_requests && !named {
            unnamed.push(file);
        }
    }
    assert_eq!(unnamed, Vec::<String>::new());
    assert!(CI_ONLY_WORKFLOWS.iter().any(|(f, _)| *f == "mutants.yml"));
}

#[test]
fn a_step_parses_its_variables_quotes_and_placeholders() {
    let words = Words::new("t0145-x", "[0145] A `@x` title", &[]);
    let step = parse_step(
        "RUSTDOCFLAGS=\"-D warnings\" cargo build --dir t {pr-branch} {subject}",
        &words,
    );
    assert_eq!(
        step.env,
        [("RUSTDOCFLAGS".to_owned(), "-D warnings".to_owned())]
    );
    assert_eq!(
        step.words,
        [
            "cargo",
            "build",
            "--dir",
            "t",
            "--pr-branch",
            "t0145-x",
            "[0145] A `@x` title"
        ]
    );
    // An `=` after the program is an argument, and a lowercase name too.
    let args = parse_step("a=b cargo X=y", &words);
    assert_eq!(args.env, Vec::<(String, String)>::new());
    assert_eq!(args.words, ["a=b", "cargo", "X=y"]);
}

#[test]
fn only_a_named_branch_is_given_to_the_ticket_lint() {
    assert_eq!(
        Words::new("t0145-x", "", &[]).pr_branch,
        ["--pr-branch", "t0145-x"]
    );
    assert_eq!(Words::new("", "", &[]).pr_branch, Vec::<String>::new());
    assert_eq!(Words::new("", "s", &[]).subject, ["s"]);
}

#[test]
fn the_options_parse_and_name_their_command() {
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let options = Options::parse(&args(&["--full", "--list", "--base", "x", "--fast"])).unwrap();
    assert_eq!(
        options,
        Options {
            base: Some("x".into()),
            fast: true,
            full: true,
            list: true
        }
    );
    assert_eq!(options.command(), "cargo xtask gates --fast --full --list");
    assert_eq!(Options::default().command(), "cargo xtask gates");
    assert_eq!(Options::parse(&args(&["--base"])), None);
    assert_eq!(Options::parse(&args(&["--quick"])), None);
}

#[test]
fn the_summary_ends_naming_head_and_lists_each_result() {
    let header = Header {
        command: "cargo xtask gates",
        head: "abc123",
        base: "origin/main",
        merge_base: "def456",
        changed: 2,
        dirty: false,
        list: false,
    };
    let rows = [
        (
            &GATES[0],
            Plan::Run,
            Some(Outcome::Passed(Duration::from_secs(3))),
        ),
        (
            &GATES[1],
            Plan::Run,
            Some(Outcome::Failed(
                Duration::from_secs(1),
                "`typos` (exit code: 2)".into(),
            )),
        ),
        (&GATES[2], Plan::Run, Some(Outcome::NotRun)),
        (&GATES[4], Plan::NotNeeded("why".into()), None),
        (&GATES[6], Plan::CiOnly("needs Valgrind"), None),
        (&GATES[7], Plan::Run, None),
    ];
    let text = summary(&header, &rows);
    assert!(text.starts_with("**Local gates** (`cargo xtask gates`): 2 changed file(s) against `origin/main` (`def456`)."), "{text}");
    assert!(text.contains("| fmt | `fmt` | passed (3 s) |"), "{text}");
    assert!(
        text.contains("| typos | `typos` | **failed** (1 s): `typos` (exit code: 2) |"),
        "{text}"
    );
    assert!(
        text.contains("| ticket-lint | `tickets` | not run: an earlier gate failed |"),
        "{text}"
    );
    assert!(
        text.contains("| check-mentions | `tickets` | not needed: why |"),
        "{text}"
    );
    assert!(
        text.contains("| tickets' checks | `tickets` | would run |"),
        "{text}"
    );
    assert!(
        text.ends_with(
            "CI only (`cargo xtask gates --list` gives each reason): skill loaders, codeql.yml, demo.yml, mutants.yml, playtest.yml.\n\nAt `HEAD` = `abc123`.\n"
        ),
        "{text}"
    );
    assert!(!text.contains("needs Valgrind"), "{text}");
    let listed = summary(
        &Header {
            list: true,
            dirty: true,
            ..header
        },
        &rows,
    );
    assert!(
        listed.contains("| skill loaders | `tickets` | CI only: needs Valgrind |"),
        "{listed}"
    );
    assert!(!listed.contains("gives each reason"), "{listed}");
    assert!(
        listed.contains("- `mutants.yml`: cargo mutants on the diff"),
        "{listed}"
    );
    assert!(
        listed.ends_with("At `HEAD` = `abc123`.\nThe working tree differs from `HEAD`: its uncommitted changes are in the diff.\n"),
        "{listed}"
    );
}

#[test]
fn git_s_lines_drop_the_empty_ones() {
    assert_eq!(lines("a\n\nb\n"), ["a", "b"]);
}

mod push_guard {
    use std::collections::BTreeMap;

    use super::super::push_guard::{Pr, Prs, Verdict, decide, parse_pr};
    use crate::engine::{CRATES, PATCH_FILE};

    /// `gh`'s answers by branch; a branch missing has no PR; `None` is
    /// `gh` failing (no `gh`, no network).
    struct Answers(Option<BTreeMap<&'static str, Pr>>);

    impl Prs for Answers {
        fn pr(&self, branch: &str) -> Result<Option<Pr>, String> {
            let answers = self.0.as_ref().ok_or("gh did not run: not found")?;
            Ok(answers.get(branch).cloned())
        }
    }

    fn pr(number: u64, state: &str, base: &str) -> Pr {
        Pr {
            number,
            state: state.to_owned(),
            merged_at: (state == "MERGED").then(|| "2026-11-27T10:00:00Z".to_owned()),
            base: base.to_owned(),
        }
    }

    fn answers(prs: &[(&'static str, Pr)]) -> Answers {
        Answers(Some(prs.iter().cloned().collect()))
    }

    /// A lock whose first engine crate comes from `source` (`None`: a path).
    fn lock(source: Option<&str>) -> String {
        let name = CRATES[0].0;
        let source = source.map_or_else(String::new, |s| format!("source = \"{s}\"\n"));
        format!("version = 4\n\n[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\n{source}")
    }

    const PINNED: Option<&str> =
        Some("git+https://github.com/ibasho-corp/shuyi-engine?rev=abc#abc");

    #[test]
    fn a_push_to_a_merged_pr_s_branch_is_refused_naming_the_pr() {
        let prs = answers(&[("t1358-x", pr(841, "MERGED", "t1357-y"))]);
        let verdict = decide(&prs, Some("t1358-x"), false, &lock(PINNED));
        assert_eq!(verdict.refusals.len(), 1, "{verdict:?}");
        assert!(verdict.refusals[0].contains("PR #841"), "{verdict:?}");
        assert!(verdict.warnings.is_empty(), "{verdict:?}");
    }

    #[test]
    fn a_stacked_pr_whose_base_merged_is_told_to_retarget() {
        let prs = answers(&[
            ("top", pr(841, "OPEN", "bottom")),
            ("bottom", pr(840, "MERGED", "main")),
        ]);
        let verdict = decide(&prs, Some("top"), false, &lock(PINNED));
        assert!(verdict.refusals.is_empty(), "{verdict:?}");
        assert_eq!(verdict.warnings.len(), 1, "{verdict:?}");
        let warning = &verdict.warnings[0];
        assert!(
            warning.contains("#840") && warning.contains("retarget #841 to `main`"),
            "{warning}"
        );
    }

    #[test]
    fn an_open_pr_and_a_branch_without_one_pass_quietly() {
        let prs = answers(&[
            ("top", pr(2, "OPEN", "bottom")),
            ("bottom", pr(1, "OPEN", "main")),
            ("alone", pr(3, "OPEN", "main")),
            ("given-up", pr(4, "CLOSED", "main")),
        ]);
        for branch in ["top", "alone", "given-up", "new", "main"] {
            assert_eq!(
                decide(&prs, Some(branch), false, &lock(PINNED)),
                Verdict::default(),
                "{branch}"
            );
        }
        assert_eq!(decide(&prs, None, false, &lock(PINNED)), Verdict::default());
    }

    #[test]
    fn an_active_engine_patch_is_refused() {
        let verdict = decide(&answers(&[]), Some("x"), true, &lock(None));
        assert_eq!(verdict.refusals.len(), 1, "{verdict:?}");
        assert!(verdict.refusals[0].contains(PATCH_FILE), "{verdict:?}");
        assert!(
            verdict.refusals[0].contains("cargo xtask engine --off"),
            "{verdict:?}"
        );
    }

    #[test]
    fn a_lock_naming_the_local_checkout_is_refused() {
        let verdict = decide(&answers(&[]), Some("x"), false, &lock(None));
        assert_eq!(verdict.refusals.len(), 1, "{verdict:?}");
        assert!(verdict.refusals[0].starts_with("Cargo.lock"), "{verdict:?}");
    }

    #[test]
    fn without_gh_it_warns_once_and_passes() {
        let verdict = decide(&Answers(None), Some("x"), false, &lock(PINNED));
        assert!(verdict.refusals.is_empty(), "{verdict:?}");
        assert_eq!(verdict.warnings.len(), 1, "{verdict:?}");
        assert!(verdict.warnings[0].contains("not checked"), "{verdict:?}");
        // The patch is read from disk: it is refused even offline.
        assert_eq!(
            decide(&Answers(None), Some("x"), true, "").refusals.len(),
            1
        );
    }

    #[test]
    fn gh_s_answer_parses() {
        let json = r#"{"baseRefName":"main","mergedAt":"2026-11-27T10:00:00Z","number":841,"state":"MERGED"}"#;
        assert_eq!(parse_pr(json), Ok(pr(841, "MERGED", "main")));
        let open = r#"{"baseRefName":"t1","mergedAt":null,"number":7,"state":"OPEN"}"#;
        assert_eq!(parse_pr(open), Ok(pr(7, "OPEN", "t1")));
        assert!(parse_pr(r#"{"state":"OPEN"}"#).is_err());
    }
}

/// Ticket 1464: `changes.yml`'s classifier, run whole on scratch
/// repositories, counts a pins-only change as docs when the effective pin's
/// tree stays (private-land.yml's fold) and as code when it changes.
mod pin_fold {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    use super::{classifier, read, repo};

    /// A scratch folder that is deleted when the test ends.
    pub(super) struct Scratch(pub(super) PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    pub(super) fn slashes(path: &Path) -> String {
        path.to_string_lossy().replace('\\', "/")
    }

    /// `git <args>` in `dir`, as a test user; its output.
    pub(super) fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "init.defaultBranch=main",
            ])
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    /// Writes each `(path, text)` in `dir` (an empty text deletes it) and
    /// commits them; the new commit.
    pub(super) fn commit(dir: &Path, files: &[(&str, &str)]) -> String {
        for (path, text) in files {
            let path = dir.join(path);
            if text.is_empty() {
                std::fs::remove_file(path).unwrap();
            } else {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text).unwrap();
            }
        }
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-qm", "c"]);
        git(dir, &["rev-parse", "HEAD"])
    }

    /// Runs the classifier as on a pull request whose base is `HEAD^1` in
    /// `game`, with `private` as the private repository; its `code` output
    /// and the line that compared the effective pins' trees.
    fn code(scratch: &Path, game: &Path, private: &Path, run: &str) -> (String, String) {
        let temp = scratch.join(format!("runner-{run}"));
        std::fs::create_dir_all(&temp).unwrap();
        let output = temp.join("output");
        let script = classifier(&read(".github/workflows/changes.yml")).unwrap();
        let out = crate::assets_pin::bash()
            .args(["-c", &script])
            .current_dir(game)
            .env("EVENT_NAME", "pull_request")
            .env("KEY", "")
            .env("GH_TOKEN", "")
            .env("RUNNER_TEMP", slashes(&temp))
            .env("GITHUB_OUTPUT", slashes(&output))
            .env("PRIVATE_REPO_URL", slashes(private))
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let log = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{log}");
        let outputs = std::fs::read_to_string(output).unwrap();
        let code = outputs
            .lines()
            .find_map(|line| line.strip_prefix("code="))
            .unwrap_or_else(|| panic!("no code= in {outputs}\n{log}"))
            .to_owned();
        let compared = log
            .lines()
            .find(|line| line.starts_with("Effective pin "))
            .unwrap_or_else(|| panic!("the trees weren't compared:\n{log}"))
            .to_owned();
        (code, compared)
    }

    #[test]
    fn a_fold_that_keeps_the_tree_is_docs_and_another_tree_is_code() {
        let dir = std::env::temp_dir().join(format!("xtask-pin-fold-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let scratch = Scratch(dir);

        // The private repository: a base, a change's branch from it, and the
        // main that landed it with a merge commit, as private-land.yml does.
        let private = scratch.0.join("private");
        std::fs::create_dir_all(&private).unwrap();
        git(&private, &["init", "-q"]);
        git(&private, &["config", "uploadpack.allowFilter", "true"]);
        git(
            &private,
            &["config", "uploadpack.allowAnySHA1InWant", "true"],
        );
        let base = commit(&private, &[("content/a.ron", "a\n")]);
        git(&private, &["switch", "-q", "-c", "t1-change"]);
        let pin = commit(&private, &[("content/b.ron", "b\n")]);
        git(&private, &["switch", "-q", "main"]);
        git(
            &private,
            &["merge", "-q", "--no-ff", "--no-edit", "t1-change"],
        );
        let landed = git(&private, &["rev-parse", "HEAD"]);
        let other = commit(&private, &[("content/c.ron", "c\n")]);

        // The game: a merged change with its pin file, then the fold.
        let game = scratch.0.join("game");
        std::fs::create_dir_all(&game).unwrap();
        git(&game, &["init", "-q"]);
        let pin_file = "assets-private.d/t1-change.rev";
        commit(
            &game,
            &[
                ("assets-private.rev", &format!("{base}\n")),
                (pin_file, &format!("{pin}\n")),
            ],
        );
        commit(
            &game,
            &[
                ("assets-private.rev", &format!("{landed}\n")),
                (pin_file, ""),
            ],
        );
        // The step runs the scripts from the game's checkout, uncommitted.
        std::fs::write(game.join(".git/info/exclude"), ".github/\n").unwrap();
        let actions = game.join(".github/actions/private-assets");
        std::fs::create_dir_all(&actions).unwrap();
        for script in ["resolve.sh", "same-tree.sh"] {
            let from = repo().join(".github/actions/private-assets").join(script);
            std::fs::copy(from, actions.join(script)).unwrap();
        }
        let (fold, compared) = code(&scratch.0, &game, &private, "fold");
        assert_eq!(fold, "false", "{compared}");
        assert!(
            compared.contains(&pin) && compared.contains(&landed),
            "{compared}"
        );

        // A fold to a main that holds more than the pin is a real change.
        git(&game, &["reset", "-q", "--hard", "HEAD^"]);
        commit(
            &game,
            &[
                ("assets-private.rev", &format!("{other}\n")),
                (pin_file, ""),
            ],
        );
        let (moved, compared) = code(&scratch.0, &game, &private, "other");
        assert_eq!(moved, "true", "{compared}");
        assert!(compared.contains(&other), "{compared}");
    }
}

/// Ticket 1505: on a push to a pull request (`synchronize`) whose previous
/// head had a green run, `changes.yml`'s classifier judges the push alone
/// when it is docs-only, and the whole pull request otherwise. Run whole on
/// a scratch repository, with GitHub's API answered by a `gh` function.
mod since_green {
    use std::path::Path;
    use std::process::Stdio;

    use super::pin_fold::{Scratch, commit, git, slashes};
    use super::{classifier, read};

    /// Answers the classifier's `gh api` calls: the comparison from git,
    /// the rest from `STUB_SUITE` (the green ci-result's suite), `STUB_RUNS`
    /// (its runs: `<id> <conclusion> <name>` lines) and `STUB_BASE` (the
    /// base its detect job recorded).
    const GH: &str = r#"gh() {
  local url="" arg range
  for arg in "$@"; do
    case "$arg" in repos/*) url=$arg ;; esac
  done
  case "$url" in
    */compare/*)
      range=${url##*/compare/}
      if git merge-base --is-ancestor "${range%...*}" "${range#*...}"; then echo ahead; else echo diverged; fi ;;
    */commits/*/check-runs*) echo "$STUB_SUITE" ;;
    */check-suites/*) printf '%s\n' "$STUB_RUNS" ;;
    */annotations) echo "$STUB_BASE" ;;
    *) return 1 ;;
  esac
}
"#;

    const RUNS: &str = "11 success ci-result\n12 success changes / detect\n13 skipped doc-tests";

    /// A pull request's run: its merge commit, the event's fields and the
    /// API's answers.
    struct Run<'a> {
        merge: &'a str,
        action: &'a str,
        before: &'a str,
        draft: bool,
        suite: &'a str,
        runs: &'a str,
        base: &'a str,
    }

    /// Runs the classifier on `run`'s merge commit in `game`; its outputs
    /// and its log.
    fn classify(scratch: &Path, game: &Path, name: &str, run: &Run) -> (String, String) {
        git(game, &["checkout", "-q", "--detach", run.merge]);
        let temp = scratch.join(format!("runner-{name}"));
        std::fs::create_dir_all(&temp).unwrap();
        let output = temp.join("output");
        let script = classifier(&read(".github/workflows/changes.yml")).unwrap();
        // A file, not `-c`: Windows' command line mangles the stub's quotes.
        let file = temp.join("classify.sh");
        std::fs::write(&file, format!("{GH}{script}")).unwrap();
        let out = crate::assets_pin::bash()
            .arg(slashes(&file))
            .current_dir(game)
            .env("EVENT_NAME", "pull_request")
            .env("ACTION", run.action)
            .env("BEFORE", run.before)
            .env("REPO", "owner/game")
            .env("DRAFT", if run.draft { "true" } else { "false" })
            .env("SHA", run.merge)
            .env("KEY", "")
            .env("GH_TOKEN", "")
            .env("STUB_SUITE", run.suite)
            .env("STUB_RUNS", run.runs)
            .env("STUB_BASE", run.base)
            .env("RUNNER_TEMP", slashes(&temp))
            .env("GITHUB_OUTPUT", slashes(&output))
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let log = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{name}: {log}");
        (std::fs::read_to_string(output).unwrap(), log)
    }

    /// `git merge` of `theirs` into `ours`, as GitHub's merge commit of a
    /// pull request: `HEAD^1` the base, `HEAD^2` the head.
    fn merge(game: &Path, ours: &str, theirs: &str) -> String {
        git(game, &["checkout", "-q", "--detach", ours]);
        git(game, &["merge", "-q", "--no-ff", "--no-edit", theirs]);
        git(game, &["rev-parse", "HEAD"])
    }

    /// A scratch repository: `main`, a pull request with code whose head
    /// `green` passed, and the heads and bases the cases merge.
    struct Fixture {
        scratch: Scratch,
        game: std::path::PathBuf,
        main: String,
        green: String,
        docs: String,
        code: String,
        forced: String,
        main_code: String,
        main_docs: String,
    }

    impl Fixture {
        fn new(test: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("xtask-since-green-{test}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let scratch = Scratch(dir);
            let game = scratch.0.join("game");
            std::fs::create_dir_all(&game).unwrap();
            git(&game, &["init", "-q"]);
            let main = commit(&game, &[("src/a.rs", "a\n"), ("README.md", "r\n")]);
            git(&game, &["switch", "-q", "-c", "pr"]);
            let green = commit(&game, &[("src/a.rs", "a2\n")]);
            let docs = commit(
                &game,
                &[("tickets/1.md", "t\n"), ("tickets/README.md", "n\n")],
            );
            git(&game, &["switch", "-q", "-c", "pr-code", &green]);
            let code = commit(&game, &[("src/c.rs", "c\n")]);
            // A head rewritten from main: not a descendant of `green`.
            git(&game, &["switch", "-q", "-c", "pr-forced", &main]);
            let forced = commit(&game, &[("src/a.rs", "a2\n"), ("tickets/1.md", "t\n")]);
            // main moving under the pull request, by code and by docs.
            git(&game, &["switch", "-q", "-c", "main-code", &main]);
            let main_code = commit(&game, &[("src/b.rs", "b\n")]);
            git(&game, &["switch", "-q", "-c", "main-docs", &main]);
            let main_docs = commit(&game, &[("docs/x.md", "x\n")]);
            Self {
                scratch,
                game,
                main,
                green,
                docs,
                code,
                forced,
                main_code,
                main_docs,
            }
        }

        /// The merge commit of `head` onto `base`.
        fn merge(&self, base: &str, head: &str) -> String {
            merge(&self.game, base, head)
        }

        /// A docs push on the green head, `main` unmoved, on `merge`.
        fn push<'a>(&'a self, merge: &'a str) -> Run<'a> {
            Run {
                merge,
                action: "synchronize",
                before: &self.green,
                draft: false,
                suite: "7",
                runs: RUNS,
                base: &self.main,
            }
        }

        /// Runs `run`, asserts its `code` output and that its log says
        /// `why`; its outputs and log.
        fn check(&self, name: &str, run: &Run, code: &str, why: &str) -> (String, String) {
            let (outputs, log) = classify(&self.scratch.0, &self.game, name, run);
            assert!(
                outputs.contains(&format!("code={code}\n")),
                "{name}: {outputs}\n{log}"
            );
            assert!(log.contains(why), "{name}: no {why:?} in\n{log}");
            (outputs, log)
        }
    }

    #[test]
    fn a_docs_push_on_a_green_head_is_judged_alone() {
        let f = Fixture::new("alone");
        let merge = f.merge(&f.main, &f.docs);
        let push = f.push(&merge);
        let (outputs, log) = f.check("alone", &push, "false", "the push alone");
        let (green, docs) = (&f.green, &f.docs);
        assert!(
            log.contains(&format!("Classifying {green}..{docs}: the push alone")),
            "{log}"
        );
        // doc_crates and workflows from the push's own diff.
        assert!(outputs.contains("doc_crates=xtask\n"), "{outputs}");
        assert!(outputs.contains("workflows=false\n"), "{outputs}");
        // Each run records the base it tested, unless it is a draft's.
        assert!(
            log.contains(&format!("::notice title=Tested base::{}", f.main)),
            "{log}"
        );
        let draft = Run {
            draft: true,
            ..push
        };
        let (_, log) = f.check("draft", &draft, "false", "the push alone");
        assert!(!log.contains("Tested base"), "{log}");
    }

    #[test]
    fn a_code_push_on_a_green_head_is_code() {
        let f = Fixture::new("code");
        let merge = f.merge(&f.main, &f.code);
        f.check(
            "code",
            &f.push(&merge),
            "true",
            "Not judging the push alone: it changes code: src/c.rs",
        );
    }

    #[test]
    fn each_fallback_classifies_the_whole_pull_request() {
        let f = Fixture::new("fallback");
        let merge = f.merge(&f.main, &f.docs);
        let push = f.push(&merge);
        let red =
            "11 success ci-result\n12 success changes / detect\n14 cancelled test (ubuntu-latest)";
        let whole = "the whole pull request";
        for (name, run, why) in [
            (
                "opened",
                Run {
                    action: "opened",
                    ..push
                },
                whole,
            ),
            (
                "no-before",
                Run {
                    before: "0000000000",
                    ..push
                },
                "No previous head.",
            ),
            (
                "no-ci-result",
                Run { suite: "", ..push },
                "No green ci-result",
            ),
            (
                "red",
                Run { runs: red, ..push },
                "a job that didn't pass: test (ubuntu-latest) (cancelled)",
            ),
            (
                "no-base",
                Run { base: "", ..push },
                "recorded no tested base",
            ),
            (
                "force-push",
                Run {
                    before: &f.forced,
                    ..push
                },
                "(a force-push)",
            ),
        ] {
            let (_, log) = f.check(name, &run, "true", why);
            assert!(
                log.contains(&format!("Classifying HEAD^1..HEAD: {whole}")),
                "{name}: {log}"
            );
        }
    }

    #[test]
    fn main_moving_by_code_falls_back_and_by_docs_does_not() {
        let f = Fixture::new("main");
        let moved_code = f.merge(&f.main_code, &f.docs);
        f.check(
            "main-code",
            &f.push(&moved_code),
            "true",
            "code changed on main since the tested base",
        );
        let moved_docs = f.merge(&f.main_docs, &f.docs);
        f.check(
            "main-docs",
            &f.push(&moved_docs),
            "false",
            &format!("base tested {}, now {}", f.main, f.main_docs),
        );
    }
}
