---
id: "1048"
title: "Playdate: Chapter 1's voices on the device"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["1047", "1043", "0722", "1170", "engine#3078"]
nick_input: none
completed:
---

# 1048 — Voices on the Playdate

## Context

Nick kept **voices** on the Playdate: "is audio quality and ROM size
enough to keep voices? if so, we can keep" (`docs/design/playdate.md`,
Q5). They fit: about 11 KB a second of compressed speech against the
Playdate's 4 GB of storage.

Voice clips are by dialogue line id (ADR-0046, `docs/voice.md`): OGG,
44.1 kHz, mono, in `voice/<lang>/<scene>/<line id>.ogg` beside the game,
from the private repository (`cargo shuyi private-assets`). The dialogue
screen asks for a line's clip through `Ctx::play_voice` (0720); 0722
generated Chapter 1's clips; 1043 is the Playdate dialogue screen.

**It waits for the engine's side.** The game's own Playdate sound code
(`crates/playdate/src/audio.rs`, `src/pd/sound.rs`) plays no voice, and
1204 and 1205 delete it once 1170 has moved the game onto the engine's
Playdate backend. That backend's player already streams voice clips from
the `.pdx`. Two things are missing there, and engine#3078 adds both: the
export bakes no clip yet, and the player looks in plain `voice/`, not in
the language's folder. engine#3078 is marked After MVP, so **starting it
needs Nick's OK** (the `engine-change` skill). Never write a second voice
player or clip converter in the game to get round it.

**The Options row for towns is missing too.** `PC_ONLY` in
`crates/ui/src/screens/options.rs` still leaves out `Open towns on arrival`
(`Row::Towns`), because the Playdate had no world map when the row was
added. It has had one since 1066, and a town opens on arrival there with no
way to turn it off, while `docs/design/options.md` promises the row once
there is a world map. This ticket edits the same list, so it fixes that as
well; that part needs none of the blockers.

Amended 2026-12-22 (full audit): blocked on 1170 and engine#3078; the towns
row and the too long labels added
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None. Nick no longer checks gameplay tickets after merge (Nick,
2026-10-21: "I will save all my checking for either design (i.e. 00
tickets) or for the full act 1 playtest itself"). Verification is by
tests, `cargo shuyi frame-png` pictures in the PR and the playtest bots
(0506, 0509). What the old sign-off asked goes on the checklist of
Nick's next playtest (1064, the Act 1 playtest, if this lands before
it):

> Nick listens to Chapter 1's opening scene on his Playdate
> and says whether the voices sound good enough.

## Scope

**In:**
- The game's audio adapter for the export (what the tool program answers
  through `GameAudio`, `crates/tools/src/playdate_audio.rs`, wired by
  1170) names the build's language's voice folder, so
  `shuyi export playdate` bakes its clips into the `.pdx` as engine#3078
  describes. The clips come from the private checkout and are never
  committed (ADR-0040, ADR-0046).
- Check that the engine's player finds the language's folder
  (`voice/<lang>/<scene>/<line id>`), plays a line's clip, and stops the
  previous line when the next one starts, as the PC does.
- **The game gets the voice manifest** (`voice/<lang>/voice.ron`): without
  it `Ctx::play_voice` finds no clip and `Ctx::has_voices` is false.
  engine#3078's scope names the clips, not the manifest, and today only the
  desktop start reads it (`voices` in the engine's `crates/app/src/lib.rs`).
  If engine#3078 as landed doesn't hand it over, put the build language's
  manifest in the game's pack and give it to the start with
  `Start::before_load` (`setup.voice_manifest`), as the desktop does.
- With clips found, New Game asks the voices question on the Playdate too
  (`after_familiarity` in `crates/ui/src/flow.rs`). Its one-bit look is
  1046's; if 1046 is still open, it is drawn with the PC's look until then.
- The voices' four rows show: take `Row::Voices`, `Row::VoiceVolume`,
  `Row::LogVoice` and `Row::AutoAdvance` out of `PC_ONLY` in
  `crates/ui/src/screens/options.rs` (left out while the Playdate plays no
  voice; the list's doc comment names all four as this ticket's).
- `Row::Towns` leaves `PC_ONLY` in the same change. Update the list's doc
  comment. `shown_rows` already drops the row when the game has no world
  map (the demo). In `docs/design/options.md`, *Open towns on arrival*, the
  sentence that the Playdate leaves it out becomes: the Playdate shows it
  too.
- The labels fit. The Playdate's Options skin
  (`screens/options/playdate.rs`) cuts a label at `LABEL_W`, 20 cells.
  `Open towns on arrival` and `Voices (AI-generated)` take 21, and `Voice on
  hover in the log` 25. Make room in the skin (the value starts at column
  27, its left arrow at 25), or wrap the longest; never change the PC's
  text for it.
- Builds without the private clips are silent, as on the PC.
- The `.pdx` size with voices in the PR.

**Out (do not do):**
- Other languages' clips (1049 adds per-language builds).
- Generating or changing any clip.
- `Ambience volume`: it stays PC-only while the Playdate plays no sound bed
  (1332).

**Carve:** none.

## Implementation steps

1. Read ADR-0046, `docs/voice.md`, and the completion notes of 1170 and
   engine#3078.
2. Name the voice folder in the adapter and check that the manifest reaches
   the game.
3. Take the four voice rows and `Row::Towns` out of `PC_ONLY` and make their
   labels fit.
4. Export, and play a scene in the Simulator. Don't ask Nick to sideload:
   how the voices sound on the device is judged in his next playtest.

## Acceptance criteria

- [ ] Chapter 1's scenes play their voices in the Simulator.
- [ ] New Game asks the voices question with the clips in the build, and
      doesn't without them.
- [ ] The `.pdx` size with voices is in the PR.
- [ ] `the_towns_row_shows_only_with_a_world_map`
      (`screens/options/tests.rs`) expects the row under the Playdate's
      skins with a world map, and not without one.
- [ ] A look test shows the labels of the five added rows whole on the
      Playdate, and `Ambience volume` is still not there.
- [ ] Starting rules and anything left to judge by playing are in the
      Completion notes (they go on 1064's checklist).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the adapter names the language's voice folder, and names none
  without the private clips (`crates/app/tests/voice/` has test tones).
- Unit: the four voice rows and the towns row show in the Playdate's
  Options.
- Look: the Playdate's Options snapshots, read before accepting.
- The player itself is tested in the engine (engine#3078, on its fake SDK).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
