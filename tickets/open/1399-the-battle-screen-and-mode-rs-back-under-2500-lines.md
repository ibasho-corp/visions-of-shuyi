---
id: "1399"
title: The battle screen's two biggest files under 3,000 whole-file lines by moving tests, the help line and the scene out
type: infra
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1399 — The battle screen's two biggest files under 3,000 whole-file lines

## Context

From the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T10, bucket *Code structure*). It is the 04xx block's work, filed in 13xx
because 04xx is full.

`crates/ui/src/screens/battle/mod.rs` is the file most pull requests touch
(24 of 64 code PRs in the retro's window, 26 commits since 2026-11-28), and
with `battle/mode.rs` the one agents read most. Parallel tickets collide in
it. Both are over the 3,000 lines at which `cargo xtask code-lines` warns
about a production file that grows (`BIG_FILE`, ticket 1510):

| File | Whole file | Production lines (about) | Inline tests |
| ---- | ---------- | ------------------------ | ------------ |
| `battle/mod.rs` | 3,404 | 2,125 | the `testing` module, about 405 |
| `battle/mode.rs` | 3,097 | 1,295 | `mod tests`, about 1,275 |

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the first scope asked for both files under 2,500 *production* lines, which
they already meet, so the measure is now **whole-file lines**, what 1510's
warning reads. 1510's warning replaces the `pr-size` one this ticket asked
for, on purpose. `settle_lessons` and `tick_lessons` are already in
`guide.rs`. Splitting `mode.rs` by mode family is dropped: without its
tests the file is about 1,820 lines.

## Nick input

None.

## Scope

**In:**
- `mode.rs`'s inline `mod tests` moves to `battle/mode/tests.rs`.
- `mod.rs`'s `testing` module moves to a file that `code-lines` counts as
  tests: one named `*_tests.rs` or `tests.rs`, or in a folder named `tests`
  (`is_production_file` in `crates/xtask/src/code_lines.rs`). A plain
  `testing.rs` would count as 380 new production lines.
- The help-line functions of `mod.rs` move to `battle/help.rs`, and the
  scene functions to `battle/scene.rs`. The two test moves alone leave
  `mod.rs` at about 3,000 lines, right at the warning.
- `queued_scene`, `banner` and `flight` repeat the same check (nothing
  playing, no progress shown) and the same `queue.front()`: one private
  function gives the front of the queue, and the three match on it.
- Wrappers only tests call go: `Mode::tiles_entered` and
  `AiAction::tiles_entered` (the tests use `entered`), and the free
  functions `attack`, `reach`, `targets` and `weapon_choices` of
  `attack.rs`, which move to the tests.

**Out (do not do):**
- `AttackFrom::targets`, `Targeting::attack` and `weapons_from`: production
  uses them.
- Splitting `mode.rs` by mode family.
- `core/battle.rs` (1646) and `tileset_import.rs` (1405, 1406).
- Any change of behavior or look: snapshots stay as they are.

**Either order** with the audit's battle tickets that edit these files
(1620, 1655, 1656, 1661, 1662): each edits the function where it finds it.
Don't work this one while another branch with a battle ticket is open: a
moved block conflicts with every edit inside it.

## Implementation steps

One commit each; run the `trpg-ui` tests after each.

1. **`mode.rs`'s tests.** `#[cfg(test)] mod tests;`, and the body, one
   indent less, in `battle/mode/tests.rs`. The tests keep their paths
   (`screens::battle::mode::tests::…`).
2. **The `testing` module.** In `mod.rs`:
   `#[cfg(test)] #[path = "testing_tests.rs"] pub(crate) mod testing;`, the
   body in `battle/testing_tests.rs`. Its name stays `testing`, so the
   files that import it don't change.
3. **`battle/help.rs`.** An `impl BattleScreen` block with the functions
   from `overlay_help` to `toggles` (about 330 lines, `with_info_hint` and
   the hints among them). A child module reads its parent's private fields;
   only what `mod.rs` or a sibling still calls becomes `pub(super)`.
4. **`battle/scene.rs`.** The same for the functions from `scene` to
   `cursor_view` (about 250 lines).
5. **The queue's front.** `queued_scene`, `banner` and `flight` on one
   private function returning `Option<&Queued>`. `flight`'s doc says when
   each shows; keep that text.
6. **Test-only wrappers.** Delete the two `tiles_entered`; their tests
   (`ai_phase.rs`, `sound_tests.rs`) compare `entered(…)`'s tiles or their
   count, and the doc comments that link to them say it themselves. In
   `attack.rs`, the free `attack` and `targets` move into its own
   `mod tests`, the only place that calls them. `reach` (`art_tests.rs`)
   and `weapon_choices` (`mount_tests.rs`, `forecast/tests.rs`,
   `attack.rs`'s tests) move into `testing`, and those files import them
   from there. `weapons_from`'s doc comment links to `weapon_choices`:
   reword it.
7. Run `wc -l` on both files, `cargo xtask code-lines` and `cargo xtask
   pr-size`, and write the numbers in the completion notes.

Expected size: about 2,260 lines moved (`pr-size` counts a moved block once,
if git sees it as moved: commit or stage the new files first), 60 new and
100 removed. If it nears 3,000 changed lines, do steps 1 and 2 in a first
PR and the rest in a second, which closes the ticket.

## Acceptance criteria

- [ ] `wc -l` of `battle/mod.rs` and of `battle/mode.rs` is well under
      3,000 each; aim for 2,500 (expected: about 2,400 and 1,820).
- [ ] `cargo xtask code-lines` names neither file in a warning, and its
      `added` for `crates/ui` holds no moved test helper.
- [ ] `grep -rn "fn tiles_entered" crates/ui/src` finds nothing.
- [ ] No `.snap` file changes, and the number of tests in `trpg-ui` is the
      same before and after.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new: the moved code keeps its tests, unchanged but for the calls of
  step 6. If CI's mutation run finds a survivor in a moved function, add
  the missing test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
