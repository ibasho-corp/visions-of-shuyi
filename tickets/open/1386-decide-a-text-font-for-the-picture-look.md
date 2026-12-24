---
id: "1386"
title: "Decide: the size of the conversation's words, and a text font for the picture look (today's the frontrunner)"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1379"]
nick_input: decision
completed:
---

# 1386 — Decide: the size of the conversation's words, and a text font for the picture look (today's the frontrunner)

## Context

1379 chose the picture look's windows (`docs/design/look-and-feel.md`,
*Windows (the picture look)*, question 6). ByteWright's Kingsrune and
Crypt (*Fantasy RPG Fonts*, *Pixel Font Megapack*) fit the game's 8×16
cell but are capitals only, and long dialogue lines read worse in them
than in today's Terminus. Nick, 2026-11-27: *"new ticket to search for new font, with
today's font as frontrunner."*

The cell is 8×16 font pixels; Chinese uses a second, 16×16 set (Fusion
Pixel, `assets/fonts/README.md`). Since the pin move of 2026-12-13 a
window font no longer has to fit the cell: menus can be drawn by the
engine's menu text look (`widgets::menu::text`, engine #931) and panels
by `TextLabel`, in any proportional font baked by `cargo shuyi
text-font`. Only the glyph look and the map stay on the cell grid. So
lower-case pixel fonts that are not 8 px wide are candidates too. The title card's Cinzel (0812) shows that a font may differ in one
place (*"a titlecard is fine to break from our established one font"*).

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the size and
width of the conversation's words are asked here too, first, so that Nick
isn't asked twice about the same box. A line of dialogue wraps at 92 letters
(`BOX_WIDTH` in `crates/content/src/dialogue.rs`), chosen when the console
was 100 columns wide. 0267 made it 160 and stretched the box to the edges,
but not the words: they stop at pixel 768 of 1280 and leave about 60 columns
empty. The letters are 8 × 16 pixels beside large portraits. About 40% of
the script's lines take one row and half take two, so most boxes show a
little small text on the left of a wide box.

**The kits are in `library/` at the current pin** (`cargo shuyi
private-assets --library`): `barely-games/`, `tiopalada/`, `opengameart/`,
`untied/` and `hypnobius/`. A file this ticket adds to the private
repository goes on a private branch, with its pin file in this PR (`cargo
xtask assets-pin --add`, ADR-0135; the `content-change` skill).

1386, 1387 and 1388 mock up the same windows from the same kits: rebuild
the compositor once, from 1379's completion notes, and ask the three in one
sitting once 1714 (text size) is answered, this one (the font) first.

## Nick input

**Decision**, with the `ask-nick` skill over rendered mockups of the
picture look (memory: picture look only): the unit menu, the side panel,
the forecast and a long dialogue line, today's font beside each
candidate, in the windows 1379 chose. The compositor lays the font in the
8×16 cells over a `frame-png`. Mockups made from bought art stay local
(ADR-0040).

**Message 1: the size of the conversation's words**, as pictures of one
real conversation with its portraits, at 720p and at 1080p, in today's font:

1. How big are the words, and how wide is a line?
   - **A. Letters twice the size** (16 × 32), about 76 a line on three
     rows, in a slightly taller box. Closest to the Game Boy Advance
     tactics games: a few short lines of large letters. Easiest to read on a
     TV, a Steam Deck and in a web page. Downside: some lines take one row
     more. *Cost:* the most. It needs an engine change (Nick's OK first,
     the engine-change skill): the shared text box drawing its words in a
     font size the game picks.
   - **B. Letters half again bigger** (12 × 24). 92 letters are 1104 pixels,
     which fit today's box, so no line or page break changes. They match the
     menus if 1714 made those 12 × 24. Downside: smaller than A on a TV.
     *Cost:* the same engine change as A, but no script is paged again.
   - **C. The same size in a narrower, centered box.** Downside: the words
     stay small. 92 letters are 736 pixels, which leaves 272 on each side,
     and a framed portrait needs about 358, so the portraits need smaller
     frames or a place above the box. *Cost:* medium.
   - **D. The same size at the box's full width**, about 150 letters a line.
     Downside: lines that long are hard to follow, and most boxes would show
     one row. *Cost:* the least.
   - Or describe your own.

   Recommendation: **A**, or **B** if 1714's menus are 12 × 24 and he likes
   them matching.

**Message 2: the font**, mocked up at the size picked:

2. Keep today's font, or a candidate, for all window text?
3. If a candidate: also for the dialogue box, or only menus and panels?
4. A display font only for titles and name plates (Kingsrune, Crypt or a
   candidate), or none? (Baked by `cargo shuyi text-font` and drawn as a
   `TextLabel` in the plate's rectangle, with the outline and drop shadow
   GBA name plates use, engine #905/#916; on the Playdate the one-bit
   renderer draws an outlined run too.)

## Scope

**In:**
- Search, owned packs first (the audit in 1379's completion notes), then
  open-licensed pixel fonts (OFL, CC0, CC-BY; ADR-0013) and itch.io /
  BOOTH: lower and upper case, the Latin accents the language packs use,
  and a medieval or fantasy feel, hand-made (no AI-assisted fonts).
  Menus and panels take any pixel size; a font for the dialogue box is
  drawn to fit 8×16 (or 8×16 with spacing) if question 3 says the box
  stays in cells, at the size question 1 picks.
- Mockups and the `ask-nick` rounds until the four questions are answered.
- `docs/design/look-and-feel.md`, *Windows (the picture look)*, question 6:
  the answers and Nick's words.
- **A build ticket for the size** (`write-ticket`), whichever option he
  picks, listing what follows from it: `BOX_WIDTH` and `LIMITS`
  (`crates/content/src/dialogue.rs`), `TEXT_W` and its stale comment ("the
  box less a 3-cell margin each side") in
  `crates/ui/src/screens/dialogue.rs`, the skip question, the reply menu,
  the title's talk shots (`crates/content/src/cinematic.rs` checks its lines
  against the same width), the story preview, and the Chinese font at that
  size. It counts how many lines page differently, and changes no script
  line (0766). For A or B it says that the engine change comes first. The
  Playdate keeps its own width (`PLAYDATE_TEXT_W`).
- GDD Part 7's lists of what is undecided name the text font: take it off,
  and write the answer there (`assets-private/gdd/`, the `content-change`
  skill).
- If a new font is picked: its licence in `assets/fonts/`, its row in
  `THIRD_PARTY_ASSETS.md`, and a build ticket (`write-ticket`) that adds it
  to the font atlas (`cargo shuyi font-atlas`; a TTF or OTF pixel font
  too: `font-atlas --px <pixels>` reads one since engine #767, a BDF as
  before, so a candidate needs no converting), blocked by 1380. A picked
  display or window font goes into the game's `FontTable`
  (`GameData::fonts`), and titles, name plates and panel labels are drawn
  with `TextLabel`, not the cell atlas. Bake a pixel font without
  `--smooth`: `text-font` then also writes its outline page,
  `<stem>_0_outline.png` (engine 4128, in the pin since 2026-12-24), and an
  outlined, shadowed glyph is 3 sprites instead of 10, with the same
  pixels. Check that page in beside the font's, where the image table finds
  it. A smooth font (`--smooth`) has no outline page and keeps the 10. The
  picture window look swaps
  `frames.rs`'s `menu_glyph::size`/`paint_with` for
  `menu::text::size`/`paint`, with the frame drawn around it as `framed`
  does today. The text look lays the game's own menu frame since engine 2338;
  it can't yet show a menu as inactive (engine 2355, open at the pin of
  2026-12-22).

**Out (do not do):**
- Building the size or the font into the game (the build tickets above).
- The Chinese set (Fusion Pixel stays).
- The glyph look's font (it keeps today's).

## Acceptance criteria

- [ ] The candidates and their licences listed in the completion notes.
- [ ] The four questions answered by Nick, his words quoted in
      `look-and-feel.md`.
- [ ] A build ticket filed for the size of the words, and one if a new font
      was picked.
- [ ] GDD Part 7 (`assets-private/gdd/`, AGENTS.md rule 11) has the answers.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
