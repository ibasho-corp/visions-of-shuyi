---
id: "0473"
title: Play the shop music on the shop screen
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["0028"]
nick_input: none
completed:
---

# 0473 — Play the shop music on the shop screen

## Context

Ticket 0409 built the shop screen (`crates/ui/src/screens/battle/shop.rs`,
`ShopScreen`, pushed over the battle from a unit's `Shop` action). Its
ticket also asked for the `shop` music cue, but the track is chosen by
0028 (`docs/design/audio.md`), which was still open when 0409 was
worked. This ticket does that part once 0028 is answered.

It does not hold up the Act 1 playtest (1064): no Act 1 map built so far
has a shop on it, so no player could hear this music there. **If a
Chapter 6–8 map (0852–0854) gets a shop tile, put `blocks: ["1064"]` back
in this ticket.**

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
no longer blocks 1064; town shops and the Preparations tab corrected.

## Nick input

None. The track is 0028's decision, made by ear there. Verified by
tests.

## Scope

**In:**
- If 0028 recorded a track: import it with `assets-src/audio/import.py`,
  add the `shop` cue to `assets/audio/audio.ron` with its credit, a row in
  `THIRD_PARTY_ASSETS.md` (and the license text if the source needs one).
- If 0028 recorded "reuse `<cue>`": add `shop` as that cue's file in
  `audio.ron` (or play that cue), no import.
- If 0028 recorded "no music here": close this ticket with that note and
  change nothing.
- The shop screen asks for `shop` when it opens; when it closes, the
  battle's own cue plays again (`BattleScreen`'s `music` field, as the
  rewind's undo of an ending does in `BattleScreen::rewound`).

**Out (do not do):**
- Choosing the track (0028).
- Town shops (1007): the town's own cue plays while the town is open, its
  shops included (`docs/design/audio.md`; `WorldMapScreen::town_music` in
  `crates/ui/src/screens/world_map.rs`). Leave that alone.
- The Preparations shop tab (0443): it keeps Preparations' music unless
  0028's answer says otherwise. If it does, file that change with the
  `write-ticket` skill.

## Implementation steps

1. Read 0028's row in `docs/design/audio.md` *Music cues*.
2. Import and register the cue as above (`assets/audio/README.md`).
   `crates/content/src/audio.rs`'s `every_design_cue_is_in_the_manifest`
   test then finds `shop` in the manifest.
3. In `BattleScreen::open` (`crates/ui/src/screens/battle/mod.rs`), on
   `Opened::Shop`, call `ctx.audio.play_music("shop")` before pushing the
   screen. In `uncovered`, on a `ShopVisit`, play `self.music` again if it
   is `Some`.
4. Update this ticket's rows in `docs/ROADMAP.md`.
5. About 10 production lines, besides the data.

## Acceptance criteria

- [ ] Opening the shop screen asks for `shop`; closing it asks for the
      battle's cue again (a test reading `ctx.audio`'s pending requests,
      as `crates/ui/src/screens/battle/sound_tests.rs` does).
- [ ] `audio.ron`, `THIRD_PARTY_ASSETS.md` and the credits list the track
      (unless 0028 said "no music here" or reused a cue).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (ui): the two music requests above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
