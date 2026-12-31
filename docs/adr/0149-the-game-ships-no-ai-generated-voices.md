# ADR-0149: The game ships no AI-generated voices; clip playback stays for recordings

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 1770, 1771, 0043, 0238, 0722, 0476, 0929, 0757, 1640
- **Amends:** ADR-0046 (its exception to ADR-0032 rule 2, and rules 7 to 9,
  end) and ADR-0032 rule 2 (no exception is left). ADR-0107, ADR-0109 and
  ADR-0113 are no longer used for the game.

## Context

ADR-0046 let the game ship AI-generated voices until a cast replaced them.
Chapter 1's lines and the guide's had clips, and three packaging checks
refused a build with the bought art that lacked them (ticket 0929). On
2026-12-30 Nick cut the AI voices from every build and language
(`docs/design/voices-languages-and-script.md`, *Voices*). Voices recorded by
people may still come.

A line with no clip has always been silent text (ADR-0046 rule 4), so the
playback needs no clip to work.

## Decision

1. **No build ships an AI-generated voice clip**, in any edition, target or
   language. No clip whose manifest entry is `made_by: Generated(..)` goes in
   the private repository's `voice/`.
2. **The playback stays**: clips by line id, the folder, the manifest,
   `Ctx::play_voice`, the preloading, the music's dip (ADR-0046 rules 1 to 6
   and 10). Recorded clips go in the same folder.
3. **The interface follows the clips.** What a player sees about voices shows
   only while `Ctx::has_voices()`: Options' three voice rows today. New Game
   asks nothing about voices.
4. **`voice/` is optional everywhere.** The `private-assets` action, the
   release check and the demo's check copy and check a `voice/` that is there,
   and pass without one. Each clip that ships still needs its lines in
   `shuyi.ron`'s disclosure lists, so a clip left in a working folder refuses
   the export (`SH3012`).
5. **The voice tool and the reference clips stay as development files**
   (`cargo xtask voice`, `tools/voice/lab.py`, `assets-src/audio/voice-refs/`).
   They ship in nothing. Deleting them is a ticket of its own.
6. **The old work is on the branch `archive/ai-voices`** in both repositories:
   the clips, their manifest and cast, and the game's code as it was.

## Consequences

- Packages are about 7 MB smaller, and nobody has to say the voices are AI.
  Other machine-made parts still have to be disclosed (ticket 0907).
- Nothing in a real build exercises the playback. The test tones in
  `crates/app/tests/voice/` and the tests that use them are all that keeps it
  working.
- Nothing fails when a build that should have recorded clips lacks them. The
  ticket that adds recordings brings back a check that asks for them.
- `cargo shuyi private-assets` leaves a `voice/` that an earlier run put
  beside the game. Delete it by hand once per checkout, or a local build still
  speaks.

## Alternatives considered

- **Keep the clips behind a switch that starts off.** Nick turned it down: the
  presence of AI voices is what puts players off, and a store page's label
  stays whatever the switch says.
- **Delete the playback too.** It costs nothing without clips, and human
  recordings would need all of it again.
- **Delete the voice tool now.** Its recording script and its checks are useful
  to a human cast, and parked tickets are about it.
