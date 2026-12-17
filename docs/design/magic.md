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
> but not aesthetically a weapon either). And I think the terrain changing
> sounds interesting so I'm in favor. For now since it's as low poly as it can
> get we can do something basic like the fire and ice terrain effects you
> mentioned. Lightning arcs sounds like it won't be clear enough. As for
> strengths weaknesses I think there can be certain enemies that want to be
> hit by certain spells but not overly common. As an example Fortunes Weave
> has the effective system. What we can have are things like a frost
> elemental or fire elemental that need to be hit by fire or water or
> something for big damage. Otherwise they'll just take normal damage or maybe
> fire on fire is ineffective or even heals it. But these elemental enemies
> won't be overly common. Fortunes Weave also does a good job showing at the
> beginnning of the battle the recommended strategy like stun this monster or
> use this trebuchet etc. When facing a unique enemy like an elemental we can
> show that as well."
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
> **Terrain effects:** "The forest burning can take 1 cycle of turns (you
> burn, enemy turn, on your turn it turns walkable). No damage since it won't
> be walkable while burning. I guess one exception is if we have a push spell
> it can do extra damage if they get pushed and collide with the burning
> forest but then pop back to whatever closest free tile. Frozen tiles are
> immediate and permanent for the battle"
>
> **Learning spells:** "C: Class + personal (Recommended)" (the class gives
> the basic list, kept after class change; each named character adds 1–2
> personal signature spells).
>
> **Keeping class spells** (2026-09-27, reviewing ticket 0309's PR): "they
> should only keep the class abilities if they master the class. If they
> class change without mastering it should be ephemeral."
>
> **Terrain magic details** (2026-09-27, reviewing ticket 0310's PR, on
> three of Claude's starting rules):
> - Reinforcements on a burning tile: "I think this can be changed to they
>   arrive anyway and just take the damage on their activating turn"
> - A tile cast equipping the spell: "I think it can"
> - The burn-out at phase start: "yes, but, fire will damage whatever unit
>   was present there before burning out. And then reinforcements can come."

> **Casting on the battle screen** (2026-10-01, ticket 0410):
> - How to choose between hitting an enemy and changing a tile, when a
>   spell can do both from where the caster stands: "one cursor but make a
>   glyph or highlight depict when it's damaging a unit versus changing
>   terrain"
> - An elemental in the debug Quick Battle, to try the affinity markers:
>   "One Frost Elemental (Recommended)"

So: magic is **innate spells**, never items in the 3-weapon loadout. Each
spell has **uses per battle** that refill at the start of every battle.
Magic classes carry weapons in their first two tiers and **only spells from
tier 3 on**. **White magic** (healing) belongs to healer classes, works the
same way and gives EXP. **Fire and ice change terrain**: fire burns a forest
for one round and leaves it walkable; ice freezes water at once and for good.
There is **no magic triangle**. A few uncommon **elemental enemies** are weak
to one element and absorb their own, and battles that have them say so at the
start (Fortune's Weave-style battle notes). What magic *is* in the world is
decided by the story bible (0701).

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
  combat has (*Claude's starting rule*: a mage who doubles doesn't burn two
  uses). That covers attacking, countering, healing, and casting on a tile.
- A spell with `uses_left == 0` can't be cast, and can't be used to counter.
- Uses are fixed per spell (*tunable*). Growing uses with Mag or level is not
  planned (it would be a balance ticket).

## Attack spells in combat

An attack spell fights like a weapon with `damage_type = Magical`, and uses
every formula in `stats-and-combat.md` and `weapons-and-items.md`:

```
power      = A.Mag + spell.might * eff_mult
mitigation = B.Res + terrain_B.defense
damage     = max(0, power - mitigation)          (then the affinity step below)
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

## Elements and affinities

- Every spell has an `element`: `Fire`, `Ice` or `None` (Chapter 1 set).
  Lightning was left out because its effects wouldn't read clearly in ASCII
  (Nick). More elements (e.g. light/holy) can be added as data later.
  *Since 0085 (2026-12-01):* six elements, Lightning back, and innate
  elements on classes and characters; see *Element states on tiles*.
- There is **no magic triangle**: elements never get bonuses against each
  other or against weapon types.
- A class (normally an elemental monster) may list **affinities**
  `[(element, Weak | Resist | Absorb)]`. Units without an affinity for an
  element take normal damage from it (Nick: "otherwise they'll just take
  normal damage"). Physical attacks ignore affinities.

| Affinity | Rule (*tunable* numbers) | Forecast shows |
| -------- | ------------------------ | -------------- |
| `Weak` | Counts as effectiveness: spell might ×**3**. If a unit-tag effectiveness also applies, use the larger multiplier (they never stack), as in `weapons-and-items.md`. | effectiveness marker `!` |
| `Resist` | `damage = damage / 2` (rounded down), after the base damage and before crit. | `(resist)` |
| `Absorb` | A hit **heals** the target by `damage` (never above max HP) instead of hurting it. Crit is forced to 0 for that strike. | `heals N` |

The order of a magic strike's damage is base → Resist halving → crit ×3.
(Weak is already in the might, and the axe minimum and sword follow-up are
weapon traits that spells don't have.) Hit and crit rolls follow the normal
2RN procedure, including for Absorb strikes.

### Elemental enemies (*tunable*, uncommon by design)

| Class | Affinities | Notes |
| ----- | ---------- | ----- |
| Fire Elemental | Fire `Absorb`, Ice `Weak` | Casts Fire |
| Frost Elemental | Ice `Absorb`, Fire `Weak` | Casts Frost |

Nick: these "won't be overly common". Chapter 1 has none (0009,
`assets-private/story/design/chapter-1.md`). Their other stats come from 0005.

## Battle notes (strategy hints)

Nick asked for this, modelled on Fortune's Weave. A battle may define
**battle notes**: short lines that recommend a strategy, e.g.
`Frost Elemental: weak to Fire, absorbs Ice.` or `Burn the forest to cut off
the ambush.`

- Notes are shown **at the start of the battle**, before the first Player
  Phase banner (after Preparations, if there is one), and can be read again
  from the map menu's `Objective` page.
- A battle with a unique enemy such as an elemental should have a note about
  it. Each note may name the units it is about, so the screen can highlight
  them.
- The unit info screen lists a unit's affinities, so the player can always
  check.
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

## Terrain magic (fire and ice)

A Fire or Ice attack spell can be cast **on an empty tile** in range instead
of at a unit. Casting on a tile costs 1 use, **ends the action**, deals no
damage, **equips the spell** as an attack would (Nick), and changes the
terrain as below. Casting **at a unit** never changes terrain (*Claude's
starting rule*: this keeps Nick's "never walkable while burning"). The target
tile must be empty after the caster's move (the tile it left counts as
empty; *Claude's starting rule*) and must be one of the listed terrains, or
the cast isn't allowed. *Since 0085:* an elemental hit on a unit reacts
with its tile, and a tile cast may target an occupied tile or a tile's
state; see *Element states on tiles*.

| Spell element | Target terrain | Becomes | When / how long |
| ------------- | -------------- | ------- | --------------- |
| Fire | `forest` | `burning` | At once. Lasts **one round**: it turns into `burnt` at the **start of the caster's side's next phase**, before anyone acts and before reinforcements arrive. |
| — | `burning` | `burnt` | Permanent for the rest of the battle. |
| Ice | `water`, `sea` | `ice` | **At once, permanent** for the battle (Nick). |

Nick's example: "you burn, enemy turn, on your turn it turns walkable". A
player's fire burns through the Enemy and Other phases and is `burnt` when
the next Player Phase starts. An enemy's fire burns through the Other and
Player phases.

New terrain rules (*tunable* numbers; the glyphs and colours are look & feel
and belong to the terrain display data):

| Terrain | Movement | Def | Avoid | Heal % | Notes |
| ------- | -------- | --- | ----- | ------ | ----- |
| `burning` | Impassable for every movement type, **flying included** (*Claude's starting rule*) | — | — | — | Can't be targeted by more Fire |
| `burnt` | As `plain` | 0 | 0 | 0 | The forest's cover is gone for good |
| `ice` | As `plain` for all ground movement types; flyers as usual | 0 | 0 | 0 | Lets ground units cross sea; removes the water avoid bonus |

- **Burn damage.** Nobody can move onto a burning tile, but a
  **reinforcement arrives on one anyway** (Nick). When the tile burns out,
  the fire first **damages the unit standing on it** (Nick): **5** HP
  (*tunable*, the same as push collision damage, not reduced by Def or Res),
  never taking it below **1 HP** (*Claude's starting rule*: a unit that had
  no say in where it arrived shouldn't die of it). Then the tile becomes
  `burnt`, and only then do that phase's reinforcements arrive (Nick). The
  burn-out always comes before the burnt unit's first own phase, so this is
  the damage "on their activating turn".
- A burning tile still burns out at its caster's side's phase slot even if
  that phase is skipped because the side has no units left (*Claude's
  starting rule*; otherwise it would burn for ever).
- Other interactions (fire on `thicket` or `ice`, ice on `burning`, fire
  spreading) **don't exist yet**. Adding one is a design change. *Since
  0085:* they do, in *Element states on tiles*; fire still never spreads
  on its own.
- **Push spells (future rule, Nick):** no Chapter 1 spell pushes. If one is
  added later: a unit pushed into a `burning` tile takes **5** collision
  damage (*tunable*, not reduced by Def or Res), then is placed on the
  nearest free tile it can stand on. "Nearest" means the smallest Manhattan
  distance from the burning tile, with ties broken by `Dir` order. A unit
  pushed into a **blocked** tile (off the map, another unit, terrain it
  can't enter) stays put and takes the same collision damage; a unit it is
  pushed into takes it too, and either can fall (Nick, reviewing ticket
  0311's PR). The Grappler's Shove follows these rules (`progression.md`).
- **EXP for a tile cast** (*Claude's starting rule*): the same as a heal. The
  amount is set by 0005.

Mock-up (glyphs are illustrative only; 0011 and the terrain data fix the
real look):

```
 before      Fire on ♣ at (2,1)   next own phase   Ice on ≈ at (4,2)
 ♣ ♣ ♣ . .    ♣ ♣ ♣ . .            ♣ ♣ ♣ . .         ♣ ♣ ♣ . .
 ♣ ♣ ♣ . .    ♣ ♣ ^ . .   burning  ♣ ♣ , . .  burnt  ♣ ♣ , . .
 ≈ ≈ ≈ ≈ ≈    ≈ ≈ ≈ ≈ ≈            ≈ ≈ ≈ ≈ ≈         ≈ ≈ ≈ ≈ ░  ice
```

## Casting on the battle screen

Built by ticket 0410. What Nick decided is marked; the rest is *Claude's
starting rule* or look, for Nick to judge at the sign-off.

- **`Magic`** is in the action menu of every unit that knows a spell, under
  `Attack`. It can be chosen when some spell has something to be cast on
  from where the unit stands. The menu opens on `Magic` only when a spell
  reaches an enemy (*Claude's starting rule*: a forest to burn or an ally to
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
  row, left to right): enemies and tiles alike for Fire and Frost, hurt
  allies for a heal.
  - On an **enemy**: the attack forecast, as for a weapon, with the spell's
    uses where a weapon's durability goes. Enemies the spell can hit are
    tinted red, like attack targets.
  - On a **tile**: the line `Forest → Burning (1 round)` or `Sea → Ice`
    over the help bar. Every tile the spell can change is **drawn as the
    terrain it would become** while the target is picked (*Claude's starting
    look* for Nick's "glyph or highlight": a red tile is a unit to hurt, a
    tile showing fire or ice is terrain to change).
  - On an **ally** (a heal): `Heal on Rex: HP 10 → 25` over the help bar,
    and the allies it can heal tinted green.
- **Pointing at an enemy** with a caster selected (ticket 0430) walks to a
  tile the spell reaches it from and opens the forecast of the equipped
  spell; left / right swap spells. The rules are in `turn-structure.md`
  (*Pointing at an enemy*). Tiles are still cast on from `Magic`.
- **Pointing at a hurt ally** with a healer selected (Nick, 2026-10-14,
  ticket 0451) walks to the closest tile any of its heals reaches that ally
  from and opens the list of its heals; the chosen heal's preview opens on
  that ally, and up / down change the ally. Potions are not used this way.
  The rules are in `turn-structure.md` (*Pointing at an ally*).
- **Affinity markers in the forecast:** Weak shows the `!` of an effective
  strike; `(resist)` or `heals N` is written under the caster's crit.
- **The unit info screen** marks an equipped spell `E` and lists the class's
  affinities (`Fire  Weak`).
- **`Equip`** lists the unit's attack spells after its weapons; a spell with
  no uses left is dimmed.
- **A tile whose terrain changes flashes** for 0.4 s (*tunable*), also when
  a fire burns out.

## Element states on tiles

Decided: 2026-12-01
Source: ticket 0085 (from Nick's storefront-hook research, 2026-11-16)

This section replaces three older rules above: "Fire, Ice or None" and
"lightning was left out" (*Elements and affinities*), "casting at a unit
never changes terrain", and "other interactions don't exist yet"
(*Terrain magic*). Everything else above still holds: uses, affinities,
tile casts, the burn-out at phase start, and the push rule.

### Nick's words

From the hook research (2026-11-16):

> "I rather have innate elements, or interaction between casted spells
> and the terrain's current affected element"
>
> "elemental combos [like Genshin], or chain combos from DmC [Devil May
> Cry], stuff like that... idk how it can work in an SRPG tho"
>
> On Triangle Strategy's terrain reactions (fire melts ice into puddles,
> ice puts out fire, lightning spreads on water): "yea we should have
> this I guess"
>
> On powder kegs whose fuse counts the enemy's actions: "its ok but we
> shouldnt have on every map just some"

Ticket 0085 (2026-11-30 to 2026-12-01, asked with the question pop-up and
a picture-look mockup of four reactions: fire melting frozen sea under a
rider, ice freezing a river under a wading swordsman, fire on a river
making steam, ice putting out a burning forest):

> **What a tile can hold** (three states / three plus a water spell /
> five): "we should be more ambitious, like BG3 / DOS 2 / genshin
> reactions that have many more interactions"
>
> **Which reactions** (the four in the mockup / those plus lightning):
> "more"
>
> **Does a hit on a unit react with the tile under it:** "Yes, forests
> too"
>
> **Which elements** (four: + water and lightning / five: + wind / six:
> + wind and oil): "Six: + Wind, + Oil"
>
> **Does a hit leave its element on the unit** (yes, like Genshin / only
> from the tile, like BG3 / no): "Yes, like Genshin"
>
> **Where units get their elements** (innate per character / spells and
> forged weapons / both): "Both"
>
> **The full table below, as a starting set:** "seems fine as a starting
> point but I could trim or add in practice during playtest or if some
> vfx too complicated etc. its a starting point tho lets justt take it"
>
> **The forecast** (always / only once seen): "Always"
>
> **Powder kegs** (yes, a ticket of their own / not now): "Yes, own
> ticket"
>
> **Where it starts** (Chapter 6 / all of Act 1 / Act 2): "can start at
> ch1 but slowly ramp up interactions... so ch1 is mostly fire + water and
> maybe oil / ch2 can have one new element and all interactions that come
> with it, / ch3 one more new one, / ch4 is open map so it can then have
> different ones per skirmish and such... / lets not get too attached to
> current act 1 "fully balanced" bc we've gotten ahead of the writing so
> its time to invest in gameplay"

The games compared, as checked before asking: Triangle Strategy (fire
melts ice into a puddle, ice on fire leaves a puddle, lightning on a
puddle hits everyone standing in it), Divinity: Original Sin 2 (fire on
water makes steam, fire melts ice back to water, shocked water stuns, a
poison cloud explodes with fire), Baldur's Gate 3 (a wet unit takes
double cold and lightning damage and half fire; lightning on water makes
electrified water for 2 turns; fire lights grease), Genshin Impact (a hit
leaves its element on the enemy, and a second, different element reacts
with it: melt, vaporize, overloaded, frozen, electro-charged, swirl),
and Into the Breach (the forecast shows every push and point of damage
before you act).

Nick took the tables below as a **starting set**: every number is
*tunable*, and rows may be trimmed or added after playtests, or when an
effect is too hard to draw (Nick). Rows marked *the agent's starting
rule* fill a gap his answers left, and he may veto them.

### The elements

**Fire, Ice, Water, Lightning, Wind, Oil**, and `None` (Nick: "Six").
Lightning comes back (it was left out only because it wouldn't read in
ASCII; the picture look is now the main look). Affinities (`Weak`,
`Resist`, `Absorb`) work for every element as they do today.

Where a strike's element comes from (Nick: "Both"):

- **An innate element** on each class or named character (at most one).
  A named character's own element wins over its class's (*the agent's
  starting rule*). The unit's **Combat Arts strike with it**; its **plain
  attacks stay neutral**, so the map doesn't change every turn.
- **Spells** keep their own element (Fire is Fire whoever casts it). New
  spells for Water, Lightning, Wind and Oil are data.
- **Forged weapons** made from a beast's material carry its element on
  top of their traits (0087, `weapons-and-items.md`, *Forging*). Such a
  weapon's strikes, plain ones too, take its element (*the agent's
  starting rule*: the element is the weapon's, not the unit's). The
  traits themselves are 1434's.

Which class or character has which element, the new spells and who
learns them, are decided by ticket 1442. *Since 1442 (2026-12-11):*
named characters carry one and classes none; a unit also resists its
own element; see *Who carries which element*.

### What a tile can hold

A tile holds **at most one state** at a time. A new state replaces the
old one unless a reaction below says otherwise (*the agent's starting
rule*).

| State | How long (*tunable*) | Made by | What it does |
| ----- | -------------------- | ------- | ------------ |
| wet | 2 rounds; `water` and `sea` are wet for good | Water on open ground; ice melting | Sets up reactions; a unit on it counts as wet (below) |
| burning | 1 round, then `burnt` (today's rule) | Fire on `forest` (also under a unit, Nick: "forests too") or on oily ground | Nobody can move onto it; burns out with 5 damage to a unit on it (today's rule) |
| frozen | For good on `water` and `sea` (today's `ice`); 2 rounds on wet ground, then wet again | Ice on wet | Walkable as `plain` for ground units (today's `ice`) |
| steam | 1 round | Fire on wet | No attack into or out of the tile from 2 or more tiles away; attacks from the next tile still work |
| charged | 1 round, then wet | Lightning on wet | A unit that moves onto it takes 3 |
| oily | 3 rounds | Oil on open ground | Costs 1 more to move onto |

"Open ground" is any tile a ground unit can stand on that isn't water or
sea (*the agent's starting rule*). A state's rounds count down at the
start of the phase of the side that made it, like a burning forest
today (*the agent's starting rule*).

### An element meeting a tile

A tile reaction happens when a **tile cast** hits the tile, and also when
an **elemental hit lands on a unit** standing there (Nick: "Yes, forests
too"): once per combat, after the combat, if any elemental strike of it
hit, counters included (*the agent's starting rule*: once, so a double
doesn't react twice). A tile cast may now be aimed at any tile with a
state or a terrain the table names, empty or not; on a unit it is still
a cast on the tile and does no damage (*the agent's starting rule*).

| Element | wet | burning | frozen | oily | steam / charged | forest / open ground |
| ------- | --- | ------- | ------ | ---- | --------------- | -------------------- |
| **Fire** | steam | — | melts back to wet (`water`/`sea` again); a unit that can't stand there is bumped off (below) | blaze: every connected oily tile starts burning, 5 to each unit on them | — | forest: burning (today's rule; under a unit too) |
| **Ice** | frozen; the unit on it is **rooted** next phase | put out at once: `burnt` (or bare ground) | — | — | clears steam; charged becomes frozen | — |
| **Water** | — | put out, and the tile is wet | — | washed off: wet | — | wet |
| **Lightning** | charged: every other unit on wet tiles connected to it, within 3 tiles, takes half the hit's damage | — | cracks back to wet; a unit that can't stand there is bumped off | — | units in steam take 3 | — |
| **Wind** | swirl: the 4 tiles around turn wet too | the fire jumps 1 tile onward, onto `forest` or oily ground only (it never spreads on its own) | — | swirl: the 4 tiles around turn oily | clears steam; a charged tile's shock hits units on the 4 tiles around | pushes the unit on it 1 tile (5 damage if it hits something) |
| **Oil** | — | the fire burns 1 round longer | — | — | — | oily |

- **Bumped off:** a unit on a tile that becomes terrain it can't stand on
  (a rider on frozen sea when it melts) takes **5** and is placed on the
  nearest free tile it can stand on, by the push rule's distance and
  ties (*Terrain magic*, *Push spells*). Example: Rue's Fire (11 to a
  Hound Rider at level 1) melts the frozen sea under him: 11 + 5 = 16 of
  his 20 HP, and he lands on the next ice tile.
- **Rooted:** the unit can't move during its next phase. It can still
  attack, use items and act. Example: Frost (9 to a Hound Swordsman
  wading a river) freezes the river tile, and he can't leave it next
  Enemy Phase.
- **Wind's push** and **"onward"** go in the direction from the attacker
  to the target (*the agent's starting rule*). When the two aren't in a
  straight line, it follows the longer side of the gap, ties by `Dir`
  order.
- **Fire on a forest under a unit** (Nick: "forests too"): the unit stays
  on the burning tile, and when it burns out the unit takes 5 (never
  below 1 HP), as a reinforcement arriving on fire does today.

### An element left on a unit

An elemental hit that lands **marks the target with its element** until
the end of the target's next phase (Nick: "Yes, like Genshin"; how long
is *tunable*). A unit standing on a wet tile **counts as marked with
Water** (*the agent's starting rule*, from Baldur's Gate 3's wet). When a
**second, different element** hits a marked unit, they react, and the
mark is used up. A unit holds one mark; the same element again only
renews it. An absorbed hit (a Fire Elemental hit by Fire) leaves no mark
(*the agent's starting rule*).

| Pair | Reaction (*tunable*) |
| ---- | -------------------- |
| Fire + Ice | **melt:** the hit's damage ×1.5 |
| Fire + Water | **vaporize:** the hit's damage ×1.5 |
| Fire + Lightning | **overload:** 5 to each unit on the 4 tiles around the target, and each is pushed 1 tile away |
| Fire + Oil | **ignite:** +5 damage, and the target's tile catches fire if it is `forest` or oily |
| Water + Ice | **frozen:** rooted next phase |
| Water + Lightning | **charged:** half the hit's damage jumps to every unit marked with Water within 2 tiles |
| Ice + Lightning | **brittle:** Def −3 until the end of the target's next phase |
| Water + Oil | washed off: the mark is gone, nothing else (*the agent's starting rule*) |
| Wind + any | **swirl:** the mark's element spreads to the units on the 4 tiles around, as a mark |
| Oil (the mark itself) | an oily unit has **Mov −1** (*the agent's starting rule*) |

Ice + Oil and Lightning + Oil don't react (*the agent's starting
rule*). Damage multipliers apply to the hit's damage after mitigation,
before crit, rounded down (*the agent's starting rule*). When one hit
causes both kinds, the **unit reaction comes first, then the tile
reaction** (*the agent's starting rule*). Weak still multiplies the
spell's might ×3 as today; a reaction multiplies on top.

### The forecast always shows it

Every reaction an attack would cause is in its forecast before the
player commits, like Into the Breach (Nick: "Always"): the reaction's
name, what changes on the map, and the numbers, e.g. `Melt ×1.5 · river
freezes · rooted`. Only hit and crit stay as odds; the reaction is shown
as what happens *if* the strike hits. Aiming a tile cast shows the state
the tile would get, as a terrain change is shown today. The words are
1440's, through the language files.

### Powder kegs

Kept, on **some maps only** (Nick: "just some"; "Yes, own ticket").
Built by ticket 1443:

- A keg's blast is a **cross** that stops at walls, like Bomberman's
  bombs (2 tiles each way, *tunable*). It breaks fences, burns forest,
  cracks frozen tiles, sets off other kegs in it, spills oil on the
  tiles it reaches, and does **10** to each unit in it (*tunable*).
- Its **fuse counts enemy actions** (3, *tunable*), so it goes off during
  their turn. The fuse is lit when the keg is first hit, kicked or
  caught in fire or a blast, and counts each enemy action after that
  (*the agent's starting rule*: 0085 didn't say). Fire on a keg sets it
  off at once (*the agent's starting rule*).
- A unit next to a keg can **kick** it, like Bomberman's kick: it slides
  until it hits something, and on frozen tiles the whole lane.
- **2–4 kegs on a map at most.**

### Where it starts: Act 1, a little at a time

The system is on **from Chapter 1** and grows chapter by chapter (Nick):

| Chapter | Elements in play |
| ------- | ---------------- |
| 1 | Mostly **Fire and Water**, maybe **Oil** |
| 2 | One new element, with all its reactions |
| 3 | One more |
| 4 (the open map) | Different ones per skirmish |
| 5 on | Everything decided so far |

*Since 1442 (2026-12-11):* Chapter 1 has Fire, Water and Oil, Chapter 2
adds **Wind**, Chapter 3 **Ice**, and **Lightning** comes in some of
Chapter 4's battles; see *Who carries which element*, *The chapter
ramp*. Act 1's
built battles are rebalanced around it (Nick: "lets not get too attached
to current act 1 'fully balanced'"): ticket 1444. A battle may start
with tiles already in a state (a flooded field, oil in a storehouse),
from its battle file. Battle notes about a reaction wait for the writer
(0766). Vix's lessons and tips about the elements, in plain
instructional words, are ticket 1478 (Nick, 2026-12-11: "we'll also
need vix tutorials for a new mechanic").

### Who carries which element

Decided: 2026-12-11
Source: ticket 1442

This part fills in what 0085 left open. It changes one rule of *The
elements* above: classes carry no element; named characters do. The
story part (where the new vows come from) is in the private
repository's `story/design/elements.md`.

#### Nick's words

Asked in three rounds with the question pop-up and a page of options
(<https://claude.ai/artifact/YJ4aZFdrt23EhZXudQBEWL>: the chapter ramp as
a grid, the cast as a table, each option with a real game and the
numbers in play), 2026-12-05 to 2026-12-11.

Round 1:

> **Who carries an element** (each named character, like Genshin / each
> class line from tier 2 / only the gifted, like Triangle Strategy's
> mages): "I don't hate the idea of A but then I think ch1 needs more
> variety. It's ok to have some chars with overlap but 1) probably main
> char can be like eevee (player will be able to select an element,
> either once permanently or maybe once per battle in prep or some other
> way) 2) having 2 pairs of overlap in ch1 seems like a lot, I understand
> we want to ease the onboarding of elements, so it makes some sense, so
> hopefully they can like element transition later...? like i.e. Maud
> can optionally "upgrade" to Ice and Tamsin can optionally swap to
> Lightning or smth? / otherwise B and C are more clean... but if we can
> make A work it might be the best way... we just have to balance it
> carefully, like does it mean they get a skill each or infuse their
> basics or how do we handle, it will be complicated"
>
> **Which element Chapters 2 and 3 add** (A: Wind then Ice / B: Oil then
> Ice / C: Lightning then Ice): "whichever is most flavorful from A or C,
> works best within the map and the characters"
>
> **Oil and Water: vows or things you carry** (Oil a flask and Water a
> vow / both flasks / all vows): "prob both, prob we can have all
> elements as consumables in some way"

Round 2:

> **How the lead picks** (once, for good / before each battle / during
> battle): "probably B, but add capability for C if we decide to swap to
> that model later, lets not be rigid"
>
> **How a character moves to a second element** (on promotion, for good
> / on promotion, then either / at a story beat): "story beat, but later
> than act 1, probably at max supp lv or some act 2 main story beat"
>
> **What a character's element does:** "research approaches"
>
> **What the consumables are like** (thrown flasks / weapon coatings /
> both): "probably the flasks if we're giving chars innate element since
> otherwise coating and innate ele conflict"
>
> While answering: "we will need some UI mark either on battle map or on
> hover in unit info panel or both to show element if we're doing
> defenses"

Round 3, shown six approaches from real games on one fight (Tamsin,
Fire, attacking a Hound rider in a forest): A, arts carry it (Genshin's
skill and burst); B, every attack (Honkai: Star Rail); C, a charged move
(Genshin's burst energy); D, an infusion stance (Genshin's Chongyun); E,
a same-element boost (Pokémon's same-type bonus, Tactics Ogre: Reborn's
weapon match); F, a defense (Persona 5's Personas; Fire Emblem: Path of
Radiance's affinities):

> **What it does:** "A. Arts carry it" and "F. A defense"
>
> The two story questions are in the private story part.

The games compared, as checked before asking: Genshin Impact (one
element per character from their Vision; most normal attacks physical,
the skill and burst elemental; Chongyun's skill infuses melee attacks
with Cryo; a burst needs energy), Tactics Ogre: Reborn (one of eight
elements per unit; ×1.1 when the weapon's matches), Triangle Strategy
(Frederica casts fire, Corentin ice), Baldur's Gate 3 (the Oil Flask
and Grease Bottle, thrown, leave a surface fire ignites), Divinity:
Original Sin 2 (the Water Balloon: no damage, a water surface, Wet for 2
turns), Honkai: Star Rail (a character's basic attack, skill and
ultimate all deal their type), Pokémon (a move of its user's type does
×1.5), Persona 5 (the hero's strengths and weaknesses follow the Persona
he wears; in Strikers he switches mid-fight), Fire Emblem: Path of
Radiance (an affinity per unit sets support bonuses), Dark Souls
(Charcoal and Gold Pine Resin coat a weapon with fire or lightning for a
minute), Fire Emblem's Thunder tomes (harder, less accurate, more crit
than Fire).

Rows marked *the agent's starting rule* fill a gap, and Nick may veto
them. Every number is *tunable*.

#### Who carries one

- **Every named character carries one innate element**: the playable
  cast and the named bosses (Nick, "A"). **Classes carry none**: Nick
  picked this over class lines. Generic soldiers have none; a battle
  file may give one a spell of the chapter's elements, as it can give
  spells today. Enemies carry no consumables (0501,
  `weapons-and-items.md`), so no enemy throws a flask. Elementals keep their affinities and cast their spells.
- **What it does** (Nick: "A" with "F"):
  - **Its arts strike with it**; plain attacks stay neutral (0085's rule
    stands). Arts cost weapon durability, so a unit strikes with its
    element about 2 to 4 times a battle. Example: Tamsin (Fire) uses
    Unhorse (2 of an Iron Spear's 20 durability) on a Hound rider in a
    forest: he is marked with Fire and his forest catches. Her plain
    thrust leaves nothing.
  - **It defends**: a hit of the unit's own element does **half**
    (rounded down, as `Resist`) and **leaves no mark**. The tile under
    the unit still reacts (*the agent's starting rule*). If the unit's
    class also has an affinity for that element, the stronger one
    applies, `Absorb` over `Resist`, and they never stack (*the agent's
    starting rule*). Example: Rue's Fire on Red Harl (Fire) does half what it
    would do to anyone else, and leaves no mark.
- **It must show** (Nick: "we will need some UI mark either on battle
  map or on hover in unit info panel or both"). Whether it is a mark on
  the map, a line on the side panel and unit info, or both, and how it
  looks, is asked with mockups in 1440; 1441 builds the info line.

#### The lead picks one

- The lead (Nick: "like eevee") **picks an element before each battle**,
  in Preparations, from the elements that battle has (*The chapter ramp*
  below), so the ramp holds by itself (Nick, "B"). Chapter 1's battle
  has no Preparations: the pick is made before its first Player Phase
  (*the agent's starting rule*). The last pick stays until changed
  (*the agent's starting rule*).
- **Built so a switch during battle can be turned on later** (Nick: "add
  capability for C if we decide to swap to that model later, lets not be
  rigid"): when the lead may change element is one setting in the data,
  not a rule written into the code.
- This is an exception to the lord's rule in `progression.md` (*The
  lord's line*: no personal spell, skill or weapon on top of the class).

#### The cast

The agent's assignment, shown to Nick in rounds 1 and 2 (he asked for
the lead's pick and second elements, and kept the rest). Why each fits
is in the private story part.

| Who | Class | Joins | Element | Second element, after Act 1 |
| --- | ----- | ----- | ------- | --------------------------- |
| The lead | Exile | Ch 1 | picks before each battle | — |
| Hollis | Guard | Ch 1 | Water | — |
| Tamsin | Rider | Ch 1 | Fire | Lightning (Nick's example) |
| Aske | Archer | Ch 1 | Oil | Wind |
| Maud | Cleric | Ch 1 | Water | Ice (Nick's example) |
| Rue | Mage | Ch 1 | Fire | — (her upgrade is Kept Promise, 0056) |
| Joss | Swordsman | Ch 2 | Wind | — |
| Gil | Brawler | Ch 4 (optional) | Lightning | — |
| Hedda | Raider | Ch 5 | Ice | — |
| Oriel | Sorcerer | Ch 6 | Fire | — |

| Boss | Class | Battle | Element |
| ---- | ----- | ------ | ------- |
| Red Harl | Brigand | Chapter 1 | Fire |
| Hendry | Raider | Chapter 2 | Wind |
| The prior | Mage | Chapter 3 | Ice |
| Dace | Shadowblade | Chapter 4 (and 8) | Lightning |
| Chapter 7's boss | set by 0853 | Chapter 7 | set with her battle |

Later named characters get theirs with their chapter's ticket.

#### Second elements, after Act 1

Chapter 1's five fixed characters share three elements, so two pairs
overlap through Act 1 (Nick: "it makes some sense"). **After Act 1, at a
story beat** (Nick: "probably at max supp lv or some act 2 main story
beat"), Tamsin can move to Lightning, Maud to Ice and Aske to Wind.
Which beat is decided with Act 2. Once unlocked, the player picks
between the two in Preparations (*the agent's starting rule*: Nick picked
what unlocks it, not what follows).

#### The chapter ramp

Nick left the pick between Wind-then-Ice and Lightning-then-Ice to the
agent ("whichever is most flavorful … works best within the map and the
characters"). **The agent's pick: Wind, then Ice**, Nick may veto it.
Chapter 2's battle is a race to save a burning village, and Wind is what
carries a fire onward; Chapter 3's abbey stands in deep water that Ice
freezes into paths, its boss already casts Frost and Rue learns Frost at
about the same time (Mage class level 5); Lightning on that much water
in Chapter 3 would chain across the whole map, so it waits for Chapter
4, where Gil brings it.

| Chapter | Battle and its terrain | Elements in play | Where they come from |
| ------- | ---------------------- | ---------------- | -------------------- |
| 1 | Harrowby Ford: shallow water (22 tiles, wet for good), 52 forest | Fire, Water, Oil | Rue, Tamsin, Harl (Fire); Hollis, Maud, the river (Water); Aske (Oil) |
| 2 | Kell's Ford: shallow water (44), 33 forest, 5 houses | + **Wind** | Hendry's arts and Hounds given a Wind spell (enemy first); Wind flasks in the first Preparations; Joss joins after |
| 3 | Greywater Abbey: deep water (166) round the island, the causeway | + **Ice** | the boss's Frost; Rue's Frost; Ice flasks |
| 4 | Veyne Hall, its skirmishes and the random pool | + **Lightning**, in some battles | Gil at Millhaven Road, Dace at Veyne Hall; Lightning flasks |
| 5 on | everything | all six | |

Chapter 4, battle by battle (the agent's starting set; 1444 may move
one for balance):

| Battle | Elements | Terrain that uses them |
| ------ | -------- | ---------------------- |
| Aldwater Toll Bridge | Water, Ice, Wind | freeze the river (22) to flank the bridge; push Hounds off it |
| Millhaven Road | Lightning, Fire, Oil | Gil fights the party with Lightning before he joins; forest, thicket and 12 houses |
| Veyne Hall | all so far, Lightning from Dace | the river and mill pond past the east wall (41) |
| Random: burnt farmland | Fire, Wind | 33 burnt tiles, 6 forest |
| Random: a shallow ford | Water, Ice, Lightning | 18 water tiles |
| Random: a valley road | Fire, Oil, Wind | 22 forest |

"In play" means what the battle's enemies, starting tile states and
shop bring; a party member whose element arrived earlier still uses it.

#### Flasks: every element as a consumable

Nick: "prob we can have all elements as consumables in some way", as
**thrown flasks** ("probably the flasks if we're giving chars innate
element since otherwise coating and innate ele conflict"). Six, one per
element. Their numbers are *the agent's starting rules*:

- **Throw** is an action of its own, like using a Potion: it ends the
  unit's action. A flask goes onto any tile 1–3 away, occupied or not.
- It does what a **tile cast** of its element does there (*An element
  meeting a tile*), and **marks a unit** standing on the tile with its
  element (absorbed or own element: no mark, as above). No damage, no
  hit roll, no counter.
- A flask is a **consumable**, brought in the battle pack like a
  Potion (`weapons-and-items.md`, *Battle pack*). One use each, **200
  gold** (a Potion is 300).
- The shop sells each from the chapter its element arrives, the shop
  opening in Chapter 2: Fire, Water, Oil and Wind flasks from Chapter
  2, Ice from Chapter 3, Lightning from Chapter 4.
- Enemies carry none (0501).

#### The new vows

Every element also keeps a vow (Nick: "prob both"). The numbers, in the
starter spells' format (*the agent's starting rules*; Thunder follows
Fire Emblem's Thunder: harder, less sure, more crit):

| Spell | Element | Mt | Hit | Crit | Rng | Uses | Cast on a tile |
| ----- | ------- | -- | --- | ---- | --- | ---- | -------------- |
| Tide | Water | 3 | 100 | 0 | 1–2 | 10 | Water's row: wet, puts out a fire, washes off oil |
| Thunder | Lightning | 6 | 75 | 10 | 1–2 | 8 | Lightning's row: wet → charged |
| Gust | Wind | 3 | 90 | 0 | 1–2 | 8 | Wind's row: a push, a fire jumping on, a swirl |
| Slick | Oil | 2 | 95 | 0 | 1–2 | 8 | Oil's row: open ground → oily |

Names are placeholders. In the story they are the vows of lost gods come
back (the private story part), and **who learns them is left to the
writer** (Nick: "the writer can figure it out. mark it for the writer to
figure out later"): the bible says class spells are vows a tradition
teaches, and the Vigil calls these heresy. Until the writer decides, no
class list has them (*the agent's starting rule*: the class lists stay
as `progression.md` has them); a battle file may give them to an enemy
caster of the right chapter. The lists shown to Nick, for the writer
to start from: Cleric Tide (5); Sorcerer Thunder (1), Slick (3), Gust
(5); Mystic and Priest Tide (1); Archmage Thunder, Gust, Slick; Arcanist
and Oracle Tide.

#### Open

- Who learns the new vows, and why a fighter who isn't gifted strikes
  with an element: the writer's (the private story part).
- Which story beat unlocks a second element: decided with Act 2.
- A switch of the lead's element during battle: off, ready to turn on.
- The element's mark on screen: 1440, with Nick.

### Light on dark floors

Dungeon delves' floors are dark: each unit sees 2 tiles and units in the
dark are hidden (`delves.md`, *The dark*). 0088 left light from the
elements to this ticket (Nick: "forget elemental interactions, and note
that 0085 should handle them"). Asked on 2026-12-01 with a picture-look
mockup of a dark floor where a burning forest shows an enemy behind it,
and Fire Emblem GBA's Torch for comparison, Nick chose **"Fire lights,
water puts out"**:

- A **burning** tile lights the tiles within **2** of it while it burns
  (the same 2-tile circle as a unit's sight).
- A **charged** tile glows: it lights the tiles within **1** while it
  lasts.
- Water or Ice on a burning tile puts its light out with its fire.
- Some floors have unlit **braziers**: Fire on one lights it for the rest
  of the visit, and it lights the tiles within **3**.
- Frozen ground doesn't glow.
- **Enemies see by the same light** (0088's rule), so a fire the party
  sets shows the party to them too.

All the numbers are *tunable*. Built by ticket 1445, after the dark
floors (1278).

### Open sub-questions

- Which class and character carries which element, the new elements'
  spells and who learns them, and which element Chapters 2 and 3 bring:
  decided by 1442 (*Who carries which element*), with its own open
  questions there.
- The pictures of the states, the marks on units and the reactions in
  the picture look: decided by 1440 (`look-and-feel.md`, *Element
  states, marks and reactions on the map*).
- Forged weapons' traits (1434).

## White magic (healing)

- Healing spells are innate spells like any other: `element: None`, no
  combat, they can't counter.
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
| `element` | `Fire`, `Ice`, `Water`, `Lightning`, `Wind`, `Oil`, `None` (0085) |
| `might`, `hit`, `crit` | Attack spells only |
| `heal_power` | Heal spells only |
| `min_range`, `max_range` | Tiles (Manhattan distance) |
| `uses` | Uses per battle |
| `effective` | Extra `(tag, multiplier)` pairs, as for weapons (usually empty) |
| `terrain_effect` | Whether a tile cast is allowed. Derived from the element in Chapter 1 (Fire → burn forest, Ice → freeze water), but stored as data |

### Starter spells (*tunable*)

| Spell | Kind | Element | Mt / Heal | Hit | Crit | Rng | Uses | Tile cast |
| ----- | ---- | ------- | --------- | --- | ---- | --- | ---- | --------- |
| Fire | Attack | Fire | 5 | 90 | 0 | 1–2 | 10 | forest → burning |
| Frost | Attack | Ice | 4 | 95 | 0 | 1–2 | 10 | water/sea → ice |
| Force | Attack | None | 6 | 80 | 5 | 1–2 | 8 | — |
| Heal | Heal | None | 10 | — | — | 1 | 8 | — |
| Mend | Heal | None | 20 | — | — | 1 | 4 | — |

Which classes learn which spell, and at what level, is ticket 0005.
Whether each one appears in Chapter 1 depends on the roster (0009 and 0803).
Personal signature spells are added when the cast is written (0701).
The vows of the new elements (Tide, Thunder, Gust, Slick) are in
*Who carries which element* (1442).

### Personal signature spells (*tunable*)

Asked in ticket 0803 (2026-10-11) whether Rue and Maud have theirs in
Chapter 1, Nick left the first pick to Claude: "idk how powerful they are
like should they be spaced out or are they planned to be upgradeable or
something that's a game balance lever so I'll leave the first pick to you
and I can tell you if they're OP or something and need to be left to
later". So both are **known from the start**, as their sheets say, with
*Claude's starting numbers*, for Nick to judge in the playtest (0804):

| Spell | Whose | Kind | Element | Mt / Heal | Hit | Crit | Rng | Uses | Tile cast |
| ----- | ----- | ---- | ------- | --------- | --- | ---- | --- | ---- | --------- |
| Cinder Oath | Rue | Attack | Fire | 9 | 80 | 0 | 1 | 3 | forest → burning |
| Vigil Light | Maud | Heal | None | 6 | — | — | 1–2 | 5 | — |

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
- The other numbers stay as in the table above (9 might, 80 hit, 3 uses,
  burns a forest tile).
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

### Example M1: Fire into a weak Frost Elemental, which counters with Frost

| | HP | Str | Mag | Dex | Spd | Def | Res | Attack | Affinities |
|-|----|-----|-----|-----|-----|-----|-----|--------|------------|
| Attacker (mage) | 18 | 1 | 9 | 6 | 7 | 2 | 6 | Fire (10/10) | — |
| Defender (Frost Elemental) | 30 | 0 | 8 | 4 | 5 | 8 | 4 | Frost (10/10) | Fire Weak, Ice Absorb |

Distance 2.

- Attacker: Weak → power `9 + 5 × 3 = 24`, damage `24 − 4 = 20`;
  hit `90 + 12 − 10 = 92`; crit `0 + 3 − 1 = 2`. AS `7`, elemental AS `5`,
  diff 2 → 1 strike each.
- Defender: Frost range 1–2 → counters; the mage has no Ice affinity: power
  `8 + 4 = 12`, damage `12 − 6 = 6`; hit `95 + 8 − 14 = 89`;
  crit `0 + 2 − 1 = 1`.

**Forecast:** Attacker `dmg 20 !, hit 92, crit 2` / Defender `dmg 6, hit 89,
crit 1`. Afterwards: mage Fire `9/10`, elemental Frost `9/10`.

### Example M2: Frost into the same elemental (absorb), and Resist

Same units; the mage casts Frost (Mt 4, Hit 95) instead.

- Attacker: power `9 + 4 = 13`, damage `13 − 4 = 9` → **Absorb**: a hit heals
  the elemental by 9 (from 20/30 to 29/30; from 25/30 only 5, to 30/30).
  Crit is forced to 0. Hit `95 + 12 − 10 = 97`.

**Forecast:** Attacker `heals 9, hit 97, crit 0` / Defender as in M1.

Resist variant: if the elemental had Ice `Resist` instead, the damage would be
`9 / 2 = 4`, and a crit `12`.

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
- **Class spell lists, magic class tree with ≥3 tiers, EXP for heals and tile
  casts:** 0005.
- **Personal signature spells:** named by 0701 (in `assets-private/story/characters/`:
  Maud, Rue, and Crane as an enemy). Rue's Cinder Oath and Maud's Vigil
  Light have starting numbers (0803, above); Rue's Kept Promise and Crane's
  are still to be set. Cinder Oath is range 1 with no counter and gets
  upgraded later (0056, above); what triggers the upgrade is open. Whether
  the others can be upgraded is open (Nick, 0803).
- **Elemental enemies in Chapter 1, and a terrain-magic moment on the Chapter
  1 map:** neither in Chapter 1 (0009, `assets-private/story/design/chapter-1.md`).
- **Push spells, spell Combat Arts:** not planned. Each would need a
  design change. More elements and terrain interactions: decided by 0085
  (*Element states on tiles*).
