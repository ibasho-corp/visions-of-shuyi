---
id: "1653"
title: "Show damage and falls that happen outside a fight: reactions, charged tiles, shoves, collisions and keg blasts"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1651"]
blocks: ["1444"]
nick_input: none
completed:
---

# 1653 — Show damage and falls that happen outside a fight: reactions, charged tiles, shoves, collisions and keg blasts

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`core` reports HP lost outside a combat's strikes with
`Event::ElementDamage` (overload, blaze, shock, a charged tile, a keg's
blast), `Event::Pushed` with `damage` above 0 and `Event::CollisionDamage`,
and a keg going off with `Event::KegBlew`. Nothing in `crates/ui` handles
any of them:

- **No number.** `Effects::show_events`
  (`crates/ui/src/screens/battle/effects.rs`) makes one only for `Healed`
  and `BurnDamage`.
- **No fall.** `Playback::new` (`playback.rs`) returns `None` when the
  events hold no `CombatResolved`, so a unit felled this way is gone on the
  next frame, with no fade and no "has fallen" line.
- **No blast and no sound.** Tiles a blast changes flash for 0.4 s; that is
  all. `event_cues` (`event_sounds.rs`) knows only steps, casts and heals.

*Seen on `test_kegs`:* move the mage to (4, 4) and cast Fire on the keg at
(6, 4). *Expected:* an explosion, and `-10` on the mage. *Actual:* the
cast sounds, the keg turns into oil and her HP bar drops with nothing to say
why. *From the code:* a Grappler's Shove into a wall costs 5 HP; an enemy
with 5 or less vanishes between two frames.

Shoves are in the game today. The rest comes to players with 1444, which
puts elements and maybe kegs into Act 1's battles, so this goes first.

## Nick input

None. *The agent's starting rules*, recorded in `look-and-feel.md` and the
Completion notes:

- One number per unit and command: everything it lost outside the strikes,
  added up, over the tile where it now stands or fell, in the burn number's
  look. A strike's own damage is never counted again.
- A keg's blast plays the overload's explosion on each of its tiles, all at
  once (Nick's pick for overload, `look-and-feel.md`, *When a reaction
  fires*), with the sound `crit_fire`, until 1666 decides the keg's sound.
- A fall with no fight always fades, also with *Combat animations* off: that
  option is about fights.

## Scope

**In:**
- The numbers, the falls, the blast's burst and its sound, as above.
- All skins: the numbers are in the battle's view, which each skin already
  paints, the Playdate's too. The burst follows its sheet's own rule: none
  at the Playdate's tier or with idle motion off.
- `assets/data/bursts.ron` (public, no private copy) and its format in
  `assets/effects/README.md`; the sound's line in `docs/design/audio.md`.

**Out (do not do):**
- New art or sounds. If the explosion looks wrong on a tile, say so in the
  notes and file a ticket. Sounds of elements, reactions and kegs: 1666.
- When effects start in an enemy's action or a fight, and burnt houses:
  1651 builds the holding place, and this ticket uses it.
- What a cast would do, shown while aiming (1654).
- Numbers and falls the dark hides (1655; either order works), and which
  unit a fight shows falling (1660).
- The rules in `core`. The title, the cinematic shots and the debug tools
  must look as before.

## Implementation steps

Expected size (ADR-0092): about 150 production lines, 250 of tests.

1. Write the failing tests below first.
2. **Numbers.** Rename `PopupKind::Burn` to `Hurt` (same text, color and
   wait for a banner). In `show_events`, sum per unit the `amount` of
   `ElementDamage` and the `damage` of `Pushed` and `CollisionDamage`, and
   add one `HealPopup` for each sum above 0. Take the tile from
   `state.units()`, `state.down()` or `state.fallen()`: `CollisionDamage`
   holds no tile, and a unit hurt and then pushed has left the first one.
   Push them through 1651's holding place, so a number caused inside a fight
   or by an enemy still walking shows afterwards.
3. **Falls.** Let `Playback::new` also return a playback when there are
   falls and no combat: its timeline is the scenes, each `Beat::Fall` and the
   outro. Then the fade, the line, a defeated line's scene before the fall,
   Cancel, held Confirm and banners that wait all come from what exists.
   `stage::view` and `box_view` already return `None` without a bout, so the
   map stays in view. In `BattleScreen::apply` (`mod.rs`):
   - with *Combat animations* off, skip the playback only if it has a bout;
   - give `event_cues` "the playback has a bout", not "there is a playback",
     or the cast's sound is lost;
   - give `with_sounds` a heal only when the playback has a bout, or a phase
     that heals one unit and burns another to death plays `heal` twice;
   - check `ambience` in the same file: the bed is hushed for a fight only.
4. **The blast.** Add `keg: Vec<Touch>` to `MapTouches`
   (`crates/content/src/effect/touches.rs`, and to `named`, which checks the
   sheets), with `keg: [(sheet: "fire", at: Edge)]` in `bursts.ron`: that is
   the sheet `overload` uses. Keep each `KegBlew`'s tiles with their age in
   `Effects`, a tile two blasts reach only once, and show them in
   `touches.rs` as a new `TouchKind::Blast`, a sprite like the others
   (ADR-0038). `map_view/glyph/touches.rs` and `map_view/sprite/touches.rs`
   paint any kind; check the glyph's row for one that isn't `Step`.
5. **The sound.** In `event_cues`, one `crit_fire` for a command that holds
   any `KegBlew`, however many kegs went off, held as the burst is.
6. `cargo shuyi frame-png` pictures (`--count` with `--sheet`) of the case
   above and of a shove that fells a unit. They are shown with the PR and
   never committed (ADR-0146).

## Acceptance criteria

- [ ] On `test_kegs`, the cast above shows the explosion on every tile of
      the blast and `-10` over the mage, and plays one `crit_fire`.
- [ ] A shove into a wall shows `-5` over the shoved unit; into another
      unit, over both.
- [ ] A unit felled by a shove, a blast or a charged tile fades for
      `Timings::fall` with "… has fallen.", with *Combat animations* on or
      off, and a victory's banner waits for it.
- [ ] A blaze set off by a fight shows its numbers after the stage closes.
- [ ] Heal and burn numbers look as before. No GDD part changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `show_events` with each of the three events, with a unit hurt twice
  (one number), one pushed after being hurt, one that fell and one that went
  down; `Playback::new` with one fall and no combat, with a scene before the
  fall, and with neither (still `None`); `event_cues` for a chain of two kegs;
  a heal and a fall in one command play `heal` once.
- Screen, reading the view and the scene (ADR-0038): a shove that hurts and
  one that kills; a blast that hurts one unit and fells another; an enemy
  that burns the last of a fuse, its blast shown after its walk; the last
  enemy felled by a blast; a unit felled by a fire burning out as a phase
  ends; all of it with combat animations off.
- Content: a `keg` touch that names no sheet is refused.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
