---
id: "1496"
title: "The autobalance writes a battle file back as ron_text edits, all or none, with an undo"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] `BattleText` has no hand splicing; the write-back is one
  `ron_text::apply`.
- [ ] A refused edit is an error from `--apply`, not a no-op (a test).
- [ ] The existing `tune.rs` tests pass, changed only by the comment rule
  chosen.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a refused edit; a copy and a removal in one apply; the
  inverse restores the bytes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
