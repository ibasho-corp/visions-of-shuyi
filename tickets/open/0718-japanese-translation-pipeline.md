---
id: "0718"
title: "Japanese translation pipeline: glossary, speech styles, the back-translation check"
type: content
milestone: M6 Story & dialogue
model: fable-5.2 / gpt-6-astra
effort: high
status: todo
blocked_by: ["0042", "0235", "0940"]
nick_input: none
completed:
---

# 0718 — Japanese translation pipeline: glossary, speech styles, the back-translation check

## Context

The Japanese option is machine-translated by the agent, chapter by chapter,
until a human translation replaces it (`docs/design/voices-languages-and-script.md`).
ADR-0011 showed that LLM writing quality comes from process: a bible,
character sheets, a separate critique pass. Translation needs the same,
more so because nobody on the project can read the result
([ADR-0045 §6](../../docs/adr/0045-languages-text-by-key-and-line-ids.md)).
This ticket sets the process up; 0719 uses it on Chapter 1.

**The Chinese twin (0725) is done**: `assets-private/story/zh/` (README,
glossary, names, styles, for-review) is the model for this ticket's
`assets-private/story/ja/`. All of it is private, because it holds the
game's names and script lines; nothing of it goes in the public repository.

**No pack lands here.** A `lang.ron` in the build offers the language to
every player at first launch and in Options (0825), so the pack lands with
its first translation, in 0719: `lang.ron` and `ui.ron` in the public
`assets/lang/ja/`, `data.ron` and `dialogue/` in the private
`assets-private/content/lang/ja/`.

**Whether Steam ships Japanese** is 0940's question. If Japanese is left out
until a native reader checks it, this waits for that reader, unless Nick
wants it for itch.io regardless. 0719 waits through this ticket.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)):
the steps now match where 0725 put the documents and that no pack lands
here, and 0940 is waited for.

## Nick input

None. (0042 answered what a player sees: katakana names or not, the
title.) Nick can't check Japanese, so no sign-off is asked.

## Scope

**In:** the documents and the skill text a translating session follows, the
steps shared with Chinese moved to one page; the Japanese names table and
game-term glossary.

**Out (do not do):** translating scripts or screen text (0719); any file in
`assets/lang/ja/` or `assets-private/content/lang/ja/` (0719); code
(0233–0237 built it). Don't copy another game's translated text; other
games are references for *conventions* only (ADR-0013).

## Implementation steps

1. The pipeline, in two pages:
   - `assets-private/story/translating.md`: the steps both languages share,
     moved out of `zh/README.md` (the pack's files and where they live, the
     chapter's steps, the separate session that translates back to English
     without seeing the original and the comparison after it, the lengths,
     `cargo shuyi lang-status <code>`, what to do when the English changes).
   - `assets-private/story/ja/README.md`: points to it and keeps only what
     is Japanese's. `zh/README.md` is cut the same way, losing no rule.
2. `assets-private/story/ja/glossary.md`: every game term on screen (stats, weapon
   kinds, classes, menu verbs, phases, difficulty modes, magic terms from
   `docs/design/`) with its Japanese, chosen to match what Japanese
   SRPG players already know (Fire Emblem's and Tactics Ogre's Japanese
   releases are the reference for conventions: 力, 守備, 命中, 必殺…).
   One term, one translation, everywhere. Note which stat labels stay
   Latin (`HP`, `Lv`).
3. `assets-private/story/ja/names.md`: every id in
   `assets-private/content/data/names.ron` with its Japanese form per
   0042's answer (katakana, with the reading chosen from the English name's
   pronunciation; note doubtful ones). The table is the only place they go
   now: 0719 enters them in the pack's `data.ron`. Names stay renameable:
   the rename rule in `assets-private/story/names.md` covers the Japanese
   list too (a rename makes its entry stale).
4. `assets-private/story/ja/styles.md`: per character in
   `assets-private/story/characters/*.md`, from its *Voice notes*: first-person
   word (俺 / 私 / わし…), how they address others, politeness level,
   sentence endings, three sample lines translated. For the lead: both
   genders, short and neutral, and when a line needs `text_m` / `text_f`
   (0235).
5. Token rules for translators, in the README: `{lead}` and `{n:…}` are
   kept; `{they}`-style tokens are usually dropped in Japanese (the
   subject is left out); key-name placeholders are kept as they are.
   A `.dlg` line's stand-in for the lead's name (`{lead|the exile}`, 0754)
   isn't in the English text a pack translates: the line shows `{lead}`. A
   translated line that is voiced takes the stand-in in its own language
   the same way, which the pack's token check must then allow.
6. Write `lang.ron`'s contents in `ja/README.md`, as `zh/README.md` does
   (name `日本語`, `made_by: Machine`, the wide font 0042 picked). **Don't
   add the file.** Check the names with a trial pack that isn't committed
   (0725's completion notes say how): `cargo shuyi lang-status ja` lists no
   missing `names.*` key, and the font has every character. Delete it after.
7. The `story-writing` skill's `references/translating.md` says Japanese has
   no process yet: point it at `ja/README.md` and the shared page. Name
   Japanese beside Chinese in `docs/story/README.md`'s translation line.
8. Land the private files with the `content-change` skill: a private pull
   request and its pin file in this ticket's PR.

## Acceptance criteria

- [ ] The glossary covers every term in `assets/lang/en/ui.ron` and the data files that 0719 will translate (list any left for 0719 with a reason).
- [ ] Every id of the private `names.ron` has a row in `ja/names.md`, and an uncommitted trial pack showed no missing `names.*` key and no character the font lacks (numbers in the Completion notes).
- [ ] The PR adds no file under `assets/lang/ja/`, and no name, style sheet or script line to the public repository.
- [ ] `zh/README.md` and `ja/README.md` both point to `translating.md`, and no shared step is in two pages.
- [ ] Every Chapter 1 speaker has a style sheet.
- [ ] The pipeline README can be followed by a session that has read nothing else (try it on one scene of `test.dlg` and note the result).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None beyond the gates: no pack lands here (0719's does, with its tests).

## Completion notes

