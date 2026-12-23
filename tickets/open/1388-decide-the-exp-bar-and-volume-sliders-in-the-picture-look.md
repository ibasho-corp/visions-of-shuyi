---
id: "1388"
title: "Decide: the EXP bar's look, place and timing, the level-up page, the volume sliders, and where HP bars change color"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1379"]
nick_input: decision
completed:
---

# 1388 — Decide: the EXP bar's look, place and timing, the level-up page, the volume sliders, and where HP bars change color

## Context

1379 (question 4, `docs/design/look-and-feel.md`, *Windows (the picture
look)*) put every HP gauge on Barely Games' Pixel Quest
`F-UI_DynamicBar_A1` (made symmetric), filled green, yellow or red by the
HP left. Its mockups drew the EXP bar the same with a gold fill, and the
Options screen's volume sliders (music, sound, ambience, voices) on
Post-Baroque's `UI_ChargeFrameA_2` with a gold fill. Nick, 2026-11-27:
*"exp bar probably different?"* and *"volume slider I didnt like the pick
you had. probably new ticket for volume and exp bar."*

**Where the EXP bar shows.** Mostly in a small box at the top of the map after
each fight, heal or skill (`EXP_BOX` and `paint_exp`,
`crates/ui/src/screens/battle/glyph/progress.rs`): the unit's name, `EXP`, a
bar of 20 cells and the running total. Then on the results screen, a row per
unit (`crates/ui/src/screens/results/glyph.rs`). The level-up page has no EXP
bar. The sliders are on Options, one per volume, in percent (0882).

1714 decides the size of text in menus and battle windows and names this
ticket in its `blocks`: it comes first. Draw every bar, number and slider at
the size it chose.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): where the EXP bar
shows is corrected, and six more questions about the same bars and pages are
asked in the same sitting.

- **HP colors.** The battle screen has two rules at once. The bar under a
  unit on the map (`hp_fill`, `crates/ui/src/screens/battle/units.rs`) turns
  yellow at 2/3 of the HP and red at 1/3. The gauge in the side panel, unit
  info, the forecast and the fight (`band`, `crates/ui/src/frames/gauge.rs`)
  turns yellow at 1/2 and red at 1/4. So a unit with 18 of 30 HP is yellow
  on the map and green in the panel. `look-and-feel.md` has both as tunable
  values (*Units on the map*, *HP bar*; *Windows (the picture look)*, *The
  HP colours' thresholds*).
- **The EXP bar's wait.** After every fight that earns EXP the bar fills
  for 0.6 s and holds for 0.5 s (`PROGRESS_TIMINGS`,
  `crates/ui/src/screens/battle/progress.rs`). The game stands still for
  those 1.1 s (half with Animation speed: Fast), in the enemy's phase too and
  with Combat animations Off. In a
  battle the size of `ch01` that is roughly 40 s (an estimate).
- **The gain and the place.** Nothing says how much was gained: a total of 18
  could be +18 or +2. And the box is at the view's top edge while the unit that
  fought, and the level-up rays, are elsewhere.
- **The level-up page** plays the same for every roll: one fanfare, one "happy"
  portrait (`LEVEL_UP_EXPRESSIONS`, `battle/progress.rs`), one small banner. The
  rolls differ a lot. Computed from `classes.ron` (talent and the minimum of 2
  included), the lead gains 3.3 of the 7 stats on average, 5 or more in 14% of
  level ups, 6 or more in 2.5% and all 7 in 0.2%; the rider and the archer 5 or
  more in 7–8%, the guard in 4%. The character's talent stat (+20% growth) isn't
  marked.

**The kits are in `library/` at the current pin** (`cargo shuyi
private-assets --library`): `barely-games/`, `tiopalada/`, `opengameart/`,
`untied/` and `hypnobius/`. A file this ticket adds to the private
repository goes on a private branch, with its pin file in this PR (`cargo
xtask assets-pin --add`, ADR-0135; the `content-change` skill).

1386, 1387 and 1388 mock up the same windows from the same kits: rebuild
the compositor once, from 1379's completion notes, and ask the three in one
sitting once 1714 is answered, 1386 (the font) first.

## Nick input

**Decision**, with the `ask-nick` skill over mockups in the picture look
(mockups from bought art stay local, ADR-0040), in
three messages. Bars, fills and sliders come from the owned kits (Pixel Quest's
*Dynamic Bars* and *Slide Bar*, Post-Baroque's *Health Bars* and *Sliders &
bars*, Royal Crown's meters, ByteWright's bars) and, if none fits, store
candidates (hand-made only). Every question also takes "or describe your own".

### Message 1: the EXP bar

Mock up the box after a fight **first**, moving, over a real Chapter 1 frame;
the results rows with the same bar second.

1. **Which bar and fill?** Several from the kits.
2. **Does it show what was gained?**
   - **A. Only the total**, as today.
   - **B. `+18` beside the total** (recommended). Shows, without a lesson, that
     a kill pays far more than a hit. Downside: one more number in a small box.
     *Cost:* about 20 lines.
   - **C. `+18` counting down into the bar** as it fills. Livelier. Downside:
     hard to read in 0.6 s. *Cost:* about 40 lines.
3. **Where does it sit after a fight?**
   - **A. At the top of the map**, as today. Always the same place. Downside:
     far from the unit.
   - **B. Just above or below the unit that earned it** (recommended), so the
     bar and the level-up rays are in one place. It must not cover the unit nor
     leave the view, so near an edge it changes sides. Downside: it moves
     around, and may cover a neighbor. *Cost:* about 60 lines.
   - **C. In the fight's own name-and-HP plate**, as the fight ends: no trip back
     to the map, up to 1.1 s less for each fight. Downside: heals, skills and
     fights with Combat animations Off still need the box on the map, so there
     are two places. 1714 decides how those plates look: draw its answer.
     *Cost:* about 150 lines.

### Message 2: its timing, the HP colors and the sliders

4. **When does the EXP bar hold up the game?** With moving mockups, in the
   place he picked.
   - **A. As today:** it fills for 0.6 s, stays 0.5 s, then play goes on.
     Clear, but the longest wait.
   - **B. Shorter:** 0.4 s and 0.2 s. Saves almost half of the wait.
     Downside: less time to read the number. *Cost:* two numbers.
   - **C. It fills while play goes on:** the next enemy acts and the cursor
     moves; only a level-up stops play. Saves nearly all of it. Downside:
     easy to miss. *Cost:* medium, and a second award that comes while a bar
     is up has to wait its turn or join it.
   - **D. C in the enemy's phase and with Combat animations Off, A in your
     own phase** (recommended). The wait goes where nobody is choosing
     anything. Downside: two behaviors to learn, and C's cost.

   How long the level-up pages take is not asked.
5. **At how much HP do the bars change color?** With a picture of one unit at
   18 of 30 HP, on the map and in the panel.
   - **A. Yellow at 1/2, red at 1/4, everywhere** (recommended: the gauges'
     newer rule). Red then means real danger. Downside: the map's bars warn
     later than today.
   - **B. Yellow at 2/3, red at 1/3, everywhere.** An earlier warning.
     Downside: more of the army is yellow or red, so the colors say less.
6. **The volume sliders:** which slider (track, fill, handle)? The mockup shows
   it ten cells wide, as the screen lays it out today; a wider one also moves
   the number beside it, so say so if one is shown.

### Message 3: the level-up page

Show the page moving, with its sounds, at 2, 4, 5 and 7 stats gained. **No
option changes a roll.**

7. **Does a great level up get a bigger flourish than a poor one?**
   - **A. All alike**, as in the Game Boy Advance Fire Emblems. No cost.
     Downside: the best roll passes like the worst.
   - **B. Three grades** (recommended): 2 or 3 stats as today; 4 or 5 add a gleam
     and a fuller last chord; 6 or 7 turn the banner gold, with a longer fanfare.
     For the lead that is about 60%, 37% and 2.5% of level ups. Downside: a
     poor roll may feel poorer. *Cost:* about 100–150 lines, and one or two
     sounds he picks on a listening page.
   - **C. The character reacts:** another expression by how many stats rose. In
     Fire Emblem Awakening characters comment on their level ups. Check first
     which portraits have a fitting expression. Downside: spoken lines wait for
     the writer (0766). *Cost:* about 40 lines.
8. **Does the character's talent stat stand out when it rises?**
   - **A. No**, as today.
   - **B. A mark on its row, and its own note when it rises** (recommended). It
     teaches who is good at what. Downside: one more mark to explain. *Cost:*
     about 40 lines.

1615 (where the battle makes the player wait) asks which keys pass the EXP
bar, not how long it takes. Either order works: read its answer first if it
has one.

## Scope

**In:**
- The rounds until all eight are answered; the answers and Nick's words in
  `look-and-feel.md`, *Windows (the picture look)*, question 4, the level-up
  page beside it. The HP colors' answer also replaces the two passages named in
  Context, the EXP bar's timing goes to `options.md` (*Speeds*), and new
  level-up sounds to `audio.md`.
- Any purchase sorted into the private repository's `library/` with its
  licence and recorded in `THIRD_PARTY_ASSETS.md`.
- **The build tickets** (`write-ticket`; 1382, which built the gauges, is
  done):
  - *The bars:* the EXP bar (its picture, gain and place) and one HP
    color rule. No engine work: the EXP bar is the game's own painter
    (`paint_exp_bar`, `battle/glyph/progress.rs`). The rule is
    one `hp_band` in `crates/ui/src/screens/battle/units.rs` that both
    `hp_fill` and the gauges read. `gauge::band` goes, and so do the second
    rounding rules (`gauge::fill_px`, `lit_fill`), for one fill rule. It
    names every bar that changes: the map's in both looks, the glyph look's
    panels (`paint_hp_bar`) and the Playdate's
    (`screens/battle/playdate.rs`), with their pinned tests and snapshots.
    1234 puts the lost-HP painters together in the same file; either order
    works.
  - *The sliders*, a ticket of their own: the engine's Options skin prints a
    volume as text, ten block characters and a number, and
    `crates/ui/src/screens/options.rs` only calls it (`paint_framed`). The
    ticket starts with the `engine-friction` judgment between two ways: the
    game's own Options painter over `OptionsView`, or an engine change (Nick's
    OK first, the engine-change skill): a hook that hands the game each value
    bar's cells, level and maximum after painting.
  - *The timing*, unless he picks A: `progress.rs`, and for C or D every
    place in `screens/battle/mod.rs` that waits while `progress` is set
    (`drive_ai`, the player's keys).
  - *The level-up page*, if an answer changes it: the grades' limits are data,
    the flourishes obey the motion and flash settings (0093) and are skipped
    with the page. 1683 edits the same pages: either order.
- GDD Part 7: its lists of what is undecided name the EXP bar and the
  sliders, and it gives the HP colors' thresholds. Part 8 if its text would
  now be wrong (AGENTS.md rule 11, the `content-change` skill).

**Out (do not do):**
- The HP bars' picture and fills (decided by 1379); only where their colors
  change is asked.
- A living unit's bar on the map that shows no pixel at 1 HP: a plain bug
  that needs no answer, fixed by 1662. Either order works.
- Building any of it (the filed tickets).
- Growths, EXP amounts, or anything that changes a roll; text sizes and the
  fight's plates (1714).

## Implementation steps

1. Read 1714's and 1615's answers if they have them, 1379's completion notes
   and the code named in Context.
2. Mock up and ask message 1, then 2, then 3, as *Nick input* says. Record each
   answer the day he gives it: a later message draws the earlier answers.
3. Write the answers into the design files, then file the build tickets.
4. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] The eight questions answered by Nick, quoted in the design files above.
- [ ] The build tickets filed: the bars, the sliders, the timing unless he keeps
      it, and the level-up page if it changes. Each names 1714's text size.
- [ ] GDD Part 7 (`assets-private/gdd/`) has the answers.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
