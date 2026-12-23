---
id: "0907"
title: "Say what is machine-made: credits, itch page, Steam's AI survey"
type: feature
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0907 — Say what is machine-made: credits, itch page, Steam's AI survey

## Context

By Nick's direction (`docs/design/voices-languages-and-script.md`) the
game may ship AI-generated voices, machine-translated Japanese and Chinese options,
and a script written by the agent, each to be replaced by paid people later.
Steam requires pre-generated AI content to be described in its content
survey and shows that text on the store page; Japanese players judge
unlabelled machine translation harshly; and Nick credits everyone
(`audio.md` rule 3). ADR-0045 and ADR-0046 record who made each pack and
clip (`made_by`), so the credits can be generated, and change by
themselves when a human replaces something.

**Added 2026-12-21 (the launch research, [`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md), *Themes* §7–8):**
specific disclosures did better than vague ones. Defilade's listed what
people made (models, voices, music); Survival Log's vague wording drew
"lying" accusations, and inZOI's list after launch brought a run of
negative reviews. So the store paragraph names what is human-made as
well as what is machine-made: the art bought and credited, from human
artists except any pack `THIRD_PARTY_ASSETS.md` marks AI-assisted (0866
plans one, Battle Axemaiden; such a pack is disclosed), the story by a human writer once one is hired (0766), the
code written with AI assistance. The report says Valve's rules of
January 2026 don't ask about AI-written code or tools; check that on
Steamworks' current survey before leaving the code out of the survey's
answer (it can still be said on the page). What the Steam build ships of
the voices and the Japanese is 0940's answer: either order; if 0940 is
done, write only what it ships; if not, write it from today's design
doc and add a line to 0940. The Steam page that pastes this is 0943
(moved out of 0903).

**Voices are half built.** Ticket 0722 made a Voices section
(`rows` in `crates/ui/src/screens/credits.rs`, text in
`assets/lang/en/ui.ron`): when the game has voice clips
(`ctx.has_voices()`) it shows the two lines Nick settled in 0043 and the
voice tools' credits. This ticket only adds the actors' names to it.

**The credits name nobody who made the game.** They list only
third-party works: music, sounds, art, voice tools and fonts.

**Either order with 0042** (the Japanese font, names and title). Nothing
here needs its answers: the label is settled (0045), and a language that
isn't in the build has no section. If 0042 adds a Japanese subtitle, the
store text takes it.

**Either order with 1211** (the engine's credits screen replaces the
game's). If 1211 is done, these sections go through the engine's screen,
which must be able to show a plain-text section, "Made by" at the very
top included: engine#3201 as written describes only third-party entries.
If it can't, that needs an engine change (Nick's OK first, the
`engine-change` skill): a section of a heading and plain lines, placed
before or after any group. If 1211 isn't done, build the sections in the
game's `rows` and add the new rows to 1211's list of what is still the
game's.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): no longer
waits for 0042, the Voices section cut to what is missing, the "Made by"
question, and 0943 as the store text's user. The Steam page (0943) still
waits for other tickets.

## Nick input

**Decision** on the wording (`ask-nick`, before merging): the credits
lines and the store-page paragraph.

**Ask with it: should the credits open with a "Made by" section, and what
does it say?**

- **A. The studio's name only.** Short, and nothing to keep up to date.
  Downside: no person is named in a game sold partly on being made with
  care.
- **B. The studio, plus Nick by name with his role** (for example
  direction and game design; he gives the words). Downside: his name is
  public in every copy.
- **C. B, plus a thank-you list of playtesters.** Most credits have one.
  Downside: each person must agree to be named, and the list needs care
  after every playtest.
- **Or describe your own**, "no such section" included.

**Recommendation:** C, with the list left out until there is a name in it.
All three cost about the same to build: text in a data file.

**Already settled, not reopened here.**
0045 (who checks the Chinese and the label: Nick's wife checks it,
the language row says **简体中文 (机器翻译，母语者审校)**, and the credits
say **中文校对：姝怡** / **Chinese review: Shuyi**, first name only;
the store pages and the credits say which languages are
machine-translated and that the Chinese is checked) and
0043 (question 6) already fixed the in-game labels, and the credits say "Voices generated with AI: Qwen3-TTS, Chatterbox." and "We hope to replace these with a human cast."

## Scope

**In:** credits screen sections built from data; a store-text file; a
line in 0901 and 0943; the "Made by" section if Nick wants one.

**Out (do not do):** the in-game labels in Options (0825, 0826);
publishing anything (0901 and 0943 do that); the wording 0043 and 0045
settled; crediting the bought packs' artists (1756).

Either order with the features: build each section so it shows only when
the build has that thing (a voice manifest with `Generated` clips; a
pack in the build, whoever translated it). If voices, Japanese or Chinese haven't landed, their section is
simply absent.

## Implementation steps

1. Credits screen (`crates/ui/src/screens/credits.rs`,
   `assets/data/credits.ron`): add sections
   - **Made by** (only if Nick wants it): at the top, before Music, with
     what he chose.
   - **Voices** (the section exists): when the voice manifest holds a
     `Recorded` clip, name its actor, each actor once, under the same
     heading. The two AI lines and the tools stay as they are.
   - **Translation:** per language pack, "Machine translation" or the
     translator's credit, from `lang.ron`.
   - **Story and script:** the wording Nick signs off (who directed the
     story; that the script was written with an AI model).
   Put the text of "Made by" and "Story and script" in `credits.ron`, so
   a hired writer's or a playtester's name is added by a data edit.
2. `docs/release/store-disclosure.md`: the paragraph for Steam's "AI
   generated content" survey question (pre-generated: voices,
   translation, script; no live generation), and the matching short
   paragraph for the itch page, each listing only what the release
   actually contains. The Chinese store text says that the translation is
   machine-made and checked by a native reader. Add the Japanese note
   only if the release ships Japanese; if it doesn't yet, add a line to
   0042 or 0719 to add it.
3. 0901 and 0943 already say to use this file. If either is done by now,
   its page needs the text: write the exact paste-in steps for Nick in the PR description.
   The file also lists which of Steam's language boxes (Interface /
   Subtitles / Full Audio) to tick for what ships.
4. Text through `ctx.text` (0233) where it has landed.

## Acceptance criteria

- [ ] With a test manifest holding one `Generated` and one `Recorded` clip, the credits show the AI lines and the actor's name; with `Generated` clips alone the Voices section is what it is today (Harness tests).
- [ ] With a `Machine` pack the credits say so; with `Human("Name")` they show the name (test).
- [ ] With neither voices nor packs, only the new sections (Story and script, and "Made by" if Nick wants it) differ from today's snapshot.
- [ ] Nick's answer on "Made by" is recorded in `docs/design/voices-languages-and-script.md`, and the credits follow it.
- [ ] If 1211 is still open, it names the new rows.
- [ ] `store-disclosure.md` exists and 0901 / 0943 point at it.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: the credits sections.

## Completion notes

