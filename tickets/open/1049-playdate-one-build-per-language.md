---
id: "1049"
title: "Playdate: one build per language (English, Japanese, Chinese)"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["1036", "1045", "0719", "0726", "1170", "engine#3059"]
nick_input: none
completed:
---

# 1049 — One Playdate build per language

## Context

Nick: Japanese and Chinese are kept on the Playdate, but **each language
is its own build** ("it is a limited device on purpose"); one purchase
gets every language's build (`docs/design/playdate.md`, Q5, Q6).

On the PC every language pack is in one game (`assets/lang/`; Japanese
0719, Chinese 0726, their fonts 0236/0239 with wide glyphs: two cells per
glyph). 1036 made the Playdate bundle carry one language pack; 1032 made
the 1-bit font from the atlas.

**The engine builds one language: engine#3059** (filed for this ticket, not
done yet). It adds `cargo shuyi export playdate --lang <tag>`: a pack with
only that language's folders and the ones it falls back to, the tag in the
`.pdx`'s name, in its launcher name and at the end of its bundle ID, and
the build's language recorded in the pack (`PackInfo::lang_code`), so the
game can start in it. Its own blockers are done. Scheduling it needs Nick's
OK (the `engine-change` skill); this ticket waits for it and for 1170,
which moves the game's Playdate build onto the engine's export.

**The Language row shows on the Playdate today** (0825 added it to Options
after 1045), and a first launch opens the language list
(`language_list::asks`) once the game has a second language. A one-language
build must drop both. It can't tell by counting languages: English is
always in the pack as the fallback, so a Japanese build holds two.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the
build is the engine's, and what is left here is the game's half.

## Nick input

None. Nick no longer checks gameplay tickets after merge (Nick,
2026-10-21: "I will save all my checking for either design (i.e. 00
tickets) or for the full act 1 playtest itself"). Verification is by
tests, `cargo shuyi frame-png` pictures in the PR and the playtest bots
(0506, 0509). What the old sign-off asked goes on the checklist of
Nick's next playtest (1064, the Act 1 playtest, if this lands before
it):

> Nick opens the Japanese and Chinese builds on his Playdate
> and checks the text shows (no missing-glyph boxes) and fits, especially
> the battle pop-ups and the dialogue box at 50 × 15 cells. Checking the
> wording is the translation tickets' job (0719, 0726; who checks the
> Chinese is 0045's question), not this one's.

## Scope

**In:**
- The pin moves past engine#3059 if it hasn't yet (`engine-change` §7).
- **One build per language.** The game's tool program names its languages'
  folder in its bake (`GameBake::with_languages("lang")`), and the game's
  `GameData::first_language` answers `FirstLanguage::Fixed` when the pack
  it opened names a language (`PackInfo::lang_code`), its usual policy
  otherwise. The three builds are `cargo shuyi export playdate` for English
  and the same with `--lang ja` and `--lang zhhans` (the tag of 0726's
  pack folder). The three sit on one device side by side, each with its
  own saves.
- **The English build** offers English only: if the export without `--lang`
  packs every language, build it with `--lang en` instead. Settle this
  before 1052 sells a build: `--lang` changes the bundle ID, which names the
  saves' folder and must never change once a build is out.
- **No language to pick in a one-language build:** `shown_rows`
  (`crates/ui/src/screens/options.rs`) leaves `Row::Language` out and
  `language_list::asks` is false. Both read the build's fixed language,
  never the number of languages. Every other build is unchanged.
- **Wide glyphs in one bit:** the 1-bit font tool (1032) also packs the
  wide fonts (0236, 0239), and the one-bit renderer draws two-cell
  glyphs. Look tests for a Japanese and a Chinese line.
- **Text that doesn't fit:** Japanese and Chinese lines are checked to fit
  the Playdate's pop-ups, menus and dialogue box with the same line
  breaking as the PC (0237, 0239). Fix overflows in the Playdate skins
  (e.g. wrap or scroll), never by changing the translations; list any
  that can't be fixed as a follow-up ticket.
- The CI `playdate` job builds all three languages.
- If 1052 (selling on itch.io) is done, add the `playdate-ja` and
  `playdate-zh` builds and butler channels to its release jobs; if not,
  1052 does it.
- Voices per language when they exist (1048 converted `en`; add the
  others if their clips exist; otherwise silent).
- **Too big for one PR?** If the wide glyphs and the overflow pass together
  pass about 2,000 changed lines, split the wide glyphs into a ticket of
  their own with `write-ticket` before coding. It needs only 0236 and 0239,
  not the engine, and this ticket is then `blocked_by` it.

**Out (do not do):**
- Translating anything.
- Selling and the store page (1052).
- Any `--lang` in the old `cargo xtask playdate` (1206 deletes it).

## Implementation steps

1. Read `docs/design/playdate.md`, ADR-0070, 0236/0239's fonts, 0237's
   line breaking, engine#3059's completion notes, and 1170's.
2. The bake's languages' folder, the start language, the Options row and
   the first-launch list.
3. Wide glyphs in the 1-bit font and renderer, with look tests.
4. Walk each screen in Japanese and Chinese in the Simulator; fix
   overflows.
5. CI for three languages; ask Nick to sideload.

## Acceptance criteria

- [ ] Three `.pdx` builds, one per language, install side by side.
- [ ] Each starts in its language; Chapter 1 plays through in the
      Simulator in each.
- [ ] A one-language build shows no Language row and never opens the
      language list, though English is in its pack; the PC and web builds
      still show both (tests).
- [ ] Look tests for wide glyphs pass.
- [ ] Starting rules and anything left to judge by playing are in the
      Completion notes (they go on 1064's checklist).
- [ ] All gates in the `run-gates` skill pass, and the CI `playdate` job.

## Tests required

- Unit (look): wide glyphs in one bit.
- Unit: `shown_rows` and `language_list::asks` with a fixed language and
  without one.
- Integration (harness, Playdate skin set): Chapter 1's first scene and
  turn in Japanese and Chinese.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
