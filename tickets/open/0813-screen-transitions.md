---
id: "0813"
title: Transitions between screens (title, scenes, battle)
type: feature
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0801"]
nick_input: decision
completed:
---

# 0813 — Screen transitions

## Context

Screens replace each other instantly: title → New Game's questions →
chapter card → scene → battle → results → scenes → save prompt. Only the
music fades (0212).

The engine at the pin can already play a transition: a screen calls
`Ctx::transition_look(look)` in the update that changes the screen, with a
`TransitionLook`: `Cut`, `Fade` (through a color), `Wipe` (from an `Edge`)
or `Dissolve` (a fine 4 × 4 pattern of cells). It covers cells, rectangles
and sprites, drops presses while it plays, and works on the Playdate
(`cargo shuyi docs transition`). No code of the game calls it yet. So this
ticket is Nick's choice of look, plus one small function that asks for it.

How screens change is look and feel, so Nick decides; don't add a
transition as if it were decided.

Amended 2026-12-22 (full audit): the scope and tests that asked for the
transition itself to be built are gone, because the engine has it
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

**Decision** with the `ask-nick` skill, before building. Show each option
moving, in the picture look, made with the engine's real looks on the real
screens (step 1).

Question 1, the look:

- **A. Cut** (today). Fastest; the change from a talk to a battle is abrupt.
- **B. Fade through black**, about 0.4 s in all (*tunable*). Quiet, and the
  same as the fades already decided. Many in a row feel slow.
- **C. Wipe** from one edge. Livelier; it draws attention to itself in a
  sad scene.
- **D. Dissolve**: the new picture shows through in small squares. A retro
  look; busy between two detailed pictures.
- **E.** Describe your own.

Recommendation: B, only between big steps.

Question 2, where: at every change of screen, or only between big steps
(title ↔ story, scene ↔ battle), with a cut between menus and questions.

If he picks A, record it and close the ticket with no code.

## Scope

**In:**
- One function in the game's `ui` crate that maps a kind of change (title to
  story, scene to battle, battle to what follows, anything else) to a
  `TransitionLook`. Its time is halved when `anim_speed` is Fast
  (`AnimSpeed::factor`, 0805).
- Calling it where the flow changes screens (step 3).
- The choice in `docs/design/look-and-feel.md`.

**Out (do not do):**
- Any blend, clock or input lock of the game's own, or an engine change. If
  Nick describes a look the engine lacks, stop: that needs an engine change
  (Nick's OK first, the `engine-change` skill).
- The fades `look-and-feel.md` already decides stay as they are: Game Over,
  the field darkening after a won battle, the title menu into the opening
  cinematic. A change into one of these stays a cut, so two fades never
  play one after the other.
- Transitions inside the battle screen: phase banners, fights, and the talks
  that open over a battle.
- The chapter card's own look (0812), and what stands behind New Game's
  questions (0860).
- A setting that turns motion off (0093). The engine already plays a cut
  when idle motion is off, and once 0093's setting exists it plays a wipe
  or a dissolve as a fade of the same length for a player on
  `Motion::Reduced` (engine 4153, in the pin). A fade plays as asked. So
  nothing is built here for it.

## Implementation steps

Expected size: about 50 production lines and 80 of tests.

1. Make the mockups. In a throwaway edit (never committed), call
   `ctx.transition_look(…)` in `Flow::push_next`, and render the moments with
   `cargo shuyi frame-png` (`--every`, `--count`): title to New Game, scene
   to battle, battle to results. Turn the frames into an animation per
   option. They hold bought art: they go in the private repository's
   `pictures/`, never here (ADR-0146).
2. Ask; record the answer in `look-and-feel.md`.
3. Write the function and call it. In `crates/ui/src/flow.rs` every screen
   of the campaign is opened by `push_next`, called from `update` (the first
   one) and `uncovered` (the rest). In `uncovered`, keep `self.stage` from
   before `advance`: the pair (old `Stage`, new `Stage`) is the kind of
   change. With no next screen, `push_next` pops to the title.
   `TitleScreen::open` (`screens/title.rs`) opens the flow from the title.
   Ask for one look per change: if two are asked for, the last one plays.
4. A won battle is followed by `Stage::Results`, then the victory scene
   whose field darkens by itself: that second change stays a cut.

## Acceptance criteria

- [ ] Nick's choice, for both questions, is in `look-and-feel.md`.
- [ ] Each kind of change he named plays the look he picked, and every other
      change is a cut.
- [ ] With `anim_speed` on Fast the look takes half the time.
- [ ] With idle motion **on**, a Confirm pressed during the transition does
      nothing on either screen, and the next screen is there when it ends.
- [ ] Game Over, the darkening after a won battle and the title's cinematic
      look as before.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the function's look and time for each kind of change, at Normal and
  at Fast.
- Integration: one Harness test with `h.ctx_mut().idle_motion =
  IdleMotion::On`. First assert that a look is playing
  (`Game::transition()` is `Some`), then press Confirm, then step past its
  end. A Harness has idle motion off by default and plays every look as a
  cut, so without this the test proves nothing.
- The existing flow tests pass unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
