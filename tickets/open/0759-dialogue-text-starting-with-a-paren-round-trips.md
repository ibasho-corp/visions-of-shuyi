---
id: "0759"
title: "The line-id test's text may start with a bracket again"
type: bug
milestone: M6 Story & dialogue
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0759 — The line-id test's text may start with a bracket again

## Context

A dialogue line whose text started with `()` didn't survive being printed
and parsed back: the parser read the brackets as the line's voice direction
(0752). The engine's half is done: engine#2256 fixed it, with its own
property test, and the game's pin has it. The game's own round-trip test,
`print_parse_round_trip`, which first caught it, was removed by 1231.

What is left here is the workaround. While the bug was open, PR #557
narrowed the random text of the game's tests with
`.prop_filter("a direction", …)`. A copy of that filter still sits in
`arb_text` in `crates/content/src/dialogue/tests/line_ids.rs`. It feeds only
`inserting_a_line_never_changes_another_id`, which builds scenes in memory
and never prints or parses them, so the filter protects nothing and hides
text that starts with a bracket from the test.

`crates/content/proptest-regressions/dialogue/tests.txt` also still holds
one seed (`cc 280ef6e9…`), whose shrunk case is the old round-trip bug.
proptest reads that file for the tests of
`crates/content/src/dialogue/tests.rs`, where the one property test left,
`the_games_directives_print_and_parse_back`, makes directives and no line
text.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the engine's
half is done and the test this ticket named is gone, so only the leftover
filter and seed remain.

For Nick: this is a few lines, so it could ride along with the next
engine-pin PR instead of having its own.

## Nick input

None. Nothing the player sees changes.

## Scope

**In:**
- `crates/content/src/dialogue/tests/line_ids.rs`: remove the
  `"a direction"` `prop_filter` from `arb_text`, and the half of its doc
  comment that explains it ("no `(…):` that would read as a direction").
- `crates/content/proptest-regressions/dialogue/tests.txt`: delete the
  stale `cc 280ef6e9…` seed if no remaining test there uses it. It is the
  file's only seed, so delete the file with it.

**Out (do not do):**
- Any engine change; what a voice direction is or how it is written (0752).
- Any other filter of the dialogue tests (`"reserved"` in `tests.rs` is
  needed).

## Implementation steps

1. Make the two edits above.
2. Run `cargo test -p trpg-content --lib line_ids`. If the property fails
   without the filter, the test has found a real bug in the line ids: keep
   the failing seed and say so in the PR; never put the filter back.
3. Run the `run-gates` skill.

## Acceptance criteria

- [ ] No `"a direction"` filter is left in `crates/content`.
- [ ] No seed of the old round-trip bug is left in
      `crates/content/proptest-regressions/`.
- [ ] `cargo test -p trpg-content --lib line_ids` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new: `inserting_a_line_never_changes_another_id` now covers text that
  starts with a bracket.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
