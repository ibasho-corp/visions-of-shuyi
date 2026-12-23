---
id: "1398"
title: Decide which chapters' ambience and drifting effects the Act 1 playtest waits for
type: design-decision
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]   # settles which of 28 tickets are on this list
nick_input: decision
completed:
---

# 1398 — Decide which chapters' ambience and drifting effects the Act 1 playtest waits for

## Context

From the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T3, bucket *Act 1 path and Nick's questions*; its siblings are the
amendments to 0182, 0184 and 0147).

When the full audit of 2026-12-22 counted them, 89 open tickets said they
block the Act 1 playtest (1064); recount with the `grep` in
`tickets/README.md`. 28 of them are the ambience and drifting-effect tickets
of Chapters 2–8:

- ambience decisions 1325–1331 and builds 1336–1342;
- drifting-effect decisions 1363–1369 and builds 1371–1377.

That is 14 questions for Nick and 14 builds. The 14 decisions now wait on this
ticket, so that no listening or picture round starts before he has said
whether he wants it now. Chapters 2–5's battles are built. Chapters 6–8's
(0852–0854) aren't; those battles block 1064 themselves, so they come before
the playtest whatever the answer here, and only their sounds and effects could
come after it. Chapter 1's own (1324, 1335, 1362, 1370) are not in question.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): new
counts, a middle option, the exact edit for each answer, and a proposal to fold the tickets together.

## Nick input

**Decision**, through the `ask-nick` skill, in the same sitting as 0184's
writer and Playdate questions. One question: before you play Act 1 end to end,
which chapters should already have their own background sounds and drifting
effects?

Each chapter has two decisions, one to listen to and one to look at, and each
expects about two rounds; several chapters can share a round.

- **A. Every chapter.** You play Act 1 with all its sounds and weather, and
  judge the whole mood at once. *Cost:* 14 decisions (up to about 28 rounds)
  and 14 builds first. Downside: the longest wait, and a battle that changes
  after the playtest may need its picks again.
- **B. The chapters whose battles already exist, 2–5.** Chapters 6–8 get
  theirs after the playtest. *Cost:* 8 decisions (up to about 16 rounds) and 8
  builds first. Downside: the last three chapters sound and look barer than
  the first five, which can make the end of the act feel weaker than it is.
- **C. Chapter 1's only.** The rest come after you've played. *Cost:* nothing
  more before the playtest. Downside: you judge seven chapters without them.
- Or describe your own.

Say in the question that camp, the random skirmishes and the side quests come
with Chapters 4 and 5, so A and B include them and C doesn't. A comparison to
a real game is shown only if it has been checked. Never decide it here.

**A proposal to put to him after the answer** (do nothing else about it): fold
each chapter's effects decision into its sound decision, and its effects build
into its sound build, so 28 tickets become 14. They were split so that the
sounds needn't wait for 1323, which is done. He would hear and see a chapter
in one round. The smaller alternative folds only 1372–1374 into 1371, one
build for Chapters 2–5's effects. If he agrees, file a ticket for it.

## Scope

**In:**
- Ask the question; record the answer in `docs/design/look-and-feel.md`
  (*Moving tiles and effects*), with a pointer in `docs/design/audio.md`
  (*Ambience*).
- Edit the tickets by the answer:
  - **A:** keep all 28 `blocks` lines.
  - **B:** remove `blocks: ["1064"]` from 1329–1331, 1340–1342, 1367–1369 and
    1375–1377 (12 tickets).
  - **C:** remove it from all 28 (1325–1331, 1336–1342, 1363–1369,
    1371–1377).
- Update `docs/ROADMAP.md`'s critical path to match.
- One line in `tickets/README.md`:
  - **A:** a new polish ticket for a chapter joins 1064's chain only once that
    chapter's battle exists; with a `cargo xtask ticket-lint` warning (not an
    error) on one that doesn't. The 12 tickets of Chapters 6–8 above are
    exempt, because he asked for them.
  - **B or C:** not that rule, because it would put Chapters 6–8 back on the
    chain as soon as 0852–0854 land. The line says instead which chapters'
    polish the playtest waits for, and that a later polish ticket stays off
    the chain. No lint warning.

**Out (do not do):**
- Answering for Nick, or building any ambience or effect.
- Folding any tickets together (only proposed here).

## Implementation steps

1. Run `ask-nick` with the question above.
2. Edit the tickets' frontmatter and the ROADMAP per the answer.
3. Add the README line and, under A, the lint warning in `crates/xtask`.
4. Put the folding proposal to Nick.

## Acceptance criteria

- [ ] Nick's answer is in `docs/design/` with the date.
- [ ] The 28 tickets' `blocks` lines, `docs/ROADMAP.md` and the line in
      `tickets/README.md` match it.
- [ ] Under A only: `cargo xtask ticket-lint` warns on a stand-in polish
      ticket for a chapter with no battle.
- [ ] His answer to the folding proposal is in the completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Under A, unit: the lint warning in xtask's ticket-lint tests. Otherwise
  none.

## Completion notes

*(Filled in by the session that completes the ticket.)*
