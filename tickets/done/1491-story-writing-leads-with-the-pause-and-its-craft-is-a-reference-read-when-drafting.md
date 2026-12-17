---
id: "1491"
title: story-writing leads with the pause, and its craft is a reference read when drafting
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 1491 — story-writing leads with the pause, and its craft is a reference read when drafting

## Context

Dialogue writing is paused (Nick, 2026-11-08; `AGENTS.md` rule 3) until
a human writer is hired (ticket 0766): no agent writes or rewords script
lines, beat sheets or character sheets. Yet `story-writing` (500 lines)
loads its whole craft section, *Craft* through *Tone and language*
(`.claude/skills/story-writing/SKILL.md:57-444`), plus *Writing the
lead* (`:456-484`), every time the skill is used for what is still
allowed (tips in plain words, script changes that touch no words, the
story's documents' places and names, translation work the pause allows).

The harness audit of 2026-12-13 flagged this (L3 of its game-skills
report: "a move to `references/craft.md` is a reasonable layout change")
and one booster line to remove (finding M16 of the merged report,
`:20-21`: "The quality comes from the process; do not skip steps.",
which names no step or failure). The craft material itself is hard-won
(Nick's rejections, the punctuation calibration) and is kept word for
word, only moved: the skill already keeps its critique pass, examples
and translation steps in `references/`.

## Nick input

None (layout of a skill; no story decision, no line written).

## Scope

**In:**
- `SKILL.md` keeps, in this order: the pause banner (first, as now),
  then what is allowed during the pause in one short list, *Where the
  story lives*, *Canon order*, *Names are variables*, *Format
  constraints*, the *Critique pass* and *Translating* pointers, *Gates*.
- *Craft* through *Tone and language*, and *Writing the lead* if it is
  drafting guidance, move word for word to
  `.claude/skills/story-writing/references/writing-craft.md` (not
  `craft.md`: the skill already cites the private story's own craft
  notes, `assets-private/story/craft.md`, by that name at `:88`, `:340`
  and `:346`).
- `SKILL.md` says when to read it: before drafting or rewording any
  script line, beat sheet or character sheet, which the pause allows
  only once it is lifted (0766). The critique-pass reference, which is
  also drafting-time, says the same.
- M16: delete "The quality comes from the process; do not skip steps."
- Any link into a moved section (from other skills, `docs/`, open
  tickets, `tools/story-mirror/files.txt`) is updated:
  `grep -rn "story-writing" .claude docs tickets/open tools`.
- `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`.

**Out (do not do):**
- Rewording, shortening or dropping any craft rule: this is a move.
- Lifting or changing the pause, or writing any line (rule 3).
- The model line in *Getting human lines out of a model* (`:342`):
  ticket 1484 (branch `t1484-fable-5-2-routing`) changes it. **Either
  order:** move whatever that line says on `main`; never change a model
  name here.
- The engine's `shuyi-dialogue` skill (engine-owned).

## Implementation steps

1. Cut the sections into `references/writing-craft.md` with a one-line
   heading saying when it is read; keep their headings so links by
   heading still read.
2. Write the short *allowed during the pause* list from the banner's own
   words (tips in plain words, changes that touch no words); add nothing
   the banner doesn't allow.
3. Fix links; run the sync script and `cargo xtask gates --fast`.
4. `wc -l` before and after, in the Completion notes.

## Acceptance criteria

- [x] `SKILL.md`'s first section is the pause; *Craft* is not in it, and
      it names `references/writing-craft.md` with the case that loads it.
- [x] `git diff --stat` shows the craft text moved, not rewritten
      (`git diff -M --color-moved` shows the moved block unchanged, the
      M16 line apart).
- [x] `grep -n "do not skip steps" .claude/skills/story-writing/SKILL.md`
      finds nothing.
- [x] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates (docs only).

## Completion notes

- `story-writing/SKILL.md` now opens with the pause banner, then a short
  list of what the pause allows (the banner's own words, moved out of its
  "Allowed:" sentence), then *Where the story lives*, *Canon order*,
  *Names are variables*, *Format constraints*, a *Writing craft (when
  drafting)* pointer, the *Critique pass* and *Translating* pointers and
  *Gates*.
- *Craft* through *Tone and language*, and *Writing the lead* (drafting
  guidance), moved word for word to
  `references/writing-craft.md`, under a heading saying it is read before
  drafting or rewording any script line, beat sheet or character sheet,
  once the pause is lifted (0766). The only change inside the moved text:
  the link to `references/examples.md` became `examples.md`, since the file
  now sits beside it. The model line in *Getting human lines out of a
  model* is moved as it stands on `main` (1484 changes it separately).
- `references/critique-pass.md` says it is drafting-time too;
  `references/examples.md` now points at `writing-craft.md`, *Examples*.
- M16: "The quality comes from the process; do not skip steps." deleted.
- Links: nothing in `.claude`, `docs`, `tickets/open` or `tools` linked a
  moved section (`tools/story-mirror/files.txt` holds no skill file).
- `wc -l`: `SKILL.md` 500 before, 93 after; `writing-craft.md` 422.
- GDD: no system change.

### For the Act 1 playtest (1064)

Nothing for the playtest: a skill's layout, no game change.
