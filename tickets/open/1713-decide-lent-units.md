---
id: "1713"
title: "Decide: lent units: a borrowed fighter in one seat of a skirmish or delve"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1064"]
nick_input: decision
completed:
---

# 1713 — Decide: lent units: a borrowed fighter in one seat of a skirmish or delve

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The notes of
Nick's search for the game's hook (November 2026) list lent units in the
style of Dragon's Dogma and Granblue as something he wants, as a
subsystem and not as the hook. No ticket or design document covers them.

What those games do:

- **Dragon's Dogma:** each player makes a companion, a pawn. Others hire
  it into their party, it fights as the computer sees fit, and it comes
  home to its maker with what it earned. Offline, the game fills the world
  with ready-made ones.
- **Granblue Fantasy:** before a battle you pick one support summon that
  belongs to a friend or another player.

What it would stand on here:

- A delve takes 3 to 6 units, always with the lord (`delves.md`); 1281
  builds the picker that chooses them.
- A random skirmish fields everyone with a slot today. 1708 (its question
  6) asks whether side fights take a small team the player picks. Either
  order works: if it is answered, say in question 2 what a lent unit's
  seat means there; if not, say that it is open.
- Saves already leave the game as files and come back in
  (`crates/ui/src/save_files.rs`), so a friend's fighter needs no server.
- Every player has a lead, made by them and known from the first scene, so
  lending it gives no story away.

The need is small in Act 1, where the army about fills a skirmish's seats.
It grows in Classic, where units die for good.

## Nick input

**Decision** (the `ask-nick` skill), in two messages. Start by asking what
he liked in those two games, with the summary above.

**Message one:**

### 1. Whose fighter is it?

- **A. A friend's lead,** from a small file they save and you open. Fire
  Emblem Awakening's StreetPass let players meet, and recruit, each
  other's avatars. A friend's hero beside yours is a story to tell.
  Downside: nothing to borrow unless a friend plays. Cost: a file format,
  its checks and a list of guests, about 500–700 lines on top of the seat.
- **B. Your own lead from another save.** The same seat and nearly the
  same code. Downside: nothing on a first playthrough.
- **C. Hired soldiers** the game makes, a few in each town. Works offline
  for everyone from day one, like Dragon's Dogma's ready-made pawns.
  Downside: closer to a mercenary shop than to lending, and a nameless
  soldier is less to care about.
- **D. None.**
- **Or describe your own;** A to C can share one seat.

**Recommendation:** A and B together, with C only if he wants every player
to have someone to borrow.

### 2. Where may it fight?

- **A. Delves and random skirmishes.** Story battles keep their balance
  and scenes.
- **B. Fixed skirmishes too.** More use, but some of those guard the way
  forward and recruit characters.
- **C. Anywhere.** The strongest help, and it upsets the balance most.

**Recommendation:** A, one lent unit per outing, **brought down to the
place's level** and never up, so that a friend's level 60 can't clear a
level 8 delve.

**Message two:**

### 3. What happens when it falls?

Say the trap openly: in Classic, a unit that can't really die is **free
bait**. Players will send it in first, which undercuts the rule that makes
every other unit matter.

- **A. It goes home, and nobody can be borrowed until the next story
  battle.** Simple. Still bait, but once.
- **B. It goes home and you pay:** gold by its level. Bait has a price;
  hard on a player who is already losing.
- **C. In Classic that fighter is gone from this playthrough for good;**
  in Casual, as A. True to Classic; the owner's own unit is untouched.

**Recommendation:** A.

### 4. What does borrowing cost?

- **A. Nothing.** The one seat and question 3 are the limit.
- **B. Gold by level.** Dragon's Dogma charges for a pawn above your
  level. Fits hired soldiers best.
- **C. One free loan for each story battle won.** Keeps it special; a
  player who needs help most may have used it.

**Recommendation:** A for a friend's or your own; B for hired soldiers.

**Starting rules to state in the message,** so he can change them: the
lent unit is moved by the player like any other; it is never the lord, so
its fall never ends the game; it earns no EXP or class points; it brings
its own gear, which can't be traded, sold or kept; it is in no scene and
no support; the lender gets nothing in the first version.

## Scope

**In:** the questions; Nick's words and the rules in a new
`docs/design/lent-units.md`, with its row in `docs/design/README.md`; a
line in `delves.md` and `world-structure.md` pointing at it; the GDD's
part 6 (and part 4 for the unit's rules); the build tickets.

**Out (do not do):**
- Game code.
- A shared pool of strangers' units on a server, and armies brought into
  multiplayer: both belong to 0053. Add a line there that an exported unit
  could serve its question on where an army comes from.
- Wanderers recruited for good inside towns: a separate, later question
  (`world-structure.md`, *Not in this system*), as are recruitment quests
  (1009).
- The daily battle's lent army (1712).

## Implementation steps

1. Read `delves.md`, `death-and-difficulty.md`, `world-structure.md` (random
   skirmishes), 1708's answers and 1281's Completion notes if they are
   done, and 0053's second question (where an army comes from).
2. Ask, record each answer verbatim and as a rule.
3. Write the build tickets (`write-ticket`): the seat and its rules in
   `core`; the picker's row and the battle; then the file. The picker's is
   `blocked_by` 1281 if that is still open. Notes for them:
   - **Beside the roster, never in it.** A copied lead has the same
     character id as the player's own (`LEAD_ID` in
     `crates/core/src/lead.rs`) and is a lord. The lent unit needs an id of
     its own and the lord mark off, or its fall is a game over.
   - **The file holds one unit,** in a versioned format of its own; today's
     export is whole saves.
   - **The importer trusts nothing.** It checks class, items, skills and
     stats against the game's content and refuses what it doesn't know with
     a message, never a crash. The name is shown as plain text and never
     read as script markup.
   - A random skirmish may have no free seat for one more unit (Act 1's
     road battle has seven, one for each named character); the build ticket
     says whether the guest takes someone's seat.

## Acceptance criteria

- [ ] Every question has Nick's answer, verbatim, and a rule in
      `docs/design/lent-units.md`; the starting rules are marked as such.
- [ ] If he wants it, the build tickets exist and carry the notes above; if
      not, the document says so and none is filed.
- [ ] The GDD parts are updated, and 0053 has its line.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
