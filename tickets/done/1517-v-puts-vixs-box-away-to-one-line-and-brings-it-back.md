---
id: "1517"
title: "V puts Vix's box away to one line and brings it back"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["1518"]
blocks: ["1064"]
nick_input: decision
completed: 2026-12-15
---

# 1517 — V puts Vix's box away to one line and brings it back

## Context

Nick, 2026-12-14, with 1518's request: "we should have a keybind to
minimize her text without outright skipping it". Today a tip closes
with Confirm or Cancel (0495, "modal but safe") and a lesson's box stays
over the map until it is done; nothing shrinks either.

## Nick input

**Decision** (2026-12-14, question pop-up, mockups of a one-line box
over the map and in the side panel): **V**, "and probably show her face
in a small way in the more hidden view". So:

- A new action, *Put away the guide* (name it in the keymap's style,
  e.g. `GuideToggle`), default **V** in both layouts (right and left; V
  is free in both), shown in the help bar while her box is up.
- Put away, her box is **one small strip**: her face small (the head,
  ears to chin, at 1× as in 1518's strip, about 3 rows tall), the
  topic's title, "x of y done" for a lesson, and the key to show it
  again. The same key brings the full box back.
- Put away is **not skipping**: the lesson keeps ticking (its count in
  the strip changes), and nothing is marked seen or done by putting it
  away.

*Claude's starting rules* (tunable):

- **A lesson** stays put away until V, or until it is done; the next
  lesson opens in full (new words deserve a look).
- **A tip** put away gives the battle its keys back (0495's modal rule
  only holds while it is shown in full); its strip waits until V shows
  it again (then Confirm or Cancel closes it as before) or its moment
  ends, and then it is unseen and comes again the next time its trigger
  fires (1292's rule).
- The controller: a free button if there is one (the keymap's pad
  bindings), else none and the ticket says so; the Playdate: none (its
  box is text, 1058).
- The strip sits where the full box would (1518: top, or bottom when
  moved out of the cursor's way), at the left of the map, as narrow as
  its text.

Verified by tests and `frame-png` pictures (picture look) of a lesson
and a tip put away and shown again. What is left to judge by playing
goes on the Act 1 playtest's checklist (1064).

## Scope

**In:**
- The action in `crates/content/src/keymap.rs` / `assets/data/keymap.ron`
  (both layouts), following the `keyboard-input` skill (never a key in
  game code; the help bar names it through the keymap).
- The put-away state on the battle's tip/lesson state (`crates/ui/src/
  screens/battle/`: the lesson and tip modes), the view's flag, and the
  strip's paint in both looks (`crates/ui/src/tips/glyph.rs` and the
  picture look's).
- The help bar entry while her box (full or put away) is up.
- Options' key-binding screen lists the action (it lists the keymap's
  actions; check it shows).
- `docs/design/tutorial.md`: a section *Putting Vix's box away*; the
  controls list in the design docs that lists the battle's keys.

**Out (do not do):**
- 1518's strip layout (done first).
- A setting to start every box put away, or hiding her for the whole
  battle; Tutorial levels (None/Light/Full) stay as they are.
- Guides and the Playdate.

## Implementation steps

1. Read the `keyboard-input` skill; add the action and its default keys;
   `cargo shuyi lint` (SH2101) stays clean.
2. Battle state: a `guide_put_away: bool` beside the open lesson/tip;
   the toggle in the battle's input handling before the tip's modal
   catch, so V reaches it while a tip is up.
3. The tip's modal rule: put away → the battle handles the keys; the
   tip's moment ending drops it unseen (1292).
4. Views: `LessonView`/`TipView` carry `put_away`; the skins paint the
   strip.
5. Tests (below), pictures, docs.

## Acceptance criteria

- [x] V puts a lesson's box away and back; ticks made while put away
      show in the strip's count (an integration test through the
      harness, reading the view).
- [x] V puts a tip away; F then acts on the map, not the tip; V shows
      the tip again and F closes it as seen.
- [x] A tip put away whose moment ends is unseen and fires again later.
- [x] The help bar names the key through the keymap; rebinding it in
      Options changes the help bar (a test).
- [x] `frame-png` pictures of the strip (lesson and tip) in the PR.
- [x] `docs/design/tutorial.md` describes it.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (A control on an existing box: no GDD change.)
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the toggle on the lesson and tip state; the strip's rect.
- Integration: harness runs of the cursor lesson put away and ticked,
  and of a tip put away and its moment passing.
- Look: the strip's face at 1×, its text and key.

## Completion notes

- **The action**: `GuideToggle` (*Put away the guide*), `v` in both
  layouts, optional (Nick's rule in `controls.md`: only the cursor,
  Confirm, Cancel and End turn are required); on a controller the right
  stick's press, the one button no action had; none on the Playdate (the
  Playdate's Key bindings screen leaves it out, `NOT_ON_THE_PLAYDATE`).
  The Key bindings screen lists it among the optional actions (its
  snapshots updated).
- **The state**: the tip state keeps the trigger of the tip put away
  (`TipState::toggle_tucked`); the lesson state a flag that holds while
  the lesson stays open (`LessonState::toggle_tucked`, cleared when the
  next one opens). In code it is "tucked", since lessons already say
  "put away" for one taken out of play for the turn. The guide tells the
  tip whose box is up (`tip_up`, whole or put away) from the one shown
  whole (`shown_tip`, which takes the keys, holds the AI's phase and
  names the close hint); the key goes to `Guide::take_key` first, ahead
  of the tip's modal catch.
- **Unseen**: a tip is saved as seen once on screen (0467), so putting it
  away forgets it again (`tips::forget_seen`, which rewrites the list
  under `TIPS_SEEN_KEY`, one id a line as the engine documents it: the
  engine's `TipsSeen` can mark a tip but not forget one). Shown whole
  again, it is seen again.
- **Its moment**: put away, a tip leaves the queue unseen when the kind
  of mode changes (1292's rule) or its strip leaves the screen (a screen
  over the battle); under the battle's own pages (info, map menu) it
  waits, as queued tips do. A state trigger that still holds (the
  battle's first turn) queues it again at once, so it comes back whole in
  the new mode: 1292's "the next time its trigger fires".
- **The look** (`tips/glyph.rs`, both looks): the strip at the map's left
  edge where the box would be, as narrow as its line; her head is the
  bust's top 48 pixels at 1× (`portrait::draw_portrait_top`, one sprite);
  the heading highlighted, the count and `v show` dimmed; no name tab,
  picture or checklist. A lesson's strip moves to the bottom only when
  the cursor's tile is under it, columns included (the whole box spans
  the map, so for it nothing changes).
- **Help bar**: `v put away` while her box is shown whole, `v show` while
  it is put away, after the screen's own hints; none when the action has
  no key or button.
- **Pictures** (picture look, Chapter 1, cropped to the box and the help
  bar): `docs/img/1517-lesson-whole.png`, `1517-lesson-put-away.png`
  (2 of 4 ticked while put away), `1517-lesson-back.png`,
  `1517-tip-whole.png`, `1517-tip-put-away.png` (the help bar the map's
  again), `1517-tip-back.png`. The tip is *Skills*, the first one
  reachable after turn 1's start lessons.
- **Tests**: `screens/battle/put_away_tests.rs` (the cursor lesson put
  away and ticked through the Harness; a tip put away, Confirm on an
  enemy, brought back and closed; its moment passing; a page and a screen
  over it; the key before a box is drawn; rebinding), unit tests on both
  states, and look tests of the strip (`tips/glyph.rs`), with every
  lesson and tip of the game checked to fit its strip in both rooms.
- **Deviations**: none of the plan's substance. Two controller tests used
  the right stick's press as "a button bound to nothing"; they use the
  left one now.
- **Engine friction:** estimate 290 production lines, measured 250
  (0.9×); signals: workaround yes (small: forgetting one seen tip
  rewrites the engine's list, which has no call for it), third copy no,
  budget no.

GDD: no system change (a control on an existing box).

### For the Act 1 playtest (1064)

- Does V putting Vix's box away to one line feel right, and is her head
  in the strip big enough?
- *Claude's starting rule:* a lesson stays put away until V or until it
  is done; the next lesson opens whole.
- *Claude's starting rule:* a tip put away gives the battle its keys
  back and isn't seen; when its moment ends it comes again the next time
  its trigger fires, which for a trigger that still holds (the first
  turn's *Your move*, a unit with skills) is at once, whole, in the new
  moment. Watch whether that feels like the tip "coming back".
- *Claude's starting rule:* her voice goes on while her box is put away.
- *Claude's starting rule:* on a controller the right stick's press puts
  her box away.
