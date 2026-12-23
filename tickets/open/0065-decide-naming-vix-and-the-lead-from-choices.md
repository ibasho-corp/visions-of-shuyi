---
id: "0065"
title: "Decide: the player names Vix (and the lead) from suggested names or their own"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0065 — Decide: naming Vix and the lead

## Context

The guide's name is Vix (0731; Fen and Kit were Nick's other OKs). The
lead is named by the player today on the lead-select screen (a free-text
box with a default name; 0247, `assets-private/story/names.md`: names are
variables). Chapter 1 playtest round 3 (0804, 2026-10-16), asked whether
to keep the name Vix:

> "Vix is fine but what we can also do is let players name her like they
> do the rival in pokemon with pre-filled choices or with free text. We
> can do the same with the lead character too."

In the Pokémon games (Red/Blue onward) the rival's name is picked from a
short list of suggestions or typed (check the details before citing).

Optional, not needed for the Act 1 playtest.

**Other languages.** The game also ships in Chinese, and Japanese is
planned. Two rules already stand
(`docs/design/voices-languages-and-script.md`, *Naming the lead* and its
starting rules; don't ask them again): the lead's default name is shown in
the language's own form, from its names list, and **a name the player typed
is shown as typed**. 0262 teaches the same free-text box to take Chinese:
either order. 0042 asks how the lead is named in Japanese, and should start
from this ticket's answer if it is in.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the file's new place, and the suggested names in every language.

## Nick input

**Decision** (`ask-nick`), on mockups of the real New Game screens.

## Questions

1. **When is Vix named?** A. At New Game, after the familiarity question
   (only when there are lessons, i.e. not at None). B. The first time she
   appears, in her box. C. Your own.
2. **The choices:** which suggested names (Vix, Fen, Kit, others?), plus
   "type your own"? Each suggested name needs a form in every language the
   game ships, so propose the Chinese form beside each one (by the rules of
   `assets-private/story/zh/names.md`), and tell him a longer list means
   more names to translate.
3. **The lead:** add suggested names beside today's free text? Which?
4. **Where her name shows:** the box title only (today), or her lines
   too (she never says her own name,
   `assets-private/story/characters/guide.md`)?
5. **Per profile or per campaign?**

Then write the build ticket, blocked by this one.

## Scope

**In:** the questions; recording answers in
`docs/design/tutorial.md` and in `assets-private/story/names.md` (through
the `content-change` skill: a private pull request and its pin file);
writing the build ticket, which lists each suggested name's form in every
shipped language; if 0042 is still open, a line there pointing to the
answer.

**Out (do not do):** building it.

## Acceptance criteria

- [ ] Nick answered; recorded.
- [ ] Build ticket written; `cargo xtask ticket-lint` passes.

## Tests required

- None (decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
