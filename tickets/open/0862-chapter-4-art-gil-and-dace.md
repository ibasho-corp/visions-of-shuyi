---
id: "0862"
title: "Chapter 4 art: Gil's face and combat picture"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0850"]
blocks: ["1064"]
nick_input: setup
completed:
---

# 0862 — Chapter 4 art: Gil's face and combat picture

## Context

0850 built Chapter 4's story battle at Veyne Hall and made Gil Parrow
(`prizefighter`) a unit, but not his art, for the reasons 0848 and 0849
split theirs off into 0858 and 0861: his face waits on Nick (he builds
generator faces himself, 0070), his combat picture on a purchase, and it
goes through the private repository (`CLAUDE.md`, *Bought art*;
ADR-0040). Until this lands, Gil speaks with an empty portrait frame and
is drawn by his class's (Brawler's) map sprite and combat picture, which
0878 adds; before 0878, by the defaults.

Dace's combat picture moved to 0878.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
Gil's art only, and the pin file (ADR-0135) in place of the old pin steps.

The picks (`docs/design/look-and-feel.md`, *Faces and combat pictures
for the Act 1 cast*, and the table under *Fighters with no Tiny Tales
art*; the sheets in `assets-private/story/characters/`):

- **Gil**: generator face **B** (slicked-back black hair, a scar over one
  eye, a goatee); combat picture Sagak Art's **"8-Bit Heroes 2:
  Fighter"** (<https://sagak-art-pururu.itch.io/8bitheroes-fighter>),
  bare-chested, gold fist wraps, red sash, drawn at **1.75×** (0070).

0858 and 0861 (both done) went through the same tools: follow them. One
session may do 0866 with this ticket.

## Nick input

**Setup** (before the session starts):

1. **Buy** Sagak Art's "8-Bit Heroes 2: Fighter" ($3, the link above;
   0070: "Nick buys it") and put the download in the private
   repository's `library/` (any folder name; say which).
2. **Build Gil's face** in the Character Generator EX from this parts
   list, and save the eight expressions as the other generator faces
   were saved (`assets-private/game/portraits/keeper/` shows the set).
   His scenes use all five of `neutral`, `happy`, `angry`, `sad` and
   `surprised`.
   - **Gil** (34, `prizefighter.md`): a big adult man; slicked-back
     black hair; a scar over one eye; a black goatee; bare-chested, or
     the plainest sleeveless outfit; a red sash or belt if one fits; no
     hat (face B, 0070).

Verification after that is by tests and `cargo shuyi frame-png`
pictures (built with `--features private-assets`, screenshots only);
no check after merge (the Act 1 playtest, 1064, covers the look).

## Scope

**In:**
- Gil's generator face (`cargo xtask portrait-import --generator`).
- Gil's combat picture at 1.75× (`cargo xtask battler-import`).
- Credits: each file's path in its credit's `private` list in
  `assets/data/credits.ron`, the pack and its artist (Sagak Art) added;
  `THIRD_PARTY_ASSETS.md` rows.
- Push the private branch, `cargo xtask assets-pin --add`, commit
  `assets-private.d/<branch>.rev` (ADR-0135; the `content-change` skill
  has the private pull request around it).

**Out (do not do):**
- Drawing any face or picture (recolours and small edits only, the
  `ascii-art` skill).
- Dace's combat picture (0878) and map picture (0735); anyone else's art; any change to the
  battle, units or script (0850's, 1071's).

## Implementation steps

1. Read `look-and-feel.md` (*Faces and combat pictures for the Act 1
   cast*), the `ascii-art` skill, 0858 and 0861, and how 0706/0413
   imported Chapter 1's art (`tickets/done/`).
2. `cargo shuyi private-assets --library`.
3. Gil's face; his combat picture.
4. Credits and `THIRD_PARTY_ASSETS.md`; push the private branch; add the
   pin file.
5. Render a fight with Gil at Millhaven Road and his join scene
   (`ch04_millhaven_road_victory`, wired by 1071, done) with `cargo shuyi frame-png`
   built with `--features private-assets`, look at them, and fix what
   looks wrong.

## Acceptance criteria

- [ ] With the private assets, Gil has a face in every scene he speaks
      in, and his own combat picture.
- [ ] The private-assets tests resolve his character-specific
      portrait and battler ids; substituting a class default or omitting
      a portrait fails. Ordinary gates stay independent of the bought
      files.
- [ ] The credits test `every_bought_file_has_a_credit` passes, and the
      pin file is in the PR.
- [ ] All gates in the `run-gates` skill pass, the private-assets tests
      included.

## Tests required

- The private-assets tests (`crates/content/tests/it/private_assets.rs`)
  load the new portrait and battler.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
