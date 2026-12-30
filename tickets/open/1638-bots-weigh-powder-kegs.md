---
id: "1638"
title: "The bots weigh powder kegs, and the report counts a blast's damage"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1634"]
blocks: ["1444"] # 1444 balances Act 1's battles with these bots once kegs are in them
nick_input: none
completed:
---

# 1638 — The bots weigh powder kegs, and the report counts a blast's damage

## Context

Ticket 1444 may put powder kegs into Act 1's battles and balances them with
the playtest personas (`docs/design/playtest-bots.md`,
`docs/playtesting.md`). The full audit of
2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md)) found
that the personas miss kegs, so their bands would describe a
player who ignores them:

- **Never chosen.** `PersonaHooks::classify` (`crates/bots/src/persona.rs`)
  makes a spell cast at a tile `Kind::Other`, which the engine's order lists
  after the strikes, the enemy AI's pick, the heals, the advances and the
  holds. A persona tries only 10 to 12 commands, so it is reached only when
  there is little else to do. The enemy AI never lights a keg.
- **Not feared.** `danger` and `PersonaHooks::safe` count only enemies'
  strikes. Nothing in `crates/bots` reads `BattleState::blast_area`, so a
  unit beside a lit keg counts as safe.
- **Not credited.** `BattleMeasures::observe` (`crates/bots/src/measures.rs`)
  has no arm for the event of a blast's damage, so the per-unit table, which
  0533 reads, loses it.

It waits for 1634, which changes what the personas pay for items and so
every band: step 5's numbers, and 1444 after them, must rest on those bots.

## Nick input

None. How bots think is technical; the bands and what a bot may know
(`playtest-bots.md`) stay as decided. Verified by tests and bot runs.

## Scope

**In:**
- Casting an attack spell at a keg as a candidate when its blast would reach
  enemies.
- A lit keg's blast as danger to the player's units.
- A blast's damage in the per-unit report.
- `docs/playtesting.md`: what the bots can and can't do with kegs.

**Out (do not do):**
- Tuning any battle, a band or `personas.ron` (its settings are fixed). If a
  battle leaves its band, put the numbers in the PR and add them to 1444.
- The enemy AI (1630), and stances and actives that aren't attacks.
- What the player sees while aiming (1654). Whichever is done second uses the
  first's core query.

## Implementation steps

Expected size: about 110 production lines. Do the steps in order: danger is
useful alone, and lighting kegs is the part to drop if it doesn't pay.

1. **Lit kegs as danger.** In `danger`, a player unit on a `blast_area` tile
   adds the keg's damage to both its expected and its
   worst loss, once; `safe` is false on such a tile, so it is no hold. In a
   survive, `PersonaHooks::distance` asks the same question of the tile a
   unit stands on: use one helper for both, so that a unit in a blast may
   leave it.
2. **Lighting one.** In `classify`, a cast at an unlit keg's tile becomes
   `Kind::Extra` in a group after the covers. A cast only lights a fuse of
   three enemy actions and a persona never plays the enemy's turn, so its end
   state shows no gain: count the blast on each enemy standing in it into
   `counter`, at most its HP, less the player's units', when
   there are at least as many enemies left to act as the fuse has actions.
   List it only when above 0, once per caster and keg, so the cap isn't
   flooded (covers once displaced every advance, ticket 0526). Run `test_kegs`
   with and without it. If it doesn't help the bots there,
   leave it as `Kind::Other` and say so in `docs/playtesting.md`.
3. **Keep it cheap.** `classify` runs for every legal command: check that a
   keg is on the tile first.
4. **The report.** In `observe`, lower the kept HP by the blast's damage. A
   keg that goes off in the enemy phase from a burnt fuse credits nobody,
   whoever lit it; say so in the doc comment, clear the actor at a
   `KegBlew` outside the Player phase, and forget who last hurt a unit when
   damage credited to nobody hits it (else its fall is still a kill). 1631
   may later give the kill to whoever lit the keg.
5. **Measure.** Time per try and the bands of every built Act 1 battle, all
   three personas, both seed ranges, before and after:
   `cargo xtask playtest <battle> --bot all` prints both.

1624 (the same picks with less work) edits the same functions; either order
works. If it is done, keep its caches valid for the new candidates.

## Acceptance criteria

- [ ] On `test_kegs`, with nothing to strike, Hardcore's unit beside a lit
      keg with a free tile outside the blast doesn't end its turn in it.
- [ ] A cast at a keg whose blast reaches no enemy is never listed ahead of an
      advance, unless it is the enemy AI's own pick.
- [ ] The PR has the time per try and the bands before and after. A battle
      that got more than about 10% slower per try has a stated reason.
- [ ] `docs/playtesting.md` says what the bots do with kegs.
- [ ] `personas.ron` and every battle file are unchanged, and no game
      system changes: no GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`persona/tests.rs`): a blast tile is dangerous and no hold; the
  lighting rule if it stays. A change of `order.fixture.txt` is explained in
  the PR.
- Unit (`measures.rs`): an enemy-phase blast credits nobody.
- Property (`crates/bots`): over random legal commands on `test_kegs`, the
  units' HP kept from the events alone equals the
  state's after each command, so that the next kind of damage event can't be
  missed. `observe` ends by copying the HP from the state, so split the walk
  over the events from that line and compare between the two. (Heals and
  level-ups change HP too and aren't kept: skip commands that have one.)

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
