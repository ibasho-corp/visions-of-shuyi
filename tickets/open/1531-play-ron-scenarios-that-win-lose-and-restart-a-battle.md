---
id: "1531"
title: "play.ron scenarios that win, lose and restart a battle, and an opening skipped instead of counted"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1527"]
nick_input: none
completed:
---

# 1531 — `play.ron` scenarios that win, lose and restart a battle, and an opening skipped instead of counted

## Context

Ticket 1527 wrote `play.ron`'s ship bar. Three of its parts need a
scenario that plays a battle to its end, and `play.ron` has none (its
three scenarios open the title, reach the first battle and pick a unit):

```
FAIL  win [SH2206]
      no scenario of play.ron ends won: add one that plays to it
FAIL  lose [SH2207]
      no scenario of play.ron ends lost: add one that plays to it
FAIL  restart [SH2208]
      no scenario of play.ron ends won or lost, to start again after: add one
```

`play.ron`'s `win` and `lose` are written (`/scene/data/outcome` is
`Victory` or `Defeat`). The bar's restart part (the engine's
`crates/cli/src/contract/verify/ship.rs`, `fn restart`) plays the first
scenario that ends lost (else won), then `ship.restart` (by default
`[act("Confirm")]`), and wants a new run: neither `win` nor `lose`
holding, and not the title on top.

**The opening is counted in Confirms.** Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the scenario
`New game reaches the first battle's map` and `ship.play` each press
Confirm 56 times to get through Chapter 1's opening scenes, one line at a
time. So any change to how many lines those scenes have, the writer's
included, fails `cargo shuyi verify` (a local gate and CI's shuyi-checks),
and someone has to find the new count and write it twice. The UI tests
don't have this problem: `skip_scenes` in `crates/ui/tests/it/support.rs`
presses Cancel (which opens "Skip scene?") and then Confirm.

The two copies have also drifted. 1441 added a Confirm for the lead's
element question to the scenario only: `ship.play`'s steps, played with
`frame-png`, end on the `element_question` screen, not in the battle.
Only `verify --complete` plays them (the release workflow's `ship-bar`
job), so no pull request showed it.

Ticket 1529 edits the same `ship:` block of `play.ron`: never work the two
in parallel, and work this one first, since the bar's pause starts from
where `ship.play` ends. *Proposal for Nick:* fold 1529 into this ticket,
about 40 lines more: its `map_menu` field in the battle's scene data, its
`pause_at` line, and its warning that `pause_screen: "battle"` would pass
without checking anything.

## Nick input

None.

## Scope

**In:**
- A scenario that wins a battle and one that loses one, each started
  straight on a battle (`start: [(flag: "--battle", value: ...)]`), with
  the shortest steps that reach the end. The debug Quick Battle
  (`assets-test/battles/quick.ron`, one brigand in reach on turn 1) or a
  small battle of `assets-test/battles/` is the place to look first; a
  battle there made for this is fine (test files never ship, ADR-0057).
- `ship.restart` written for what the game does after a defeat (the
  `game_over` screen's rows, by actions), if Confirm alone isn't it. By
  reading `screens/game_over.rs`, it isn't: a press during the 2-second
  opening animation only skips it, and while a rewind charge is left the
  first row is Rewind, with Retry Battle under it. The bar wants Retry.
- Each scenario's steps by actions only (AGENTS.md rule 7).
- The scenario that reaches the first battle and `ship.play` skip the
  opening scenes instead of counting lines. The steps up to the chapter
  card's Confirm stay. After them:
  - to skip: `act("Cancel"), wait(0.3), act("Confirm"), wait(0.3)`. A skip
    stops at a choice, or ends the scene;
  - at a choice: `act("Confirm"), wait(0.5)` picks the first answer, and
    the scene goes on until the next skip.

  Today's two opening scenes have one choice each, so the steps are skip,
  answer, skip, then the same again, then `wait(1.0)` and the element
  question's Confirm. Played on 2026-12-22 with `frame-png`, these reach
  the battle. The count now depends on scenes and choices only.
- `ship.play` gets the element question's Confirm, and so ends in the
  battle.
- Both comments say this in place of the count, and that a scene or a
  choice added to the opening moves the steps in both places.
- **The release waits on the bar:** the last of 1529, 1531, 1532 and 1533
  to land makes the `package` job wait on `ship-bar`. See that bullet in
  1533's Scope; if this ticket is the last, do it here.

**Out (do not do):**
- Changing a battle's rules, balance or the story's battles to make a
  scenario shorter.
- The bar's other failing parts (1529, 1532, 1533).
- The first scenario's expectations: they stay as they are.
- An engine step that repeats until a screen shows.

## Implementation steps

1. Read `cargo shuyi verify --guide` and play the chosen battle with
   `cargo shuyi run --battle <id>` (or the MCP session) until it wins and
   until it loses; keep the steps.
2. Add the two scenarios, expecting `win` and `lose`'s values.
3. Write `restart` if needed.
4. Replace both runs of 56 Confirms with the skips above, and add the
   element question's Confirm to `ship.play`. Rewrite the two comments.
5. Run `cargo shuyi verify`, then `cargo shuyi verify --complete`.
6. Prove the count is gone: add one line to an opening scene in your local
   `assets-private/content/dialogue/ch01.dlg`, run `cargo shuyi verify`,
   and take the line out again. Commit nothing of it.

About 40 new lines of `play.ron` and 25 fewer of Confirms, perhaps a small
test battle.

## Acceptance criteria

- [ ] `cargo shuyi verify --complete` reports `pass` for `win`, `lose`
  and `restart`.
- [ ] `cargo shuyi verify` passes with the new scenarios.
- [ ] Neither the scenario nor `ship.play` has a run of counted Confirms,
  and a line added locally to an opening scene leaves `cargo shuyi verify`
  green (said in the PR; the line isn't committed).
- [ ] `ship.play` ends in the battle: `verify --complete` reports `pass`
  for `hud`, which reads the battle those steps reach.
- [ ] `package` waits on `ship-bar`, or the bullet that says so is in a
  ticket of the four that is still open.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the two scenarios themselves, in `cargo shuyi verify`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
