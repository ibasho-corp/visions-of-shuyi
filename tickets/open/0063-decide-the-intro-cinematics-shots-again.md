---
id: "0063"
title: "Decide: rework the intro cinematic's shots (opening narration, faces, the 4x shot, the ending)"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0063 — Decide: rework the intro cinematic's shots

## Context

Chapter 1 playtest round 3 (0804, 2026-10-16). The small fixes Nick asked
for are **0843**. Beyond them, he wrote this about the intro cinematic as
a whole:

> "some parts of the intro still don't make sense... we start with
> narration and the narration ends with "somewhere... chops wood" and it's
> supposed to be exciting? and then the portraits fly by, it's so
> disjointed. The whole cinematography feels a bit off here. Also when it
> zooms on the lead and the archer(?) then it looks like a romantic moment
> in the middle of a battle it's very odd. And the narration at the
> beginning is thinking you read slow asf. Probably it should use the
> cutscene tech we made a few tickets ago -- for showing a dimmed
> background and animations outside of battle...? Also the music closes
> with a swell crescendo thing and everybody is just chilling totally
> stationary it's very anti-climactic. Anyway. We can park this work til
> after engine carve and playdate since it's not integral to ch1 but it
> definitely feels way off so I expect some parked tickets for it."

Today's storyboard (`assets-private/content/cinematics/title.ron`, 12
shots; `docs/design/title-screen.md`, *Intro cinematic*) is the table
below. The sizes are what the PC draws. Since 0267 it draws a map shot at **2×
or 4× only**: the file's 3× shots come out at 4× (`console_zoom`,
`crates/ui/src/cinematic.rs`). The Playdate draws them at half, 1× or 2×.
So the shot Nick calls zoomed in, at 1:31.25, is now the same size as the
map shots around it.

Amended 2026-12-22 (full audit): the storyboard's times and sizes, three
measured problems, the options of questions 3 and 4, a build note on
question 1, the overworld question from 1010 (now question 5), and the build
ticket's scope
([report](../../docs/research/2026-12-22-full-audit.md)).

This is the one round about the storyboard: 1010 (the overworld shot) used
to ask Nick about the same shots, and now builds what question 5 settles.

Nick's remarks are about the version of October; the times have moved a
little since (0843).

| # | Start | Shot | Nick's remark |
| - | ----- | ---- | ------------- |
| 1 | 0:00 | Pan across the party at its starting places, 4× | |
| 2 | 0:15 | `ch01_intro`'s 3 captions, about 5 s each | ends on chopping wood, not exciting; reads too slow |
| 3 | 0:30.75 | Six faces slide past | "portraits fly by, it's so disjointed" |
| 4 | 0:48.5 | The first line of `ch01_prebattle`, spoken by Maud, 7.5 s | |
| 5 | 0:56 | Turn 1, 4× | |
| 6 | 1:09.95 | Combat: brigand vs lead | |
| 7 | 1:14.5 | Turn 2, 4× | |
| 8 | 1:28.2 | Combat: Tamsin vs brigand | |
| 9 | 1:31.25 | Aske crosses the footbridge, **4×**, near Tamsin | "looks like a romantic moment" (he read it as the lead and the archer) |
| 10 | 1:35.5 | Turn 3, 4× | |
| 11 | 1:44.5 | The whole field, 2× | the song swells and "everybody is just chilling totally stationary" |
| 12 | 1:55.8 | Logo, on the last chord | |

Three problems measured in what plays today:

- **Shot 4's faces talk over black, though the game shows a place.**
  `TalkBox::draw` (`crates/ui/src/cinematic/talk.rs`) builds its view
  without the scene's `@place`, so the darkened battle map the game puts
  behind this line is missing. (Shot 2's three captions come before their
  scene's first `@place`, so they are on black in the game too.)
- **Shot 11 is a small picture in a black frame.** The map is 24×16
  tiles, so at 2× it is 768×512 pixels of the 1280×720 screen: 43% of the
  picture, at the song's biggest moment. It has been so since the screen
  went 16:9 (0267).
- **The climax stands still.** In shot 11 two units take one short walk
  each; the last ends at about 1:48.4 and the logo comes at 1:55.8, so for
  about 7.4 seconds nobody goes anywhere.

"The cutscene tech" is 0732–0734: a place drawn darkened behind talk,
with a short moving opening (actors walking on the place).

The Playdate has its own version of the cinematic (1044, done), played from
the same file.

Not needed for the Act 1 playtest (1064) unless Nick says so.

## Nick input

**Decision**, with the `ask-nick` skill and real frames or short recorded
mockups of each option (an Artifact page that plays them). Options draw on
real games' openings; check each reference before showing it, and say
honestly when unsure.

## Questions

1. **The opening (0:15).** Options, for example:
   - A. Cut the captions; open on the yard at dawn with the sparring
     opening (0734's tech), then go straight to the battle.
   - B. Keep narration but write new lines for the intro (a hook, not the
     chapter's quiet opening), and show them faster. Say what it costs: the
     lines wait for the hired writer (0766), and it changes a decided rule,
     that the snippets are the Chapter 1 script itself (`title-screen.md`,
     *The cinematic's look*).
   - C. Captions over moving places (the yard, Veyne Hall, the toll-fort)
     instead of black.
   - D. Describe your own.
   Sub-question: how fast should captions go (seconds per caption)?

   *Build note, not a question:* whatever he picks, a talk shot that stays
   draws its scene's place behind it, as the game does (`look-and-feel.md`:
   the talk shots follow the places' rules). Tell him so. It goes in the
   build ticket, about 40 lines: `cinematic/talk.rs` hands the skin the
   place and its map scene, which for `@place battle` is the chapter's
   battle map. 0741 and 1719 may change which place that is; the shot
   follows the script.
2. **The faces (0:30.75).** For example:
   - A. Drop the slide; introduce each character in action on the map
     (a short shot of each doing their thing).
   - B. Each face over its own place, one at a time, with a name.
   - C. Keep the slide but slower, and only the four leads.
   - D. Describe your own.
3. **The 4× shot of Aske and Tamsin (1:31.25).** For example: A. a wider
   shot (2×, half the size, so twice as much of the map each way) with
   the enemy in it; B. replace it with another fight; C. keep 4× but on a
   unit acting alone; D. your own. Offer no size between 2× and 4×: the
   PC doesn't draw one.
4. **The ending (1:44.5 to the logo).** The song builds to its biggest
   moment there. For example:
   - A. The party charges the bridges on the swell.
   - B. Harl steps out of the fort on the swell, then the logo.
   - C. A last combat scene on the swell.
   - D. A picture that fills the wide screen: 4×, panning across
     the field to the fort on the swell, with units charging until the last
     chord. Downside: the whole field is never seen at once.
   - E. Your own.

   D goes with A or B too. Tell him that at 2× this map can't fill the
   16:9 screen, that 4× does, and that the PC draws no size between. One
   shot keeps one size (`title-screen.md`, *The cinematic's look*).
5. **The overworld shot: where does it go, and what does it replace?** Nick
   asked for one in the first plan of the cinematic (0036), and the world map
   exists now (1007). The twelve shots fill the song, so something has to
   give. Show it with the answers to 1–4 in place, and say for each what is
   lost. For example:
   - A. It replaces the first shot (0:00–0:15, the pan over the party), which
     the menu hides on launch anyway.
   - B. It takes the second half of the faces shot (if question 2 keeps it).
   - C. It replaces the whole-field shot before the logo (if question 4
     keeps it).
   - D. No overworld shot: 1010 then closes.
   - E. Describe your own.
6. **The Playdate:** do the answers, the overworld shot included, apply to
   its cinematic too (1044)?

At most three questions a message: 1–3 first, then 4–6, which depend on them.

The map shots should also show Chapter 1's drifting leaves and cloud
shadows once 1370 has added them to the battle: say so in the build ticket
(either order; whichever comes second checks it). The store trailer (0942)
may cut from this footage.

Then write the build ticket(s) the answers need (0843's file is the
model), blocked by this one. If Nick wants them before the Act 1 playtest,
they say `blocks: ["1064"]` in their own files; never edit 1064's list. They
change `assets-private/content/cinematics/title.ron`, so they go through the
`content-change` skill. 1010 already waits for this ticket and builds the
overworld shot; if the answers rebuild the whole storyboard, the build ticket
takes 1010's new shot kind (`WorldMapPan`) and 1010 closes into it. The build
ticket that rewrites the shots also has in its scope:

- the shots' `zoom` in the sizes the PC draws, 2 or 4, with the
  Playdate's as half of it (1 or 2, what it draws today);
- `SHOTS_WIDTH_PX` and the scaling rule in `console_zoom` deleted, with
  their test (`a_map_shot_zooms_half_as_much_on_the_playdate`) rewritten
  to the halving. 1522 kept the old numbers only because the Playdate's
  sizes came from them;
- the `zoom` row of `assets/cinematics/README.md`, the loader's check of
  it, and the line about the map shots in `docs/design/playdate.md`.

## Scope

**In:** the questions above; recording the answers in
`docs/design/title-screen.md` (*Storyboard*, and the snippets' notes, which
still give shot 4 to the wrong speaker; the overworld shot's place and what
it replaces, or that there is none); in the same file, the sizes
as drawn: the zoom line under *The cinematic's look* (it says 2×, 3× or
4×; on the PC it is 2× or 4×), the 3× in both storyboard tables and in the
*first shot* note under the first one, and the line *No overworld shot for
now*, which still says 1010 asks Nick where it goes;
writing the build tickets.

**Out (do not do):** building any of it; new script lines (0766).

## Acceptance criteria

- [ ] Nick answered questions 1–6; his words are in `title-screen.md`.
- [ ] `title-screen.md` says where the overworld shot goes, when it starts and
      what it replaces (or that there is none), and 1010 matches it.
- [ ] `title-screen.md` gives no map shot a size of 3× but in quotes and
      history.
- [ ] The build ticket names the place behind the talk shots, and an
      ending with no black frame around the map unless Nick chose one.
- [ ] The build ticket(s) exist, with `blocked_by` set and the sizes'
      cleanup above in one of them; `cargo xtask ticket-lint` passes.

## Tests required

- None (decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
