---
id: "1413"
title: "The conversation's log, auto-advance and voices ahead on the engine's: History, Clip, auto_advance and coming_lines go"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3252"]
nick_input: none
completed:
---

# 1413 — The conversation's log, auto-advance and voices ahead on the engine's

## Context

The third engine-friction sweep (1397, `docs/engine/friction.md`)
found that the conversation screen keeps three generic pieces on top
of the engine's `DialoguePlayer`. They come to 135 production lines,
for about 25 of the game's own (5.4×):
- **the log's memory**: `screens/dialogue/history.rs`, a jump back that
  asks a later reply again (0729);
- **auto-advance** (0859, 0863): `Clip`, `auto_advance` and their
  constants in `screens/dialogue.rs`;
- **the lines that can come next**, whose clips are kept loaded:
  `coming_lines`, ADR-0046.

Engine ticket 3252 (`ibasho-corp/shuyi-engine`) builds them as
`dialogue::backlog`, `dialogue::auto` and
`DialoguePlayer::coming_lines`. The marked items carry
`// engine-friction: engine#3252, moves (game 1413 deletes it)`.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): each copy of the player copies the
whole names table. `Hooks` (`crates/ui/src/dialogue.rs`) holds `names:
Names` by value, a `BTreeMap<String, String>` of 142 names, so one copy
makes about 284 strings, 12 to 15 KB by estimate. `History` keeps a copy
per line seen and per reply picked, and `coming_lines` makes more on every
new text box, one per reply at a choice. By the end of a long scene
(about 30 lines) that is about 0.4 MB, an estimate and not a measurement; the
Playdate's `dialogue-portrait` bench scenario peaks at 9.0 MB of a 10 MB
budget (`docs/targets.md`). The engine's backlog keeps the game's player as
its item, so moving onto it doesn't fix this. The engine's own `Named`
hooks already hold an `Arc<Names>`.

## Nick input

None. Auto-advance's times and the log's rules stay as they are.

## Scope

**In:**
- Move the pin past engine 3252, if it isn't already (`engine-change`
  skill §7).
- The names table is shared, not copied: `Hooks` holds an `Arc<Names>`.
  This needs nothing from engine 3252, so it is the first commit.
- `History` becomes `backlog::Backlog<DialoguePlayer>`, keeping `Seen`'s
  fields: the game's `DialoguePlayer` newtype is the `P`.
- `Clip` and `auto_advance` go onto `auto::VoiceClip` and
  `auto::AutoAdvance`, built from `AutoTimes` holding today's four
  tunables.
- `coming_lines` calls the engine's, through the newtype, with
  `VOICES_AHEAD`.
- What stays the game's:
  - `is_voiced` (its `RowKind` rule);
  - the log's view and skins, with the lead's portrait.

**Out (do not do):**
- the log screen's look or keys;
- the auto-advance setting row (it is the game's option).

## Implementation steps

1. Write the estimate: about 120 lines removed, 45 added.
2. **The names table** (about 15 lines). `Hooks.names: Arc<Names>`;
   `DialoguePlayer::new`, `DialoguePlayer::at_text_box` and
   `DialogueScreen::new` take the `Arc`; `Words::names` returns one.
   `Content` keeps the English table in an `Arc`, so English copies
   nothing; a language pack's table is built once a scene, as today.
   Callers that change the table in tests use `Arc::make_mut`. Test first:
   a cloned player shares its table. Then run `cargo shuyi bench
   --no-instructions` before and after, and note `dialogue-portrait`'s peak
   heap on the Playdate row. That scenario stops early in its scene, so also
   measure or count what a scene read to its end holds, and say which.
3. Move the pin; replace the marked items; keep
   `screens/dialogue/tests.rs` and `dialogue/history/tests.rs` green.
   History tests the engine now covers may go: say which.

## Acceptance criteria

- [ ] `grep -rn "engine#3252" crates/ui/src` finds nothing.
- [ ] A cloned `DialoguePlayer` shares its names table with the original
      (`Arc::ptr_eq`), and in English the player's table is `Content`'s own.
- [ ] The completion notes give the Playdate dialogue scenario's peak heap
      before and after step 2.
- [ ] The dialogue screen's auto-advance and log tests pass unchanged.
- [ ] The engine-friction line is in the PR body.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing dialogue tests, unchanged in what they check.
- Unit, in `crates/ui/src/dialogue/tests.rs`:
  `a_cloned_player_shares_the_names_table`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
