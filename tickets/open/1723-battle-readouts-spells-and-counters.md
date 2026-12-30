---
id: "1723"
title: "Battle readouts: each spell's numbers, the rewind list's counterattacks, room for the HP gauge, and what a Shove will do"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"] # today the playtest's players can't read an enemy caster's range, or see what a counter did
nick_input: none
completed:
---

# 1723 — Battle readouts: each spell's numbers, the rewind list's counterattacks, room for the HP gauge, and what a Shove will do

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Three readouts leave
out something the rules already know, and the HP gauge covers text. No rule
changes here.

1. **Spells.** Unit info gives each weapon a numbers row, but `InfoSpellView`
   holds only name and uses. An enemy caster's range can't be read anywhere.
2. **Rewind.** `combat_summary` (`rewind.rs`) counts only the attacker's
   strikes. A counter's damage, or an attacker felled by it, isn't written.
   And every enemy that stood still gets its own `waited` line: 11 of 17 lines
   after Chapter 1's first turn, by the audit's count.
3. **HP gauge.** Its picture is 26 pixels tall, its text row 16, and it is
   centered on that row (`dest` in `crates/ui/src/frames/gauge.rs`), so its
   caps cover letters above and below: in the side panel, and `HP` and `Hit`
   in the forecast.

4. **Shove.** Its preview line leaves the player to work out whether the
   target is pushed or blocked.

Built on 1382 and 0307.

## Nick input

`None.` Nothing changes in the rules. The wording, the row order and the
folding of waits are the agent's starting rules: list them under
`### For the Act 1 playtest (1064)` in the Completion notes.

## Scope

**In:**
- The four readouts above.
- Every skin that paints them: `battle/glyph*` (the picture look uses it too)
  and `battle/playdate*`. On the Playdate, add what fits its lines and say in
  the Completion notes what didn't. Its corner window for a unit stays name
  and HP (Nick, `look-and-feel.md`, *Side panel*).
- The gauge's other users: unit info, the fight box and the fight's stage.
  Check each; fix the ones that overlap.
- GDD part 8 (*The side panel*, *The attack forecast*, *Unit info*, *Rewind,
  banners, results and Game Over*) and part 3 (*The forecast and the side
  panel*), and `docs/design/look-and-feel.md` (*Side panel*, *Attack
  forecast*).

**Out (do not do):**
- Reasons in the forecast, and what the panel shows while a unit moves (1724).
- What lighting a keg will do, and its tints (1654).
- The rewind map's camera (1684).
- Any new mark or arrow on the map.
- The gauge's look, which Nick chose (1379). The title, its cinematic shots
  and the debug tools draw none of these windows.

Either order works with 1444, but this is best first: it places enemy casters.

## Implementation steps

Expected size: about 20 production lines in `core`, 130 in `ui`, 250 of tests.

1. **Spells.** `InfoSpellView` gets `numbers` and whether it allows no
   counter: `Mt 9  Hit 80  Crit 0  Rng 1`, `HP +10  Rng 1` for a heal, then
   `no counter`. Build it as `weapons()` builds its row, from `SpellDef`. Two
   rows a spell up to 5 spells; with more, one row each as today, so none is
   dropped (`SPELL_ROWS`).
2. **Rewind.** In `combat_summary`, sum the `Side::Defender` strikes that hit
   and didn't heal: `(hit, 11 dmg; took 6)`, and `fell` when
   `outcome.attacker_hp` is 0. In `RewindScreen::new`, fold a run of
   consecutive `Wait`s of one non-player phase that didn't move (`dest` is the
   unit's tile in `before`, `mount` is `None`) into one entry, `11 enemies
   waited` (`beasts` in the Beast Phase, `units` in the other sides' phase),
   whose `point` and `before` are the first one's. The player's waits stay as
   lines, and so does a wait after a move. A run of one keeps today's line.
3. **Gauge.** Give the gauge room instead of shrinking it: when the picture is
   drawn (`frames::gauge::gauge(ctx)` is `Some`), pass `hp_gauge` and
   `hp_change` a rect two rows high (32 pixels, and `dest` centers the 26 in
   it) and move everything below down one, in the forecast and the side panel
   alike. Freeing only the row under it isn't enough: it also reaches 5 pixels
   into the row above. The glyph look's one-row bar stays as it is.
4. **Shove.** Its preview line (`skills.rs`) gets `pushed 1 tile` or `blocked:
   5 damage` from `plan_push`. Each part must fit the forecast's 26 cells with
   its `· `.
5. All words go in `assets/lang/en/ui.ron`, all numbers come from the rules.
6. `cargo shuyi frame-png` pictures of each window before and after, in the
   private repository's `pictures/` (ADR-0146).

## Acceptance criteria

- [ ] Unit info of an enemy mage shows each spell's might, hit, crit and
      range.
- [ ] An attack answered by a counter names the damage taken; 11 enemies that
      stood still make one line, and rewinding to it restores the state
      before the first of them.
- [ ] No gauge sprite meets a text cell in the side panel, the forecast, unit
      info, the fight box or the stage.
- [ ] Shove's preview says whether the push is blocked.
- [ ] The GDD's parts 3 and 8 are updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: an attack spell, a heal and a no-counter spell; a counter that hits,
  and one that fells the attacker.
- Unit: folding stops at a player's wait, at a wait after a move and at a
  phase's end.
- Property: the push Shove's preview gives equals the push and damage events
  of the same command.
- Painted frame: in the picture look, each window above has no gauge sprite's
  rectangle over a cell holding a character.
- Snapshot: a mage's unit info.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
