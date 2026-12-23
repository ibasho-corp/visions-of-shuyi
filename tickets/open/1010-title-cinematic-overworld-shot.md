---
id: "1010"
title: "Add the overworld shot to the title cinematic"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0036", "0820", "1007", "0063"]
nick_input: none
completed:
---

# 1010 — Add the overworld shot to the title cinematic

## Context

Nick's intro cinematic (ticket 0036) shows "a pan/zoom over a battlefield,
over the overworld, past some characters" and conversation snippets. The
world map only arrives after Chapter 1 (1007,
`docs/design/world-structure.md`), so the first version of the cinematic
(0820) has no overworld shot. This ticket adds it once the world map
exists.

0036 decided it this way (Nick, 2026-10-03, on "leave it out for now"):
"3A but make sure to clearly document in 1010 that it updates the
cinematic". So:

**This ticket changes the title cinematic that 0820 shipped.** It edits
`assets-private/content/cinematics/title.ron` (the private repository's:
the `content-change` skill, with its pin file) and the **Storyboard** table
in `docs/design/title-screen.md` (*Intro cinematic*). Today's storyboard has
**no slot** for an overworld shot: its 12 shots fill the song. Some shot has
to be shortened, replaced or moved to make room. **0063** reworks that same
storyboard with Nick, so where this shot goes and what it takes time from is
settled there, once, and this ticket builds it.

What the code has today:

- **The world map** builds a `WorldMapView`
  (`crates/ui/src/screens/world_map/view.rs`), and `paint` in
  `world_map.rs` hands it to the picture, glyph or Playdate painter by the
  player's look (ADR-0054, ADR-0099). The view always has an army, a cursor,
  a panel and a help line; the shot wants none of them.
- **The cinematic's shots:** `Shot`, `RawShot` and `shot_problems` in
  `crates/content/src/cinematic.rs`; `Built`, `Frame` and their painter in
  `crates/ui/src/cinematic.rs`.
- **Loading order:** the world maps load after the cinematics
  (`crates/content/src/lib.rs`), so the shot's check against the map can't
  run in `shot_problems`; it runs once everything is loaded, as
  `cinematic::check_fights` does.
- **The Chapter 1 demo** plays `title.ron` too, and leaves `worldmaps/` out
  (`crates/content/demo/bundle.txt`), so its copy can't have this shot.
- **The Playdate's title** plays the same file (ticket 1044).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the question of where the
shot goes moved to 0063, and the shot count, paths and build steps match
today's code. **Proposal for Nick:** if 0063 rebuilds the whole storyboard,
its build ticket takes over the `WorldMapPan` shot and this one closes into
it.

## Nick input

None: build the shot where 0063's answer puts it (`title-screen.md`,
*Storyboard*). If 0063's record doesn't say where the overworld shot goes
and what it replaces, stop and say so: don't choose a place. If Nick
dropped the shot there, close this ticket.

No check after merge (Nick, 2026-10-21: he checks only design and the
full Act 1 playtest, 1064). Verification is by tests and `cargo shuyi
frame-png` pictures in the PR; what is left to judge by playing goes
on 1064's checklist: is the
overworld shot long enough, and does it show anything the player shouldn't
know yet (places or paths from later in the story)?

## Scope

**In:**
- Shot kind `WorldMapPan(map: "<world map id>", from, to, zoom)` in the
  cinematic format and player (0817): the world map (its places and roads
  as a new player would first see them, with no army, cursor, panel, list
  or help line) painted in the player's map look by the world map's own
  painters, and shown through 0228's pan and zoom window, like `MapPan`.
- `docs/design/title-screen.md` updated: the **Storyboard** table with the
  new shot and the changed times, the "No overworld shot for now" line and
  the open sub-question removed.
- The shot added to `assets-private/content/cinematics/title.ron` at the
  time 0063 records, with the other shots changed exactly as its table says
  (0820's action list and `Talk` counts re-checked if their shots got
  shorter).
- The demo's and the Playdate's titles keep today's shots in that slot
  (for the demo, a `swap` line in `crates/content/demo/bundle.txt`). The
  Playdate gets the shot only if 0063's answer about the Playdate says so.
- `assets/cinematics/README.md` updated.
- `docs/ROADMAP.md`: the lines on this ticket that say "Nick places it"
  say that 0063 places it, and 0063 comes before 1010.

**Out (do not do):**
- Changes to how the world map screen looks or plays, or to its data
  (1007); its view's optional parts below change nothing on that screen.
- Showing skirmish markers, level markers or anything that depends on a
  save.
- Moving or cutting other shots beyond what 0063 records.
- A zoom between sizes: one whole size per shot (0036).

## Implementation steps

1. Make the army, cursor, panel and help line optional in `WorldMapView`
   (the list already is), and have the three painters skip a part that is
   missing. The world map screen always gives them, so its snapshots don't
   change.
2. Build the shot's view from a campaign as it is when the world map first
   opens, never from a save: only what is unlocked then, without level
   markers and skirmishes. Paint it with `world_map.rs`'s `paint` into a
   buffer of its own, and use that as the pan's picture, as `MapPan` does
   with its map's.
3. Add `WorldMapPan` to the format, the checks (the map exists; `from` and
   `to` are on it; `zoom` is allowed) and the player. The checks against
   the world map run after the world maps have loaded.
4. Add the shot to `title.ron` and change the other shots as 0063's table
   says; update `title-screen.md`; add the demo's and the Playdate's
   exceptions.

## Acceptance criteria

- [ ] Each validator error has a test.
- [ ] Snapshot: the overworld shot at its start and end, in the picture
      look and in the glyph look, kept in the private repository beside the
      other `title_cinematic` snapshots (`content/tests/snapshots/`).
- [ ] The world map screen's own snapshots are unchanged.
- [ ] The shot shows nothing locked at the world map's first opening
      (test: the view is built from a campaign as it is then, not from a
      save).
- [ ] `title-screen.md`'s storyboard table matches `title.ron` shot for
      shot, and no longer says the overworld shot is missing.
- [ ] The demo's bundle loads and its title plays without the shot, and so
      does the Playdate's unless 0063 gave it the shot (tests).
- [ ] The other shots' snapshots change only where the new storyboard
      moved them.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the checks; a view with no army, cursor, panel or help line paints
  in each look.
- Snapshot / integration: the shot through the Harness at fixed music
  positions; the 0819 loop test still passes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
