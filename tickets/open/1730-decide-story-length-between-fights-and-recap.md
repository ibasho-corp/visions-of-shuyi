---
id: "1730"
title: "Decide: how long the story may talk between two fights, and a short 'story so far'"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1730 — Decide: how long the story may talk between two fights, and a short 'story so far'

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

**The talk between two fights has no limit.** Counted in the scripts, from a
story battle's end to the next time the player moves something on a map,
taking the longest branch and the longest reply:

| Stretch | Text boxes | Words |
| ------- | ---------- | ----- |
| New Game to Chapter 1's first move | 30 | 552 |
| Chapter 1's win to Chapter 2's first move | 54 | 1,187 |
| Chapter 2's win to Chapter 3's first move | 64 | 1,422 |
| Chapter 3's win to Chapter 4's world map | 61 | 1,405 |
| Chapter 4's win to Chapter 5's world map | 34 | 730 |

Read aloud, Chapter 1's 34 lines before the first move took 218 seconds (its
AI voice clips, since cut, 1770), so 1,400 words is roughly 9 minutes for
someone who reads at a speaking pace. In between come only the
save question and, where the battle has it, Preparations (with camp once it
has content).

The scene budget is in the `story-writing` skill
(`references/writing-craft.md`, *Scene-length budget*; summed up in GDD part
2, *Scene lengths and script limits*). It caps one scene (16 boxes) and the
talk before a chapter's first move (28), but not a whole stretch, so several
scenes that each fit add up. These are the agent's starting numbers, never
Nick's. The writer's guide (`assets-private/story/writers-guide.md`) gives
text-box and reply limits but no scene length, so the hired writer (0766)
would not see any.

**Nobody is told where the story stands.** Loading a save goes straight to
the next chapter's opening or the world map. A slot shows the chapter's
title, the mode, the army's size and the playtime. The dialogue log holds
only lines the player has read, and *Skip scene?* leaves the rest out
(`look-and-feel.md`, *Dialogue log*). No design document mentions a recap.

## Nick input

**Decision** (`ask-nick`), two messages. Ask the first before 0766 closes, so
the hired writer has the number before starting Chapter 2.

### First message: the length (show the table)

**1. What is the longest the story talks between two fights?**
- **A. About 5 minutes** (roughly 35 boxes). Closer to the Game Boy
  Advance Fire Emblems, where the talk between two maps is mostly a few
  minutes. The writer must cut hard,
  and big moments get little room.
- **B. The same amount of talk, broken up:** at most two scenes in a row,
  then something to do. For example, a scene moves to after Preparations, or
  to camp. Path of Radiance puts many talks in its base menu, to read or
  leave. Talk the player may leave can be missed, so nothing needed goes
  there. Cost: small to medium, for the new places a scene can play.
- **C. No limit, as now:** up to about 9 minutes, and *Skip scene?* for the
  impatient. Room for the story; players who came for the battles may leave.
- **D. A limit by kind:** short for ordinary chapters, longer for the few
  big ones he names.
- **Or describe your own.**

**Recommendation:** B, with about 35 boxes as the target for an ordinary
chapter and one longer stretch allowed in the act.

### Second message: the recap (mockups with placeholder text)

**2. Where can a player read the story so far?** Mixes are fine.
- **A. When a save is loaded:** one screen, two or three sentences, any key
  goes on. Dragon Quest XI does this. One more press on every load.
- **B. After skipping a scene:** one or two sentences on what happened.
  Skipping stops costing the plot, but some players skip because they have
  seen it before.
- **C. A page in the menus,** a short paragraph for each finished chapter and
  a list of the people met. Final Fantasy Tactics' Brave Story keeps such a
  record. The most to write, and only players who look find it.
- **D. Nowhere.** The log is enough. Cost: none.
- **Or describe your own.**

Cost: A and B small to medium, C medium.

**3. If A or B: does it always come, and can it be turned off?**
- **A. Always, with an On/Off row in Options.**
- **B. Always, no row.** One row fewer; no way out for who dislikes it.
- **C. On load, only after some days away,** with the row. The least in the
  way; but the game must start saving the date, and a player can't tell why
  it came this time.
- **Or describe your own.**

**Recommendation:** 2A and 2B from one set of texts, 2C later; 3A.

## Scope

**In:**
- The answers, with Nick's words, in
  `docs/design/voices-languages-and-script.md` (length and recap),
  `look-and-feel.md` (a recap screen's look) and `options.md` (a row), and a
  row for the decision in `docs/design/README.md`'s table.
- The number and the scene table in the writer's guide and the
  `story-writing` skill's budget. The number also goes in the trial's brief
  (`docs/writer-trial/brief.md`, which 0766 makes) if that file is on `main`
  and no applicant has a packet yet. If it isn't on `main`, add a line to
  0766 instead. If packets are out, leave the trial's pages alone (all
  entries must answer the same brief) and say so here.
- Build tickets:
  - **A length report** (unless he picks C in question 1; then ask whether he
    still wants it): boxes and words for each scene and each stretch,
    counted like the table above. It warns and never fails. About 150 lines.
  - **The recap**, if he wants one: a view and a skin (ADR-0054), its texts
    in a data file with language-pack support, tested with placeholder text.
    Its real text waits for the writer and is `blocked_by` 0766.
  - **New places for a scene to play**, if he picks B in question 1.

**Out (do not do):**
- Writing, rewording, cutting or moving any script line, or writing a recap's
  real text: writing is paused (0766), and the words are the hired writer's.
  Today's scripts stay as they are until then.
- Building any of it.
- What camp looks like and remembers (1709); who stands on the place during a
  conversation (1719).
- Quoting script lines or plot in this repository, mockups included.

## Implementation steps

1. Count again (the scripts may have changed): the scenes are in
   `assets-private/content/chapters/*.ron` (`opening_scenes`, `intro_scenes`,
   `victory_scenes`), their text in `content/dialogue/*.dlg`. Add Chapters 6
   to 8 if they are wired by then.
2. Ask the first message; record it. Change the guide and the GDD as a
   private pull request with its pin file (`content-change`); the skill and
   the brief are in this repository.
3. Mock up question 2's options in the picture look (`cargo shuyi frame-png`
   and a throwaway patch; never committed, ADR-0146). Ask, record.
4. File the build tickets. Tell them:
   - the writer's mirror holds the scripts but not the chapter files
     (`tools/story-mirror/files.txt`), so `story-check` (`crates/writer`) can
     count scenes only. Stretches need the game's repository, beside the
     Act 1 coverage report (`crates/tools/src/act1_coverage.rs`), or the
     chapter files added to the mirror;
   - a save (`SaveFile` in `crates/core/src/save.rs`, `Campaign` in
     `crates/core/src/campaign.rs`) knows the chapter, the flags, the battles
     won and the camp events viewed, but not which story scenes were seen or
     when it was made. 2A and 2B don't need either; 3C needs the date, passed
     in by `app` (`core` has no clock). A new saved field follows ADR-0039;
   - a recap must be true after a death in Classic, so its text needs the
     same conditions the scripts have (`@if`);
   - *Skip scene?* stops at each reply choice, so 2B says when its text shows.

## Acceptance criteria

- [ ] `voices-languages-and-script.md` has the three answers with Nick's
      words and the date.
- [ ] The writer's guide holds the length (or "no limit") and the scene
      table, and the private pull request's pin file is in this PR.
- [ ] The build tickets his answers need are in `tickets/open/`; the report's
      says it never fails a check.
- [ ] No `.dlg` file changes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`: part 2,
      *Scene lengths and script limits*, and part 8 for a new screen or row;
      AGENTS.md rule 11).
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
