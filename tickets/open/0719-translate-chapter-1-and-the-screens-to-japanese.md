---
id: "0719"
title: Translate Chapter 1 and the screens to Japanese
type: content
milestone: M6 Story & dialogue
model: fable-5.2 / gpt-6-astra
effort: high
status: todo
blocked_by: ["0234", "0237", "0243", "0244", "0716", "0718", "0825", "0728", "0737", "0934", "0766", "0940"]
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
translation made before the rewrite is redone after it. So this ticket
waits for 0766; Nick may still start it earlier, so ask him rather than
start it while 0766 is open.

**Whether Steam ships Japanese** is 0940's question. If Japanese is left out
until a native reader checks it, this waits for that reader, unless Nick
wants it for itch.io regardless.

**This ticket lands the pack** (0718 adds no pack, because a `lang.ron` in
the build makes the first launch ask every player for a language and Options
offer 日本語, 0825). So it also:

- creates the pack in two places: `lang.ron` and `ui.ron` in
  `assets/lang/ja/` (public), `data.ron` and `dialogue/` in
  `assets-private/content/lang/ja/` (private, by the `content-change`
  skill). `lang.ron`'s contents are in `assets-private/story/ja/README.md`;
- enters every row of `assets-private/story/ja/names.md` in `data.ron` as
  `names.<id>`;
- says `language.machine_note` in `ui.ron` as `(機械翻訳)`
  (`voices-languages-and-script.md`'s label);
- changes the tests that expect the languages of today
  (`lang::tests::the_embedded_languages_load` in `crates/content/src/lang.rs`
  lists the codes: the test pack alone, and `zhhans` once 0726 is done;
  look for others that start the game with no settings, where the first
  launch's language list then shows).

The Chapter 1 demo cuts the names table to Chapter 1's names; since 0934
(done) it cuts a pack the same way.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)):
waits for 0766 and 0940, the steps that land the pack, the private paths,
and where the PR's pictures go.

## Nick input

None. Nick can't read Japanese; he can open the game in Japanese to see
that it looks right, but nothing waits on that.

## Scope

**In:**
- `assets/lang/ja/` (public): `lang.ron` and `ui.ron` (every key).
- `assets-private/content/lang/ja/` (private): `data.ron` (every name,
  description and tip the game shows through Chapter 1, and all of
  `names.ron`) and `dialogue/ch01.ron` (every line of `ch01.dlg`).
- The tests that list the languages, and the regenerated atlas.

**Out (do not do):** changing English text to make translating easier
(write a ticket if an English line is the problem); test scenes
(`test*.dlg`); later chapters (one ticket each, when written); code beyond
the tests above.

If it is too big for one PR, split into screens-and-data (first) and
dialogue (second) as two tickets.

## Implementation steps

1. Follow `assets-private/story/ja/README.md` (and the shared
   `assets-private/story/translating.md` it points to) for every file. Use
   the glossary's term for every game term; add a missing term to the
   glossary first. Create the pack as the Context says.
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
5. Regenerate the atlas (`cargo shuyi font-atlas …`), so every kanji used
   is in it.
6. Play Chapter 1's scenes in Japanese and look at five screens for
   clipped or overlapping text. **Don't use `frame-png --scene <id>`**: it
   always plays the English lines (0726's step 6 says why, and the two ways
   that work: pick the language in the game with `--act`, or in the
   Harness's settings). If 0726 added a language option, use it.
7. Land the private files with the `content-change` skill: a private pull
   request and its pin file in this ticket's PR.

## Acceptance criteria

- [ ] `cargo shuyi lang-status ja` reports nothing missing, stale or overflowing for `ui.ron`, `names.*`, the data Chapter 1 shows and `ch01`.
- [ ] The back-translation pass has run and its findings are resolved or listed.
- [ ] The committed atlas is current (the stale-atlas test passes).
- [ ] Options offers Japanese with its machine-translation note, and no name
      or script line is in the public `assets/lang/ja/`.
- [ ] Five `frame-png` pictures of Chapter 1's scenes in Japanese are in the
      private repository's `pictures/pr/0719/`, linked from the PR (ADR-0146).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The all-assets test validates the pack. A Harness test plays `ch01_intro` in Japanese to its end without a missing glyph.

## Completion notes

