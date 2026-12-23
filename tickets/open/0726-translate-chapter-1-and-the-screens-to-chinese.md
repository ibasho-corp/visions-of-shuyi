---
id: "0726"
title: Translate Chapter 1 and the screens to Chinese (Simplified)
type: content
milestone: M6 Story & dialogue
model: fable-5.2 / gpt-6-astra
effort: high
status: todo
blocked_by: ["0234", "0239", "0243", "0716", "0725", "0825", "0728", "0737", "0934", "0766"]
nick_input: none
completed:
---

# 0726 — Translate Chapter 1 and the screens to Chinese (Simplified)

## Context

The first real use of the Chinese pack (`docs/design/voices-languages-and-script.md`,
[ADR-0045](../../docs/adr/0045-languages-text-by-key-and-line-ids.md)):
everything a player reads through Chapter 1, machine-translated with
0725's pipeline. 0716 finishes Chapter 1's English scenes, so this waits
for it. It is the Chinese twin of 0719 and doesn't depend on it.

**After the writer's rewrite** (Nick, 2026-11-08; Lane J of *Act 1
critical path*): a human writer is being hired (0766) and may reword
every line. A line's id is a hash of its words, so a clip or a
translation made before the rewrite is redone after it. So this ticket
waits for 0766; Nick may still start it earlier, so ask him rather than
start it while 0766 is open.

**From 0725 (2026-11-25).** The pipeline's documents are in the private
repository, in `assets-private/story/zh/`. 0725 made the lists and **did not add the pack**, because a `lang.ron`
in the build makes the first launch ask every player for a language and
Options offer 简体中文 (0825), with nothing translated behind it. So
this ticket also:

- creates the pack, in the two places `zh/README.md` (*The pack's
  files*) names: `lang.ron` and `ui.ron` in `assets/lang/zhhans/`
  (public), `data.ron` and `dialogue/` in
  `assets-private/content/lang/zhhans/` (private, by the
  `content-change` skill). `lang.ron`'s contents are in the README;
- enters every row of `zh/names.md` in `data.ron` as `names.<id>`
  (0725's trial pack showed no missing `names.*` key and every character
  in the font);
- says `language.machine_note` in `ui.ron` as `(机器翻译，母语者审校)`
  (0825's completion notes);
- changes the tests that expect English and the test pack to be the
  only languages (`lang::tests::the_embedded_languages_load` lists the
  codes; look for others that start the game with no settings, where the
  first launch's language list now shows);
- relies on **0934** (done): the Chapter 1 demo cuts the names table to
  Chapter 1's names, and a pack's entries with it;
- decides, with the reader's word if she gave one, whether the stat
  column's one-character labels (`zh/glossary.md`, *Stats and numbers*)
  will do or the column needs four cells (a layout ticket).

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)): step 6 said to check the scenes
with `frame-png`, but `frame-png --scene <id>` always plays the English
scene and has no language option. The step now says what works. It also waits
for 0766 in `blocked_by`, and its pictures go to the private repository.

## Nick input

None to start. 0045 recorded that Nick's wife reads the title, the names
and the glossary before they are used
(`docs/design/voices-languages-and-script.md`, *Chinese (Simplified)*).
She has: `assets-private/story/zh/for-review.md` records her changes, read
2026-11-30. Only a name or a term added since then needs her: list those on
that page and ask Nick to have her read them. She also plays Chapter 1 in
Chinese after this merges (on the playtest page's build); what she
finds becomes tickets through `write-ticket`.

The lead's name stays in Latin letters until typing Chinese lands
(0262): a line that says a typed name shows it inside the Chinese text.

## Scope

**In:** `lang.ron` and `ui.ron` (every key) in `assets/lang/zhhans/`; in the
private `assets-private/content/lang/zhhans/`, `data.ron` (every name,
description and tip the game shows through Chapter 1, and all of
`names.ron`) and `dialogue/ch01.ron` (every line of `ch01.dlg`); the
regenerated atlas.

**Out (do not do):** changing English text to make translating easier
(write a ticket if an English line is the problem); translating from the
Japanese pack; test scenes (`test*.dlg`); later chapters (one ticket
each, when written); code.

If it is too big for one PR, split into screens-and-data (first) and
dialogue (second) as two tickets.

## Implementation steps

1. Follow `assets-private/story/zh/README.md` for every file. Use the glossary's
   term for every game term; add a missing term to the glossary first.
2. Screens and data: translate `ui.ron` and `data.ron`. Where
   `lang-status` reports overflow, shorten the Chinese (it is usually
   shorter than English already); if a place can't fit any honest
   translation, write a ticket for the layout and leave that key in
   English.
3. Dialogue: scene by scene, with the speakers' style sheets open. Keep
   each line one text box, as the English is.
4. Run the back-translation check in a separate session (or a clearly
   separate step with a fresh subagent that never sees the English).
   Fix what it finds; list what was changed in the completion notes.
5. Regenerate the atlas (`cargo xtask font-atlas …`), so every character
   used is in the Chinese set. A character the font lacks is reworded
   around, never borrowed from the Japanese set.
6. Play Chapter 1's scenes in Chinese and look at five screens for
   clipped or overlapping text. **Don't use `--scene <id>`**: it always
   plays the English lines and names (`ScenePreviewScreen::play` builds
   the scene without the language pack), so the check would pass on the
   wrong text. Do one of these:
   - open `frame-png` at the title, pick 简体中文 with `--act` (in the
     first launch's language list or in Options), then play from New Game
     to the scene; or set the language in the Harness's settings and play
     there;
   - if that is too slow for five scenes, file a small tooling ticket
     first (`write-ticket`; code is out of this ticket's scope): the
     scene preview is built with `DialogueScreen::told`, `start_on_scene`
     (`crates/ui/src/game.rs`) sets the atlas's character widths before
     the scene's first wrap, and `frame-png` gets a `--lang <code>` option.

## Acceptance criteria

- [ ] `cargo xtask lang-status zhhans` reports nothing missing, stale or overflowing for `ui.ron`, `names.*`, the data Chapter 1 shows and `ch01`.
- [ ] The back-translation pass has run and its findings are resolved or listed.
- [ ] The committed atlas is current (the stale-atlas test passes).
- [ ] Five `frame-png` pictures of Chapter 1's scenes, their lines and names
      in Chinese, are in the private repository's `pictures/pr/0726/`, linked
      from the PR (ADR-0146).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The all-assets test validates the pack. A Harness test plays `ch01_intro` in Chinese to its end without a missing glyph.

## Completion notes

