---
id: "0534"
title: "The bots' army repairs and shops at Preparations, as a player would"
type: feature
milestone: M4 Enemy AI
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 0534 — The bots' army repairs and shops at Preparations, as a player would

## Context

Found by 0080 (how the army gets through armour), which printed the army
the bots bring to Chapters 2–4 (`trpg_bots::arrival`, Classic, at
`assets-private.rev` e6606a53): nobody ever repairs a weapon, so by
Chapter 4

- Tamsin's only weapon, her Iron Spear, is at **0/20** (broken: half
  might, hit −20, no arts; `weapons-and-items.md`, *Durability*);
- Aske's only weapon, her Iron Bow, is at **2/20**, and the lead's Iron
  Sword at 2/20.

A player would repair them: the Preparations shop repairs from Chapter 2
(`weapons-and-items.md`, *The Preparations shop*, Nick's option C; a Steel
Bow at 10/25 costs 216 gold to repair). `arrival::prepare`
(`crates/bots/src/arrival.rs` ~:251) fills only the pack: "Weapons,
armour and loadouts stay as they are" (*the agent's starting rule*,
`docs/playtesting.md`, *The army*). So the bands of Chapters 3 to 5 are
measured with an army weaker than any player's, and every balance ticket
of Lane I (0333 above all: it changes what bows and spears do) reads
them.

Nor does it ever buy gear. `weapons-and-items.md` (*Forging*) says every
story battle is balanced for an army that only buys from the shop, but this
army doesn't buy. By the data a player has had about 7,200 gold on the
required path before Chapter 5's Preparations, and up to about 11,700 with
Chapter 4's two optional fights; the four units with no Steel weapon could
have one for 2,360 together. Good weapons won earlier stay in the stock
too.

`crates/bots/src/army.rs` already picks gear for the skirmishes' reference
army (`gear`, `on_sale`): the best the basic shop sells by a chapter, for
free. This ticket reuses it and charges the gold.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): widened from repairs to a modest
shopping pass, so the bots' armies are re-recorded once.

## Nick input

None. Verified by tests and the bots' tables in `docs/playtesting.md`.

## Scope

**In:**

- `prepare` repairs before it fills the pack, when the battle's shop
  repairs (`ShopKind::repairs`): every weapon the fielded units carry
  whose durability is under **half** its maximum, the lowest share first,
  while the gold pays for it (`shop::repair`, `crates/core/src/shop.rs`,
  as `Preparations::repair` does, `crates/core/src/prep.rs` ~:664; the
  cost is `shop::repair_cost`). Then the pack as today, with
  the gold left. (*The agent's starting rule*, tunable: a player repairs
  what is nearly worn out, not every chip.)
- A broken weapon (0 left) is repaired first among equal shares.
- **Then a shopping pass** (*the agent's starting rule*, tunable), for each
  fielded unit in roster order:
  1. **Equip from the stock:** a weapon it can use, into a free slot, when
     it is better (rank, then might, then price, as `gear` compares) than
     every weapon of that kind it carries; armor by the rule in 3. Nothing
     is thrown out or sold.
  2. **Buy a weapon:** of the kind it has equipped, the best the shop sells
     that it can wield, when it carries none that good and has a free slot.
     A unit that fights with spells buys none.
     **Put the better weapon in hand:** `gear_from_stock` keeps the old one
     equipped while the unit can still wield it, so after 1 or 2 set
     `loadout.equipped` to the new slot when it is of the kind the unit had
     equipped. A unit with a spell equipped keeps the spell.
  3. **Armor, from the stock or the shop:** only a piece that lowers neither
     its Def, its Res nor its attack speed (`BattleSetup::attack_speed`)
     and raises Def or Res. So nobody buys Iron Plate for its Def alone.
  Keep back enough gold to fill the pack (its free room after the stock's
  own consumables × the price of the dearest consumable on sale), and stop
  buying when a purchase would go under it. The order is repairs, shopping,
  pack.
- **Who shops:** the army of the Normal and Hardcore bots (Classic). The
  Casual bot's army (Casual mode) repairs but doesn't shop: it stands for a
  newcomer who hoards.
- **Only the battle being measured gets the shopping pass**, never the
  recorded wins before it: Casual and Classic replay the same recorded
  commands, so both must start those battles with the same gear. `setup`
  in `arrival.rs` takes a flag that only `arrival_with` sets, for
  `GameMode::Classic`; `win` and `start_of` never do. Repairs apply
  everywhere.
- `cargo xtask playtest <battle> --no-shop`: the same run without the
  shopping pass, to compare. A flag, off in CI, not a second gated run.
- The playtest report's army lines show Classic's gold and pack and call
  Casual's "the same but for the mode" (`army` in
  `crates/tools/src/playtest.rs`): no longer true, so correct that doc and
  add each unit's equipped weapon to its line, so that a report shows what
  was bought.
- `docs/playtesting.md`, *The army*: the sentence on Preparations says
  the army repairs its worn weapons, shops, then fills the pack, who shops,
  and `--no-shop`.
- 1276 calls the bots' army of today "the shop-only army": change its text
  to say that this army, shopping pass included, is that one.
- Re-run the bots on Chapters 3, 4 and 5 (both seed ranges, `--bot all`)
  with and without `--no-shop`, and record the tables. If a chapter
  leaves its band, say so in the PR and the tables. Bringing it back is
  **0876**'s job, the balance pass that follows this ticket and starts from
  its tables, not this one's.
- If a recorded playthrough no longer wins with the repaired army (a
  stronger hit kills earlier and a later command finds no target),
  re-record it and say so. Since 0531 the bots' army comes from their
  own 24 lines of recorded wins (`crates/bots/wins/`, ADR-0130): the
  playtest names the battle and line that stopped winning, and `cargo
  xtask bot-wins <battle>` records it and every battle after it.
  `trpg-ui`'s `chNN_winnable.rs` fixtures don't move the bots' army.

**Out (do not do):**
- Accessories, town shops and selling (later, with 1700's answers).
- Any shop's stock or prices; forging (1276).
- The reference army's shop chapter and the bots' item limit (1634; either
  order).
- Balancing a chapter back into its band (0876, the Lane I tickets).

## Implementation steps

1. Read `arrival.rs` (`prepare`, `setup`), `prep.rs`
   (`Preparations::repair`, `WeaponAt`) and `shop.rs` (`repair`,
   `repair_cost`, `ShopKind::repairs`).
2. Add the repair pass at the start of `prepare`, with the threshold as a
   named constant and a comment saying it is the agent's starting rule.
   Run it and re-record the wins (`cargo xtask bot-wins --all`) first: only
   repairs change them.
3. Add the shopping pass: share the "best usable weapon of a kind on sale"
   part of `army.rs`'s `gear` as a helper, and use `BattleSetup::buy`,
   `unusable` and `gear_from_stock`. Add `--no-shop` in
   `crates/tools/src/playtest.rs` (`stage`).
4. Unit tests in `crates/bots/src/arrival/tests.rs`.
5. Run the bots on Chapters 3–5 and update `docs/playtesting.md`.

**Expected size** (ADR-0101): about 180 production lines, 250 of
tests, plus the playtesting tables and the re-recorded wins (data).

## Acceptance criteria

- [ ] A test: the army arriving at Chapter 4 has no weapon under half
      its durability (Tamsin's Iron Spear is no longer broken), when the
      gold pays for it.
- [ ] A test: with too little gold, the lowest share is repaired first and
      the pack gets what is left.
- [ ] A test: a battle whose shop doesn't repair (or that has no shop)
      changes no weapon.
- [ ] Tests of the shopping pass: the same setup gives the same purchases;
      it never overspends; no unit gets gear it can't use; a unit with no
      weapon as good as the shop's buys one; Iron Plate that lowers Res or
      attack speed isn't bought; the pack's gold is kept back.
- [ ] A test: the Casual army doesn't shop, the Classic army does, and the
      recorded wins of both modes still play.
- [ ] A test: a better weapon already in the stock goes into a free slot
      before anything is bought, and the unit starts the battle with the
      better weapon in hand, bought or not.
- [ ] `--no-shop` gives the army without the pass.
- [ ] 1276's text names this army as the shop-only army (its *The bots'
      army* paragraph and step 1).
- [ ] No game system changes, so no GDD part does (AGENTS.md rule 11).
- [ ] The bots' tables for Chapters 3–5 after the change are in
      `docs/playtesting.md` and the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the repair pass (threshold, order, gold, no-repair shop) and the
  shopping pass (above).
- Integration: the arrival tests of Chapters 3–5; the bots' runs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
