---
id: "1721"
title: "Decide: fresher hits, arts you can hear, hits with combat animations off, and footsteps that match the ground"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1715"]
nick_input: decision
completed:
---

# 1721 — Decide: the sounds of hits, arts and footsteps

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Today's sounds
were picked in 0020 and built in 0424 (`docs/design/audio.md`, *Sound
effects*; `assets/audio/audio.ron`;
`crates/ui/src/screens/battle/event_sounds.rs`):

- **Each weapon's hit is one recording,** the same every time. The axe plays
  the spear's (`knife_stab`), which Nick called "ok for now".
- **An art sounds like a plain attack.** `sound_for_strike` knows only the
  weapon, the spell's element and whether it was a critical, for all of the
  more than 30 arts.
- **With Combat animations off, every fight is silent.** `BattleScreen`
  skips the playback at once, and with it every cue. A white star pops for
  each blow that lands, 0.2 s apart, and a miss shows nothing at all. Yet
  the enemy's steps are still heard as it walks up. `options.md` records the
  skip as a starting rule; sound was never asked.
- **Footsteps ignore the ground.** `step_sound` looks at the unit's movement
  type only. A unit on foot plays a dirt, a gravel or a grass step at random
  on each tile, on a bridge, a stone floor or in a river too. Armored and
  mounted steps are one file each. Fliers are silent: two wing flaps were
  shortlisted in 0020 and none was picked.

1715 comes first: it decides the moment of impact these sounds are timed to.

## Nick input

**Decision** (the `ask-nick` skill): one listening page, asked in two
messages. Every stretch can be played once per option, with a **volume
slider per layer** (music, hits, arts, steps). His current picks stay in
every pool.

### First message: fights

**1. Weapon hits**
- **A. Two more takes per weapon,** near the one he picked, never the same
  twice in a row, as the steps on foot already do. Data only.
- **B. A, and light and heavy takes** by how much of the target's HP the hit
  takes. Strong blows stand out, but there are more clips to like, and it
  must not drown out the critical. About 20 lines.
- **C. As now.** Always the same, so always recognized; also the sound heard
  most in the game, repeating exactly.

With it: which of two or three candidates is **the axe's own**, or keep the
spear's.

**2. Arts**
- **A. One short wind-up before any art,** whatever the weapon. Learned once.
- **B. A wind-up per weapon kind.** Fits each weapon better; five clips that
  must feel like one family.
- **C. Only the A and S rank arts get a sound,** so it stays rare, but most
  arts still sound like a plain attack.
- **D. None.**

A to C are about 30 lines: the playback must be told that a strike came from
an art.

**3. Fights with combat animations off**
- **A. The full sounds,** one per blow at the stars' pace, a miss included.
  The Game Boy Advance Fire Emblems keep their hit sounds when a fight plays
  on the map. A long enemy phase gets noisier.
- **B. A small set:** a light hit, the miss and the critical. Calmer, but the
  weapons sound alike.
- **C. Silent, as now.** The quietest, and a miss still gives no sign.

A and B are about 40 lines. Pressing Cancel to skip a fight stays silent in
all three. Ask with it whether a miss also shows a small puff of dust; that
it shows nothing was an agent's starting rule.

**Recommendation:** 1A with an axe of its own, 2B, 3A.

### Second message: footsteps

**4. Steps on foot** (played over a walk across grass, a road, a bridge, a
stone floor and water)
- **A. Only the clear mismatches:** water, wood and stone get their own; grass
  and road keep today's three.
- **B. A set per ground:** grass, road, wood, stone, water, forest, and wet
  or frozen tiles. Minecraft gives each material its own step. Maps sound
  more different, but it replaces the mix he picked, and has the most clips.
- **C. As now.**

A and B are about 60 lines.

**5. Armored and mounted units**
- **A. Two or three more takes each,** so that a walk doesn't repeat one
  clank. Data only.
- **B. A, and the ground's step under the armor or the hoof.** Richer, but
  two sounds a tile. About 15 lines more.
- **C. As now.**

**6. Fliers' wings:** which flap, one per tile or one every other tile, or
none.

**Recommendation:** 4A, 5A, and one flap per tile, quiet.

**Or describe your own**, for each.

## Scope

**In:**
- The page, both messages, and the answers with Nick's words in
  `docs/design/audio.md`: a table row per cue (file, author, source,
  license), the rules in plain words, the open list cleaned up. `options.md`
  (*Combat animations: Off*) and `look-and-feel.md` (*Hits on the map*) if 3
  changes them.
- The build tickets (steps, below), and part 7 of the GDD.

**Out (do not do):**
- Building or importing anything.
- Falls, impact timing, a freeze (1715); elements, reactions and kegs (1666);
  how arts look (1717); places' sound beds. 1330 wants echoing steps in one
  hall: add a line there that the ground's steps are decided here.
- Any clip pitched up or down, even to make a variant.

## Implementation steps

1. **Check where bought sounds can ship from**, before offering them. They
   may never be in this repository. `assets-private/content/` is embedded by
   every build that has the private checkout, so `content/audio/audio.ron`
   can name files under `content/audio/`; a file under
   `assets-private/game/` exists only with the `private-assets` feature, so a
   manifest naming one would fail the gates. Confirm it by reading
   `crates/content/build.rs`, the audio loader (`crates/content/src/audio.rs`)
   and ADR-0117; check that the credits list them and that the public
   `assets/audio/audio.ron` still loads alone. Write the answer in the build
   ticket. 1666 has the same question: reuse its answer if it is done.
2. **Candidates:** first the packs Nick owns, in
   `assets-private/library/bytewright/sounds/pixel-game-sound-effects/`
   (`cargo shuyi private-assets --library`): `slash`, `spear`, `axe`, `bow`,
   `punch`, `flap` and `step_` grass, gravel, wood, stone, water, leaves,
   snow, mud, sand, each with 3 normal, 2 heavy and 2 light takes. Then
   CC0 or CC-BY recordings (`audio.md`'s process), including 0020's two
   flaps. Listen for hum and for other sounds inside a clip.
   `audio.md` rule 2 says effects are free recordings or our own: change it
   if he picks a bought one.
3. Level every candidate as `assets-src/audio/import.py` does; the bought
   steps are much quieter than today's.
4. Build the page as a private claude.ai page. Time the hits as 1715 decided.
5. Ask, record, and file the build tickets:
   - fights: files and `pick: NoRepeat`, the art's cue, and 3's sounds, which
     follow the stars. `blocked_by` 1651 if it is open (it makes the stars
     wait for the enemy's walk). Leave room for timed presses (1092), which
     will want sounds of their own;
   - steps: a table from terrain and tile state to a step sound, in the audio
     data and never in the rules (ADR-0004), with a default; `blocked_by`
     1660 if it is open (it fixes steps that play twice);
   - each says what the Playdate plays and that 1414 moves the cues to the
     engine's player: either order works.

## Acceptance criteria

- [ ] All six answers are in `audio.md` with Nick's words, and its open list
      no longer has the axe and the fliers if he picked them.
- [ ] Every picked clip has its author, source and license there.
- [ ] The build tickets exist, and say which folder bought files go in and
      how that was checked.
- [ ] No bought sound is in this repository.
- [ ] Part 7 of the GDD is updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] `cargo xtask ticket-lint` and all gates in the `run-gates` skill pass.

## Tests required

None (a decision). New cue ids go in `RESERVED` in the tests of
`crates/content/src/audio.rs` until their files are in, or
`every_design_cue_is_in_the_manifest` fails.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
