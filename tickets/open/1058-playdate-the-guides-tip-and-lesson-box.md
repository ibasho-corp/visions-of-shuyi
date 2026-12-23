---
id: "1058"
title: "Playdate: the guide's tip and lesson box fits the 50 × 15 screen"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1058 — Playdate: the guide's tip and lesson box

## Context

On Nick's Playdate (2026-10-16, the 1055 build) the guide's "Moving the
cursor" lesson box covered the top of the 50 × 15 screen and ran off its
right edge, with the map in two rows under it: the box is the PC's,
sized for 100 × 32 cells (`crates/ui/src/tips/glyph.rs`: `paint`,
`paint_lesson`, `rect`, `lesson_rect`; called from
`crates/ui/src/screens/battle/glyph.rs`). Tips and lessons are on for
the Playdate (1033), and Nick plays the tutorial there in the Act 1 playtest (1064),
so the box must fit. **0066** decided how it looks
(`docs/design/playdate.md`, *The guide's box*): a window down the side
of the screen away from the cursor, 24 cells wide and the screen's full
height, the guide's face at 1× (64 × 64) in its top corner with the
title beside it, the text under the face wrapped at 22 letters, and a
lesson's checklist under its text, all at once as on the PC. The chosen
mockups are the private repository's `pictures/docs/design/playdate/0066-lesson.png` and `0066-tip.png`.

The view is already split from the look (ADR-0054): `TipView` and
`LessonView` (`crates/ui/src/tips/view.rs`) say what the guide says, the
glyph paint decides the look. The Playdate's skins are chosen by
`SkinSet` (1037), and the battle's other windows are 1038's.

A third box has the same problem: `LessonsEndView` (same file), the
question at the end of the lessons with three answers
(`EndAnswer::ALL`). `lessons.ron`'s `end_box` shows it in Chapter 1's
first battle from turn 3, and the Playdate's battle paint
(`crates/ui/src/screens/battle/playdate.rs`) still calls the PC paint for
all three: `glyph::paint_lesson`, `glyph::paint_lessons_end` and
`tip_box::glyph::paint`.

Since 0066, the views gained fields the Playdate must handle:

- `TipView::how`, a tip's instructions, apart from the guide's lines.
- `picture`, a small moving picture of the topic (1321). The Playdate
  shows none: Nick picked "no pictures" there (`docs/design/tutorial.md`,
  *A picture of each topic*), and 0066 gave the corner to the 1× face.
- `tucked`, the box put away to one line (1517). It is never set on the
  Playdate, whose keymap leaves `GuideToggle` without a button.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the box at the
end of the lessons and the views' newer fields added.

## Nick input

None. Nick no longer checks gameplay tickets after merge (Nick,
2026-10-21: "I will save all my checking for either design (i.e. 00
tickets) or for the full act 1 playtest itself"). Verification is by
tests, `cargo shuyi frame-png` pictures in the PR and the playtest bots
(0506, 0509). What the old sign-off asked goes on the checklist of
Nick's next playtest (1064, the Act 1 playtest, if this lands before
it):

> In the Simulator or on his Playdate, play Chapter 1's first
> battle with tips and lessons on: the lessons and a tip read in full, the
> checklist ticks, nothing runs off the screen.

## Scope

**In:**
- A Playdate paint of `TipView` and `LessonView`, chosen by `SkinSet`,
  as 0066 decided: the side window (24 × 15 cells, double black frame,
  white inside, black letters, the guide's name in the top of the
  frame), the 1× face (8 × 4 cells) in its top corner and the title
  beside it, the text under it, then a tip's `how` lines.
- `LessonsEndView` in the same side window: its text wrapped at 22
  letters and the three answers as lines under it, the focused one the
  bar. All three answers show at once; one too long for a line goes on
  under its own words.
- `picture` is not painted, and `tucked` needs no paint (a test pins that
  it is `None` on the Playdate's bindings).
- What the PC writes under the text goes in the bottom of the frame: a
  lesson's progress (`0 of 4 done`), a tip's close hint.
- Word wrapping at the window's width (22 letters), the text's own line
  breaks ignored; a checklist item too long for a line goes on under its
  own words, past the `[ ] `; the blank row between the text and the
  checklist only when there is room.
- A tip too long for the window turns pages with A ("A more" in the
  frame until the last page): the view gains the page, for both skins,
  the PC's look unchanged. A lesson never pages (A is one of its steps).
- No face (no guide portrait, or no picture yet): the title takes the
  face's place and the text moves up.
- The battle's choice of where the box goes (`lesson_at_bottom` and
  `end_at_bottom` in `screens/battle/glyph.rs`) follows the Playdate skin's rule: the
  window on the right when the cursor is in the left half of the
  screen, on the left otherwise, for all three boxes. It goes
  over 1038's corner pop-ups on its side.

**Out (do not do):**
- What the guide says or when (`docs/design/tutorial.md`; the Playdate's
  own wordings are 1062's).
- The battle's other windows (1038), the dialogue box (1043), the
  one-bit portraits themselves (1042: if it isn't done, the face is a
  sprite without a picture, a grey box).
- Any change to the PC's tip box.

## Implementation steps

1. Read 0066's section of `docs/design/playdate.md`, ADR-0054, ADR-0074,
   `crates/ui/src/tips/`, and 1037's `SkinSet`.
2. The Playdate paint, with look tests (cells and pixels through
   `onebit::render`) for a tip, a lesson with its checklist, a long
   checklist item that wraps, a tip that pages, the box at the end of the
   lessons, no face, and the window on each side of the cursor.
3. Behaviour tests read the view: a lesson's items tick the same on both
   skins.
4. `frame-png --playdate` pictures of a tip, a lesson and the box at the
   end of the lessons, in the private repository's `pictures/` (ADR-0146).
5. Simulator: Chapter 1's first battle with lessons on, every lesson
   shown and completed, then the box at the end.

## Acceptance criteria

- [ ] On `ConsoleSpec::PLAYDATE` with the Playdate skins, every tip and
      lesson of Chapter 1, and the box at the end of the lessons with its
      three answers, fits inside 50 × 15 cells (a test walks them).
- [ ] The look matches 0066's chosen mockups (`0066-lesson.png`,
      `0066-tip.png`): the side window away from the cursor, the 1×
      face, a lesson's text and checklist at once.
- [ ] Every lesson of Chapter 1 shows whole without paging; a tip too
      long for the window pages with A.
- [ ] No PC snapshot changes.
- [ ] All gates in the `run-gates` skill pass, and the CI `playdate` job.

## Tests required

- Unit (look, with the skin): a tip, a lesson, a long text, the box at
  the end of the lessons with the focus on each answer.
- Integration: Chapter 1's first battle on the Playdate's console with
  lessons on; each lesson box inside the screen and completable. Each
  of the end box's three answers is picked with the Playdate's buttons
  and does what it says (go on, turn 1, turn 1 with the lessons again).
- Manual: none (left-overs go to 1064).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
