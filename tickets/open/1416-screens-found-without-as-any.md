---
id: "1416"
title: "Delete every screen's as_any and as_any_mut now that the engine finds any screen on the stack"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: blocked
blocked_by: ["engine#3255"]
nick_input: none
completed:
---

# 1416 — Screens found without as_any

## Context

The third engine-friction sweep (1397) found that every screen copies
`fn as_any(&self) -> Option<&dyn Any> { Some(self) }`, and some
`as_any_mut`: 39 copies in 29 files on 2026-12-22, about 150 lines that
exist only so that `ScreenStack::find`, `Game::screen_mut` and the tests
can find a screen. A screen that forgets them is silently not found.

**Two engine tickets do this job.** engine#3255 plans a blanket supertrait,
and engine#4114 plain upcasting to `&dyn Any`, with no new trait. Whichever
lands first removes `Screen::as_any` and `as_any_mut`. So this ticket is
ready as soon as **either** is in the engine's `tickets/done/`
(`blocked_by` can't say "either", so it names 3255).

**It goes in the pin move's own PR.** The removal breaks the game's build,
so the pin can't move past that commit without this change. An `engine-pin`
session that meets the compile errors ("method `as_any` is not a member of
trait `Screen`") works this ticket in its PR.

Amended 2026-12-22 (full audit): engine#4114, the count and the pin move
were added ([report](../../docs/research/2026-12-22-full-audit.md)).

**No code markers.** The sweep marks no copy: a marker above each
one-line method in 29 files would make `cargo xtask pr-size` warn on
every PR that touches a screen. To find the copies, use
`grep -rn "fn as_any" crates`.

## Nick input

None.

## Scope

**In:**
- Move the pin past engine 3255 or 4114 (`engine-change` skill, §7), if
  it isn't there yet. The break is what makes the copies fail to compile.
- Delete every `fn as_any` and `fn as_any_mut` in an `impl Screen`
  across the game's crates, and the `use core::any::Any` lines that only
  they used.
- Code that reads a screen through `Screen::as_any` uses
  `ScreenStack::find`, or upcasts to `&dyn Any`: `StoryPreview`'s `playing`
  (`crates/ui/src/story_preview.rs`) and several screens' tests.
- Delete the tests that only check that a screen opts in ("opts into
  as_any", in `screens/*/tests.rs`): there is nothing left to opt into.

**Out (do not do):**
- Anything else in those screens.

## Implementation steps

1. Write the engine-friction estimate first: about 150 lines removed and
   0 added.
2. Move the pin, then run `cargo check --workspace --all-targets`: every
   copy fails to compile, which lists them.
3. Delete them, then run the gates.

## Acceptance criteria

- [ ] `grep -rn "fn as_any" crates` finds nothing.
- [ ] Every test that finds a screen on the stack still passes, and the
      only tests removed are the ones that check the opt-in.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new: the existing tests that find screens.

## Completion notes

*(Filled in by the session that completes the ticket.)*
