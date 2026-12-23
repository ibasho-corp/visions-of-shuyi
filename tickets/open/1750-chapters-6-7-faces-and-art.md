---
id: "1750"
title: "Chapters 6 and 7 art: Oriel's, Crane's and the undercroft warden's faces, and Oriel's and the warden's combat pictures"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: setup
completed:
---

# 1750 — Chapters 6 and 7 art: Oriel's, Crane's and the undercroft warden's faces, and Oriel's and the warden's combat pictures

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The battle tickets
0852 and 0853 used to import faces that only Nick can make: he builds
generator faces himself, from a parts list (0070).
Chapters 2 to 5 had the same clash and split the art off (0858, 0881, 0861,
0862, 0866). This ticket does it for Chapters 6 and 7, so those battles
don't wait and Nick builds these faces in the same sitting as the ones still
open.

Oriel speaks in `ch06.dlg`, `ch07.dlg` and `ch08.dlg`, the other two in
`ch07.dlg`. None has a portrait yet. The picks
(`docs/design/look-and-feel.md`, *Act 1's new cast*; 0070's Completion notes; the sheets in `assets-private/story/characters/`):

| Who (id) | Face | Combat picture (Shironejiya, 1.25×) |
| -------- | ---- | ----------------------------------- |
| Oriel (`battlemage`) | generator | the court mage, `m_s_mage_middle_m01`, hair recolored gray |
| Crane (`vowmaster`) | generator, plus a spectacle rim the agent adds | picked in 0040, but he doesn't fight in Act 1: **not now** |
| The warden (`undercroft_warden`) | generator | the blue-armored knight, `m_s_val` |

`m_s_mage_middle_m01.png` and `m_s_val.png` are **not** in the private
repository's `library/shironejiya/monster_s/` (16 files, checked on
2026-12-22).

The warden gets a face by Nick's rule for bosses, "Only if they speak"
(0070). Her sheet asks for speech outside the fight, and she speaks in two
scenes before it.

**Either order with 0852 and 0853 works.** All three ids are already
speakers in `characters.ron`, so the faces show as soon as they land. Until
then a battle built first uses the class's art and an empty portrait frame.

## Nick input

**Setup** (before the session starts), best together with the faces of 0881,
0862 and 0866: build each face below in the Character Generator EX. Save
the eight expressions as for the other generator faces
(`assets-private/game/portraits/keeper/` shows the set).

The generator has no old body, robe, hood, scarf or glasses, and its gray is
a little purple and it has no white (found in 0861). So pick the shapes; the
agent recolors the hair. Part names are the generator's; where several are
named, take the one that looks best.

- **Oriel** (41, tired, thin): Adult Male; hair `medium_a…`, untidy, gray;
  beard `jaw_a` (stubble), gray; eyes `droopy_a` or `narrow_a`; outfit
  `traveller_a` or `commoner_…` in gray with gold trim; no hat. His scenes
  use `neutral`, `sad` and `surprised`.
- **Crane** (67, long pale face, mild smile): Adult Male; hair `long_a…`,
  swept back, the lightest color there is; beard the fullest `full_…`, same
  color; eyes `narrow_a`; outfit `commoner_a` in near-black with a silver
  trim; no hat. Leave the eyes clear of hair: the spectacles go there. His
  scenes use `neutral` and `happy`.
- **The warden** (52, a tall, strong, gentle woman): the biggest adult
  female body; graying hair tied back (`bun1_…` to `bun4_…`); eyes
  `droopy_a` or `round_a`; a `soldier_…` outfit in blue; no hat. Her scenes use `neutral` and `sad`.

If the Shironejiya site doesn't open for the session, also save the two
pictures from <http://hi79.web.fc2.com/material/monster_s/> into
`library/shironejiya/monster_s/`.

No check after merge: tests and `cargo shuyi frame-png` pictures (built with
`--features private-assets`) verify it, and 1064 covers the look.

## Scope

**In:**
- The generator faces (`cargo xtask portrait-import <sheet> <id>
  --generator`), with the hair recolors and Crane's spectacle rim.
- Oriel's and the warden's combat pictures: rows in `BATTLERS`
  (`crates/tools/src/battler_import.rs`), then `cargo xtask battler-import`.
- Credits: the new paths in the `private` lists of `assets/data/credits.ron`
  (the generator's faces under Tiny Tales, the pictures under `shironejiya`),
  the rows of `THIRD_PARTY_ASSETS.md`, and the download noted in the
  library's `shironejiya/terms.txt`.
- The Chapter 1 demo leaves the new files out
  (`crates/content/demo/bundle.txt`), as for `greywater_prior`.
- 0852 and 0853, if still open: a line that the art has landed, where they
  say "until it lands". (They, 1069 and 0184 already name this ticket.)

**Out (do not do):**
- The battles, maps, units, scripts and music (0852, 0853).
- Crane's combat picture: the ticket that first makes him fight.
- Drawing a face or picture (recolors and small edits only, the `ascii-art`
  skill); map sprites (the class's); other speakers with no name of their own.
- The one-bit versions (1069).

## Implementation steps

1. Read 0070's and 0861's Completion notes, the `ascii-art` and
   `content-change` skills, and `look-and-feel.md`'s part above. Then
   `cargo shuyi private-assets --library`.
2. If the two pictures are missing, get them as 0861 did (a plain download
   from the site, after asking Nick; the file names are 0070's and weren't
   checked on the site again).
3. Import the faces. Recolor hair by exact colors, as 0861 did for the prior,
   and look at each expression at the game's size.
4. Import the pictures. Oriel's gray hair is a `Tint` like
   `RED_HAIR_TO_WHITE`; check that it changes nothing but the hair.
5. Credits, demo list, private pull request and pin file.
6. Look at a scene of each speaker with `frame-png`, and at Oriel and the
   warden in a throwaway staged battle. Fix what looks wrong. Pictures are
   shown with the PR and never committed (ADR-0146).

## Acceptance criteria

- [ ] With the private assets, Oriel, Crane and the warden show a face of their own in every scene they speak in.
- [ ] Oriel and the warden have their own combat picture, not their class's.
- [ ] `every_bought_file_has_a_credit` passes, and the demo's export holds
      none of the new files.
- [ ] 0852 and 0853, if still open, say that the art is in.
- [ ] The private pull request is linked and its pin file is in this PR.
- [ ] The ticket changes no game system, so the GDD needs no edit.
- [ ] All gates in the `run-gates` skill pass, the private-assets tests
      included.

## Tests required

- Private-assets tests (`crates/content/tests/it/private_assets.rs`), modeled
  on `chapter_three_speakers_have_their_own_faces_and_the_prior_his_picture`:
  each new face, for every expression its scenes use, and both combat
  pictures come from the private files under the character's own id. A class
  default or a missing face fails.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
