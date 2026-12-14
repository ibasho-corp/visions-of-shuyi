---
id: "1496"
title: "The autobalance writes a battle file back as ron_text edits, all or none, with an undo"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 1496 — The autobalance writes a battle file back as ron_text edits, all or none, with an undo

## Context

Found by the engine pin move of 2026-12-13 (`670e4f93` → `c9b95f1a`, issue #1012), reading engine PR #904 (engine ticket 3417).

The engine added `ron_text::Pointer`, `Edit` (`replace`, `add`,
`remove`, `move_to`) and `apply`, which answers `Applied { text,
inverse }`: every edit lands or none does, every byte outside the edits
is kept, and `inverse` undoes it. `crates/content/src/battle/tune.rs`
(0509, 1220) splices the enemy list by hand in `BattleText::text()`
(about 28 lines over `spans`, `indent_at` and separators), and
`foe_text` sets fields through a wrapper that keeps the old text when
the engine refuses an edit (`set_field(…).unwrap_or(text)`), so a
refused edit is silently lost.

## Nick input

None.

## Scope

**In:**
- Build one `Vec<Edit>` from the tuned foes against the authored
  entries: `replace /enemies/<i>/<field>` for each changed `template`,
  `level`, `pos` or `loadout`; `add /enemies/<n>` with the original's
  text for a copy; `remove /enemies/<i>` for a dropped entry, indices
  adjusted in order. Apply it with `ron_text::apply`.
- Map an `EditError` to a `ContentError` that `cargo shuyi autobalance
  --apply` reports; keep `inverse` so `--apply` can print or keep the
  undo.
- Delete the splicing in `text()` and the swallowing wrapper.
- Ticket 0522's step 2 (`BattleText`'s writer learns reinforcements):
  change its text to an `add /reinforcements/-`.

**Out (do not do):**
- Other writers of RON (`crates/bots/src/skirmish.rs`), unless the
  same change is a few lines there.

## Implementation steps

1. Read `cargo shuyi docs ron_text` and `tune.rs`'s module doc and tests.
2. Decide, as a technical call: the engine's `remove` keeps the comment
   line above a removed item, while `tune.rs`'s module doc says a
   removed enemy takes its comment lines with it. Keep the game's rule
   (also remove the comment span) or take the engine's, and update the
   module doc and tests to match.
3. Replace the write-back; expected size about 70 changed lines (about
   40 removed, 30 added).

## Acceptance criteria

- [x] `BattleText` has no hand splicing; the write-back is one
  `ron_text::apply`.
- [x] A refused edit is an error from `--apply`, not a no-op (a test).
- [x] The existing `tune.rs` tests pass, changed only by the comment rule
  chosen.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a refused edit; a copy and a removal in one apply; the
  inverse restores the bytes.

## Completion notes

- `BattleText::written()` builds one `Vec<Edit>` from the foes against
  the authored entries and applies it with one `ron_text::apply`:
  `remove /enemies/<i>` for each dropped entry (last first), then the list
  put in order (`move_to` for an entry the foes moved, `add /enemies/<k>`
  with the original's text for a copy), then each foe's changed fields
  (`replace` when the entry wrote the field, `add` when it didn't). It
  answers the text and the `inverse`; `text()` is its text. The hand
  splicing (`spans` walk, `indent_at`, separators) and the swallowing
  `set_field` wrapper are gone.
- A refused edit is a `ContentError` naming the file ("the enemy list
  can't be written: …"); `load()` reports it, and `--apply`'s write
  (`game_tools/balance.rs::write`) returns it, so the engine says
  "apply: the game couldn't write the stage" and writes nothing.
  `--apply` prints the undo on stderr (`undo of <file> (N edits, in
  order):`, one RFC 6902 edit a line). The skirmish generator's writer
  takes the same error.
- **Comment rule (step 2, a technical call): the engine's.** A removed
  enemy's comment lines above it stay; the reviewer deletes them in the
  diff. Taking the game's rule back would mean splicing spans by hand
  again, the thing this ticket removes, and a tool should never drop an
  author's words silently. `tune.rs`'s module doc and
  `docs/playtesting.md` say so; a test pins it.
- **Deviation:** two tests changed beyond the comment rule, by the
  engine's placement of an added item: a copy no longer carries the `//`
  comment that trailed its original (it stays with the original), and a
  copy in a one-line list stays on the line instead of getting a new
  one.
- Ticket 0522's step 2 now says its reinforcements are one more edit in
  the same apply, an `add /reinforcements/-`.
- New tests: a refused edit (content and `--apply`), a copy and a removal
  in one apply undone by the inverse, field edits undone to the same
  bytes, the comment rule, the undo's printed form.
- GDD: no system change (tooling).

### For the Act 1 playtest (1064)

Nothing for the playtest: a dev tool's file writer, no gameplay change.
