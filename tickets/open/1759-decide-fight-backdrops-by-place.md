---
id: "1759"
title: "Decide: which owned sky and ground each outdoor battle's fights are drawn in front of"
type: design-decision
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1759 — Decide: which owned sky and ground each outdoor battle's fights are drawn in front of

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). A fight is drawn
in front of a backdrop picked by the tile the defender stands on and the
map's light (`Backdrops::in_light`, `crates/content/src/battler.rs`; the
table is `BACKDROPS` and `BACKDROPS_RON` in
`crates/tools/src/battler_import.rs`). Mountains and peaks get the
mountains; **every other tile gets the one field picture**. That was
Claude's starting rule (ticket 0413, `docs/design/look-and-feel.md`,
*Backdrops*), never Nick's choice.

The bought pack, Tiny Tales' *Battlebacks Vol.1*, has 24 pictures: eight
places (two fields, one with a lake behind; meadows; two mountains; a
canyon wasteland; desert; oasis), each at day, dusk and night. The fights
use 6 of them. What it costs today:

- Fights in different battles look like the same place, so a trailer's or
  a store page's fight pictures would share one background.
- Chapters 2, 3 and 4 are lit as `dawn`, which has no pictures of its own,
  so their fights show the noon picture grayed. `look-and-feel.md` still
  says that no light lacks a picture ("*none today*"): that is out of date.
- The day pictures' grass is a bright mint (about RGB 41, 173, 133) and the
  battle map's a dark olive (about 83, 112, 35 in Chapter 1), so each cut
  from map to fight changes the color of the ground. The dusk pictures'
  grass is a third green, a bright lime.
- The sunset pictures are the pack's most striking, and only the two side
  quests lit as dusk show them in a fight.

Already checked: the pack's license lets us modify the pictures ("Assets
can be modified freely to fit the needs of your game"; the private
`library/tiny-tales/licences/`), and all 24 are about 370 KB against
about 100 KB for today's 6, so size doesn't limit the choice.

## Nick input

**Decision** (the `ask-nick` skill), asked with real frames: for each
option, a fight from two or three battles beside that battle's map.

1. **What picks the place behind a fight?**
   - **A. The tile, using more of the pack.** Like Fire Emblem on the GBA,
     whose fight background changes with the terrain: for example the lake
     beside water, meadows on plain, the forest edge by woods, the canyon on
     burnt ground. Downside: the sky can jump between two fights a tile
     apart, and the lake and the canyon may not fit the map around them.
   - **B. The battle, with mountains still overriding.** Like Final
     Fantasy VI, whose fights show the area you are in: each battle names
     one place, so each has a sky of its own. Downside: a fight in the woods
     and one on the road look alike.
   - **C. B, and dawn battles use the low-sun pictures as a sunrise.**
     Downside: dawn and dusk fights then share pictures, three chapters in a
     row are pink, and the map's paler, rose dawn must sit beside them.
   - **D. Keep the one field, and only fix dawn** with the low-sun picture.
     Downside: every fight still looks like the same place.
   - Or describe your own.
   - *Recommendation:* C.
2. **May the pictures' grass be recolored toward the map's?** The day
   ones, and the dusk ones if he picks C or D; shown edited beside unedited. Yes: the cut from map to fight stops changing
   color. No: the artist's colors stay, and so does the clash in every
   option above. *Recommendation:* judge from the frames; it is a plain
   recolor by the importer, as some fighters' pictures already have.
3. If B or C: **which place for which battle**, as a filled-in table for
   him to change: every file of `assets-private/content/battles/`, the
   guards, side quests and three random skirmishes included.

Cost of building A, B or C: about 60 production lines, plus the pictures in
a private pull request; D is a table entry; the recolor is about 20 more.

## Scope

**In:**
- Frames of the real game with the candidate pictures, shown to Nick, never
  committed here (ADR-0146).
- His answer in `docs/design/look-and-feel.md`, *Backdrops* (his words, the
  rule, the table of battles if any), with the out-of-date "*none today*"
  line corrected, and in the GDD's part 07 (*Backdrops*), as the
  `content-change` skill says.
- The build ticket (`write-ticket`), with its cost and what is below.

**Out (do not do):**
- Building it: the build ticket does.
- Indoor, fort and bridge fights: question 5 of 0184 asks them and 0878
  holds the result; the pack has no interior. If 0184 has answers, keep
  them and let them override; if not, say in the message that they are
  asked separately.
- Buying or commissioning art; moving parts in a still picture.
- The map's own lights and colors (`assets/data/lighting.ron`).

## Implementation steps

1. `cargo shuyi private-assets --library`; look at the 24 pictures in
   `assets-private/library/tiny-tales/battle-backgrounds/`.
2. Make the frames: in the local checkout only, put a candidate in place of
   `assets-private/game/battlebacks/fields.png` (or add a `dawn` entry to
   `battlebacks.ron` there), then
   `cargo run -p trpg-tools --features private-assets -- shuyi frame-png
   <out> --battle ch02 ...` up to a fight. Look at each one. Restore the
   private checkout after.
3. For question 2, recolor a copy of the day picture toward Chapter 1's
   grass, and one of the dusk picture toward Chapter 2's.
4. Ask, iterate as he asks, record.
5. Write the build ticket. It needs, for A, more rows in `BACKDROPS` and
   `BACKDROPS_RON`; for B and C, also named sets of pictures by light and
   an optional set named by a battle's file (where the battle's light can
   already be given), refused by the loader when the name is unknown; for C
   and D, a `dawn` entry under `lights`. It must name the other places that
   draw the backdrop: the title's cinematic fights
   (`crates/ui/src/cinematic/combat.rs`) and the Playdate's one-bit stage
   (`crates/ui/src/screens/battle/playdate/stage.rs`), and update
   `assets/battlers/README.md`, the pack's row in `THIRD_PARTY_ASSETS.md`,
   and the test `the_bought_backdrops_have_their_own_dusk_and_night`;
   `crates/tools/src/act1_coverage.rs` reads the table too.
   The backdrop stays a sprite the stage's skin paints (ADR-0038).
6. If 0942 or 0944 (the trailer, the clips) is still open, add the build
   ticket to its text as either order: better done first.

## Acceptance criteria

- [ ] Nick saw frames of real fights beside their maps for each option, and his words are in `look-and-feel.md`.
- [ ] The rule says which picture a fight gets for every outdoor tile and every light in use (noon, dawn, dusk, night), and which pictures are recolored, if any.
- [ ] The line about lights with no picture is true.
- [ ] The build ticket exists, with its size and the places in step 5 (or, if he picked to change nothing, the notes say so).
- [ ] The GDD's part 07 says the decided rule (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] `cargo xtask check-leaks` and all gates in the `run-gates` skill pass.

## Tests required

- None: a decision, its frames and documents. The build ticket has the tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
