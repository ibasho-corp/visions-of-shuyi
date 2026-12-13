---
id: "0719"
title: Translate Chapter 1 and the screens to Japanese
type: content
milestone: M6 Story & dialogue
model: fable-5.2 / gpt-6-astra
effort: high
status: todo
blocked_by: ["0234", "0237", "0243", "0244", "0716", "0718", "0825", "0728", "0737", "0934"]
nick_input: none
completed:
---

# 0719 — Translate Chapter 1 and the screens to Japanese

## Context

The first real use of the Japanese pack (`docs/design/voices-languages-and-script.md`,
[ADR-0045](../../docs/adr/0045-languages-text-by-key-and-line-ids.md)):
everything a player reads through Chapter 1, machine-translated with
0718's pipeline. 0716 finishes Chapter 1's English scenes, so this waits
for it.

**After the writer's rewrite** (Nick, 2026-11-08; Lane J of *Act 1
critical path*): a human writer is being hired (0766) and may reword
every line. A line's id is a hash of its words, so a clip or a
translation made before the rewrite is redone after it. Don't start
this ticket while 0766 is open without asking Nick.

**From 0725 (2026-11-25).** A pack in the build must survive the
Chapter 1 demo's cut of the names table: this ticket waits for 0934, as
0726 does. 0718's context says where the pack's files go.

## Nick input

None. Nick can't read Japanese; he can open the game in Japanese to see
that it looks right, but nothing waits on that.

## Scope

**In:** `assets/lang/ja/ui.ron` (every key), `data.ron` (every name,
description and tip the game shows through Chapter 1, and all of
`names.ron`), `dialogue/ch01.ron` (every line of `ch01.dlg`); the
regenerated atlas.

**Out (do not do):** changing English text to make translating easier
(write a ticket if an English line is the problem); test scenes
(`test*.dlg`); later chapters (one ticket each, when written); code.

If it is too big for one PR, split into screens-and-data (first) and
dialogue (second) as two tickets.

## Implementation steps

1. Follow `docs/story/ja/README.md` for every file. Use the glossary's
   term for every game term; add a missing term to the glossary first.
2. Screens and data: translate `ui.ron` and `data.ron`. Where
   `lang-status` reports overflow, shorten the Japanese (it is usually
   shorter than English already); if a place can't fit any honest
   translation, write a ticket for the layout and leave that key in
   English.
3. Dialogue: scene by scene, with the speakers' style sheets open. Keep
   each line one text box, as the English is.
4. Run the back-translation check in a separate session (or a clearly
   separate step with a fresh subagent that never sees the English).
   Fix what it finds; list what was changed in the completion notes.
5. Regenerate the atlas (`cargo xtask font-atlas …`), so every kanji used
   is in it.
6. Play Chapter 1's scenes in Japanese through the Harness or
   `frame-png` and look at five screens for clipped or overlapping text.

## Acceptance criteria

- [ ] `cargo xtask lang-status ja` reports nothing missing, stale or overflowing for `ui.ron`, `names.*`, the data Chapter 1 shows and `ch01`.
- [ ] The back-translation pass has run and its findings are resolved or listed.
- [ ] The committed atlas is current (the stale-atlas test passes).
- [ ] Five `frame-png` screenshots in Japanese are attached to the PR (public placeholder art only, ADR-0040).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The all-assets test validates the pack. A Harness test plays `ch01_intro` in Japanese to its end without a missing glyph.

## Completion notes

