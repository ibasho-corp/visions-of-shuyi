---
id: "1625"
title: "A shop visit keeps what the walk did to the unit, and Chain Strike reads the board after the walk"
type: bug
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1625 — A shop visit keeps what the walk did to the unit, and Chain Strike reads the board after the walk

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; nothing was run. Two slips in `crates/core/src/battle.rs` and
`battle/arts.rs`, both from a value worked out before the unit walked:

- `visit_shop` overwrites the live unit with a copy made before the walk
  and restores only its HP, so an effect, the mount lock or
  a mount change from the walk (an Overwatch shot among them) is undone.
- `chain_strikes` is worked out before the user has moved, so an ally's
  aura (Leadership) counts from the user's old tile.

## Nick input

`None.` The written rules cover both.

## Scope

**In:** the two slips.

**Out (do not do):**
- The forecast's struck rows (1626) and the AI's odds (1627): any order works.
- Wider random-play tests (1645), which wait for this ticket.

## Implementation steps

Expected size: about 30 production lines in `core`, 100 of tests. Write
each failing test first.

1. **Shop.** `Till` changes only the unit's `loadout`. Write back that
   field alone in `visit_shop` and drop the HP workaround.
2. **Chain Strike.** Give `chain_strikes` the user's `dest` and use it for
   the user's position in `bonuses` (`skills.rs`) and `partners_near`
   (`supports.rs`). `fighters` calls both and takes a `Fight`, so an optional
   `(UnitId, Pos)` field there reaches them without a new argument; the other
   `Fight`s leave it `None`.
3. Run the replay tests and `cargo xtask playtest`; re-record the wins that no
   longer win (`cargo xtask bot-wins <battle>`, ADR-0130) and give the changes
   in the PR.

## Acceptance criteria

- [ ] A shopper keeps its wounds and an effect put on during its walk.
- [ ] A Leadership holder who walks out of range before Chain Strike gives no
      bonus to it, and one who walks into range does.
- [ ] The ticket changes no game system: no GDD part.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, in `crates/core/src/battle/tests/` (`reactions.rs` has `on_watch`,
  `strikes.rs` the Chain Strike cases): one per criterion.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
