# Magic and healing

Decided: 2026-09-25
Source: ticket 0004

## Nick's words

> **Q1. Should there be magic, and what kind?** "I think we can combine
> aspects of all of these. Personally I don't like magic as taking a weapon
> slot. Probably what we can do is, for first 2 tiers of magic classes, they
> can still bring 3 weapons (provided they have enough skill in those weapons)
> to battle but afterwards in advanced class tiers they have to rely on their
> innate magic spells. Then it can be number of uses per battle based (not MP
> but not aesthetically a weapon either). [...] Fortunes Weave also does a good
> job showing at the beginnning of the battle the recommended strategy like
> stun this monster or use this trebuchet etc. When facing a unique enemy [...]
> we can show that as well."
>
> **Q2. Healing:** "Potions are available in the pack. But there should be
> classes specializing in white magic as well. And healing should give xp. And
> white magic will also be innate to whoever learned it. Not occupying a
> weapon slot since they'll eventually lose them."
>
> **Q3. Flavour (what is magic in this world?):** "Defer to story bible"

Follow-ups:

> **Spell uses:** "A: Uses per spell (Recommended)" (each spell has its own
> uses counter, refilled every battle).
>
> **Learning spells:** "C: Class + personal (Recommended)" (the class gives
> the basic list, kept after class change; each named character adds 1–2
> personal signature spells).
>
> **Keeping class spells** (2026-09-27, reviewing ticket 0309's PR): "they
> should only keep the class abilities if they master the class. If they
> class change without mastering it should be ephemeral."

> **Casting on the battle screen** (2026-10-01, ticket 0410): "one cursor
> [...]" (one cursor steps through everything a spell can be aimed at).

So: magic is **innate spells**, never items in the 3-weapon loadout. Each
spell has **uses per battle** that refill at the start of every battle.
Magic classes carry weapons in their first two tiers and **only spells from
tier 3 on**. **White magic** (healing) belongs to healer classes, works the
same way and gives EXP. Spells have **no elements** and there is **no magic
triangle** (*No elements*, below). What magic *is* in the world is decided by
the story bible (0701).

Numbers marked *tunable* are starting values Claude chose; balance tickets
may change them without asking. Rules marked *Claude's starting rule* fill a
gap in Nick's answers, and Nick may veto them. Unmarked rules are Nick's. All
numbers are FE-sized, like `stats-and-combat.md`; ticket 0013 kept that
scale.

## Spells, not tomes

- A **spell** is an innate ability a unit knows. It is **not an item**: it
  doesn't take a loadout slot, can't be bought, sold, traded or put in the
  stock, and has no durability.
- Each unit has a **spell list**, made of:
  - **class spells:** each class has a list of `(level, spell)` pairs. The
    unit learns a spell when it reaches that level in that class, or when it
    enters the class at or above that level. A class's spells are **kept
    after a class change only if the unit mastered that class** (Nick,
    2026-09-27; the same rule as class actives in `progression.md`).
    Leaving an unmastered class leaves its spells behind; they come back if
    the unit returns to the class, since its class level is saved. Promotion
    always keeps them, because promoting needs the class mastered. The spell
    lists themselves are set by ticket 0005.
  - **personal spells:** each named character may have **1–2 signature
    spells** of their own (character data, chosen when the cast is written
    in 0701, with numbers set by 0005 or a balance ticket). They can be
    learned at a set level or known from the start. They belong to the
    character, not a class, so a class change never removes them.
- Every learned spell can be used in battle. There is no "equip N spells"
  limit (*Claude's starting rule*; revisit if lists get long).
- Any unit whose class or character grants spells can cast. Magic classes
  are just the classes whose lists are mostly spells.

## Magic classes and weapon slots

- Every class has a `weapon_slots` value, **3** by default.
- **Magic classes** (black magic and white magic lines) have 3 weapon slots in
  **tiers 1 and 2**, and can wield weapons their class allows as usual (rank
  requirement from `weapons-and-items.md`).
- From **tier 3** on, magic classes have **0 weapon slots**: they fight only
  with spells. They keep their armour and accessory slots.
- When a unit is promoted into a 0-slot class, its weapons go back to the
  party stock (*Claude's starting rule*).
- This means the class tree in 0005 needs **at least 3 tiers for the magic
  lines**. How many tiers the other lines have is up to 0005.

## Uses per battle

- Each spell has `uses` (its maximum). A unit tracks `uses_left` for every
  spell it knows. **All spells refill to full at the start of every battle.**
  Uses left over never carry between battles.
- A spell learned in the middle of a battle (a level up or a class level
  up) has its **full uses at once** and can be cast in that battle (Nick,
  2026-11-07, ticket 0609). Spells the unit already knew keep the uses
  they have left: a level up refills nothing.
- Casting spends **1 use per combat or cast**, no matter how many strikes the
  combat has (*Claude's starting rule*: a mage who doubles doesn't spend two
  uses). That covers attacking, countering, healing, and casting at a keg.
- A spell with `uses_left == 0` can't be cast, and can't be used to counter.
- Uses are fixed per spell (*tunable*). Growing uses with Mag or level is not
  planned (it would be a balance ticket).

## Attack spells in combat

An attack spell fights like a weapon with `damage_type = Magical`, and uses
every formula in `stats-and-combat.md` and `weapons-and-items.md`:

```
power      = A.Mag + spell.might * eff_mult
mitigation = B.Res + terrain_B.defense
damage     = max(0, power - mitigation)
hit        = clamp(spell.hit + A.Dex * 2 - avoid_B, 0, 100)
crit       = clamp(spell.crit + A.Dex / 2 - B.Dex / 4, 0, 100)
```

- **Range** comes from the spell (`min_range`, `max_range`). The starter
  attack spells are range 1–2, so a caster can counter at either distance.
- **Attack speed** (*Claude's starting rule*): spells weigh 0 and have no
  rank, so `as_bonus = −max(0, armour.weight − A.Str / 5)`. Armour weight
  would still slow a caster down, but the caster classes wear only cloth
  (weight 0; 0073).
- **Strikes:** extra strikes from Speed work the same as with weapons (up to
  4). They cost no extra uses.
- **No broken state, no weapon-type trait, no Combat Arts** for spells
  (arts are ticket 0014; spell arts aren't planned).
- **Counters (equipped attack):** a unit's *equipped* attack is either one of
  its weapons or one of its attack spells. It counters with that, following
  the normal counter rules (range, uses left). Choosing a spell to attack
  equips it, and changing the equipped weapon or spell from the unit menu is
  free, as with weapons. A unit with 0 weapon slots and no usable attack spell
  can't counter.
- **Weapon EXP:** casting gives no weapon EXP, because spells have no rank
  (*Claude's starting rule*). Unit EXP for casting follows 0005.

## No elements

Decided: 2026-12-30
Source: ticket 1768

Spells, arts, weapons, units and tiles have **no element or type of any
kind**. Fire, Frost and Cinder Oath are plain magic damage with a flame's or
an ice shard's look and sound, which no rule reads. No enemy is weak to a
spell, resists it or heals from it, and no spell changes the map.

Nick:

> "elements were a mistake. Undo them. Cut them out, rm all of the work we
> did for it. u can keep a historical branch or fork with them but otherwise
> I want them gone. From our past work and future tracks. They are just not
> good."

Asked whether the game's first fire and frost magic stays (burning forests,
freezing water, the two elemental enemies): **"Remove every trace"**, the
option that read "Everything above goes, and spells have no type at all: no
terrain changes, no weaknesses, and the Fire and Frost Elemental enemies are
removed too."

Asked whether powder kegs go too: **"no burning forests. no kicks. fuse,
cross blast, breaking fences can stay"** (*Powder kegs*, below).

The old rules and their code are kept on the branch `archive/elements`, in
the game's repository and in the private one.

## Battle notes (strategy hints)

Nick asked for this, modelled on Fortune's Weave. A battle may define
**battle notes**: short lines that recommend a strategy, e.g.
`Spears are strong against riders.`

- Notes are shown **at the start of the battle**, before the first Player
  Phase banner (after Preparations, if there is one), and can be read again
  from the map menu's `Objective` page.
- A battle with a unique enemy should have a note about it. Each note may
  name the units it is about, so the screen can highlight them.
- Notes are chapter data, written with the chapter's content.

How it works for now (0411; all *Claude's starting rules*, Nick may veto):

- The notes come up in a `BATTLE NOTES` box before anything else in the
  battle (a turn-1 scene and the first-battle tip wait for it). Only
  Confirm closes it. Retry and `Restart Battle` show it again.
- The box is in the middle of the map. If a unit it is about would be
  hidden under it, it goes to the top of the map instead (or the bottom).
- While the box is up, and while the `Objective` page is open, the units
  the notes are about blink: their two letters swap colours with the tile
  behind them, 0.4 seconds on, 0.4 off.
- The `Objective` page shows the objective and the turn, then `Battle
  notes` and the same lines.
- A battle has at most 5 notes of at most 120 characters each, so they
  always fit on screen.

## Powder kegs

A **keg** is a barrel of powder on the map: it blocks its tile, and it blows
up a few enemy actions after its fuse is lit. Kegs are on **some maps only**
(Nick: "its ok but we shouldnt have on every map just some"), **at most 4**
on a map, placed by the battle's file. Numbers are *tunable*.

- **Lighting the fuse.** Casting an **attack spell at the keg's tile** lights
  it. The cast costs 1 use, ends the action and equips the spell, as an
  attack does. It never sets the keg off at once, and it gives no EXP (*the
  agent's starting rule*). A keg isn't a unit: nobody attacks it with a
  weapon (*the agent's starting rule*).
- **The fuse counts enemy actions: 3.** Only actions of the Enemy phase
  count, not the player's, a beast's or a green unit's, and not the action
  that lit it (*the agent's starting rule*). So it goes off during the
  enemy's turn, at the end of the third action. A lit fuse stays lit.
- **The blast is a cross**: the keg's own tile and **2** tiles each way,
  each arm stopping at a wall. A wall is a tile nothing can enter; water and
  peaks don't stop it (*the agent's starting rule*). It does **10** to every
  unit in it, on either side; Def and Res don't reduce it, and it can kill
  (*the agent's starting rule*).
- **Another keg in the blast goes off next**, and that arm of the blast
  stops on it (*the agent's starting rule*).
- **The blast breaks fences**: a barricade it reaches is broken
  (`terrain.md`, *Barricades, doors and ledges*; 0337 builds barricades).
- **Enemies keep out of a lit keg's blast** when they move. Its tiles are
  tinted on the map while the fuse burns.
- **A keg can't be kicked or moved** (Nick: "no kicks"), and its blast leaves
  the ground as it was (Nick: "no burning forests").

## Pushes and collisions

- A unit pushed into a **blocked** tile (off the map, another unit, terrain
  it can't enter) stays put and takes **5** collision damage (*tunable*, not
  reduced by Def or Res). A unit it is pushed into takes it too, and either
  can fall (Nick, reviewing ticket 0311's PR).
- The Grappler's Shove follows this rule (`progression.md`). No spell pushes.

## Casting on the battle screen

Built by ticket 0410. What Nick decided is marked; the rest is *Claude's
starting rule* or look, for Nick to judge at the sign-off.

- **`Magic`** is in the action menu of every unit that knows a spell, under
  `Attack`. It can be chosen when some spell has something to be cast on
  from where the unit stands. The menu opens on `Magic` only when a spell
  reaches an enemy (*Claude's starting rule*: a keg to light or an ally to
  heal doesn't pull the cursor off `Wait`).
- **The spell list** shows every learned spell: `Fire    6/10  Mt5 Hit90
  Rng1-2`, `Heal    8/8   HP+10 Rng1`. A spell with no target from there is
  dimmed, and so is one with no uses left.
- **A spell active is a line of the list** (Nick, 2026-10-12, ticket 0442:
  "Spell actives in spell list"). After each attack spell comes a line for
  each spell active the unit has: `Fire`, then `Fire + Overcast  +1 use`.
  It is cast at enemies only, and is dimmed with the reason when the spell
  can't pay for it (`1 uses left`). See `combat-arts.md` → *The arts menu
  and the forecast*.
- **One cursor for everything the spell can target** (Nick). After a spell
  is chosen, the cursor steps through its targets in reading order (row by
  row, left to right): enemies and kegs alike for an attack spell, hurt
  allies for a heal.
  - On an **enemy**: the attack forecast, as for a weapon, with the spell's
    uses where a weapon's durability goes. Enemies the spell can hit are
    tinted red, like attack targets.
  - On an **ally** (a heal): `Heal on Rex: HP 10 → 25` over the help bar,
    and the allies it can heal tinted green.
- **Pointing at an enemy** with a caster selected (ticket 0430) walks to a
  tile the spell reaches it from and opens the forecast of the equipped
  spell; left / right swap spells. The rules are in `turn-structure.md`
  (*Pointing at an enemy*). A keg is still cast at from `Magic`.
- **Pointing at a hurt ally** with a healer selected (Nick, 2026-10-14,
  ticket 0451) walks to the closest tile any of its heals reaches that ally
  from and opens the list of its heals; the chosen heal's preview opens on
  that ally, and up / down change the ally. Potions are not used this way.
  The rules are in `turn-structure.md` (*Pointing at an ally*).
- **The unit info screen** marks an equipped spell `E`.
- **`Equip`** lists the unit's attack spells after its weapons; a spell with
  no uses left is dimmed.

## White magic (healing)

- Healing spells are innate spells like any other, but with no combat: they
  can't counter.
- **Healer classes** specialise in white magic (their class lists are mostly
  healing spells). They follow the same weapon-slot rule as other magic
  classes: 3 weapon slots in tiers 1–2, and 0 from tier 3 on (Nick: "they'll
  eventually lose them").
- **Potions stay** in the shared battle pack (`weapons-and-items.md`).
- Heal rule:

```
amount = min(spell.heal_power + A.Mag, target.max_hp - target.hp)
```

- Target: an ally (Player or Ally faction, for a player caster; same side
  for an enemy caster) within the spell's range whose HP is below max. The
  caster can't target itself (*Claude's starting rule*, as with FE staves).
- A heal always works: no hit roll and no counter. It spends 1 use and
  **ends the action**. Event: `Healed { target, amount }`, where `amount` is
  the HP actually restored.
- **Healing gives the caster unit EXP** (Nick). The formula is set by 0005
  and implemented in 0601 (`exp_for_heal`).

## Spell stats

Every spell has:

| Field | Meaning |
| ----- | ------- |
| `id`, `name` | |
| `kind` | `Attack` or `Heal` |
| `might`, `hit`, `crit` | Attack spells only |
| `heal_power` | Heal spells only |
| `min_range`, `max_range` | Tiles (Manhattan distance) |
| `uses` | Uses per battle |
| `effective` | Extra `(tag, multiplier)` pairs, as for weapons (usually empty) |
| `look` | Which picture and sounds the spell has in a fight. No rule reads it |

### Starter spells (*tunable*)

| Spell | Kind | Mt / Heal | Hit | Crit | Rng | Uses |
| ----- | ---- | --------- | --- | ---- | --- | ---- |
| Fire | Attack | 5 | 90 | 0 | 1–2 | 10 |
| Frost | Attack | 4 | 95 | 0 | 1–2 | 10 |
| Force | Attack | 6 | 80 | 5 | 1–2 | 8 |
| Heal | Heal | 10 | — | — | 1 | 8 |
| Mend | Heal | 20 | — | — | 1 | 4 |

Which classes learn which spell, and at what level, is ticket 0005.
Whether each one appears in Chapter 1 depends on the roster (0009 and 0803).
Personal signature spells are added when the cast is written (0701).

### Personal signature spells (*tunable*)

Asked in ticket 0803 (2026-10-11) whether Rue and Maud have theirs in
Chapter 1, Nick left the first pick to Claude: "idk how powerful they are
like should they be spaced out or are they planned to be upgradeable or
something that's a game balance lever so I'll leave the first pick to you
and I can tell you if they're OP or something and need to be left to
later". So both are **known from the start**, as their sheets say, with
*Claude's starting numbers*, for Nick to judge in the playtest (0804):

| Spell | Whose | Kind | Mt / Heal | Hit | Crit | Rng | Uses |
| ----- | ----- | ---- | --------- | --- | ---- | --- | ---- |
| Cinder Oath | Rue | Attack | 9 | 80 | 0 | 1 | 3 |
| Vigil Light | Maud | Heal | 6 | — | — | 1–2 | 5 |

Cinder Oath hits nearly twice as hard as Fire, but only the next tile, less
surely and 3 times a battle. Vigil Light heals a little over half of Heal,
from 2 tiles away. Whether signature spells grow stronger later isn't
decided.

Nick, after playing Chapter 1 (2026-10-14, ticket 0804): "seem ok other than
cinder oath concern I raised", and on Cinder Oath: "Rue's skill is range 1
really? seems a bit weird what is the flavor here? why should mage special
skill be range 1?" So **Vigil Light stays as above**.

#### Cinder Oath: range 1, no counter

Decided: 2026-10-15, ticket 0056. Asked with the flavor (Rue swore the vow
standing in the Ashfields fire with burned hands, so it is close and
desperate; her Act 2 spell Kept Promise reaches 1–3) and four choices:
keep range 1, range 1–2 like Fire, range 1 with no counter, range 2 only.
Nick: "C, but only because of flavor, and it should get upgraded later in
the game after some personal arc or a support level increase".

- **Range 1, and the enemy can't strike back** at a Cinder Oath attack,
  like the Guard Break art (`stats-and-combat.md`): the defender's side of
  the forecast shows `—  no counter`. Standing next to the enemy is still a
  risk on its next phase.
- The other numbers stay as in the table above (9 might, 80 hit, 3 uses).
- **She can't counter with it either** (Nick, playtest round 3,
  2026-10-16, replacing 0317's starting rule that she could): "She
  shouldn't counter with it either". Built by ticket 0318: when an enemy
  attacks her with Cinder Oath equipped, the forecast shows she doesn't
  strike back. *Claude's starting rule:* she doesn't switch to another
  attack to counter; she just doesn't counter, as with a broken weapon.
- **It gets upgraded later in the game**, after a personal arc or a support
  level (Nick). The upgrade is her Kept Promise (range 1–3, lower hit, her
  sheet). *Open:* what triggers it (a story beat, a support level, or
  something else), and whether Kept Promise also stops counters. Nick
  (2026-10-15): "we'll iterate it later, it might be a story beat, or a
  support level, but until we have ch1 playtest done and other P0 items
  then this is not a conversation worth having".

## Worked examples

All other formulas come from `stats-and-combat.md`. Nobody wears armour, and
the terrain is plain. Ticket 0304 turns these into tests alongside the other
examples.

### Example M1: Fire into an enemy caster, who counters with Frost

| | HP | Str | Mag | Dex | Spd | Def | Res | Attack |
|-|----|-----|-----|-----|-----|-----|-----|--------|
| Attacker (mage) | 18 | 1 | 9 | 6 | 7 | 2 | 6 | Fire (10/10) |
| Defender (enemy caster) | 30 | 0 | 8 | 4 | 5 | 8 | 4 | Frost (10/10) |

Distance 2.

- Attacker: power `9 + 5 = 14`, damage `14 − 4 = 10`;
  hit `90 + 12 − 10 = 92`; crit `0 + 3 − 1 = 2`. AS `7`, defender's AS `5`,
  diff 2 → 1 strike each.
- Defender: Frost range 1–2 → counters: power `8 + 4 = 12`, damage
  `12 − 6 = 6`; hit `95 + 8 − 14 = 89`; crit `0 + 2 − 1 = 1`.

**Forecast:** Attacker `dmg 10, hit 92, crit 2` / Defender `dmg 6, hit 89,
crit 1`. Afterwards: mage Fire `9/10`, enemy Frost `9/10`.

### Example M3: Heal

A healer with Mag 6 casts Heal (power 10, range 1) on an adjacent ally at
10/25 HP: `amount = min(10 + 6, 25 − 10) = 15`, and the ally ends at 25/25.
On an ally at 20/25, `amount = 5`. An ally at 25/25 can't be targeted.
Heal goes from 8/8 to 7/8 uses.

### Example M4: no uses left

A tier-3 mage (0 weapon slots) with Fire `0/10` and Force `3/8` equipped with
Fire is attacked at distance 2. Fire can't counter, and equipping doesn't
change on its own, so the forecast shows `--` for the mage. After the player
equips Force on their turn, the mage counters with Force (and spends a use).

## Open sub-questions (deferred)

- **What magic is in the world:** decided in the story bible (0701 gate 1,
  Nick: "probably B"): **vows** sworn to the memory of dead gods, controlled by
  the church (the Vigil). See `assets-private/story/bible.md`, "Rules of magic".
- **Class spell lists, magic class tree with ≥3 tiers, EXP for heals:**
  0005.
- **Personal signature spells:** named by 0701 (in `assets-private/story/characters/`:
  Maud, Rue, and Crane as an enemy). Rue's Cinder Oath and Maud's Vigil
  Light have starting numbers (0803, above); Rue's Kept Promise and Crane's
  are still to be set. Cinder Oath is range 1 with no counter and gets
  upgraded later (0056, above); what triggers the upgrade is open. Whether
  the others can be upgraded is open (Nick, 0803).
- **Spells that push, spell Combat Arts:** not planned. Each would need a
  design change.
