---
id: "1280"
title: "The first legendary beast: the frost wyrm's lair"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1279", "1281", "1096", "1097", "1098", "1094", "1275", "1276", "1434", "1748"]
nick_input: decision
completed:
---

# 1280 — The first legendary beast: the frost wyrm's lair

## Context

The end of the hook chain Nick settled on 2026-11-16 after five research
rounds: legendary beasts hidden at the bottom of dungeon delves, fought as a
raid (0086–0088, 0772, 1092–1099, 1275–1281). Every system is built by the
tickets this one waits for; this ticket puts the first real beast in the game,
the example used through the whole chain: the **frost wyrm**. It is the first
time all of them meet in one fight, so it is also their check: the hunt finds
it, the delve leads to it, its parts break and fall as terrain, a perfect
parry steals the turn, its materials forge a weapon, and the bots say whether
it is fair.

**The rules come from 0087's answers in `docs/design/beasts.md` (and
`weapons-and-items.md`, *Forging*; `playtest-bots.md`, *The grinder bot*),
0088's in `delves.md` and 0086's in `timing.md`. Where they differ from the
sketch here, the decisions win.** The story's framing is decided by 0087 and
recorded in the private repository's `story/design/` (ticket 0772); none of it
goes in this public repository.

0087 decided (2026-11-30) what this ticket needs: the frost wyrm is one of
**Act 1's three beasts**; it is fought **once**, with **no turn limit and no
retreat**; each body tile belongs to a part, hits also lower a **total HP**,
parts **counter**; you aim by tile and the aimed part shows gold-edged on the
wyrm's own picture, so its picture needs **one outline per part**; **every
break gives that part's rare material** and the body gives **generous
commons** at the kill (about three weapons' worth for a party of six with some
breaks), kept on a win, **no carving**; a broken part lands as terrain that
matters, so **its lair is built for it** (Nick: "if we have an ice beast we
need i.e. water and other things interacting w ice so that when the breaks
happen something meaningful happens"). 0087's mockups used the pack's
*Onodoron* as a stand-in frost wyrm on a 4 × 4 body (Head, Back, Ice Claw,
Tail) in a lair cut by a river; its Act 1 lair site was the north-west
mountains, one of three candidates, not decided. **Undecided since the element
system went (1768):** the wyrm has no element, nothing freezes water, and the
`ice` terrain is gone. So what its broken claw leaves on the river, what else
in the lair a break changes, and what makes this beast a *frost* wyrm in play
are open. 1707 asks Nick when it builds the trial's lair; this ticket follows
the answer. Ask here if 1707 didn't.

What it builds on:

- **The hunt and the delve**: 1279 (`Hunt` on the world map, rumors,
  tracks, the column) and 1277 (`DelveDef`, generated floors, an authored
  `last` floor), and 1278's dark floors: every floor of a delve is dark,
  its authored `last` battle too (`floor_battle`,
  `crates/content/src/delve.rs`). 1707's trial was played as its own battle
  file has it, so play the lair in the dark before calling its numbers final.
- **The beast**: 1095 (the Beast army and its Beast Phase), 1096 (a beast on
  several tiles, each body tile a part with its HP and its attacks), 1097
  (aiming at a part: the part bar in the forecast, the glowing part, the
  combat frame), 1098 (a broken part falls as terrain, and gives its
  material).
- **Steal the Turn** (1094) and timed presses (1092, 1093).
- **Materials and forging** (1099, 1275, 1748): the wyrm's materials forge
  traits onto base weapons, within the chapter's caps, and its parts go
  on sale in the trade shop once it is slain (1748: the only place the
  generic material this fight pays is spent). The grinder bot and the
  shop-only balance check are 1276.
- **Where the game's content lives**: the acts' world maps, battles,
  maps and data are in the private repository's `content/` (ADR-0117),
  changed with the `content-change` skill (a private branch and pull
  request, and its pin file in this ticket's PR, ADR-0135). Tests of the real content
  follow ADR-0118.
- **The art**: Nick bought the whole Tiny Tales bundle (ADR-0040). Its
  *Epic Monsters* pack (artist Aekashics, named in the bundle's row of
  `THIRD_PARTY_ASSETS.md`) is sorted in
  `assets-private/library/tiny-tales/characters/battler-classes/epic-monsters/`:
  each monster has one still `battler.png`, with no drawn motion, and a
  small walking `map_sprite.png` (a 48 × 80 sheet of 16 × 20 frames, as every
  bought map sprite). The big dragons are larger than the combat scene
  takes: the loader refuses a picture over 240 × 144 (`MAX_SCALED_PX`,
  `crates/content/src/battler.rs`), and Onodoron is 202 × 189, Kothumus
  244 × 177, Ulderria 279 × 224 and Sarendas 308 × 267. Jotundrago
  (138 × 102) fits. 1705 decides which picture the wyrm has and how a big
  one is shown.
  Combat pictures
  come in through the table `BATTLERS` of `cargo xtask battler-import`
  (`crates/tools/src/battler_import.rs`) and map sprites through
  `SPRITES` of `cargo xtask map-sprite-import`. ADR-0051: the credit in
  `assets/data/credits.ron` names the new private files with a narrow
  `private` path, or the test `every_bought_file_has_a_credit` fails.
  How a beast on several tiles is drawn on the map is 1096's, 1097's and
  1705's; this ticket only gives it the wyrm's picture.
- **The trial** (1707): one tuned lair with a four-part beast, whose breaks
  change the ground, and Nick's answers after playing it. This ticket starts
  from its map, battle file and numbers, never from an empty map.
- **What the beast does in its phase, and what a break is worth**: 1704's
  answers in `beasts.md`.

1705 and 1707 each name this ticket in their `blocks`, so they come first
though `blocked_by` doesn't list them.

Amended 2026-12-22 (full audit): picture sizes corrected, the question of
which picture moved to 1705, the lair starts from 1707's, music step added,
pictures and pins as ADR-0146 and ADR-0135 say, 1748 added to `blocked_by`.
([report](../../docs/research/2026-12-22-full-audit.md))

## Nick input

**Answer first:** tickets 0087 (decided, above), 0088 (its delve's
floors) and 1434 (the traits its materials give). **Two questions are asked
here** (`ask-nick`): which of Act 1's three lair sites is the wyrm's
(0087's mockup showed three candidates), and its parts and attacks, starting
from the trial's four parts and what he said of them after playing (1707).
The site can be asked **now**, while 1096–1098 are being built, and so can
its parts and attacks if he wants to say before the trial (1707 then builds
them): this ticket is the last of its chain and shouldn't stop on a design
round. Record the answers in `docs/design/beasts.md` the day he gives them,
and don't ask again what stands there. Its picture is 1705's question, not
this ticket's. Nothing else is asked.
Verified by tests, frame-png pictures and the bots; what is left
to judge by playing goes in the Completion notes for a later playtest.

## Scope

**In (in the private repository's `content/`, by `content-change`,
unless said otherwise):**
- The frost wyrm's data: its parts, their HP and attacks, its total HP, its
  materials (each part's rare one, the body's commons), one outline per part
  on its picture (1097's format), in the formats 1095–1098 made.
- Its lair: the delve's data (floors, levels, the Way Out), and the authored
  last floor: **1707's trial map and battle, reused**, with a slot for each of
  the delve's party, the final numbers and the column's soldiers for the
  three-way fight (1279). It stays **built for its breaks**: each break opens
  or closes a way, as Nick answered (*Context*).
- Its music, by `docs/design/audio.md`: an epic battle track for the lair,
  `victory_grand` for the kill.
- Its hunt on Act 1's world map, at the site Nick picks: the rumor's
  town, the track places, the column.
- The recipes its materials make (1099's data), within the chapter's
  caps, and its parts' trade-shop prices.
- The art (bought, `assets-private/game/`): 1705's picture through the two
  import tables (or the import 1705's build tickets made), its credit in
  `credits.ron`, and
  the bundle's row in `THIRD_PARTY_ASSETS.md` naming *Epic Monsters* as
  used (this repository).
- Balance: the lair in its bands for the three personas, and the
  grinder bot inside Nick's margin (1276); and 1276's delve run on the
  wyrm's whole delve.

**Out (do not do):**
- Any new rule or screen: if the fight needs one, it is a bug or a gap
  in 1092–1099 or 1275–1279; write a ticket (`write-ticket`) and name it
  in the Completion notes.
- Dialogue, scenes or battle notes for the hunt or the lair: dialogue
  writing is paused (0766); they are a writer's ticket after 0772.
- Other beasts (content tickets after this one).
- Drawing or editing the wyrm's art beyond the import tool's recolours
  (`ascii-art`: character art is bought, never drawn).
- Its one-bit Playdate picture by hand: the Playdate build converts every
  PNG under `assets-private/game/` (`crates/content/build.rs`,
  `cargo xtask playdate-images`); if 1069 is done, look at the conversion
  as it says; if not, add the wyrm to 1069's list.

## Implementation steps

**Size (ADR-0092, ADR-0101):** about 120 production lines here (the two
import tables, the credit, a battle's own win cue, a content test) and about 400 lines of
hand-written data in the private repository; about 1,200–1,600 changed
lines in all with tests, the bots' report and the archived ticket
(comparable: a chapter's battle, about 2,250, which has dialogue this
one doesn't).

1. Read the five design docs above, 1095–1099, 1275–1279's code and
   data formats, `content-change`, and ADR-0040, 0051, 0117 and 0118.
   `cargo shuyi private-assets --library` for the bought packs.
2. **The picture**: the pick recorded in `beasts.md` (1705). It is likely in
   the game already, with its credit: 1705's one-picture ticket or 1707
   imports it. Then only check it. If it isn't, add it to
   `BATTLERS` as `frost_wyrm` (its facing and scale) and to `SPRITES`; run
   both import tools. If it is over 240 × 144, show it the way 1705 decided;
   never raise `MAX_SCALED_PX` or shrink the art to get past the check.
   Then push in `assets-private/`; add the credit's `private` paths
   (`battlers/frost_wyrm.`, `units/frost_wyrm.`) and the row's words.
3. **The beast** in the private `content/`: the wyrm's data and its
   materials, then the forge recipes. Run content validation.
4. **The lair**: the delve's data, whose `last` is 1707's battle (moved out
   of the trial: the debug menu's entry goes, or keeps opening this one);
   then the hunt on the act's world map. A content test (ADR-0118: it
   reads the real content when it is checked out) checks that the hunt
   leads to the delve, the delve's `last` is the lair, and the lair
   holds the wyrm in the Beast army.
5. **The music**, by `docs/design/audio.md` (*Music cues*):
   - *The lair:* its battle's `music` is `Cue("battle_epic_a")` or
     `Cue("battle_epic_b")`, both already in the private `audio/audio.ron`.
     The floors above keep `dungeon_tense` (a delve file's default).
   - *The kill:* `victory_grand`, once. `audio.md` keeps it for a win after
     "some other big moment", and it isn't imported yet: import it and take it
     off `RESERVED` (`crates/content/src/audio.rs`). Today every won battle
     picks from the pool `victory` (`VICTORY_MUSIC_POOL`,
     `crates/ui/src/screens/battle/mod.rs`), so a battle file needs an
     optional field naming its own win cue (about 20 lines, with a check that
     the cue exists and a test).
   - Write the pick in `audio.md` as *Claude's pick*, with its credit.
6. **Balance**: `cargo xtask playtest <lair> --bot all` with the army
   that arrives there (0520's arrival army);
   `cargo shuyi autobalance --stage <lair>` on the lair's knobs until the personas land in their bands (0509;
   the wyrm's part and total numbers are its knobs); then 1276's
   grinder check on the lair and the story battles after it, and its delve
   run on the wyrm's delve (are 7 turns fair, do enemies pile up). Put the
   tables in `docs/playtesting.md` and the PR.
7. **Pictures**: frame-png of the hunt's marks on the act's map, the lair with
   the wyrm, the part bar in the forecast, what a broken claw left on the
   ground and the combat scene, in the picture look and on the Playdate. They
   go in the private repository's `pictures/pr/1280/`, on this ticket's
   private branch, and are linked from the PR body; none is committed here
   (ADR-0146).
8. Both pull requests, as `content-change` says: push the private branch,
   `cargo xtask assets-pin --add`, and commit its pin file
   (`assets-private.d/<branch>.rev`) here. The two are open together, and the
   game's merge lands both (ADR-0135).

## Acceptance criteria

- [ ] The content test above passes with the private content checked
      out, and content validation passes.
- [ ] The game's PR carries its pin file, and
      `every_bought_file_has_a_credit` passes on it.
- [ ] The three personas are inside their bands on the lair, and the
      grinder bot is inside Nick's margin (reports in the PR).
- [ ] An integration test (private content checked out) plays the hunt to the
      lair with the bots and breaks the ice claw: the ground changes as Nick
      answered, and its rare material is the player's after the win, as 1098
      does.
- [ ] The frame-png pictures of step 7 are in the private pull request and
      linked from this one.
- [ ] The lair plays its epic cue and the kill `victory_grand`, and
      `audio.md` names both.
- [ ] The delve run's table for the wyrm's delve is in the PR.
- [ ] No story text beyond what public tickets already say is in this
      repository (`cargo xtask check-leaks`, the `content-change` skill).
- [ ] What is left to judge by playing is in the Completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none new unless a data check is missing (then in the format's
  own tests in `trpg-content`).
- Content: the hunt-to-lair test; content validation of every new file.
- Integration / bots: the hunt played to the lair; the personas' bands
  and the grinder bot's margin.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
