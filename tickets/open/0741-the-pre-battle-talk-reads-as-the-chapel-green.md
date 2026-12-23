---
id: "0741"
title: "The pre-battle talk's place reads as the green by the chapel"
type: content
milestone: M6 Story & dialogue
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: decision
completed:
---

# 0741 — The pre-battle talk reads as the chapel green

## Context

0732 draws `ch01_prebattle` over the Chapter 1 battle map, empty of units
and darkened, centred on tile (3, 12): "the green by the chapel, where the
party starts" (`docs/design/look-and-feel.md`, *Places behind
conversations*; 0029's table of which scene gets which place).

Chapter 1 playtest round 3 (0804, 2026-10-16), asked whether the empty
field felt right:

> "that's a chapel? I don't get that ambience whatsoever"

**What the frame shows** (`ch01_prebattle` with the bought art, rendered
2026-12-22): grass, dirt roads, the river, two lamps and a ring of cliff,
under a caption that names the chapel. The place doesn't read as a chapel
because there is none:

- The battle map has no chapel tile. The one building near the start is the
  fort tile at (2, 12), drawn as a small ruined stone tower
  (`look-and-feel.md`: "a small round stone tower"). 1318 redrew the map's
  art after Nick's comment, so his answer was about older art.
- The tower sits behind the left portrait. The view stops at the map's edges
  (`Place::scene` in `crates/ui/src/map_view/place.rs`), and here it is
  already at the left and bottom ones, so no other centre in the `@place`
  line brings the tower out.
- No chapel picture has been found yet in the owned packs. Rogue Adventure's
  village sheet has plain houses, and its sanctuary sheet stone platforms and
  stairs. The other packs weren't searched.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): what the frame
shows, and options that can be built. Either order with 1370; once that is
done, the frames have its autumn trees.

The map, the script and the place maps are in the private repository's
`content/` (`assets-private/content/`, ADR-0117): this ticket's changes to
them are a private branch and pull request, and its pin file in this
ticket's PR (`cargo xtask assets-pin --add`, the `content-change` skill).

## Nick input

**Decision** (`ask-nick`), on real frames of the game with the bought
art, picture look only, darkened as in the game. Before offering A or B, find
a chapel picture in the owned packs (step 2); if there is none, say so and
offer the nearest building that can carry it. Options:

- **A. The same field, with the building in sight as a small chapel.** Move
  the view so that the building isn't behind a portrait, and draw that one
  tile as a small chapel. It changes the look only: the tile stays a fort, and
  the bots' numbers stay. Downside: the building sits near the map's edge, so
  the view must be allowed past it in a talk, with something to fill the
  ground beyond, and the tower Nick picked for Harrowby goes. Cost: small to
  medium.
- **B. A place of its own**, as the yard has (0733): a chapel front, with its
  door, a bell and a low wall. Downside: it isn't the field the player then
  fights on. Cost: medium, one small map.
- **C. A chapel building on the battle map.** The player sees it in the fight
  too. Downside: it changes the terrain, so the battle is measured again with
  the bots. Cost: the largest, its own ticket.
- **D. Keep the place and change only the caption**, so that the picture isn't
  announced as a chapel. **Words: needs Nick's OK during the writing pause
  (0766).** The lines that mention the chapel stay the writer's. Cost: one
  line.
- **E. Describe your own.**

Recommendation: B if a chapel picture is found, since the view can be built
around it with nothing behind a portrait; D if none is.

## Scope

**In:** the question; building the answer if it's A (the view and one tile's
look), B (a place map and the scene's `@place` line in
`assets-private/content/dialogue/ch01.dlg`) or D (the caption, in the words
Nick OKs); if C, writing the map change as its own ticket (it touches the
battle and the bots). A new bought picture needs its credit
(`assets/data/credits.ron`, `THIRD_PARTY_ASSETS.md`).

**Out (do not do):** any spoken line of the script (paused, 0766); other
scenes' places; the battle's rules or terrain; the autumn trees (1370);
buying art without asking Nick.

## Implementation steps

1. Render the scene as it is:

   ```
   cargo run -p trpg-tools --features private-assets -- shuyi frame-png <out> --scene ch01_prebattle --wait 3
   ```

2. `cargo shuyi private-assets --library`; look through
   `assets-private/library/` for a chapel (or a small stone building with a
   door, plus a bell) that sits well beside Rogue Adventure's ground.
3. Make the option frames; ask Nick; record the answer in
   `look-and-feel.md` (*Places behind conversations*). Option frames and the
   PR's pictures go in the private repository's `pictures/pr/0741/`
   (ADR-0146).
4. Build A or B (B the 0733 way) or D, or write C's ticket. For A, the tile's
   picture can be a prop of the map's look (`props`, `assets/maps/README.md`),
   if a prop can cover the fort's tower.

## Acceptance criteria

- [ ] Nick picked an option; it's recorded.
- [ ] Built: A or B with a test that the scene's place and view are the new
      ones and the building isn't behind a portrait; D with the caption Nick
      OKed; or C's ticket written.
- [ ] No spoken line changed, and no picture is committed in this
      repository.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration (A, B): the scene's place and centre, and the building's tile
  clear of the portraits, read from the scene, not from cells (ADR-0038;
  `crates/ui/tests/it/places.rs` tests the places today).

## Completion notes

*(Filled in by the session that completes the ticket.)*
