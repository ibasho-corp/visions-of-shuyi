---
id: "0937"
title: "The itch pages' embed is the frame's shape, so the windowed game has no bars"
type: bug
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: setup
completed: 2026-12-15
---

# 0937 — The itch pages' embed is the frame's shape, so the windowed game has no bars

## Context

Nick, 2026-12-14, playing the web build on its itch.io page: "the itch
page still doesn't have the game fully fill its viewport on both window
and fullscreen". Asked about fullscreen (the bars there come from the
engine's `Fit` snapping to a whole scale when it fills 90 %, engine
ADR-0140, ticket 1320): "ok fullscreen can stay as is but I see no
reason why windowed has black bars".

Why windowed has them: the game's frame is 800 × 512 (a 1.5625 shape,
`shuyi.ron` `targets.web`), and `docs/releasing.md` has the pages' embed
set to **1280 × 720** (16:9, 1.78). `Fit` fills the height (scale 1.406,
1125 × 720) and leaves 77 px of black on each side. An embed of the
frame's own shape fills exactly: **1125 × 720** (same height as now), or
1250 × 800 / 1000 × 640.

## Nick input

**Setup** (about a minute per page, on itch.io): for each itch.io
project that plays the web build (the web demo, the script preview's
page, and the page Nick played on 2026-12-14): **Edit game** →
**Embed options** → **Viewport dimensions**: width **1125**, height
**720** (keep **Fullscreen button** ticked) → **Save**. Then open the
page: the game reaches all four edges of its frame.

## Scope

**In:**
- `docs/releasing.md`: every "embed size to 1280×720" becomes 1125×720,
  with one sentence on why (the frame's shape, 800 × 512).
- `tickets/open/0901-itch-io-publishing.md`: its embed size line
  (1600×1024 is already the frame's shape; keep it, add 1125×720 as the
  smaller choice).
- Completion notes: which pages Nick changed.

**Out (do not do):**
- Fullscreen's bars (Nick: stays as is).
- A frame that grows with the window ("more cells", 1320's rejected
  option).
- Any change to the game's code or the engine.

## Implementation steps

1. Edit the two docs.
2. Ask Nick to do the setup (or confirm he did), list the pages.

## Acceptance criteria

- [ ] No doc gives an embed size whose shape isn't 800:512. (Superseded: the shape becomes 16:9 in 0267, and 1280 × 720 is that shape.)
- [ ] Nick has set the pages (completion notes). (Superseded: no page needs changing.)
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (No system: docs only.)
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None (docs and a page setting).

## Completion notes

**Superseded by 0267** (the game's screen becomes 16:9). Asked to set
the pages to the frame's 1125 × 720, Nick asked why the game doesn't
target 16:9 or 16:10, since 800 × 512 (1.5625) matches no common screen:
"so yes it's a bigger change but it's the right one". He picked 16:9.
With a 16:9 screen, the pages' current 1280 × 720 embed is already the
game's shape, so this ticket's change would have been undone:

- No doc changed. `docs/releasing.md` keeps 1280 × 720, which becomes
  the game's shape when 0267 lands; 0267's scope adds the sentence on
  why and moves 0901's 1600 × 1024 to a 16:9 size.
- Nick changed no itch.io page and doesn't need to.
- Follow-up: 0267 (opus-5.5 / gpt-6.1-sol, high; Nick picks the grid,
  114 × 32 or 128 × 36, first).

GDD: no system change.

Nothing for the playtest: docs only, and the change moved to 0267.
