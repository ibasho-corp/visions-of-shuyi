---
id: "0089"
title: "Decide: the combat picture of a rider on foot"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0089 — Decide: the combat picture of a rider on foot

## Context

Ticket 0083 (2026-11-17) decided that riders can get off their horse and
back on (`docs/design/terrain.md`, *Getting off and back on a horse*). The
rules (0334) and the action menu's line (1455) are done, so a player can do
it now:

- **On the map** the rider shows on foot: the tileset's `on_foot` table
  draws a knight without a horse for every mounted class (0499).
- **In the fight** the same unit is back on the horse. Riders fight as Pixel
  Flag's Paladin on a horse, and nothing in the combat scene reads whether
  the rider is on foot (`look-and-feel.md`, *Who uses what*, the row "A rider
  who got off the horse": "Not decided yet (ticket 0089); the Paladin until
  then").

So the fight needs a side-on knight on foot. Nick picked in 0083: "Horses on
map, knight on foot", meaning a knight from art already owned, recolored in
Tamsin's red (her tabard and saddle cloth are "a clear red", 0446). If
nothing fits, he may buy one.

**Parked: the glyph look's mark.** Nick put it off in 0083 ("defer glyphs.
dont need to block mechanic on it"), and the picture look has since become
the game's look. It is reopened only if Nick asks. Until then the glyph look
has no mark: a rider on foot is told by the info screen, which no longer
lists "Mounted" (`Unit::tags` in `crates/core/src/mount.rs` drops the tag).
He rejected these, so don't show them again: a dot in the corner; a bar over
a mounted unit's letters; four "horse legs" under the letters; a horseshoe in
the top corner; capitals when mounted; a horseshoe behind the letters; a
small horseshoe under them beside a shorter HP bar. His words: "all look like
shit but if you c an make a real horseshoe it might work and dont collide".

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): cut to the combat
picture, now that a player can get off the horse; the glyph mark is parked.

## Nick input

**Decision** (`ask-nick`), with `frame-png` pictures in the picture look: each
candidate as Tamsin on foot, at its size in the game, facing a Hound. Show
today's fight (on the horse) beside them. Expect several rounds.

**Which picture does a rider on foot fight with?**

- **A. A knight on foot from the packs already owned**, two to four
  candidates, recolored in her red. Downside: another artist's knight may
  not match the Paladin's proportions or number of drawn attack frames; say
  which frames each one has (stand, attack, hurt, fall).
- **B. Buy one**, if no owned knight fits. Downside: money, and a wait; its
  own purchase ticket.
- **C. Keep the horse in the fight.** Nothing is built. Downside: the map and
  the fight disagree, as now.
- **D. Describe your own.**

*Recommended:* A, if one has a drawn attack with a lance or a sword.

Also show how it holds for the other mounted classes that a player can field
(one knight for all, recolored per character, is the starting rule).

## Scope

**In:** the candidates and their pictures (throwaway, never committed here: a
`zz_` battle file and an env-var mock in the skin, then reverted); Nick's
words in `docs/design/look-and-feel.md` (*Who uses what*) and `terrain.md`'s
*The look*, which also say that the glyph mark is parked and what the glyph
look does meanwhile; a build ticket for what he picks, and a purchase ticket
if he wants one.

**Out (do not do):** building it; the glyph look's mark (parked); the map
sprites (0499); the rules (0334); how the two sides' look-alike units are told
apart on the map, and the rider's spill into neighboring tiles (0091).

## Implementation steps

1. Read `terrain.md` (*Getting off and back on a horse*), `look-and-feel.md`
   (*Who uses what*, the bought-art rules) and 0083's completion notes.
2. Render today's fight: a rider who got off, attacking and being attacked.
   Open the unit's info screen in the glyph look and check that "Mounted" is
   gone; if it isn't, file a bug ticket.
3. Find side-on knights on foot in the owned art (the private library's
   indexes, e.g. `pixel-flag/INDEX.md`, Shironejiya, Tiny Tales; `cargo shuyi
   private-assets --library`), and render each as Tamsin's combat picture.
   Show game pictures only, never the raw files (ADR-0040).
4. Ask Nick; repeat rounds as he asks.
5. Record; write the build ticket(s) with `write-ticket`. The build ticket
   says how the combat view learns that the rider is on foot (a field of the
   view, read by the skins, ADR-0038) and credits the art.

## Acceptance criteria

- [ ] Nick's answer and words are in `look-and-feel.md` and `terrain.md`;
      `docs/design/README.md`'s row for 0083 names this ticket's result and
      no longer says the combat picture is deferred.
- [ ] Both documents say the glyph mark is parked.
- [ ] A build ticket exists for what he picked, unless he kept the horse (and
      a purchase ticket if needed).
- [ ] No picture, `zz_` file or mock is left in the diff.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (a decision); `cargo xtask ticket-lint`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
