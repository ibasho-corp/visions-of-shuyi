---
id: "0072"
title: "Decide: when the battle map scrolls as the cursor nears the view's edge"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0072 — Decide: when the battle map scrolls

## Context

Ticket 0449 added arrows at the edges of the battle map's view where the
map goes on past it (`docs/design/look-and-feel.md`, *Arrows at the map's
edges*). Asked whether the scrolling as it is was what he meant ("I guess
it would just happen when you move the cursor past the viewport it
moves"), Nick, 2026-10-21:

> "we might revisit the threshold for when it moves but that should be a
> followup / 00 ticket rather than in this ticket"

Today the camera follows the cursor (`Camera::follow`, the engine's
`shuyi_ui::grid::camera`, which the battle screen imports directly since
1230):
the view scrolls once the cursor comes within **3 tiles** of its edge
(`Camera::MARGIN`), one tile per step, and stops at the map's edge.

No design doc settles this: the 3-tile margin was a technical default.

The zooms are **4×** (a new player's: about 16 × 10 tiles in the map view
of the 1280 × 720 screen) and **2×** (about 32 × 21) since ticket 1522.
Chapter 1's 24 × 16 map scrolls at 4× and fits whole at 2×, so the
question is mostly 4×'s.

**At 4× the margin takes most of the view.** With 3 tiles kept clear on
each side, only about **4 of 10 rows** and 10 of 16 columns are free in the
middle of a map: any longer move up or down scrolls it. Near the map's
edges the outer rows and columns are free too, because the view stops
there. (Counted from the view's size: the last tile across and down is cut,
so a picture may differ by one.) The maps of Chapters 1 to 5 are 16 rows
tall and 24 to 29 wide: at 4× they all scroll both ways, at 2× none does.

The margin is a number the game passes to `Camera::follow`, in two places
of `crates/ui/src/screens/battle/mod.rs` (`BattleScreen::follow` and
`refit`). 1217 moves that code onto the engine's viewport: either order.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the numbers
are today's zooms, with an option E and the playtest question. The options
are shown with `frame-png`, because `cargo shuyi clip` can't record the
picture look. `clip` and `compare` write only GIFs, and a GIF frame with
more than 256 colors is refused (`SH3004`); one frame of `ch01` with the
bought art has 422.

## Nick input

**Decision**, asked with the `ask-nick` skill and pictures (Nick judges
pictures; render with `cargo shuyi frame-png`, the bought art with
`--features private-assets`, Chapter 1 at 4×; the key route is in 0449's
completion notes). For each option, show the cursor walking toward the
right edge. `frame-png` starts capturing after its last step, so make the
walk from one still per key press (the same command with one more `--act
CursorRight` each time), in a row. Where the view glides (option D), add
`--every 0.05 --count 12 --apng` after the press that starts it (`--sheet`
gives the same frames side by side). One scratch build per option. The
pictures stay local (ADR-0146). Offer at least:

- **A. As now: 3 tiles from the edge** (about 4 free rows at 4×; the view
  keeps 3 tiles of look-ahead), like Fire Emblem (GBA)'s map, which
  scrolls before the cursor reaches the edge.
- **B. A smaller margin: 2 tiles (about 6 free rows) or 1 (about 8)**:
  more of the view is used before
  it moves; less look-ahead.
- **C. Only when the cursor would leave the view** (margin 0, every row
  free), as Nick's words read literally. No look-ahead: at the edge you
  don't see what is on the next tile.
- **D. Re-centre on the cursor once it is near the edge** (a jump or a
  quick glide of half a view), like some strategy games' camera. The map
  moves less often, but a lot at once.
- **E. A smaller margin up and down than left and right** (for example 1
  row and 3 columns), since the view is wide and short. More rows are free
  and the look-ahead sideways stays; the two directions feel different.
- **Or describe your own.**

Ask two more things in the same message:

- **The same at 2×?** It matters only on a map bigger than about 32 × 21,
  and none of Chapters 1 to 5's is.
- **Settle it before the Act 1 playtest, or after?** A, B and C are small
  (A is nothing to build); D and E a little more.

Record the answer in `docs/design/look-and-feel.md`, in *Arrows at the
map's edges* (where it now says the view scrolls 3 tiles from the edge),
and update `docs/design/README.md`'s table.

## Scope

**In:**
- Nick's answer, recorded as above.
- If the answer changes the margin or the camera's behaviour: a ticket
  (`write-ticket` skill) that builds it. B and C are game-side: another
  number at both places named in Context. D and E need game code around the
  engine's camera, or an engine change (Nick's OK first, the
  `engine-change` skill): a margin per axis, or a re-centering mode, in the
  grid camera. The build ticket picks one, and says "either order with
  1217" if that is still open.
- Two lines of the `work-ticket` skill that give the same `clip` advice, if
  no earlier ticket has corrected them: `references/live-tuning.md`
  (`cargo shuyi compare out.gif`, for values Nick can't watch live) and
  `SKILL.md` (`cargo shuyi clip out.gif`, the PR's moving picture).

**Out (do not do):**
- Any code. This is a decision ticket.
- The arrows' look (decided in 0449).
- Scrolling with the mouse, a minimap or a whole-map view.

## Implementation steps

1. Render the options as above and look at them.
2. Ask Nick (`ask-nick` skill), one round per answer he asks to see again.
3. Record his words and the rule in `look-and-feel.md`; update the README
   table.
4. Correct the two skill lines: both commands write a GIF, which is refused
   when a frame has more than 256 colors, as the picture look's have. For
   motion, use `frame-png --every --count --apng` or a sheet; to compare
   two values, one `frame-png` picture per value, side by side. If the
   engine at the pin has since given `clip` and `compare` an animated PNG
   output, name that instead. Then run `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.
5. If anything changes, write the building ticket. Only if Nick wants it
   before the Act 1 playtest, give it `blocks: ["1064"]` in its own file
   (never edit 1064's `blocked_by`).

## Acceptance criteria

- [ ] Nick's answer is in `look-and-feel.md` with his words.
- [ ] A building ticket exists if the answer changes the camera, or the
      completion notes say nothing changes.
- [ ] `live-tuning.md` and the `work-ticket` skill no longer send the
      picture look to a GIF.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a decision). The building ticket lists its own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
