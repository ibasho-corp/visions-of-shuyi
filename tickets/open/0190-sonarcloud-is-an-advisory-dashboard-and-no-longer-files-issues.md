---
id: "0190"
title: SonarCloud is an advisory dashboard and no longer files issues
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0190 — SonarCloud is an advisory dashboard and no longer files issues

## Context

[ADR-0071](../../docs/adr/0071-sonar-backlog-becomes-batched-github-issues.md)
(ticket 0126, PR #280) made SonarCloud's backlog into batched GitHub
issues labelled `sonar`, filed weekly by `tools/sonar-triage/` and each
fixed in its own PR with the `sonar-fix` skill. The
[friction sweep of 2026-11-17](../../docs/research/friction-2026-11-17.md)
(*Processes that slow us down*, "The Sonar lane produces no fixes")
found it makes no fixes. Checked again on 2026-12-22:

- `gh issue list --label sonar --state all`: 19 issues ever, 0 open. The
  triage script closed the last ones itself on 2026-12-14, when the scan no
  longer reported their findings.
- `gh pr list --state all --search "head:sonar/"`: 0 PRs. The only PRs
  with "sonar" in the title are #278 and #280, which built the lane.
- Rule S8863 (redundant `'static`) was filed again and again as code moved.
  Clippy does not replace it: `clippy::redundant_static_lifetimes` covers
  only `const` and `static` items, and CI already runs clippy with
  `-D warnings`.
- Upkeep: `tools/sonar-triage/` (the script 787 lines, `README.md` 96,
  `policy.jsonc` 27), the `sonar-fix` (88) and `sonar-triage` (86) skills
  and the weekly `sonar-triage.yml` (56): 1,140 lines, plus an exception
  in the rules every session reads (`AGENTS.md` rule 1,
  `tickets/README.md`) and an exemption in `crates/xtask/src/pr_size.rs`.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): no issue is left to
close, and the list of places to edit is complete. Nothing blocks this
ticket.

So: keep SonarCloud as a dashboard anyone can look at (the scan in
`ci.yml`, `sonar-project.properties`), and retire the issue lane.

The scan itself is the `sonar` job in `ci.yml` (0174, done). It stays.

Other open tickets that name the lane, either order:

- 0175 lists `sonar-triage.yml` among the dispatch-only workflows. If
  this lands first, take it out of 0175's list in this PR.
- 0143 keeps `sonar(…)` PR titles' treatment. After this there are none;
  0143 may drop the case.

## Nick input

None.

## Scope

**In:**
- A new ADR with the `write-adr` skill (the next free number) that
  supersedes ADR-0071: SonarCloud stays as an advisory dashboard, no
  issues are filed, no PR is a "sonar" PR, and a finding worth fixing
  becomes an ordinary ticket. Mark ADR-0071 *Superseded* in its status
  line and in `docs/adr/README.md`.
- Delete `.github/workflows/sonar-triage.yml`, `tools/sonar-triage/`,
  `.claude/skills/sonar-triage/` and `.claude/skills/sonar-fix/`, and
  the folders `.agents/skills/sonar-triage/` and `.agents/skills/sonar-fix/`.
  Delete those two by hand: `sync-agent-skills.ps1` never removes a loader,
  it stops and says the stale one must go.
- `AGENTS.md`: hard rule 1 loses the `sonar` exception and says "Two
  exceptions": `engine-pin` and a pull request of the writer's mirror
  (`story-import`). Rule 10 loses "and `sonar`", and the map loses the
  `tools/sonar-triage/` row.
- `tickets/README.md`, *Working a ticket*, "The two exceptions": the same
  two, so `sonar` goes and the writer's mirror PR comes in (it is missing
  there today).
- `.github/workflows/sonar-triage.yml`'s two entries: `LIGHT` in
  `crates/xtask/src/ci_rules.rs` and the same path in
  `.github/workflows/changes.yml` (`workflow, tested by xtask`). A test
  keeps them equal.
- `crates/xtask/src/pr_size.rs`: the `sonar/` exemption, its usage text, its
  doc comments and its tests; the `sonar/x` case in
  `crates/xtask/src/main.rs`; and the comment in `ci.yml` that names
  `sonar/` PRs. Search for `sonar/` to find them.
- The mentions of the lane in the skills `work-ticket` (its description),
  `engine-pin` and `story-import`. `run-gates` names only the scan ("CI
  only"), which stays.
- A note in ADR-0101 (§5) that only `engine-pin/` branches are exempt now,
  and in ADR-0014 and ADR-0117, whose lists of workflows name
  `sonar-triage.yml`.
- `docs/ROADMAP.md` names SonarCloud itself, not the lane: nothing to change
  there unless that has changed.

**Out (do not do):**
- The SonarCloud scan in `ci.yml` and its coverage, the `sonar` gate in
  `crates/xtask/src/gates.rs` and `sonar` in `ci-result`'s `needs`: they are
  the scan.
- The `sonar` label, kept for the closed issues' history.
- `sonar-project.properties` and the `SONAR_TOKEN` secret, which the
  dashboard still needs.
- Fixing any Sonar finding.
- The engine's own triage workflow, which is the engine's to keep or
  retire (an engine step needs Nick's OK first).

## Implementation steps

1. Write the ADR and mark ADR-0071 superseded.
2. `git rm -r` the workflow, the tool folder and the two skills; delete the
   two loader folders under `.agents/skills/`; run `pwsh -File
   scripts/sync-agent-skills.ps1` (the other skills' descriptions change),
   then `-Check`.
3. Edit the files listed in *Scope*.
4. `grep -rn -i "sonar-triage\|sonar-fix\|sonar/" --exclude-dir=target
   --exclude-dir=tickets .` finds nothing but the ADRs, the
   reports in `docs/research/` and the SonarCloud scan; fix any other hit.

Expected size: about 1,200 lines deleted, about 80 added (ADR and edits).

## Acceptance criteria

- [ ] `tools/sonar-triage/`, `sonar-triage.yml` and both skills are gone,
      and `sync-agent-skills.ps1 -Check` passes.
- [ ] The grep of step 4 finds only the ADRs, `docs/research/` and the scan.
- [ ] `AGENTS.md` rule 1 and `tickets/README.md` name the same two
      exceptions.
- [ ] `cargo xtask pr-size --branch sonar/x` warns like any other
      branch.
- [ ] ADR-0071 says *Superseded* by the new ADR.
- [ ] `gh issue list --label sonar --state open` is still empty (a check, not
      a step: if one is open, say so in the PR).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `pr_size.rs`'s verdict tests updated (a `sonar/` branch is no
  longer exempt).
- The existing `cargo xtask ticket-lint` and workflow guard tests pass.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
