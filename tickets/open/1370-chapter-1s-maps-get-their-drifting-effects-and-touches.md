---
id: "1370"
title: "Chapter 1's maps get their drifting effects and touches"
type: content
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1362", "1334", "1547", "1315", "1316", "1550"]
blocks: ["1064"]
nick_input: none
completed:
---

# 1370 — Chapter 1's maps get their drifting effects and touches

## Context

Nick's picks for Chapter 1's one battle, `ch01`, are recorded in
`docs/design/look-and-feel.md` (*Chapter 1's battle: what drifts and what
lives there*, 1362; *Cloud shadows*, 1521), and the systems that show them
are built: 1315 (moving tiles), 1316 and 1550 (drifting effects), 1334 and
1547 (touches and creatures). Only the data is left. No shipped battle uses
the effects or the creatures yet, so this ticket is what first shows them:
worth doing early.

The picks:

- **Drifting effects:** cloud shadows (Nick: "5 A") under `leaves_autumn`,
  the leaves as the effect file is (full strength, no new file). A battle
  file's `effects` is a list painted bottom first
  (`assets/battles/README.md`). The game makes the shadows' frames while it
  runs (ADR-0147), so there is no picture to import or credit. Options'
  *Cloud shade on units* keeps them off the units (`docs/design/options.md`).
- **Moving tiles:** as built (river, swaying trees, lamps), but the trees
  become **autumn trees**: Rogue Adventure's red variant of the same trees
  (bought, already credited), in place of the olive ones, big and half-size.
  The grass stays as it is. Only `ch01.map` used that tileset on 2026-12-02;
  check that this still holds.
- **Creatures:** rabbits, a songbird, a duck and a butterfly, in *Ambient
  Critters*' `forest_autumn` colors, about five in all, two of them rabbits
  (*Claude's starting rule*). 1547 imported and credited all four. No others.
- **No story moment:** nothing changes mid-battle.

The sound beds were 1335's.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): ready to
work, with the tree swap's real place and today's steps for private files and
pictures.

## Nick input

**None:** 1362 and 1521 hold the answers. Nothing to check after merge:
verified by tests and `frame-png` strips; what's left to judge in play goes on
1064's checklist.

## Scope

**In:**
- **The trees (public).** In `assets-src/tilesets/tiny_tales.ron`, look
  `rogue_adventure`, `trees.sheets`: `tree01_s_01_animation.png` and
  `tree02_s_01_animation.png` become `tree01_s_03_animation.png` and
  `tree02_s_03_animation.png` (same folder). Fix the comment above, which
  says "green trees". The half-size trees come from the same sheets.
- **The battle (private).** `battles/ch01.ron` gets two lines:
  `effects: ["cloud_shadows", "leaves_autumn"]` and `critters: {"rabbit": 2,
  "songbird": 1, "duck": 1, "butterfly": 1}`. The duck starts beside water by
  itself (its `by_water`). This goes through the `content-change` skill: a
  private branch and its pin file in this ticket's PR (`cargo xtask
  assets-pin --add`, ADR-0135), never an edit of `assets-private.rev`.

Anything on the map goes in the map scene and is painted by the map
skins (ADR-0038); this ticket only names data the systems already read.

**Out (do not do):** sound beds (1335); the systems themselves;
other chapters; script lines; committing the packed tileset image or its
tileset file (the land packs them, ADR-0141; `assets-pin --add` refuses a
branch that holds them).

## Implementation steps

1. Change the mapping's two sheets. Run `cargo xtask tileset-import` locally,
   only to look at the result.
2. Edit `ch01.ron` on a private branch; add its pin file.
3. Take `frame-png` strips of `ch01`; run the gates with the private content
   checked out.

## Acceptance criteria

- [ ] A content test: `ch01` names `cloud_shadows` and `leaves_autumn`, in that
      order, and exactly the four creatures 1362 picked.
- [ ] The mapping names the two `_s_03` sheets, and a local `frame-png` strip
      shows the red trees, big and half-size, swaying.
- [ ] Neither the packed image nor its tileset file is in the private branch.
- [ ] A test: the chapter's recorded playthrough replays identically.
- [ ] The PR's strips of `ch01` are in the private repository's
      `pictures/pr/1370/`, linked in the PR body (ADR-0146).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Content: the chapter's data loads and names known effects and
  creatures.
- Scene: a map's scene holds its picked effect (read from the scene,
  not cells).

## Lesser targets

The data is the same everywhere; the tiers (1314) decide what plays
(the Playdate shows the map still). GBA: no target.

## Completion notes
