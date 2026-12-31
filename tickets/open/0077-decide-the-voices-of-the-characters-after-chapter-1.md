---
id: "0077"
title: "Parked: Decide: the voices of the characters after Chapter 1"
type: design-decision
milestone: M6 Story & dialogue
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: blocked
blocked_by: ["0043", "0750", "0766"]
nick_input: decision
completed:
---

# 0077 — Parked: Decide: the voices of the characters after Chapter 1

> **Parked** (2026-12-30, 1770): Nick cut the AI-generated voices, and this
> ticket makes more of them. **Don't start it.** Only Nick unparks it, by asking for
> AI voices again. The decision:
> [`voices-languages-and-script.md`](../../docs/design/voices-languages-and-script.md),
> *Voices*. Once 1771 is done, the clips and the voice cast are on the branch
> `archive/ai-voices` of the private repository.

## Context

0043 cast Chapter 1's speakers and Vix, and left later chapters' characters
"their own round when they are written". Chapter 8's script is 0750, the last of
the eight. All eight and the two side quests' are written.

**Don't start before 0184's question on the voices after Chapter 1 is
answered** (voice Chapters 2 to 8 on the current script, after the writer's
rewrite, or not for the playtest). The casting is several listening rounds
of Nick's time and a large batch of clips, and two open tickets could waste
it: the writer (0766) may reword or reshape any speaker, and 0940 asks
whether AI voices ship on Steam at all. So this waits for both.
If Nick answers 0184's voice question with voicing Chapters 2-8 on the
current script, take 0766 out here and in 0757.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
waits for 0766 and 0940, and the side quests' speakers are in scope.

## Nick input

**Decision.** `ask-nick` skill. By ear, on a listening page with one portrait and
a two-sentence bio per character. Nick asked for those in 0043's casting round.

## Scope

**In:** every speaking character in `ch02`–`ch08` and in the two side quests
(`side_ledger`, `side_letters`) who has lines worth a voice of their own;
which minor speakers share a voice; the listening page; the cast table
in `docs/design/voices-languages-and-script.md` and their clips in
`assets-src/audio/voice-refs/`.

**Out (do not do):** generating chapters (0757); game code; pitch-shifted
candidates; imitating any real person or character.

## Implementation steps

1. List the speakers in `assets-private/content/dialogue/` (`ch02.dlg` to
   `ch08.dlg`, `side_ledger.dlg`, `side_letters.dlg`) with their line counts,
   and read each one's voice card.
2. For each, design three candidates (`assets-src/audio/voice-refs/README.md`)
   and generate them on both readers. Check each voice's pitch first, so a man's
   part never gets a woman's voice, which happened in 0043.
3. Publish the page. Portraits are bought art: publish them with the page and
   never commit them (ADR-0040). Keep the page's source in `assets-src/audio/`.
4. Iterate as Nick asks, with new voices near the one he liked.
5. Record his answers verbatim, and add the clips and table rows.

## Acceptance criteria

- [ ] Every speaker is cast, or marked as sharing a voice, with Nick's words in the design doc.
- [ ] Each chosen voice has a clip and a README row in `assets-src/audio/voice-refs/`.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes

