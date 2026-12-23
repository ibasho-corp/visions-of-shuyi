---
id: "0262"
title: "Type a name in Chinese with the system's input method"
type: feature
milestone: M1 Engine
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["0068", "0726", "engine#3329"]
nick_input: none
completed:
---

# 0262 — Type a name in Chinese with the system's input method

## Context

Nick, 0045 (2026-11-24, `docs/design/voices-languages-and-script.md`,
*Chinese (Simplified)*, *Naming the lead*): a Chinese player types the
lead's name in Chinese with the computer's own input method (pinyin),
"Type with system keyboard". He was told it is a large job of its own
and not part of Chapter 1; until it lands the naming screen stays in
Latin letters ("Latin letters for now").

Typing Chinese goes through the system's input method editor (IME): the
player types pinyin, the IME shows candidates in its own window, and the
chosen characters arrive as committed text. The name box is the engine's
text input. The Steam Deck's on-screen keyboard has its own path through
Steam.

Engine PR #853 (engine 2346, in the pin since 2026-12-11) did much of
the engine half: on Windows the IME is on only while a typing box is open
(`NameBox::handle` marks it with `Ctx::takes_text`), its window under the
caret; `NameRules` takes any letter the font draws (`Ctx::font_chars`,
from the atlas's narrow and wide sets) and counts the length in cells.
Still missing: the IME on macOS, Linux and the web, and a composing
string in the box. Until this ticket the pin move keeps the lead's box to
Latin letters with `latin_only` in `crates/ui/src/screens/lead_select.rs`;
this ticket removes it.

0065 (open) may change the naming screen to suggested names plus free
text, for the lead and Vix. Whatever it decides, the free-text box this
ticket teaches Chinese is the same one.

**Why it is blocked.** 0068 decides how a name too long for its place is
cut. 0726 makes the Chinese pack: without it no player can pick Chinese.
engine#3329 has the missing engine half, the composing text and the IME on
the web, macOS and Linux. Nick parked it with the rest of the engine's own
platform layer.

**The characters aren't in the font atlas yet.** It holds only the
characters the packs use, which on 2026-12-22 was 14 Chinese ones, and the
name box refuses a letter the atlas doesn't draw. With `latin_only` gone,
typing 你好 would still be refused.

**A smaller cut, only if Nick wants it** before engine#3329: Windows only
and committed text only (the IME's own window shows what is being
composed), using what engine 2346 already gives. That is steps 2 and 4
below plus removing `latin_only`, as a ticket of its own (`write-ticket`)
blocked by 0068 and 0726.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)):
the blockers, the atlas's real contents and the engine ticket that already
exists.

## Nick input

None: 0045 decided it. A choice a player would see that the design doc
doesn't cover (how the composing text looks, how long a Chinese name may
be) is asked through `ask-nick` before building.

## Scope

**In:** composed text from the system IME into the game's name box on
Windows and the web build first, the composing text shown in the box,
the IME's candidate window placed near the box; Chinese names counted in
cells for the length limit; the other platforms listed with what they
need, as tickets where they need more.

**Out (do not do):** typing Japanese (0042 decides how a Japanese player
names the lead); any text box other than names; translating; the
Playdate (it has no keyboard).

## Implementation steps

1. Read engine#3329's completion notes: what a player's typing gives on
   each platform. The engine half is there, so **don't file another engine
   ticket**. Then remove `latin_only` from
   `crates/ui/src/screens/lead_select.rs`.
2. **The atlas.** Add GB 2312 level 1 (3,755 characters) and the
   characters of the game's Chinese name (they are in level 2) to `zhhans`
   in `shuyi.ron`'s `wide_set_glyphs`, and regenerate it (`cargo shuyi
   font-atlas`). Record the size of `atlas.png` on disk and of the picture
   in memory on the web, before and after. Two things to check:
   - The atlas is 256 × 736 pixels today, 16 wide glyphs to a row, so it
     would grow to about 4,500 pixels high. Some devices' largest texture
     side is 4,096, so it needs more columns. If the tool can't set them,
     that needs an engine change (Nick's OK first, the `engine-change`
     skill): a font atlas whose number of columns the project sets.
   - `atlas_1bit.bin`, the Playdate's copy, would grow by about 120 KB for
     characters it never draws: leave them out of it if the tool can.
3. The name box shows the composing string (underlined, as engine#3329
   draws it) until it is committed; committed Chinese characters are measured with
   `text_width` (two cells each) against the name's limit in cells
   (0068's answer on cutting a long name).
4. Every place that shows the lead's name draws Chinese characters. A
   character outside the atlas is refused with the Denied sound as it is
   typed, as the name box does today, and the name keeps the rest.
5. Steam Deck: list what Steam's on-screen keyboard gives in Chinese,
   and file a ticket if it needs more.

## Acceptance criteria

- [ ] On Windows with Microsoft Pinyin, typing `nihao` and picking 你好 names the lead 你好 (a manual check written up in the PR with a screenshot, plus a Harness test feeding committed text).
- [ ] The same in the web build in Chrome.
- [ ] The atlas holds every GB 2312 level 1 character and those of the game's Chinese name (test), no side of it is over 4,096 pixels, and the PR gives its size on disk and in web memory before and after.
- [ ] A character the atlas lacks is refused as it is typed (Harness test).
- [ ] A Chinese name longer than the limit in cells is refused or cut as 0068 says (test).
- [ ] The lead's Chinese name shows in a Chinese dialogue line and on unit info (Harness test).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: name length in cells with wide characters.
- Snapshot / integration: the name box with composing and committed text (Harness, with IME events fed in).

## Completion notes

