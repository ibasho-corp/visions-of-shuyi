---
id: "1456"
title: "The README's shots reach their moments again and are made anew"
type: bug
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1456 — The README's shots reach their moments again and are made anew

## Context

1389 made the README's still pictures `shuyi.ron`'s `shots`, remade by
`cargo shuyi frame-png --shots` (with `--features private-assets`), and
a test that fails when one is stale:
`cargo test -p trpg-tools --features private-assets the_readme_s_shots`
(`crates/tools/src/game_tools/tests.rs`,
`the_readme_s_shots_are_what_the_game_draws`). The gates never run it
(ADR-0040), so nothing catches a stale shot.

Found by 1333 (2026-12-03), on `main` at `89b26e88`:

- The test fails on `shots/battle-forecast.png`, first at pixel
  (1116, 0): the window frames 1381 (2026-12-02) and 1382 (2026-12-03)
  put on every panel came after the shots were last made (1378,
  2026-11-27).
- Remaking them is not enough: `combat-scene`'s steps (`shuyi.ron`,
  `shots`, "attacks the archer there instead") no longer reach a fight.
  The remade picture is the lead's action menu with Attack greyed out:
  no enemy is in reach where the steps send the lead. Chapter 1's
  enemies moved since (most likely 0528, "Enemies close in instead of
  waiting", merged 2026-12-03). `battle-forecast`'s steps ("ends turn 1
  and steps the lead up to the brigand who came down") may have drifted
  the same way.
- 1333 adds the stage's bursts: `combat-scene`, made at the right
  moment, shows the sword's sparks too.

2026-12-14: Amended by the 2026-12-14 retro (docs/research/retro-2026-12-14-prs-958-1026.md): the drift recurs and goes unreported. #1002 found all 9 shots stale (the test calls the title and key-bindings shots stale too) and filed nothing. Added an art-free check, run by the gates, that each shot's steps reach their moment: it reads the screen and the scene at the end of the steps, never pixels, so the bought art stays out of the gates (ADR-0040).

## Nick input

None. Verified by the test above and by looking at each remade shot.

## Scope

**In:**
- Fix each shot's steps in `shuyi.ron` so it shows what its comment
  says (`combat-scene` mid-fight on the stage, `battle-forecast` the
  forecast against the brigand), on today's Chapter 1.
- Remake every shot (`cargo run -p trpg-tools --features private-assets
  -- shuyi frame-png --shots`) and commit them.
- The README's text about a shot only if the shot now shows something
  else.
- An art-free test, in the gates, that plays each shot's steps on the
  public files and checks it ends at its moment (step 5).

**Out (do not do):**
- Any change to Chapter 1's battle, the AI or the game's look to make a
  shot work: change the steps, not the game.
- Putting the private pixel test in the gates (ADR-0040 keeps the
  bought art out of them). The new check reads screens and scenes only.

## Implementation steps

1. Run the test to list the stale shots (it stops at the first; remake
   all, then run it again).
2. For each shot, replay its steps as single frames
   (`cargo run -p trpg-tools --features private-assets -- shuyi
   frame-png out.png --battle ch01 <steps>`) to see where they now go
   wrong; adjust the steps in `shuyi.ron`'s `shots` and their comment.
3. Remake every shot and read each picture.
4. Run the test: it passes.
5. **Art-free check.** Give each shot in `shuyi.ron`'s `shots` an
   expected moment the tools can read without the art, for example
   `expect: "combat"` (the top screen's name) or a scene fact (the
   forecast panel is open, a fight is on the stage). A test in
   `crates/tools/src/game_tools/tests.rs`, without
   `--features private-assets`, plays each shot's steps headless on the
   public files and fails naming the shot whose steps end elsewhere.
   If the public stand-ins place Chapter 1's units differently from the
   private content, run it where CI checks the content out (ADR-0117)
   and say which in the test's doc comment.

## Acceptance criteria

- [ ] `cargo test -p trpg-tools --features private-assets the_readme_s_shots` passes.
- [ ] `shots/combat-scene.png` shows the combat stage mid-strike, and
      `shots/battle-forecast.png` the forecast, as `shuyi.ron` says.
- [ ] The art-free shot test passes, and fails when `combat-scene`'s
      last `f f` is dropped (tried, said in the notes).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing private test.
- Integration: the art-free shot test of step 5.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
