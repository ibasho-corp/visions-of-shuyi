---
id: "1544"
title: Main's Playtest page passes again with Spell Circles & Runes credited
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 1544 — Main's Playtest page passes again with Spell Circles & Runes credited

## Context

Main's *Playtest page* workflow has failed on every push since ticket 1536
(#1077) merged on 2026-12-18. Its `publish` job's step "Check the content
loads with the bought art" fails one test,
`private_assets::every_bought_file_has_a_credit`
(`crates/content/tests/it/private_assets.rs`). 1536 added ByteWright's
*Spell Circles & Runes* (the element marks over units) to
`assets/data/credits.ron` and `THIRD_PARTY_ASSETS.md`, but not to the
test's hard-coded list of the credits screen's art titles, so the list the
content builds no longer equals the expected one. The test needs the bought
art, which only that job builds with, so 1536's own PR stayed green. 1502
fixed an earlier break of the same job.

## Nick input

None.

## Scope

**In:**
- Add `"Spell Circles & Runes"` to the test's expected art titles, in the
  order the credits file gives them (after *Pixel VFX & SFX Mega Pack*).

**Out (do not do):**
- Running this test in PR CI. The job that has the bought art is the only
  place it can run; making PR CI check out the art is a separate decision.
- Any change to `credits.ron` or `THIRD_PARTY_ASSETS.md`: they are right.

## Implementation steps

1. Add the title to the expected list in `every_bought_file_has_a_credit`.

## Acceptance criteria

- [x] `cargo test -p trpg-content --test it private_assets` passes with the
  private assets checked out.
- [x] The GDD part this changes is updated, or the ticket changes no game system (it changes none).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the existing `every_bought_file_has_a_credit`, fixed.

## Completion notes

One line added to the expected list, with a comment naming 1536. Verified
locally with the private assets checked out: the workflow's own command
(`cargo test -p trpg-content --locked --features private-assets --test it
private_assets::`) passes, 16 of 16. Main's failing runs show the
mismatch was this one title.
