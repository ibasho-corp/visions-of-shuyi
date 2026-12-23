---
id: "1639"
title: "Writer's tools: the import takes only the approved commit, a draft replaces its chapter, and the preview opens a bare file name"
type: bug
milestone: M6 Story & dialogue
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1639 — Writer's tools: the import takes only the approved commit, a draft replaces its chapter, and the preview opens a bare file name

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Three programs
of the writer's kit ([ADR-0122](../../docs/adr/0122-the-writers-mirror-a-private-copy-synced-by-ci-and-an-import.md))
do something other than what they say:

1. **`cargo xtask story-import <n>` doesn't check which commit was
   approved.** `check_pull` (`crates/tools/src/story_import.rs`) asks only
   that the owner's latest review is `APPROVED`; `apply` then fetches the
   pull request's head as it is at that moment. Nick approves commit A,
   the writer pushes commit B, and the import takes B into a pull request
   whose body says "approved by Nick". Nothing on the mirror dismisses the
   old approval. (Nick still merges the private pull request, and the
   skill reads a dry run first, so this is a false label more than an open
   door.)
2. **A rewrite of a chapter saved outside the scripts' folder is checked
   beside the old chapter.** `gather` (`crates/writer/src/lib.rs`) always
   adds the draft after the game's scripts, so every scene id the two
   share is a "duplicate scene id" problem of the draft: Chapter 1 has 21
   scenes, so a perfect rewrite of it gives 21 problems and exit code 1.
   The scripts then count as failed, so the battles and chapters aren't
   checked against the draft's scenes at all. `cargo xtask check-script`
   and the writer's `story-check` both use it.
3. **`story-preview ch01.dlg`, typed in the script's own folder, fails.**
   `folder_of` (`crates/story-preview/src/main.rs`) returns the file's
   parent, which is an empty path for a bare name, and an empty path can't
   be read as a folder. Dragging a file works: Windows passes a full path.
   The writer's guide (`assets-private/story/writers-guide.md`, §3) also
   promises that dragging one file watches only that file. The program
   opens the file's whole folder, as its usage text and its test say.

These repair what the tools already promise, so 0773's question about *new*
writer tooling doesn't hold them. Either order works with 0773's test run
of the import. Land this before 0766's Setup step 5 adds the hired writer
to the mirror.

## Nick input

None.

## Scope

**In:** the three fixes, their tests, and the texts that describe them:
both usage texts, `assets/dialogue/README.md`, the `story-import` skill,
ADR-0122 §4 and the writer's guide.

**Out (do not do):**
- Watching a single file, or only the `.dlg` files of a folder. It needs an
  engine change (Nick's OK first, the `engine-change` skill): a public
  `read_watched_folder` that takes a filter of the paths to keep. Don't
  build a one-file folder on the game's side instead: it would lose
  playing a file again when it is saved.
- Guessing which script a draft with another file name stands for: it is
  added beside the scripts, as today.
- Files dropped on the preview's window (0776).
- Any script line.

## Implementation steps

1. **Import.** Write the failing tests first.
   - In `run`, ask gh for `reviews,headRefOid` in place of `latestReviews`.
     The change of field matters: `latestReviews` answers an empty
     `commit.oid`, `reviews` the real one.
   - In `check_pull`, take the owner's last review by `submittedAt` (the
     timestamps sort as text; skip a review without one). Its state must be
     `APPROVED`, so a later comment or change request still refuses, as
     now. Its `commit.oid` must be non-empty and equal to `headRefOid`.
     Otherwise refuse: `pull request 7 changed after Nick approved it
     (<8 hex> to <8 hex>): he approves it again`. An empty or missing oid on
     either side is a refusal of its own, never a match.
   - Add `approved: String` to `Pull`. In `apply`, after the fetch,
     `git rev-parse` the fetched head and refuse with the same message if
     it isn't `approved`: this catches a push between the two calls.
2. **Draft in place.** In `gather`, when `extra` isn't one of the files but
   its file name equals the file name of one (exact comparison), put its
   text in that script's place, under the draft's own path. Return a small
   struct in place of the tuple: the scripts, the name to report, and for a
   swap the replaced script's name and text.
3. **The swap's problems elsewhere.** `report` lists only the draft's
   problems, so a scene the draft lost, which a battle names, would show
   only as a count and exit 0. For a swap, run `problems` a second time with
   the original script, and list the draft's problems plus every problem
   in another file that the original run doesn't have. Exit 1 if any is
   listed. End with `checked in place of <file>`. Without a swap the
   output stays byte for byte what it is.
4. Keep the logic in `crates/writer`, so that both programs print the same.
   Callers of `gather` and `check`: `crates/tools/src/check_script.rs`, its
   caller in `crates/tools`, and `story_check`.
5. **Preview.** In `folder_of`, give `.` when the file's parent is an empty
   path. Put it in a helper that takes the path, so that the test doesn't
   change the working directory.
6. **Texts.** `USAGE` in `check_script.rs` and `STORY_CHECK_USAGE`: a draft
   with a script's file name is checked in that script's place. The same
   sentence in `assets/dialogue/README.md`. The skill's list of refusals
   (§2) and ADR-0122 §4 get the changed-after-approval refusal. In the
   writer's guide, say that dragging one `.dlg` file opens the whole folder
   it is in, and drop the promise about one file (a private pull request
   with its pin file: the `content-change` skill).

Expected size: about 120 production lines.

## Acceptance criteria

- [ ] An approval of an older commit, an empty oid, and a head that moved between the check and the fetch are each refused; an approval of the head is taken.
- [ ] A copy of a chapter's script saved in another folder under the same file name gives 0 problems, exit 0 and the "checked in place of" line, from `check-script` and `story-check` alike.
- [ ] The same copy without a scene that a battle or chapter names lists that problem under the other file and exits 1.
- [ ] A draft of new scenes under a new file name is still added beside the scripts, with today's output.
- [ ] `story-preview ch01.dlg` run in the script's folder plays its scenes, and saving the file plays the change (checked by hand; say so in the Completion notes).
- [ ] The writer's guide no longer says that one file can be watched alone.
- [ ] The ticket changes no game system (no GDD part).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, `story_import.rs`: the four cases above. Extend `pull_json` with
  `headRefOid`, `submittedAt` and `commit.oid`, and use `throwaway`'s
  repositories for the moved head.
- Unit, `crates/writer/src/lib.rs`: a swap by file name, no swap for another
  name, the last line, and a problem the swap causes in another file.
- Unit, `check_script.rs`: `story_check_prints_what_check_script_prints`
  also for a same-named draft. Its stand-in mirror folder must then keep
  the scripts' own file names (today it renames them `00.dlg`, `01.dlg`,
  ...), and the draft goes in a temporary folder of its own, since the
  `Draft` helper puts the process id in the name. The two outputs differ
  only in the replaced script's path.
- Unit, `story-preview`: a bare file name gives `.`; a file with a folder
  still gives that folder.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
