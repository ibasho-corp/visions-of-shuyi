---
id: "1480"
title: "Decided: the picture look is the game's look, the glyph look an option, the Playdate a hoped-for target"
type: design-decision
milestone: Design decisions
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: decision
completed: 2026-12-12
---

# 1480 — Decided: the picture look is the game's look

## Context

The game began as a glyph game, and `AGENTS.md`, the top-level
`README.md` and two lines of the `ask-nick` skill still pitch it that way
("ASCII-art tactical RPG … drawn with coloured glyphs like Dwarf Fortress
/ Rogue"). The game itself moved on long ago: the battle map is drawn with
bought tiles and walking map sprites (0038, 0039), the fight with bought
combat pictures (0021, 0413), the windows with bought kits (1379), and
Options opens on *Map look: Pictures*. The glyph look stayed as an option
(0039, 0824) and as what a build without the bought files shows
(ADR-0038). On 2026-11-23 Nick said glyph-look mockups aren't needed for
now.

On 2026-12-12, reviewing a game design document (a local Word file,
never committed), Nick made it a rule:

> "ascii feel is mostly deprioritzed in favor of a more approachable
> traditional GBA inspired 2D sprite feel"

> "playdate is a hopeful target but should not make up a huge portion of
> the GDD"

The decision is already made; this ticket records it in
`docs/design/look-and-feel.md` and makes the docs that describe the game
match it. No game code changes.

## Nick input

**Decision**, already given on 2026-12-12 (the two quotes above). Nothing
more to ask.

## Scope

**In:**
- `docs/design/look-and-feel.md`: a dated entry with Nick's words verbatim
  and the rules that follow from them; the glyph-look rules marked as the
  option's rules, not removed.
- `docs/design/README.md`: the index row.
- `AGENTS.md`: the opening line.
- Other text that pitches the game today (the top-level `README.md`, the
  `ask-nick` skill's two ASCII lines, the `ascii-art` skill's mockup
  section): reword to the picture look. Where such a text gives the
  Playdate equal billing, call it a hoped-for target.

**Out (do not do):**
- Game code, data, the Options rows or their defaults.
- Hard rule 8 in `AGENTS.md` ("Graphics are a skin", ADR-0038): it still
  holds.
- `docs/design/playdate.md`'s rules and the Playdate tickets: they stay.
- History: done tickets, ADRs, the dated lines of `docs/ROADMAP.md`'s
  milestone table, and earlier entries of the design docs.
- Renaming the `ascii-art` skill (its name is linked from many tickets
  and loaders).

## Implementation steps

1. `docs/design/look-and-feel.md`: add the ticket to the header's
   `Source:` list; add `### Which look the game is` as the first section
   under `## Rules`, with the date, Nick's two quotes and the rules: the
   picture look is the game's look and how it is described; the glyph
   look is an option (Options' `Map look` and `Window look` rows, and a
   build without the bought files); the sections on the glyph look are
   that option's rules; new design work and mockups use the picture look;
   the Playdate is a hoped-for target with a short part of a whole-game
   design document. Mark `### Units on the map (the glyph look)` as the
   option's.
2. `docs/design/README.md`: a row for the decision.
3. `AGENTS.md`: reword the opening to a 2D pixel-art tactical RPG in the
   style of the Game Boy Advance's tactics games, with the glyph look as
   an option.
4. `README.md`: the tagline, the *Two looks* bullet, and the Playdate
   section's opening.
5. `.claude/skills/ask-nick/SKILL.md` (lines on "ASCII clarity" and
   "ASCII mockups") and `.claude/skills/ascii-art/SKILL.md` (*Mockups for
   Nick*): mockups use the picture look. Run `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [x] `look-and-feel.md` has the 2026-12-12 entry with both quotes
      verbatim and the derived rules; no glyph-look rule is removed.
- [x] `docs/design/README.md` has its row.
- [x] `AGENTS.md`'s opening describes the picture look first and the
      glyph look as an option; hard rule 8 is unchanged.
- [x] `grep -rn -i "ascii-art tactical\|roguelike's glyphs\|ASCII clarity\|ASCII mockups" AGENTS.md README.md .claude/skills`
      finds nothing.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None: documentation only. The gates' ticket lint, typos and mentions
  checks cover the changed files.

## Completion notes

- `docs/design/look-and-feel.md`: *Which look the game is* is the first
  section under *Rules*, with the date, Nick's two quotes verbatim and the
  rules: the picture look is the game's look and pitch; the glyph look is
  the `Map look` / `Window look` option (both default to Pictures, checked
  in `crates/ui/src/settings.rs`) and what a build without the bought
  files shows; the glyph rules stay as the option's rules (a note under
  *Units on the map (the glyph look)*); new design work and mockups use
  the picture look; the Playdate is a hoped-for target with a short part
  of a whole-game design document. The header's `Source:` names 1480.
- `docs/design/README.md`: the index row.
- `AGENTS.md`: the opening now describes a 2D pixel-art tactical RPG in
  the GBA tactics games' sprite style, the glyph look as an option, and
  the Playdate as hoped for. Hard rule 8 is unchanged.
- `README.md`: the tagline, the look bullet (was *Two looks*), and the
  Playdate section, now *Hoped for: the Playdate version*.
- Skills: `ask-nick` no longer asks for "ASCII clarity" or "ASCII
  mockups"; `ascii-art`'s *Mockups for Nick* says mockups show the picture
  look. `scripts/sync-agent-skills.ps1 -Check` passes (the loaders only
  point at the shared files).
- Left as they are: `docs/ROADMAP.md` (no current-pitch glyph text; its
  M1 row and dated lines are history, and its Act 1 critical path still
  names the Playdate, a plan this decision does not change),
  `docs/design/playdate.md`, the Playdate tickets, done tickets, ADRs, and
  the `ascii-art` skill's name. The writer's mirror start page
  (`tools/story-mirror/README.md`) never described the look.
- The private assets checkout wasn't needed: no build reads these files.

Nothing for the playtest: documentation only, no game code or data
changed.
