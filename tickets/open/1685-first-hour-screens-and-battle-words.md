---
id: "1685"
title: "First hour: the lead screen finishes with Confirm, the guide's box lesson ticks at the right press, and battle texts are true and whole"
type: bug
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1643", "1662"]
blocks: ["1064"] # a new player can loop on the lead screen, and the first lesson hides the next one
nick_input: none
completed:
---

# 1685 — First hour: the lead screen, the guide's box lesson and the battle's words

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Five small faults
a new player meets in the first hour:

1. **The lead screen loops.** In `crates/ui/src/screens/lead_select.rs`,
   Confirm on the name opens the typing box, and closing the box
   (`close_name`) leaves the cursor on the name. Enter is both Confirm and
   "done", so a player who keeps pressing it opens the box forever (11
   presses in a run). Start is reached only with Up or Down.
2. **The guide's box lesson ticks too soon.** The `keys` lesson asks to hide
   her box and bring it back. `Guide::toggle_box` (`screens/battle/guide.rs`)
   ticks it on the first press, so the next lesson opens at once, and the
   second press the text asked for hides that one.
3. **Unit info cuts texts mid-word.** `screens/battle/glyph/info.rs` cuts a
   skill's effect at 23 cells and a timed effect's at 18, with no mark: 8 of
   the 48 skills' texts are longer (the longest is 36), and so are the
   stances that react or block (31 to 32).
4. **Six wrong words** (step 4).
5. **The Skills tip** sends the player to Arts or Skill for an active skill,
   but a spell active such as the mage's is a line of the Magic list
   (`combat-arts.md`, *The arts menu*).

## Nick input

None. The rules are written; the words follow them. The pause on dialogue
writing allows short tips in plain words (the `story-writing` skill).

## Scope

**In:** the five fixes, in the PC and Playdate skins where both show them.

**Out (do not do):**
- The new-game flow, such as Confirm on the portraits going straight to
  Start (0860).
- Which effects have a text and how many unit info lists (1643 and 1662,
  done first: they change the same functions).
- How skills and arts describe themselves (1728), and lesson items whose key
  is unbound (1656, either order).

## Implementation steps

Expected size: about 150 production lines, 250 of tests. Write each failing
test first.

1. **Lead screen.** In `close_name`, on `NameEvent::Done` set `self.row =
   Row::Start`, for the typing box and the controller's letter grid. Cancel
   leaves the row and the old name.
2. **Box lesson.** In `toggle_box`, read `self.lessons.tucked()` before the
   toggle and call `notice(Pressed(GuideToggle))` only when it was true, so
   that it ticks when the box comes back. While it is hidden, the strip already names the key.
   Change *ticked by the first press* in `docs/design/tutorial.md`
   (*Putting Vix's box away*).
3. **Unit info.** Wrap instead of cutting, measured in cells
   (`CellWidths`): a skill's effect and an effect's `mods` line take a second
   row when they need one, and what is below moves down. Let the Skills
   heading start under the last effect row when the effects reach it. Lists
   that then don't fit end with 1662's `+n more`. Look at
   `playdate/info.rs` too: it has other widths.
4. **Words**, in `assets/lang/en/ui.ron` and the code named:
   - `battle.mods.speed` becomes `{n} AS`, the side panel's word. The data
     changes attack speed only, not Spd, which also gives avoid.
   - `spell_label` (`magic.rs`) shows what a heal restores for this caster
     (Mag 5: `HP+15`), as `plan_cast` in `core/src/battle.rs` works it out:
     the spell's power, the Mag with gear and the healing skills' bonus. Move
     that sum into one public function of `core` that both call. The
     description under the list keeps the formula. Correct the examples in
     `magic.md` and `combat-arts.md`.
   - `battle.reason.uses_left` gets a plural (`1 use left`), written as
     `battle.rewind.charges` is. Correct both
     documents' quotes.
   - `battle.rewind.phase_ended.other` becomes `Other phase ended`, the
     name in `turn-structure.md`.
   - The movement type is printed as its raw id (`foot`) by `info::view` and
     `class_change.rs`. Leave it out of unit info where a class tag says it
     already, and give the ids text keys (`movement.foot` and so on) that
     both screens read.
   - Preparations' weapon line (`prep.weapon_detail`, `preparations.rs`)
     shows Crit when it isn't 0. The line is padded to 21 cells: check that
     the longest weapon name with a crit still fits its row.
5. **Skills tip.** In `assets/data/tips.ron` and
   `assets-private/content/data/tips.ron` (the `content-change` skill), name
   all three places in at most 3 lines of 60 characters, for example:
   `use an active / one from Arts (weapons), Magic (spells) or Skill (the
   rest).` Its line id changes: make the clip again (`cargo xtask voice
   generate --scene vix`, `docs/voice.md`) and drop the old one. A test
   refuses a tip with no clip where `voice/` is present, so if the clip
   can't be made in this session, leave the tip out and file a ticket for it.

## Acceptance criteria

- [ ] A Harness test that presses only Enter from the mode screen reaches
      the chapter card; so does one with only the controller's Confirm and
      the letter grid's done; Cancel keeps the old name and row.
- [ ] One press of the box key leaves the lesson open, tucked and unticked;
      the second ticks it and the next lesson opens whole.
- [ ] `every_skill_and_stance_text_fits_unit_info`: for every skill and
      every art's stance in the content tables, the wrapped text holds every
      word and fits the rows it is given, in both skins.
- [ ] A test for each of the six words; the attack speed and Spd bonuses
      read differently; the heal line equals what the heal restores to a unit
      missing more HP than that; every movement type of `terrain.ron` has a
      text key.
- [ ] A content test maps each kind of active (weapon, spell, neither) to
      the menu entry that lists it, with a comment naming the Skills tip.
- [ ] The ticket changes no game system: no GDD part changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the texts, the core's heal function, `toggle_box`, `close_name`.
- Integration: the two Harness runs from the mode screen.
- Snapshot: unit info with a wrapped skill and a wrapped effect, the lead
  screen, the spell list. Snapshots of the private content are accepted by
  hand in `assets-private/content/tests/`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick. Put the box lesson's new tick under
`### For the Act 1 playtest (1064)`.)*
