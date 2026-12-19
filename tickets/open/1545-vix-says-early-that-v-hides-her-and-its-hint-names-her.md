---
id: "1545"
title: "Vix says early that V hides her, and its hint names her"
type: tuning
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"] # a first-time player of Act 1 should know they can hide her box
nick_input: none
completed:
---

# 1545 — Vix says early that V hides her, and its hint names her

## Context

1517 (done 2026-12-15) added **Put away the guide**, V in both layouts:
it shrinks Vix's tip or lesson box to one strip and brings it back
(`docs/design/tutorial.md`, *Putting Vix's box away*). The help bar
names it `v put away`, and `v show` while the strip is up
(`assets/lang/en/ui.ron`, `battle.hint.guide_away` and
`battle.hint.guide_back`); Options' key-binding screen lists it as
*Put away the guide* (`key_bindings.action.guide_toggle`).

Nick, 2026-12-19, after playing: "Vix's V tooltip is not clear... and
she should tell you early on you can hide her with V". *Put away* names
no object: it reads as putting away whatever is selected, not her box.
And nothing tells the player the key exists except that hint.

## Nick input

None to start. His note sets the goal; the words below are *Claude's
starting rules* (tunable, flag them in the PR, not to be read as his
words):

- The hint says what it hides: `v hide Vix` while her box is up and
  `v show Vix` while it is put away. Options lists the action as
  *Hide or show Vix*.
- She tells the player early by having them do it: the **Played on the
  keys** lesson (`keys`, Short, opens at Chapter 1's start, beside
  *Moving the cursor*) gets a second item, "Hide my box and bring it
  back: {GuideToggle}", ticked by pressing it (`Pressed("GuideToggle")`).
  Short sees it as well as Full, so a strategy-RPG player who skips the
  basics still learns it. Nothing changes how putting away works.
- Where `GuideToggle` has no key (rebound to nothing, the Playdate's
  keymap), the item is left out, as an item whose key is unbound is
  today; if that rule doesn't exist, the lesson leaves the item out when
  its action is unbound, and the lesson needs only the other item.

How it is verified: snapshot tests and `cargo shuyi frame-png` pictures
(picture look) of the hint in both states and the `keys` lesson with its
two items. What is left to judge by playing (whether players notice it)
goes under `### For the Act 1 playtest (1064)` in the Completion notes.

## Scope

**In:**
- `assets/lang/en/ui.ron`: `battle.hint.guide_away`,
  `battle.hint.guide_back` and `key_bindings.action.guide_toggle` reworded
  as above; the other languages' keys follow the repo's rule for a
  changed English string (look at how an earlier reworded hint was
  handled, e.g. `git log -S` on one, and do the same).
- The `keys` lesson's new item, in the public stand-in
  `assets/data/lessons.ron` **and** the game's own file in the private
  repository's `content/` (the `content-change` skill: a private PR and
  its pin file in this PR). Item labels are plain instructional words,
  allowed during the writing pause (`story-writing` skill); Vix's spoken
  `text` line is **not** changed (it is voiced, and a script line).
- Whatever makes an item with an unbound action drop out, if that isn't
  already so (check `crates/content/src/lesson.rs` and the lesson view in
  `crates/ui/src/screens/battle/guide.rs`).
- `docs/design/tutorial.md`: *Putting Vix's box away* gets the new hint
  words and a line that the `keys` lesson teaches it; *The lessons*'
  list names the new item.
- Snapshot updates for every box and help bar that shows the hint
  (grep the snapshots for `put away`).

**Out (do not do):**
- How putting away works (1517's rules), the strip's look (1518).
- A tip or lesson of its own for the key; a setting to start her boxes
  hidden.
- Vix's spoken lines, voice clips (0766, the writer).
- The elements' lessons (1478).
- The Playdate (no key there; its box is text, 1058), the title's
  cinematic and the debug tools: they don't draw this hint.

## Implementation steps

Expected size (ADR-0092): about **20 production lines** beside the data
and words (the unbound-item rule if it is missing); PR about 300 with
the snapshots excluded, the docs and this file.

1. `cargo shuyi private-assets` first; read `tutorial.md` (*The lessons*,
   *Putting Vix's box away*) and the `keyboard-input` skill (the hint names
   the key through the keymap, never a literal V).
2. Reword the three strings.
3. Add the item to `keys` in both lesson files; check the box still fits
   (labels at most 56 characters, `lessons.ron`'s header).
4. Check what an item with an unbound action does; make it drop out if
   it doesn't, with a unit test.
5. A scripted test: Chapter 1's start at Short, the `keys` lesson shows
   both items, V puts the box away and the item ticks, V brings it back.
6. Update the snapshots; `frame-png` pictures in the PR.

## Acceptance criteria

- [ ] The help bar reads `{GuideToggle} hide Vix` / `{GuideToggle} show
      Vix`, and Options lists *Hide or show Vix* (snapshots).
- [ ] At Full and Short, Chapter 1's `keys` lesson has the new item, and
      pressing the key ticks it (a scripted test).
- [ ] With the action unbound, the item is not shown and the lesson can
      still be done (a test).
- [ ] `tutorial.md` says both.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: an unbound item drops out (if new code).
- Integration: the `keys` lesson ticks on the key, at Short.
- Snapshot: the hint in both states, the lesson box, the key-binding
  list.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
