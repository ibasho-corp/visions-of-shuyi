---
id: "0095"
title: "Decide: how the lead stands out on the battle map"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: decision
completed:
---

# 0095 — Decide: how the lead stands out on the battle map

## Context

Nick, after watching a new player play Chapter 1 (2026-11-22):

> "The main character battle screen (not duel screen) sprite should be
> more distinctive, either a new sprite altogether or an icon to
> distinguish. Bc currently Tamsin looks more interesting than the bland
> main character"

Today (`crates/ui/src/map_view/sprite/units.rs`): a unit's map sprite
is its character's picture, else its class's. The lead (`lead`, class `exile`) uses `lead_m` → `units/fighter_male.png`
or `lead_f` → `units/fighter_female.png` (private
`assets-private/game/tilesets/tiny_tales.ron`); the exile class also uses
`fighter_male`. Tamsin (`sergeant`, class `rider`) uses
`units/lance_cavalier.png`, a mounted lancer whose frame is 24×24 where the
lead's is 16×20 (`knight_m1.png` is her picture on foot). So part of why she
looks more interesting is that she is bigger. No map skin marks the lord:
`is_lord: true` is data only. The glyph look shows the two-letter
`map_label` (`El`). No boss has a mark on the map either; only a Seize
map's seize point is marked (0488). See `docs/design/look-and-feel.md` (*A
sprite unit's side*). The lead's look must work for both `lead_m`
and `lead_f` and survive renaming (0065).

**Asked with 0091** (how the two sides' look-alike units are told apart), in
one sitting on the same staged frame. Both put marks on the same sprites, so
0091's side question comes first, and this ticket's pictures are drawn on top
of the side rule he picked. The mark must read as the lead's beside whatever
ring, base or recolor every unit then has.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)): the pairing with 0091,
Tamsin's real sprite, and picture-look pictures only.

Bought art only (never drawn by an agent, no commissions):
candidates come from the Tiny Tales bundle
(`assets-private/library/tiny-tales/`) and the other packs bought
(`THIRD_PARTY_ASSETS.md`).

## Nick input

**Decision** (`ask-nick`, with game screenshots made by `frame-png` of
0091's staged frame, in the picture look, at both map zooms (4x, the default,
and 2x), cursor shown). Ask 0091's Question 1 first; if 0091 is already done,
draw on its answer. Options (check each game before citing):

- **A. A new map sprite** for the lead from the bundle (a hero with a
  cape or a distinct color), several picks, male and female.
- **B. A small mark** over or beside the lead: a crown or star icon
  (Advance Wars marks a CO's unit with a badge; Fire Emblem Engage shows
  a mark on the main character's map icon), from the bundle's icon sheet
  (`C_Icons`).
- **C. A colored outline or ground ring** under the lead only. Not offered if
  0091's answer puts a ring under every unit, unless the pictures show the
  two rings clearly apart (shape or size, not only color).
- **D. A and B together.** **E. Describe your own.**

Also ask whether the mark should show on the Playdate's one-bit map.

**Asked last: does a boss get a mark on the map too?** None exists today.
Yes, in the lead's style; yes, a different one; no, the info window and the
objective are enough; or describe your own. 0091 leaves this question here.

The glyph look isn't asked about. *The agent's starting rule:* the lead's two
letters are drawn in a color of their own there, unless he picks something
that carries over (1313 builds it).

## Scope

**In:** the question with real-game pictures; the answer in
`docs/design/look-and-feel.md`, with the boss's; 1313's steps matched to it
(a boss mark, if picked, goes into 1313 too).

**Out (do not do):** any code (1313); drawing art; how the sides are told
apart, and Tamsin's recolor if any (0091).

## Implementation steps

1. Stage the pictures (0091's throwaway `zz_` battle file + `frame-png`,
   never committed; it has the lead, Tamsin, a boss and enemies), and a
   sheet of candidate sprites as game screenshots (never a sheet of the
   raw files, ADR-0040).
2. Ask with `ask-nick`, after 0091's Question 1.
3. Record in `look-and-feel.md`; adjust 1313.

## Acceptance criteria

- [ ] `look-and-feel.md` says how the lead stands out in both looks and
      on the Playdate, that it reads beside 0091's side rule, and whether a
      boss has a mark.
- [ ] 1313 matches.
- [ ] No picture or `zz_` file is committed here.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a design document).

## Completion notes

