---
id: "1662"
title: "Battle panels: Equip opens on a spent spell, the forecast's notes match the strike, and Unit info stops hiding effects"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1662 — Battle panels: Equip opens on a spent spell, the forecast's notes match the strike, and Unit info stops hiding effects

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; nothing was played. Five small places where a battle panel tells the
player something wrong. The rules and the combat numbers are right.

1. **Equip is dimmed when it is needed.** `can_equip`
   (`crates/ui/src/screens/battle/items.rs`) wants two usable choices, and a
   spell with no uses left isn't usable. A mage with no weapon, Fire equipped
   and spent, and Frost unspent has one usable choice, so she can't switch
   and doesn't counter. `docs/design/magic.md`, Example M4, says the player
   equips the other spell and the mage counters with it. Attacking with
   Frost does equip it, so she is stuck only on a turn she doesn't attack.
   `magic_tests.rs` pins the wrong rule: usable `[false, true]`, then
   `assert!(!can_equip(&choices))`.
2. **The effectiveness note ignores the art.** `kind_effect`
   (`forecast.rs`) reads only the weapon kind's trait. Combat takes the
   largest matching multiplier of the trait, the weapon's own `effective`
   list and the art's (`side` in `crates/core/src/combat.rs`,
   `ArtEffect::apply` in `art.rs`). Unhorse on a mounted unit strikes at ×3
   while the note says `Spear ×2 vs Mounted`. Armor Cleave and Skypiercer
   light the `!` with no note.
   Also, the first-effective tip (`effective` in `triggers.rs`) reads
   `s.state`, while the forecast reads the battle after a rider's change of
   mount (`Selection::acting`). A rider who moves, gets off and aims at a
   spear unit can set off the tip for an effect that isn't there.
3. **A reaction's spread that reaches nobody is shown.** `pair_parts`
   (`forecast/reactions.rs`) always writes the rows of `Jump`,
   `HurtAround`, `PushAround` and `Spread`. With `r.others` empty a lone
   Water-marked target hit by Lightning reads `0 to 0 marked Water`.
   Overload does it for a ranged strike with nobody beside the target (in
   melee the attacker is beside it), Swirl when no neighbor can take the
   element.
4. **Unit info hides the newest effect.** `glyph/info.rs` and
   `playdate/info.rs` draw the first two timed effects (`EFFECT_MAX`), and
   `Unit::add_effect` puts the newest last. A unit with two buffs and a fresh
   debuff shows a lowered stat with no reason. The skills list stops at six
   (`SKILL_MAX`) just as silently, though few units will ever have more.
   A skill's cost and a weapon's durability are right-aligned by
   `text.len()`, bytes and not cells, so wide or accented letters shift them.
5. **A living unit's map HP bar can be empty.** The two map painters fill it
   with `hp_fill`, which rounds with no minimum: 1 HP of 30 lights 0 of 14
   pixels, and two tests pin that. The forecast's bars use `lit_fill`
   (0480), which keeps one lit.

## Nick input

`None.` The design documents settle each point. Placing the newest effect
first and writing `+n more` are the agent's choices of layout: name them in
the PR.

## Scope

**In:** the five fixes, in the PC and Playdate skins where both draw it.

**Out (do not do):**
- At which HP the map's bar and the panel's gauge change color: they differ
  (2/3 and 1/3 against 1/2 and 1/4), and both sets are written in
  `look-and-feel.md` as tunable.
- `hp_fill` itself and the panel bars that use it (`paint_hp_bar`, the
  Playdate's panel `hp_bar`).
- Reaction rows for an art's extra strikes (1626) and what debuffs show on
  the map (1643). Any order works.

## Implementation steps

Expected size: about 90 production lines, 200 of tests. Each failing test
first.

1. **Equip.** Add `equipped: bool` to `EquipChoice`, set in
   `equip_choices` from `loadout.equipped`. `can_equip` becomes: some choice
   is usable and isn't the equipped one. `equip_menu` needs no change:
   the engine's `Menu::focused` ignores a dimmed line, so the cursor starts
   on the first usable one. Fix the literal in `lesson_tests.rs`. Turn the
   pinned assertion and its comment in `magic_tests.rs` round.
   `equip_needs_two_usable_weapons` (`item_tests.rs`) stays true for a unit
   with its only weapon equipped: rename it.
2. **Effectiveness.** Move the pick of the largest matching pair out of
   `side` into one public function of `core` that takes the `(tag,
   multiplier)` pairs and the target's tags, and call it from both `side`
   and the forecast. In `forecast.rs`, give each side its winner and where it
   came from: the kind's trait, the weapon's own list, or the art
   (`p.art`, the attacker's side only). On a tie the kind wins, as today
   (`max_by_key` keeps the last of equals: chain the trait last). The Weak
   multiplier stays in `side`: it has no note, as now.
   The note keeps the text `battle.forecast.kind_trait` (`{kind} {trait}`),
   with the art's name (`Words::art`) in place of the kind's when the art
   wins, and the weapon's name when its own list does (no weapon has one
   today).
   The tip teaches weapon kinds, so it stays on `kind_effects`, given
   `t.sel.acting(&s.state)`.
3. **Reactions.** In `pair_parts`, skip those four rows when `r.others` is
   empty. The reaction's name and its other parts stay. The core lists the
   same units for Overload's hurt and its push.
4. **Unit info.** Draw the two newest effects, newest first, and with more
   than two a `+n more` row under them (row 13 on the PC, free above the
   Skills heading; the row after the second effect on the Playdate). With
   more than six skills the PC lists five and `+n more`; the Playdate's
   last page has no limit but the window's end, so leave its skills alone.
   Add the text to `assets/lang/en/ui.ron` with an `{n}` and
   build it in the view (`info.rs`), not in a skin. Use `pen.buf.text_cells`
   for the cost and the durability, as the spell rows do.
5. **Map HP bar.** Use `lit_fill` in `hp_bar` of `map_view/glyph/units.rs`
   (the Playdate map skin uses it too) and of `map_view/sprite/units.rs`.
   Change the two tests that pin 0 pixels for 1 of 30 to 1 pixel. If 1411
   moved the sprite painter, change it where it went.
   The painter is shared: the title's cinematic shots and the debug tools
   draw the same bar and get the same fix.

## Acceptance criteria

- [ ] With Fire spent and equipped and Frost unspent, Equip can be chosen;
      after equipping Frost, the forecast against the mage shows a counter.
- [ ] Unhorse on a mounted unit notes `Unhorse ×3 vs Mounted` and no `×2`;
      Armor Cleave on an armored one has a note.
- [ ] No forecast row reads `0 to 0`.
- [ ] A unit with three timed effects shows the newest and `+1 more`.
- [ ] 1 HP of 30 lights one pixel of the map bar; 0 HP lights none.
- [ ] The session has looked at Unit info with three effects in the picture
      look. No picture goes in this repository or the PR (ADR-0146).
- [ ] No replay or bot record changes; the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `can_equip` with one usable choice equipped, one not equipped,
  nothing equipped, and two usable; the core function with a tie, no match
  and several matches; each of the three reactions with no `others`; a
  dismounted rider aiming at a spear unit sets off no tip.
- UI: Example M4 from the menu to the counter's forecast; the Unhorse and
  Armor Cleave notes; Unit info with 0, 2, 3 and 4 effects and with 7
  skills; a wide-letter `broken` that ends in the same column as `20/20`.
- Snapshot: only the changed Unit info pages. Any other snapshot that
  changes needs a reason in the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
