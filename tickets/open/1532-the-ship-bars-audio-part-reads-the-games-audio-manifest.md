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
there. An engine assumption the game doesn't share.

## Nick input

None.

## Scope

**In:**
- Make the part read the game's manifest, by one of:
  1. an engine change: the bar's audio part asks the game's tools where
     its audio manifest is (or takes a `ship:` field naming it), for
     every game whose manifest isn't at the root; or
  2. game-side: the manifest at the root of the baked files, if moving it
     is small and nothing else reads `audio/audio.ron`.
  Judge it with the `engine-friction` skill (an engine assumption is a
  signal); the engine route follows `engine-change` and waits for Nick's
  OK before the engine ticket or PR.
- `play.ron`'s `ship:` written for it if the route adds a field.

**Out (do not do):**
- Changing any cue, sound or music.
- The bar's other failing parts (1529–1531, 1533).

## Implementation steps

1. Read the engine's `fn audio` and how `GameTools::bake` names the
   game's files; grep the game for `audio/audio.ron`.
2. Pick the route with the estimate (ADR-0092).
3. Run `cargo shuyi verify --complete` and record the `audio` line.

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
