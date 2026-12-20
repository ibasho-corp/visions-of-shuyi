---
id: "1551"
title: "The bought art's credits test lists Ambient Critters"
type: bug
milestone: M3 Battle UI
model: haiku-4.5 / gpt-6-luna
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
---

# 1551 — The bought art's credits test lists Ambient Critters

## Context

1547 added a credit for ByteWright's *Ambient Critters*
(`assets/data/credits.ron`, `bytewright_ambient_critters`, after *Spell
Circles & Runes*). The test that lists the credits screen's art in
order, `private_assets::every_bought_file_has_a_credit`
(`crates/content/tests/it/private_assets.rs`), was not given the new
title, so it fails on `main`:

```bash
cargo test -p trpg-content --features private-assets --test it private_assets::
```

No gate runs it: the gates never read the bought art (ADR-0040 §5), so
CI stayed green. It is one of the tests a ticket that changes
`assets-private/game/` runs by hand (`run-gates`). Found by 1550, which
ran it for its own edit of that file and left this alone (one ticket,
one PR).

## Nick input

`None.` Verified by the test.

## Scope

**In:**
- Add `"Ambient Critters"` to the expected list in
  `every_bought_file_has_a_credit`, after `"Spell Circles & Runes"`,
  with a comment naming ticket 1547, as the list's other rows have.

**Out (do not do):**
- Changing the credits file or the credits screen's order.
- Running this test in a gate (ADR-0040 §5 keeps the art out of them).

## Implementation steps

1. `cargo shuyi private-assets` (the test needs the bought art).
2. Run the command above and see it fail on the list.
3. Add the row; run it again.

Expected size: 2 lines of test code, no production code.

## Acceptance criteria

- [x] `cargo test -p trpg-content --features private-assets --test it
      private_assets::` passes.
- [x] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system. (It
      changes none.)
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: the test above, which is the fix.

## Completion notes

Added `"Ambient Critters"` (with a comment naming ticket 1547) after
`"Spell Circles & Runes"` in `every_bought_file_has_a_credit`'s expected
list. The test failed on the list before the row (15 passed, 1 failed)
and all 16 `private_assets::` tests pass after it. No deviations, no
follow-up tickets.

GDD: no system change.

Nothing for the playtest: a test's expected list, nothing a player sees.
