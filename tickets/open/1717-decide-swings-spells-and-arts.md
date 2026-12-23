---
id: "1717"
title: "Decide: what weapon swings, spells and Combat Arts look like in the fight"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1715"]
nick_input: decision
completed:
---

# 1717 — Decide: what weapon swings, spells and Combat Arts look like in the fight

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The close-up
fight (`crates/ui/src/screens/battle/stage/`) plays drawn bursts from
`assets/data/bursts.ron` (1323 chose them, 1333 built them;
`docs/design/look-and-feel.md`, *Hits in the fight*). Three things still
look alike:

- **Weapons.** `weapons` gives Sword, Spear and Axe the same `spark`.
  The fighters are still pictures that slide to each other, so nothing
  drawn says a weapon was swung.
- **Spells.** `spells` has rows for Fire, Ice and `None` only. Water,
  Lightning, Wind and Oil play the purple `arcane` burst of `None`, a
  starting rule Nick was never shown. Nothing flies either: `flights` is
  keyed by `WeaponKind` (`crates/content/src/effect/bursts.rs`) and holds
  only the bow's arrow.
- **Combat Arts.** `thrown` in `stage/bursts.rs` reads the hit, the
  critical, the heal and the weapon or element, never the art. The game
  has 34 arts (`arts.ron`), five for each rank from E to S and four with
  no rank; an S-rank art looks like a basic attack.

The documents also disagree on an art's name. `look-and-feel.md`
(*Combat screen*) says it "shows at the top", with no exception;
`combat-arts.md` says so only for a boss or a green unit, and
`playback_banner` (`art_list.rs`) skips the player's own units, except
for an overwatch shot, which it always names.

**What Nick has already said** (tell him, so he isn't asked twice
unawares):

- He chose the dense sparks for sword, spear and axe, so an arc is an
  addition and the sparks stay.
- For the bow he turned down a white thrust line ("the thrust line should
  be reversed but all look p bad") and took the flying arrow. A spear's
  thrust is close to that: show it as one candidate, never the default.
- He found several of the pack's effects "weird", and picked Fire's small
  explosion over several rounds: it stays as Fire's landing burst.

**The art is bought.** ByteWright's *Pixel VFX & SFX Mega Pack*
(`assets-private/library/bytewright/effects/pixel-vfx-sfx-mega-pack/effects/`)
has drawn frames, among them `1_combat/slash` (`standard`, `light`,
`heavy`, `cross`, `thrust`), `stab`, `chargeup`, `spinslash`,
`bladestorm`, `dodgeblur`, `icespear`; `6_status_and_movement/dash`;
`2_explosions_and_fire/fireball`; `3_magic/stormbolt`, `stormstrike`,
`windblade`, `arcanemissile`; `4_elements/splash`, `watergun`, `gust`.
*Spell Circles & Runes* beside it has the circles. No effect is named oil,
tar or slick, so oil needs another effect or one of the pack's darker
colorways: say so.

1444 puts the new elements into Act 1's battles, Water and Oil in
Chapter 1 first. This answer is **wanted before it, in either order**:
until the build lands, those spells play the arcane burst.

## Nick input

**Decision** (`ask-nick`), on moving pictures of the real stage in the
picture look, the same Chapter 1 fight in every clip, at the timing 1715
decided. Two messages: questions 1 to 3, then 4 with the first answers in
the clips. Each has "or describe your own".

1. **A sword, a spear and an axe.**
   - A. *(recommended)* An arc over the target for each weapon, just
     before the sparks: a crescent for the sword, a heavy one for the axe,
     and for the spear a narrow crescent, with the `stab` as an
     alternative. Dragon Quest draws a slash on the enemy. Downside: one
     more thing over the target. About 80 lines and 3 sheets.
   - B. A, plus a drawn dash streak behind the striker and an afterimage
     on a dodge. Downside: busier, and speed lines are near what he
     turned down for the bow. About 40 lines and 2 sheets more.
   - C. Sparks only, as now. Free; the three weapons stay alike.
2. **An attack spell.**
   - A. Each element gets its own burst on the target; nothing travels.
     Downside: the caster still only steps forward. Rows and sheets,
     hardly any code.
   - B. *(recommended)* A drawn projectile flies to the target and the
     element's burst lands with it, inside today's 0.3 s wind-up, as the
     bow's arrow does. Pokémon's Ember flies to its target like this.
     Downside: about 8 sheets to choose. About 80 lines.
   - C. B, plus a spell circle under the caster during the wind-up.
     Downside: circle, projectile, flash and burst in about half a second
     may read as clutter. About 40 lines more.
   - D. As now. Free; four of the six elements look alike.
3. **A Combat Art's look.**
   - A. As a plain strike, as now. Free; an S-rank art stays as plain as
     a basic attack.
   - B. *(recommended)* A short charge-up and a bigger or colored arc, the
     same for every art of a rank group (E and D, C and B, A and S; ask
     where the four with no rank go). Downside: a beat more on each art.
     About 60 lines and 2 or 3 sheets. Unique effects for A and S can wait
     until after the Act 1 playtest.
   - C. An effect of its own for each art. Downside: 34 effects to choose,
     most of them for arts few players reach in Act 1.
4. **An art's name, when the player's own unit uses it.**
   - A. *(recommended)* Shown at the top, as a boss's is. Octopath Traveler
     shows the name of every skill. Downside: it repeats what the player
     just picked.
   - B. Not shown, as now. Only a boss's or a green unit's is.
   Either is a few lines.

Ask with question 4 whether an art struck with an element adds that
element's burst.

## Scope

**In:**
- The clips, the rounds, and the answers in `docs/design/look-and-feel.md`
  (*Hits in the fight*, with effect, variant, colorway and size in its
  table, and the starting rule on `arcane` replaced).
- `look-and-feel.md` (*Combat screen*), `combat-arts.md` and `playdate.md`
  saying the same thing about when an art's name shows.
- The build tickets, `blocked_by` this one, and a line in 1444 naming them.
- The GDD's part 7 (`assets-private/gdd/parts/07-look-sound-and-voice.md`),
  through the `content-change` skill.

**Out (do not do):**
- How a hit lands, a critical and a fall: 1715, needed first.
- The cast sounds of Water, Lightning, Wind and Oil (`cast_sound` returns
  nothing for them): 1666. Hit and art sounds: 1721.
- Zooming the stage, animated fighters (0413 decided still pictures with
  motion), and any code-made motion of the still art.
- Code, and importing sheets into the game.

## Implementation steps

1. Read *Particles and small touches* and *Hits in the fight* in
   `look-and-feel.md`, 1715's answer, and 1323 and 1333 in `tickets/done/`.
2. Render the base fight with `cargo shuyi frame-png <out> … --every 0.067
   --count N --gif`: a sword, a spear, an axe, a spell and an art. A
   throwaway local battle file is fine; don't commit it.
3. Make the options with throwaway rows and code on a scratch branch, or
   by laying the pack's frames over the rendered ones at the stage's own
   whole-number zoom. Check that an arc is big enough beside a mounted
   fighter: `slash` goes up to 64 px a frame, before the zoom.
4. Order the elements as the chapters do: Water and Oil, Wind, Ice,
   Lightning. Try `splash`, `washed_off`, `swirl` and `charged` first:
   they are imported already.
5. Ask, iterate, record, then file the build tickets. They likely need
   `flights` keyed by weapon or element, a burst that can play on the
   caster and start before the impact, a direction row by side, and an
   optional look on an art in `arts.ron`, with a test that every id names
   a sheet; a credits row for each sheet; and what the glyph look and the
   Playdate show (today the bursts' reduced tiers show nothing).

## Acceptance criteria

- [ ] `look-and-feel.md` says what each weapon, each of the six elements,
      a spell with no element and an art show in the fight, in Nick's chosen variants.
- [ ] The three design documents agree on when an art's name shows.
- [ ] Build tickets are filed, or none are needed and the notes say why;
      1444 names them.
- [ ] No picture of the bought art is committed (ADR-0146).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (design documents and tickets).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
