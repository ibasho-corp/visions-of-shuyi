---
id: "0742"
title: "Try other music for three Chapter 1 scenes, and pick a light track for banter and a warm one for friends at rest"
type: content
milestone: M6 Story & dialogue
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: decision
completed:
---

# 0742 — Try other music for three Chapter 1 scenes, and pick a light track for banter and a warm one for friends at rest

## Context

`docs/design/audio.md`, *Chapter 1's cues*: four scene tracks were
the agent's picks (0803) that Nick wanted to hear with the scenes'
backgrounds. Chapter 1 playtest round 3 (0804, 2026-10-16), with the
places in (0732–0734):

| Scene | Track now | Nick |
| ----- | --------- | ---- |
| The letter (`ch01_intro`, the yard at dawn) | `village_home`, "Squirrel Village" (SoManyWhales) | "we can experiment some more. the music is ok but not perfect." |
| The Red Company (`ch01_prebattle`) | `dungeon_tense`, "Dark Forest Theme" (cynicmusic) | "we can experiment more, it's ok." |
| After the fight (`ch01_victory`) | `scene_sad`, "Peractorum" (César da Rocha) | "we can experiment" |
| Veyne Hall (`ch01_tbc`) | `talk_antagonist`, "Classical Murder" (Alexandr Zhelanov) | "Fits" (approved, recorded in `audio.md` by 0804's round 3 PR) |

The script has been rewritten since (0737, done), so the tracks are heard
against the new scenes. The hired writer may reword them later (0766): a
changed mood is then a new ticket, not a reason to wait.

**Each scene now has an ambience bed under its music** (1335): the letter
`dawn_fire`, the Red Company `river_leaves`, after the fight `crows_river`
(`assets-private/content/data/ambience.ron`).

The rules from 0020 apply (`audio.md`): free music under CC0, CC-BY 4.0
or CC-BY 3.0 (ADR-0013, ADR-0027), credited in `THIRD_PARTY_ASSETS.md`,
nothing that costs money.

**Since 0160** the game's battles, maps, chapters, scripts and data are
in the private repository's `content/` (`assets-private/content/`,
ADR-0117): this ticket's changes to them go through the
`content-change` skill, a private branch and pull request, and its pin
file in this ticket's PR (`cargo xtask assets-pin --add`).

**The moods with no track.** `audio.md`, *Open sub-questions*, still lists
"Banter conversation mood: nothing picked", so banter plays `talk_calm`.
Counted in the ten scripts (`assets-private/content/dialogue/*.dlg`,
2026-12-22), there are 57 `@music` cues:

| Cue | Times |
| --- | ----- |
| `talk_calm` | 16 |
| `scene_sad` | 13 |
| `dungeon_tense` | 10 |
| `talk_antagonist` | 10 |
| `scene_tragic` | 4 |
| four others, `village_home` and `side_quest` among them | 1 each |

So four tracks cover 49 of the 57, and the warm cues (`village_home`,
`side_quest`) make 2. Each of Chapters 1 to 7 also closes on
`talk_antagonist`. Nick approved that for Chapter 1 ("Fits"); nobody asked
him whether it should be every chapter's closing track.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the banter and warm
tracks, the closing track, and the scenes heard over their ambience beds. It
is ready.

## Nick input

**Decision.** A listening page (Artifact) per scene: 3–4 candidates each,
the current track among them, each with author, licence and a line on why
it fits. The page plays each track over its scene's bed, with one volume
slider for the music and one for the bed, starting at the game's levels
(`docs/design/options.md`, *Volumes*; `docs/design/audio.md`, *Ambience*). Best is a short
recording of the scene playing with each track. Nick picks, or asks for
another round. Ask it in the same sitting as 1385 (the bell in the letter's
yard).

On the same page, after the three scenes, one question in two parts, with
the count above in plain words:

1. **Two moods with no track of their own.** Which track plays for
   **banter** (the cast teasing each other), and which for **friends at
   rest** (warm, unhurried)? 3–4 candidates each, `talk_calm` among them as
   "keep it as it is", or describe your own. Recommendation: one new track
   for each, so that a light or warm scene doesn't sound like an everyday
   one. Fire Emblem scores its conversations by mood the same way. Cost:
   small, two tracks to import.
2. **The closing track.** Chapters 1 to 7 all end on the same track: a
   signature to keep (the player learns what it means), or should some
   chapters end on another (more variety, a weaker signature)?
   Recommendation: keep it.

## Scope

**In:** finding candidates (the game's existing cues first:
`talk_calm`, `village`, `side_quest`, `scene_tragic`, `graveyard_desert`;
then new free tracks), the listening page, adding picked tracks
(`music/`, the cue table, credits), changing the `@music` lines of the
three scenes in `assets-private/content/dialogue/ch01.dlg`. For banter and
friends at rest, the tracks Nick liked that have no place yet come first
(`audio.md`): Market Day, Town Theme, Town Theme 3 and Minstrel Guild (a
tavern).

**Out (do not do):**
- The battle's music (Nick's pick, `battle_bright`); Veyne Hall's track.
- Giving later chapters' scenes other music, the two new moods included:
  it waits for the human writer (0766), since the scenes may change.
- Any script line. This ticket only ever touches `@music` lines (dialogue
  writing is paused, AGENTS.md rule 3).
- The cues kept for Chapters 7 and 8 (0071).

## Implementation steps

1. List candidates per scene and per mood with licences.
2. Build the listening page, each scene's candidates over its bed; ask Nick,
   with 1385's question.
3. Add the picked tracks and credits; change the three scenes' `@music`
   lines; record the picks in `audio.md`.
4. Give each mood he picked a new track for a cue (`talk_banter`,
   `talk_warm`) and a row in `audio.md`'s *Music cues*; drop banter from
   *Open sub-questions*; record his answer on the closing track with his
   words.
5. File one ticket (`write-ticket`), `blocked_by: ["0766"]`: go through the
   scenes of every chapter once the writer's scripts are in, use the two
   new cues where they fit, avoid the same mood twice in a row within a
   chapter, and follow his answer on the closing track. Only `@music`
   lines.

## Acceptance criteria

- [ ] Nick picked a track for each of the three scenes (or kept one).
- [ ] New tracks are credited in `THIRD_PARTY_ASSETS.md` with allowed
      licences; `cargo deny` / the asset checks pass.
- [ ] `audio.md` records the picks as Nick's, with a track (or "keep
      `talk_calm`") for banter and for friends at rest, and his answer on
      the closing track.
- [ ] The diff of the scripts changes only `@music` lines, only in
      Chapter 1's three scenes.
- [ ] The later chapters' ticket exists and waits for 0766.
- [ ] Part 7 of the game design document says what was decided
      (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Content validation: every `@music` cue resolves to a track.

## Completion notes

*(Filled in by the session that completes the ticket.)*
