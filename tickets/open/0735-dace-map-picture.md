---
id: "0735"
title: Give Dace a map picture of his own
type: content
milestone: M6 Story & dialogue
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"] # without it the Chapter 4 boss is drawn as the generic fallback figure
nick_input: decision
completed:
---

# 0735 — Give Dace a map picture of his own

## Context

Ticket 0734 added conversation openings (`assets/openings/`, ADR-0076):
characters placed on a place and walking there, drawn by the map skins
with their map picture. `ch01_tbc` opens on Dace (character id `rival`)
pacing the study at Veyne Hall
(`assets-private/content/openings/ch01_pacing.ron`).

Dace was a **speaker** (`assets/data/characters.ron`, `speakers`) with no
class when this was written; since 0850 he is a character, an enemy
Shadowblade and the boss of Chapter 4's battle. No row of the map sprite
table (`SPRITES` in `crates/tools/src/map_sprite_import.rs`) names him, so
the private tileset has no picture for him and the sprite skin draws its
`fallback` picture (`units/adventurer_m1.png`), the same one generic units
get, so in the picture look he looks like nobody in particular. In the glyph look he is
his label `Da`, which is fine.

The bought Tiny Tales bundle (ADR-0040, `assets-private/library/
tiny-tales/characters/`) has many walking sheets in the same style as the
units already used (`fighter_male.png`, `church_knight.png`…).

`ch01_tbc` is the last scene of the writer trial's Chapter 1 demo (0914,
0766), so applicant writers see Dace drawn as the tileset's fallback
figure. Noted for 0766, not a blocker: this ticket needs Nick's pick
first.

**The tileset is generated.** `tiny_tales.png` and `tiny_tales.ron` in
`assets-private/game/tilesets/` are packed after the merge (ADR-0141), and
the unit rows come from `SPRITES`. A hand edit of the packed file is lost at
the next pack, so his picture is added to the table.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): it blocks the
Act 1 playtest, and he is added through the sprite table. 0862 (his combat
picture) and 0878 (every placed class has its art) both leave his map
picture to this ticket.

## Nick input

**Decision** (`ask-nick`, before building): pick Dace's map picture from three to five candidates out
of the bought bundle, shown as frames of the opening (`ch01_tbc`'s first
second, picture look), each with the sheet's name and beside his portrait
and his chosen combat picture (the dark knight, `look-and-feel.md`, *Who
uses what*), so that the three match. First candidates, all in the bundle's
`map-sprites-only/`: `human-nobility/Noble_M1` to `Noble_M6`, `Prince_M1`
and `Prince_M2`, and `human-knights/Knight_M1` to `Knight_M8` (each in an
`_A` and a `_B` version). Ask in the same sitting as 0878's picks.
"Describe your own" is an option (another sheet from the bundle). Never a commission, never
drawn by the agent (feedback: no commissions; bought art only).

## Scope

**In:**
- Choosing candidates: walking sheets from `assets-private/library/
  tiny-tales/characters/` with the four facings the sprite skin reads
  (down, left, right, up rows; `walk: true`), for a young noble who took
  a hall that wasn't his (`assets-private/story/characters/` for Dace's
  look; his portrait is `rival`).
- One row for him in `SPRITES`
  (`crates/tools/src/map_sprite_import.rs`):
  `sprite(For::Character("rival"), "<name>", "<path in the bundle>")`, with
  the array's length raised by one. `cargo xtask map-sprite-import` then
  writes the sheet to `assets-private/game/units/<name>.png`, which is
  committed in the private pull request.
- The sheet's name (`"units/<name>."`) in the `private` list of the
  `tiny_tales` credit (`assets/data/credits.ron`, ADR-0051), unless the
  sheet is already there.
- The private pull request and its pin file here (`cargo xtask assets-pin
  --add`, the `content-change` skill, ADR-0135).
- Frames of `ch01_tbc`'s opening and of Chapter 4's battle with the picture,
  looked at (kept in the private repository's `pictures/pr/0735/`, never
  committed here: ADR-0146).

**Out (do not do):**
- Pictures for other speakers (the messenger, the Master of Vows): only
  when an opening places them.
- His class, stats and battles (0850), and his combat picture (0862).
- Committing the packed `tiny_tales.png` or `tiny_tales.ron`, or editing
  them by hand (ADR-0141).
- Changing the opening's walk or the study.

## Implementation steps

1. `cargo shuyi private-assets --library`; look at the candidates and keep
   those with four facing rows like `units/fighter_male.png`.
2. For each candidate, point a `rival` row of `SPRITES` at it, run `cargo
   xtask map-sprite-import` and `cargo xtask tileset-import`, then render:

   ```
   cargo run -p trpg-tools --features private-assets -- shuyi frame-png <out> --scene ch01_tbc --wait 0.8
   ```

   No local hook is needed: `--scene` opens the scene. Show Nick with the
   `ask-nick` skill.
3. Keep the row of his pick, remove the other candidates' sheets from
   `assets-private/game/units/`, and run the two importers again.
   `tileset-import` is only to look: leave the packed files uncommitted, the
   land packs them.
4. Render the opening again, and Chapter 4's battle (`--battle ch04` in place
   of `--scene …`, with him in view); look at both and put them in
   `pictures/pr/0735/`, linked from the PR body.
5. Credit, private pull request, `cargo xtask assets-pin --add`.

## Acceptance criteria

- [ ] `ch01_tbc`'s opening shows Dace with the picture Nick picked, in the
      picture look, and so does Chapter 4's battle; the glyph look is
      unchanged.
- [ ] `SPRITES` has a row for `rival`; the private pull request holds the
      sheet and neither packed tileset file.
- [ ] The PR has the private branch's pin file, and the test
      `every_bought_file_has_a_credit` passes (`cargo test -p trpg-content
      --features private-assets --test it private_assets::`).
- [ ] No picture is committed in this repository.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new: `the_games_table_names_real_ids_once_each_and_one_fallback`
  checks the table's rows, and the sprite skin's character lookup is
  tested. Ordinary gates never read the private art.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
