---
id: "1532"
title: "The ship bar's audio part reads the game's audio manifest"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1527"]
nick_input: none
completed:
---

# 1532 — The ship bar's audio part reads the game's audio manifest

## Context

Ticket 1527 wrote `play.ron`'s ship bar. Its `audio` part failed:

```
FAIL  audio [SH2210]
      the game's files have no audio.ron: write its music and sound cues there
```

The game has music and sound cues: `assets/audio/audio.ron`. The engine's
check (`crates/cli/src/contract/verify/ship.rs`, `fn audio`, at the pin)
reads `shuyi_ui::basic::AUDIO_RON`, `"audio.ron"` at the root of the
game's baked files, the short path's place for it, and finds nothing
there. An engine assumption the game doesn't share, and the engine's `ship:`
section has no field for it.

Ticket 1533 needs a second small field in the same engine file, so both are
asked for in **one** engine request: one OK from Nick, one engine PR, one
pin move. Amended 2026-12-22 (full audit): the engine route only, asked for
together with 1533 ([report](../../docs/research/2026-12-22-full-audit.md)). *Proposal for Nick:* merge
this ticket into 1533.

## Nick input

No design question. The engine change waits for his OK (below).

## Scope

**In:**
- **The engine's half.** Needs an engine change (Nick's OK first, the
  `engine-change` skill): an optional `ship:` field naming the audio
  manifest's path in the baked files, `audio.ron` without it. Ask for it in
  one request with 1533's field. Once the engine ticket exists, its
  `engine#NNNN` goes in this ticket's `blocked_by` and `status` becomes
  `blocked`.
- **The game's half**, once the pin has the field: one line in `play.ron`'s
  `ship:`, naming `audio/audio.ron`.
- **The release waits on the bar:** the last of 1529, 1531, 1532 and 1533
  to land makes the `package` job wait on `ship-bar`. See that bullet in
  1533's Scope; if this ticket is the last, do it here.

**Out (do not do):**
- Changing any cue, sound or music.
- Moving the manifest to the root of the baked files. It isn't small:
  `AUDIO_PATH` (`crates/content/src/audio.rs`), two tests in
  `crates/content/src/bundle.rs`, four lists in `shuyi.ron` and the private
  repository's copy would all move, only to suit a check.
- The bar's other failing parts (1529, 1531, 1533).

## Implementation steps

1. Read the engine's `fn audio` and `struct Ship` at the pin. If the field
   is already there, go to step 3.
2. Ask Nick for the engine change, together with 1533's; stop here until
   the pin has it.
3. Add the line to `play.ron`'s `ship:`. Run `cargo shuyi verify
   --complete` and record the `audio` line.

## Acceptance criteria

- [ ] `cargo shuyi verify --complete` reports `pass  audio`.
- [ ] `cargo shuyi verify` and the game's audio tests still pass.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `cargo shuyi verify --complete`'s `audio` line.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
