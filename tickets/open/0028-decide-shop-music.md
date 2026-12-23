---
id: "0028"
title: "Decide: the music of Preparations, and the shop music"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0028 — Decide: the music of Preparations, and the shop music

## Context

Ticket 0020 picked the game's music ([`docs/design/audio.md`](../../docs/design/audio.md)),
but left some places and moments without a cue: "capital city, world map,
camp, shops, victory and defeat stings, game over, level up. Nick hasn't been
asked about these." (open sub-questions). Nick asked (2026-09-29) for each of
these moments to get its own ticket. Level up is not one of them: Nick is
handling the level-up and EXP sounds himself.

This ticket picks **the shop music**, cue id `shop`. It plays when an
on-map shop is open: an Armoury, Vendor or Blacksmith tile's screen (0409's
`ShopScreen`). Town shops on the world map are already decided: the town's
own cue plays on while its shops are open (`audio.md`, built by 1007), and
a town with no cue of its own keeps the map's track. No Act 1 map has an
on-map shop today. Amended 2026-12-22 (full audit): town shops are out, the
Preparations shop tab is a question, and so is the music of Preparations
([report](../../docs/research/2026-12-22-full-audit.md)).

Loops.

It also asks about **the music of Preparations** (0408), which nobody has
asked Nick. Today `FlowScreen::restart` (`crates/ui/src/flow.rs`) starts the
battle's theme and only then opens Preparations, so the theme plays while the
player trades, shops and places units, and runs on unbroken into turn 1.
That is 13 of the 14 battles (all but `ch01`). The tracks are about 1.3 to
4.5 minutes long, so after a long preparation the theme has looped before the
first unit moves, and nothing marks the start of the fight.

Neither is needed for Chapter 1. The Preparations question is the more
wanted one, since every battle from Chapter 2 on opens that way: ask it
first, and don't leave it until the shop's track is needed.

The rules from 0020 still apply:

- Recorded music by other composers, under CC0, CC-BY 4.0 or CC-BY 3.0
  (audio.md rule 1, ADR-0013, ADR-0027). Nothing that costs money, nothing
  copyleft or non-commercial.
- Avoid composers who register their tracks with YouTube Content ID (0020
  left out Scott Buckley, Alexander Nakarada and Vindsvept for this reason;
  see 0904).
- Prefer looping and no-vocal versions (rule 9); every track is credited
  (rule 3).
- Music comes in tiers (rule 4): nothing from the epic tier here unless Nick
  says so.

## Nick input

**Decision.** Nick listens to 4–6 candidate tracks for each place on one
listening page and picks, or asks for another round.

## Questions

1. **What plays during Preparations?** Example: you open Preparations for
   Chapter 3, spend five minutes on weapons and places, and press *Fight!*
   - **A. One planning track** for every Preparations, then the battle's
     theme from its beginning at turn 1. XCOM 2 has music of its own for
     picking the squad. The fight gets a real start; the same track is
     heard before every battle, so it must wear well.
   - **B. No music, only the place's sound bed**, then the theme. The
     strongest contrast and no track to find; but most places have no bed
     yet, so many would be silent.
   - **C. The music of the scene before** carries on. No track to find;
     after a sad scene you shop to sad music, and a skirmish has no scene,
     so the world map's track would carry on.
   - **D. As now:** the battle's theme from the first menu.
   - Or describe your own.

   **Recommendation:** A. Cost: small for each (A also one track to
   import).

   And **Retry**, which goes back to Preparations: does the planning track
   play again (recommended: the same rule everywhere), or does the battle's
   theme play at once, since you have already planned?
2. **Which track** plays for `shop`? Options: the candidates on the
   page (each with composer, licence and a one-line description), **reuse a
   cue we already have** (name the closest ones from audio.md's table),
   **no music here**, or **describe your own** (then do another round).
3. **One track or several?** For on-map shops only: one track for all of
   them, or different ones for the armoury and the vendor?
4. **Does the Preparations shop tab play it**, or keep what question 1
   chose for Preparations (recommended: the tab is one press away from the
   others)?

Ask question 1 in a message of its own, then 2 to 4 together.

## Scope

**In:**
- Find candidates (OpenGameArt, freesound, itch.io free assets, and the
  libraries vetted in 0020). Check each licence on its source page.
- First candidates: the tracks 0026 kept "in our backpocket for other music
  selection tickets", listed with their sources and licenses in `audio.md`
  (*The capital city*): Medieval: Market Day (RandomMind), Town Theme
  (Wolfgang_), Town Theme 3 (LarsG) and Minstrel Guild (Kevin MacLeod).
  For more, Kevin MacLeod's catalogue (incompetech, CC-BY 4.0) landed in
  0026 after three rounds of OpenGameArt tracks didn't. Offer the first three for Preparations
  too, with The Enemy Marches (Peter Eastman; kept from 0025).
- A listening page (an Artifact, like 0020's) with players for every
  candidate and the questions above. For Preparations, play each option
  as the player would hear it: a minute of planning, then turn 1. Use the
  `ask-nick` skill.
- Record the answers in `docs/design/audio.md`: a row for each in *Music
  cues* (cue, when it plays, track, composer, source, licence, version to
  import), the rule for Preparations and Retry in plain words, Nick's words
  in the appendix, and remove shops from *Open sub-questions*.
- File the Preparations build ticket, unless he picks D.

**Out (do not do):**
- Importing or playing the files. Ticket 0473 does that for the shop
  (import with `assets-src/audio/import.py`, then `assets/audio/audio.ron`,
  `THIRD_PARTY_ASSETS.md` and the credits), the new build ticket for
  Preparations.
- Level-up or EXP sounds (Nick's own work).
- Other moments: each has its own ticket (0022–0028).

## Implementation steps

1. Read `docs/design/audio.md` and 0020's appendix for the tone Nick liked.
2. Shortlist 4–6 tracks for each place that fit it and the licence rules. Note
   version (loop / no vocal) and length.
3. Build the listening page and run the questions with `ask-nick`,
   Preparations first.
4. Record the answers in `audio.md` as above. A cue with no file yet goes in
   `RESERVED` in the tests of `crates/content/src/audio.rs`, or
   `every_design_cue_is_in_the_manifest` fails.
5. File the Preparations build ticket (`write-ticket`), about 15 to 25
   production lines in `crates/ui/src/flow.rs`. For option A:
   - `restart` asks for the planning cue when `fight.def.preparations`
     is set, instead of calling `play_battle_music`;
   - the battle's theme (its cue or a pick from its pool) starts where
     *Fight!* starts the battle (`prepared`, then `fight`), and its cue
     still reaches `BattleScreen::with_music`, which shops and rewinds
     read;
   - a battle without Preparations, and a resumed one, keep today's path;
   - tests: the music asked for on entering Preparations, on starting the
     battle, on Retry, and in a battle without Preparations.

## Acceptance criteria

- [ ] `audio.md` has a `shop` row with a source URL and a licence that
      ADR-0013/0027 allow, or a recorded "no music here" / "reuse `<cue>`".
- [ ] `audio.md` says whether the Preparations shop tab plays it, and
      ticket 0473 matches the answer.
- [ ] `audio.md` says what plays during Preparations, at turn 1 and on
      Retry, and the build ticket exists (unless he keeps it as now).
- [ ] Shops are gone from audio.md's *Open sub-questions*.
- [ ] Part 7 of the game design document says what was decided
      (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] Nick's words are quoted in audio.md's appendix.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (design decision; docs only).

## Completion notes

*(Filled in by the session that completes the ticket.)*
