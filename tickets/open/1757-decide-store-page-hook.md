---
id: "1757"
title: "Decide: which moment of its own leads the Steam page, and whether the page waits for it"
type: design-decision
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1757 — Decide: which moment of its own leads the Steam page

## Context

Found by the full audit of 2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md)).

The launch research
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md))
found that about 12 of 17 successful small games had a hook a stranger could
see in a 5–30 second clip. It leaves open which one leads for us, "chosen on
how it looks in a 10-second clip". No ticket asks that: 0939 puts the hook
out of scope, and 0942 opens the trailer on a hook "if one is decided and
built", else on a close-up, a critical hit or a death, which other games of
the genre show too.

Nick chose the game's long-term hook on 2026-11-16: legendary beasts, on top
of elements, timed presses and Steal the Turn (`docs/ROADMAP.md`, *The
storefront hook*). This ticket doesn't reopen that. It asks **which piece of
it the first page shows**, because the pieces are at very different distances
(open tickets on 2026-12-22, following `blocked_by` and every other ticket's
`blocks`; recount them when asking):

| Moment | Built | Still open before it can be filmed in the real game |
| ------ | ----- | --------------------------------------------------- |
| The battlefield reacts | element tiles, marks, their look, kegs (1091, 1439, 1440, 1443) | 1651, then 1653 (damage and keg blasts are not drawn outside a fight yet); 1444, which puts them in Act 1's battles, has 15 open tickets under it, those two included. All are before the Act 1 playtest (1064) anyway |
| Steal the Turn | nothing | four, one after another: 0086 (Nick's rules), 1092, 1093, 1094. None is before 1064 |
| A beast's part breaks off | the Beast Phase (1095) | 1704 (Nick's), 1096, 1098, and 1097 for the combat frame; then a beast with its art and lair, 1280, which has 20 open tickets under it, Steal the Turn's four included |

## Nick input

**Decision** (`ask-nick`), asked **together with 0939**, on one private page
of short looping mockups in the picture look, about 10 seconds each. Each is
shown twice: large, and about 300 pixels wide. No sound, since that is how a
shopper first meets it.

**Question 1: which moment leads the page?**

- **A. The battlefield reacts, like Divinity: Original Sin 2.** Water, oil,
  fire and a powder keg meet, and one action sets off a chain across the
  map. There, surfaces that combine are what players show each other. *Good:*
  the rules are built, and the rest is work Act 1 needs anyway. *Bad:* it happens on the map, where things are small, so
  it may not read at 300 pixels; and Divinity and Baldur's Gate 3 are known
  for it already. *Cost:* nothing beyond Act 1's own tickets, but the page
  can't show it before 1444. It is one planned chain, not a
  spreading wildfire, which Nick turned down.
- **B. Steal the Turn, like the parry in Expedition 33.** A
  perfect parry in the close-up, the world drains to gray, and one of your
  units moves in the enemy's turn. *Good:* large on screen, and the freeze
  is the game's own. *Bad:* a silent clip has to explain that it is the
  enemy's turn, and the rules aren't decided. *Cost:* 0086, then three build
  tickets, all on top of Act 1's.
- **C. A beast's part breaks off, like Monster Hunter.** The part falls and
  becomes ground to walk on. *Good:* the biggest picture of the three. *Bad:*
  the furthest away, and it needs a beast's art from a pack. *Cost:* one
  decision and three build tickets for the rules and the look, then the first
  beast itself, about 20 tickets in all.
- **D. Nothing new for the first page.** It opens on Chapter 1's fights and
  story and is recut later. *Good:* no wait. *Bad:* the page's first day,
  when the trailer is first posted, shows nothing only this game has.
- **Or describe your own**, or a mix ("A now, B in the first recut").

*Recommendation:* A leads the first page, because its rules are built and Act 1
brings the rest, and B is built next for the first recut. If A's small mockup doesn't read, say so and
recommend B instead.

**Question 2: does the page wait for that moment?**

- **A. It goes up on 0939's date without it**, and the trailer is recut when
  the moment is ready. *Bad:* the first day is spent on a weaker page.
- **B. It waits until the moment is filmed.** *Bad:* wishlists start later,
  and for Steal the Turn or a beast the wait is long and can't be promised.
- **C. It waits, but only until a date he names**, then goes up with what
  there is.
- **Or describe your own.**

*Recommendation:* C if he picks the battlefield, A for the others. If he keeps
the page after the Act 1 playtest (0939's question 2), the battlefield is ready
by then and this question falls away for it.

## Scope

**In:**
- The mockups, the two questions, and the answers in the private
  `assets-private/launch/plan.md`, with Nick's words verbatim (the
  `content-change` skill: a private pull request and its pin file). 0939 plans
  that file: whichever ticket is worked first creates it and the line in
  `docs/design/README.md` that says where it lives; the other adds to it. The
  chosen moment may be named in public tickets; a date may not.
- Ordering the build tickets of the chosen moment to match: their
  `blocked_by` and text, and the *storefront hook* rows of `docs/ROADMAP.md`.
- 0942 (the trailer), 0941 (the screenshots) and 0944 (the clips) name the
  moment. The last ticket that builds it joins 0942's `blocked_by` **only if
  Nick says the page waits**.

**Out (do not do):**
- Building any of the moments, or a prototype in the game's code.
- The rules of timed presses and Steal the Turn (0086), asked there.
- The page's date, price and format (0939).
- How footage is captured with sound (1745).
- Offering again what Nick has turned down. `docs/ROADMAP.md`'s hook entry
  and 0086 give the decided direction; add no fifth idea of our own.
- Uploading or posting anything.

## Implementation steps

1. Read the research report, 0939, 0942 (its *Shot list*), 0086, `docs/design/magic.md`
   (*Element states on tiles*, *Powder kegs*) and `docs/design/beasts.md`.
2. Recount the open tickets of each moment and correct the table.
3. Make the mockups (the `ascii-art` skill, *Mockups for Nick*). A's comes
   from the real game: a test battle with kegs and elements
   (`assets-test/battles/test_kegs.ron` is one), filmed with `cargo shuyi
   clip`, the numbers and blast 1653 will draw added by hand if it is open. B's and C's are pasted together from real frames
   and bought effects with drawn motion, and labeled as mockups. Show no
   number or rule that isn't decided.
4. Look at each at both sizes before sending. If a moment can't be shown
   honestly, use stills and say so.
5. Ask the two questions, record the answers, and update the tickets above.
   The mockups go only in the private repository's `pictures/` (ADR-0146).

## Acceptance criteria

- [ ] Nick saw every mockup large and small, without sound.
- [ ] `assets-private/launch/plan.md` records both answers in his words, and the
      rule each sets, delivered with its pin file. No public file names a date.
- [ ] 0941, 0942 and 0944 name the chosen moment; 0942's `blocked_by` changed
      only if he said the page waits.
- [ ] The build tickets' order and `docs/ROADMAP.md` match the answer.
- [ ] No picture is added to this repository (`cargo xtask check-leaks`).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision; docs and tickets only).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
