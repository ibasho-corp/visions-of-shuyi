---
id: "1760"
title: "frame-png takes store shots from the recorded wins, with no debug hint in the picture"
type: feature
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0535"]
blocks: ["0942", "0944"]
nick_input: none
completed:
---

# 1760 — frame-png takes store shots from the recorded wins, with no debug hint in the picture

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The store
pictures (0941), the trailer (0942) and about 20 clips (0944) are to be
made from scripted runs of the real game. Two things are in the way:

- **`F2 debug` is in the corner of nearly every picture.** The test Harness
  turns the debug tools on (`embedded_ctx`, `crates/ui/src/harness.rs`:
  `ctx.debug_tools = true`), screens then print the hint
  (`debug_hint`, `crates/ui/src/screens/mod.rs`), and `frame-png` has no
  option that turns it off.
- **A moment deep in a battle must be typed as cursor presses.** One spell
  on turn 1 took the audit 11 presses with tuned waits; a turn-6 fight would
  take hundreds, and one enemy that moves differently breaks them all.
  The repository already holds 11 recorded wins
  (`crates/ui/tests/it/fixtures/*_winning.ron`, about 360 player actions and
  53 `EndPhase`s in Chapters 1 to 5 and six other battles), but only tests can play them.

0535 (needed first) gives one function that builds the army each recorded
win starts with, shared by the replay test and the game's tool program.

**What the audit checked for `--win`:** a command sent by a test
(`BattleScreen::send`, `crates/ui/src/screens/battle/mod.rs`) does play its
fight at normal speed, but the unit **jumps** to its tile: a player's walk
is shown while the move is chosen, before the command. The AI's commands go
through `apply_ai`, which pans the camera, walks the unit and then plays the
fight. That is the path to film with.

## Nick input

None. This is a tool; what he sees of it is 0941's, 0942's and 0944's
candidates.

## Scope

**In** (`crates/tools/src/game_tools.rs` unless said):
- **`--clean`**: the picture as a build that ships shows it: the debug
  tools off. Works with every other option.
- **`--win <battle> --to <n>`**: starts at the moment before the recorded
  win's `n`-th command, then sends that command as the script begins, so
  `--wait`, `--every` and `--count` film it at normal speed. Commands count
  from 1 in the fixture's order, `EndPhase` included: filming an `EndPhase`
  films the enemy's turn, which the game plays by itself.
- **`cargo xtask win-moments <battle>`**: a list, no picture: each command's
  number, turn and unit, and what is worth filming in it: a critical, a
  kill, a unit left standing under 20% of its HP, an art, an element
  reaction, the boss's fall. What the enemy does in its turn is listed
  under the `EndPhase` that starts it. (A command of its own because
  `frame-png` must return a picture.)
- `frame-png --help`'s text for the options, and a short *Store shots* part
  in `docs/playtesting.md`.
- One line in 0941, 0942 and 0944, for each still open: name a shot by its
  battle and command number, and always pass `--clean`.

**Out (do not do):**
- Video, sound and long runs of frames: 1745 proves the capture route and
  0942 uses it. `frame-png` keeps the engine's limit of 64 frames.
- Choosing the shots (0941, 0942, 0944).
- Re-recording a win, or a player's own record as a source.
- Changing what a player sees, or the hint in debug builds.
- An engine change: none is needed.

## Implementation steps

Expected size: about 150 production lines and 80 of tests, judged by the
`--battle` and `--light` options in the same file and by
`crates/tools/src/bot_wins.rs` (247 lines, a larger command).

1. **`--clean`**: a field of `Start`, and `ctx.debug_tools = false` in
   `harness()`'s `setup` closure (`crates/ui/tests/it/demo.rs` does the same).
2. **The start of a shot.** Read the fixture from the repository, take the
   army from 0535's function, and play the first `n - 1` commands **on the
   rules alone**, the other phases as the game plays them
   (`trpg_bots::record::play` on that slice does exactly this). Then
   open the battle screen on that state, as `start_on_battle`
   (`crates/ui/src/game.rs`) does on a fresh one: nothing is left over from
   earlier fights, banners or scenes. Check what the screen shows first on a
   battle under way, and dismiss any start panel before the script.
3. **The command shown.** Beside `send`, under the same `harness` feature,
   add a method that goes through `apply_ai`. Check in the pictures that a
   player's unit shown this way looks as it does in play (the side panel, the
   cursor, the walk's speed); fix what differs.
4. `--win` is another `Opens`, so it can't be given with `--battle`,
   `--scene`, `--story-preview` or `--prompt`. An unknown battle lists those
   with a win; an `n` out of range says how many commands there are.
5. **`win-moments`**: play the whole win on the rules, and read the events of
   each command, the AI's too (`play` drops them: give it a form that hands
   each command and its events to the caller; don't copy the loop).
   `Event::CombatResolved`'s strikes have `crit` and `target_hp_after`; the
   reactions are `ElementReacted` and `MarkReacted`. Add the command where `bot-wins` is, in `trpg-tools` and in xtask's forwarded list.
6. The engine's `frames` starts the game again for every frame. Time 64
   frames late in Chapter 5's win; if it takes over a minute, keep the state
   of step 2 between them.
7. Look at one critical, one kill and one enemy turn as `--sheet` pictures
   with the bought art; say in the PR what they show (no picture in the PR's
   files, ADR-0146).

## Acceptance criteria

- [ ] `cargo shuyi frame-png out.png --battle ch01 --clean` has no `F2 debug`; without `--clean` the picture is as before.
- [ ] `cargo shuyi frame-png out.png --win ch03 --to 5 --clean --every 0.1 --count 24` shows the unit walk to its tile and its fight play.
- [ ] `cargo xtask win-moments ch05` lists its commands by number, and a critical or a kill it names is seen when that number is filmed.
- [ ] The same command twice writes the same bytes.
- [ ] 0941, 0942 and 0944, those still open, name the options.
- [ ] This changes no game system (no GDD edit).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the options read, and each refusal of step 4.
- Integration (`crates/tools/src/game_tools/tests.rs`): a battle's frame with
  and without `--clean` differs only in the hint's cells; `--win --to n`
  opens on the state the rules reach after `n - 1` commands, and once it has
  played, the state is the one after `n`; for a command with a move, some
  frame shows the unit between its two tiles.
- Unit: `win-moments` on a short made-up battle names its critical and its
  kill. Assert relations, not a tuned number of the private content.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
