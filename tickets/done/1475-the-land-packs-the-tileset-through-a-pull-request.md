---
id: "1475"
title: The land packs the tileset through a pull request the private main accepts
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 1475 — The land packs the tileset through a pull request the private main accepts

## Context

GitHub issue [#1000](https://github.com/ibasho-corp/visions-of-shuyi/issues/1000)
(label `private-land`): the run of `private-land.yml` after #997
([run 47496765339](https://github.com/ibasho-corp/visions-of-shuyi/actions/runs/47496765339))
found the packed tileset stale, packed it, and was refused when it pushed
the commit to the private `main`:

```
remote: error: GH013: Repository rule violations found for refs/heads/main.
remote: - Changes must be made through a pull request.
```

The assets repository's ruleset, "main: pull requests only (ADR-0117)",
has no bypass actor. The landings already go through it (they merge each
private pull request with the API); the pack step that 1468 added
(ADR-0141 §2) is the only one that pushes `main` directly. Until a pack
lands, the art of the mapping's newest rows is missing from every build.

## Nick input

None. The ruleset stays as it is: the fix is in the workflow.

## Scope

**In:**
- The pack step pushes its commit to a branch of its own, opens a pull
  request in the assets repository and merges it with the API, as the
  landings do; it deletes the branch after, and closes the pull request
  if the merge fails (the `private-land` issue reports it).
- ADR-0141 §2 says so.

**Out (do not do):**
- Changing the assets repository's ruleset or the token's permissions.
- The fold (it pushes the game's `main`, whose ruleset the token
  bypasses).

## Implementation steps

1. In `private-land.yml`'s *Pack the tileset on the private main*, push
   `HEAD` to `land/pack-tileset-<run id>`, `gh pr create` against `main`,
   and merge it by `PUT …/pulls/<n>/merge` at the pushed commit, retrying
   while GitHub works out whether it merges.
2. Amend ADR-0141 §2.
3. After the merge, run Private land by hand (Actions → Private land →
   Run workflow): the push changes no path it watches.

## Acceptance criteria

- [x] The pack step never pushes the private `main`.
- [ ] A run by hand after the merge packs the tileset on the private
      `main` and folds `assets-private.rev`; then #1000 is closed.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None in Rust: the workflow runs only on `main`. The run by hand is the
  check.

## Completion notes

The pack step pushes `land/pack-tileset-<run id>`, opens its pull
request, squash-merges it at the pushed commit (retrying after 10 s and
30 s, as the landings do), deletes the branch, and on a failed merge
closes the pull request and fails the step, so the `private-land` issue
reports it. The token reaches only the `gh` calls (a wrapper), not the
build. ADR-0141 §2 and the workflow's header say so.

Left after the merge: run Private land by hand (the push touches no path
it watches); when it packs and folds, close #1000.
