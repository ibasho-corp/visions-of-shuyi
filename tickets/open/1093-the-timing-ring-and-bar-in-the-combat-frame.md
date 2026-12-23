---
id: "1093"
title: "The timing ring and bar in the combat frame, and the Timed presses option"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1092"]
nick_input: answer-first
completed:
---

# 1093 — The timing ring and bar in the combat frame, and the Timed presses option

## Context

Nick's search for the game's storefront hook (2026-11-16) chose legendary
beasts fought as a raid, on top of three battle systems that make the
enemy's turn the exciting part (0085–0088, 0772, 1091–1099, 1275–1281). 1092
put timed presses in the rules: a strike due a press is graded miss, good or
perfect, the grades ride in the command (an act with presses,
`Command::presses`; missing ones Good), and `BattleState::rehearse` says
what a command would do with the presses so far. Here the player presses
**in the combat frame** (Nick: "the parry should be inside the combat frame
rather than overworld frame. And there should be some timing indicator"): a
ring closes on the target and a bar shows the good and perfect zones, as in
the rough animation Nick saw. Plus the **Timed presses** option (On,
Assisted, Off: Off counts every press as Good). 1094 (Steal the Turn) builds
on the perfect parry shown here.

**The look, the key and the windows come from 0086's answers** in
`docs/design/timing.md` (the ring, the bar or both; which Action is the
press; the options and their default; whether bots and Casual play
Good). Where they differ from the sketch here, the decision wins.

**The hard part:** today a command is applied first and its fight
played after. `BattleScreen::apply` (`crates/ui/src/screens/battle/mod.rs`)
applies it, then builds a `Playback` (`playback.rs`: `Beat::Intro`,
`Flash`, `Result`, `Gap`, `Fall`, `Scene`, `Outro`; `Timings`; a
`HurryClock`: held Confirm ×4, Cancel skips). In an AI phase `apply_ai`
applies the AI's command, then `AiAction` (`ai_phase.rs`) shows the pan
and walk from the units as they were, then the fight. **Presses must be
known before the command is applied**, so a fight with a press due plays
from rehearsals and is applied after its last press.

The combat frame is the stage (`stage.rs`, `stage/view.rs` `StageView`,
`stage/motion.rs`; painted by `stage/glyph.rs` and `playdate/stage.rs`;
ADR-0054, ADR-0056); with Combat animations Off
(`ShuyiSettings::combat_animations`) the fight box shows instead. The
Options screen is `screens/options.rs` (`Row`, `OptionRow::new`) and
`options/playdate.rs`.

**PC and web only.** The Playdate's fights run below 30 frames a second,
and a window can't be fair there until 1078 has measured a steady rate on
the device. The Playdate is a hoped-for target, so the ring doesn't wait
for it (either order with 1078): until then the Playdate build treats
Timed presses as Off (every press Good) and hides the option's row. This
ticket's last step files the Playdate's ring as its own ticket.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): no longer blocked
by 1078; the Playdate's half is a follow-up ticket.

## Nick input

**Answer first:** ticket 0086 (through 1092). Nothing after merge:
verified by tests and `cargo shuyi frame-png` pictures in the PR; how
the windows feel goes in Completion notes for a later playtest.

## Scope

**In:**
- A pressing mode: the fight plays from rehearsals, each strike due a
  press shows the ring and bar and is graded, and the command is applied
  with its presses; for the player's attacks, the AI's attacks on the
  player's units and Overwatch shots, in every phase.
- The ring, bar and grade in the stage view, painted by the PC stage
  skin.
- The press Action, if 0086 adds one, with its defaults.
- The Timed presses option and its Options row; Assisted widens the
  windows.
- On the Playdate: presses always Off, the row hidden.
- Filing the Playdate's follow-up ticket.
- `docs/ROADMAP.md`, the storefront hook's row 2: drop "(also after 1078,
  …)" if nobody has yet.

**Out (do not do):**
- Steal the Turn and the grey world (1094).
- Beast parts in the frame (1097).
- The Playdate's ring, pictures, wider windows, button timing and bench
  line (the follow-up ticket).
- Lag calibration, unless 0086 decides it (then a ticket of its own).

## Implementation steps

Expected size (ADR-0092): about **620 production lines** in `ui`
(pressing mode ~250, press beats ~100, stage view and PC skin ~150,
option ~60, AI phase ~60) and the ring picture.
Comparable: 0413 (the combat stage). Measure with `cargo xtask
code-lines`; at 3× run `engine-friction`.

1. Read `docs/design/timing.md`, `options.md`, `controls.md`, the
   `keyboard-input` and `shuyi-input` skills, ADR-0038, ADR-0054,
   ADR-0056, and 1092's ADR.
2. **Press beats.** In `playback.rs`, a strike whose `Strike::press`
   is `Some` gets a `Beat::Press { bout, strike }` before its `Result`,
   `Timings::press` long, during which the ring closes; the window is
   centred on its end (the blow lands). The press beats run in real
   time: held Confirm and the speed settings don't hurry them (if
   Confirm is the press key, holding it no longer hurries a fight with
   presses). Cancel skips the fight and counts every press left as
   Good.
3. **The pressing mode** (`screens/battle/press.rs`, `Mode::Pressing`
   in `mode.rs`): holds the command, the presses so far and a
   `Playback` built from `state.rehearse` of the act with the presses so
   far.
   Each time a window closes the grade is added and the rehearsal is
   built again; by 1092's promise everything before the clock stays the
   same, so the new playback continues at the same time. When the last
   press is graded, `apply` the act with its presses and keep playing its
   playback from that time (scenes already taken stay taken). A test
   asserts the applied events equal the last rehearsal's.
   A rehearsal copies the battle once per press, never per frame:
   measure one with `cargo shuyi bench` (a scenario in `bench/`, against
   the desktop's and web's budgets, `docs/targets.md`); if it misses the
   frame budget, start it during the run-up beat before it is needed.
4. **When it presses.** Only with Timed presses On or Assisted, Combat
   animations On, a target other than the Playdate, and a strike due a
   press in the rehearsal; otherwise the screen sends the command as
   today (every press Good). Ask in one function, so the follow-up
   ticket turns the Playdate on in one place.
5. **The AI phase.** `apply_ai`: if the AI's command has a press due,
   don't apply it yet. Build the `AiAction` from the rehearsal's
   `UnitMoved` path, with `Mode::Pressing` as what follows; until it is
   applied the map shows the walker at the end of its path, not back at
   its start (`AiAction::units`). Update `ai_phase.rs`'s module docs.
6. **Grading.** The press is timed from the frame its button went down, on
   the screen's clock (no wall clock). The windows (good, perfect, per press
   kind; Assisted's) are *tunable* constants beside `Timings`, never read in
   a skin.
7. **The view.** `StageView::press: Option<PressView>` (the press's
   word, such as `PARRY`; the ring's closing from 1 to 0; the bar's
   good and perfect zones and its marker; the grade once pressed),
   built in `stage::view_for`. The help bar names the player's press
   key (`widgets::help`), never a fixed key.
8. **The skin** (ADR-0038). `stage/glyph.rs`: the ring as frames of a sprite
   from an asset file (`assets/images/press_ring.png`, our own picture made
   with the `ascii-art` skill, a row in `assets/images/README.md`), around
   the target's picture; the bar as cells under the plates, as
   `paint_hp_bar` draws. The grade pops up like a strike's result; a perfect
   one flashes the stage (`StageView::veil`).
9. **The press Action** (if 0086 adds one): `keyboard-input` *Adding an
   action* (the `Action`, `keymap.ron` in every layout and `pad`,
   `KEY_ROWS`, the keymap test). The `playdate` table gets it in the
   follow-up ticket.
10. **The option.** `ShuyiSettings::timed_presses: PressTiming { On,
    Assisted, Off }`, `#[serde(default)]` at 0086's default (old
    settings load with it), a `Row::TimedPresses` on the Options
    screen, in `PC_ONLY` (`screens/options.rs`) so that the Playdate hides
    it, words in `assets/lang/`. If 1168 is
    done, as the engine's enum row; if not, as `OptionRow::new` like
    `CombatAnimations`, and 1168 takes it along.
11. **The Playdate's follow-up ticket** (`write-ticket`, `blocked_by` 1078
    and this one, about 80 production lines): the ring, bar and grade in
    one bit (`playdate/stage.rs`), its `frame-png` pictures, its wider
    windows, the press timed from the frame `pad_pressed()` saw (A is a
    chord button, whose Confirm can arrive after the chord window:
    `keyboard-input`, *The Playdate*), the action's `playdate` binding, the
    option's row out of `PC_ONLY`, a rehearsal within the Playdate's
    frame budget on the bench, and the Playdate's grey world and picture of
    a stolen turn (1094) if 1094 is done without them. If 1078 is already
    done with a steady rate, leave it out of `blocked_by`.

## Acceptance criteria

- [ ] Harness tests: `a_press_in_the_perfect_zone_records_perfect`,
      `no_press_records_a_miss`, `with_presses_off_no_ring_shows_and_the_command_has_no_presses`,
      `skipping_a_fight_counts_the_presses_left_as_good`,
      `holding_confirm_does_not_hurry_a_press`.
- [ ] `an_enemy_attack_is_applied_after_its_parry`: in an AI phase the
      battle is unchanged until the last press, and the walker stays at
      its destination meanwhile.
- [ ] `the_applied_fight_matches_its_last_rehearsal`.
- [ ] A rebound press key works; the help bar names it (both layouts and
      a pad).
- [ ] Old settings load with Timed presses at its default.
- [ ] Snapshot tests of the stage view with the ring at three moments,
      and of the Options screen with the new row.
- [ ] `cargo shuyi frame-png` frames over time (`--every 0.05 --count
      8`) of a parry in the PC look, in the PR.
- [ ] `on_the_playdate_every_press_is_good_and_the_option_is_hidden`
      (`Harness::as_target`).
- [ ] The bench: a rehearsal fits the desktop's and web's frame budget, or
      the PR says what it does instead.
- [ ] The Playdate's follow-up ticket is filed and named in the
      Completion notes.
- [ ] The GDD (Part 3, *Battle rules*, and Part 8 for the option) says what
      this built (timed presses), through the `content-change` skill (AGENTS.md rule 11), or the PR says why its
      text is still right.
- [ ] All gates in the `run-gates` skill pass, `cargo shuyi check-keys`
      included.

## Tests required

- Unit: grading at window edges; press beats laid out only for strikes
  due a press; Assisted's windows wider.
- Integration (Harness): the cases above; on the Playdate, a fight plays
  as today.
- Snapshot: the stage with the ring; the Options rows.
- Bots: unchanged (they send no presses).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
