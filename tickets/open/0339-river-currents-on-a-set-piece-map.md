---
id: "0339"
title: "River currents on a set-piece map"
type: feature
milestone: M2 Core rules
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: blocked
blocked_by: ["0336", "0338"]
nick_input: decision
completed:
---

# 0339 — River currents on a set-piece map

## Context

0097 (one-way ground) left currents as a "maybe" for 0099. 0099
(2026-12-05, `docs/design/terrain.md`, *Deep water and who swims*):

> "probably yes, but not on ch1, at least not yet. Probably better on
> some real setpiece map like in OoT's Zora River setpiece"

A current is river water with a direction that carries a unit
downstream. It would use 0338's one-way tile rule (a tile with a
direction) and 0336's deep water. No map that wants one exists yet:
this ticket waits for a set-piece river map in a later chapter's map
ticket, which names it.

## Nick input

**Decision**, asked once a map wants currents (`ask-nick`, with a
picture-look mockup of that map): how far a current carries (one tile or
to the end of the current), when (the end of the unit's turn, or the end
of each phase), whether it carries enemies, swimmers and fliers too, and
how the map shows the direction in each look. Until then, the agent's
starting rule for questions: one tile downstream at the end of the
unit's turn; never onto a tile the unit couldn't walk into, nor onto
another unit (the unit stays put).

## Scope

**In:** the rule in `crates/core` (a terrain with a direction, from
0338), its event, the AI and the bots reading it, its look in every map
skin (ADR-0038: the map scene, painted by each skin), and the set-piece
map's currents.

**Out (do not do):** Chapter 1 (Nick: not there); any map but the
set piece that asked for it; animated water itself (1315).

## Implementation steps

1. Wait for the set-piece map's ticket; ask Nick the questions above.
2. Core: when a unit's turn ends (inside the command that ends it,
   ADR-0004), a unit standing on a current tile moves one tile along
   0338's direction on the tile, as an `Event` of that command; tests
   first.
3. AI and bots: path costs know a unit will drift.
4. Look: the current's direction in the map scene, painted by every
   skin; the terrain window names it.
5. The map's currents, via `content-change`.

## Acceptance criteria

- [ ] Core tests: a unit on a current moves one tile downstream at the
      end of its turn; it stays when the next tile is blocked.
- [ ] `frame-png` pictures of the set-piece map's currents in the
      picture look and the Playdate skin are in the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit and property (core): drift and blocking.
- Snapshot: the terrain window naming a current.

## Lesser targets

The Playdate draws terrain one-bit by pattern: a current needs its
direction readable in black and white.

## Completion notes

