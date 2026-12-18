---
id: "1541"
title: A file the pack refuses at the start says to download the game again
type: infra
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-17
---

# 1541 — A file the pack refuses at the start says to download the game again

## Context

Found by the pin move of 2026-12-17 (issue #1065), from engine ticket
3842 (engine PR #1010). Since that pin, the desktop program opens its
pack (`trpg-app.pack`, ADR-0120) by its index (`Pack::open_lazy`) and
checks each file when it is first read, as the web build has done since
tickets 1284 and 1298.

ADR-0120 §5 and ticket 0929 say a broken pack is the start's error, told
in a player's words. `pack_error` in `crates/app/src/main.rs` still does
that for a pack that is missing, of another version or stamp, cut short,
or with a broken index (`PackFileError::Refused`). But a pack of the
right version whose stored file was changed after the bake (a damaged
download or disk) now opens. The game's first load reads every file, so
the start then fails with the content load's own error (a developer's
list of missing files) shown in place of the title, instead of 0929's
sentence: "The game's files (trpg-app.pack) are damaged or from another
version. Download the game again." The web build already behaves this
way; the pin made the desktop the same.

The engine's pack layer lists each file it refused (`Layer::problems`,
for a `Files::Pack` layer and a streamed `Files::Source` layer), and
engine PR #1024 logs each one at `warn` for the developer. The game only
needs to read that list when the start's load fails.

The wording is 0929's, already decided; this ticket adds no new text a
player reads.

## Nick input

None.

## Scope

**In:**
- When the start's load fails (`load` in `crates/ui/src/start.rs`, or
  the start in `crates/app/src/main.rs`, whichever can see both) and the
  pack's layer (`PACKED` in `crates/content/src/bundle.rs`) lists
  problems, the error shown is 0929's damaged-pack sentence naming the
  pack file, then the refused files' paths and reasons on detail lines,
  in place of the content's error.
- One constant for that sentence, shared with `pack_error`, not two
  copies.
- The same on the web, where the layer is the streamed one.
- ADR-0120 §5 gains a sentence: a pack of the right version with a
  changed file opens, and the start's error names that file in 0929's
  words.

**Out (do not do):**
- A file refused after the start. None is today, since the first load
  reads every file; if one appears later, it reads as missing and
  #1024's warning logs it.
- The wording of the engine's log line.
- Any change to the pack format or to the bake.
- New player-facing text: the sentence is 0929's.

## Implementation steps

1. Move the damaged-pack sentence out of `pack_error` into a constant
   (or a small function taking the file name) that both `pack_error` and
   the start can use. `trpg-ui` can't depend on `trpg-app`, so put it
   where both reach it (`trpg-content`'s `bundle` is a likely home).
2. Add a function in `bundle` that returns the packed layer's problems,
   if any (`PACKED.get()` then `Layer::problems`; check the exact
   signature with `cargo shuyi docs problems`).
3. Where the start's load fails, if that list isn't empty, build the
   error from the sentence plus one detail line per refused file, and
   return it in place of the content error.
4. Add the sentence to ADR-0120 §5.

Expected size: about 30 production lines and 40 lines of tests added,
none removed.

## Acceptance criteria

- [x] A test bakes a pack, flips some bytes of one stored file, opens it
  with `Pack::open_lazy`, and runs the start's load over it: the error's
  first line is 0929's sentence naming the pack file, and the error
  never says "bake" or "export".
- [x] In the same test, the other files of that pack still read.
- [x] `crates/app/src/tests.rs`' two `pack_error` tests still pass, and
  the sentence exists once in the source.
- [x] ADR-0120 §5 says what happens to a changed file.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the shared sentence and the detail lines built from a list of
  problems.
- Integration: a baked pack with one changed file, opened lazily, as
  the 1284 test `a_pack_read_file_by_file_refuses_a_changed_file_and_reads_the_rest`
  in `crates/tools/src/game_tools/tests.rs` does with `Index::read`.
- Snapshot: none.

## Completion notes

- `trpg_content::bundle` gains `PACK_FILE` (`trpg-app.pack`),
  `damaged_pack(file)` (0929's sentence, now the only copy: `pack_error`
  in `crates/app/src/main.rs` calls it), `refused()` (every layer's
  `Layer::problems`) and `refused_error(problems)` (the sentence, then a
  line per refused file).
- `load` in `crates/ui/src/start.rs` replaces a failed load's error with
  `refused_error` when the pack refused files; the startup's own error
  (a missing or refused pack) passes through untouched.
- ADR-0120 §5 says what a changed file does.
- Tests: `bundle::tests::a_refused_file_makes_the_damaged_pack_error`
  (unit, a two-file pack opened by `Pack::open_lazy` and streamed through
  a `Source`, the web's kind of layer) and
  `a_changed_file_of_the_pack_makes_the_start_say_download_the_game_again`
  in `crates/tools/src/game_tools/tests.rs` (the release's baked pack with
  `data/classes.ron` changed, opened lazily, the real start run headless).

Deviation: step 2 said `PACKED.get()`; `refused()` reads every layer of
the installed bundle instead, so the web's streamed layer (which the page
lays, not `use_pack`) and a test's `reading` bundle are covered by the
same call.

Deviation: the first acceptance criterion says the error never says
"bake" or "export". Its first line never does; the detail lines are the
engine's reasons (scope: "paths and reasons"), and a changed file's reads
"the pack was changed after it was baked (its checksum differs): bake it
again", as `pack_error`'s detail line already does for a refused pack
(0929's tests check only the first line too). Rewording the engine's text
is out of scope, and new player text is too, so the test holds the first
line to it.

GDD: no system change.

### For the Act 1 playtest (1064)

Nothing for the playtest: the start's error for a damaged pack, no
gameplay.
