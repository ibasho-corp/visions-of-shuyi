---
id: "1637"
title: "Dev tools: number checks see big PRs whole, the engine-pin issue stays complete and under the size limit, and two smaller fixes"
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1637 — Dev tools: number checks see big PRs whole, the engine-pin issue stays complete and under the size limit, and two smaller fixes

## Context

Five small faults in the repository's tooling, found by the full audit of
2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md)).
Nothing the player sees changes.

- **A. Number checks miss files of big PRs.** `ids::open_prs`
  (`crates/xtask/src/ids.rs`) asks `gh pr list --json …files`, which gives
  at most 100 files per PR, in path order, so `tickets/` is what gets cut.
  `next-id`, `ticket-next` and `id-check` all read that answer. Of 200
  merged PRs, 4 had more than 100 files (#1069, #1057, #896, #1008).
  #1057's tickets 1522–1524 were invisible while it was open, #1061 took
  the same numbers, and three tickets had to be renumbered.
- **B. The engine-pin issue can outgrow GitHub.** `render`
  (`crates/engine-watch/src/render.rs`) checks no length, and GitHub refuses
  an issue body over 65,536 characters; the workflow's last step would then
  fail and the issue stop updating. Issue #1087 was 38,332 characters at
  67 engine PRs behind; #1012 was 42,471 at only 53, which reaches the
  limit at about 82. It has not happened yet.
- **C. The issue drops a PR from sections it belongs to.** `classify`
  (`crates/engine-watch/src/lib.rs`) lists a PR that unblocks a game ticket
  only under *Unblocks*, even when it adds public API, and one that breaks
  the API never under *Unblocks*. 11 rows of `docs/engine/pins.md` hold
  both a `fixed:` and an `unblocks` that sessions had to find by hand.
- **D. `assets-pin --add` refuses a packed tileset it should ignore.** In
  `crates/xtask/src/assets_pin.rs`, `Git::read` trims git's output, so the
  first line of `git status --porcelain` (` M game/tilesets/…`) loses its
  leading space, `line.get(3..)` is off by one and the `PACKED` filter
  misses it. The refusal then says to commit the file, which ADR-0141
  forbids.
- **E. A private snapshot rebuilds the content crate.** `watch_content` in
  `crates/content/build.rs` watches all of `assets-private/content`, with
  its `tests/` (snapshots, `knowledge.ron`), which is never embedded. A
  failing or accepted private snapshot therefore reruns the script and
  recompiles `trpg-content` and everything above it. The cost was **not
  measured**.

## Nick input

None.

## Scope

**In:** the five fixes, each kept small, with the edits of ADR-0096 and the
`engine-pin` skill that C needs.

**Out (do not do):**
- Reserving numbers through Shuyi Crew (1647). If it is done first, fix A
  only where the game still reads open PRs' files, or say it is not needed.
- Moving this code to the engine: 1423 (the lint and `next-id`) and 1402
  (`assets-pin`). If one is done, make the fix where the code now lives in
  the game; for code that moved to the engine, the same fix needs an engine
  change (Nick's OK first, the `engine-change` skill).
- Two other listing limits, 1,000 entries in `engine_ticket_ids` and in
  `clean_targets.rs`'s `pr_list`: name them in the Completion notes.

## Implementation steps

Expected size: about 200 production lines.

1. **A.** Add `changedFiles` to `PR_FIELDS`. In `open_prs`, for each PR
   whose `changedFiles` is larger than its listed files, call
   `gh api --paginate "repos/{owner}/{repo}/pulls/<n>/files?per_page=100"`
   with a `--jq` that prints one `status<TAB>filename` line per file (so
   several pages need no joining) and put the whole list in the JSON it
   returns, so every reader gets it. Map the REST
   names (`added`, `removed`, `modified`, `renamed`) to the ones `Pr::files`
   uses (`ADDED`, `DELETED`, `MODIFIED`, `RENAMED`). Only big PRs cost a
   call. If it fails (the API's rate limit is easy to reach), print a
   warning naming the PR and keep the 100 files; never pass in silence. Keep
   the merging a pure function so tests need no network.
   Then have `tickets::pr_ticket_numbers` use `ids::parse_prs` and
   `Pr::new_numbers` in place of its own copy of the parser, which ignores
   a file renamed to a new number. `new_numbers` needs the numbers on `main`
   (`Held`), so its caller passes them in; keep leaving out the PR of
   `own_branch`.
2. **B.** Give `render` a way to shorten, tried in steps until the body is
   under a 60,000-byte budget: (1) *Nothing for the game* rows as PR link
   and ticket only; (2) *Breaking* cells cut to 200 characters, ending
   `see the PR`; (3) every row as link, ticket and a short title. Never drop
   a row. A shortened body says so at its top, after the marker line (the
   workflow reads that line), and names `cargo xtask engine-pin --report`
   for the whole one. Only `json`, which the workflow reads, is shortened;
   `markdown`, the local report, stays whole (`main.rs` gives both the same
   text today).
3. **C.** In `classify`, add every kind that applies: *Breaking* when there
   are lines, *Unblocks* when something waits, *New for games* as today
   (`adds_public` on a breaking PR, `public` on another), *Nothing* only
   when the list is empty. `table` already takes one kind per section.
   Change with it: `Row::kinds`' doc comment; the issue's text under
   *Unblocks* ("the pin PR does nothing else for them") and *Breaking*;
   ADR-0096 point 3 ("the first section that fits"); the `engine-pin`
   skill's steps 4 to 7 (one ledger row holds every part, such as
   `fixed: …; unblocks 1180; adopt → NNNN`); and `engine-pin --check`, so
   that a row that only says `unblocks` but adds public API is reported too.
   For that, `ledger::fixed_only` (its rule `is_fixed_only` wants a decision
   starting with `fixed:`) must pick such rows, `fetch::breaking_and_new`
   must accept a PR that adds without breaking, and the message of
   `ledger::gains_undecided` must fit both. The check reads only the ledger's
   last section: if a row there now fails, add its missing decision.
4. **D.** Read the status without trimming its start (trim only the end, or
   use `--porcelain -z`).
5. **E.** Measure first: write a file in
   `assets-private/content/tests/snapshots/`, run `cargo build -p trpg-ui`,
   note the time and delete the file. Then watch each top-level entry of
   `assets-private/content` except `tests/` and `README.md` instead of the
   folder. Put the choice of paths in a small file under
   `crates/content/src/` included by path, as `watched_folder.rs` is, so a
   test reaches it. A new top-level folder is then seen only at the next
   run of the script: say so in a comment. Measure again.
6. Add one line to 1423 (A) and to 1402 (D): the engine's version must keep
   the fix and its test.

## Acceptance criteria

- [ ] A PR with `changedFiles: 357` and 100 listed files has its ticket
      numbers seen by `next-id` and `id-check`; a failed second call warns.
- [ ] A made-up gap of 250 engine PRs, 60 of them with a 1,500-character
      `Breaking:` line, gives a JSON body under 60,000 bytes that starts
      with the marker and names every PR; the Markdown report is whole.
- [ ] A PR that breaks, unblocks and adds is in all three sections.
- [ ] `assets-pin --add` passes with both packed files changed, and with a
      third changed file its refusal names only that one.
- [ ] After writing under `content/tests/`, `cargo build -p trpg-ui`
      compiles nothing; after touching a file in `content/battles/` it
      rebuilds. Both times, before and after, are in the PR.
- [ ] ADR-0096 and the `engine-pin` skill say what the code does.
- [ ] The ticket changes no game system: no GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- `ids.rs`: a cut list completed from a second answer; the warning; REST
  names mapped. `tickets.rs`: a rename to a free number is taken by
  `ticket-next`.
- `crates/engine-watch/src/tests.rs`: the size test above; breaking plus
  unblocks plus added (change
  `a_breaking_pr_that_also_adds_and_unblocks_is_in_breaking_and_new_for_games`,
  which pins today's rule); unblocks plus added.
- `assets_pin.rs`: extend `add_writes_the_pushed_branch_head` with both
  `PACKED` files **committed on the private main first**, then changed. Its
  sheet is untracked today (`??`), which is why it misses the fault.
- `crates/content/tests/it/`: the watched paths leave out `tests/` and
  `README.md` and hold every other entry.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
