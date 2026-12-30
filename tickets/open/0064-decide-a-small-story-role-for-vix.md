---
id: "0064"
title: "Decide: a small role for Vix in the story (map hints on unusual maps)"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0064 — Decide: a small role for Vix in the story

## Context

Vix, the tutorial guide (0057, 0455, 0731), is outside the story for now:
Nick, in 0057, "maybe tied in much later, 'Angel from borderlands 2'"
(`docs/design/tutorial.md`; `assets-private/story/characters/guide.md`: she never
speaks of the world, the plot or herself).

Chapter 1 playtest round 3 (0804, 2026-10-16):

> "I think she turned out great actually... she really ties ch1 together
> as an intro to a quality game... idk about "around more" since too many
> tutorials would be annoying to anyone but maybe if there is a way to
> slot her into a minor role in the story it would be good. For example
> in fortune's weave, Fortuna is a clippy, but she just advises on unique
> maps like "hey over here is an explosive barrel" or something."

Check the game he names before using it as a reference (what Fortuna
does, when she speaks); say so honestly if it can't be checked.

**What ships today**, so that the question starts from it:

- **Battle notes** (0411, `docs/design/magic.md` *Battle notes*): up to 5
  short lines a battle file gives, in a plain `BATTLE NOTES` box before the
  first turn, on every play and again on Retry, then on the `Objective`
  page. The units they name blink. They were modelled on Fortune's Weave
  too. Vix has no part in them. Six battles use them.
- **Vix's first-time tips** (`tips.ron`, 12 triggers, among them special
  terrain and wading): each shows once per player profile, the first time
  something happens in any battle. None belongs to one map.
- **Open:** 1478 (Vix teaches powder kegs and the systems that start after the
  first battle) and 1081 (the world map the first time) add more first-time
  teaching.

So a hint about one battle exists already. What doesn't: Vix saying it, and
a hint that comes up in the middle of a battle.

Not needed for the Act 1 playtest (1064).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): starts from the battle notes and tips
that ship, and says what waits for the writer.

## Nick input

**Decision** (`ask-nick`), with options from real games and how each fits
Vix's voice. For example:

1. **What she does after the tutorial.**
   - **A. Map hints only.** Vix delivers a battle's notes in her own box,
     with her face, in place of the plain one. A hint may also come up in
     the middle of a battle, for example when a unit nears a special tile,
     which is what he described. The smallest to build; her part stays
     outside the story.
   - **B. A, plus a one-line remark at key story moments**, never during
     scenes.
   - **C. A, plus an in-world identity revealed later** (Angel in
     Borderlands 2).
   - **D.** Describe your own.

   **B and C need a beat from Nick and the hired writer** (0766), so they
   can't be built yet. A's box can be, but **new hint text about one battle
   is chapter text and waits for the writer too**; until then she can only
   deliver the notes that exist.

   Sub-question for A: does a hint show **on every play** of the battle (as
   the notes do, Retry included) or **once per profile** (as her tips do)?
2. **Can players turn her map hints off** (separately from the tutorial
   level), or does the tutorial level cover it?
3. **Who she is, if C:** a story question; the story-writing pipeline
   (ADR-0011) needs Nick's beat first.

## Scope

**In:** the questions; recording answers in `tutorial.md` and, for story
parts, `assets-private/story/beats.md` (Nick's words only) through the
`content-change` skill (a private pull request and its pin file); writing the
build ticket(s): the box and the mid-battle hint are buildable now, and
anything with new words is blocked by 0766.

**Out (do not do):** writing her story lines or any new hint text; building
map hints; the first-time tips of 1478 and 1081.

## Acceptance criteria

- [ ] Nick answered; recorded.
- [ ] Build ticket(s) written with `blocked_by` (0766 where they need new
      words); `cargo xtask
      ticket-lint` passes.

## Tests required

- None (decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
