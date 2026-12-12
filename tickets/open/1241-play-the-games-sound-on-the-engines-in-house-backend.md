---
id: "1241"
title: Play the game's sound on the engine's in-house backend
type: feature
milestone: "Engine: carve"
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1241 — Play the game's sound on the engine's in-house backend

## Context

Engine PR #240 (3031) came in with the pin move of 2026-11-03 (ticket
1086). It adds `shuyi-app`'s `in-house-sound` feature, off by default:
sound output of the engine's own, through CPAL on Windows and a Web
Audio worklet in the browser. On Windows it measured 19 ms from play to
the speaker, against quad-snd's 85. It plays music loops gaplessly,
which quad-snd's native loops don't (the pin move of 2026-11-01, #206).
Past its voice limit it skips a sound with a log line, where quad-snd steals a voice.
Nick signed off on its sounds and music on 2026-11-02.

A game that turns the feature on patches `quad-alsa-sys` in its root
`Cargo.toml` (engine PR #534, engine ticket 3032, engine ADR-0142, in the
pin since 2026-12-01; it was `alsa-sys` before). Since #534 the backend
plays on Linux and macOS too, through CPAL, so the Linux and macOS
packages move with Windows and the web.

Engine ticket 3358 (filed by engine PR #719): paused and muted without
focus, the music runs on silently on both backends today, against
`options.md`'s "The music keeps its place"; 3358 holds it in place on
the in-house backend. Once both are in, add a test to
`crates/ui/tests/it/focus.rs` that the music's place stands still while
paused.

Engine PR #852 (3084) came in with the pin move of 2026-12-11 (issue
#987): the backend is the engine's default (`shuyi`'s and `shuyi-app`'s
`in-house-sound`), quad-snd selected by turning the default features off.
That pin move kept the game on quad-snd: the root `Cargo.toml` takes
`shuyi` and `shuyi-app` with `default-features = false` and names their
old defaults. With the feature on, every build needs the engine's
`quad-alsa-sys` in the root `[patch.crates-io]` (as `shuyi new` writes
it), so the game carries the patch after all. On the default a web build
plays sound only from an HTTPS page or localhost (an `AudioWorklet`), a
stripped release is about 450 KB bigger, and a macOS build may not start
before macOS 14.2 (CPAL's floor; see 0936). Engine PR #848 (3365): on
Windows the backend's music goes on after headphones are unplugged or
plugged back in; Nick heard it in this game ("All heard").

Engine PR #380 (3089), in the pin since the pin move of 2026-11-13,
fixes a gap in the backend's Windows output (its audio thread now runs
as a "Pro Audio" task) and starts the sounds one frame asks for on the
same sample. It also counts the callbacks that found the device buffer
empty (`Output::dry_callbacks`, `Output::raised_priority`): the check of
the loops below reads that count, so a gap heard in the game's build is
known to be the output's or not.

Engine PR #554 (3320), in the pin since the pin move of 2026-11-24,
counts each music and voice track's underruns, the frames the mix waited
on its decoder (`Source::stalled`), and runs the Windows `sound-feed`
thread that decodes them at its class's highest priority. The check of
the loops below reads those counts too, so a gap is known to be the
output's (dry callbacks) or a track's decoder (stalled frames).

Engine PRs #602 (2280) and #627 (2378), in the pin since the pin move
of 2026-11-27 (`docs/engine/pins.md`), make the voice limit the
manifest's to set: each sound cue holds its files' lengths, measured
from their headers when the manifest is read (`SoundCue::lengths_ms`,
`sound_length_ms`), so `shuyi-platform`'s `Cues` knows how many copies
of a cue are sounding. A cue may say `max_copies`, `when_full` (drop the
new play or cut the oldest copy) and `priority`, and the manifest
`max_voices`. A play past them is dropped (`DropWhy::Copies`,
`DropWhy::Voices`) or cuts one copy alone (`SoundRequest::StopCopy`,
`DropWhy::Cut`), and the drops are listed (`Harness::dropped_sounds`,
`run`'s `dropped`, `why` as `copies`, `voices` or `cut`). A manifest that
names none of them sees no change. The game's cues use only part one's
`min_gap_ms` and `pick` (1349).

Engine PRs #785 (3350) and #802 (3360), in the pin since the pin move
of 2026-12-04: on Linux (the Steam Deck's desktop build) the backend
asks for blocks of at most half `PULSE_LATENCY_MSEC` when it is set, and
a device whose streams stop calling back three times in a row before
they played is given up for the session: the mix goes on unheard,
`Output::take_problem` says `OutputError::Stalled` once and the backend
logs `the game runs silent: …` at warn level. On macOS its `sound-feed`
thread runs with a time constraint, as on Windows at its highest
priority. The Linux and macOS packages that move to the backend here
get both: note in the completion notes whether a Linux run logged the
stall line, and the game shows the player nothing of it (a design
question for Nick if it should).

## Nick input

None. His sign-off on the backend's sound is the engine's, given on
2026-11-02.

## Scope

**In:**
- ~~Move the pin past engine 3084~~ (done by the pin move of
  2026-12-11). Turn `in-house-sound` on in the root `Cargo.toml` (drop
  `default-features = false` and the feature lists of `shuyi` and
  `shuyi-app`, or add `"in-house-sound"` to both) with the engine's
  `[patch.crates-io] quad-alsa-sys = { git = "…shuyi-engine", rev = "<the
  pin>" }`, and teach `crates/xtask/src/engine.rs`'s `CRATES` the patch
  (`tools/sound-parity/quad-alsa-sys-held`) so `engine-pin` moves and
  checks its rev and `cargo xtask engine` points it at the checkout. The
  game's Windows and web builds then play through the backend.
- `cargo deny check` passes for the crates it brings (cpal and its
  platform crates); the web package is measured again for
  `docs/targets.md`; the itch and playtest pages are HTTPS.
- Check the game's music loops play gaplessly: the title's and a
  battle's tracks, recorded with the engine's sound-parity tools or
  listened to in a build, with the output's dry callbacks counted
  (engine #380) and each track's stalled frames (engine #554), all zero
  on Windows. Check its sounds, fades and volumes play as
  before.
- Note in the completion notes any game sound that the voice limit now
  skips, which quad-snd would have stolen a voice for. If there are
  any, make the drop the manifest's instead of the backend's: set
  `max_voices` in `assets/audio/audio.ron` at or under the backend's
  limit, with `max_copies` on the cue that stacks (a footstep, a hit)
  and `priority` on the one that must still play, so the drop shows in
  `Harness::dropped_sounds` with its reason, and a test of the busiest
  moment found (a Harness test reading the drops) keeps it so.

**Out:**
- The Playdate's sound (its own players, ADR-0084).
- Changing any sound or track.

## Implementation steps

1. Read engine ADR-0075 and engine 3084's completion notes.
2. Add the feature and the patch (Scope), and the `CRATES` entry.
3. Run the game on Windows and the web build, and check the loops.

## Acceptance criteria

- [ ] The Windows and web builds play through the in-house backend.
- [ ] The title's and a battle's music loop with no gap.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new: the engine's sound-parity gates hold the backend. A game
  test that builds a backend by name changes with it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
