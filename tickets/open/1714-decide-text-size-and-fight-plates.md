---
id: "1714"
title: "Decide: how big the words are in menus and on the fight's name-and-HP plates, and where a speaker's name goes"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1386", "1387", "1388", "1549"] # each is drawn at a text size
nick_input: decision
completed:
---

# 1714 — Decide: how big the words are

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

Since 0267 the game is a 1280 × 720 picture of 160 × 45 cells (ADR-0145),
and every window prints 8 × 16 pixel letters (Terminus): a capital is 10
pixels tall, a small letter 7, beside 64-pixel map tiles. On a Steam Deck
the picture went from × 1.5625 to × 1, so a line of text went from 25
screen pixels to 16, 36% smaller. ADR-0145 lists smaller text as a
consequence, but Nick judged the sprites' sharpness then, and was never
asked for a text size.

- **Menus** were laid out for 100 × 32 cells, so most leave a large part
  of the wider screen empty (the shop, Loadouts, the side panel).
- **Conversations** show the speaker's name twice, under the portrait and
  on the box's own plate (`paint_text_box`,
  `crates/ui/src/screens/dialogue/glyph.rs`). That plate is always at the
  left: when the right-hand character speaks, their name sits under the
  left one's. The size of the conversation's words is 1386's first
  question, not this ticket's.
- **The fight's plates** (`plate` in
  `crates/ui/src/screens/battle/stage/glyph.rs`) are 640 × 96 pixels each,
  with a 160-pixel HP bar and one dim line of numbers. They still have the
  old box lines (`draw_box`). The result over the target's head
  (`HIT -8`) is one 16-pixel line over a fighter about 300 pixels tall.

**Already decided, not asked again:** 1379 put the gold-cornered
`F-UI_Panel_H` frame on "the battle's other boxes"
(`docs/design/look-and-feel.md`, *Windows (the picture look)*). 1380
missed these plates. Framing them (about 30 lines, through
`frames::framed`) goes in the build ticket.

## Nick input

**Decision** (`ask-nick`), one message of three questions over real frames
in the picture look, each at 720p, at 1080p and at the Deck's real size
(1280 × 800 on a 7-inch screen). Every mockup keeps today's font, and says
which font is 1386's question.

1. **Menus and battle windows** (the unit menu with the side panel, unit
   info, the shop, Options):
   - A. A quarter bigger (10 × 20). 128 × 36 letters fit, so every old
     100 × 32 layout still does. Downside: a modest gain.
   - B. Half again bigger (12 × 24), about 106 × 30 letters. Downside: a
     few screens lose a row or two, and Options needs 1549's tabs.
   - C. A *Text size: Normal / Large* row in Options, as Slay the Spire's
     bigger text setting. Downside: every screen must work at both sizes.
   - D. As now.
   - Recommended: B. Large either way (several tickets); C costs the most.
2. **Where the speaker's name goes in a conversation:**
   - A. Only under the portraits; the box has no plate. The speaker is the
     bright portrait. A few lines (the box is painted with no speaker).
     Downside: the name is farther from the words, and a speaker with no
     portrait still needs the plate.
   - B. Only on the box, at the speaker's side, as Fire Emblem: Three
     Houses names the speaker on its box. Downside: the listener is no
     longer named, and it needs an engine change (below).
   - C. As now, twice.
   - Recommended: A.
3. **The fight's plates and the number over the head:**
   - A. Framed only, contents as now.
   - B. The name on a title plate, an HP bar across most of the plate, and
     damage, hit and crit as three large labeled numbers, as Fire Emblem's
     Game Boy Advance fights give them the bottom of the screen; over the
     head, big digits with the word small beneath (MISS, MELT), larger for
     a critical. About 150 to 250 lines.
   - C. No plates: names and bars float in the picture's top corners, as
     in Street Fighter. Downside: hit and crit need another place, and it
     drops the frame 1379 chose.
   - Recommended: B.

"Or describe your own" on each. Expect a second round on the picks.

## Scope

**In:**
- The answers, with Nick's words, in `docs/design/look-and-feel.md`
  (*Windows*, *Dialogue portraits*, *Combat screen*), and in `options.md`
  if a row is picked.
- The chosen size written into 1386, 1387, 1388 and 1549, and into 0903's
  Deck check.
- If question 1's answer is B, a line in 1386: its first question's option B
  (12 × 24 letters) would make the conversation match the menus.
- The build tickets, in slices: the battle's windows and plates first,
  then Preparations and the shop, then the rest; the speaker's name is a
  small one of its own. If GDD part 8 still says the battle screen is "100
  by 32", the first one corrects it.

**Out (do not do):**
- The size of the conversation's words and which font (1386), stat icons
  (1387), the EXP bar and sliders (1388).
- How bright dim text is (1720); draw the mockups with its color if known.
- The side panel's layout, what the fight's motion looks like (1715), the
  glyph look (it stays on the cell grid) and the Playdate.
- Building any of it.

## Implementation steps

1. Read the sections above, ADR-0145, and 1386's note on text off the cell
   grid. In the pinned engine, `widgets::menu::text` and `TextLabel` draw a
   font of any size.
2. Get Terminus at 10 × 20, 12 × 24 and 16 × 32 (its release has them as
   `ter-u20n`, `ter-u24n`, `ter-u32n`; the game has only `ter-u16*` in
   `assets-src/fonts/`) for the mockups, and check that the Chinese font
   can follow each size.
3. Mock the frames over `cargo shuyi frame-png` pictures. Never commit
   them (ADR-0040, ADR-0146).
4. Ask, record, file.

**Engine:** the engine's ready-made screens (Options, key bindings) print
on cells, and its text box (`dialogue::text_box::glyph`) puts the name
plate at the left. So 1A to 1C and 2B need an engine change (Nick's OK
first, the `engine-change` skill): the ready-made screens drawn in a font
size the game picks, and the box's name plate on either side. Engine 2323
(a text size the player picks) scales cells by whole
numbers only, so it doesn't cover A or B of question 1. Say this when
giving Nick the costs.

## Acceptance criteria

- [ ] `look-and-feel.md` gives the text size of menus and the fight's
      plates, and where the speaker's name goes, with Nick's words.
- [ ] 1386, 1387, 1388, 1549 and 0903 name the chosen size.
- [ ] Build tickets exist for each changed answer, and one frames the
      fight's plates whatever he answers.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the ticket changes no game system.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
