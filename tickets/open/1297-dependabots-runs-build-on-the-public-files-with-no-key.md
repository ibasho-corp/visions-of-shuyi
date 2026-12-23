---
id: "1297"
title: "Dependabot's runs build on the public files: no private key for a dependency's new version"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: setup
completed:
---

# 1297 — Dependabot's runs build on the public files

## Context

The engine pin move of 2026-11-18 passed engine PR #498 (engine ticket
3407). It changed the engine's own rule for a game's private files: `shuyi
repos` makes one deploy key and no Dependabot secret, and the template's
private-files action warns and builds on the public files on a Dependabot
pull request without a key, where it failed before. The reason: with the
key, a dependency's new version runs its build script and tests next to
the private files before anyone has read it. The engine's pack skill
`shuyi-private-files` now says so.

The game keeps its own action, `.github/actions/private-assets/action.yml`
(ADR-0040, ADR-0117), not the template's. Its `key` input says
"Dependabot's runs have a Dependabot secret of the same name", and with
`required: 'true'` (every job that loads content) it fails a run without
the key. So today every Dependabot pull request here builds with the
private repository's content, story and art checked out. ADR-0040 already
says Dependabot's runs "can't read a private repository, and must still
build and pass every gate": the secret contradicts it.

The game's CI already keeps the engine's other new rule (no job that
checks out the private files caches `target/`: every such `rust-cache`
has `cache-targets: false`). 2026-11-28 (ticket 0198): `test` and `bench`
now restore the dependencies' `target/` that `deps-cache` saves from a
checkout without the private files, with `save-if: false`; they still
save nothing.

**The action's change alone would turn every Dependabot pull request red.**
In `crates/content/src/bundle.rs`, `there_or_skip` (behind
`skip_without_the_game`, `content_tests` and `story_doc`, about 230 uses)
panics in CI when the content is missing, on purpose: a job that forgot the
checkout must fail, not skip. So the tests need to know that this run has
only the public files.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
that switch, the other jobs that need the content, and the order of the steps.

## Nick input

**Setup:** deleting the Dependabot secret and the deploy key it holds acts
on Nick's GitHub account. The session shows him the two commands (step 5)
and runs them only with his yes, or he runs them.

## Scope

**In:**
- The action: on a Dependabot run (`github.actor == 'dependabot[bot]'`,
  passed in as an input or read from the environment), warn and build on
  the public files even when `required` is `'true'`, as the engine's
  template does, and don't use a key that is still there; every other run
  without a key fails as today.
- On that branch only, the action writes `TRPG_PUBLIC_FILES_ONLY=1` to
  `$GITHUB_ENV`, and `there_or_skip` skips with its note when the variable
  is set at run time. Every other CI run without the content still panics.
  An output of the action, `public-files-only`, says the same to workflow
  steps, so none reads the variable.
- A guard so nothing else can use the switch: a test that no workflow file
  names the variable.
- The `key` input's description: Dependabot gets no key.
- Delete the Dependabot secret `PRIVATE_ASSETS_KEY` and the private
  repository's deploy key that only it uses (Nick's yes first).
- ADR-0040: a line under its decision that Dependabot's runs get no key
  (engine #498's reason), or a short new ADR if the change is bigger than
  a line. ADR-0117's **Dependabot** paragraph, which describes the second
  deploy key, and its line that every gate reads the real game "for
  Dependabot" say the same.

**Out (do not do):**
- Moving the game onto the engine's template action or `shuyi repos`.
- Changing which jobs need the private files.

Estimate: about 60 lines: 20 of YAML, 15 of Rust with 25 of tests, and
about 15 of docs.

## Implementation steps

1. **The tests' switch**, in `crates/content/src/bundle.rs`. Put the
   decision in a pure function of (content here, in CI, public files only)
   that answers run, skip or panic, and have `there_or_skip` call it with
   the variable read by `std::env::var_os`. Unit-test all its cases. The test
   `without_the_game_a_test_skips_but_fails_in_ci` expects a panic whenever
   `in_ci()`: make it expect a skip when the variable is set.
2. **The action.** In `.github/actions/private-assets/action.yml`'s `plan`
   step, let a Dependabot run, with a key or without, take the warning branch
   (`::warning::`, `export-flag=--without private-assets`, exit 0) whatever
   `required` says, write the variable to `$GITHUB_ENV` and set the output
   `public-files-only`; reword the warning to say why. In `crates/xtask/src/ci_rules.rs`, add the test that
   no file under `.github/workflows/` names `TRPG_PUBLIC_FILES_ONLY`, and
   that among the actions only this one does.
3. **The jobs that need the content for another reason.** Go through each,
   and search `.github/workflows/` for more:
   - `ci.yml`, `tickets`: `cargo xtask assets-pin --check` reads the private
     checkout's history. On such a run (the action's output), skip it
     with a `::warning::`.
   - `ci.yml`, `tickets`: `check-leaks` compares with the private scripts and
     maps. Without them it must search what it has (the public files) and
     pass, not fail.
   - `ci.yml`, `shuyi-checks` and `bench`: their scenarios may name the real
     battles.
   - Tests with `assert_private_snapshot!`: each must take its folder from
     `content_tests()`, so it skips.
   - `mutants.yml`: the plan and the baseline run must pass on the public
     files.
   - `playtest.yml`: `detect`, `build` and `play` also ask for the content
     with `required: "true"`. It is advisory: skip the run or play the public
     battles, whichever is the smaller change, and say which in ADR-0117.
   - `changes.yml`: `same-tree.sh`'s caller already handles a missing key;
     check only.
4. **Try it before deleting anything.** Steps 4 and 5 come after this
   ticket's merge; say in the PR body that they are left. Once 1 to 3 are on `main`, wait for a
   Dependabot pull request to run on them (it rebases its own branches), and
   read every check: the action ignores the key there, so this is the run
   without one. GitHub can't rename a secret or show its value, so a deleted
   one can't be put back. If a job fails for want of the content, fix it
   first.
5. **Then the key.** Ask Nick, then: `gh secret delete PRIVATE_ASSETS_KEY
   --app dependabot --repo ibasho-corp/visions-of-shuyi`, and delete the
   Dependabot deploy key on the private repository (`gh repo deploy-key list`
   there names it).
6. Update ADR-0040, ADR-0117 and the action's comments.

## Acceptance criteria

- [ ] The next Dependabot pull request's checks run on the public files
      with the warning and pass (or fail only for the dependency itself).
- [ ] An ordinary CI run without the content still fails: the decision's unit
      tests cover in CI with and without the switch.
- [ ] A workflow file that names `TRPG_PUBLIC_FILES_ONLY` fails a test.
- [ ] A run of `ci.yml` on an ordinary pull request still checks out the
      content.
- [ ] No Dependabot secret named `PRIVATE_ASSETS_KEY` is left
      (`gh secret list --app dependabot`), and its deploy key is gone.
- [ ] ADR-0040 and ADR-0117 say Dependabot's runs get no key.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the skip-or-panic decision (`bundle.rs`), every combination; the
  workflow guard (`ci_rules.rs`).
- Integration: the action's behavior is checked by a Dependabot pull
  request's run and an ordinary one.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
