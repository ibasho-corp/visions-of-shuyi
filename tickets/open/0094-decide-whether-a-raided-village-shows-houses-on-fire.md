---
id: "0094"
title: "Decide: what a village battle shows: who burns houses, a house on fire, and a saved house"
type: design-decision
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"] # Chapter 2 can be lost to a rule the player is never shown
nick_input: decision
completed:
---

# 0094 — Decide: what a village battle shows: who burns houses, a house on fire, and a saved house

## Context

Ticket 0471 (2026-11-22) chose the art for the picture look's houses
(edermunizz's thatched cottages) and burning trees (Minifantasy: Raided
Village's moving flames), recorded in `docs/design/look-and-feel.md`,
*Art bought beside Tiny Tales for the stand-ins above*. While choosing,
Nick asked to see the fire on the houses too ("can I see it on the
houses too?", "try to make the fire cover the whole house if possible"),
and the mockups showed cottages burning.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)): widened from the fire to everything
a village battle shows, with the burning rule as it is built, in one sitting with 0082 (the same battle, the
same pictures).

What Kell's Ford (Chapter 2, `ch02`) shows today:

- **Nobody says who burns houses.** The battle is lost when 3 of its 5
  houses burn. The rule reads `Unit::raider` (`raid` in
  `crates/core/src/battle/village.rs`, `raidable` in `ai.rs`), and nothing
  in `crates/ui` reads it: no mark on the map, no line in the side panel or
  unit info. Three enemies burn houses. A fourth from the same template
  doesn't, and has the same sprite and the same class name, "Raider". The
  battle has no battle note, and no text says that a raider only has to end
  its turn **next to** a house.
- **A saved house looks like any other.** Only a test in `crates/ui` reads
  `HouseState`. The feedback is the short line "House saved."; the count is
  on the map menu's Objective page.
- **Houses already burn by rule; only the look is open.** When a raider ends
  its action on or beside a standing house, the house burns
  (`Event::HouseBurned`) and its tile becomes the `burnt` terrain at once
  (`village.rs`, `raid`; no bonus on it, Nick, 2026-10-26). Nothing in
  `crates/ui` reads that event, so no fire is drawn.
- **A burned house looks like a tree.** `burnt` was made for woods that burned
  down, and the picture look draws it as bare grey trees
  (`assets-src/tilesets/tiny_tales.ron`, the `burnt` block of `Trees3`). So a
  cottage turns into a dead tree. A map that starts with a house already
  burned shows the same trees.

A playtester found this battle's end unclear (0481), and Nick found its
houses hard (0082).

## Nick input

**Decision** (the `ask-nick` skill), in the same sitting as 0082, as two
messages of its own: questions 1 and 2, then 3 and 4. Mockups in the picture
look only, private, never committed here. For 1 and 2, draw over a `cargo
shuyi frame-png` picture of `ch02`. For 3 and 4, use a throwaway `zz_` map
with a few houses: the cottages and the flames are imported (0460), so
render the game's own art, not store previews.

**1. How does the player see which enemies burn houses?**

- **A. A small mark over each raider,** always on, as Fire Emblem marks
  bosses on the map. Seen at a glance. Downside: one more mark on a map
  that has HP bars and element marks, and it needs a drawn sprite from a
  pack we have. Cost: about 150 lines.
- **B. A line in the side panel and unit info,** "Burns houses". The map
  stays clean. Downside: you must look at him to know. Cost: about 60
  lines.
- **C. A battle note at the start that blinks them:** battle notes can
  already point at units. Downside: seen once, and its words wait for the
  writer (0766). Cost: data only.
- **Or describe your own.** Mixing is fine.

**Recommendation:** A with B. If 1694 gives every enemy a word for his
standing order in the panel, "Burns houses" is the raider's word there, not
a second line.

**2. What does a saved house look like?**

- **A. A small mark on it,** a flag or a tick. Cost: about 80 lines.
- **B. Another picture,** such as closed shutters, if a pack has one that
  fits the cottage. Downside: easy to miss at map size. Cost: about the
  same, plus the art.
- **C. As now,** or describe your own.

**Recommendation:** A. Its sound and moment are 1718's question.

Questions 3 and 4 are a look only: when a house burns, and what that costs,
stays as it is.

**3. What does the player see at the moment a raider burns a house?**

- **A. The tile just changes,** as now. Downside: easy to miss, and it can
  cost the battle. Cost: none.
- **B. The flames play over the cottage,** then the tile changes. Downside:
  a moment's wait on the enemy's turn for each house. Cost: about 100 lines.
- **C. The flames stay,** until the next turn or for the whole battle (ask
  which). Downside: Burning woods hurt who stands in them, and a burning
  house wouldn't. Cost: about 100 lines.
- **D. Describe your own.**

**Recommendation:** B: it is what he asked to see.

**4. What does a burned house look like afterwards?**

- **A. The burned wood's bare tree,** as now. Downside: a house turns into a
  tree.
- **B. A ruin,** as the GBA Fire Emblems turn a destroyed village into one.
  Downside: it needs a picture from art we already own that fits the
  cottage. Look first (the library, `cargo shuyi private-assets
  --library`), and show the option only with a real tile.
- **C. Charred ground** with no tree. Downside: nothing says that a house
  stood there.
- **D. Describe your own.**

**Recommendation:** B if a fitting tile turns up, else C. Cost of B or C:
about 60 lines and a tile.

Don't offer a warning on the houses a raider can reach, or a line to the
house he is heading for: both show the enemy's turn ahead, which Nick has
turned down.

## Scope

**In:**
- Ask; record Nick's words and the look in `docs/design/look-and-feel.md`;
  update `docs/design/README.md`.
- Write the implementation ticket(s) his answer needs, each with `blocks:
  ["1064"]` in its own file if Chapter 2 needs it. They must say: a mark is an item of the
  map scene, painted by every map skin (ADR-0038); the panel line goes
  through the language packs (`assets/lang/`); a test reads the scene.
  Expected size of 1A, 1B and 2A together: 250 to 350 lines with tests.
  They change no rule, so they don't wait for 0867 and 0867 doesn't wait
  for them.
- For 4B or 4C, the build ticket says how a burned house gets a picture apart
  from a burned wood's. Either its own terrain id with `burnt`'s numbers
  (`crates/content/src/battle.rs` looks up `burnt` by name for the village
  goal, and a map that starts with a burned house names the new id), or a
  look chosen from what stood on the tile before (which can't tell for a
  house burned before the battle).
- In `look-and-feel.md`, *Burning houses* ("not a terrain today") names the
  rule that burns a house and this ticket's answer.

**Out (do not do):**
- Any code or art. Which houses there are, the race and the boss (0082,
  built by 0867). New tip or note wording (0766). The sound and moment of a
  saved house (1718).
- Houses that catch fire from magic, or from each other: a rules question of
  its own.

## Implementation steps

1. Read `terrain.md` (*Building tiles*, Burning), `look-and-feel.md` (the
   0471 decision), *Save the village* in
   `assets-private/story/design/turn-structure.md`, 0082, and 1694 and 1718
   if they are answered.
2. Ask the questions above with the `ask-nick` skill and pictures.
3. Record the answer; write the follow-up tickets.

## Acceptance criteria

- [ ] Nick's answer and words are in `docs/design/`.
- [ ] Follow-up tickets exist for what he decided, with their chains; those
      Chapter 2 needs say `blocks: ["1064"]` in their own files.
- [ ] `look-and-feel.md`'s *Burning houses* line names the burned-house rule.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11).
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
