---
id: "1517"
title: "V puts Vix's box away to one line and brings it back"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1518"]
blocks: ["1064"]
nick_input: decision
completed:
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

- [ ] V puts a lesson's box away and back; ticks made while put away
      show in the strip's count (an integration test through the
      harness, reading the view).
- [ ] V puts a tip away; F then acts on the map, not the tip; V shows
      the tip again and F closes it as seen.
- [ ] A tip put away whose moment ends is unseen and fires again later.
- [ ] The help bar names the key through the keymap; rebinding it in
      Options changes the help bar (a test).
- [ ] `frame-png` pictures of the strip (lesson and tip) in the PR.
- [ ] `docs/design/tutorial.md` describes it.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (A control on an existing box: no GDD change.)
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the toggle on the lesson and tip state; the strip's rect.
- Integration: harness runs of the cursor lesson put away and ticked,
  and of a tip put away and its moment passing.
- Look: the strip's face at 1×, its text and key.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
