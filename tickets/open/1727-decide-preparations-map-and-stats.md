---
id: "1727"
title: "Decide: Preparations shows the battlefield, lets units swap starting places, and shows stats while choosing gear"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1727 — Decide: Preparations shows the battlefield, lets units swap starting places, and shows stats while choosing gear

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). 13 of the 14
built battles open on Preparations. Its rules are in
`docs/design/weapons-and-items.md` (*On the Preparations screen*, *Battle
pack*); its code is `crates/ui/src/screens/preparations.rs` and
`preparations/`.

**The player prepares blind.** The tabs are Loadouts, Pack, Shop, Options and
Fight! (`Tab::ALL`). None shows the map, the enemies, the goal or where
anyone starts. The talk before a battle has the map dimmed behind it, which
is not a look at it. The way to scout is to press Fight!, look round, then
Restart Battle, which returns to Preparations with everything kept. Where
each unit starts is fixed by the battle file (`player_slots`). Ticket 0408
left choosing or swapping places out, and nothing took it up since.

**The numbers behind a gear choice aren't there.** Loadouts shows a unit's
name, class and slots, the item's own numbers, and one line for attack speed
(`GearView` in `preparations/view.rs`). It shows no level, HP, Str or Def,
and the Unit info key does nothing (`PREPARATIONS` in `screens/actions.rs`
has no `Info`).

**The stock list hides what fits.** `stock_rows` lists, in this order, `(put
back in stock)`, the stock in its own order with unusable items mixed in, then
other units' items. The cursor starts on the first row, so one Confirm too
many takes the weapon off. In Quick Battle, giving a unit the Iron Sword from
the stock took 7 presses, two of them past items he can't use.

## Nick input

**Decision**: one message with the `ask-nick` skill, with picture-look mockups
of each option made from real frames.

**1. Can you look over the battlefield before the fight, and change who starts
where?**

- **A. Look only.** A `Map` tab: the battle's map with the cursor, any unit's
  info, the danger zone and the goal. Cost: about 300 to 400 lines.
- **B. Look, and swap two of your units** between the battle's own starting
  tiles. Like the Game Boy Advance Fire Emblems, where you check the map and
  rearrange your units before the fight. The healer goes to the back, the
  knight to the front. Downside: maps were balanced with fixed places, so a
  good swap makes some openings easier. Cost: about 200 lines more than A.
- **C. The goal only:** the win, lose and bonus lines on the Fight! tab, no
  map. Cheapest (about 50 lines), but where the enemies are stays unknown.
- **D. As now.**

**2. What do you see of a unit while choosing its gear?**

- **A. Its stats beside the list,** with the change the highlighted item would
  make (`Atk 13 → 16`, `AS 6 → 4`). Like the equip menus of many Final
  Fantasy games, which show the old number and the new. Downside: a fuller
  screen. Cost: about 150 lines.
- **B. The Unit info key opens the same Unit info window as in battle.**
  Everything about the unit, but it covers the list, and shows no change. Cost: about 80 lines.
- **C. Both.**
- **D. As now.**

**3. In what order is the list of items for a slot?**

- **A. What this unit can use first,** then what other units hold, then what
  it can't use, dimmed with the reason, and `(put back in stock)` last.
  Downside: removing an item is further away. Cost: about 40 lines.
- **B. As A, but items it can't use are left out,** with a line that says how
  many. Shortest list; the reasons (`needs rank D`) are no longer seen.
- **C. As now, with the cursor starting on the first usable item.** Cost:
  about 10 lines.

**Recommendation:** 1B, 2C, 3A.

**Or describe your own**, for each.

**Only if he picks 1A or 1B, ask next:** may the map hide something, for
example a dark floor or enemies who arrive later? (Recommended: it shows
exactly what turn 1 would show, and nothing about later arrivals.) **With
1B also:** may a battle lock some places for its story? (Recommended: yes, set in
the battle file, and the map marks them.)

**Told to him, not asked:** Retry and Restart keep the places he chose, as
they already keep loadouts and pack.

Not offered, and only taken up if he asks: choosing which units go into the
battle (1708 asks who picks the team), and extra starting tiles.

## Scope

**In:**
- The mockups (under `target/`, never committed: ADR-0146), the questions,
  and his answers in his words in `weapons-and-items.md` (*On the
  Preparations screen*; places and Retry also in `death-and-difficulty.md`),
  with the design index row.
- GDD part 4 (*The Preparations screen*) and part 8 (*Preparations*), and
  part 3 (*Rewind*, its restart line) if places can change (`content-change` skill).
- The build tickets.

**Out (do not do):**
- Any game code.
- The shop's lists (1696); what a stat's name means (1728); Preparations' cursor
  bug (1650); class progress on Unit info (1701); the Playdate's own
  Preparations screen (1046), beyond a line there on what it should follow.

## Implementation steps

1. Read the design sections above and `preparations/`; take the mockups' base
   frames with `cargo shuyi frame-png`.
2. Ask; ask the follow-up; record.
3. File the build tickets with `write-ticket`, one each for the map, the
   swap, and the stats with the list's order. Put these facts in them:
   - *Map:* a look-only screen over the battle's scene (ADR-0038, ADR-0054),
     as the rewind list already shows an older state. Expected size: the
     estimate above. Name the shared map painter's other users
     (`write-ticket`, step 4).
   - *Swap:* a pure operation on `trpg_core::prep` that exchanges two
     deployed units' tiles and leaves unit order and ids alone, since replays
     and triggers use ids. It refuses a swap that puts a unit on a tile its
     movement type can't enter. `BattleSetup::prepared_as` restores loadouts from
     a suspended battle's first state: it must restore the places too, and a
     restart must keep them. Property test: any swaps leave the same tiles filled,
     once each. The bots keep the default places.
   - *Stats:* numbers come from `core`'s formulas on the changed copy that the
     speed line already uses, never worked out in the screen. `Info` joins
     `PREPARATIONS` and the help bar through the keymap (`keyboard-input`
     skill). 1696 compares gear in the shop: use one helper for both.

## Acceptance criteria

- [ ] `weapons-and-items.md` has an answer to each of the three questions and
      to the follow-up if it was asked, with Nick's words quoted.
- [ ] The rule for Retry and Restart is written if places can change.
- [ ] Every option he picked has a build ticket; none exists for one he
      turned down.
- [ ] The GDD parts above match the answers.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
