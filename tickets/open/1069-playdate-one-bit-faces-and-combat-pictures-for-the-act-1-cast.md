---
id: "1069"
title: "Playdate: one-bit faces and combat pictures for Act 1's new cast"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: low
status: todo
blocked_by: ["0070", "1042", "1041", "0076", "0858", "0881", "0861", "0862", "0866", "0852", "0853", "0854", "1750"]
blocks: ["1064"]
nick_input: none
completed:
---

# 1069 — Playdate: one-bit faces and combat pictures for Act 1's new cast

## Context

1042 made one-bit versions of Chapter 1's faces and 1041 the one-bit
combat picture, by 0062's method (`docs/design/playdate.md`, *One-bit
pictures*: busts at 2×, the portrait style setting with its styles, the
simple combat picture). 0070 picks the faces and combat pictures of
Act 1's new cast (Joss, Gil, Hedda, Ragna, Oriel, Dace in person, Crane,
the bosses) from the bought art. Nick plays Act 1 on his Playdate in
1064, so they need one-bit versions too.

The chapter tickets (0848–0851) left their art to follow-ups: 0858
(Joss, Hendry), 0861 (the prior, Ned), 0862 (Gil, Dace), 0866 (Hedda,
Ragna), each waiting for Nick to build faces in the generator and buy
or download pictures. Oriel, Crane and the undercroft warden are 1750's,
and the rest of Chapters 6–8 comes with 0852–0854. When this was checked
on 2026-11-10 (`assets-private.rev` `2df02b8f`) none of it was in the
private repository; 0858 and 0861 have landed since. The rest still
blocks this ticket, so that one look covers the whole cast.

Since 1042 the Playdate's bundle converts every PNG under
`assets-private/game/` itself when it is built, and 1042's test
(`crates/playdate/src/pictures.rs`, every face a portrait sidecar names)
already covers new faces. A combat picture is converted in one style
only, style A, whatever portrait style is set. What is left here once the
art lands: look at each conversion, touch up where it loses the face,
extend the test to the combat pictures (`battlers/`), and the pictures of
the running game.

Amended 2026-12-22 (full audit): the build does the converting, touched-up
files go in by a pin file, and pictures stay in the private repository
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None. No check after merge (Nick, 2026-10-21): pictures of the running
game go in the private repository, linked from the PR (ADR-0146), and
faces that need another pass go on 1064's checklist.

## Scope

**In:**
- **Look at the build's own conversion** of every new face and expression
  in each portrait style, and of every new combat picture in style A, and
  list the ones that lose the face. The new ones are those 0070 picked
  (`look-and-feel.md`, the portrait and battler sidecars);
  `cargo xtask playdate-images` writes the converted pictures to
  `target/playdate/images/` to look at.
- Hand touch-ups where the conversion loses the face, by the
  `ascii-art` skill's rules for small edits on bought portraits; touched
  files win over converted ones, as in 1042.
- Touched-up files go in by the `content-change` skill: a private branch
  and pull request, and its pin file in this ticket's PR (`cargo xtask
  assets-pin --add`, ADR-0135); the game's merge lands both. Their paths
  go in the credits' `private` lists (ADR-0051).
- The test of 1042 extended to the combat pictures: every picture a
  battler sidecar names is in the Playdate's bundle as a one-bit picture
  in style A.
- The Playdate bundle lists them (1036, or 1068's per-chapter lists if
  it built them).

**Out (do not do):**
- The PC import of the same art (each chapter ticket, 0848–0854).
- Faces 0070 didn't pick; any new expression.
- Committing any one-bit face, or any picture of the game, to this
  repository (ADR-0146).

## Implementation steps

1. Read 0062's answer, 1042's and 1041's completion notes, 0070's
   picks.
2. Extend the test (`crates/playdate/src/pictures.rs`) and run it with the
   art: `cargo test -p trpg-playdate --features private-assets`.
3. Look at every new conversion; list and touch up those that lose the
   face; push the private branch and add its pin file.
4. Pictures of the running game (`cargo shuyi frame-png --playdate`): each
   new face in a dialogue box and each new combat picture, in the private
   repository's `pictures/pr/1069/`.

## Acceptance criteria

- [ ] Every new face has been looked at in each portrait style and every
      new combat picture in style A; the Completion notes list which were
      touched up, or say that none needed it.
- [ ] If any file was touched up, its pin file is in the PR and the
      credits list the new paths.
- [ ] Pictures of the running game are in the private repository's
      `pictures/pr/1069/` and linked from the PR; no picture is committed
      here (ADR-0146).
- [ ] Starting rules and anything left to judge by playing are in the
      Completion notes (they go on 1064's checklist).
- [ ] All gates in the `run-gates` skill pass, and the CI `playdate` job.

## Tests required

- Unit: the Playdate bundle has a one-bit picture for every face in each
  portrait style (1042's test) and for every combat picture in style A
  (its extension).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
