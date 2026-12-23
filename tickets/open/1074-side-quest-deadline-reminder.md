---
id: "1074"
title: "The world map says when a side quest closes, asks before one is lost, and opens camp only for something new"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: decision
completed:
---

# 1074 — The world map says when a side quest closes, asks before one is lost, and opens camp only for something new

## Context

Ticket 0069 (2026-10-22) decided that a side quest, and its unique reward,
can be **missed for good**: it needs its character recruited and alive, and
an act's world map closes when the act ends (`docs/design/world-structure.md`,
*Side quest rewards* and *Continents and acts*). Nick: "missed for good, with
some reminder / tracker if the side quest is discovered "deadline in XYZ
time"".

So once a side quest has been **discovered** (unlocked and shown on the
world map), the player is told when it closes, e.g. `Closes when Act 1
ends`. In Act 1 every side quest stays open until the act ends (the outline,
Chapter 6: "Act 1's side quests stay open"), but a later quest may close
earlier (after a given story battle), so the deadline is data on the node.

**What already exists** (1007, `crates/core/src/worldmap.rs`), to test and
not rebuild:

- A quest whose character is dead is closed: its `NodeCondition::Alive`
  reads the roster (`Campaign::member`), so `WorldMap::is_open` is false.
- A quest left when the act ends is gone: winning the map's final battle
  moves the army to the next map (`Campaign::clear_node`).
- A quest is discovered when it is shown (`WorldMap::is_shown`).
- A won quest stays open (`is_open` answers for cleared places first).

What is missing: the deadline as data, closing after an earlier story
battle, the list of quests with their deadlines, and showing it.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the deadline is built on the
world map's own rules, so it no longer waits for 0781, and two additions to
the same menu and flow.

- **The last battle takes the quests with it.** Winning the map's
  `final_node` replaces the act's map at once (`Campaign::clear_node` in
  `crates/core/src/worldmap.rs`), or ends the story when there is no next
  act, as today; and a battle starts on arrival. So one
  Confirm on the last place can cost every side quest still open, and the
  info line and the list below only help a player who goes and looks.
- **Camp opens when it has nothing new.** `CampScreen::has_anything`
  (`crates/ui/src/screens/camp.rs`) is true for good once one conversation
  was seen. `FlowScreen::camp` (`crates/ui/src/flow.rs`) opens on it before
  every battle with Preparations, which is every battle but Chapter 1's,
  random skirmishes included. A visit from the map menu doesn't count
  either. And that menu's `Camp` entry opens an empty screen today, since
  the game has no pair or camp event yet (1073).

## Nick input

**Decision**, one question (`ask-nick`), about part 1 only: *You send the
army to the act's last battle. Does the game ask first?*

- **A (recommended). Only when a side quest would be lost.** The question
  names the open quests and says they close when the act ends; the cursor
  is on No, and No leaves the army where it is. Downside: a player with
  none open gets no warning that the act is ending. Cost: small.
- **B. Always before an act's last battle**, as many role-playing games warn
  before a point of no return; it names the quests if there are any.
  Downside: one more question for everyone. Cost: the same.
- **C. No question:** the info line and the list are enough. Cost: none;
  battles then start on arrival everywhere, as he decided in 1007 ("battles
  forced").
- Or describe your own.

Part 2 (camp) needs no answer. **If his answer is late, land part 2 first**
in its own PR and leave this ticket open.

The rest is verified by tests and `cargo shuyi frame-png` pictures in the PR.
How the reminder looks and reads in play goes on the Act 1 playtest's
checklist (1064).

## Scope

**In, part 1: side quests**
- A side-quest node's **deadline** in the world-map data (`content`):
  `ActEnd` (the default) or `AfterStoryBattle(<node id>)`, validated (only
  on a side quest; the node exists, is a story battle or a `NotBuilt`
  place, and isn't one the quest itself waits for).
- `core`: `is_open` is false for an unwon quest whose `AfterStoryBattle`
  place is cleared. Nothing new is saved and no event is needed: whether a
  quest is closed is worked out from the campaign, as for a dead character.
- A plain-data query (ADR-0004) listing the side quests that are shown, not
  won and still winnable, in the map's order, each with its deadline. Not
  winnable: the deadline has passed, an `Alive` condition fails, or the
  place is `NotBuilt`.
- The reminder: on the world map, a discovered side quest's info line shows
  `Closes when Act 1 ends` / `Closes after <story battle name>`; the map
  menu gets a short list of open side quests with their deadlines. Built as
  a view (plain data) painted by the skin (ADR-0054); the node's mark goes
  in the world-map scene (ADR-0038). Text through the language packs.
- The question before the act's last battle, as Nick answers.

**In, part 2: camp**
- Camp opens **by itself** only when it has something new (a conversation
  or a camp event not seen yet), and never before a random or fixed
  skirmish. It still opens at most once between two battles.
- In the linear chapters, which have no map menu, camp keeps opening between
  two chapters when it has anything to list, so rereading stays possible.
- The world map menu's `Camp` entry is left out while camp has nothing at
  all (the agent's starting rule, like the flow's skipping an empty camp:
  it goes under `### For the Act 1 playtest (1064)`).
- The documents: `supports.md` (*Viewing support conversations*),
  `world-structure.md` (*Saving and camp*, and "camp and Preparations as
  usual" under *The world map screen*, which today contradicts "before each
  story battle"), GDD parts 4 and 6 (`content-change` skill).

**Out (do not do):**
- The Act 1 side quests themselves (1072, 1083, 1084) and their node placement (1070).
- Any new rule for missing a recruit (optional recruits like Gil have no
  reminder; Nick only asked for side quests).
- Changing when side quests unlock.
- The engine's quest format (`QuestRon`, `QuestLog`): it reads story
  variables, so the map's state would have to be mirrored into them. Say in
  the Completion notes that it goes unused here, and why.
- How camp looks and what it remembers (1709); marks for new places and
  towns, a `NEW` mark on the menu's `Camp`, and turning back from a battle
  (all asked in 1710).

**Either order with 0781:** a quest opened or closed by a story variable
uses `NodeCondition::Flag` and needs nothing here. If 0781 is done and
mirroring the map's state for a `QuestLog` would cost less than about 150
lines, it may be used instead.

## Implementation steps

1. Read `world-structure.md` (*Side quest rewards*), 1007's node data and
   world-map state, and its screen's view/skin split.
2. Add the deadline field to `WorldNode` (`#[serde(default)]`, `ActEnd`)
   and to the loader's `RawNode` (`crates/content/src/worldmap.rs`, which
   refuses unknown fields), its checks beside `check_places`, and its line
   in `assets/worldmaps/README.md`.
3. In `core` (`worldmap.rs`): the check in `is_open` and the query, tests
   first. Update the module docs' *Open places*.
4. In `ui` (`screens/world_map.rs`): the line in `panel` and the list from
   the map menu (`MenuEntry`), as view data painted by each of the
   screen's skins (`world_map/glyph.rs`, `picture.rs`, `playdate.rs`);
   text keys in the language packs (`cargo shuyi check-text`). Controls by
   the `keyboard-input` skill.
5. The question: `WorldMapScreen::confirm` (`crates/ui/src/screens/world_map.rs`)
   sends `WorldCommand::TravelTo`, and core moves the army at once, so ask
   **before** the command. Ask when the place under the cursor is open and the
   walk would **end** at the map's `final_node`, not won yet: an unwon battle on the way stops the army, so sending it
   past the last place counts, and sending it there while another unwon
   battle stops it first doesn't. `WorldMap::route` gives the way. Read the
   open quests from step 3's query. The question is in the view, painted by
   every skin (glyph, picture, Playdate).
6. Camp: add `CampScreen::has_news` beside `has_anything`, sharing the test
   with the private `news`. In `FlowScreen::start_battle`, call `camp` only
   with news and when the battle's `BattleKind` is not `FixedSkirmish` or
   `RandomSkirmish`; `next_chapter` keeps `has_anything`. Update the module
   docs at the top of `flow.rs`. In `world_map.rs`, `MenuEntry::entries`
   takes the campaign too and leaves `Camp` out without `has_anything`. The
   tests in `world_map/playdate/tests.rs` compare the list with
   `MenuEntry::ALL`: give them a campaign with something at camp.
7. Say in the PR that part 2 narrows a written starting rule of the agent's
   (1003: camp is offered before each story battle's Preparations), not an
   answer of Nick's.
8. Expected size: about 280 production lines. Part 1 about 180 (one data
   field and its check, one line in `is_open`, one query, one list view and
   its skins, one question), judged by 1007's town-node info line; part 2 about 60
   to 100.

## Acceptance criteria

- [ ] A discovered side quest shows its deadline on the world map and in
      the map-menu list (snapshot).
- [ ] An unwon quest closes after its `AfterStoryBattle` node is won, and at
      once when its character dies in Classic; it then leaves the list
      (unit tests, named after the rule). A won one stays open.
- [ ] A world map with a deadline naming an unknown place, or one the quest
      waits for, is refused by content validation.
- [ ] Sending the army to `final_node` asks, or doesn't, as Nick answered;
      No leaves the army where it was (harness test).
- [ ] After a conversation was seen and with nothing new, a battle goes
      straight to Preparations; with a new one, camp opens once before a
      story battle and not before a skirmish.
- [ ] The map menu has no `Camp` entry with nothing at camp, and has one
      with a conversation, seen or new.
- [ ] `supports.md`, `world-structure.md` and GDD parts 4 and 6 say so.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: deadline passing, character death, the act ending, the query;
  validation errors.
- Property: a closed side quest never becomes playable again.
- Snapshot / integration: the info line and the map-menu list; the question
  with a quest open, with none open, and with a nearer unwon battle that
  stops the army first.
- Integration (the test pairs of `assets-test/data/supports.ron`): the flow
  and the map menu with nothing, something seen and something new; the
  linear chapters still offer camp between them.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
