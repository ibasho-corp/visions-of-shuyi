---
id: "1062"
title: "Playdate: the guide's tips and lessons don't talk about colors, a mouse or keys"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: decision
completed:
---

# 1062 — Playdate: the guide's words without colors or keys

## Context

Found while making 0066's mockups (2026-10-18). Some of the guide's
words are only true on the PC:

- Lesson `moving` ("Moving a unit", `lessons.ron`): four color words,
  three in its text (blue for where a unit can go, red for what it can
  hit) and one in the label of its second item. The Playdate has no
  color: move range is light dots, attack range diagonal lines
  (`docs/design/playdate.md`, *Telling things apart without colour*).
- Tip `export_profile` (`tips.ron`): its text says "keys" for the
  bindings a profile file carries. It shows on the profile screen, not in
  a battle.
- Lesson `keys` ("Played on the keys"): its text is about having no mouse
  and about changing keys. It has two items: open Options from the map
  menu, and hide the guide's box (`{GuideToggle}`), which 1545 already
  leaves out on the Playdate, where that action has no button. The
  Playdate has buttons and a crank, and Options is in its system menu as
  well as in the map menu (*Buttons and the crank*), so the first item can
  be done there but its lesson's words are wrong.

Others name an action with no Playdate button, so they read
`! not mapped` there (1060's remainder, taken in here):

- lesson `rewind`: the first item's label names `{Rewind}`. The crank
  opens the rewind there (`RewindBack`) and already ticks the item;
- the tips' `how` lines: `{Rewind}` in `low_hp`; `{Info}` in `level_up`,
  `skills`, `magic`, `export_save` and `export_profile`; `{DangerZone}` in
  `danger_zone`. Unit info and the danger zone are in the Playdate's map
  menu (`MapEntry::SHORTCUTS`, `battle/map_menu.rs`, 1035). Exporting and
  zooming (`{ZoomMap}`, lesson `zoom`) don't exist there, so only the
  Guides page can show those lines.

The stuck lesson 1060 reported is fixed: 1545 leaves out an item that
asks for pressing an action with no input on the device and counts it as
done (`unbound()` in `battle/lessons.rs`).

1058 fits the box to the screen; it changes no words. Dialogue writing is
paused, but short tips and lessons in plain words are allowed (the
`story-writing` skill), so the agent writes these lines
(`assets-private/story/writers-guide.md`). Whether the `keys` lesson
exists on the Playdate at all is a tutorial design question (which lessons
exist, `docs/design/tutorial.md`), so it goes to Nick.

The game's tips and lessons are `assets-private/content/data/tips.ron`
and `lessons.ron` (`assets/data/` holds the public stand-ins).
`crates/ui/src/harness_tips.ron` is test data and still has tips with
color words (`unit_selected`, `enemy_in_range`): leave it alone.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the two tips this ticket named left the game with 1304; the scope now
names the lesson and the tip that need the wording, covers every tip and
lesson, not only Chapter 1's, and takes what is left of 1060.

## Nick input

**Decision** (`ask-nick` skill), one question before building: on the
Playdate, does the "Played on the keys" lesson (a *different here*
lesson, shown at Full and Short) A) go away, B) become a lesson about the
Playdate's own controls (A + B ends the turn, the crank rewinds, the
system menu holds Options), or C) describe your own. The answer concerns
the lesson's text and its Options item only: the item about hiding the
box is already left out there. **Ask it in the same sitting as 0184's
Playdate question** (part of the Act 1 playtest, or a later pass): if he
picks the later pass, this question waits with the other Playdate
tickets. Record the answer in
`docs/design/tutorial.md` (a *On the Playdate* paragraph under *The
lessons*). No check after merge (Nick, 2026-10-21): `cargo shuyi
frame-png --playdate` pictures of the reworded tip and lessons go in the
private repository's `pictures/` (never in this one, ADR-0146), and the rest goes on 1064's checklist.

## Scope

**In:**
- A way for a tip's or lesson's text (and an item's label) to have a
  Playdate wording beside the PC's, in the data (`tips.ron`,
  `lessons.ron`, and the language files of each language), chosen by
  the device as the button names are. Decide the shape (an optional
  `playdate_text`, or a text key per device) and record it in an ADR if
  it is a new data pattern (`write-adr`).
- Playdate wordings for lesson `moving` (its text and its item's label)
  that name the marks (dots, lines), for tip `export_profile` without
  "keys", and whatever Nick decides for lesson `keys`.
- A test that walks every tip and lesson of the game's own data (not
  `harness_tips.ron`) on the Playdate's context and finds no color word
  ("blue", "red", "green", "yellow") and no "mouse" or "key"/"keys" as a
  whole word in the title, text, `how` line and item labels shown. It
  skips without the game's content, as the other content tests do
  (`bundle::skip_without_the_game`).
- The Rewind lesson's first label names the crank on the Playdate, through
  what `RewindBack` is bound to (`ctx.help_keys()`), never a key name in
  code (`keyboard-input` skill). The same for `{Rewind}` in a tip.
- A tip's `{Info}` or `{DangerZone}` with no button on the device names
  the map menu's entry by its own words, with the button that opens the
  menu. If 1170 landed first, `{DangerZone}` is in the system menu: name
  that entry.
- On the Guides page, a line whose action the device doesn't have at all
  (exporting, zooming) is left out.
- An integration test on the Playdate's bindings
  (`Ctx::use_playdate_buttons`, `Keyboard::Absent`), in
  `crates/ui/tests/it/ch01_lessons.rs`: it finishes every Chapter 1 lesson
  with the buttons, the crank and the map menu only, then ends the turn,
  and finds no `! not mapped` in any lesson. Write it first and say in the
  completion notes what its first run found.

**Out (do not do):**
- The PC's words (unchanged; tests).
- The box's look (1058).
- 1545's rule for items (left out, counted as done): don't bring one back
  or tick it from the map menu.
- New tips or lessons beyond what Nick decides for `keys`.
- `crates/ui/src/harness_tips.ron` and the tests that use it.

## Implementation steps

1. Read `crates/ui/src/tips/view.rs`, `crates/ui/src/tips.rs`
   (`fill_placeholders`), how `ctx.words()` gives `tip_text` and
   `lesson_text`, and how the device is known (`ctx.device`).
2. Ask Nick the question above; record it.
3. Add the Playdate wording to the data (the private files through the
   `content-change` skill) and the lookup; write the lines
   (`assets-private/story/writers-guide.md`, Vix's voice in
   `assets-private/story/characters/guide.md`), in American English.
4. The placeholders: one place in `tips.rs`, with their words in
   `assets/lang/en/ui.ron` and the `test` pack; then the Guides page
   (`battle/guides.rs`).
5. The word-search test and the walk; `cargo shuyi check-text` and `lang-status` stay
   green (each language gets the new lines or is reported missing as
   usual).

## Acceptance criteria

- [ ] `docs/design/tutorial.md` records Nick's answer for the `keys`
      lesson on the Playdate.
- [ ] On the Playdate's context no tip or lesson of the game's data, the
      profile screen's `export_profile` included, shows a color word,
      "mouse" or "key(s)" (a test, run without the harness's tips).
- [ ] On the Playdate's bindings every Chapter 1 lesson can be finished
      and the turn then ends (a test).
- [ ] No lesson, tip or Guides page shows `! not mapped` on the
      Playdate's default bindings (a test over every lesson and tip).
- [ ] No PC text changes (snapshots unchanged; an action the player
      unbound still says so).
- [ ] The ticket changes no game system (no GDD edit).
- [ ] All gates in the `run-gates` skill pass, and the CI `playdate` job.

## Tests required

- Unit: the lookup picks the Playdate wording on the Playdate and the
  PC's elsewhere; the placeholder for an action in the map menu, for
  Rewind on the crank, and for one the device doesn't have.
- Integration: the search over every tip and lesson of the game's data on
  the Playdate's context; the play through Chapter 1's lessons.
- Manual: none (left-overs go to 1064).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
