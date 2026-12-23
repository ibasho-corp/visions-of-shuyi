---
id: "1753"
title: The README, GDD and design docs match the built game, and a full ticket block has a rule
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1753 — The README, GDD and design docs match the built game, and a full ticket block has a rule

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Five places where
the written word is behind the repository. Each was checked against the code
or the content that day.

- **A. A full block has no rule.** `tickets/README.md` says only `00xx` is
  full and sends new decisions to `13xx`. The highest number is 99 in nine
  blocks: 00, 01, 04, 10, 11, 12, 13, 14 and 16. `next_free`
  (`crates/xtask/src/tickets.rs`) then returns `None`, and `next-id ticket`
  and `ticket-next` stop with "block NNxx is full". So a process or a battle
  screen ticket, two of the most common kinds, gets no number.
- **B. `README.md` is a month old.** It says "As of 2026-11-26" and 644 of
  981 tickets done. Its 14 rows of bars go stale the fastest, and it has to
  explain them away. *Not in yet* lists ambient sound on the battle maps, but
  Chapter 1 has it (1335). *In a battle you can* says nothing of element
  states, marks and reactions (1091, 1439, 1440).
- **C. Dead paths**, left when code moved to `crates/tools` and content to the
  private repository: `docs/voice.md` (three files under
  `crates/xtask/src/voice/`), `docs/targets.md`
  (`crates/xtask/src/game_tools.rs`), `assets/tilesets/README.md`
  (`crates/xtask/src/map_sprite_import.rs`), `assets/fonts/README.md`
  (`crates/xtask/src/font_atlas.rs`) and `THIRD_PARTY_ASSETS.md`
  (`assets/maps/harrowby_yard.map`, `veyne_study.map`). Open
  tickets still name `docs/story/<file>` (0766 on seven lines, and 0075);
  since 0159 that folder holds only a README.
- **D. The GDD** (`assets-private/gdd/parts/`). Part 8 says the battle screen
  keeps "the same 100 by 32 cell layout"; it is 160 by 45 (0267), as the same
  part says further down. Part 8 leaves out *Hide or show Vix* (1517: V on the
  keyboard, the right stick pressed on a pad) and says stick presses do
  nothing by default. Part 3's action menu has no Kick (1443), and
  its *On foot* line says Tamsin goes from Spd 5 to 7: her base Spd is 6
  (`sergeant` in `characters.ron`), so 6 to 8.
- **E. Design docs.** `magic.md` and the GDD's Part 5 say a charged tile hurts
  "a unit that moves onto it". The rule built by 1091 hurts only a unit that
  **ends its move** there (`crates/core/src/battle/elements.rs`); a session
  could "fix" the code to match the wrong words. Two sentences speak of
  done tickets as to come: 0822 in `death-and-difficulty.md` and 0450 in
  `turn-structure.md`. The private `story/design/chapter-1.md` gives levels
  that the battle no longer has.

## Nick input

`None.` Every correction follows what is decided and built.

## Scope

**In:** A to E, in one PR with its private PR and pin file.

**Out (do not do):**
- A check of paths or links in the gates: it needs too many exceptions to
  stay quiet.
- Example W2's numbers in `weapons-and-items.md`: its vest of Def +1 agrees
  with the test in `crates/core/src/combat/tests.rs`. Leave both.
- Any change to a rule, a number or code of the game.
- `docs/ROADMAP.md` (1752) and the ADRs (1754).
- Done tickets: they are the record.
- Reserving numbers through Shuyi Crew (1647).

## Implementation steps

1. **A, the rule** in `tickets/README.md`, *Numbering*: mark the full blocks
   (nine on 2026-12-22) in the table and replace the paragraph on `00xx` with one rule. A
   ticket whose block is full takes the next number of the **overflow block**:
   the highest-numbered block in use, or the one after it when that is full
   too (`17xx` on 2026-12-22). `type` and `milestone` say
   what the ticket is, never its number. A new decision needs no block of its
   own.
2. **A, the command.** In `tickets::ticket_next`, when the asked block is
   full, use the overflow block, worked out from the same set of taken numbers
   (open and done files, `origin/main`, the open PRs), so that a number an
   open PR holds in the overflow block is skipped as well. stdout stays the
   number alone; add a note such as "block 04xx is full: the next number of
   the overflow block". About 30 production lines.
   **If 1647 landed first**, `ticket_next` is gone: make its `next-id` ask for
   the overflow block's kind when the block is full. If not, change 1647's
   step 3, which says a full block is an error.
3. `write-ticket` step 1 and `ask-nick`: point at the rule in
   `tickets/README.md`. Run `pwsh -File scripts/sync-agent-skills.ps1`.
4. **B.** Delete the per-area table of bars and the sentence that excuses it.
   Keep the Act 1 table (scripts, battles, side quests, fixed skirmishes,
   voices) and set it and its date from the content folders and
   `cargo xtask act1-coverage`. Add element states, marks and reactions to
   *In a battle you can*. **Check each claim in the content first:** no
   battle file named a powder keg on 2026-12-22, so kegs aren't playable yet;
   say so only when 1444 has placed them. Ambient sound becomes "after
   Chapter 1", as voices are. Read the other lines of *Not in yet* against
   `tickets/done/`. Name no story person and no plot.
5. **B, upkeep.** In `work-ticket`, beside the line that asks whether the GDD
   changed: a ticket that makes a line of the README's *Not in yet* false
   edits that line.
6. **C.** Point the five files at `crates/tools/src/voice/`,
   `crates/tools/src/game_tools.rs`, `crates/tools/src/map_sprite_import.rs`,
   the engine's `shuyi_cli::font_atlas` (the sentence beside it says the
   atlas's tests are in `xtask`; they are in
   `crates/tools/src/game_tools/tests.rs`), and
   `assets-private/content/maps/`. In the open tickets, `docs/story/` becomes
   `assets-private/story/`, except `docs/story/README.md`, which exists. Drop
   0766's note on the moved paths once its lines are right. 0181 (which fixes
   0075's path if it lands first), 1083 and 1084 name the old folder only to
   explain it: leave them.
   List the tickets that an open PR is working and leave those out.
7. **D and E, private** (the `content-change` skill, on one private branch):
   - Part 8: 160 by 45 cells; a *Hide or show Vix* row in the default keys
     (V, V, optional) and in the controller table (right stick pressed: RS,
     R3, RS); its name in the *Optional* group; "The right stick's directions
     and pressing the left stick do nothing by default". The source of truth
     is `docs/design/controls.md` and `assets/data/keymap.ron`.
   - Part 3: a Kick row that points to Part 5 for the keg's rules. Read what a
     kick costs the unit from `crates/core/src/battle/kegs.rs` first. In *On
     foot*, Tamsin's Spd is 6 to 8 (1742 fixes the same example in
     `terrain.md`).
   - Part 5's charged row: "A unit that ends its move on it takes 3".
   - `story/design/chapter-1.md`, *As built*: `poacher` is level 2 like
     `sergeant`, and every soldier of the enemy is level 1 (their leader stays
     5), as in `characters.ron` and `ch01.ron`. Keep the old line as a dated
     note.
   - Build the GDD (`references/gdd.md` of `work-ticket`).
8. **E, public:** `magic.md`'s charged row, "passing over it is free (*the
   agent's starting rule*)" included; the 0822 and 0450 sentences in the
   present tense, checked against the two done tickets.

**Expected size:** about 30 production lines, 40 of tests, 250 of text.

## Acceptance criteria

- [ ] `cargo xtask next-id ticket 04` prints a number of the overflow block
      and the note, and `next-id ticket 03` still prints an `03xx`.
- [ ] `tickets/README.md` marks every full block, and neither it nor a
      skill sends a new ticket to `13xx`.
- [ ] `README.md` has no per-area bars, and the PR body says where each new
      or changed claim was checked.
- [ ] The five files name paths that exist, and
      `grep -rn "docs/story/" tickets/open` finds only
      `docs/story/README.md`, 0181, 1083, 1084 and tickets named in the PR
      body.
- [ ] No text in `docs/design/` or the GDD says a charged tile hurts a unit
      that only passes over it.
- [ ] GDD Parts 3, 5 and 8 are updated, and the GDD builds.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`tickets.rs`): a full block gives the overflow block's next number; a
  full overflow block gives the one after it; a number that an open PR or
  `main` holds in the overflow block is skipped; a block with room is as
  before.
- Integration (`crates/xtask/tests/cli.rs`): only the number is on stdout, the
  note is on stderr.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
