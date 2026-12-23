---
id: "0940"
title: "Decide: the AI voices and the unchecked Japanese at the Steam launch, given the 2026 backlash"
type: design-decision
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0940 — Decide: the AI voices and the unchecked Japanese at the Steam launch

## Context

`docs/design/voices-languages-and-script.md` decided (2026-10-03) to
ship machine-made versions now and replace them with people later: AI
voices for every story line (New Game asks "Play with AI-generated
voices?" with Yes highlighted; Options can turn them off), a Chinese
translation made by machine and checked by a native reader, and a
Japanese one made by machine that nobody checks (labelled
**日本語 (機械翻訳)**). The script is now going to a hired writer (0766).

The research of 2026-12-20
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md),
*Failures and backlash*) found that, of everything games disclose as AI,
**AI voices drew the loudest anger**: ARC Raiders re-recorded lines
after a 2/5 review that named them, Galaxy Unwritten's reviews complain
"not a single real voice actor", Vapor World sat at 49% even after
pulling its AI scenes, and FrostBound removed all its voice-over after
launch. **Machine translation** hurt WindStop's English reviews and
Galaxy Unwritten's Russian ones. AI that stayed out of the art, the
voices and the text the player reads mostly drew no complaint. Our mix
is otherwise on the safe side: the art is bought, almost all from human
artists (a pack marked AI-assisted, such as the one 0866 plans, is
disclosed by 0907), and a human writer is being hired.

**What good voices bring** is the other side. In machine summaries of
Steam reviews (vaporlens.app; its counts, not ours), voice acting has 78
mentions for Dark Deity 2, an indie Fire Emblem-like, second among its
praised points; 66 for Final Fantasy Tactics: The Ivalice Chronicles,
its most counted point; and 12 for Tactics Ogre: Reborn. Those are human
casts, so they say what a good performance is worth, not what AI voices
would get.

**How much there is to record** (counted 2026-12-22 in Act 1's scripts,
both side quests included): about 940 spoken lines (19,100 words), of
which about 290 (5,850 words) are battle lines: first turns, boss
challenges, half HP, deaths and retreats. Narration, voiced today, is
about 290 boxes more. The split goes by scene name, so it can be off by
a few lines. The current words will change: **any human recording waits
for the hired writer's final lines** (0766).

Amended 2026-12-22 (full audit): the praise figures, the line counts and
the battle-lines option ([report](../../docs/research/2026-12-22-full-audit.md));
the Steam demo, the itch.io build, and the tickets that wait for this.

Nick decided the voices and the languages before this evidence existed.
This ticket asks him whether the Steam launch changes anything; "keep
it as decided" is a full answer. The rules for the itch.io builds and
the demo stay as they are unless he says so, but two things need asking:
0945 puts the demo, with its voices, on Steam, and the Japanese work is
worth starting only if some build ships it.

## Nick input

**Decision** (`ask-nick`, with the report's examples, plus "describe
your own"):

1. **The AI voices at the Steam launch.** Show both sides (the anger at
   AI voices, the praise for human ones) and each option's size:
   - keep them as decided (on, with the question at New Game): nothing to
     record;
   - ship them off by default, so a player turns them on: nothing to
     record;
   - leave them out of the Steam build until a human cast records them:
     about 940 lines for Act 1, plus about 290 narration boxes if the
     narration stays voiced;
   - human voices for the lead and a few main characters only, the rest
     silent: count their lines before asking;
   - human voices for the battle lines only (first turns, challenges,
     half HP, deaths, retreats), story scenes silent with text: about 290
     lines, under a third of the full cast. The downside: the scenes with
     the most feeling in them stay silent.

   Don't recommend spending: a cast is Nick's money. Say that no price was
   checked, and that every human option waits for the writer's final
   lines (0766).

   Ask with it: **does the Steam demo (0945) follow the same answer?** It
   is the first thing Steam players hear.
2. **The unchecked Japanese at the Steam launch.** For example: ship it
   labelled as decided; ship it only once a native reader checks it, as
   the Chinese is; or leave Japanese out of the Steam build until then.
   Ask with it: **is Japanese wanted in the itch.io build whatever Steam
   does?** If yes, its translation needn't wait for Steam's answer.
3. **Where the store page says it**: the disclosure's wording itself is
   0907's; this asks only whether the voices and translations are named
   at the top of the page's AI section or in the language table alone.

## Scope

**In:**
- The questions above, through `ask-nick`.
- Recording the answers in `docs/design/voices-languages-and-script.md`
  (a new section, *At the Steam launch*), Nick's words verbatim.
- Updating 0907's and 0943's text with what ships, and 0945's with what
  the demo ships.
- Updating the tickets that depend on the answers, each with one of "go
  on", "wait" (for what) or "park": the Japanese pipeline and pack (0718,
  0719), the Japanese voices (0755), the later characters' voices (0077)
  and Chapters 2 to 8's voices (0757). 0042 (the Japanese font) too.
- If a system changes (for example voices leave the Steam build), GDD part
  7, *Look, Sound and Voice*, and part 1's *Languages*
  (`assets-private/gdd/`, AGENTS.md rule 11), as a private pull request with its pin file
  (`content-change`).
- Tickets for any build change he picks (a Steam-build switch, a default
  that changes), with `write-ticket`. If he picks human voices, a casting
  ticket blocked on 0766: the rights to the recordings, the credits
  (every actor is credited) and the recording script by speaker.

**Out (do not do):**
- Changing code, data or the voice clips here.
- The casting of later chapters (0077), Chapter 1's voices in other
  languages (0755, 0756), the translations themselves (0719, 0726). 0718,
  0719, 0755, 0077 and 0757 wait for this ticket's answer: don't start
  them before it.
- The launch's dates and format (0939).

## Implementation steps

1. Read the report's *Failures and backlash* and *Themes* §7–8, and the
   design doc's *Voices* and *Picking a language* sections.
2. Count the Act 1 lines again if the scripts have changed (`.dlg` files
   in `assets-private/content/dialogue/`), then ask the questions, one per
   message.
3. Record the answers; update 0907, 0943, 0945 and the tickets that depend
   on them (Scope); file the build tickets.

## Acceptance criteria

- [ ] `voices-languages-and-script.md` has an *At the Steam launch* section with Nick's words and the rules they set.
- [ ] 0907 and 0943 say which voices and languages the Steam build ships.
- [ ] The design doc also says what the Steam demo and the itch.io build ship, and 0945 matches.
- [ ] 0718, 0719, 0755, 0077 and 0757 each say go on, wait or park.
- [ ] A ticket exists for each build change the answers need, or the PR says none is needed.
- [ ] The GDD is updated if a system changed, or the PR says why not.
- [ ] If he picked human voices, a casting ticket exists, blocked on 0766.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
