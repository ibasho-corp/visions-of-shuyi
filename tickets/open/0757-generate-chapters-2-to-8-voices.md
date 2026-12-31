---
id: "0757"
title: "Parked: Generate Chapters 2 to 8's voices"
type: content
milestone: M6 Story & dialogue
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["0077", "0722", "0754", "0750", "0762", "0766", "0180"]
nick_input: none
completed:
---

# 0757 — Parked: Generate Chapters 2 to 8's voices

> **Parked** (2026-12-30, 1770): Nick cut the AI-generated voices, and this
> ticket makes more of them. **Don't start it.** Only Nick unparks it, by asking for
> AI voices again. The decision:
> [`voices-languages-and-script.md`](../../docs/design/voices-languages-and-script.md),
> *Voices*. Once 1771 is done, the clips and the voice cast are on the branch
> `archive/ai-voices` of the private repository.

## Context

0722 voices Chapter 1 and 0077 casts the characters after it. This does the rest
of the scripts, with 0722's method.

**Waits for 0762** (2026-11-07): a friend's playtest heard long, unnatural
pauses at ellipses. 0762 changes the text the tool sends and adds a pause and
pace audit after `generate`; these chapters (about 217 of the 227 lines with
`...`) are made with both, and none of their clips is left flagged.

**After the writer's rewrite** (Nick, 2026-11-08; Lane J of *Act 1
critical path*): a human writer is being hired (0766) and may reword
every line. A line's id is a hash of its words, so a clip or a
translation made before the rewrite is redone after it. Don't start
this ticket while 0766 is open without asking Nick.

2026-11-17 friction sweep
([`docs/research/friction-2026-11-17.md`](../../docs/research/friction-2026-11-17.md),
bucket B1): 0766 is now in `blocked_by`, so the guard above is in the
ticket graph too. Whether the Act 1 playtest (1064) is voiced past
Chapter 1 is asked in 0184; if Nick answers that it should be, on the
scripts that exist, take 0766 out of `blocked_by` here and in 0077 then. 0180 is in
`blocked_by` as well: each clip is a hand-written line in `shuyi.ron`'s
disclosure lists (374 `voice` lines on 2026-12-22 for 120 clips), and about
1,000 more clips would add over 3,000 lines by hand; 0180 writes them.

Amended 2026-12-22 (full audit): waits for 1640 too (1640 names this
ticket in its `blocks`, so it isn't repeated in `blocked_by`). It makes
the tool catch a take that drops a "not", gives `generate` a real
`--retake`, and keeps finished clips when a line fails.

## Nick input

None. What is left to judge by playing goes on the Act 1 playtest's checklist
(1064), if this lands before it, or the next playtest.

## Scope

**In:** clips and manifest for `ch02`–`ch08` in the private repository; `say.ron`
entries for their names; the pin.

**Out (do not do):** rewording lines; Japanese and Chinese (0755, 0756 cover
Chapter 1; write a ticket for more); chapters after 8.

## Implementation steps

0. Write voice directions into each chapter's script first, as 0758 did for
   Chapter 1 (ADR-0109): adding one later makes that line again.
1. Follow 0722's steps 1–5, one chapter per commit in the private repository. A
   rewrite of a script after this makes its lines stale, and `cargo xtask voice
   generate` redoes only those. Read the report's warnings and `audit`'s
   `heard:` lines, which show where a take's words differ from the script.
   Make a clip that sounds wrong again with `cargo xtask voice generate
   --retake <clip file>` (1640, `docs/voice.md`); don't remove its manifest
   entry. A line with no letters or digits (only `...`) needs no clip: the
   tool plans none.
2. Check the private repository's size after each chapter, and split this ticket
   if the audio makes a chapter's commit unreasonable.

## Acceptance criteria

- [ ] `cargo xtask voice status` reports no missing or stale clip for `ch02`–`ch08`, besides lines listed as left silent.
- [ ] Every clip is OGG Vorbis, 44.1 kHz, mono, loudness-matched.
- [ ] The GDD says which chapters are voiced (`assets-private/gdd/`, *Chapters voiced* in part 01).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new.

## Completion notes

