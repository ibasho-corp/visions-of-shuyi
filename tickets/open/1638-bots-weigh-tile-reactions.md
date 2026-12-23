---
id: "1638"
title: "The bots weigh tile casts and kegs, and the report counts reaction damage"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1634"]
blocks: ["1444"] # 1444 balances Act 1's battles with these bots once elements are in them
nick_input: none
completed:
---

# 1638 — The bots weigh tile casts and kegs, and the report counts reaction damage

## Context

Ticket 1444 puts element states (and perhaps powder kegs) into Act 1's
battles and balances them with the playtest personas
(`docs/design/playtest-bots.md`, `docs/playtesting.md`). The full audit of
2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md)) found
that the personas miss part of that system, so their bands would describe a
player who ignores it:

- **Never chosen.** `PersonaHooks::classify` (`crates/bots/src/persona.rs`)
  makes a spell cast on a tile and `UnitAction::Kick` `Kind::Other`, which
  the engine's order lists after the strikes, the enemy AI's pick, the
  heals, the advances and the holds. A persona tries only 10 to 12 commands,
  so they are reached only when there is little else to do. The enemy AI's
  pick never casts on a tile or kicks (`crates/core/src/ai.rs`).
- **Not feared.** `danger` and `PersonaHooks::safe` count only enemies'
  strikes. Nothing in `crates/bots` reads `BattleState::blast_area`, so a
  unit beside a lit keg counts as safe.
- **Not credited.** `BattleMeasures::observe` (`crates/bots/src/measures.rs`)
  has no arm for `Event::ElementDamage` (a blaze, a shock, a splash, a keg's
  blast). A mage whose fire on oil fells two enemies shows 0 dealt and 0
  kills in the per-unit table, which 0533 reads.

What already works: an ordinary element hit on a unit reacts with its tile
and marks in the planner's copies, so the bots get those reactions.

Tickets 1091 and 1443 left the bots to a ticket of their own; this is it.

It waits for 1634, which changes what the personas pay for items and so
every band: step 7's numbers, and 1444 after them, must rest on those bots.

## Nick input

None. How bots think is technical; the bands and what a bot may know
(`playtest-bots.md`) stay as decided. Verified by tests and bot runs.

## Scope

**In:**
- Tile casts, then keg kicks, as candidates when their preview would hurt
  or block an enemy.
- A lit keg's blast as danger to the player's units.
- `ElementDamage` in the per-unit report, with the kills it causes.
- `docs/playtesting.md`: what the bots can and can't do with elements.

**Out (do not do):**
- Tuning any battle, a band or `personas.ron` (its settings are fixed). If a
  battle leaves its band, put the numbers in the PR and add them to 1444.
- Thrown flasks: 1477 adds its rule on this ticket's helper. If 1477 is
  done first, move its rule onto the helper here.
- The enemy AI (1630), and stances and actives that aren't attacks.
- What the player sees while aiming (1654). It needs the same core query as
  step 1; whichever is done second uses the first's.

## Implementation steps

Expected size: about 200 production lines. Do the steps in order: tile casts
are useful alone, and kicks are the part to drop if they don't pay.

1. **A core query for who a tile cast hurts.** `BattleState::preview_tiles`
   (`crates/core/src/battle/elements.rs`) dry-runs a command on a copy and
   returns only the changed tiles. Give the same dry run's units hurt and
   how much (`Event::ElementDamage`). It must never show the battle's real
   luck: leave out an Overwatch shot at the caster's move, which rolls. The
   existing test `planning_never_peeks_at_real_luck` (`persona/tests.rs`)
   states the rule. Use the shape of 1654's step 1 (`hurt`, and Overwatch
   stances taken off the copy first), so that ticket can build on it.
2. **Tile casts as candidates.** In `classify`, a cast at
   `CastTarget::Tile` becomes `Kind::Extra` in a group after the covers,
   when the query says that it
   - hurts enemies: value = the enemies' HP lost less the player's units';
     listed only when above 0; or
   - blocks: a tile becomes impassable where an enemy could step in its
     next phase. Value below every cast that hurts.

   `once` is the caster and the spell (a new `Way` variant without the tile:
   `Way::Action` holds the target), so each caster adds one candidate per
   spell and the cap isn't flooded (covers once displaced every advance,
   ticket 0526). Else it stays `Kind::Other`. The scoring needs nothing new
   for these: the end state shows the HP, the falls and who can still reach
   whom.
3. **Keep it cheap.** `classify` runs for every legal command, and a dry run
   copies the battle. Test cheaply first (an enemy near the tile, or a keg
   on it) and keep each answer per caster, spell and tile while one state is
   ordered, as `memo.rs` keeps walks.
4. **Lit kegs as danger.** In `danger`, a player unit on a `blast_area` tile
   adds the keg's damage (`KegRules::damage`) to both its expected and its
   worst loss, once; `safe` is false on such a tile, so it is no hold. In a
   survive, `PersonaHooks::distance` asks the same question of the tile a
   unit stands on: use one helper for both, so that a unit in a blast may
   leave it.
5. **Kicks.** The same candidate rule, from the blast tiles where the keg
   would end. A kick only lights a fuse of three enemy actions and a persona
   never plays the enemy's turn, so its end state shows no gain: count the
   blast on each enemy standing in it into `counter`, at most its HP, when
   there are at least as many enemies left to act as the fuse has actions.
   Run `test_kegs` with and without it. If kicks don't help the bots there,
   leave kicks as `Kind::Other` and say so in `docs/playtesting.md`.
6. **The report.** In `observe`, handle `ElementDamage` as `Pushed` is:
   lower the kept HP and credit the acting unit through `hurt`. A tile cast
   already sets the actor (`SpellCast`). `BurnDamage` lowers the kept HP and
   credits nobody. Credited to nobody, and said so in the doc comment: a
   shock on a unit's own arrival, and a keg that goes off in the enemy phase
   from a burnt fuse, whoever lit it. An Overwatch shot earlier in the same
   command leaves its shooter as the actor, so clear the actor at a
   `KegBlew` outside the Player phase, and forget who last hurt a unit when
   damage credited to nobody hits it (else its fall is still a kill).
7. **Measure.** Time per try and the bands of every built Act 1 battle, all
   three personas, both seed ranges, before and after:
   `cargo xtask playtest <battle> --bot all` prints both.

1624 (the same picks with less work) edits the same functions; either order
works. If it is done, keep its caches valid for the new candidates.

## Acceptance criteria

- [ ] On `test_elements`, Hardcore (it never strays) with a Fire spell and
      two enemies on connected oil, and no better strike, casts on the oil.
- [ ] Unless it is the enemy AI's own pick, a cast that neither hurts nor
      blocks an enemy is never listed ahead of an advance.
- [ ] On `test_kegs`, with nothing to strike, Hardcore's unit beside a lit
      keg with a free tile outside the blast doesn't end its turn in it.
- [ ] A tile cast that fells two enemies counts their HP and two kills for
      the caster.
- [ ] The PR has the time per try and the bands before and after. A battle
      that got more than about 10% slower per try has a stated reason.
- [ ] `docs/playtesting.md` says what the bots do with tile casts, kicks and
      lit kegs.
- [ ] `personas.ron` and every battle file are unchanged, and no game
      system changes: no GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`trpg-core`): the query lists the units a blaze, a shock and a Fire
  cast on a keg hurt, the caster included; it changes nothing in the battle.
- Unit (`persona/tests.rs`): a hurting cast is listed within the cap; one
  per caster and spell; a cast on empty ground stays in the rest; a blast
  tile is dangerous and no hold; the kick's rule if it stays. A change of
  `order.fixture.txt` is explained in the PR.
- Unit (`measures.rs`): a tile cast's two kills; a reaction on top of a
  strike adds to `dealt`; a shock on arrival and an enemy-phase blast credit
  nobody.
- Property (`crates/bots`): over random legal commands on `test_elements`
  and `test_kegs`, the units' HP kept from the events alone equals the
  state's after each command, so that the next kind of damage event can't be
  missed. `observe` ends by copying the HP from the state, so split the walk
  over the events from that line and compare between the two. (Heals and
  level-ups change HP too and aren't kept: skip commands that have one.)

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
