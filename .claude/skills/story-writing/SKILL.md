---
name: story-writing
description: Write or revise story material — story bible, character sheets, outline, chapter beat sheets, and .dlg dialogue scripts — following the pipeline in ADR-0011, and translate them into a language pack. Use for any 07xx story ticket or whenever dialogue/cutscene text is written or translated. Not for story decisions, which are Nick's (ask-nick).
metadata:
  version: "1.0"
---

# Story writing

> **Dialogue writing is paused** (Nick, 2026-11-08): the lines read
> robotic after three or four rewrites, and Nick is hiring a human
> writer (ticket 0766, Lane J of *Act 1 critical path* in
> `docs/ROADMAP.md`). Until Nick says otherwise, no agent writes or
> rewords `.dlg` lines, beat sheets or character sheets. If a ticket
> needs new lines, stop and say so.

What the pause still allows:

- short instructional tips and lessons in plain words (the writer may
  redo Vix's wording later);
- changes to a script that touch no words (`@music`, `@place`, triggers).

Read `docs/adr/0011-story-authoring-pipeline.md` first.

## Where the story lives

The story's documents are private (ADR-0117, ticket 0159): the beats, bible,
characters, outline, beat sheets, ledger, names registry, craft notes and
writer's guide are in the private assets repository's `story/`, and the story
parts of `docs/design/` in its `story/design/`. `cargo shuyi private-assets`
checks them out into `assets-private/story/`; without access there is no
story to write from, so stop and say so. A change to them is a pull request
there and the game's with its pin file (`cargo xtask assets-pin --add`): the
`content-change` skill. Outline, beat or cast changes update the GDD's Part 2
(`assets-private/gdd/`). `docs/story/README.md` is a stub.

## Canon order (higher wins on conflict)

1. `assets-private/story/beats.md` — Nick's beats. Never contradict. If a beat is
   ambiguous, pick an interpretation and flag it in the PR.
2. `docs/design/*.md` — game systems (e.g. if magic exists, how it works).
3. `assets-private/story/bible.md`, `characters/*.md`, `outline.md`.
4. `assets-private/story/ledger.md` — what has happened so far.

## Names are variables

Nick may rename anything (`assets-private/story/names.md`). Every proper noun has a
stable id there; add new names there first, then to the game's names table,
`assets/data/names.ron`. In `.dlg` scripts, speakers are role ids and names
in text are name tokens: `{n:king}` for the king's name, `{N:place.thornmarch}`
for the place's at the start of a sentence (`assets/dialogue/README.md`,
"Names"). Never write a registered display name literally; the validator
rejects it. First names are `{n:<id>.first}` (`{n:retainer.first}` for
the retainer's); the other short forms (family names, a god's name or title) are
in the registry's "Short forms" table. The lead is `{lead}`, never a name token. The story docs use
display names; a rename is a find-and-replace across `assets-private/story/` in the
same commit as the registry change.

## Format constraints

- Dialogue goes in `assets/dialogue/*.dlg`. The format and every rule the
  validator enforces are in `assets/dialogue/README.md`; read it before
  writing a script. Run `cargo test -p trpg-content` to validate.
- Two portraits on screen max: `left` and `right`. Only use expressions listed
  in the character's sheet.
- Text box is 3 lines × ~70 characters. Keep each line ≤ 2 boxes (~200 chars).
- Plain ASCII punctuation in scripts (`'` `"` `...` `--`) — the font may not
  have smart quotes.

## Writing craft (when drafting)

Before drafting or rewording any script line, beat sheet or character
sheet, read [`references/writing-craft.md`](references/writing-craft.md):
the craft, the voices, the punctuation, the scene card and checklist, tone
and language, and writing the lead. The pause allows that drafting only
once it is lifted (ticket 0766).

## Critique pass (mandatory before committing a script)

Follow [`references/critique-pass.md`](references/critique-pass.md):
the cold read by a fresh subagent with `cargo xtask voices` beside it,
then the editor's list. Fix every hit, then update `assets-private/story/ledger.md` with what changed for each character.

## Translating

A step after the script (ADR-0045 §6), by a written process for each language:
[`references/translating.md`](references/translating.md). Chinese: `assets-private/story/zh/README.md`.

## Gates

Stop and ask Nick (via the `ask-nick` style: short summary, options) only at:
bible + cast summary, and act outline. Present a **one-page summary**, not the
full documents.
