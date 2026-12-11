---
id: "0611"
title: "Decide: the swimming rider's name, mount and look"
type: design-decision
milestone: M5 Progression
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0336"]
nick_input: decision
completed:
---

# 0611 — Decide: the swimming rider's name, mount and look

## Context

0099 (2026-12-05, `docs/design/terrain.md`, *Deep water and who swims*)
made the High Lancer the game's swimmer: the Lancer's tier-3 choice is
the Flier (flies over everything, Leather armor) or the High Lancer,
which rides a swimming animal (shallow water 1, deep water 2, keeps
Chain armor and the `Mounted` tag). 0336 builds the movement under the
old name. Nick:

> "what is currently known as high lancer can swim yes. but likely will
> get a name change to something more thematic like frog rider or
> something weird. dont know specifics yet"

He also said the class might be one met in the Jade Reach (Act 2).

## Nick input

**Decision** (`ask-nick`, with picture-look mockups of the candidate
mounts from the bought packs, `assets-private/library/`). Questions,
each with game examples (check each before citing):

1. **The mount:** a frog, a giant newt or salamander, a horse-like water
   beast (a kelpie), a big otter, or his own. Only mounts the bought
   packs can show, or flag which need art (Nick vetoed commissions; see
   the memory on art candidates).
2. **The name**, from the mount.
3. **Where it's met:** promotion only, or also an enemy band in the
   Jade Reach (Act 2) before the player can promote to it.
4. **Whether its stats, weapons or skills change** with the new mount
   (today's High Lancer: spears A–S, swords, axes, Mov 8).

## Scope

**In:** the questions, mockups, the answers in `progression.md` (the
class) and `terrain.md`; a follow-up ticket for the rename, the art and
any data change.

**Out (do not do):** any code, data or art change (the follow-up);
drawing character or mount art (bought only).

## Implementation steps

1. List the mounts the bought packs have (`cargo shuyi private-assets
   --library`), and render the candidates on a river map in the picture
   look with `cargo shuyi frame-png` (the memory on staging fights).
2. Ask Nick with `ask-nick`.
3. Write the answers into `docs/design/progression.md` and
   `docs/design/terrain.md`; file the build ticket (`write-ticket`).

## Acceptance criteria

- [ ] `progression.md` names the swimming rider's class, mount and where
      it's met.
- [ ] A ticket builds the rename and the look.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a design document).

## Completion notes

