---
id: "0053"
title: "Decide: multiplayer — which modes, how armies are set up, fairness, servers"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["0903"]
nick_input: decision
completed:
---

# 0053 — Decide: multiplayer

## Context

Nick, 2026-10-04 and 2026-10-05
([`docs/design/replayability.md`](../../docs/design/replayability.md),
*Multiplayer*): "my idea was somehow having multiplayer but it might be
hard to make it work in a good way", and then:

> "for multiplayer we'll have a 00 ticket for designing through these
> options and their tradeoffs etc. before implementation details. and this
> will all be much after single-player launch anyway."

**Blocked until the single-player game has launched** (0903, Steam
readiness, is the last release ticket today; if a later launch ticket is
written, move this ticket's `blocked_by` to it).

His first reactions to the five options the agent listed:

| Option | What it is | Nick |
| ------ | ---------- | ---- |
| 1. Hotseat | Two players on one machine, Advance Wars style | "sure, but need to think about how we set up opposing armies (does it use save files, do we just let ppl pick units, is there an army budget, who goes first, how are unit placements determined)" |
| 2. Play by link | Each turn is a short code or link pasted into a chat; async; no servers | "maybe" |
| 3. Ghost armies | Fight someone's army run by the AI (Super Auto Pets, Hearthstone Battlegrounds) | "decent, need army budgets though or tiers like pokemon showdown to balance" |
| 4. Co-op skirmishes | Two players split one army's units | "maybe... but it might just be a nuisance... though I guess it might be ok." |
| 5. Live online PvP | Matchmaking, real time turns | "I do want this but I agree..." |

What makes it cheaper for us than for most games: the core is
deterministic (ADR-0004, ADR-0019), so a match is its start plus a list of
commands. Two machines only send each other moves (lockstep), never game
state, and a replay is free.

**The engine's networking (added by 1101, 2026-10-14).** engine ADR-0006 plans
networking as engine layers, built as engine work and never in front of
the game: an in-memory network and lockstep (1140), a relay server with
room codes (1141), the browser through our own JS plugin (1142), LAN
play (1143), Steam lobbies and relayed P2P (1144), sessions and a lobby
screen (1145), a referee server that holds the seed and the fog for
ranked play (1146), real-time rollback (1147), accounts, matchmaking and
Glicko-2 ratings (1148), and chat channels with moderation tools (1149).
Use it in the comparison: it changes the size of each option (for
example, live PvP over lockstep and the relay is a few game tickets once
1140–1145 exist; ranked play needs 1146 and 1148 and a server we run).
Global chat is a decision about moderation and legal duties
(engine ADR-0006 §8, 1150), so add it as a question if Nick wants chat at all.

**What the engine has built so far (the pin move of 2026-11-27,
`docs/engine/pins.md`):** `shuyi-net` (feature `net`), split out of 1140:
the `Transport` trait every network goes through, and an in-memory
network of seats (engine PR #608, 2613) whose `Unreliable` messages can be
lost, duplicated and reordered, and every delivery delayed, from a seed
(#614, 2620), so a match's lockstep can be tested on bad links without a
machine. Engine ADR-0155 plans real-time rooms. Lockstep itself (the rest
of 1140), the relay and the other layers above aren't built: say so in
the size of each option.

**Since the pin move of 2026-11-29 (`230080db` → `4a7b556f`):** the
real-time rooms are built, for games that run on a fixed tick
(`TickSim`), not for turns: a server-authoritative room with bots in its
empty seats and players dropping in and out (#642, 2614), a client that
follows a room's frames behind a jitter buffer, checks its hash and
resyncs (#658, 2621), and a quick-play director that seats a player in a
room with a free seat (#669, 2615). A turn-based match doesn't run on a
room as they stand; name them in an option only as what the engine has
for real-time games, and the bot-in-an-empty-seat idea as one a
co-op or PvP option could borrow (the game's own bots, `crates/bots`,
already play a side).

**Since the pin move of 2026-12-01 (`4a7b556f` → `81ff016f`):** a
desktop game can reach a server: `shuyi::net::connect(url)` gives a
`Transport` over a WebSocket (`ws://` or `wss://`), behind `shuyi`'s
`net` feature, off by default, about 1.6 MB more in a game that
connects; on the web it says unsupported until engine 1142 (#760,
2617). Unlike the rooms it isn't tied to `TickSim`, so a lockstep match
of turns could send its commands over it once a relay (1141) or a
server of ours exists: count it in the size of options 2 and 5. The
real-time rooms now bound their catch-ups and let a player go whose
game keeps diverging, its seat to a bot (#725, 2623); still for tick
games only.

**Since the pin move of 2026-12-04 (`81ff016f` → `0839c3e5`):** the web
build reaches a server too: `shuyi::net::connect` dials the browser's
WebSocket through the engine's own JS plugin (#824, 1142), so web and
desktop players can share a relay once one exists. `shuyi-server`, a
headless library, runs a director's rooms over WebSocket on one port,
with limits per connection and address, a health check and a clean stop
(#796, 2616): the server of a real-time room, still for tick games, but
the shape a relay or referee of ours would take. The in-memory network
now stalls and cuts links, the reliable channel included (#787, 2639),
so a turn match's drop and reconnect can be tested without machines.
None of it is lockstep for turns or a relay (1140's rest, 1141): count
those in options 2 and 5 as before.

**Since the pin move of 2026-12-13 (`670e4f93` → `c9b95f1a`):** lockstep
for turns is built (#909, 1140, engine ADR-0215) over `TurnRules`, which
the game's `BattleState` already implements (`docs/engine/boundary.md`,
item 7). It commits each roll and reveals it after the move, catches up
a peer that comes back, finds a desync by hash and refuses another
build. It costs about 78 KB in a web build (#932). It plays only over
the in-memory network today: the relay (1141) and LAN play (1143) are
still parked, so options 2 and 5 still count a relay or Steam's relay as
unbuilt. A command must hold no float, no skipped field and no untagged
enum. The game's `Command::Act` skips its `mount` field when `None` (so
older play records read the same), so an online option's tickets need a
small change there (send `mount` always, or a lockstep-only command
form): count it in the size of options 2 and 5.

What Steam gives (Nick: "doesn't steam provide servers somehow"), as told
to him on 2026-10-05; **re-check against Valve's Steamworks documentation
on the day**:

- **Gives, free:** lobbies and matchmaking; connections between players
  relayed through Valve's network (Steam Datagram Relay), which hides IP
  addresses and gets through home routers; leaderboards that can carry a
  file; Steam Cloud; Workshop. Remote Play Together streams a local
  (hotseat) game to a friend online with no work from us.
- **Doesn't give:** a server that runs our game. Lockstep doesn't need one.
  It is needed for **ranked ratings** (Steam leaderboards trust the player's
  game, so they can be cheated).
- **Other costs:** a modded game could compute the dice before a move is
  committed, so each roll needs a secret part from both sides that is only
  revealed after the move is locked in. The engine's lockstep does this
  commit-reveal (since the pin move of 2026-12-13), so it is no longer a
  cost on the game. The web
  build can't use Steam, so web ↔ Steam play needs a relay of our own.

## Nick input

**Decision**, after a written comparison of the options. Run with the
`ask-nick` skill, one question at a time, each with options from real games
and "describe your own".

## Scope

**In:**
- A written comparison of the five options: what each costs to build and
  run (networking, servers, anti-cheat, balance, content), what it needs
  from the single-player game, and what players get. Re-check the Steam
  facts above.
- The questions below; the answers in `replayability.md` (*Multiplayer*)
  or a new `docs/design/multiplayer.md` if it grows; the
  `docs/design/README.md` row.
- The implementation tickets for the first mode Nick picks.

**Out (do not do):** any game code or networking; an ADR for the network
design (the first implementation ticket writes it); anything before the
launch.

## Implementation steps

1. Write the comparison (step "In" above), with a rough size for each
   option (number of tickets, any monthly server cost).
2. **Ask Nick**, in this order:
   1. **Which modes, in which order.** From the comparison.
   2. **Where an army comes from.** Options: fixed armies per map (Advance
      Wars); a team imported from a campaign save (Fire Emblem Fates'
      castle battles, Awakening's StreetPass teams); a draft from a shared
      pool; built freely from any unit.
   3. **Keeping it fair.** Options: a point budget (Warhammer); tiers of
      units (Pokémon Showdown, Nick's example); every unit scaled to one
      level (Pokémon's Level 50 rule); mirrored armies.
   4. **Who goes first.** Options: alternate or random; the second player
      gets something back (an extra unit, more points, or the first player
      can't attack on turn 1).
   5. **Where units start.** Options: deploy zones the map sets; both
      players place their units in secret, then both are shown at once;
      fixed starting tiles.
   6. **Maps.** Symmetric maps made for PvP, or campaign maps; and whether
      the bots balance them by playing both sides until each wins about
      half the time (as 0509 does for single-player).
   7. **Ranked or not**, and whether to pay for a server to make ranks
      trustworthy.
   8. **The web build:** included (needs our own relay) or Steam only.
3. Record each answer verbatim and as a rule.
4. Write the implementation tickets for the first mode (`write-ticket`); the
   first of them writes the networking ADR.

## Acceptance criteria

- [ ] The comparison exists, covers all five options, and its Steam facts
      are re-checked with a source link.
- [ ] Every question above has Nick's answer, verbatim, in the design doc.
- [ ] The first mode's implementation tickets exist; `cargo xtask
      ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
