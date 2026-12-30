---
id: "1681"
title: "Chapters 2 and 4: bosses use their signature moves, and one track is as loud as the rest"
type: bug
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1627"]
blocks: ["1444"]
nick_input: none
completed:
---

# 1681 — Chapters 2 and 4: bosses use their signature moves, and one track is as loud as the rest

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code and data and by measuring the music. Nothing was played. Two places
where Act 1's built battles don't do what the design says:

1. **Two bosses never use the move that defines them.** The AI
   (`crates/core/src/ai.rs`) scores attacks by expected damage.
   - Chapter 2's boss should show the player his axe's own art, Pack Hunt
     (`combat-arts.md`, *Special weapons*). His class active Heavy Blow
     costs the same 3 durability and gives might +5. From his opening
     formation Pack Hunt gives at most +4, so Heavy Blow wins, and it also
     wins ties by id.
   - Chapter 4's boss has Riposte, a stance that strikes first when he is
     attacked. The score gives a stance's *reaction* nothing, so Riposte is
     always a plain attack minus its durability cost.
2. **Chapter 2's music.** `music/determined_pursuit_loop.ogg` (cue
   `battle_desperate`) measures -12.8 LUFS. The other 35 tracks measured sit
   at -20, the target in `assets-src/audio/import.py`. It has no row in that
   script's `MUSIC` list, so it was never leveled, and `--check` only
   prints numbers.

## Nick input

`None.` The design is decided. The new AI weights are the agent's starting
rules: they go in the Completion notes under
`### For the Act 1 playtest (1064)`.

## Scope

**In:** the two fixes, their tests, the bands of the changed battles, the
wins recorded again once, and the docs lines in step 6.

It waits for 1627 because both change the AI's score: the bands and the
recorded wins are then done once, on the final score.

**Out (do not do):**
- Numbers of any weapon, art, active or spell: the player's copy of the axe
  stays as it is (0332 leaves them out too).
- Chapter 4's boss's Deadly Blow, and crits in the AI's score. His weapon
  has no crit and he has Dex 13, so doubling adds at most 6 points of crit
  chance. By hand that is worth less than its 5 durability, except where two
  strikes nearly kill anyway, so scoring crits wouldn't make him use it.
  Changing its numbers is a question for 1697: say so in the Completion
  notes.
- Chapter 3's boss's spells. The comment above `greywater_prior` in the
  private `characters.ron` says he has Fire and Frost from his class; at class
  level 1 he has only Fire. Which he should have is not decided: 1697 asks how
  bosses fight.
- Tuning a battle back into its band (1444).
- How bosses should fight beyond this (1697).
- The levels of the in-house sounds. A heal plays about 7.5 dB louder than
  a sword hit at the same cue volume; Nick chose them by ear, so write that
  as a question for 1064.
- 1348 (tracks from their sources): either order. If it is done first, level
  this track the way it levels the others.

## Implementation steps

Expected size: about 60 production lines in `core`, 40 in `import.py`,
250 of tests, plus data and recordings.

1. **The AI's score.** Write the failing tests first. Add weights to
   `AiWeights`, `STARTING` and both copies of `ai.ron` (public and private).
   Both are *tunable*:
   - `signature: 30`: added for a unit with `Role::Boss` when it attacks
     with an art from its weapon's own `arts` list. It acts as a small margin:
     30 is 3 expected damage, far under a likely kill (300).
   - `reaction: 3`: a stance with a `StanceReaction` counts as this many
     more points of Def, times the existing `stance` weight, under the same
     two conditions as today (in the danger zone, not already on the unit).
     Riposte is then worth 30 minus its cost of 20.
   Both go in `Planner::utility` or beside it, which runs only for
   `Arm::extras`.
2. **Ordinary enemies must not change.** They never reach `extras`
   (`Unit::may_use_arts`). Prove it with the test below. Combat green units
   do use arts, so their choices may move: say so in the PR.
3. **Content** (both `ai.ron` files; the private one by the `content-change`
   skill: a private pull request and its pin file).
4. **Music.** Add the download with its SHA-256 (the source is in
   `THIRD_PARTY_ASSETS.md`) and a `MUSIC` row, then run `import.py` for that
   file only. Make `--check` exit non-zero for a music file more than 1 dB
   from -20 LUFS, unless the peak ceiling (-1 dBTP) held it back, and for a
   file in `music/` with no row. The 13 `win_jingle_*` names are built by an
   f-string: write them out as plain rows, so that a test can find them.
5. **Bands.** Run `cargo xtask playtest` before and after for every battle
   with a boss. Report a battle that leaves its band in the PR for 1444;
   don't tune it here. Record the wins again once, at the end:
   `cargo xtask bot-wins ch02` also records the battles after it.
6. **Docs.** `ai.rs`'s module docs and both `ai.ron` headers. In
   `combat-arts.md`, the rules of how the boss and green AI choose: add the
   two weights, and correct "It doesn't yet value what the forecast's
   numbers don't show" (0511 built that). GDD part 3, *Bosses and
   green units*: the signature moves and the striking-first stance.

## Acceptance criteria

- [ ] From Chapter 2's opening formation, with a player unit on the tile
      south of the boss that isn't Armored and that he can't kill, he uses
      `pack_hunt`. (Against an Armored one, Armor Cleave may rightly win.)
- [ ] Chapter 4's boss picks Riposte against a unit that can't counter, that
      he can't kill and doesn't strike twice, on a tile another player unit
      can attack.
- [ ] `python assets-src/audio/import.py --check` passes; it fails with the
      old track, and with a music file that has no row.
- [ ] The GDD part and `combat-arts.md` match the code, and the private pull
      request is linked.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/core/src/ai/tests.rs`): each weight's score by hand; the
  signature bonus only for a boss; a kill still beats it.
- Content (skipped without the private content, as in
  `crates/content/tests/it/arts.rs`):
  - the two staged bosses above;
  - in every built battle's opening, each ordinary enemy's command is the
    same with the new weights at 0 and at their values.
- Content: every music file named in `audio.ron` has a row in `import.py`
  (a text search; no ffmpeg).
- Integration: the winning playthroughs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
