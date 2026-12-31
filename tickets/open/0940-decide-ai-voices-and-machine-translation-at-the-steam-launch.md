---
id: "0940"
title: "Decide: the unchecked Japanese at the Steam launch, given the 2026 backlash"
type: design-decision
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0940 — Decide: the unchecked Japanese at the Steam launch

> **The voices are answered** (Nick, 2026-12-30: "Cut the voices"; 1770,
> [`voices-languages-and-script.md`](../../docs/design/voices-languages-and-script.md),
> *Voices*). No build ships an AI voice: not Steam, itch.io or the demo. What
> is left to ask here is the Japanese. Don't ask about voices again.

## Context

`docs/design/voices-languages-and-script.md` decided (2026-10-03) to
ship machine-made versions now and replace them with people later: a Chinese
translation made by machine and checked by a native reader, and a
Japanese one made by machine that nobody checks (labelled
**日本語 (機械翻訳)**). The script is now going to a hired writer (0766).

The research of 2026-12-20
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md),
*Failures and backlash*) found that **machine translation** hurt
WindStop's English reviews and
Galaxy Unwritten's Russian ones. AI that stayed out of the art, the
voices and the text the player reads mostly drew no complaint. Our mix
is otherwise on the safe side: the art is bought, almost all from human
artists (a pack marked AI-assisted, such as the one 0866 plans, is
disclosed by 0907), and a human writer is being hired.

**If human voices ever come up** (not asked here; it is Nick's money):
voice acting is among the most praised points in machine summaries of the
Steam reviews of Dark Deity 2 and Final Fantasy Tactics: The Ivalice
Chronicles (vaporlens.app), both with human casts. Act 1 has about 940
spoken lines (19,100 words, counted 2026-12-22), about 290 of them in
battles, plus about 290 boxes of narration. Any recording waits for the
hired writer's final lines (0766).

Amended 2026-12-22 (full audit): the praise figures, the line counts and
the battle-lines option ([report](../../docs/research/2026-12-22-full-audit.md));
the Steam demo, the itch.io build, and the tickets that wait for this.

Nick decided the languages before this evidence existed.
This ticket asks him whether the Steam launch changes anything; "keep
it as decided" is a full answer. The rules for the itch.io builds and
the demo stay as they are unless he says so. The Japanese work is
worth starting only if some build ships it.

## Nick input

**Decision** (`ask-nick`, with the report's examples, plus "describe
your own"):

1. *(Answered 2026-12-30: no build ships an AI voice. The numbers stay,
   because other tickets cite them.)*
2. **The unchecked Japanese at the Steam launch.** For example: ship it
   labelled as decided; ship it only once a native reader checks it, as
   the Chinese is; or leave Japanese out of the Steam build until then.
   Ask with it: **is Japanese wanted in the itch.io build whatever Steam
   does?** If yes, its translation needn't wait for Steam's answer.
3. **Where the store page says it**: the disclosure's wording itself is
   0907's; this asks only whether the translations are named
   at the top of the page's AI section or in the language table alone.

## Scope

**In:**
- The questions above, through `ask-nick`.
- Recording the answers in `docs/design/voices-languages-and-script.md`
  (a new section, *At the Steam launch*), Nick's words verbatim.
- Updating 0907's and 0943's text with the languages that ship.
- Updating the tickets that depend on the answers, each with one of "go
  on", "wait" (for what) or "park": the Japanese pipeline and pack (0718,
  0719) and 0042 (the Japanese font).
- If a system changes (for example Japanese leaves the Steam build), GDD part
  7, *Look, Sound and Voice*, and part 1's *Languages*
  (`assets-private/gdd/`, AGENTS.md rule 11), as a private pull request with its pin file
  (`content-change`).
- Tickets for any build change he picks (a Steam-build switch), with
  `write-ticket`.

**Out (do not do):**
- Changing code or data here.
- The voices: cut (1770), taken out of the builds by 1771.
- The translations themselves (0719, 0726). 0718 and 0719 wait for this
  ticket's answer: don't start them before it.
- The launch's dates and format (0939).

## Implementation steps

1. Read the report's *Failures and backlash* and *Themes* §7–8, and the
   design doc's *Picking a language* section.
2. Ask the questions, one per message.
3. Record the answers; update 0907, 0943 and the tickets that depend
   on them (Scope); file the build tickets.

## Acceptance criteria

- [ ] `voices-languages-and-script.md` has an *At the Steam launch* section with Nick's words and the rules they set.
- [ ] 0907 and 0943 say which languages the Steam build ships.
- [ ] The design doc also says which languages the Steam demo and the itch.io build ship.
- [ ] 0718, 0719 and 0042 each say go on, wait or park.
- [ ] A ticket exists for each build change the answers need, or the PR says none is needed.
- [ ] The GDD is updated if a system changed, or the PR says why not.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
