---
id: "0878"
title: Every class placed in Act 1 has its art, or a named wait
type: content
milestone: M7 Chapter 1 & game flow
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: answer-first
completed:
---

# 0878 — Every class placed in Act 1 has its art, or a named wait

## Context

The friction sweep of 2026-11-17
([`docs/research/friction-2026-11-17.md`](../../docs/research/friction-2026-11-17.md),
*Built but not backfilled*, "Three enemy classes have no art; indoor
fights show an open field") found three classes placed in Act 1's
battles with no tileset unit and no battle picture: **Swordsman**,
**Brawler** and **Shadowblade**. Re-checked on 2026-12-22 in a current
private checkout: none of the three is in `game/tilesets/tiny_tales.ron`'s
`units.classes` or in `game/battlers/` (18 sidecars). Mapped through
`characters.ron`, 54 of 249 placements are these classes (44, 9 and 1).
Joss (`defector`), 12 of the Swordsmen, has had pictures of his own since
0858; the other 42 draw the tileset's `fallback` on the
map and the default picture in combat, and the all-assets test accepts
the fallback, so nothing flags it.

- **Brawler** is decided: its combat picture is Shironejiya's fist
  fighter (`martial03`) at 1.25× (`docs/design/look-and-feel.md`,
  *Fighters with no Tiny Tales art*, the *Who uses what* table, ticket
  0040), and the file is already in the private repository at
  `library/shironejiya/monster_s/m_s_martial03.png`. It was never
  imported. Its map sprite is "a Tiny Tales human" in that table, and
  *Which sprite each unit is* (ticket 0436) makes map sprites Claude's
  starting picks for Nick to change. Gil (`prizefighter`) is a Brawler
  with his own pictures (0862); the class picture is for the others.
- **Swordsman**, the most-placed of the three, is not in the *Who uses
  what* table at all: its art is Nick's call.
- **Shadowblade**: the only Shadowblade placed in Act 1 is Dace
  (`rival`). His combat picture is decided (0040): Shironejiya's dark
  knight at 1.25×, already in the private repository at
  `library/shironejiya/monster_s/m_s_darkknight.png`. This ticket imports
  it (moved here from 0862, which waits on Nick). His map picture is
  0735's. Whether the class needs a picture of its own is Nick's call.
- **Indoor, fort and bridge backdrops**: `battlebacks.ron` keys
  backdrops only on `mountain` and `peak`, so every fight indoors is in
  front of `fields.png`, and so is every fight on a fort or a bridge
  tile, Chapter 1's boss fight included (Harl stands on the fort). The
  real indoor fights are on `floor` tiles: Chapter 4's hall and kitchen
  (the most), Chapter 3's abbey rooms, the tithe barn of
  `side_company_ledger` and about 25 tiles inside Chapter 5's house. The
  4 maps in the indoor look (`envoys_house`, `greywater_kitchen`,
  `veyne_guardroom`, `veyne_study`) are scene places with no fight. The
  bundle holds no interior set: which pictures to use is Nick's call.
  A backdrop is chosen by terrain id alone (`Backdrops` in
  `crates/content/src/battler.rs`), and `floor` is also Chapter 5's
  rooftops (most of its 186 floor tiles) and the boat decks of
  `side_letters_home`. An interior picture keyed on `floor` would show
  there too, so it needs either a separate terrain id for roofs and decks
  or a backdrop choice per map.

The three calls for Nick are asked in 0184's batch. This ticket doesn't
wait for them: it imports what is decided and adds the check, with each
undecided class as a named exception that points at the decision.

Bucket B1 of the sweep (Act 1 completeness). Its siblings: 0877 (done:
`cargo xtask act1-coverage --list`, whose battle-art and map-art columns
show the same gap; its code already walks every placement and reads which
ids have art, so the check here reuses it), and the amendments to 1064, 0757, 0755, 0756, 0237,
0239, 0606, 1067, 1090 and 0522.

Amended 2026-12-22 (full audit): the counts and the private repository's
steps are today's; the backdrop bullet names the maps where indoor fights
really happen, and what an interior picture needs. The outdoor backdrops
are 1759's question. Dace's combat picture, the reuse of 0877's code and
the demo came in.

## Nick input

**Answer first, for two parts only:** Swordsman's art (combat picture
and map sprite), whether the Shadowblade class needs art of its own
besides Dace's, and the indoor, fort and bridge backdrops. They are asked
in 0184's batch, with options from the sources look-and-feel.md already
lists. If 0184 has recorded the answers when this ticket starts, do
those parts too. If not, leave them as named exceptions (step 4) and,
when the answers land, the session that records them writes the import
ticket (`write-ticket`).

The Brawler part and Dace's combat picture need no answer. Verified by the check's test and
`cargo shuyi frame-png` pictures built with `--features private-assets`
(screenshots only, ADR-0040); what is left to judge by playing goes on
1064's checklist.

## Scope

**In:**
- Brawler's combat picture: a row in `BATTLERS`
  (`crates/tools/src/battler_import.rs`) with the `shironejiya` helper,
  `m_s_martial03.png` at 1.25×, and `cargo xtask battler-import`.
- Dace's combat picture: a second new row, id `rival`, with the same
  helper, `m_s_darkknight.png` at 1.25×.
- Brawler's map sprite: a starting pick from the bundle's Human NPC
  Advanced sprites in `crates/tools/src/map_sprite_import.rs`, and its
  row in `look-and-feel.md`'s *Which sprite each unit is* table marked as
  a starting pick for Nick to change, as the others are.
- Credits: the new files in the `shironejiya` and Tiny Tales credits'
  `private` lists in `assets/data/credits.ron`; `THIRD_PARTY_ASSETS.md`
  only if a row changes.
- A check that reads the bought art, built on 0877's code (step 4): every class and character placed in any
  battle, skirmish or side quest has a battle picture and a tileset unit
  of its own or of its class, or is on a short exception list where each
  entry names the ticket or decision it waits on.
- The Chapter 1 demo: no Chapter 1 battle places a Brawler, and Dace only
  speaks there. Decide whether the two new battlers and the Brawler's map
  sheet are left out of it with `art` lines and a `swap` in
  `crates/content/demo/bundle.txt`, as 0858 did for its character, and run
  the demo bundle tests. Say which in the Completion notes.
- The private branch, its pull request and its pin file (the
  `content-change` skill; never an edit of `assets-private.rev`).

**Out (do not do):**
- Choosing Swordsman's art, a Shadowblade class picture or the indoor,
  fort and bridge backdrops: Nick's, through 0184.
- Other named characters' art: 0881, 0862, 0866, 1750; Dace's map picture:
  0735.
- Promoted classes' art: they are not placed in Act 1, and whether Act 1
  promotes is asked in 0184 (see 0606).
- One-bit (Playdate) pictures: 1069.
- Moving the importers' tables into a data file (the sweep ranked it
  low).
- The coverage report itself (0877): its art columns show the Brawler
  and Dace fixed with no change to what it prints.

## Implementation steps

Expected size: about 40 production lines (three table rows and the check)
and about 60 lines of test, judged by #718's importer share (33 lines).

1. `cargo shuyi private-assets --library` so `library/shironejiya/` is
   there.
2. Save the output of `cargo xtask act1-coverage` for the PR. Add the
   Brawler's and Dace's rows to `BATTLERS` (the array's length goes from 18
   to 20; count it again) and run `cargo xtask battler-import`.
3. Pick a Brawler map sprite, add it to `SPRITES` in
   `map_sprite_import.rs` (27 to 28), run `cargo xtask map-sprite-import`,
   and add the row to `look-and-feel.md` and to the same table in the
   GDD's part 07.
4. Write the check on what `crates/tools/src/act1_coverage.rs` has: the
   placements `add_battle` collects as `Placed`, the ids a picture may be
   filed under (`Placed::ids`), and the `art` reader of the battlers and
   the tileset's units. `trpg-tools` depends on `trpg-content`, not the
   other way, so either move those pieces where
   `crates/content/tests/it/private_assets.rs` can call them, or put the
   check beside them in `crates/tools` as a test that runs when the art is
   checked out. Don't write a second walk; say which way in the Completion
   notes. It fails with the list of classes and characters that draw the
   fallback and are not excepted, battle picture and map sprite each by
   itself. Exceptions today, each with its ticket id: `swordsman` (0184),
   `shadowblade` (0735 for Dace's map picture; the class itself is
   0184's). Run `cargo xtask check-leaks`;
   if it flags the ids in a public file, keep the list in the private
   repository's `content/tests/` (ADR-0118) instead.
5. If 0184 has answers: import those parts the same way and drop their
   exceptions. Before keying an interior picture on `floor`, keep it off
   rooftops and boat decks (Context); if that takes more than a small
   change, give the interior backdrop its own ticket (`write-ticket`).
6. Run `cargo test -p trpg-content --features private-assets --test it
   private_assets::` (and the check, if it lives in `crates/tools`), the
   demo bundle tests (`cargo test -p trpg-content demo_bundle`, `cargo test
   -p trpg-ui --test it demo::`) and `cargo xtask act1-coverage` again. Take
   `frame-png` pictures of a Brawler on the map and in combat, and of Dace's
   fight at Veyne Hall; they go in the private repository's
   `pictures/pr/0878/`, linked from the PR (ADR-0146).
7. Push the private branch, open its pull request, then
   `cargo xtask assets-pin --add` and commit `assets-private.d/`.

## Acceptance criteria

- [ ] A Brawler (not Gil) draws `martial03` in combat and its own sprite
      on the map in a `--features private-assets` build (pictures
      linked from the PR).
- [ ] Dace draws the dark knight in his Chapter 4 fight in the same build
      (picture linked from the PR).
- [ ] The PR has `cargo xtask act1-coverage` before and after.
- [ ] The new check fails when a placed class has no art
      and is not on the exception list (shown by the test's own case),
      and passes on today's content.
- [ ] Each exception names the ticket or decision it waits on.
- [ ] `look-and-feel.md` and the GDD's part 07 have the Brawler's map
      sprite row.
- [ ] The demo bundle tests pass, and the Completion notes say whether the
      demo carries the new pictures.
- [ ] The PR has its pin file (`cargo xtask assets-pin --check` passes) and
      the credits test passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the check's class collection on a small content set (a placed
  template whose class has no art, one excepted).
- Integration: the check above on today's content; the demo bundle tests.
- Pictures: `frame-png` of the Brawler on the map and in combat, and of
  Dace's fight.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
