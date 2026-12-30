---
id: "1434"
title: "Decide: the forged weapons' traits"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0086"]
nick_input: decision
completed:
---

# 1434 — Decide: the forged weapons' traits

## Context

Ticket 0087 (2026-11-30) decided forging (`docs/design/weapons-and-items.md`,
*Forging*): a beast's materials forge a base weapon into one with **traits**,
each a thing the weapon does, never a bare number; Iron and Steel hold one
trait, the next tier two, the top tier three. (A beast's element also came on
top; it is gone with the element system, 1768.) Nick on the list:

> "this needs its own design ticket, we're asking too many questions in
> one ticket. You can start that design ticket with this list and we can
> grow or cut as we work thru that ticket."

And earlier (2026-11-16): "we shouldnt go overboard with [traits] or else
we turn from SRPG to looter".

The list 0087 showed him (numbers tunable), without its first two, Rime and
Ember, which laid frost and fire on tiles and went with the element system
(1768):

1. **Shove:** a hit pushes the target one tile away, if the tile is free.
2. **Reach:** a melee weapon also strikes at range 2.
3. **Beastbane:** effective (×2 might) against beasts' parts.
4. **Sunder:** a hit lowers the target's Def by 3 until the end of its next
   phase.
5. **Leech:** the wielder heals a quarter of the damage dealt.
6. **Riposte:** when attacked, strikes first (like FE's Vantage).
7. **Mark:** the target is easier to hit (+15 hit for everyone) until its next
   phase.
8. **Swift Step:** after attacking, the wielder can move 2 more tiles (like
    FE's Canto).
9. **Far Counter:** counters at range 1–2.
10. **Hush:** the target can't counter this attack.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): this waits for 0086
(timed presses), because two traits change who strikes or counters, and
**seven of the ten repeat something that is built**
(`docs/design/combat-arts.md`; Shove also in `progression.md`):

| Trait | What it repeats | What that costs or adds today |
| ----- | --------------- | ----------------------------- |
| Riposte | the sword art **Riposte**: same name, same effect | rank C, 4 durability, a stance |
| Far Counter | the spear art **Spear Wall**: counters at range 1–2 | rank B, 4 durability, a stance; its counters also get hit +15 |
| Hush | the sword art **Guard Break**: no counter | rank D, 4 durability; also hit +10 |
| Mark (+15 hit) | the bow art **Marked Shot**: hit +20 and crit +10 | rank A, 6 durability |
| Sunder (Def −3) | the bow art **Rending Arrow**: Def −5 for the same time | rank C, 4 durability |
| Shove | the Grappler's active **Shove** | an action, 8 uses a battle |
| Reach | the arts **Long Thrust** (spear) and **Hurl** (axe): range 1–2 | ranks C and B, 3 and 4 durability, hit −10 |

A trait would give the same thing free, on every hit. Beastbane, Leech and
Swift Step have no direct copy among the arts. They were not compared with
every class passive: step 1 does that.

## Nick input

**Decision** (`ask-nick`): grow or cut the list, and settle each trait's
numbers and limits as player situations with an example. Check each against
what exists (weapon kinds' own traits, Combat Arts, skills, 0086's timing) so
no trait copies one, and against the slots by tier (which traits stack, which
may share a weapon). Mockups where a trait shows on screen (the forecast, the
unit info).

**The first question is the overlap**, with the table above. Example: a
forged axe with Hush would stop every counter for free, while a sword
fighter pays 4 durability for each Guard Break.

- **A. A trait may repeat an art, weaker and always on**, as Mark's +15
  beside Marked Shot's +20. Downside: Riposte, Far Counter and Hush are yes
  or no, so they have no weaker version without a new limit.
- **B. A trait may only strengthen the matching art when it is used** (Guard
  Break costs less, Marked Shot lasts longer). Downside: such a trait does
  nothing on a weapon whose wielder can't use that art.
- **C. Drop the seven repeats** and grow the list from things no art does.
  Downside: only three traits are left until new ones are found.
- **Or describe your own.**

*Recommendation:* C, then A for any repeat he wants back: a forged weapon
should do something new. Say that new traits are needed either way, and that
nothing now ties a trait to its beast's theme (frost, fire): what a frost
wyrm's weapon does is open. *Cost:* A and C about the same per trait (1099
builds them); B needs a hook in each art. Whatever he picks, the Riposte trait
needs another name if it stays, because the art keeps it.

## Scope

**In:**
- The trait list and each trait's rule in `weapons-and-items.md`,
  *Forging* (*Traits*), every number *tunable*, with Nick's words.
- Which traits a weapon kind can take, if any limit (a bow with Reach?).
- Bring 1099 (forging's rules), 1275 (the forge screen) and 1276 (the
  grinder bot) in line.

**Out (do not do):**
- Building anything (1099).
- Whether an art or a class skill pushes on a hit, and what happens when the
  tile behind the target is taken: 1699. A Shove trait uses its rule; if this
  ticket is answered first, 1699 starts from the rule given here.
- The beasts' materials and which beast gives which trait (each beast's
  content ticket, 1280 for the frost wyrm).

## Implementation steps

1. Read `weapons-and-items.md` (*Weapon types and traits*, *Forging*),
   `combat-arts.md`, `progression.md` (*Skills*), `magic.md`, `beasts.md`, and
   0086's answers.
2. Run the questions with `ask-nick`: the overlap first, then each trait
   that is left, at most three questions a message.
3. Write the docs and the follow-up changes, and move this ticket to
   `done/` in the same PR.

## Acceptance criteria

- [ ] `weapons-and-items.md` has the trait list with Nick's words and
      each trait's rule.
- [ ] The overlap's answer is recorded, and no trait shares its name with an
      art or an active.
- [ ] 1099, 1275 and 1276 match the answers.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
