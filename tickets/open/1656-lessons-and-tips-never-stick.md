---
id: "1656"
title: "Lessons and tips: no lesson holds the turn on something the player can't do, and Reset tips works in a battle"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1656 — Lessons and tips: no lesson holds the turn on something the player can't do, and Reset tips works in a battle

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). An open lesson
refuses End turn until its items are ticked (`LessonState::holds_turn`), so
an item nobody can do blocks the player. Five faults, all under
`crates/ui/src/screens/battle/` (rules: `docs/design/tutorial.md`):

1. **An action with no key.** 1545 leaves out an item whose key is unbound,
   but only for `DoneWhen::Pressed`, and only once, when the lesson queues
   (`unbound` and `Waiting::new`, `lessons.rs`).
   - The zoom lesson (`ZoomedOut`, `ZoomedIn`) and the rewind lesson
     (`RewindOpened`, `RewindClosed`) are never checked. Zoom map and Rewind
     are optional keys, and the map menu has neither.
   - Chapter 1's first lessons queue together on turn 1, so a key cleared
     during the keys lesson, which sends the player to Options, is missed.

   To see it: start `ch01` with lessons on; during the keys lesson clear
   *Zoom map* in Key bindings; go on to the zoom lesson. Expected: it is
   left out. Actual: both items say `! not mapped` and End turn is refused.
2. **Units that are no enemy.** `reaches_enemy` (`doable.rs`) counts any unit
   that isn't the player's: a green ally, a neutral villager, an enemy
   unseen on a dark floor. With only such a unit in reach the Attacking
   lesson opens, can't be done and holds the turn; on a dark floor it also
   gives the hidden enemy away. No shipped battle has this today.
3. **Reset tips in a battle.** `TipState` (`tips.rs`) loads the seen tips
   once and keeps them, while Options only deletes the saved list. After
   map menu > Options > Reset tips, the old tips stay away in that battle,
   and the next new tip writes the whole old list back.
4. **The low-HP tip.** `note_low_hp` (`triggers.rs`) keeps the first unit
   seen at half HP. If it falls before the tip can show, no other hurt unit
   brings the tip for the rest of the battle.
5. **A put-away tip hides the cursor.** A lesson's strip moves to the
   bottom of the map when the cursor is under it (`lesson_at_bottom`,
   `glyph.rs`); a tip's strip always stays at the top left
   (`rect_in`, `crates/ui/src/tips/glyph.rs`).

## Nick input

None. The rules stay as `tutorial.md` has them; these are cases they miss.
Verified by the tests below and `cargo shuyi frame-png`.

## Scope

**In:**
- The five fixes, and `tutorial.md`'s line on an item whose key is unbound
  (*Putting Vix's box away*).
- Guides (`guides.rs`), which leaves out items by the same function.

**Out (do not do):**
- Any tip's or lesson's words, voice, order or trigger, and `lessons.ron`.
- The box shown whole: it takes the keys and stays at the top (1518).
- The end-of-lessons box's rules, but for the count in step 2.
- The title, its cinematic shots and the debug tools: they show no lesson
  or tip strip. The Playdate's battle skin paints tips with the same
  function, so it follows fix 5.

**With 1062** (the Playdate's words; it took over 1060), either order: it
keeps 1545's rule, so there too a `Pressed` item with no button is left
out, never ticked from the map menu. The rewind lesson must stay on the
Playdate, where the crank (`RewindBack`) does it and `Rewind` has no button.

## Implementation steps

Expected size: about 90 production lines.

1. **What can do an item.** Replace `unbound` with a function that maps a
   `DoneWhen` to the actions that do it: `Pressed(a)` is `a`; `ZoomedOut`
   and `ZoomedIn` are `ZoomMap`; `RewindOpened` and `RewindClosed` are
   `Rewind` or `RewindBack` (the Playdate's crank). Everything else can
   always be done as far as keys go. An item is left out when it has such
   actions and `ctx.keymap.has_input` finds none on `ctx.device`.
2. **Work it out again**, for waiting and open lessons, whenever the keymap
   or the device in use may have changed; every `LessonState::absorb` will
   do, as the lists are short.
   - Keep the items' order, which was 1545's reason to decide once: an
     item left out hides, and comes back in its place.
   - `Waiting::ticked` starts as a copy of `hidden` today. Keep the two
     apart, so an item that comes back is unticked unless the player did it.
   - An open lesson whose shown items are all ticked, at least one of them
     by the player, is done, as when its last item ticks (`tick`).
   - Closing a lesson as done writes to the campaign, so `absorb` and its
     callers (`Guide::absorb_lessons`, `BattleScreen::take_in_lessons`)
     take `&mut Ctx`.
   - `settle_when`'s `stuck` and `tick`'s "all ticked" read `ticked` alone
     today: with the two lists apart, both must skip hidden items.
   - A lesson with no item to show leaves the queue and isn't done; its
     trigger may start it again.
   - `end_due` doesn't wait for a lesson with no item to show, as it
     doesn't wait for zooming under a look that can't zoom.
3. **Enemies.** In `reaches_enemy` count a unit only if
   `Faction::Player.is_hostile_to(u.faction)` and
   `state.sees(Faction::Player, u.pos)`. The trigger, the forecast, arts and
   swap checks all use it. A beast still counts.
4. **Reset tips.** When the battle is back on top (`Guide::uncovered`), let
   `TipState` forget its loaded list, so the next `absorb` reads storage.
5. **Low HP.** In `note_low_hp`, pick again when the kept unit is gone or
   at 0 HP. A unit healed or rewound since still counts (1311).
6. **The strip.** Give `TipView` the tile it must not hide, as an option
   (`TipScreen`, outside a battle, has none), and fill it from the cursor as
   `lesson_view` does. A tip put away picks top or bottom with
   `clear_at_bottom`, in both battle skins.

Write each test first and see it fail.

## Acceptance criteria

- [ ] With Zoom map, or Rewind, unbound, its lesson never opens; with the
      key cleared while the lesson is open, the lesson closes and End turn
      works.
- [ ] On the default bindings every lesson is as before (existing tests
      and snapshots unchanged, but for what
      `an_item_whose_key_is_unbound_is_left_out` reads from `ticked()`).
- [ ] With only a green or neutral unit in reach, or an enemy out of sight,
      the Attacking lesson and tip don't show.
- [ ] After Reset tips in a battle, a tip seen before shows again there.
- [ ] The cursor is never under a put-away tip's strip.
- [ ] `tutorial.md` says that a left-out item is judged by the keys as they
      are now, for zooming and Rewind too.
- [ ] The ticket changes no game system: no GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- `lessons.rs`: zoom and rewind items with no key; `RewindBack` alone keeps
  the rewind items; a key cleared while the lesson waits, and while open
  with nothing ticked and with one item ticked; the key bound again (same
  order, unticked); a switch to a pad without the button.
- `lesson_tests.rs`: End turn works after the key is cleared under an open
  lesson.
- `doable.rs`: an ally, a neutral unit, an enemy unseen on a dark map, and
  a beast.
- `tip_tests.rs`: see a tip, cover the battle, `reset_tips`, uncover: the
  trigger shows it again, and storage then holds only tips shown since. A
  hurt then fallen, B hurt: the low-HP tip shows;
  `the_low_hp_tip_waits_for_no_unit_dead_since` still passes.
- `put_away_tests.rs`: the strip's place with the cursor under it and
  beside it, in the picture look and the glyph look.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
