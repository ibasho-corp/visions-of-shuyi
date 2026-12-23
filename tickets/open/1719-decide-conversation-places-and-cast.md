---
id: "1719"
title: "Decide: who is on the place while a conversation plays, and how Chapter 1's story places look and are lit"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1719 — Decide: who is on the place while a conversation plays, and how Chapter 1's story places look and are lit

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). A conversation
is drawn over a darkened top-down place (`docs/design/look-and-feel.md`,
*Places behind conversations*; 0029, 0732 to 0734, 0738).

**The places are mostly empty.** The chapters' and side quests' `.dlg`
files have 32 `@place` lines and only 2 `@opening` lines, both in
Chapter 1. Elsewhere the portraits talk over an empty field, except after
a won battle (the party stands there) and during a battle (the live map).
In `ch01_intro` the two sprites stop where the sparring ended and stand
there for the whole scene, whatever the narration says.

**Chapter 1's two own places don't match its battle.** The battle map
moved to the Rogue Adventure tiles (*Chapter 1's map*). The yard
(`harrowby_yard.map`, the first place a player ever sees) kept flat grass,
an even row of identical bushes, and bare earth with square, stepped
edges. The study (`veyne_study.map`) has an older set too. The yard's fire
and the study's candle (1384) throw no light.

**This reopens things Nick decided. Tell him so plainly:**

- A moving opening plays "Only where the script asks". He found the first
  mockup (3 seconds) twice too long, then settled on 2 seconds of sparring
  and 2.4 of pacing: any acting is short and Confirm skips it.
- In round 3 (2026-10-16) he left the field before a battle empty and kept
  the yard and the study as they were. The new reasons are how many
  scenes now play over an empty place, and a battle map that has since
  changed style.
- He rejects square terrain corners, and motion faked in code on still
  art. A light that changes size must be drawn or stepped with the flame's
  own frames, and shown to him as such.
- The place's light never reaches the faces, name plates or text box (0739).

**Dialogue writing is paused** (0766). This ticket and its builds touch no
line: a cast or a stage direction is a directive, which agents may write.
Decide it before a writer starts, so the format is stable for them.

## Nick input

**Decision** (`ask-nick`), on short loops of real scenes in the picture
look, portraits and text box included. One message, three questions, each
with "or describe your own":

1. **Who is on the place** (shown on `ch01_prebattle`)?
   - A. Nobody, as now. Free; the talk stays two portraits over a field.
   - B. The people in the scene stand there, idling in place. Downside: they
     don't react to what is said. About 300 lines, and one directive a
     scene.
   - C. B, plus stage directions between lines: walk, turn, leave, and a
     drawn emote over a head. In Final Fantasy Tactics the map sprites act
     the story scenes out, and Golden Sun uses emote balloons. Downside: the
     most work for every scene, and it can slow the talk. About 500 lines
     more.
   - D. *(recommended)* B everywhere, C only for a few key scenes. B is
     built and tried on Chapter 1 first; C follows if he likes it.
   Ask with it: do the people stay brighter than the darkened ground, or
   darken with it?
2. **The yard and the study.**
   - A. As they are.
   - B. *(recommended first step)* Keep the tiles; round the earth's edges
     and add grass detail and uneven bushes in the yard. Cheap, but the cut
     to the battle map still changes style.
   - C. Rebuild both in the battle map's tiles (Rogue Adventure's
     `RA_Village` and `RA_Interior` sheets are owned). The scenes and the
     battle look like one game. Downside: about a day of tile work and new
     credits rows. If the mockup of C looks clearly better, say so.
3. **The light of the fire and the candle.**
   - A. None, as now.
   - B. *(recommended)* A still, warm pool on the ground around each.
   - C. The pool steps between two or three sizes with the flame's own
     frames. Livelier; it may read as flicker.
   B and C can only be built after 1458 (light per tile, engine#3286), so
   nothing changes on screen soon.

## Scope

**In:**
- The loops, the rounds, and the answers in `look-and-feel.md`, *Places
  behind conversations* (with the round 3 rules they replace marked as
  replaced).
- The build tickets, `blocked_by` this one: the cast (and, if chosen, the
  stage directions as a second ticket), the two maps, and the light, which
  is also `blocked_by` 1458.
- A line in 0741 and in 1385, if still open, naming what was decided here
  that touches them (*Out*, below).
- The GDD's part 7 (`assets-private/gdd/parts/07-look-sound-and-voice.md`):
  its text and its open question about a glow in the study and yard.

**Out (do not do):**
- Any script line, reworded or new.
- The places of later chapters: they follow the tileset 1726 decides.
- Which place `ch01_prebattle` is set in: 0741, still open. Either order
  works; if it isn't done, ask it in the same session and use its place in
  the loops, and if it is, use what it decided.
- The bell in the yard (1385). It needs a directive that acts at one line
  of a scene, as stage directions do: name it in the build ticket so that
  the two share one form.
- Lamps and fires keeping their own light on battle maps (1722).
- Code, and any change to the maps the game ships.

## Implementation steps

1. Read *Places behind conversations*, 0733, 0734 and 1384 in
   `tickets/done/`, and `assets/dialogue/README.md` on `@place` and
   `@opening`.
2. Render today's scenes with `cargo shuyi frame-png` (`--every`, `--count`,
   `--gif`), then the options on a scratch branch, or by laying the map
   sprites over the frames. Portraits cover the place's lower left and
   right: a cast stands in the middle or above.
3. Mock both places in Rogue Adventure and check first that its sheets hold
   what the scenes need (a house front, a well, a rack; a desk, shelves).
   If something is missing, show what would stand in for it.
4. Emotes: `emote_anger`, `emote_dots`, `emote_excl`, `emote_heart`,
   `emote_quest` in ByteWright's *Parchment* interface pack, and the drawn
   `alert`, `question`, `ellipsis`, `sweat` in its effects pack. Both are
   bought (`assets-private/library/bytewright/`).
5. Ask, iterate, record.
6. Write the build tickets. What they need to know: an opening's acts are
   `Walk` and `Strike` only (`crates/content/src/cinematic/action.rs`); the
   engine's `.dlg` parser already hands a directive it doesn't know to the
   game (`Directive::parse`), so no engine change is expected; the rules
   to write are who is left out when they have fallen, what skipping and
   the log do, and the checks on a cast (the character exists, the tile is
   free). The glyph look and the Playdate show the cast standing still;
   the script preview and the writer's guide follow the format. People on
   a place have no outline and no HP bar (round 3).

## Acceptance criteria

- [ ] `look-and-feel.md` says who is on a place during a talk, what they
      may do and how bright they are, how the yard and the study look, and
      what light their flames give.
- [ ] The build tickets are filed (or the notes say why none is needed), the
      light's `blocked_by` 1458.
- [ ] No `.dlg` file changed, and no picture is committed (ADR-0146).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (design documents and tickets).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
