---
id: "1068"
title: "Playdate: load one chapter's assets at a time, so all eight chapters fit"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1300"]
blocks: ["1064"]
nick_input: setup
completed:
---

# 1068 — Playdate: load one chapter's assets at a time

## Context

The Playdate has 16 MB of RAM for the game's code and heap (ADR-0070).
Today the Playdate build loads all of its content at start-up: 1036
left out what the Playdate never uses, but noted "**No lazy loading.**
Dialogue, the biggest file, is checked at load against the battles,
chapters, supports, openings and cinematics, so loading it per scene is
not a small change". The build already carries far more than Chapter 1:
`crates/content/playdate-bundle.txt` leaves out no script, map or battle,
so with the private content laid over it holds all eight chapters'
scripts, the battles and maps of Chapters 1 to 5, the side quests built
so far and the world map. What is still to come is Chapters 6 to 8's
battles and maps (0852–0854) and the rest of the cast's pictures.

`docs/targets.md` gives the Playdate's peak heap in `cargo shuyi bench`
as 9.0 to 9.3 MB of its 10 MB budget. **1300 first:** it finds out
whether 3.6 MB of that is the bench's alone, so that the bench measures
what the device holds.

**Measure first:** the first step finds out, on the PC, how much Act 1's
content would take, and whether lazy loading is needed at all. If
everything fits with a safe margin, the ticket ends with the measurement
and a short ADR note, and nothing else changes but the list of unused art
below.

A build with the bought art (`cargo xtask playdate --private-assets`)
also embeds pictures the Playdate never draws: `playdate_table`
(`crates/content/build.rs`) takes every file of `assets-private/game/`
that `crates/content/playdate-bundle.txt` doesn't leave out, and that
list names none of the bought art. On disk on 2026-12-22: `effects/`
463,278 bytes, `tilesets/` 140,255, `units/` 106,753, `worldmaps/`
38,011, `ui/` 14,752, together 763,049 bytes at most. Whether they take
RAM on the device is not known yet; the measurement says.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
leaving that art out is now the first item of the scope; the ticket waits
for 1300, measures the real content on the PC first, and makes stand-in
chapters only if lazy loading is built.

## Nick input

**Setup** (a measurement, not a check): Nick sideloads the measuring
build (Simulator, *Device → Upload Game to Device*) and pastes the
Simulator console, as for 1036 and 1055. One run, after the PC's numbers,
to confirm them (a second only if lazy loading is built).

**1086 is done** (the start-up load split across update callbacks, so the
device's 10-second limit holds): if lazy loading is built, load a
chapter's assets in its steps, each under 5 seconds on the device.

**0184's question 9** asks Nick whether the Playdate's speed work waits
for 1170. If he says 1170 first, add it to `blocked_by`; otherwise:

**Either order with 1170** (the Playdate front end on the engine's
backend): if 1170 is done, measure and load through the engine's
`SdkAlloc` and `shuyi_playdate::main!` start. If not, wrap the game's
own `SdkAlloc` in `crates/playdate/src/pd/allocator.rs` in
`CountingAlloc::with_tags`, in the measuring build only, and add a line
to 1170 saying to carry the wrap over when it deletes that file.

## Scope

**In:**
- **First, leave out the bought art the Playdate never draws**, so the
  measurement counts only what it uses. Check 0067 before: if Nick chose
  the bought tiles or unit sprites for the Playdate's map, `tilesets/`
  and `units/` come back in one-bit form and stay in.
  - List the files of `assets-private/game/` the Playdate never reads or
    never draws (the five folders above are the candidates), and leave
    them out with `art <path>` lines in
    `crates/content/playdate-bundle.txt`, the form
    `crates/content/demo/bundle.txt` uses.
  - **Don't write `art effects/`, `art worldmaps/` or `art ui/`.** An
    `art` line leaves out every file with that path in every layer
    (`Plan::leaves_out`), so those would also drop `effects/*.ron`,
    `ui/frames.ron` and the content's `worldmaps/act1.ron`, which the
    Playdate reads. Name the art's own files and subfolders
    (`effects/bursts/`, `worldmaps/act1.png`). No other layer has files in
    `tilesets/` or `units/`.
  - `write_file_tables` calls `list.left_out(&both, None)` for this
    list, so its `art` lines go unchecked: pass the art's files when the
    build has them, so that a line that matches nothing stops the build.
  - `tilesets/` and `units/` go together: the tileset loader reports a
    missing unit image as an error.
  - Log the build's size and the heap with and without these files on
    the same device run, and record both.
- **Measure on the PC:** the live heap by memory tag of a session on the
  Playdate's console, with the private content laid over, and from it a
  projection for the whole of Act 1: Chapters 6 to 8's battles and maps
  taken to cost what Chapters 4 and 5's do, plus the pictures still to
  come. That session has no bought art, so count the art's one-bit pictures
  apart (their files' sizes in a `--private-assets` build).
- **Confirm on the device**, once: the heap the content takes there, per
  kind of file (dialogue, maps, battles, pictures, sound), since the
  PC's 64-bit heap isn't the device's 32-bit one. Counted by the
  engine's heap counter: the Playdate's `SdkAlloc` wrapped in
  `shuyi_alloc_count::CountingAlloc::with_tags` (the crate without `std`,
  made for a console's allocator), and `shuyi_assets::format::watch_decodes`
  entering each asset kind's tag around its decode, so each kind's live
  bytes are its tag's row; no per-kind counting of the game's own. Only
  in the measuring build: each block's tag header costs up to 8 bytes.
  Record both sets of numbers in the PR and `crates/playdate/README.md`.
- **If it doesn't fit with a margin** (decide the margin from the
  measurement and the stack and frame budgets, and say it in the ADR):
  load what every chapter needs at start-up (data tables, the font,
  the UI) and each chapter's own files (its map, battle, script, faces,
  pictures, music) when the chapter starts, dropping the last chapter's.
  The content checks that run at load (dialogue against battles,
  chapters, supports...) move to build time for the Playdate bundle
  (`cargo xtask playdate` checks the whole set once, as the gates do on
  the PC), so the device never needs everything at once.
- An ADR (`write-adr` skill) for the loading scheme, or a note in
  ADR-0070's follow-ups if nothing changes.
- The loading card (1036) shows between chapters if a load takes long.

**Out (do not do):**
- Any change to what the PC or web builds load.
- A binary content format (a separate ticket if the measurement says
  parsing time, not memory, is the problem).
- Real Act 1 content (the chapter tickets).

## Implementation steps

1. Read ADR-0070, 1036's completion notes, `crates/playdate/README.md`
   and how the content loads (`trpg_content::load_embedded`, the
   engine's registry).
2. **The PC's numbers.** Run `cargo shuyi private-assets` and check that
   `assets-private/content/dialogue/` has `ch01.dlg` to `ch08.dlg` (without
   the private content the numbers mean nothing). The bench prints only
   the heap's peak, so read the heap by tag from a run on the Playdate's
   console: `cargo shuyi run --playdate --battle ch01 --frames 60 --perf
   --perf-out perf.jsonl --json` (the `shuyi-perf` skill, *What holds the
   heap*): `result.perf.heap_tags` has the 10 largest tags, the `snapshot`
   lines of `perf.jsonl` the detail. Check its total
   against the bench's peak after 1300, and project Chapters 6 to 8 from
   Chapters 4 and 5.
3. Leave out the unused bought art (*Scope*, first item) and check that
   the build with the art still starts and draws the map, a fight and the
   world map (Simulator).
4. Add heap measurement to the Playdate build's log (per file kind), from
   the engine's tagged counter and decode watch (see *Confirm on the
   device*): the log prints its `rows()` after loading. Nick sideloads it
   once, with and without the unused art in the same sitting.
5. Decide: fits, or lazy loading. Write the ADR either way.
6. If lazy loading: make a test act of eight small chapters in
   `assets-test/` (not real content), implement the loading with a
   harness test that plays its chapters in order and checks no chapter's
   files outlive it, and measure again on the device.

## Acceptance criteria

- [ ] `playdate-bundle.txt` leaves out the bought art the Playdate never
      draws and no file of `assets/` or the content with it
      (`PLAYDATE_LEFT_OUT` is unchanged), a wrong `art` line stops a build with the art, a build
      without it still works, and the bytes saved are in the PR.
- [ ] The PC's heap by tag, the projection for all of Act 1 and the
      device's numbers (and those after the change, if any) are in the PR
      and the README, which say that the private content was laid over.
- [ ] The ADR says what was decided and why.
- [ ] If lazy loading was built: the test act plays through in the
      Simulator, and the heap stays under the margin on the device.
- [ ] The ticket changes no game system (no GDD edit).
- [ ] All gates in the `run-gates` skill pass, and the CI `playdate` job.

## Tests required

- Unit: the Playdate list's `art` lines are checked against the art's
  files when they are there and go unchecked when they aren't.
- Only if lazy loading is built. Unit: which files a chapter needs (from
  its chapter file). Integration: the test act played chapter by chapter;
  the build-time check of the whole set fails on a broken reference.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
