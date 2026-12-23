---
id: "0857"
title: "A switch to Casual reaches the battle from one place, and the battle screen's per-battle data is built once"
type: infra
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0857 — The battle's mode and its own data set in one place

## Context

From the retro of the last 50 PRs (2026-10-22). Ticket 1171 (#376) gave
the campaign's mode, tutorial level and lessons one owner while the
campaign runs: `ctx.game.campaign_mode` (`crates/ui/src/screen.rs`).
These duplications are left near it:

1. **The switch to Casual is written into the battle being prepared
   twice.** When the Options screen opened from Preparations switches the
   campaign to Casual (0805), the battle being prepared must start in
   Casual. Today two places do it:
   - `PreparationsScreen::uncovered` calls `switch_to_casual`, which
     sets its own `prep.setup.mode`
     (`crates/ui/src/screens/preparations.rs`);
   - the flow's `sync` (after `take_in`) sets `fight.prep.setup.mode`
     (`crates/ui/src/flow.rs`).
   On the normal path the flow's write is then overwritten when
   Preparations pops with its own `prep`. Two writers of one value, each
   kept in step by hand; the next mode-like setting would be a third.
2. **The battle screen's per-battle data is set by a builder chain
   written three times**: `.with_look(…).in_battle(&id)
   .with_place_name(…).with_music(…)`. The flow writes it whole for a
   new battle (`FlowScreen::fight`) and for a resumed one (`flow.rs`).
   `start_on_battle` (`crates/ui/src/game.rs`), which `cargo shuyi
   bench`, `frame-png --battle` and the Guides' pictures open, writes
   only the first two. So a battle file's `place_name` is missing there,
   and the objective reads differently from the game: `frame-png
   --battle ch03 --act Cancel --act CursorDown --act Confirm` names the
   tile's terrain, where the game names the place. Only these tool
   pictures are wrong, never a player's game. Each new per-battle field
   can be missed the same way.
3. **`Preparations` is built twice** (`battle_setup`, `bench`,
   `basic_shop`), where a suspended battle resumes and in
   `start_battle`, both in `flow.rs`.
4. **`FlowScreen::rewards()` is there for one test**
   (`crates/ui/tests/it/flow.rs`). The field behind it is otherwise read
   only in `won`, which has just set it.

Amended 2026-12-22 (full audit): the third construction site, points 3
and 4, the builder's name today, and what `fight` needs
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None. Nothing a player sees changes, only the objective's text in tool
pictures; verified by the tests below.

## Scope

**In:**
- One writer of the battle's mode from the campaign's: where the flow
  starts the battle from `fight.prep.setup` (the `BattleState::new`
  call in `flow.rs`), it sets the setup's mode from
  `ctx.game.campaign_mode` (Casual stays Casual: a battle never goes
  back to Classic). `PreparationsScreen::switch_to_casual` (not `Ctx`'s
  method of the same name in `screen.rs`, which stays), its call in
  `uncovered` and the write in `sync` go; `take_in` then needs no return
  value. Preparations doesn't show the mode today; if it does by then, it
  reads `ctx.game.campaign_mode` when it paints.
- `FlowScreen::fight(&mut self)` has no `ctx` today, so it takes one. Its
  three callers pass theirs: `restart` (the path with no question) has it
  already; `prepared` and `picked_element` (the lead's element question)
  take it from `advance`.
- One function that dresses a battle screen for a fight, taking the
  screen, the `BattleDef`, its look and the music
  (`fn dressed(screen, def, look, music) -> BattleScreen`), used by all
  three construction sites.
- `start_on_battle` goes on skipping the opening notes, banners and
  turn-1 scenes (`BattleScreen::new`, not `start`) and passes no music:
  the bench and the pictures want turn 1 at once, and silent. Its doc
  comment names both as choices.
- One function that builds `Preparations` from the campaign, the chapter
  and the battle, used by the resume and `start_battle`. The resume then
  still calls `setup.prepared_as(…)` on the result.
- `FlowScreen`'s `rewards` field and accessor go. `won` keeps the value
  local for the results screen; the test reads the same two numbers from
  the results screen, or their effect from the campaign.
- In `crates/ui/src/flow/tests.rs`, the doc comment of `bonded_army`
  sits on the test above it
  (`the_campaign_takes_in_lessons_that_changed_without_growing`): move
  it back.

**Out (do not do):**
- Changing what the Options screen offers, or when a switch to Casual
  is allowed (0805, 1171).
- 0927's option B, which may open the Classic → Casual switch at the
  start of a battle that has no Preparations. Either order: if 0927
  lands first, this ticket routes that switch through its one place
  too; if this ticket lands first, 0927 uses it.
- Showing the opening notes or playing music in `start_on_battle`.
- The save format (`Campaign` keeps its mode: it is what a save holds).

## Implementation steps

1. **Read** `flow.rs` (`take_in`, `sync`, `restart`, `fight`,
   `prepared`, `picked_element`, `won`, the
   two `BattleScreen::start`/`resume` chains), `game.rs`
   (`start_on_battle`), `preparations.rs`
   (`switch_to_casual`, `uncovered`, anything that reads
   `prep.setup.mode`), `screen.rs` (`campaign_mode`, the switch), and the
   tests of the switch in `crates/ui/tests/it/options.rs`
   (`classic_switches_to_casual_at_preparations_and_never_back`,
   `a_switch_at_the_first_preparations_starts_the_battle_in_casual`).
2. **Tests first.** The two tests above already pin a new battle. Add the
   resumed one: suspend a Classic battle, `Continue`, Restart Battle (it
   goes back to Preparations; the switch is closed inside a battle),
   switch to Casual in Options, `Fight!` → the battle is Casual, and so is
   the campaign a save would hold (`campaign_now`). And one that fails
   today: `start_on_battle(ctx, "test_escape")` (its file sets
   a `place_name`), then the map menu's Objective: the box names that
   place.
3. Move the write to where the battle starts; delete the other two.
4. The dressing function; all three sites call it. Then the
   `Preparations` function, and `rewards` goes.
5. Run the flow tests and the Chapter 1 playthrough tests unchanged.

Expected size: about 60 production lines changed, net fewer.

## Acceptance criteria

- [ ] Outside tests, `grep -rn "setup.mode = " crates/ui/src` finds one
      line (two today).
- [ ] Step 2's Casual tests pass, before and after.
- [ ] `grep -rn "\.with_place_name(" crates/ui/src` finds one call (two
      today, both in `flow.rs`), in the dressing function, wherever that
      lives.
- [ ] A battle with a `place_name` opened through `start_on_battle` shows
      it in the objective box; no bench budget or Guides picture test
      moves for another reason than that text.
- [ ] `Preparations {` is built in one place in `flow.rs`, and
      `FlowScreen` has no `rewards`.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `crates/ui/tests/it/options.rs` (the switch to Casual on a
  resumed battle; the two on a new one stay unchanged); a test of `start_on_battle`'s objective box
  beside its other tests in `crates/ui/src/game.rs`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
