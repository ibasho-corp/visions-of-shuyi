---
id: "1525"
title: "The README's shots show the 16:9 game again"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0267"]
nick_input: none
completed:
---

# 1525 — The README's shots show the 16:9 game again

## Context

`shuyi.ron`'s `shots` (ticket 1389) are the README's stills, each the
frame its `frame-png` arguments draw with the bought art. Their test,
`the_readme_s_shots_are_what_the_game_draws` (`crates/tools/src/game_tools/tests.rs`),
runs only with `--features private-assets`, which the gates never turn
on, so the shots drifted unseen. Ticket 0267 (the 16:9 console, 160 × 45
cells, ADR-0145) re-shot them with `cargo shuyi frame-png --shots` and
found that, already at its base commit:

- `key-bindings` stops on Options (its 23 `Down`s no longer reach the
  Key bindings row since Options gained rows);
- `battle-forecast`, `battle-glyphs` and `combat-scene` no longer reach
  the forecast or the fight: after `Space f` and 15 seconds the lead's
  path (`f Right Right Right Up Up f`) ends out of reach of the brigand
  and the archer, so the menu opens with Attack greyed;
- the windows in the committed stills are older than the picture look's
  frames (1379, 1460).

0267 kept the old stills (800 × 512 wide, `shots/*.png`) rather than
commit shots of the wrong screens. This ticket fixes the steps and
re-shoots them on the 16:9 console (2560 × 1440 at scale 2).

2026-12-16 (ticket 1522): the battle map now opens at 4× (2× zoomed out)
and a fight is drawn at 4× over the map view's whole height, so the
battle shots change again; re-shoot them after 1522.

## Nick input

None. Verified by the shots' test and the stills themselves.

## Scope

**In:**
- Each shot's `args` in `shuyi.ron` reach the screen its name says:
  Key bindings, the forecast against the brigand (and the same in the
  glyph map look), the fight against the archer. Use `--act` (the game's
  action) where a key name drifts, and waits from the scene's own state
  where the steps allow it.
- `cargo shuyi frame-png --shots` with `--features private-assets`, the
  new `shots/*.png` committed (screenshots of the game: allowed, AGENTS.md
  *Bought art*), each looked at.
- `cargo test -p trpg-tools --features private-assets the_readme_s_shots`
  passes.

**Out (do not do):**
- Turning the private-assets test on in the gates (ADR-0040: the gates
  never read the bought art).
- `preview.png` (its own steps in `shuyi.ron`'s `preview`), unless its
  steps drifted the same way: then fix it here too.

## Implementation steps

1. `cargo shuyi private-assets`, then `cargo run -p trpg-tools --features
   private-assets -- shuyi frame-png --shots` and look at each still.
2. For each wrong still, find where its steps part from the screen they
   aim at (`frame-png` with fewer steps, or the MCP session's `scene`),
   and fix its `args` in `shuyi.ron`.
3. Re-shoot, look again, run the shots' test.

## Acceptance criteria

- [ ] Every `shots/*.png` is 2560 × 1440 and shows the screen its name
  says (the PR shows each).
- [ ] `cargo test -p trpg-tools --features private-assets the_readme_s_shots`
  passes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: the shots' test (`the_readme_s_shots_are_what_the_game_draws`).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
