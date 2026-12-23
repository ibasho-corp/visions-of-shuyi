---
id: "1387"
title: "Decide: the stat icons beside the stat names in the picture look"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1379"]
nick_input: decision
completed:
---

# 1387 — Decide: the stat icons in the picture look

## Context

1379 (question 5, `docs/design/look-and-feel.md`, *Windows (the picture
look)*) decided icons before weapon and item names, from ELV Games'
Rogue Adventure item icons. It mocked stat icons too, ByteWright's
*Quest UI Megapack* stat icons beside Str, Mag, Dex, Spd, Def and Res
(Mov had no match; Res used a water drop). Nick, 2026-11-27: *"yes stat
icons but not these. new ticket."*

The stats (`docs/design/stats-and-combat.md` and the side panel): HP, Str, Mag, Dex,
Spd, Def, Res, Mov, and the weapon lines Atk, Hit, Crit, Avo, AS. Each
needs an icon that reads at 16×16 beside the font, in the style of the
map's art (ELV Rogue Adventure, Tiny Tales) and the chosen windows
(Barely Games' Pixel Quest panels).

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): 1382 is done, so the answer goes
to a build ticket of its own, and the kits no longer need a pin move.

**The kits are in `library/` at the current pin** (`cargo shuyi
private-assets --library`): `barely-games/`, `tiopalada/`, `opengameart/`,
`untied/` and `hypnobius/`. A file this ticket adds to the private
repository goes on a private branch, with its pin file in this PR (`cargo
xtask assets-pin --add`, ADR-0135; the `content-change` skill).

1386, 1387 and 1388 mock up the same windows from the same kits: rebuild
the compositor once, from 1379's completion notes, and ask the three in one
sitting once 1714 (text size) is answered, 1386 (the font) first.

## Nick input

**Decision**, with the `ask-nick` skill over mockups of the side panel
(and the stat screen if one exists) in the picture look, as 1379 drew
them (mockups from bought art stay local,
ADR-0040). Questions:
1. Which icon set (or mix), one icon per stat?
2. Which stats get one: the seven core stats, HP, the weapon lines too?

## Scope

**In:**
- Owned packs first (the audit table in 1379's completion notes: Pixel
  Quest's *Menu Icons* and *Objects Icons Inventory*, Post-Baroque's *UI
  Icons*, ELV's icons, Royal Crown's icons, ByteWright's Pixel Loot),
  then itch.io (hand-made only; no AI-assisted packs), for a full set
  covering every stat.
- The rounds until both questions are answered; the answer and Nick's
  words in `look-and-feel.md`, *Windows (the picture look)*, question 5.
- Any purchase sorted into the private repository's `library/` with its
  licence and recorded in `THIRD_PARTY_ASSETS.md` (price, date, artist).
- A build ticket for the stat icons (`write-ticket`), beside 1382's item icons
  (done).

**Out (do not do):**
- Building the icons (the filed ticket).
- Weapon and item icons (decided by 1379).

## Acceptance criteria

- [ ] Both questions answered by Nick, quoted in `look-and-feel.md`.
- [ ] The build ticket filed.
- [ ] Any purchase recorded and sorted.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
