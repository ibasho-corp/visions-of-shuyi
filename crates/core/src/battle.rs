//! A battle: its state, the [`Command`]s that change it and the [`Event`]s
//! they produce (ADR-0004 rule 2). The UI animates events, the AI issues the
//! same commands as the player, and saves and replays store the state and
//! the commands.
//!
//! # Rules
//!
//! Sources: `docs/design/turn-structure.md` (phases, actions, reinforcements,
//! turn limits) and `docs/design/death-and-difficulty.md` (falling units,
//! loss conditions).
//!
//! - **Phases.** Each turn runs `Player → Enemy → Beast → Other`
//!   ([`Phase::ALL`]; `Beast` is the [`Faction::Beast`] of a legendary
//!   beast, ticket 0087; `Other` is the `Ally` and `Neutral` factions),
//!   then `turn += 1`. The battle starts at turn 1, Player phase.
//!   [`Command::EndPhase`] moves to the next phase that has living units or
//!   reinforcements arriving; a phase without either is skipped (no event),
//!   so a battle with no beast never has a Beast phase. The turn still
//!   advances after the last phase's slot (Other), whether or not it ran.
//! - **Beasts** (`docs/design/beasts.md`, *A third army*): a beast is
//!   hostile to every other faction, Neutral included, and every other
//!   faction to it ([`Faction::is_hostile_to`]), so the AI's enemies and
//!   the beast fight each other as they fight the player. *Claude's
//!   starting rules* (ticket 1095), for example a lair with the player's
//!   army, a rival column of brigands and a frost wyrm:
//!   - the wyrm gains no EXP, and may use arts like an enemy boss;
//!   - a **rout** counts only the brigands: killing them all wins, the
//!     wyrm still standing. A beast fight is won by defeating the wyrm
//!     ([`Objective::DefeatUnit`]);
//!   - when such a fight is won with fleeing leftovers, the brigands flee
//!     and the wyrm never does (it has no retreat).
//! - **Phase start**, in this order: every unit of the phase becomes ready
//!   (`acted = false`); the phase's reinforcements that are due arrive,
//!   already done ([`Event::UnitsArrived`]); then [`Event::PhaseStarted`]
//!   (before all that, tiles the phase's side set burning burn out, then
//!   the element states it made whose rounds are up end, see *Terrain*
//!   below)
//!   (the banner). Units of other phases keep their `acted` flag (drawn
//!   dimmed until their own phase).
//! - **Auto-end is not here.** Ending the player phase when every unit has
//!   acted is a player setting handled by the battle screen, which issues
//!   `EndPhase` itself; AI phases end when the AI issues `EndPhase`.
//! - **Acting.** [`Command::Act`] commits a move and one action together
//!   (and a rider's change of mount between them, below), so the UI can let
//!   the player cancel a move freely before choosing the action. The unit must be on the map, belong to the current phase, not
//!   have acted, and `dest` must be a tile it can stop on
//!   ([`reachable`]). After the action it is done. No
//!   Canto: a unit never moves after its action (but see *Extending* below).
//! - **Attacking** names a loadout slot. The weapon there must be one the
//!   unit can wield, and the target a hostile unit on the map within its
//!   range *from `dest`*. Attacking equips that weapon ([`Event::Equipped`]
//!   if it changed). The defender counters with its equipped attack (a weapon
//!   it can wield, or an attack spell with uses left), if the attacker is in
//!   range. The combat uses [`forecast`]
//!   and [`resolve`] with the battle's [`SimRng`] and the item table's
//!   [`combat_rules`](ItemTable::combat_rules); each side's stats are
//!   gear-adjusted ([`Unit::combat_input`]); terrain comes from each unit's
//!   tile. Normal attacks cost no durability.
//! - **Spells** ([`UnitAction::Cast`], rules in [`crate::spell`]): the unit
//!   must have learned the spell and have a use left. At battle start every
//!   unit gets full uses (of its spells and its non-attack actives) and, if
//!   it has nothing equipped, its
//!   [default equip](Unit::default_equip) ([`Unit::prepare_for_battle`]).
//!   - An **attack spell** targets a hostile unit in the spell's range from
//!     `dest`, equips the spell ([`Event::Equipped`] if it changed) and fights
//!     exactly like a weapon attack ([`Event::SpellCast`], then
//!     [`Event::CombatResolved`]). Each side that struck with a spell spends 1
//!     use, however many strikes it made ([`Event::SpellUsesChanged`],
//!     attacker first, right after the combat); a defender that fell before
//!     striking spends nothing. Spells give no weapon EXP.
//!   - A **heal spell** targets an ally ([`Faction::is_allied_to`]) other than
//!     the caster, in range from `dest`, below max HP. It restores
//!     `min(heal_power + Mag, max HP − HP)` (gear-adjusted Mag), with no roll
//!     and no counter ([`Event::SpellCast`], [`Event::Healed`],
//!     [`Event::SpellUsesChanged`]).
//!   - A **tile cast** ([`CastTarget::Tile`], `magic.md` "Terrain magic")
//!     needs a spell with a [`terrain_effect`](SpellDef::terrain_effect) or
//!     an element the [element table](crate::element) reacts with. The
//!     tile must be on the map and in the spell's range from `dest`. An
//!     attack spell is equipped, as for an attack ([`Event::Equipped`] if
//!     it changed; Nick). On an empty tile (the caster at `dest` counts)
//!     of a terrain in the effect's `from` with no stored state, the tile
//!     becomes `to` at once ([`Event::SpellCast`],
//!     [`Event::TerrainChanged`], [`Event::SpellUsesChanged`]). Otherwise,
//!     on any tile its element reacts with, occupied or not, it reacts
//!     ([`Event::SpellCast`], the reaction's events, see *Element states*
//!     below, [`Event::SpellUsesChanged`]); its power, for a shock, is the
//!     spell's might. No damage to a unit on the tile, no counter.
//!     Refused otherwise: [`CommandError::NoTerrainEffect`] (neither),
//!     [`CommandError::TileOccupied`], [`CommandError::WrongTerrain`].
//! - **Terrain** lives in the battle's own copy of the map
//!   ([`BattleState::map`]), which movement and combat read, so a changed
//!   tile counts at once. It changes only with an [`Event::TerrainChanged`].
//!   A tile whose effect lasts
//!   [until the caster's next phase](EffectDuration::UntilCastersNextPhase)
//!   (a burning forest) is [`Burning`]: when the caster's side's phase next
//!   comes round, first thing, a unit standing on it takes its `damage`
//!   ([`Event::BurnDamage`]; never below 1 HP, not reduced by Def or Res),
//!   then it becomes its `then` terrain; only then do reinforcements arrive
//!   (Nick). A unit can be on a burning tile only if it arrived there as a
//!   reinforcement or the fire started under it (a reaction). A fire Oil
//!   fed ([`ReactionEffect::Longer`](crate::element::ReactionEffect::Longer))
//!   skips that many burn-outs first. This happens even if that phase is
//!   then skipped for having no units (*Claude's starting rule*: otherwise
//!   a fire cast by a side that was wiped out would burn for ever). Then
//!   the element states the phase's side made count a round down, and
//!   those at 0 end, in `(y, x)` order ([`Event::TileStateChanged`]),
//!   leaving their `then` state; a battle file's states last for good.
//! - **Element states** (`magic.md` *Element states on tiles*; data and
//!   lookups in [`crate::element`], carried out here): a tile's state is
//!   the one stored on the map ([`BattleMap::states`]) or its terrain's
//!   own ([`BattleState::tile_state`]).
//!   - **A reaction** happens when a tile cast's element meets a tile, or
//!     after a combat: each side whose attack has an element and hit at
//!     least once (counters too) reacts with the tile of the unit it hit,
//!     once per combat however many strikes hit, the defender's tile first
//!     (right after [`Event::CombatResolved`]); its power is its first
//!     hit's damage. Physical attacks have no element and never react. The
//!     row's events: [`Event::ElementReacted`], then in the row's order
//!     [`Event::TerrainChanged`] and [`Event::TileStateChanged`] (a state
//!     set or ended; frozen water becomes `ice`, and back), a fire started
//!     (into the burning list, made by the striker's side) or put out
//!     (its `then` terrain at once, nobody burnt), [`Event::ElementDamage`]
//!     (blaze, shock, a hurt; it may fell the unit), [`Event::Pushed`]
//!     (bumped off a tile it can't stand on: to the nearest free tile it
//!     can, breadth-first in [`Dir::ALL`] order; Wind's push, Shove's
//!     rule, onward from the attacker), [`Event::EffectApplied`] (rooted:
//!     Mov 0 until the end of its next phase). Units a reaction fells,
//!     other than the two fighters, leave the map at once
//!     ([`Event::UnitFell`]); the fighters fall with their combat.
//!   - **Steam** stops an attack between two tiles 2 or more apart when
//!     either is in it ([`CommandError::AttackBlocked`], and no Overwatch
//!     shot); a tile cast isn't an attack.
//!   - **Oily** ground costs more to move onto ([`crate::movement`]).
//!   - **Charged**: a unit that ends a move on it takes its shock
//!     ([`Event::ElementDamage`] right after [`Event::UnitMoved`]); one it
//!     fells doesn't act.
//! - **Marks** (`magic.md`, *An element left on a unit*, ticket 1439; the
//!   pair table is `elements.ron`'s, [`MarkRules`](crate::element::MarkRules);
//!   *the agent's starting rules* where `magic.md` is silent are marked
//!   (agent)). A unit holds at most one mark ([`Unit::mark`]); a unit
//!   without one standing on a wet tile counts as marked with Water
//!   ([`BattleState::mark_on`]).
//!   - **Once per combat** (agent, as a tile reaction is): each side
//!     whose attack has an element reacts with the mark of the unit it
//!     hit through its first hit that lands. Before the combat, a pair's
//!     damage change goes in the forecast
//!     ([`Reactions::boosts`](crate::combat::Reactions::boosts)): it
//!     applies to that first hit only (agent), after mitigation (Weak's
//!     ×3 might under it) and before a crit, rounded down. Previews and
//!     the AI read the same forecast.
//!   - **After the combat**, for the defender's hits then the attacker's:
//!     the unit reaction, then the tile's (above). With a pair: its
//!     [`Event::MarkReacted`], the mark used up, and the hit leaves no
//!     mark of its own (agent, like Genshin's), then what the pair does:
//!     overload's [`Event::ElementDamage`] to each unit on the 4 tiles
//!     around and [`Event::Pushed`] of each a tile away from the target
//!     (Shove's rule, no damage if it hits something; agent), in
//!     [`Dir::ALL`] order; ignite's fire under a forest or oily target (a
//!     Fire tile reaction there); frozen's root (as Ice on wet);
//!     charged's half of the hit to every other unit marked with Water
//!     within 2 (any side, its mark kept; agent); brittle's Def −3
//!     ([`Event::EffectApplied`], until the end of its next phase; not on
//!     a unit of the phase being played, as a root; agent); swirl's
//!     [`Event::Marked`] of the units on the 4 tiles around with the
//!     pair's other element, unless they hold another mark (agent: a
//!     swirl never sets off a second reaction). Without a pair the hit
//!     marks the unit ([`Event::Marked`]): a new element replaces the old
//!     one (Ice or Lightning on Oil; agent), the same one renews it. An
//!     absorbed hit (an Absorb affinity) neither marks nor reacts with the
//!     mark (agent; the tile still reacts). Damage a reaction does never
//!     marks; it may fell a unit, which leaves the map as above.
//!   - **How long:** until the end of the marked unit's next phase
//!     (`phases`): at the end of each phase, before anything else, the
//!     marks of that phase's side count down and those at 0 end, in unit
//!     order ([`Event::MarkExpired`]). A mark put on in the unit's own
//!     phase (a counter's) lasts through its next one too (agent).
//!   - **Oil**: an Oil mark takes 1 Mov away ([`Unit::move_points`]).
//! - **Powder kegs** (`magic.md`, *Powder kegs*, ticket 1443; the numbers
//!   are `elements.ron`'s, [`KegRules`](crate::element::KegRules)): a keg
//!   ([`BattleMap::kegs`], placed by the battle file) blocks its tile as a
//!   downed unit does ([`BattleMap::blocks`]). It isn't a unit: nobody
//!   attacks it. *The agent's starting rules* where `magic.md` is silent
//!   are marked (agent).
//!   - **The fuse** is lit ([`Event::KegLit`], `fuse` actions) by a tile
//!     cast at the keg's tile of any element but Fire, or a kick, and
//!     stays lit. Each `Act` of an **Enemy**-phase unit burns one of every
//!     fuse lit before it began ([`Event::KegFuse`]), after its action;
//!     the player's, beasts' and green units' don't (agent), nor one whose
//!     unit fell before acting (an Overwatch shot, a charged tile).
//!   - **Fire sets it off at once**: a Fire tile cast at its tile, its
//!     tile set burning (a forest, a blaze through oil), another keg's
//!     blast reaching it.
//!   - **The blast** comes at the end of the action that set it off or
//!     burnt its fuse to 0, before the unit's [`Event::UnitActed`] and the
//!     outcome check: [`Event::KegBlew`] with its tiles
//!     ([`BattleState::blast_tiles`]): its own, then up to `reach` each
//!     way in [`Dir::ALL`] order, an arm ending before a wall (a tile no
//!     movement type can enter, but a fire; agent) or the map's edge, and
//!     on another keg, which goes off next. Every living unit there takes
//!     `damage` ([`Event::ElementDamage`]), then Fire reacts with each
//!     tile, then Oil does, by the table (forests burn, ice cracks, water
//!     steams, oil spills on open ground, a fire burns longer), made by
//!     the acting side. Units it felled leave the map; an acting unit that
//!     fell has no `UnitActed`.
//!   - **Kicking** ([`UnitAction::Kick`], [`ActionKind::Kick`]): any unit
//!     next to a keg after its move; refused with no keg there
//!     ([`CommandError::NoKeg`]) or none next to `dest`
//!     ([`CommandError::KegTooFar`]). The keg slides straight away from
//!     the kicker ([`BattleState::kick_end`]) until the next tile is off
//!     the map, holds a unit or a keg, is blocked, or is no keg ground (a
//!     ground unit can stand there and its terrain holds no state but the
//!     slick one: not water); rough ground (a ground unit's move cost of
//!     2 or more) stops it on it unless it is frozen (agent), so on ice it
//!     slides the whole lane ([`Event::KegKicked`]). Then its fuse is lit.
//!     The AI never kicks, and keeps out of a lit keg's blast
//!     ([`crate::ai`]).
//! - **Weapon EXP.** After a combat, each side still on the map that struck
//!   gains weapon EXP in its weapon's kind ([`Event::WeaponExpGained`], then
//!   [`Event::WeaponRankUp`] if its rank rose; attacker first), before
//!   anyone falls. See [`crate::item`] for the formula; a Combat Art
//!   doubles its user's base.
//! - **Items** ([`UnitAction::UseItem`]): a player unit uses a consumable
//!   from the shared [`BattlePack`]. The target is the unit itself or a non-hostile
//!   unit adjacent to `dest`. The item is used up ([`Event::ItemUsed`]),
//!   heals ([`Event::Healed`], never above max HP) and ends the action.
//!   A **green unit** uses its own items instead ([`UnitAction::UseOwnItem`],
//!   ticket 0513: [`Unit::carried`], never the pack), the same way and with
//!   the same events. The battle's [`Event::ItemUsed`] doesn't say whose
//!   item it was: only green units carry items and only player units use
//!   the pack, so its `unit` says it. A new action rather than a source on
//!   `UseItem`: every `UseItem` already written (the menus, the bots, the
//!   play records) stays as it is. Carried items can't be traded or taken,
//!   and nothing carries over after the battle (green units aren't in the
//!   roster).
//!   **Seals can't be used in battle** (Nick, ticket 0603): promotion and
//!   reclass happen between battles ([`crate::progression`]); a seal found
//!   in a chest goes to the stock.
//! - **Shops** ([`UnitAction::Shop`]): a player unit on a shop tile applies
//!   one or more [`ShopTxn`]s in order, with the party's
//!   [`gold`](BattleState::gold) (rules in [`crate::shop`]). An empty list is
//!   refused (leaving a shop without doing anything is not an action).
//!   Bought weapons, armour and accessories go to the unit's free loadout
//!   slot (armour only if its class wears it), else the
//!   [`stock`](BattleState::stock); a bought weapon is equipped if the unit
//!   had none equipped and can wield it. Bought consumables go into the
//!   battle pack, past its cap if need be. Selling the equipped weapon equips
//!   the first other weapon the unit can wield (if any). Each transaction
//!   emits [`Event::Bought`], [`Event::Sold`] or [`Event::Repaired`] (then
//!   [`Event::Equipped`] if that changed), then [`Event::GoldChanged`]. If
//!   any transaction fails, none is applied.
//! - **Chests** ([`UnitAction::Open`]): a player unit on an unopened chest
//!   opens it ([`Event::ChestOpened`]): gold goes to the party (then
//!   [`Event::GoldChanged`]), a consumable into the pack, equipment into the
//!   stock. A chest opens once. There are no gift villages (0069): houses
//!   are only for a village goal (below).
//! - **Saving the village** ([`VillageGoal`], ticket 0313;
//!   `turn-structure.md`, *Save the village*): a battle may have a village
//!   goal, beside its [`Objective`]: its houses (every `house` terrain
//!   tile, found by `content`), a minimum to save and a reward for each
//!   house past it. Each house is standing, saved or burned
//!   ([`HouseState`], in [`BattleState::village`]); saved and burned are
//!   for good.
//!   - **Evacuate** ([`UnitAction::Evacuate`]): a player unit on a
//!     standing house's tile saves it ([`Event::HouseSaved`]). Refused for
//!     other units ([`CommandError::PlayerOnly`]), off a house
//!     ([`CommandError::NoHouse`]) and on a house saved or burned
//!     ([`CommandError::HouseAlreadySaved`], [`CommandError::HouseLost`]).
//!   - **Burning**: at the end of the action of an enemy marked as a
//!     [raider](Unit::raider) still on the map, every standing house on its
//!     tile or one of the four beside it burns ([`Event::HouseBurned`],
//!     `(y, x)` order) and its tile becomes the goal's burnt terrain,
//!     which gives no bonus (Nick; [`Event::TerrainChanged`] after each),
//!     right before [`Event::UnitActed`] and the outcome check. A raider offered a move after its attack burns where that
//!     move ends instead. Diagonals don't count (*Claude's starting
//!     rule*, as for attacks). Being pushed or arriving burns nothing.
//!   - **Loss**: the moment fewer houses than the minimum are left
//!     unburned, the battle is lost (with the other loss conditions).
//!   - **Win**: the houses still standing count as saved
//!     ([`Event::HouseSaved`] with no unit), then each house saved past
//!     the minimum gives the next of the goal's rewards
//!     ([`Event::HouseReward`]), taken as a chest's loot; after the EXP
//!     pool's shares and the leftovers' flight, before
//!     [`Event::BattleEnded`].
//! - **Skills** ([`crate::skill`] has the skill rules):
//!   - **Passives** of both sides, the **timed effects** on them, and the
//!     **ally auras** of other allied units (green ones too) in reach feed
//!     each combat: [`CombatMods`](crate::combat::CombatMods) and stat
//!     bonuses on its [`CombatantInput`], so the forecast shows them. Stat
//!     bonuses from skills count in combat only and may pass the hard ceilings. "Moved"
//!     conditions count the tiles of the attacker's path; a unit attacked
//!     has moved 0.
//!   - **Combat actives** are an option of an attack
//!     ([`UnitAction::Attack`]'s `active`, paid from the attacking weapon)
//!     or of an attack spell's cast ([`UnitAction::Cast`]'s `active`: spell
//!     actives, paid with 1 extra use). The unit must be able to
//!     [use](Unit::usable_active) it, the attack must suit it
//!     ([`WeaponReq`](crate::skill::WeaponReq)) and the cost must be payable
//!     ([`check_cost`](crate::skill::check_cost)). Events:
//!     [`Event::SkillUsed`], then the payment ([`Event::DurabilitySpent`] or
//!     [`Event::SpellUsesChanged`]), then the combat. Its bonuses count in
//!     this combat; a stance rider counts in it too if its
//!     [`this_combat`](crate::skill::Stance::this_combat) says so (once), and
//!     is then applied ([`Event::EffectApplied`]) if the user still stands; a drain
//!     heals the user after the combat ([`Event::Healed`]). A weapon the
//!     payment brought to 0 breaks after the combat ([`Event::ItemBroke`],
//!     before anyone falls).
//!   - **Other actives** ([`UnitAction::UseSkill`]) spend one of their own
//!     **uses per battle** ([`SkillCost::Uses`](crate::skill::SkillCost::Uses),
//!     [`Event::SkillUsesChanged`]): no weapon is needed and no durability
//!     is spent, and with no use left they are refused
//!     ([`CostError::NoUsesLeft`]). Every unit's uses are filled at battle
//!     start ([`Unit::prepare_for_battle`]). One whose data still costs
//!     durability is paid from the **equipped** weapon (so a unit with a
//!     spell or nothing equipped can't use it). They end the action: a buff
//!     on the user or on the other
//!     allied units in reach of `dest` ([`Event::EffectApplied`] each; none
//!     in reach: refused), a heal of the wounded other allied units in reach
//!     by `Mag + power` + [`heal_bonus`] (none wounded: refused), or
//!     **Shove**. Area actives
//!     never include the user (*Claude's starting rule*).
//!   - **Shove** pushes a hostile unit adjacent to `dest` 1 tile straight
//!     away from it ([`Event::Pushed`]). If that tile is off the map, holds
//!     a unit or can't be entered by the target, the target **stays** and
//!     takes the skill's collision damage (Nick). Pushed into a burning tile
//!     (`magic.md`), it takes the collision damage and lands on the nearest
//!     free tile it can stand on: the first free neighbour of the burning
//!     tile in [`Dir::ALL`](crate::geom::Dir::ALL) order (its own tile is
//!     one, so it never lands further away). A unit it is pushed into takes
//!     the same damage ([`Event::CollisionDamage`]). Collisions can make
//!     either unit fall ([`Event::UnitFell`], pushed unit first; Nick).
//!   - **Moving after an attack** (`turn-structure.md`): after an attack
//!     with a post-action move (Vault, Swoop), if the unit still stands
//!     and has somewhere to go, it is offered the move
//!     ([`Event::MoveAfterOffered`], instead of `UnitActed`) and chooses it
//!     after seeing the combat (Nick): [`Command::MoveAfter`] to a tile within
//!     that many steps through empty tiles it can enter
//!     ([`BattleState::move_after_tiles`]), or to stay. Until then every
//!     other command is refused ([`CommandError::MoveAfterPending`]). The
//!     move ends its action ([`Event::UnitMoved`], [`Event::UnitActed`]).
//!   - **Timed effects** end at the start of their
//!     [`until`](crate::skill::TimedEffect::until) phase, right after its
//!     burn-outs, even if that phase is then skipped
//!     ([`Event::EffectExpired`]).
//!   - **Heal spells** and Sanctuary restore the caster's passives'
//!     [`heal_bonus`] more (White Magic; Nick).
//!   - **Who uses them**: player units, enemy [bosses](crate::unit::Role::Boss) and
//!     green units that aren't [non-combat](crate::unit::Role::Noncombatant) ones; any
//!     other unit is refused actives and arts
//!     ([`CommandError::ArtsNotAllowed`]; `combat-arts.md`).
//! - **Combat Arts** ([`crate::art`] has the art rules;
//!   `docs/design/combat-arts.md`): an option of a weapon attack
//!   ([`UnitAction::Attack`]'s `art`), never of a counter or a cast. An
//!   attack uses one art **or** one combat active
//!   ([`CommandError::ArtWithActive`]). The art must be one of the unit's
//!   [arts for](Unit::arts_for) the attacking weapon, and its cost payable
//!   from that weapon ([`CommandError::CannotPayArt`]: a broken
//!   weapon; with less left than the cost it spends the rest). Events: [`Event::ArtUsed`], the payment
//!   ([`Event::DurabilitySpent`]), a stance ([`Event::EffectApplied`], on
//!   the user until the start of its next phase; it counts in this combat,
//!   once), then the combat, with the art's bonuses on **every** attacker
//!   strike ([`ArtEffect::apply`](crate::art::ArtEffect::apply)). After the
//!   combat's spell uses:
//!   - a **debuff** on the target if one of the attacker's strikes hit and
//!     the target still stands ([`Event::EffectApplied`], until the end of
//!     the target's next phase; the same art refreshes it). The combat has
//!     used it since that first hit
//!     ([`Forecast::after_first_hit`](crate::combat::Forecast::after_first_hit)),
//!     without changing its strike list. Mov and Spd debuffs feed movement,
//!     the danger zone and attack speed from then on. A **disarmed** unit
//!     (Disarm) has no weapon in any combat: it doesn't counter (from that
//!     first hit on, so the forecast shows no counter when the first strike
//!     is sure to hit), its weapon attacks are refused
//!     ([`CommandError::Disarmed`]; spells are fine) and its weapons leave
//!     its danger zone. A **marked** unit (Marked Shot) gives every strike
//!     at it more hit and crit
//!     ([`CombatMods::hit_taken`](crate::combat::CombatMods::hit_taken));
//!   - **Unbroken Stride**: if the target fell to the combat, the user still
//!     stands and the battle goes on, the user is ready again instead of
//!     done (no move after its attack): [`Event::EffectApplied`] (the art
//!     on the user until the start of the next phase, which refuses it
//!     again until then), then [`Event::ActsAgain`] instead of
//!     [`Event::UnitActed`];
//!   - **Line Pierce**: if the attacker still stands and the tile one step
//!     past the target, on the straight or diagonal line from `dest`, holds
//!     a unit hostile to it (any other angle has no such tile), one strike at that unit, even if the
//!     target fell: the normal formulas against that unit, no counter, no
//!     extra strikes, rolled after the combat's strikes. It is its own
//!     [`Event::CombatResolved`] (a second combat for unit EXP and class
//!     points, 0601), with numbers worked out when the attack is validated.
//!   - **Chain Strike** (0327): if the target and the attacker still stand,
//!     each ally of the attacker next to the target whose equipped weapon
//!     reaches it, clockwise from the north, strikes it once with its own
//!     weapon and stats ([`Event::CombatResolved`] with the ally as the
//!     attacker): no counter, no durability, no EXP for the ally. The chain
//!     ends when the target falls.
//!
//!   An **area art** (0327; [`ArtArea`](crate::art::ArtArea): Wide Swing,
//!   Comet Lance, Arrow Rain) has **no combat**: one strike at each unit
//!   hostile to the attacker on its tiles, in the area's order, each its
//!   own [`Event::CombatResolved`] with no counter and no extra strikes. A
//!   target the area can't aim at (Comet Lance off its row or column) is
//!   [`CommandError::OutOfRange`]. The art's strikes at units after or
//!   instead of the combat (all three kinds) use the normal formulas
//!   against the unit struck and roll the 2RN hit and the crit in strike
//!   order; each needs the attacker, the striker and the unit struck still
//!   standing, and each strike of the attacker's is its own combat for unit
//!   EXP and class points.
//!
//!   Weapon EXP then counts them all (one award; their damage, an ally's
//!   too, adds to `dealt`), with the base doubled for the art's user. A
//!   weapon the payment brought to 0 fought unbroken and breaks after
//!   ([`Event::ItemBroke`]), before anyone falls (target, the units struck,
//!   then the attacker). [`BattleState::preview_attack`] gives the UI
//!   the forecast, the durability change and the art's
//!   [notes](crate::art::ArtNote) before committing.
//!
//!   **Stances that react** (ticket 0326; a stance's
//!   [`StanceReaction`](crate::skill::StanceReaction)), read whenever a combat is
//!   worked out or fought, so a stance taken in this combat counts in it:
//!   - **Riposte** (`StrikesFirst`): attacked, the unit's first counter
//!     comes before the attacker's first strike
//!     ([`Reactions`](crate::combat::Reactions)).
//!   - **Spear Wall** (`Counters`): attacked, its weapon
//!     reaches from 1 to that distance and its counters get the hit bonus.
//!   - **Deflect** (`Deflect`): the first strike at it that would hit
//!     misses and it strikes back (the strikes'
//!     [`reaction`](crate::combat::Strike::reaction)); then the stance ends
//!     ([`Event::EffectExpired`] after the combat).
//!   - **Overwatch** (`Overwatch`) is an art used as an action of its own,
//!     [`UnitAction::UseArt`]: it equips and pays as an art, takes the
//!     stance ([`Event::ArtUsed`], the payment, [`Event::EffectApplied`])
//!     and ends the action like `Wait`, with no EXP. Then, whenever a unit
//!     hostile to the user ends an `Act`'s move ([`Event::UnitMoved`]) on a
//!     tile its equipped weapon reaches, it shoots it once
//!     ([`Event::OverwatchShot`], an [`Event::CombatResolved`] of one strike
//!     with no counter, the stance's [`Event::EffectExpired`], weapon EXP as
//!     an art's, the fall, unit EXP as a combat's), before the unit's
//!     action. A unit that falls doesn't act; one that didn't move isn't
//!     shot. Several units on Overwatch shoot in unit order.
//! - **Unit EXP and class points** ([`crate::progression`] has the rules;
//!   `docs/design/progression.md`), for **player units** only, each an
//!   award of EXP ([`Event::ExpGained`], then [`Event::LeveledUp`] and any
//!   [`Event::SpellLearned`]) then class points ([`Event::ClassPointsGained`],
//!   then [`Event::ClassLeveledUp`], [`Event::SpellLearned`],
//!   [`Event::ClassMastered`] and [`Event::SkillLearned`] as they come):
//!   - after an attack, once the fallen are gone: for each combat (a Line
//!     Pierce strike is its own), each side that struck and still stands,
//!     attacker first, gets the combat award (kill, damage or no damage,
//!     against the other unit's character level; a boss kill +40). A
//!     defender that couldn't counter took no part and gets nothing;
//!   - after a heal spell, a tile cast or a non-combat active, the user gets
//!     its award. A non-combat active gives the higher of its own award, a
//!     heal's if it healed (Sanctuary) and a kill's for each hostile unit
//!     it felled (Shove), with the kill's extra CP if it felled one (Nick).
//!
//!   A player unit's award is scaled by the EXP pace at its level
//!   ([`progression::paced_exp`]) before it is given.
//!
//!   **Ally**-faction units' EXP goes into the battle's
//!   [EXP pool](BattleState::exp_pool) instead. On a **victory**, just before
//!   [`Event::BattleEnded`], the pool is shared: each player unit on the map
//!   below the level cap (fallen units and reinforcements still to come
//!   don't count) gets `pool / their number` EXP, scaled by the EXP pace
//!   at its own level, in unit order; the remainder is lost. On a defeat the pool is lost. Enemies, neutrals
//!   and beasts never gain.
//!
//!   **RNG order:** level ups roll on the battle's [`SimRng`] right where
//!   their [`Event::LeveledUp`] is, after the combat's strikes (and Line
//!   Pierce's): 7 [`roll_percent`](crate::rng::RandomSource::roll_percent)
//!   calls each, then a [`roll_below`](crate::rng::RandomSource::roll_below)
//!   per safety-net pick.
//! - **Equipping** ([`Command::Equip`]) is free: any weapon of the loadout
//!   the unit can wield, or any learned attack spell (even one with no uses
//!   left: it just can't counter), by a ready unit of the current phase. It
//!   doesn't end the action. No trading: loadouts are fixed for the battle.
//! - **Getting off and back on a horse** (`terrain.md`, ticket 0083; what
//!   being on foot changes is [`crate::mount`]'s): a player unit of a class
//!   with an [on-foot](ClassDef::on_foot) movement type (every `mounted`
//!   one) gets off ([`Unit::mount`]) or back on, free, like equipping
//!   ([`Event::MountChanged`]):
//!   - **before moving**, by [`Command::SetMount`] (a ready unit), and its
//!     move then uses its new Mov and costs; or
//!   - **after moving**, by an `Act`'s `mount`: the move is checked as the
//!     unit started, the change comes right after its [`Event::UnitMoved`]
//!     (if it still stands), and the action is checked and done as it is
//!     then (Overwatch shots at its move came at it as it started);
//!   - **once a phase**, and **never once it has acted**: any `Act` locks
//!     it until its next phase ([`Mount::locked`](crate::mount::Mount::locked)), even if Unbroken
//!     Stride makes it ready again ([`CommandError::MountLocked`]);
//!   - **getting on** only where a horse can go: not in a river
//!     ([`CommandError::NoHorseHere`], *the agent's starting rule*);
//!   - **no other side**: enemies never get off, nor does any side the AI
//!     plays ([`CommandError::PlayerOnly`], *the agent's starting rule*
//!     for green units), and the AI and the playtest bots never ask.
//!
//!   Every battle starts mounted ([`Unit::prepare_for_battle`]); being on
//!   foot doesn't carry over. [`BattleState::actions_at`] offers
//!   [`ActionKind::Dismount`] and [`ActionKind::Mount`] exactly when this
//!   is accepted.
//! - **Falling.** A unit at 0 HP falls ([`Event::UnitFell`]): it leaves the
//!   map, can't act, can't be targeted and doesn't block tiles. It moves to
//!   [`BattleState::fallen`]. Classic vs Casual only matters when the
//!   campaign applies the result (0801). What a unit does at 0 HP is its
//!   [`Defeat`] (`turn-structure.md`, *Act 1's battle rules*, 0069):
//!   - one that **retreats instead of falling** ([`Defeat::Retreats`], a
//!     boss who gets away) falls exactly so: it leaves the map (alive, as
//!     the story has it) and is among the fallen, so it counts as defeated
//!     for the objective, for EXP (the striker gets a kill's) and for the
//!     results;
//!   - one that **can't be killed** ([`Defeat::GoesDown`]) goes **down**
//!     instead ([`Event::UnitDowned`]): it stays on its tile, done, and
//!     moves to [`BattleState::down`]. It never acts again, nobody (either
//!     side) can target it, attack, heal, push or talk to it, and its tile
//!     is [blocked](BattleMap::blocked): no unit passes or stops there, no
//!     reinforcement arrives there, no tile cast changes it. It counts as
//!     defeated: for the objective ([`Objective::DefeatUnit`], a rout), EXP
//!     (a kill's) and the results. Its passives and auras no longer count
//!     (*Claude's starting rule*: it is out of the fight). Scenes still see
//!     it on the map.
//!
//!   Its fall triggers ([`TriggerWhen::UnitFell`]) play before either event
//!   (its defeated line); a downed unit is never recruited.
//! - **Escaping** ([`Objective::Escape`], 0069): a player unit that ends its
//!   move in the exit area may choose [`UnitAction::Escape`]
//!   ([`BattleState::can_escape`]). It leaves the map
//!   ([`Event::UnitEscaped`], instead of [`Event::UnitActed`]) and is safe
//!   from then on, in [`BattleState::escaped`]: it can't act, be targeted
//!   or block tiles and never falls. Escaping gives no EXP. Green and enemy
//!   units never escape. An escaped unit counts as standing: it gets its
//!   share of the EXP pool and the campaign keeps it as a unit that stood.
//! - **Outcome.** Defeat, in both modes, when a player lord falls, no player
//!   unit is left on the map and none escaped, or a village goal can no
//!   longer be met. Victory per [`Objective`]. Both are checked
//!   after every command and when a turn ends; nothing else changes them
//!   (arrivals can't create a victory or a defeat). Loss is checked first.
//!   Once decided ([`Event::BattleEnded`]) every command fails with
//!   [`CommandError::BattleOver`] and the outcome never changes.
//! - **Defeat one unit** with [`Leftovers::Flee`] (ticket 0845): as it
//!   is won, the enemies still on the map run ([`Event::Fled`], just
//!   before [`Event::BattleEnded`]): they leave it, into
//!   [`BattleState::fled`], neither defeated nor standing. They give no
//!   EXP and drop nothing. Green units and units that are down stay.
//! - **Escape** wins when no player unit is left on the map and at least
//!   one escaped: every unit still standing is out (a lead who escaped
//!   can't fall, so it can't lose the battle after that). It has no turn
//!   limit (Nick).
//! - **Survive `N`** wins, and a `turn_limit` of `N` loses, when turn `N`'s
//!   last phase ends: the moment `turn` would become `N + 1`.
//! - **The hole down** ([`Objective::WayDown`], a delve's floor, ticket
//!   1277; `delves.md`, *The hole down and the count*): its hole is an
//!   exit area, walked into as an escape map's ([`UnitAction::Escape`]).
//!   The floor is won the moment every player unit still standing has
//!   walked in, or every enemy is dead. When turn `count`'s last phase
//!   ends the hole caves in and the floor ends all the same, as a victory
//!   with units still on it ([`Event::CaveIn`], just before
//!   [`Event::BattleEnded`]; [`BattleState::caved_in`]): the delve
//!   ([`crate::delve`]) carries them down. It is lost as any battle is.
//! - **Reinforcements** ([`Reinforcement`]) for turn `N` arrive at the start
//!   of their faction's phase on turn `N`, never acting on arrival. One whose
//!   tile is occupied waits and tries again at the same point next turn;
//!   the others of its wave still arrive. Earlier entries go first. A
//!   reinforcement arrives on a burning tile anyway, and takes the fire's
//!   damage when it burns out (Nick).
//! - **Dialogue triggers** ([`Trigger`], ticket 0705,
//!   `docs/design/battle-scenes-and-recruitment.md`): a battle's story
//!   moments. Each names a scene (a script) and a moment ([`TriggerWhen`]),
//!   and plays only the first time if `once` (fired-once state is part of
//!   the battle, so saves, rewinds and replays keep it). The battle inserts
//!   an [`Event::SceneTriggered`] at the moment, in trigger-list order when
//!   several fire together. The event names the characters whose units are
//!   on the map at that moment (any side), so a script can leave out the
//!   lines of someone who has fallen; a unit about to fall is still there
//!   for the scenes before its [`Event::UnitFell`], and one that arrives
//!   later in the same command isn't there yet:
//!   - **Turn start**: right after that phase's [`Event::PhaseStarted`]
//!     (the battle's first phase included).
//!   - **Entering an area**: right after an [`Event::UnitMoved`] (an `Act`'s
//!     move or a move after an attack) that ends inside the area, for a
//!     unit that matches. Pushes and arrivals don't count (Nick).
//!   - **Combat start**: right before an [`Event::CombatResolved`], **one
//!     scene at most** (Nick: a fight plays one script, not lines strung
//!     together). If the two fighters' characters have a scene written for
//!     the pair (a trigger `against` the other, either way round), only
//!     that pair's scenes can play, whoever attacks (Nick); else the first
//!     unplayed trigger, in list order, of either fighter. A Line Pierce
//!     strike is a combat too.
//!   - **Half HP**: right after a combat that leaves the character standing
//!     at half its max HP or less (a boss's "halfway" line; not if the
//!     combat felled it).
//!   - **Falling**: right before the character's [`Event::UnitFell`] (a
//!     death quote plays before the unit leaves the map), if the trigger's
//!     `mode` is none or the battle's [`GameMode`] (Classic death quote,
//!     Casual retreat line; `death-and-difficulty.md`). A trigger that
//!     recruits ("joins you if defeated") adds the fallen unit to
//!     [`BattleState::recruited`] ([`Event::UnitRecruited`], right after
//!     the fall): it joins the army after a won battle (0801). Nobody
//!     changes sides in a battle (Nick).
//!   - **Talk** ([`Command::Talk`]): the units of a trigger's two
//!     characters, either one starting it from a tile it can move to next
//!     to the other, while the trigger hasn't fired
//!     ([`BattleState::talk_targets`]). Only [`Event::SceneTriggered`]:
//!     talking is free, like equipping (Nick): the unit doesn't move, stays
//!     ready and still chooses its move and action. Talking never
//!     recruits (Nick).
//! - **Supports** ([`crate::support`] has the support rules;
//!   `docs/design/supports.md`): two **player units** on the map whose
//!   characters are a listed pair gain support points
//!   ([`Event::SupportPoints`], with the points really gained: none while a
//!   conversation waits to be viewed, so no event then):
//!   - when the **player phase ends** with the two adjacent, each pair
//!     once: on [`Command::EndPhase`] (before the next phase starts), or
//!     when an action in the player phase wins the battle (Nick; right
//!     after its [`Event::UnitActed`], before the EXP pool's shares);
//!   - after an **attack**, once the fallen are gone and unit EXP is given:
//!     for each unit that fought and still stands (the attacker, the
//!     target, then a Line Pierce's victim), each partner adjacent to it
//!     (a unit that fell in the fight gains nothing: *Claude's starting
//!     rule*). One attack gives a pair its points once, however many
//!     strikes, and even if both fought (*Claude's starting rule*);
//!   - after a **heal spell**, a healing active (each ally it healed) or a
//!     **buff** active (each other ally it buffed), with the user;
//!   - after an **item** used on a partner (never for using it on itself).
//!
//!   In a combat, each player unit gets the Hit and Avoid of its
//!   **best-ranked** partner within the rules' range of where it stands
//!   (the attacker: its `dest`), attacking or countering; bonuses never
//!   combine. A rank counts once its conversation was viewed (at camp), so
//!   ranks never change during a battle. The support state is part of the
//!   battle ([`BattleState::supports`]), so rewinds and replays keep it;
//!   the campaign takes it back after a victory (0801).
//! - **Errors change nothing.** [`BattleState::apply`] validates the whole
//!   command before touching the state, so on `Err` the state is unchanged.
//!
//! # Extending
//!
//! Every [`Event`] sequence of an `Act` ends with [`Event::UnitActed`] (unless
//! the unit fell, acts again ([`Event::ActsAgain`], Unbroken Stride) or is
//! offered a move after its attack:
//! [`Event::MoveAfterOffered`], then `UnitActed` comes with the
//! [`Command::MoveAfter`]), optionally followed by [`Event::BattleEnded`]
//! (after the EXP pool's shares, on a victory).
//! Combat Arts pay their costs with [`pay_cost`](crate::skill::pay_cost),
//! as actives do.
//!
//! # Saving
//!
//! `BattleState` is serde-serialisable (RON via `content`/`app`, ADR-0019):
//! the map (with its current terrain, blocked tiles, element states and
//! powder kegs), burning tiles, units (with their
//! learned skills, timed effects, role, EXP and class records, and whether
//! a rider is on foot and may still change), fallen, down
//! and escaped units,
//! the EXP pool,
//! pending reinforcements, objective, turn, triggers and which have fired,
//! recruits, the game mode,
//! phase, RNG position, battle pack, gold, stock, opened chests, the
//! village's houses, supports
//! and outcome are all saved (spell uses left live on the units). The
//! **terrain, class, item, spell, skill, art and support tables are not**: they are shared content, held by `Arc` and skipped. A
//! deserialised state has empty tables (every `Act` fails with
//! [`CommandError::UnknownClass`]) until [`BattleState::restore_tables`] is
//! called with the game's tables, as loaded from the same content. The map is
//! saved because it is battle state (terrain magic changes tiles).

use crate::prelude::*;

use alloc::collections::BTreeSet;
use alloc::sync::Arc;
use core::fmt;

use serde::{Deserialize, Serialize};
use shuyi_core::prelude::{Determinize, Sides, TurnRules};

use crate::art::{ArtId, ArtTable};
use crate::campaign::GameTables;
use crate::class::{ClassDef, ClassId, ClassLevel, ClassPoints, ClassTable};
use crate::combat::{CombatHp, CombatOutcome, CombatantInput, Forecast, Side, forecast, resolve};
use crate::element::StateId;
use crate::geom::{Dir, Pos};
use crate::item::{
    BattlePack, ConsumableEffect, Equipped, ItemDef, ItemId, ItemTable, Stock, WEAPON_SLOTS,
};
use crate::magic::Element;
use crate::map::BattleMap;
use crate::movement::{AttackRange, MoveError, reachable};
use crate::progression::{self, CombatResult, StatGains};
use crate::rng::SimRng;
use crate::shop::{self, Gold, Loot, Shop, ShopError};
use crate::skill::{CostError, EffectSource, SkillId, SkillTable, TimedMods, heal_bonus};
use crate::spell::{EffectDuration, SpellDef, SpellId, SpellKind, SpellTable, TerrainEffect};
use crate::stats::StatValue;
use crate::support::{SupportBook, SupportTable};
use crate::terrain::{TerrainId, TerrainTable};
use crate::unit::{CharacterId, Defeat, Faction, Level, Role, Unit, UnitId};
use crate::weapon::{WeaponKind, WeaponRank};

use self::triggers::FiredSet;

/// A turn number, from 1.
pub type Turn = u32;

/// A phase of a turn: which factions act.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Phase {
    /// The `Player` faction; controlled by the player.
    Player,
    /// The `Enemy` faction; AI.
    Enemy,
    /// The `Beast` faction (a legendary beast, ticket 0087); AI.
    Beast,
    /// The `Ally` and `Neutral` factions ("green" units); AI.
    Other,
}

impl Phase {
    /// Every phase, in turn order. The turn ends after the last one.
    pub const ALL: [Phase; 4] = [Phase::Player, Phase::Enemy, Phase::Beast, Phase::Other];

    /// The phase in which units of `faction` act.
    pub fn of(faction: Faction) -> Phase {
        match faction {
            Faction::Player => Phase::Player,
            Faction::Enemy => Phase::Enemy,
            Faction::Beast => Phase::Beast,
            Faction::Ally | Faction::Neutral => Phase::Other,
        }
    }

    /// The phase after this one in [`Phase::ALL`]; the last one's is the
    /// first, which starts a new turn.
    #[must_use]
    pub fn next(self) -> Phase {
        let at = Phase::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Phase::ALL[(at + 1) % Phase::ALL.len()]
    }

    /// Whether the turn ends with this phase: the last of [`Phase::ALL`].
    pub fn ends_turn(self) -> bool {
        Phase::ALL.last() == Some(&self)
    }
}

/// How a battle ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Outcome {
    /// The objective was met.
    Victory,
    /// A loss condition was met: game over.
    Defeat,
}

/// What the player must do to win. Every objective except [`Survive`]
/// and [`Escape`] may have a `turn_limit`: the player loses if it isn't met
/// when that turn's last phase ends.
///
/// [`Survive`]: Objective::Survive
/// [`Escape`]: Objective::Escape
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Objective {
    /// Defeat every enemy on the map (the `Enemy` faction only: a beast
    /// still standing doesn't stop it, see the module docs).
    Rout {
        /// Last turn to do it in.
        turn_limit: Option<Turn>,
    },
    /// Defeat one unit (a boss).
    DefeatUnit {
        /// The unit to defeat.
        unit: UnitId,
        /// Last turn to do it in.
        turn_limit: Option<Turn>,
        /// What the enemies still on the map do once it is won.
        #[serde(default)]
        leftovers: Leftovers,
    },
    /// Move a player unit onto a tile and choose [`UnitAction::Seize`].
    Seize {
        /// The tile to seize.
        pos: Pos,
        /// Whether only a lord may seize.
        by_lord: bool,
        /// Last turn to do it in.
        turn_limit: Option<Turn>,
    },
    /// Don't lose until the end of turn `turns`.
    Survive {
        /// The turn whose end wins.
        turns: Turn,
    },
    /// Get every player unit still standing out through the exit area,
    /// one by one ([`UnitAction::Escape`]). No turn limit (Nick).
    Escape {
        /// The exit area.
        area: TileRect,
    },
    /// A delve floor: every player unit still standing through the hole
    /// down ([`UnitAction::Escape`]), or every enemy dead; the hole caves in
    /// when turn `count` ends (see the module docs).
    WayDown {
        /// The hole.
        area: TileRect,
        /// The turn whose end caves the hole in.
        count: Turn,
    },
}

/// What the enemies still on the map do when a [`Objective::DefeatUnit`]
/// is won (ticket 0845).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Leftovers {
    /// They stay where they are.
    #[default]
    Stay,
    /// They run ([`Event::Fled`]): off the map, into
    /// [`BattleState::fled`]. They give no EXP and drop nothing.
    Flee,
}

impl Objective {
    /// The turn limit, if the objective has one.
    pub fn turn_limit(&self) -> Option<Turn> {
        match *self {
            Objective::Rout { turn_limit }
            | Objective::DefeatUnit { turn_limit, .. }
            | Objective::Seize { turn_limit, .. } => turn_limit,
            Objective::Survive { .. } | Objective::Escape { .. } | Objective::WayDown { .. } => {
                None
            }
        }
    }

    /// The area player units leave the map through: an escape map's exit or
    /// a delve floor's hole down.
    pub fn exit_area(&self) -> Option<TileRect> {
        match *self {
            Objective::Escape { area } | Objective::WayDown { area, .. } => Some(area),
            _ => None,
        }
    }
}

/// A unit that joins the battle later. Its faction decides its phase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reinforcement {
    /// The turn it arrives on (at the start of its faction's phase).
    pub turn: Turn,
    /// The unit, at its arrival tile. Its id must be unique in the battle.
    pub unit: Unit,
}

/// A strategy hint the battle shows at its start and on the map menu's
/// `Objective` page (`docs/design/magic.md`, "Battle notes"), e.g.
/// `Frost Elemental: weak to Fire, absorbs Ice.` Plain data: it changes no
/// rule.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BattleNote {
    /// The hint, one line.
    pub text: String,
    /// The units it is about (the screen highlights them); may name units
    /// that aren't on the map (a reinforcement, an empty player slot).
    pub units: Vec<UnitId>,
}

/// Everything needed to start a battle. Content validation (map files,
/// 0803) guarantees unique unit ids, one unit per tile and units on the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleSetup {
    /// The battlefield.
    pub map: BattleMap,
    /// Terrain rules for the map's tiles.
    pub terrain: Arc<TerrainTable>,
    /// Classes of every unit.
    pub classes: Arc<ClassTable>,
    /// Every item units carry.
    pub items: Arc<ItemTable>,
    /// Every spell units know.
    pub spells: Arc<SpellTable>,
    /// Every skill units have.
    pub skills: Arc<SkillTable>,
    /// Every Combat Art.
    pub arts: Arc<ArtTable>,
    /// The support rules and pairs.
    pub supports: Arc<SupportTable>,
    /// Every pair's support so far, from the campaign.
    pub bonds: SupportBook,
    /// The player side's consumables.
    pub pack: BattlePack,
    /// The party's gold, from the campaign.
    pub gold: Gold,
    /// The party's stock (items not brought in), from the campaign; gets
    /// bought and found equipment that doesn't go in a loadout.
    pub stock: Stock,
    /// The units on the map at the start.
    pub units: Vec<Unit>,
    /// Units that arrive later.
    pub reinforcements: Vec<Reinforcement>,
    /// How to win.
    pub objective: Objective,
    /// Rewind charges for this battle, from the map's difficulty tier
    /// (0801); spent by turn rewind (0307).
    pub rewind_charges: u8,
    /// Seed of the battle's [`SimRng`].
    pub seed: u64,
    /// The map's story moments.
    pub triggers: Vec<Trigger>,
    /// The campaign's mode (which fall scenes play).
    pub mode: GameMode,
    /// The battle's strategy hints (0411).
    pub battle_notes: Vec<BattleNote>,
    /// The houses to save, if the battle has a village goal (0313).
    pub village: Option<VillageGoal>,
}

/// What a unit does after moving. Ends its action.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UnitAction {
    /// Nothing.
    Wait,
    /// Fight `target` with the weapon in loadout slot `slot` (equips it).
    Attack {
        /// The unit attacked.
        target: UnitId,
        /// The weapon's loadout slot.
        slot: usize,
        /// A combat active to use in this attack.
        active: Option<SkillId>,
        /// A Combat Art to use in this attack (not with an active).
        art: Option<ArtId>,
    },
    /// Use a consumable on `target` (the unit itself or an adjacent ally).
    UseItem {
        /// Index in the battle pack.
        pack_index: usize,
        /// Who it is used on.
        target: UnitId,
    },
    /// A green unit uses its own consumable on `target` (itself or an
    /// adjacent ally), see [`Unit::carried`].
    UseOwnItem {
        /// Index in the unit's carried items.
        index: usize,
        /// Who it is used on.
        target: UnitId,
    },
    /// Seize the objective tile (only on it, see [`Objective::Seize`]).
    Seize,
    /// Leave the map through the exit area (only in it, see
    /// [`Objective::exit_area`]).
    Escape,
    /// Buy, sell and repair at the shop on `dest`, in order (at least one).
    Shop {
        /// The transactions.
        txns: Vec<ShopTxn>,
    },
    /// Open the chest on `dest`.
    Open,
    /// Evacuate the house on `dest`: saved for good (see
    /// [`BattleState::village`]).
    Evacuate,
    /// Cast a learned spell (an attack spell also equips it).
    Cast {
        /// The spell.
        spell: SpellId,
        /// What it is cast on.
        target: CastTarget,
        /// A spell active to use with an attack spell cast at a unit.
        active: Option<SkillId>,
    },
    /// Use a non-combat active skill, paid from the equipped weapon.
    UseSkill {
        /// The skill.
        skill: SkillId,
        /// The unit it is used on (Shove), or `None` (every other skill).
        target: Option<UnitId>,
    },
    /// Use a Combat Art as an action of its own, with no target (Overwatch,
    /// [`ArtEffect::is_action`](crate::art::ArtEffect::is_action)), paid
    /// from the weapon in loadout slot `slot` (equips it).
    UseArt {
        /// The art.
        art: ArtId,
        /// The weapon's loadout slot.
        slot: usize,
    },
    /// Kick the powder keg on `keg`, next to `dest`: it slides away (see
    /// the module docs, *Powder kegs*).
    Kick {
        /// The keg's tile.
        keg: Pos,
    },
}

/// What a [`UnitAction::Cast`] is cast on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CastTarget {
    /// A unit: a hostile one for an attack spell, an ally for a heal.
    Unit(UnitId),
    /// An empty tile, to change its terrain (spells with a terrain effect).
    Tile(Pos),
}

/// A tile set burning by a tile cast, waiting to burn out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Burning {
    /// The tile.
    pub pos: Pos,
    /// The caster's phase: the tile burns out when it next starts.
    pub phase: Phase,
    /// The terrain it becomes then.
    pub then: TerrainId,
    /// Damage to a unit standing on it then.
    pub damage: StatValue,
}

/// One transaction of a [`UnitAction::Shop`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShopTxn {
    /// Buy one of an item the shop sells.
    Buy {
        /// The item.
        item: ItemId,
    },
    /// Sell one of the unit's items, or one from the battle pack.
    Sell {
        /// Which item.
        from: SellFrom,
    },
    /// Repair the weapon in a loadout slot (at a blacksmith).
    Repair {
        /// The loadout slot.
        slot: usize,
    },
}

/// Which item a [`ShopTxn::Sell`] sells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SellFrom {
    /// The weapon in this loadout slot.
    Weapon(usize),
    /// The worn armour.
    Armour,
    /// The worn accessory.
    Accessory,
    /// The battle pack item at this index.
    Pack(usize),
}

/// Where a bought item went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Destination {
    /// This loadout weapon slot.
    WeaponSlot(usize),
    /// The loadout armour slot.
    Armour,
    /// The loadout accessory slot.
    Accessory,
    /// The battle pack.
    Pack,
    /// The party's stock.
    Stock,
}

/// A request to change the battle.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Command {
    /// Move `unit` to `dest` (its own tile to stay) and do `action`. Built
    /// with [`Command::act`] (and [`Command::mount`]), never by literal.
    Act {
        /// The unit acting.
        unit: UnitId,
        /// Where it ends its move.
        dest: Pos,
        /// What it does there.
        action: UnitAction,
        /// A rider getting off (`Some(true)`) or back on (`Some(false)`)
        /// at `dest`, after the move and before the action (see the module
        /// docs, *Getting off and back on a horse*); `None` for any other
        /// act. Missing in older play records, which never change.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mount: Option<bool>,
    },
    /// Equip a weapon of `unit`'s loadout or one of its attack spells.
    /// Free: doesn't end the action.
    Equip {
        /// The unit.
        unit: UnitId,
        /// What to equip.
        equipped: Equipped,
    },
    /// Move `unit` after its attack ([`Event::MoveAfterOffered`]) to `to`,
    /// or stay (`None`). Ends its action.
    MoveAfter {
        /// The unit waiting to move.
        unit: UnitId,
        /// Where it moves.
        to: Option<Pos>,
    },
    /// `unit` talks to `target`, next to `dest` (a tile it can move to),
    /// with a [`TriggerWhen::Talk`] for the pair. Free: doesn't move the
    /// unit or end its action.
    Talk {
        /// The unit.
        unit: UnitId,
        /// Where it would stand (its move isn't made).
        dest: Pos,
        /// Who it talks to.
        target: UnitId,
    },
    /// A rider gets off its horse (`on_foot`) or back on, before moving.
    /// Free: doesn't end the action (see the module docs, *Getting off and
    /// back on a horse*).
    SetMount {
        /// The unit.
        unit: UnitId,
        /// Off (`true`) or on (`false`).
        on_foot: bool,
    },
    /// End the current phase.
    EndPhase,
}

impl Command {
    /// [`Command::Act`]: `unit` moves to `dest` and does `action`, with
    /// every other field at its default (`mount: None`, no getting off or
    /// on). Build acts with this, never by literal (ticket 1503): a field
    /// added to `Act` later gets its default here and a setter of its own
    /// below, so the sites that don't use it don't change.
    #[must_use]
    pub fn act(unit: UnitId, dest: Pos, action: UnitAction) -> Self {
        Self::Act {
            unit,
            dest,
            action,
            mount: None,
        }
    }

    /// This act with the rider getting off (`Some(true)`) or back on
    /// (`Some(false)`) at its `dest`, or neither (`None`): its `mount`. Any
    /// other command is returned unchanged.
    #[must_use]
    pub fn mount(mut self, value: Option<bool>) -> Self {
        if let Self::Act { mount, .. } = &mut self {
            *mount = value;
        }
        self
    }
}

/// A unit that may still move after its attack, waiting for
/// [`Command::MoveAfter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PendingMove {
    /// The unit.
    pub unit: UnitId,
    /// How many tiles it may move.
    pub tiles: u32,
}

/// Something that happened, for the UI to show. See the module docs for the
/// order of events.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Event {
    /// A phase began (the banner).
    PhaseStarted {
        /// The turn.
        turn: Turn,
        /// The phase.
        phase: Phase,
    },
    /// Reinforcements appeared at the start of their phase, already done.
    UnitsArrived {
        /// The arrivals, in arrival order.
        units: Vec<UnitId>,
    },
    /// A unit moved along `path` (its start tile first).
    UnitMoved {
        /// The unit.
        unit: UnitId,
        /// Every tile of the move.
        path: Vec<Pos>,
    },
    /// A rider got off its horse (`on_foot`) or back on
    /// ([`Command::SetMount`], or an `Act`'s `mount` right after its
    /// [`Event::UnitMoved`]).
    MountChanged {
        /// The unit.
        unit: UnitId,
        /// Off (`true`) or on (`false`).
        on_foot: bool,
    },
    /// A unit equipped a weapon or an attack spell.
    Equipped {
        /// The unit.
        unit: UnitId,
        /// What it equipped.
        equipped: Equipped,
    },
    /// A unit cast a spell (before the combat or heal it causes).
    SpellCast {
        /// The caster.
        unit: UnitId,
        /// The spell.
        spell: SpellId,
        /// What it was cast on.
        target: CastTarget,
    },
    /// A tile's terrain changed (a tile cast, or a burning tile burning
    /// out).
    TerrainChanged {
        /// The tile.
        pos: Pos,
        /// Its terrain before.
        from: TerrainId,
        /// Its terrain now.
        to: TerrainId,
    },
    /// A burning tile burnt a unit standing on it, as it burnt out (just
    /// before its [`Event::TerrainChanged`]).
    BurnDamage {
        /// The unit.
        unit: UnitId,
        /// Its tile.
        pos: Pos,
        /// HP lost (the unit keeps at least 1).
        amount: StatValue,
    },
    /// An element met a tile and reacted with it, by the table
    /// ([`crate::element`]); what the reaction does follows.
    ElementReacted {
        /// The tile.
        pos: Pos,
        /// The element.
        element: Element,
        /// The state it met there (`None`: a terrain or open ground).
        state: Option<StateId>,
    },
    /// A hit left its element on a unit, or renewed the same one there
    /// (*Marks*); a swirl spreading one too.
    Marked {
        /// The unit.
        unit: UnitId,
        /// The element.
        element: Element,
    },
    /// A second element hit a marked unit (or one on a tile that counts as
    /// marked) and they reacted: the mark is used up; what the reaction
    /// does follows (*Marks*). A damage change was already in the combat.
    MarkReacted {
        /// The unit.
        unit: UnitId,
        /// The mark's element and the hit's.
        pair: (Element, Element),
    },
    /// A unit's mark ended with its phase.
    MarkExpired {
        /// The unit.
        unit: UnitId,
        /// The element it held.
        element: Element,
    },
    /// A tile's element state changed (a reaction, or a state ending).
    TileStateChanged {
        /// The tile.
        pos: Pos,
        /// Its state before.
        from: Option<StateId>,
        /// Its state now.
        to: Option<StateId>,
    },
    /// A reaction, a charged tile or a keg's blast hurt a unit (it may
    /// fall).
    ElementDamage {
        /// The unit.
        unit: UnitId,
        /// The tile it was hurt on.
        pos: Pos,
        /// HP lost.
        amount: StatValue,
    },
    /// A powder keg's fuse was lit.
    KegLit {
        /// The keg's tile.
        pos: Pos,
        /// The enemy actions it burns for.
        fuse: u8,
    },
    /// An enemy action burnt a lit keg's fuse down.
    KegFuse {
        /// The keg's tile.
        pos: Pos,
        /// The enemy actions left (0: it goes off now).
        left: u8,
    },
    /// A unit kicked a keg, which slid.
    KegKicked {
        /// The unit.
        unit: UnitId,
        /// The keg's tile before.
        from: Pos,
        /// Its tile now (`from` if it couldn't move).
        to: Pos,
    },
    /// A keg went off: what its blast does follows.
    KegBlew {
        /// Its tile.
        pos: Pos,
        /// The tiles its blast reached, its own first.
        tiles: Vec<Pos>,
    },
    /// A unit spent a spell use.
    SpellUsesChanged {
        /// The unit.
        unit: UnitId,
        /// The spell.
        spell: SpellId,
        /// Uses left.
        uses_left: u8,
    },
    /// A unit on an Overwatch stance shoots a hostile unit that has just
    /// ended a move in its weapon's range; the shot's
    /// [`Event::CombatResolved`] follows, then the stance ends
    /// ([`Event::EffectExpired`]).
    OverwatchShot {
        /// The unit on Overwatch.
        unit: UnitId,
        /// The art whose stance it is.
        art: ArtId,
        /// The unit it shoots.
        target: UnitId,
    },
    /// A combat was fought.
    CombatResolved {
        /// Who attacked.
        attacker: UnitId,
        /// Who was attacked.
        defender: UnitId,
        /// The numbers the combat used.
        forecast: Forecast,
        /// Every strike and the final HP.
        outcome: CombatOutcome,
    },
    /// A unit gained weapon EXP after a combat.
    WeaponExpGained {
        /// The unit.
        unit: UnitId,
        /// The weapon kind.
        kind: WeaponKind,
        /// EXP gained.
        amount: u32,
    },
    /// A unit's weapon rank rose.
    WeaponRankUp {
        /// The unit.
        unit: UnitId,
        /// The weapon kind.
        kind: WeaponKind,
        /// The new rank.
        rank: WeaponRank,
    },
    /// A player unit gained unit EXP (cut to what the level cap allows).
    ExpGained {
        /// The unit.
        unit: UnitId,
        /// EXP gained.
        amount: u32,
    },
    /// A unit's character level rose (right after its
    /// [`Event::ExpGained`]; several in a row for a big award).
    LeveledUp {
        /// The unit.
        unit: UnitId,
        /// The new character level.
        level: Level,
        /// What each stat gained (current HP rose with max HP).
        gains: StatGains,
    },
    /// A player unit's current class gained class points.
    ClassPointsGained {
        /// The unit.
        unit: UnitId,
        /// The class.
        class: ClassId,
        /// CP gained (cut at mastery's total).
        amount: ClassPoints,
    },
    /// A unit's class level rose in its current class.
    ClassLeveledUp {
        /// The unit.
        unit: UnitId,
        /// The class.
        class: ClassId,
        /// The new class level.
        class_level: ClassLevel,
    },
    /// A unit reached the class level cap: its active is now permanent
    /// (followed by an [`Event::SkillLearned`] per passive).
    ClassMastered {
        /// The unit.
        unit: UnitId,
        /// The class.
        class: ClassId,
    },
    /// A unit learned a skill (a passive, on mastery).
    SkillLearned {
        /// The unit.
        unit: UnitId,
        /// The skill.
        skill: SkillId,
    },
    /// A unit learned a spell (a class spell at a class level, or a
    /// personal spell at a character level). It has no uses until the
    /// next battle.
    SpellLearned {
        /// The unit.
        unit: UnitId,
        /// The spell.
        spell: SpellId,
    },
    /// A unit used an active skill (before its payment and its effects).
    SkillUsed {
        /// The user.
        unit: UnitId,
        /// The skill.
        skill: SkillId,
    },
    /// A unit spent one of a non-attack active's uses per battle.
    SkillUsesChanged {
        /// The unit.
        unit: UnitId,
        /// The skill.
        skill: SkillId,
        /// Uses left.
        uses_left: u8,
    },
    /// A unit paid durability for a skill.
    DurabilitySpent {
        /// The unit.
        unit: UnitId,
        /// The weapon's loadout slot.
        slot: usize,
        /// The weapon.
        item: ItemId,
        /// Durability spent.
        amount: u32,
        /// Durability left.
        left: u32,
    },
    /// A unit used a Combat Art in its attack (before the payment's
    /// [`Event::DurabilitySpent`] and the combat).
    ArtUsed {
        /// The attacker.
        unit: UnitId,
        /// The art.
        art: ArtId,
        /// The weapon that pays.
        weapon: ItemId,
        /// Its durability before.
        durability_before: u32,
        /// Its durability after.
        durability_after: u32,
    },
    /// A timed effect was put on a unit (or refreshed).
    EffectApplied {
        /// The unit.
        unit: UnitId,
        /// The skill or art it comes from.
        source: EffectSource,
        /// It ends at the start of this phase.
        until: Phase,
    },
    /// A timed effect ended.
    EffectExpired {
        /// The unit.
        unit: UnitId,
        /// The skill or art it came from.
        source: EffectSource,
    },
    /// A unit was pushed.
    Pushed {
        /// The unit.
        unit: UnitId,
        /// Its tile before.
        from: Pos,
        /// Its tile now.
        to: Pos,
        /// The tile it hit (blocked or burning), if any.
        collided: Option<Pos>,
        /// HP lost to the collision (it may fall).
        damage: StatValue,
    },
    /// A pushed unit crashed into this unit (just after its
    /// [`Event::Pushed`]).
    CollisionDamage {
        /// The unit hit.
        unit: UnitId,
        /// The unit pushed into it.
        by: UnitId,
        /// HP lost (it may fall).
        damage: StatValue,
    },
    /// A weapon's durability reached 0.
    ItemBroke {
        /// The unit carrying it.
        unit: UnitId,
        /// The weapon.
        item: ItemId,
    },
    /// A unit used up a consumable on `target`.
    ItemUsed {
        /// The user.
        unit: UnitId,
        /// The consumable.
        item: ItemId,
        /// Who it was used on.
        target: UnitId,
    },
    /// A unit regained HP.
    Healed {
        /// The unit healed.
        target: UnitId,
        /// HP restored (after the max-HP cap).
        amount: StatValue,
    },
    /// A unit reached 0 HP and left the map (it fell, or retreated:
    /// [`Defeat`]).
    UnitFell {
        /// The unit.
        unit: UnitId,
    },
    /// A unit that can't be killed reached 0 HP and went down
    /// ([`Defeat::GoesDown`]): it stays on its tile, out of the fight,
    /// blocking it.
    UnitDowned {
        /// The unit.
        unit: UnitId,
    },
    /// A player unit left the map through the exit area
    /// ([`UnitAction::Escape`]): safe, done for the battle.
    UnitEscaped {
        /// The unit.
        unit: UnitId,
    },
    /// A unit seized the objective tile.
    Seized {
        /// The unit.
        unit: UnitId,
        /// The tile.
        pos: Pos,
    },
    /// A unit bought an item.
    Bought {
        /// The buyer.
        unit: UnitId,
        /// The item.
        item: ItemId,
        /// Gold paid.
        price: Gold,
        /// Where the item went.
        to: Destination,
    },
    /// A unit sold an item.
    Sold {
        /// The seller.
        unit: UnitId,
        /// The item.
        item: ItemId,
        /// Gold got.
        price: Gold,
    },
    /// A unit had a weapon repaired to full durability.
    Repaired {
        /// The unit.
        unit: UnitId,
        /// The weapon's loadout slot.
        slot: usize,
        /// The weapon.
        item: ItemId,
        /// Gold paid.
        cost: Gold,
    },
    /// The party's gold changed.
    GoldChanged {
        /// The new total.
        gold: Gold,
    },
    /// A unit opened a chest.
    ChestOpened {
        /// The unit.
        unit: UnitId,
        /// The chest's tile.
        pos: Pos,
        /// What was inside.
        loot: Loot,
    },
    /// A house was saved for good: evacuated by `unit`
    /// ([`UnitAction::Evacuate`]), or still standing when the battle was
    /// won (`None`).
    HouseSaved {
        /// The house's tile.
        pos: Pos,
        /// The unit that evacuated it.
        unit: Option<UnitId>,
    },
    /// A raider ended its action on or beside a standing house: it burned,
    /// lost for good.
    HouseBurned {
        /// The house's tile.
        pos: Pos,
        /// The raider.
        unit: UnitId,
    },
    /// A house standing past the village's minimum gave its reward, on a
    /// win (gold is followed by [`Event::GoldChanged`]).
    HouseReward {
        /// What it gave.
        loot: Loot,
    },
    /// After its attack, a unit may move up to `tiles` tiles: it waits for a
    /// [`Command::MoveAfter`] (see [`BattleState::move_after_tiles`]).
    MoveAfterOffered {
        /// The unit.
        unit: UnitId,
        /// How far it may move.
        tiles: u32,
    },
    /// A trigger's dialogue scene plays here ([`Trigger`]).
    SceneTriggered {
        /// The scene's id.
        scene: String,
        /// The characters whose units are on the map at this moment, on
        /// any side; a unit falling at this moment still counts. A scene
        /// may have lines only for those here.
        present: BTreeSet<CharacterId>,
    },
    /// A fallen unit was recruited ("joins you if defeated"): it joins the
    /// army after a won battle ([`BattleState::recruited`]).
    UnitRecruited {
        /// The unit.
        unit: UnitId,
    },
    /// A unit promoted into a class one tier up (between battles, never
    /// from a command: [`crate::progression::promote`]). Followed by an
    /// [`Event::SpellLearned`] per spell the new class teaches at once and
    /// an [`Event::ItemStowed`] per item it can't carry.
    Promoted {
        /// The unit.
        unit: UnitId,
        /// The class it left (mastered).
        from: ClassId,
        /// Its new class.
        to: ClassId,
        /// The promotion bonus per stat (current HP rose with max HP).
        gains: StatGains,
    },
    /// A unit changed class with a Reclass Seal (between battles:
    /// [`crate::progression::reclass`]). Followed as [`Event::Promoted`] is.
    Reclassed {
        /// The unit.
        unit: UnitId,
        /// The class it left.
        from: ClassId,
        /// Its new class.
        to: ClassId,
    },
    /// A class change sent an item the new class can't carry (a weapon
    /// beyond its weapon slots, armour it can't wear) to the party's stock.
    ItemStowed {
        /// The unit.
        unit: UnitId,
        /// The item.
        item: ItemId,
    },
    /// Two units' support grew (`a` and `b` are a support pair).
    SupportPoints {
        /// One of the two: the unit that acted or fought, or the one that
        /// comes first among the battle's units when a phase ends.
        a: UnitId,
        /// Its partner.
        b: UnitId,
        /// Points gained (after the stop at an unviewed threshold).
        amount: u32,
    },
    /// A unit finished its action and is done until its next phase.
    UnitActed {
        /// The unit.
        unit: UnitId,
    },
    /// A unit's target fell to its Unbroken Stride: instead of
    /// [`Event::UnitActed`], it may move its full Mov again and take
    /// another action (it is ready again).
    ActsAgain {
        /// The unit.
        unit: UnitId,
    },
    /// The battle was won and the enemies still on the map ran
    /// ([`Leftovers::Flee`]): they left it, into [`BattleState::fled`].
    /// Just before [`Event::BattleEnded`].
    Fled {
        /// The units, in unit order.
        units: Vec<UnitId>,
    },
    /// A delve floor's hole caved in ([`Objective::WayDown`]): the floor
    /// ends with units still on it. Just before [`Event::BattleEnded`].
    CaveIn,
    /// The battle is over.
    BattleEnded {
        /// How it ended.
        outcome: Outcome,
    },
}

/// Why a command was refused. The state is unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandError {
    /// The battle has ended.
    BattleOver,
    /// No unit with this id is or was in the battle (reinforcements that
    /// haven't arrived included).
    UnknownUnit(UnitId),
    /// The unit has fallen.
    UnitFallen(UnitId),
    /// The unit is down ([`Defeat::GoesDown`]): out of the fight.
    UnitDown(UnitId),
    /// The unit has escaped: off the map.
    UnitEscaped(UnitId),
    /// The unit doesn't act in the current phase.
    NotItsPhase {
        /// The unit.
        unit: UnitId,
        /// The current phase.
        phase: Phase,
    },
    /// The unit has already acted this phase.
    AlreadyActed(UnitId),
    /// A unit's class is not in the class table (e.g. tables not restored
    /// after loading).
    UnknownClass(ClassId),
    /// A unit stands outside the map.
    OffMap(UnitId),
    /// A tile's terrain is not in the terrain table.
    UnknownTerrain(Pos),
    /// The unit can't end its move on this tile.
    CannotStop(Pos),
    /// The target isn't hostile to the attacker.
    NotHostile(UnitId),
    /// The loadout slot holds no weapon.
    EmptySlot {
        /// The unit.
        unit: UnitId,
        /// The slot.
        slot: usize,
    },
    /// The unit can't wield this weapon (class kind or rank).
    CannotWield {
        /// The unit.
        unit: UnitId,
        /// The weapon.
        item: ItemId,
    },
    /// No item at this index of the pack.
    NoItem {
        /// The unit.
        unit: UnitId,
        /// The index.
        index: usize,
    },
    /// An item id is not in the item table (e.g. tables not restored).
    UnknownItem(ItemId),
    /// The item can't be used (it isn't a consumable).
    NotConsumable(ItemId),
    /// The item's target is neither the user nor an adjacent ally.
    BadItemTarget(UnitId),
    /// A tile's state stops attacks between `dest` and the target from
    /// that far (steam).
    AttackBlocked {
        /// The target.
        target: UnitId,
    },
    /// The target is outside the attacker's weapon range from `dest`.
    OutOfRange {
        /// The target.
        target: UnitId,
        /// Its distance from `dest`.
        distance: u32,
    },
    /// Seizing isn't possible: not a seize map, not the seize tile, not a
    /// player unit, or not a lord when the map needs one.
    CannotSeize,
    /// Escaping isn't possible: not an escape map, not in the exit area, or
    /// not a player unit.
    CannotEscape,
    /// Only player units can shop, open chests, evacuate houses or use
    /// items.
    PlayerOnly(UnitId),
    /// Only green units use their own items.
    GreenOnly(UnitId),
    /// There is no shop on this tile.
    NoShop(Pos),
    /// A shop action with no transactions.
    NoTransactions,
    /// A shop transaction was refused (none was applied).
    Shop {
        /// The index of the refused transaction.
        txn: usize,
        /// Why.
        error: ShopError,
    },
    /// There is no chest on this tile.
    NoChest(Pos),
    /// The chest on this tile was already opened.
    AlreadyOpened(Pos),
    /// There is no house of the village on this tile.
    NoHouse(Pos),
    /// There is no powder keg on this tile.
    NoKeg(Pos),
    /// The keg on this tile isn't next to the kicker's tile.
    KegTooFar(Pos),
    /// The house on this tile is already saved.
    HouseAlreadySaved(Pos),
    /// The house on this tile burned.
    HouseLost(Pos),
    /// The unit hasn't learned this spell.
    SpellNotKnown {
        /// The unit.
        unit: UnitId,
        /// The spell.
        spell: SpellId,
    },
    /// A spell id is not in the spell table (e.g. tables not restored).
    UnknownSpell(SpellId),
    /// The spell has no uses left this battle.
    NoUsesLeft {
        /// The unit.
        unit: UnitId,
        /// The spell.
        spell: SpellId,
    },
    /// Only attack spells can be equipped.
    NotAttackSpell(SpellId),
    /// A heal's target is the caster itself or not an ally.
    BadHealTarget(UnitId),
    /// A heal's target is already at max HP.
    FullHp(UnitId),
    /// The spell can't be cast on a tile.
    NoTerrainEffect(SpellId),
    /// A tile cast's tile is outside the map.
    TileOffMap(Pos),
    /// A tile cast's tile is outside the spell's range from `dest`.
    TileOutOfRange {
        /// The tile.
        pos: Pos,
        /// Its distance from `dest`.
        distance: u32,
    },
    /// A tile cast's tile holds a unit.
    TileOccupied(Pos),
    /// The spell can't change this tile's terrain.
    WrongTerrain(Pos),
    /// A skill id is not in the skill table (e.g. tables not restored).
    UnknownSkill(SkillId),
    /// The unit can't use this active skill now.
    SkillNotUsable {
        /// The unit.
        unit: UnitId,
        /// The skill.
        skill: SkillId,
    },
    /// A non-combat active chosen for an attack or cast, a combat active
    /// used as an action, or an active chosen for a heal or tile cast.
    WrongSkillKind(SkillId),
    /// The attack doesn't use what the combat active needs.
    WrongWeaponForSkill(SkillId),
    /// The skill's cost can't be paid.
    CannotPay {
        /// The skill.
        skill: SkillId,
        /// Why.
        error: CostError,
    },
    /// The skill was given a target it can't take (or none when it needs
    /// one).
    BadSkillTarget(SkillId),
    /// Nobody is in the skill's reach (for a heal: nobody wounded).
    NoSkillTargets(SkillId),
    /// The unit can't move to this tile after its attack.
    CannotMoveAfter(Pos),
    /// This unit must first finish its move after its attack
    /// ([`Command::MoveAfter`]).
    MoveAfterPending(UnitId),
    /// This unit has no move after an attack to make.
    NoMoveAfter(UnitId),
    /// An art id is not in the art table (e.g. tables not restored).
    UnknownArt(ArtId),
    /// The unit can't use this art with this attack: it doesn't know it (or
    /// it isn't the weapon's), or the art is for another weapon kind.
    ArtNotUsable {
        /// The unit.
        unit: UnitId,
        /// The art.
        art: ArtId,
    },
    /// The art's cost can't be paid.
    CannotPayArt {
        /// The art.
        art: ArtId,
        /// Why.
        error: CostError,
    },
    /// An attack chose both a Combat Art and a combat active.
    ArtWithActive,
    /// The unit may not use arts and active skills: among enemies only
    /// bosses do, and non-combat green units never do.
    ArtsNotAllowed(UnitId),
    /// The unit is disarmed (Disarm): it can't attack with a weapon until
    /// the end of its next phase.
    Disarmed(UnitId),
    /// The action isn't an attack (for [`BattleState::preview_attack`]).
    NotAnAttack,
    /// The unit has nothing to say to this one: no
    /// [`TriggerWhen::Talk`] for the pair that hasn't fired.
    CannotTalk(UnitId),
    /// The unit's class can't get off a horse: only a `mounted` one can.
    NotARider(UnitId),
    /// The unit already got off or on this phase, or has acted.
    MountLocked(UnitId),
    /// The unit is already on foot (getting off) or mounted (getting on).
    NoMountChange(UnitId),
    /// A horse can't go on this tile (a river): no getting on there.
    NoHorseHere(Pos),
    /// On a dark floor, the acting side wouldn't see this unit from the
    /// tile it acts from (ticket 1278).
    Unseen(UnitId),
}

impl From<MoveError> for CommandError {
    fn from(e: MoveError) -> Self {
        match e {
            MoveError::UnknownUnit(id) => CommandError::UnknownUnit(id),
            MoveError::UnknownClass(c) => CommandError::UnknownClass(c),
            MoveError::OffMap(id) => CommandError::OffMap(id),
        }
    }
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandError::BattleOver => f.write_str("the battle is over"),
            CommandError::UnknownUnit(id) => write!(f, "no unit with id {}", id.0),
            CommandError::UnitFallen(id) => write!(f, "unit {} has fallen", id.0),
            CommandError::UnitDown(id) => write!(f, "unit {} is down", id.0),
            CommandError::UnitEscaped(id) => write!(f, "unit {} has escaped", id.0),
            CommandError::NotItsPhase { unit, phase } => {
                write!(f, "unit {} doesn't act in the {phase:?} phase", unit.0)
            }
            CommandError::AlreadyActed(id) => write!(f, "unit {} has already acted", id.0),
            CommandError::UnknownClass(c) => write!(f, "unknown class \"{}\"", c.0),
            CommandError::OffMap(id) => write!(f, "unit {} is outside the map", id.0),
            CommandError::UnknownTerrain(p) => {
                write!(f, "unknown terrain at ({}, {})", p.x, p.y)
            }
            CommandError::CannotStop(p) => write!(f, "can't stop at ({}, {})", p.x, p.y),
            CommandError::NotHostile(id) => write!(f, "unit {} is not an enemy", id.0),
            CommandError::EmptySlot { unit, slot } => {
                write!(f, "unit {} has no weapon in slot {slot}", unit.0)
            }
            CommandError::CannotWield { unit, item } => {
                write!(f, "unit {} can't wield \"{}\"", unit.0, item.0)
            }
            CommandError::NoItem { unit, index } => {
                write!(f, "unit {} has no item {index}", unit.0)
            }
            CommandError::UnknownItem(i) => write!(f, "unknown item \"{}\"", i.0),
            CommandError::NotConsumable(i) => write!(f, "\"{}\" can't be used", i.0),
            CommandError::BadItemTarget(id) => {
                write!(f, "unit {} can't be given an item from here", id.0)
            }
            CommandError::OutOfRange { target, distance } => {
                write!(f, "unit {} is out of range ({distance} tiles)", target.0)
            }
            CommandError::AttackBlocked { target } => {
                write!(f, "unit {} can't be attacked through the steam", target.0)
            }
            CommandError::CannotSeize => f.write_str("can't seize here"),
            CommandError::CannotEscape => f.write_str("can't escape here"),
            CommandError::PlayerOnly(id) => write!(f, "unit {} is not a player unit", id.0),
            CommandError::GreenOnly(id) => write!(f, "unit {} is not a green unit", id.0),
            CommandError::NoShop(p) => write!(f, "no shop at ({}, {})", p.x, p.y),
            CommandError::NoTransactions => f.write_str("nothing bought, sold or repaired"),
            CommandError::Shop { txn, error } => write!(f, "transaction {txn}: {error}"),
            CommandError::NoChest(p) => write!(f, "no chest at ({}, {})", p.x, p.y),
            CommandError::AlreadyOpened(p) => {
                write!(f, "the chest at ({}, {}) is already open", p.x, p.y)
            }
            CommandError::NoHouse(p) => write!(f, "no house at ({}, {})", p.x, p.y),
            CommandError::NoKeg(p) => write!(f, "no keg at ({}, {})", p.x, p.y),
            CommandError::KegTooFar(p) => write!(f, "the keg at ({}, {}) isn't next", p.x, p.y),
            CommandError::HouseAlreadySaved(p) => {
                write!(f, "the house at ({}, {}) is already saved", p.x, p.y)
            }
            CommandError::HouseLost(p) => write!(f, "the house at ({}, {}) burned", p.x, p.y),
            CommandError::SpellNotKnown { unit, spell } => {
                write!(f, "unit {} doesn't know \"{}\"", unit.0, spell.0)
            }
            CommandError::UnknownSpell(s) => write!(f, "unknown spell \"{}\"", s.0),
            CommandError::NoUsesLeft { unit, spell } => {
                write!(f, "unit {} has no uses of \"{}\" left", unit.0, spell.0)
            }
            CommandError::NotAttackSpell(s) => {
                write!(f, "\"{}\" isn't an attack spell", s.0)
            }
            CommandError::BadHealTarget(id) => write!(f, "unit {} can't be healed by it", id.0),
            CommandError::FullHp(id) => write!(f, "unit {} is at full HP", id.0),
            CommandError::NoTerrainEffect(s) => {
                write!(f, "\"{}\" can't be cast on a tile", s.0)
            }
            CommandError::TileOffMap(p) => write!(f, "({}, {}) is outside the map", p.x, p.y),
            CommandError::TileOutOfRange { pos, distance } => write!(
                f,
                "({}, {}) is out of range ({distance} tiles)",
                pos.x, pos.y
            ),
            CommandError::TileOccupied(p) => write!(f, "({}, {}) is occupied", p.x, p.y),
            CommandError::WrongTerrain(p) => {
                write!(
                    f,
                    "the spell can't change the terrain at ({}, {})",
                    p.x, p.y
                )
            }
            _ => self.fmt_skill_error(f),
        }
    }
}

impl CommandError {
    /// The messages of the skill, art and move-after errors (any other
    /// error shows its debug form).
    fn fmt_skill_error(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandError::UnknownSkill(s) => write!(f, "unknown skill \"{}\"", s.0),
            CommandError::SkillNotUsable { unit, skill } => {
                write!(f, "unit {} can't use \"{}\" now", unit.0, skill.0)
            }
            CommandError::WrongSkillKind(s) => write!(f, "\"{}\" can't be used that way", s.0),
            CommandError::WrongWeaponForSkill(s) => {
                write!(f, "\"{}\" can't be used with this attack", s.0)
            }
            CommandError::CannotPay { skill, error } => {
                write!(f, "can't pay for \"{}\": {error}", skill.0)
            }
            CommandError::BadSkillTarget(s) => write!(f, "\"{}\" can't target that", s.0),
            CommandError::NoSkillTargets(s) => write!(f, "\"{}\" would reach nobody", s.0),
            CommandError::CannotMoveAfter(p) => {
                write!(f, "can't move to ({}, {}) after attacking", p.x, p.y)
            }
            CommandError::MoveAfterPending(id) => {
                write!(f, "unit {} must first finish its move", id.0)
            }
            CommandError::NoMoveAfter(id) => {
                write!(f, "unit {} has no move to make", id.0)
            }
            CommandError::UnknownArt(a) => write!(f, "unknown art \"{}\"", a.0),
            CommandError::ArtNotUsable { unit, art } => {
                write!(f, "unit {} can't use \"{}\" in this attack", unit.0, art.0)
            }
            CommandError::CannotPayArt { art, error } => {
                write!(f, "can't pay for \"{}\": {error}", art.0)
            }
            CommandError::ArtWithActive => {
                f.write_str("an attack uses one art or one active, not both")
            }
            CommandError::ArtsNotAllowed(id) => {
                write!(f, "unit {} doesn't use arts or actives", id.0)
            }
            CommandError::Disarmed(id) => {
                write!(f, "unit {} is disarmed: no weapon attacks", id.0)
            }
            CommandError::NotAnAttack => f.write_str("the action isn't an attack"),
            CommandError::CannotTalk(id) => write!(f, "nothing to say to unit {}", id.0),
            CommandError::NotARider(id) => write!(f, "unit {} has no horse", id.0),
            CommandError::MountLocked(id) => {
                write!(f, "unit {} can't get off or on again this turn", id.0)
            }
            CommandError::NoMountChange(id) => {
                write!(f, "unit {} is already so", id.0)
            }
            CommandError::NoHorseHere(p) => {
                write!(f, "a horse can't stand at ({}, {})", p.x, p.y)
            }
            CommandError::Unseen(id) => write!(f, "unit {} can't be seen from there", id.0),
            other => write!(f, "{other:?}"),
        }
    }
}

impl core::error::Error for CommandError {}

/// The shared content tables a battle reads. Not saved (see the module docs).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Tables {
    terrain: Arc<TerrainTable>,
    classes: Arc<ClassTable>,
    items: Arc<ItemTable>,
    spells: Arc<SpellTable>,
    skills: Arc<SkillTable>,
    arts: Arc<ArtTable>,
    supports: Arc<SupportTable>,
}

/// A running battle. Changed only by [`BattleState::apply`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleState {
    #[serde(skip)]
    tables: Tables,
    map: BattleMap,
    burning: Vec<Burning>,
    turn: Turn,
    phase: Phase,
    units: Vec<Unit>,
    fallen: Vec<Unit>,
    /// Units that went down, still on their (blocked) tiles. Left out of
    /// a save while empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    down: Vec<Unit>,
    /// Player units that escaped. Left out of a save while empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    escaped: Vec<Unit>,
    /// Enemies that ran when the battle was won ([`Leftovers::Flee`]).
    /// Left out of a save while empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    fled: Vec<Unit>,
    pending: Vec<Reinforcement>,
    objective: Objective,
    rewind_charges: u8,
    pack: BattlePack,
    gold: Gold,
    stock: Stock,
    opened: BTreeSet<Pos>,
    /// The houses to save and their states. Left out of a save without a
    /// village goal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    village: Option<Village>,
    rng: SimRng,
    outcome: Option<Outcome>,
    pending_move: Option<PendingMove>,
    /// EXP earned by Ally-faction units, shared out on a win.
    #[serde(default)]
    exp_pool: u32,
    /// The map's story moments.
    #[serde(default)]
    triggers: Vec<Trigger>,
    /// The `once` triggers that have fired.
    #[serde(default)]
    fired: FiredSet,
    /// Fallen units recruited, joining after a won battle.
    #[serde(default)]
    recruited: Vec<Unit>,
    /// The campaign's mode.
    #[serde(default)]
    mode: GameMode,
    /// The battle's strategy hints.
    #[serde(default)]
    battle_notes: Vec<BattleNote>,
    /// Every pair's support, with the points this battle has given.
    #[serde(default)]
    bonds: SupportBook,
}

/// A validated command, ready to carry out.
enum Planned {
    /// Unit `unit`'s move after its attack: `None` stays.
    MoveAfter {
        unit: UnitId,
        path: Option<Vec<Pos>>,
    },
    EndPhase,
    /// A talk, firing this trigger.
    Talk(usize),
    Equip {
        unit: UnitId,
        equipped: Equipped,
    },
    SetMount {
        unit: UnitId,
        on_foot: bool,
    },
    /// An `Act`: the move's path (ending at its `dest`), a change of mount
    /// there and the action.
    Act {
        unit: UnitId,
        path: Vec<Pos>,
        mount: Option<bool>,
        step: Box<Step>,
    },
}

/// Where a used item comes from.
#[derive(Debug, Clone, Copy)]
enum ItemSource {
    /// The battle pack (player units).
    Pack,
    /// The unit's own items (green units).
    Carried,
}

/// A validated action, ready to carry out.
enum Step {
    Wait,
    /// A combat, with a weapon or an attack spell.
    Attack(Box<AttackStep>),
    /// An art used as an action of its own.
    Art(Box<ArtUse>),
    /// A non-combat active.
    Skill {
        active: Box<ActiveUse>,
        effect: SkillStep,
    },
    Heal {
        spell: SpellId,
        target: UnitId,
        amount: StatValue,
    },
    /// A tile cast that changes the terrain as the spell says.
    Terrain {
        spell: SpellId,
        pos: Pos,
        from: TerrainId,
        effect: TerrainEffect,
    },
    /// A tile cast that reacts with the tile by the element table.
    React {
        spell: SpellId,
        pos: Pos,
    },
    UseItem {
        source: ItemSource,
        index: usize,
        item: ItemId,
        effect: ConsumableEffect,
        target: UnitId,
    },
    Seize,
    Escape,
    /// The shop visit's result, worked out on copies.
    Shop(Box<Till>),
    Open {
        pos: Pos,
        loot: Loot,
    },
    /// Evacuating the house on this tile.
    Evacuate(Pos),
    /// Kicking the keg on this tile.
    Kick(Pos),
}

/// A validated combat.
struct AttackStep {
    target: UnitId,
    with: Equipped,
    forecast: Forecast,
    arms: Arms,
    /// The combat active used, if any.
    active: Option<ActiveUse>,
    /// The Combat Art used, if any.
    art: Option<ArtUse>,
    /// The art's strikes at units after the combat, or instead of it for
    /// an area art ([`AttackStep::fights`]), in strike order.
    strikes: Vec<ArtStrike>,
    /// Tiles the attacker may move after the combat.
    move_after: u32,
}

impl AttackStep {
    /// Whether the attack fights a combat with its target: every attack
    /// but an area art's, which only strikes ([`AttackStep::strikes`]).
    fn fights(&self) -> bool {
        self.art.as_ref().is_none_or(|a| a.effect.area.is_none())
    }
}

/// An attack as the AI weighs it ([`BattleState::attack_forecast`]): its
/// numbers and what its art or active does beyond them.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AttackOutlook {
    /// The combat's numbers.
    pub forecast: Forecast,
    /// The art's strikes at units other than the target (Line Pierce's,
    /// an area art's) and their numbers; Chain Strike's allies' aren't
    /// counted.
    pub others: Vec<(UnitId, Forecast)>,
    /// The art's debuff on the target's first hit, and its source.
    pub debuff: Option<(EffectSource, TimedMods)>,
    /// The stance the art or active puts on the attacker, and its source.
    pub stance: Option<(EffectSource, TimedMods)>,
    /// Tiles the active lets the attacker move after the attack.
    pub post_move: u32,
    /// The active heals the attacker by half the HP its strikes remove.
    pub drain: bool,
}

/// What each side of a combat fights with: `[attacker, defender]`.
struct Arms {
    /// Weapon kinds, for weapon EXP (`None` for spells or no counter).
    kinds: [Option<WeaponKind>; 2],
    /// Attack spells, whose uses a strike spends.
    spells: [Option<SpellId>; 2],
    /// The elements each side strikes with (*Marks*).
    elements: [Element; 2],
}

/// The element a combatant strikes with (`None` without an attack).
fn element_of(c: &CombatantInput) -> Element {
    c.weapon.as_ref().map_or(Element::None, |w| w.element)
}

/// A shop visit worked out on copies of what it changes, so that a refused
/// transaction leaves the battle untouched. Committed as a whole.
struct Till {
    unit: Unit,
    gold: Gold,
    pack: BattlePack,
    stock: Stock,
    events: Vec<Event>,
}

impl Till {
    /// Applies one transaction to the copies.
    fn apply(
        &mut self,
        shop: &Shop,
        class: &ClassDef,
        tables: &Tables,
        txn: &ShopTxn,
    ) -> Result<(), ShopError> {
        let items = &tables.items;
        let id = self.unit.id;
        match txn {
            ShopTxn::Buy { item } => {
                let price = shop::buy(shop, items, &mut self.gold, item)?;
                let to = self.receive(class, items, item);
                self.events.push(Event::Bought {
                    unit: id,
                    item: item.clone(),
                    price,
                    to,
                });
                if let Destination::WeaponSlot(slot) = to
                    && self.unit.loadout.equipped.is_none()
                    && self.unit.usable_weapon(slot, class, items).is_some()
                {
                    self.equip(Some(Equipped::Weapon(slot)));
                }
            }
            ShopTxn::Sell { from } => {
                let item = self.item_at(*from).ok_or(ShopError::NoItem)?;
                let price = shop::sell(shop, items, &mut self.gold, &item)?;
                self.events.push(Event::Sold {
                    unit: id,
                    item,
                    price,
                });
                self.remove(*from, class, tables);
            }
            ShopTxn::Repair { slot } => {
                let copy = self
                    .unit
                    .loadout
                    .weapons
                    .get_mut(*slot)
                    .and_then(Option::as_mut)
                    .ok_or(ShopError::NoItem)?;
                let cost = shop::repair(shop, items, &mut self.gold, copy)?;
                let item = copy.def.clone();
                self.events.push(Event::Repaired {
                    unit: id,
                    slot: *slot,
                    item,
                    cost,
                });
            }
        }
        self.events.push(Event::GoldChanged { gold: self.gold });
        Ok(())
    }

    /// Puts a bought `item` (known) where it goes and says where.
    fn receive(&mut self, class: &ClassDef, items: &ItemTable, item: &ItemId) -> Destination {
        let loadout = &mut self.unit.loadout;
        let slots = usize::from(class.weapon_slots).min(WEAPON_SLOTS);
        match items.get(item) {
            Some(ItemDef::Weapon(_)) => {
                if let Some(slot) = (0..slots).find(|&s| loadout.weapons[s].is_none()) {
                    loadout.weapons[slot] = items.new_weapon(item);
                    return Destination::WeaponSlot(slot);
                }
            }
            Some(ItemDef::Armour(a)) => {
                if loadout.armour.is_none() && class.can_wear(a.weight_class) {
                    loadout.armour = Some(item.clone());
                    return Destination::Armour;
                }
            }
            Some(ItemDef::Accessory(_)) => {
                if loadout.accessory.is_none() {
                    loadout.accessory = Some(item.clone());
                    return Destination::Accessory;
                }
            }
            Some(ItemDef::Consumable(_)) => {
                self.pack.gain(item.clone());
                return Destination::Pack;
            }
            // No shop sells seals; one would go to the stock.
            Some(ItemDef::Seal(_)) | None => {}
        }
        // Known items only reach here (`shop::buy` checked), so this can't
        // fail.
        let _ = shop::add_to_stock(&mut self.stock, items, item);
        Destination::Stock
    }

    /// The item a sale would sell, if it is there.
    fn item_at(&self, from: SellFrom) -> Option<ItemId> {
        let loadout = &self.unit.loadout;
        match from {
            SellFrom::Weapon(slot) => loadout.weapon(slot).map(|w| w.def.clone()),
            SellFrom::Armour => loadout.armour.clone(),
            SellFrom::Accessory => loadout.accessory.clone(),
            SellFrom::Pack(i) => self.pack.items.get(i).cloned(),
        }
    }

    /// Removes a sold item; re-equips if it was the equipped weapon.
    fn remove(&mut self, from: SellFrom, class: &ClassDef, tables: &Tables) {
        let loadout = &mut self.unit.loadout;
        match from {
            SellFrom::Weapon(slot) => {
                loadout.weapons[slot] = None;
                if loadout.equipped_slot() == Some(slot) {
                    let next = self
                        .unit
                        .default_equip(class, &tables.items, &tables.spells);
                    self.equip(next);
                }
            }
            SellFrom::Armour => loadout.armour = None,
            SellFrom::Accessory => loadout.accessory = None,
            SellFrom::Pack(i) => {
                self.pack.items.remove(i);
            }
        }
    }

    /// Equips `equipped` (or nothing), with an event unless nothing.
    fn equip(&mut self, equipped: Option<Equipped>) {
        self.unit.loadout.equipped.clone_from(&equipped);
        if let Some(equipped) = equipped {
            self.events.push(Event::Equipped {
                unit: self.unit.id,
                equipped,
            });
        }
    }
}

impl BattleState {
    /// Starts the battle at turn 1, Player phase. Every unit, reinforcements
    /// included, is [prepared](Unit::prepare_for_battle): full spell and
    /// skill uses and a default equip. The events are the first phase start (with any
    /// turn-1 player reinforcements), or [`Event::BattleEnded`] if it is
    /// already decided (no player units, or a rout with no enemies).
    pub fn new(setup: BattleSetup) -> (BattleState, Vec<Event>) {
        let mut units = setup.units;
        let mut pending = setup.reinforcements;
        for u in units
            .iter_mut()
            .chain(pending.iter_mut().map(|r| &mut r.unit))
        {
            u.prepare_for_battle(&setup.classes, &setup.items, &setup.spells, &setup.skills);
        }
        let mut state = BattleState {
            tables: Tables {
                terrain: setup.terrain,
                classes: setup.classes,
                items: setup.items,
                spells: setup.spells,
                skills: setup.skills,
                arts: setup.arts,
                supports: setup.supports,
            },
            map: setup.map,
            burning: Vec::new(),
            turn: 1,
            phase: Phase::Player,
            units,
            fallen: Vec::new(),
            down: Vec::new(),
            escaped: Vec::new(),
            fled: Vec::new(),
            pending,
            objective: setup.objective,
            rewind_charges: setup.rewind_charges,
            pack: setup.pack,
            gold: setup.gold,
            stock: setup.stock,
            opened: BTreeSet::new(),
            village: setup.village.map(Village::new),
            rng: SimRng::new(setup.seed),
            outcome: None,
            pending_move: None,
            exp_pool: 0,
            triggers: setup.triggers,
            fired: FiredSet::new(),
            recruited: Vec::new(),
            mode: setup.mode,
            battle_notes: setup.battle_notes,
            bonds: setup.bonds,
        };
        let mut events = Vec::new();
        if let Some(outcome) = state.judge() {
            state.finish(outcome, &mut events);
        } else {
            // Never skipped: judge() found player units on the map.
            state.start_phase(&mut events);
        }
        let events = state.fire_triggers(events);
        (state, events)
    }

    /// Reattaches the content tables after deserialising (see the module
    /// docs). They must be the tables the battle was started with.
    pub fn restore_tables(&mut self, tables: &GameTables) {
        self.tables = Tables {
            terrain: Arc::clone(&tables.terrain),
            classes: Arc::clone(&tables.classes),
            items: Arc::clone(&tables.items),
            spells: Arc::clone(&tables.spells),
            skills: Arc::clone(&tables.skills),
            arts: Arc::clone(&tables.arts),
            supports: Arc::clone(&tables.supports),
        };
    }

    /// The battlefield.
    pub fn map(&self) -> &BattleMap {
        &self.map
    }

    /// Tiles burning now, in the order they were set burning.
    pub fn burning(&self) -> &[Burning] {
        &self.burning
    }

    /// Terrain rules.
    pub fn terrain(&self) -> &TerrainTable {
        &self.tables.terrain
    }

    /// Classes.
    pub fn classes(&self) -> &ClassTable {
        &self.tables.classes
    }

    /// Items.
    pub fn items(&self) -> &ItemTable {
        &self.tables.items
    }

    /// Spells.
    pub fn spells(&self) -> &SpellTable {
        &self.tables.spells
    }

    /// Skills.
    pub fn skills(&self) -> &SkillTable {
        &self.tables.skills
    }

    /// Combat Arts.
    pub fn arts(&self) -> &ArtTable {
        &self.tables.arts
    }

    /// [`Unit::threat_ranges`] of `unit`, with this battle's tables.
    pub fn threat_ranges(&self, unit: &Unit) -> Vec<AttackRange> {
        let t = &self.tables;
        unit.threat_ranges(&t.classes, &t.items, &t.spells, &t.arts, &t.skills)
    }

    /// The player side's consumables.
    pub fn pack(&self) -> &BattlePack {
        &self.pack
    }

    /// The party's gold.
    pub fn gold(&self) -> Gold {
        self.gold
    }

    /// The party's stock (bought and found equipment lands here).
    pub fn stock(&self) -> &Stock {
        &self.stock
    }

    /// Whether this delve floor ended with its hole caving in
    /// ([`Objective::WayDown`]): won with player units and enemies still
    /// on the map.
    pub fn caved_in(&self) -> bool {
        matches!(self.objective, Objective::WayDown { .. })
            && self.outcome == Some(Outcome::Victory)
            && self.units.iter().any(|u| u.faction == Faction::Player)
            && self.units.iter().any(|u| u.faction == Faction::Enemy)
    }

    /// Whether the chest at `pos` has been opened.
    pub fn is_opened(&self, pos: Pos) -> bool {
        self.opened.contains(&pos)
    }

    /// The current turn, from 1.
    pub fn turn(&self) -> Turn {
        self.turn
    }

    /// The current phase.
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Every unit on the map (living), in a stable order.
    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// The unit `id`, if it is on the map.
    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.units.iter().find(|u| u.id == id)
    }

    /// Units that fell or retreated ([`Defeat`]), in the order they fell
    /// (HP 0).
    pub fn fallen(&self) -> &[Unit] {
        &self.fallen
    }

    /// Units that went down ([`Defeat::GoesDown`]), in the order they went:
    /// on the map, on their tiles, out of the fight (HP 0).
    pub fn down(&self) -> &[Unit] {
        &self.down
    }

    /// Player units that escaped ([`UnitAction::Escape`]), in the order they
    /// left.
    pub fn escaped(&self) -> &[Unit] {
        &self.escaped
    }

    /// Enemies that ran when the battle was won ([`Leftovers::Flee`]), in
    /// unit order: off the map, neither defeated nor standing.
    pub fn fled(&self) -> &[Unit] {
        &self.fled
    }

    /// Reinforcements that haven't arrived yet.
    pub fn reinforcements(&self) -> &[Reinforcement] {
        &self.pending
    }

    /// How to win.
    pub fn objective(&self) -> Objective {
        self.objective
    }

    /// The battle's strategy hints, in the battle file's order.
    pub fn battle_notes(&self) -> &[BattleNote] {
        &self.battle_notes
    }

    /// Rewind charges the battle started with (the charges left are
    /// [`BattleHistory::charges_left`](crate::BattleHistory::charges_left)).
    pub fn rewind_charges(&self) -> u8 {
        self.rewind_charges
    }

    /// How the battle ended, once it has.
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// The unit waiting to move after its attack, if any.
    pub fn pending_move(&self) -> Option<PendingMove> {
        self.pending_move
    }

    /// EXP earned by Ally-faction units so far, shared out among the player
    /// units on a win.
    pub fn exp_pool(&self) -> u32 {
        self.exp_pool
    }

    /// The battle's random numbers where they stand now. The campaign
    /// rolls the level ups of the rewards after a battle on a copy
    /// ([`Campaign::apply_result`](crate::Campaign::apply_result)).
    pub fn rng(&self) -> &SimRng {
        &self.rng
    }

    /// Applies `cmd`: validates it, changes the state and returns what
    /// happened. On `Err` nothing changed.
    pub fn apply(&mut self, cmd: &Command) -> Result<Vec<Event>, CommandError> {
        let planned = self.validate(cmd)?;
        let mut events = Vec::new();
        match planned {
            Planned::MoveAfter { unit, path } => self.move_after(unit, path, &mut events),
            Planned::EndPhase => self.end_phase(&mut events),
            Planned::Talk(trigger) => self.talk(trigger, &mut events),
            Planned::Equip { unit, equipped } => self.equip(unit, equipped, &mut events),
            Planned::SetMount { unit, on_foot } => self.set_mount(unit, on_foot, &mut events),
            Planned::Act {
                unit,
                path,
                mount,
                step,
            } => self.act(unit, (path, mount), *step, &mut events),
        }
        Ok(self.fire_triggers(events))
    }

    /// Whether [`Self::apply`] would accept `cmd`, and if not why, without
    /// changing anything: the same checks, in the same order. Rolls no
    /// luck.
    pub fn check(&self, cmd: &Command) -> Result<(), CommandError> {
        self.validate(cmd).map(|_| ())
    }

    /// [`Self::check`] of the `Act` doing `action` after `planned`, a move
    /// planned in this state, without searching its path again (1247).
    pub fn check_after(
        &self,
        planned: &PlannedMove,
        action: &UnitAction,
    ) -> Result<(), CommandError> {
        self.check_open()?;
        self.plan_step_after(planned, action).map(|_| ())
    }

    /// The HP `unit` moving to `dest` and doing `action` (a heal spell
    /// cast) would restore, without doing it; `None` if [`Self::apply`]
    /// would refuse the `Act` or it isn't a heal.
    pub fn preview_heal(&self, unit: UnitId, dest: Pos, action: &UnitAction) -> Option<StatValue> {
        match self.plan(unit, dest, action, None).ok()?.1 {
            Step::Heal { amount, .. } => Some(amount),
            _ => None,
        }
    }

    /// Replaces the battle's luck with a fresh [`SimRng`] seeded by `seed`;
    /// nothing else changes. **For the playtest bots' planning copies
    /// only** (ADR-0033): a bot tries moves on a copy of the battle, and a
    /// copy with the real luck would tell it every hit and miss in advance.
    /// The game never calls this: the real battle keeps its luck, so an
    /// attack repeated after a rewind gives the same result
    /// (`docs/design/death-and-difficulty.md`).
    pub fn reseed_luck(&mut self, seed: u64) {
        self.rng = SimRng::new(seed);
    }

    /// Removes every reinforcement that hasn't arrived yet. **For the
    /// playtest bots' planning copies only** ([`Determinize`], ticket
    /// 0506): no bot knows about reinforcements before they arrive
    /// (`docs/design/playtest-bots.md`, *Surprise reinforcements*). The
    /// game never calls this.
    pub fn drop_pending_reinforcements(&mut self) {
        self.pending.clear();
    }

    /// The forecast of unit `attacker` striking unit `target` where it
    /// stands, with the weapon or spell `attacker` has equipped, from the
    /// first tile in range (nearest first, then in [`Dir::ALL`]'s order):
    /// the numbers a player reads off by checking an enemy that threatens
    /// a unit. With a combat active or Combat Art `attacker` may use and pay
    /// for (a boss's Heavy Blow), the hardest-hitting of those and the plain
    /// attack: the most damage if every strike hits, then the surest, the
    /// plain attack first on a tie (ticket 0518). `None` if either isn't
    /// on the map, nothing is equipped, or no tile in range gives a
    /// forecast. **For the playtest bots only** (ticket 0506), which weigh
    /// the danger a unit stands in without knowing whom the enemy will
    /// choose.
    pub fn threat_forecast(&self, attacker: UnitId, target: UnitId) -> Option<Forecast> {
        let (unit, target) = (self.unit(attacker)?, self.unit(target)?);
        let with = unit.loadout.equipped.clone()?;
        let (actives, arts) = self.threat_techniques(unit, &with);
        let plain = (None, None);
        let uses = core::iter::once(plain)
            .chain(arts.iter().map(|a| (None, Some(a))))
            .chain(actives.iter().map(|a| (Some(a), None)));
        let mut best: Option<Forecast> = None;
        for (active, art) in uses {
            let fight = |dest| Fight {
                dest,
                moved: 0,
                with: &with,
                active,
                art,
            };
            let found = (1..=THREAT_FORECAST_REACH).find_map(|d| {
                Dir::ALL.into_iter().find_map(|dir| {
                    let from = (0..d).fold(target.pos, |at, _| at.step(dir));
                    self.fight_forecast(unit, target, &fight(from))
                })
            });
            let hits = |f: &Forecast| (f.attacker_all_hit(), f.attacker.hit);
            if let Some(found) = found
                && best.as_ref().is_none_or(|b| hits(&found) > hits(b))
            {
                best = Some(found);
            }
        }
        best
    }

    /// The combat actives and Combat Arts `unit` may use and pay for when
    /// attacking with `with`, validated as an `Act`'s are; none for a unit
    /// that may not use them ([`Self::threat_forecast`]).
    fn threat_techniques(&self, unit: &Unit, with: &Equipped) -> (Vec<ActiveUse>, Vec<ArtUse>) {
        if check_arts_allowed(unit).is_err() {
            return (Vec::new(), Vec::new());
        }
        let tables = &self.tables;
        let skills = unit.usable_skills(&tables.classes, &tables.skills);
        let actives = skills
            .into_iter()
            .filter_map(|def| self.plan_active(unit, &def.id, with).ok())
            .collect();
        let arts = match *with {
            Equipped::Weapon(slot) => unit
                .usable_arts(slot, &tables.classes, &tables.items, &tables.arts)
                .into_iter()
                .filter_map(|def| self.plan_art(unit, &def.id, with).ok())
                .collect(),
            Equipped::Spell(_) => Vec::new(),
        };
        (actives, arts)
    }

    /// Validates `cmd` (see [`Self::apply`]): what to carry out.
    fn validate(&self, cmd: &Command) -> Result<Planned, CommandError> {
        if !matches!(cmd, Command::MoveAfter { .. }) {
            self.check_open()?;
        } else if self.outcome.is_some() {
            return Err(CommandError::BattleOver);
        }
        Ok(match cmd {
            Command::MoveAfter { unit, to } => Planned::MoveAfter {
                unit: *unit,
                path: self.plan_move_after(*unit, *to)?,
            },
            Command::EndPhase => Planned::EndPhase,
            Command::Talk { unit, dest, target } => {
                Planned::Talk(self.plan_talk(*unit, *dest, *target)?)
            }
            Command::Equip { unit, equipped } => {
                let u = self.check_ready(*unit)?;
                match equipped {
                    Equipped::Weapon(slot) => self.check_wield(*unit, *slot)?,
                    Equipped::Spell(spell) => {
                        if !self.known_spell(u, spell)?.is_attack() {
                            return Err(CommandError::NotAttackSpell(spell.clone()));
                        }
                    }
                }
                Planned::Equip {
                    unit: *unit,
                    equipped: equipped.clone(),
                }
            }
            Command::SetMount { unit, on_foot } => {
                self.plan_set_mount(*unit, *on_foot)?;
                Planned::SetMount {
                    unit: *unit,
                    on_foot: *on_foot,
                }
            }
            Command::Act {
                unit,
                dest,
                action,
                mount,
            } => {
                let (path, step) = self.plan(*unit, *dest, action, *mount)?;
                Planned::Act {
                    unit: *unit,
                    path,
                    mount: *mount,
                    step: Box::new(step),
                }
            }
        })
    }

    /// Whether the battle takes a command other than a `MoveAfter`: it
    /// isn't over, and no unit waits to move after its attack.
    fn check_open(&self) -> Result<(), CommandError> {
        if self.outcome.is_some() {
            return Err(CommandError::BattleOver);
        }
        match self.pending_move {
            Some(pending) => Err(CommandError::MoveAfterPending(pending.unit)),
            None => Ok(()),
        }
    }

    /// Validates an `Act`: the move's path, as the unit stands, and the
    /// action to carry out, after the change of `mount` (if any) at `dest`.
    fn plan(
        &self,
        id: UnitId,
        dest: Pos,
        action: &UnitAction,
        mount: Option<bool>,
    ) -> Result<(Vec<Pos>, Step), CommandError> {
        let planned = self.plan_move(id, dest)?;
        let step = match mount {
            None => self.plan_step_after(&planned, action)?,
            Some(on_foot) => {
                self.check_mount(self.check_ready(id)?, on_foot, dest)?;
                self.with_mount(id, on_foot)
                    .plan_step_after(&planned, action)?
            }
        };
        Ok((planned.path, step))
    }

    /// The move of ready unit `id` to `dest`, a tile it can stop on, with
    /// its path searched once: an `Act`'s checks before its action, with
    /// the same errors. Many actions there are then previewed against it
    /// ([`Self::preview_attack_after`]) without searching again (1247).
    pub fn plan_move(&self, id: UnitId, dest: Pos) -> Result<PlannedMove, CommandError> {
        self.check_ready(id)?;
        let reach = reachable(
            &self.map,
            &self.tables.terrain,
            &self.tables.classes,
            &self.units,
            id,
        )?;
        let path = reach
            .path_to(dest)
            .filter(|_| reach.is_stoppable(dest))
            .ok_or(CommandError::CannotStop(dest))?;
        Ok(PlannedMove {
            unit: id,
            dest,
            path,
        })
    }

    /// Validates the action after `planned`, a move planned in this state.
    fn plan_step_after(
        &self,
        planned: &PlannedMove,
        action: &UnitAction,
    ) -> Result<Step, CommandError> {
        let unit = self.check_ready(planned.unit)?;
        self.plan_step(unit, planned.dest, &planned.path, action)
    }

    /// Whether ready `unit`, moving along `path` (its tile first) to `dest`
    /// (a tile it can stop on), may do `action` there: the rest of an
    /// `Act`'s checks, after the unit and move checks. For
    /// [`crate::legal`], which works each unit's moves out once.
    pub(crate) fn check_action(
        &self,
        unit: &Unit,
        dest: Pos,
        path: &[Pos],
        action: &UnitAction,
    ) -> Result<(), CommandError> {
        self.plan_step(unit, dest, path, action).map(|_| ())
    }

    /// Validates `unit`'s `action` at `dest`, reached along `path`.
    fn plan_step(
        &self,
        unit: &Unit,
        dest: Pos,
        path: &[Pos],
        action: &UnitAction,
    ) -> Result<Step, CommandError> {
        let moved = u32::try_from(path.len().saturating_sub(1)).unwrap_or(u32::MAX);
        Ok(match *action {
            UnitAction::Wait => Step::Wait,
            UnitAction::Attack {
                target,
                slot,
                ref active,
                ref art,
            } => {
                self.check_wield(unit.id, slot)?;
                let plan = AttackPlan {
                    dest,
                    moved,
                    target,
                    with: Equipped::Weapon(slot),
                    active: active.as_ref(),
                    art: art.as_ref(),
                };
                self.plan_attack(unit, plan)?
            }
            UnitAction::UseItem { pack_index, target } => {
                if unit.faction != Faction::Player {
                    return Err(CommandError::PlayerOnly(unit.id));
                }
                self.plan_item(unit, dest, ItemSource::Pack, pack_index, target)?
            }
            UnitAction::UseOwnItem { index, target } => {
                if unit.faction != Faction::Ally {
                    return Err(CommandError::GreenOnly(unit.id));
                }
                self.plan_item(unit, dest, ItemSource::Carried, index, target)?
            }
            UnitAction::Seize => {
                self.check_seize(unit, dest)?;
                Step::Seize
            }
            UnitAction::Escape => {
                self.check_escape(unit, dest)?;
                Step::Escape
            }
            UnitAction::Shop { ref txns } => self.plan_shop(unit, dest, txns)?,
            UnitAction::Open => self.plan_open(unit, dest)?,
            UnitAction::Evacuate => self.plan_evacuate(unit, dest)?,
            UnitAction::Cast {
                ref spell,
                target: CastTarget::Unit(target),
                ref active,
            } => {
                let plan = AttackPlan {
                    dest,
                    moved,
                    target,
                    with: Equipped::Spell(spell.clone()),
                    active: active.as_ref(),
                    art: None,
                };
                self.plan_cast(unit, spell, plan)?
            }
            UnitAction::Cast {
                ref spell,
                target: CastTarget::Tile(pos),
                ref active,
            } => {
                if let Some(skill) = active {
                    return Err(CommandError::WrongSkillKind(skill.clone()));
                }
                self.plan_tile_cast(unit, dest, spell, pos)?
            }
            UnitAction::UseSkill { ref skill, target } => {
                self.plan_skill(unit, dest, skill, target)?
            }
            UnitAction::UseArt { ref art, slot } => self.plan_action_art(unit, art, slot)?,
            UnitAction::Kick { keg } => self.plan_kick(dest, keg)?,
        })
    }

    /// The living unit `id` if it may act now: its phase, not yet acted.
    fn check_ready(&self, id: UnitId) -> Result<&Unit, CommandError> {
        let unit = self.living(id)?;
        if Phase::of(unit.faction) != self.phase {
            return Err(CommandError::NotItsPhase {
                unit: id,
                phase: self.phase,
            });
        }
        if unit.acted {
            return Err(CommandError::AlreadyActed(id));
        }
        Ok(unit)
    }

    /// Checks unit `id` can wield the weapon in `slot`.
    fn check_wield(&self, id: UnitId, slot: usize) -> Result<(), CommandError> {
        let unit = self.living(id)?;
        let copy = unit
            .loadout
            .weapon(slot)
            .ok_or(CommandError::EmptySlot { unit: id, slot })?;
        let class = self.class_of(unit)?;
        if self.tables.items.get(&copy.def).is_none() {
            return Err(CommandError::UnknownItem(copy.def.clone()));
        }
        match unit.usable_weapon(slot, class, &self.tables.items) {
            Some(_) => Ok(()),
            None => Err(CommandError::CannotWield {
                unit: id,
                item: copy.def.clone(),
            }),
        }
    }

    /// The spell `spell` if `unit` has learned it and it is in the table.
    fn known_spell(&self, unit: &Unit, spell: &SpellId) -> Result<&SpellDef, CommandError> {
        if !unit.learned.contains(spell) {
            return Err(CommandError::SpellNotKnown {
                unit: unit.id,
                spell: spell.clone(),
            });
        }
        self.tables
            .spells
            .get(spell)
            .ok_or_else(|| CommandError::UnknownSpell(spell.clone()))
    }

    /// The combat of `unit` attacking as `plan` says (its weapon or spell
    /// already checked usable, apart from its range).
    fn plan_attack(&self, unit: &Unit, plan: AttackPlan) -> Result<Step, CommandError> {
        let AttackPlan {
            dest,
            moved,
            target,
            with,
            active,
            art,
        } = plan;
        let defender = self.living(target)?;
        if !unit.faction.is_hostile_to(defender.faction) {
            return Err(CommandError::NotHostile(target));
        }
        self.check_seen(unit, dest, defender)?;
        if matches!(with, Equipped::Weapon(_)) && unit.is_disarmed() {
            return Err(CommandError::Disarmed(unit.id));
        }
        if active.is_some() && art.is_some() {
            return Err(CommandError::ArtWithActive);
        }
        if active.is_some() || art.is_some() {
            check_arts_allowed(unit)?;
        }
        let active = active
            .map(|id| self.plan_active(unit, id, &with))
            .transpose()?;
        let art = art.map(|id| self.plan_art(unit, id, &with)).transpose()?;
        let fight = Fight {
            dest,
            moved,
            with: &with,
            active: active.as_ref(),
            art: art.as_ref(),
        };
        if self
            .map
            .blocks_attack(&self.tables.terrain, dest, defender.pos)
        {
            return Err(CommandError::AttackBlocked { target });
        }
        let (a, d, post_move) = self.fighters(unit, defender, &fight)?;
        let distance = Pos::manhattan(dest, defender.pos);
        let mut forecast = forecast(&self.tables.items.combat_rules(), &a, &d, distance)
            .ok_or(CommandError::OutOfRange { target, distance })?;
        if art.as_ref().is_some_and(|a| a.effect.no_counter) || self.uncounterable(&with, defender)
        {
            forecast.defender = None;
        }
        let area = art.as_ref().is_some_and(|a| a.effect.area.is_some());
        if area {
            // No combat: the target's one strike, as the forecast shows it.
            forecast.defender = None;
            forecast.attacker.strikes = 1;
        }
        self.plan_first_hit(unit, defender, &fight, &mut forecast)?;
        forecast.reactions =
            arts::reactions(unit, defender, arts::new_stance(unit, &fight), &forecast);
        let elements = [&a, &d].map(element_of);
        self.set_boosts(
            [(unit, dest), (defender, defender.pos)],
            elements,
            &mut forecast,
        );
        arts::sure_disarm(&fight, &mut forecast);
        let strikes = self.plan_strikes(unit, defender, &fight, distance)?;
        let kind = |c: &CombatantInput| c.weapon.as_ref().and_then(|w| w.kind);
        let counter_spell = forecast
            .defender
            .and(defender.loadout.equipped_spell())
            .cloned();
        let arms = Arms {
            kinds: [kind(&a), kind(&d)],
            spells: [
                match &with {
                    Equipped::Spell(spell) => Some(spell.clone()),
                    Equipped::Weapon(_) => None,
                },
                counter_spell,
            ],
            elements,
        };
        Ok(Step::Attack(Box::new(AttackStep {
            target,
            with,
            forecast,
            arms,
            active,
            art,
            strikes,
            move_after: post_move,
        })))
    }

    /// The forecast of `unit` having moved `moved` tiles to `dest` and
    /// attacking `target` with `with`, with no art or active: the numbers an
    /// `Act` would fight with. Unlike [`Self::preview_attack`] it doesn't
    /// check the move, the phase or that `with` is usable, so the AI
    /// ([`crate::ai`]) can search many attacks cheaply; it checks those
    /// itself. `None` if `target` is out of range, `with` can't strike or a
    /// table entry is missing.
    pub(crate) fn plain_forecast(
        &self,
        unit: &Unit,
        dest: Pos,
        moved: u32,
        target: &Unit,
        with: &Equipped,
    ) -> Option<Forecast> {
        let fight = Fight {
            dest,
            moved,
            with,
            active: None,
            art: None,
        };
        self.fight_forecast(unit, target, &fight)
    }

    /// The forecast of `unit` attacking `target` as `fight` says, unchecked
    /// like [`Self::plain_forecast`].
    fn fight_forecast(&self, unit: &Unit, target: &Unit, fight: &Fight) -> Option<Forecast> {
        if self
            .map
            .blocks_attack(&self.tables.terrain, fight.dest, target.pos)
        {
            return None;
        }
        let (a, d, _) = self.fighters(unit, target, fight).ok()?;
        let distance = Pos::manhattan(fight.dest, target.pos);
        let mut forecast = forecast(&self.tables.items.combat_rules(), &a, &d, distance)?;
        if self.uncounterable(fight.with, target) {
            forecast.defender = None;
        }
        self.plan_first_hit(unit, target, fight, &mut forecast)
            .ok()?;
        forecast.reactions =
            arts::reactions(unit, target, arts::new_stance(unit, fight), &forecast);
        self.set_boosts(
            [(unit, fight.dest), (target, target.pos)],
            [&a, &d].map(element_of),
            &mut forecast,
        );
        Some(forecast)
    }

    /// Whether attacking `defender` with `with` leaves it no counter: `with`
    /// is a spell with [`no_counter`](SpellDef::no_counter), or the
    /// defender's equipped attack is one (it doesn't switch to another).
    fn uncounterable(&self, with: &Equipped, defender: &Unit) -> bool {
        let barred = |spell: &SpellId| self.tables.spells.get(spell).is_some_and(|s| s.no_counter);
        matches!(with, Equipped::Spell(spell) if barred(spell))
            || defender.loadout.equipped_spell().is_some_and(barred)
    }

    /// The forecast of `unit` walking `path` (its tile first) to `dest` and
    /// making the attack `action` (an `Attack` or an attack spell's `Cast`,
    /// with its art or active), with Line Pierce's strike and what the art
    /// or active does beyond the numbers: what the `Act` would do. For the
    /// AI ([`crate::ai`]), like [`Self::plain_forecast`]; the action is
    /// validated as an `Act`'s is, so `None` if the battle would refuse it
    /// (or it is no attack).
    pub(crate) fn attack_forecast(
        &self,
        unit: &Unit,
        dest: Pos,
        path: &[Pos],
        action: &UnitAction,
    ) -> Option<AttackOutlook> {
        let Ok(Step::Attack(step)) = self.plan_step(unit, dest, path, action) else {
            return None;
        };
        let art = step.art.as_ref();
        let active = step.active.as_ref();
        let debuff =
            art.and_then(|a| Some((EffectSource::Art(a.art.clone()), a.effect.first_hit_mods()?)));
        let art_stance =
            art.and_then(|a| Some((EffectSource::Art(a.art.clone()), a.effect.stance.clone()?)));
        let active_stance = active.and_then(|a| {
            Some((
                EffectSource::Skill(a.skill.clone()),
                a.stance.as_ref()?.mods.clone(),
            ))
        });
        let others = step
            .strikes
            .iter()
            .filter(|s| s.by == unit.id && s.at != step.target)
            .map(|s| (s.at, s.forecast))
            .collect();
        Some(AttackOutlook {
            forecast: step.forecast,
            others,
            debuff,
            stance: art_stance.or(active_stance),
            post_move: active.map_or(0, |a| a.post_move),
            drain: active.is_some_and(|a| a.drain),
        })
    }

    /// The spell `spell` if `unit` has learned it and has a use left.
    fn castable(&self, unit: &Unit, spell: &SpellId) -> Result<&SpellDef, CommandError> {
        let def = self.known_spell(unit, spell)?;
        if unit.spells.uses_left(spell) == 0 {
            return Err(CommandError::NoUsesLeft {
                unit: unit.id,
                spell: spell.clone(),
            });
        }
        Ok(def)
    }

    /// Validates `unit` casting `spell` on unit `plan.target` from
    /// `plan.dest` (`plan.with` is the spell).
    fn plan_cast(
        &self,
        unit: &Unit,
        spell: &SpellId,
        plan: AttackPlan,
    ) -> Result<Step, CommandError> {
        let def = self.castable(unit, spell)?;
        let heal_power = match def.kind {
            SpellKind::Attack { .. } => return self.plan_attack(unit, plan),
            SpellKind::Heal { heal_power } => heal_power,
        };
        if let Some(skill) = plan.active {
            return Err(CommandError::WrongSkillKind(skill.clone()));
        }
        let (dest, target) = (plan.dest, plan.target);
        let other = self.living(target)?;
        if target == unit.id || !unit.faction.is_allied_to(other.faction) {
            return Err(CommandError::BadHealTarget(target));
        }
        let distance = Pos::manhattan(dest, other.pos);
        if !def.in_range(distance) {
            return Err(CommandError::OutOfRange { target, distance });
        }
        let missing = other.stats.hp - other.hp;
        if missing <= 0 {
            return Err(CommandError::FullHp(target));
        }
        let mag = unit
            .effective_stats(&self.tables.classes, &self.tables.items)
            .mag;
        let bonus = heal_bonus(&unit.usable_skills(&self.tables.classes, &self.tables.skills));
        Ok(Step::Heal {
            spell: spell.clone(),
            target,
            amount: heal_power
                .saturating_add(mag)
                .saturating_add(bonus)
                .clamp(0, missing),
        })
    }

    /// Validates `unit` casting `spell` on the tile `pos` from `dest`: the
    /// spell's terrain effect on an empty tile of its `from` terrain with
    /// no stored state, else a reaction of its element with the tile.
    fn plan_tile_cast(
        &self,
        unit: &Unit,
        dest: Pos,
        spell: &SpellId,
        pos: Pos,
    ) -> Result<Step, CommandError> {
        let def = self.castable(unit, spell)?;
        let effect = def.terrain_effect.as_ref();
        if effect.is_none() && !self.tables.terrain.elements.reacts(def.element) {
            return Err(CommandError::NoTerrainEffect(spell.clone()));
        }
        let from = *self
            .map
            .tiles
            .get(pos)
            .ok_or(CommandError::TileOffMap(pos))?;
        let distance = Pos::manhattan(dest, pos);
        if !def.in_range(distance) {
            return Err(CommandError::TileOutOfRange { pos, distance });
        }
        // The caster stands on `dest` once it has moved, not on its old tile.
        // A downed unit's tile is held too.
        let occupied = pos == dest
            || self.map.blocked.contains(&pos)
            || self.units.iter().any(|u| u.pos == pos && u.id != unit.id);
        let stored = self.map.states.states.contains_key(&pos);
        // A tile cast at a keg hits the keg (see *Powder kegs*).
        let keg = pos != dest && self.map.keg_at(pos).is_some();
        let changes = effect.filter(|e| e.from.contains(&from) && !occupied && !stored && !keg);
        if let Some(effect) = changes {
            return Ok(Step::Terrain {
                spell: spell.clone(),
                pos,
                from,
                effect: effect.clone(),
            });
        }
        if keg || (pos != dest && self.reacts_on(def.element, pos)) {
            return Ok(Step::React {
                spell: spell.clone(),
                pos,
            });
        }
        if occupied {
            return Err(CommandError::TileOccupied(pos));
        }
        Err(CommandError::WrongTerrain(pos))
    }

    /// Validates `unit` using item `index` on `target` from `dest`.
    fn plan_item(
        &self,
        unit: &Unit,
        dest: Pos,
        source: ItemSource,
        index: usize,
        target: UnitId,
    ) -> Result<Step, CommandError> {
        let items = match source {
            ItemSource::Pack => &self.pack.items,
            ItemSource::Carried => &unit.carried,
        };
        let item = items.get(index).ok_or(CommandError::NoItem {
            unit: unit.id,
            index,
        })?;
        let effect = match self.tables.items.get(item) {
            None => return Err(CommandError::UnknownItem(item.clone())),
            Some(ItemDef::Consumable(c)) => c.effect,
            Some(_) => return Err(CommandError::NotConsumable(item.clone())),
        };
        if target != unit.id {
            let other = self.living(target)?;
            if unit.faction.is_hostile_to(other.faction) || Pos::manhattan(dest, other.pos) != 1 {
                return Err(CommandError::BadItemTarget(target));
            }
        }
        Ok(Step::UseItem {
            source,
            index,
            item: item.clone(),
            effect,
            target,
        })
    }

    /// Works out `unit`'s shop visit at `dest` on copies.
    fn plan_shop(&self, unit: &Unit, dest: Pos, txns: &[ShopTxn]) -> Result<Step, CommandError> {
        let shop = self.shop_at(unit, dest)?;
        if txns.is_empty() {
            return Err(CommandError::NoTransactions);
        }
        let class = self.class_of(unit)?;
        let mut till = Till {
            unit: Unit {
                pos: dest,
                ..unit.clone()
            },
            gold: self.gold,
            pack: self.pack.clone(),
            stock: self.stock.clone(),
            events: Vec::new(),
        };
        for (i, txn) in txns.iter().enumerate() {
            till.apply(shop, class, &self.tables, txn)
                .map_err(|error| CommandError::Shop { txn: i, error })?;
        }
        Ok(Step::Shop(Box::new(till)))
    }

    /// Validates `unit` opening the chest at `dest`.
    fn plan_open(&self, unit: &Unit, dest: Pos) -> Result<Step, CommandError> {
        if unit.faction != Faction::Player {
            return Err(CommandError::PlayerOnly(unit.id));
        }
        let loot = self.map.chest(dest).ok_or(CommandError::NoChest(dest))?;
        if self.opened.contains(&dest) {
            return Err(CommandError::AlreadyOpened(dest));
        }
        if let Loot::Item(item) = loot
            && self.tables.items.get(item).is_none()
        {
            return Err(CommandError::UnknownItem(item.clone()));
        }
        Ok(Step::Open {
            pos: dest,
            loot: loot.clone(),
        })
    }

    /// The class of `unit`.
    fn class_of(&self, unit: &Unit) -> Result<&ClassDef, CommandError> {
        self.tables
            .classes
            .get(&unit.class)
            .ok_or_else(|| CommandError::UnknownClass(unit.class.clone()))
    }

    /// `unit` as the combat maths sees it, standing on `pos`, fighting with
    /// `with` (`None`: its equipped attack).
    fn combatant(
        &self,
        unit: &Unit,
        pos: Pos,
        with: Option<&Equipped>,
    ) -> Result<CombatantInput<'_>, CommandError> {
        let class = self.class_of(unit)?;
        let tile = *self
            .map
            .tiles
            .get(pos)
            .ok_or(CommandError::OffMap(unit.id))?;
        let terrain = self
            .tables
            .terrain
            .get(tile)
            .ok_or(CommandError::UnknownTerrain(pos))?;
        Ok(unit.combat_input(
            class,
            &self.tables.classes,
            &self.tables.items,
            &self.tables.spells,
            with,
            terrain,
        ))
    }

    /// Whether `unit` may seize from `dest`.
    fn check_seize(&self, unit: &Unit, dest: Pos) -> Result<(), CommandError> {
        match self.objective {
            Objective::Seize { pos, by_lord, .. }
                if pos == dest && unit.faction == Faction::Player && (unit.is_lord || !by_lord) =>
            {
                Ok(())
            }
            _ => Err(CommandError::CannotSeize),
        }
    }

    /// Whether `unit` may escape from `dest`.
    fn check_escape(&self, unit: &Unit, dest: Pos) -> Result<(), CommandError> {
        match self.objective.exit_area() {
            Some(area) if area.contains(dest) && unit.faction == Faction::Player => Ok(()),
            _ => Err(CommandError::CannotEscape),
        }
    }

    /// The living unit `id`, or why there is none.
    fn living(&self, id: UnitId) -> Result<&Unit, CommandError> {
        if let Some(unit) = self.unit(id) {
            Ok(unit)
        } else if self.fallen.iter().any(|u| u.id == id) {
            Err(CommandError::UnitFallen(id))
        } else if self.down.iter().any(|u| u.id == id) {
            Err(CommandError::UnitDown(id))
        } else if self.escaped.iter().any(|u| u.id == id) {
            Err(CommandError::UnitEscaped(id))
        } else {
            Err(CommandError::UnknownUnit(id))
        }
    }

    fn unit_mut(&mut self, id: UnitId) -> Option<&mut Unit> {
        self.units.iter_mut().find(|u| u.id == id)
    }

    /// Moves unit `id` along `path` (validated; its tile first), then lets
    /// the Overwatch stances react. Returns whether it may act: not if it
    /// was shot down (the battle judged then, as it may be over).
    fn walk(&mut self, id: UnitId, path: Vec<Pos>, events: &mut Vec<Event>) -> bool {
        let Some(&dest) = path.last().filter(|_| path.len() > 1) else {
            return true;
        };
        if let Some(u) = self.unit_mut(id) {
            u.pos = dest;
        }
        events.push(Event::UnitMoved { unit: id, path });
        if self.shock_on_arrival(id, dest, events) && self.unit(id).is_some_and(|u| u.hp <= 0) {
            self.remove_fallen(&[id], events);
            if let Some(outcome) = self.judge() {
                self.finish(outcome, events);
            }
            return false;
        }
        if !self.overwatch(id, events) {
            return true;
        }
        if let Some(outcome) = self.judge() {
            self.finish(outcome, events);
        }
        false
    }

    /// Carries out a validated `Act`: `path` ends at the unit's `dest`,
    /// where it changes `mount` (if any) before its action. Once it has
    /// acted, it can't get off or on until its next phase.
    fn act(
        &mut self,
        id: UnitId,
        (path, mount): (Vec<Pos>, Option<bool>),
        step: Step,
        events: &mut Vec<Event>,
    ) {
        let dest = path.last().copied();
        let lit = self.lit_kegs();
        if !self.walk_to_act(id, path, mount, events) {
            return;
        }
        let mut seized = false;
        let mut move_after = 0;
        let mut again = None;
        match step {
            Step::Wait => {}
            Step::Attack(attack) => (move_after, again) = self.attack(id, &attack, events),
            Step::Art(art) => self.use_action_art(id, &art, events),
            Step::Skill { active, effect } => {
                let award = SkillAward::of(&effect);
                let (helped, points) = self.skill_support(&effect);
                self.use_skill(id, &active, effect, events);
                self.award_skill(id, &award, events);
                for other in helped {
                    self.give_support(id, other, points, events);
                }
            }
            Step::Heal {
                spell,
                target,
                amount,
            } => self.heal(id, &spell, target, amount, events),
            Step::Terrain {
                spell,
                pos,
                from,
                effect,
            } => {
                self.cast_on_tile(id, &spell, pos, from, &effect, events);
            }
            Step::React { spell, pos } => self.cast_reaction(id, &spell, pos, events),
            Step::UseItem {
                source,
                index,
                item,
                effect,
                target,
            } => self.use_item(id, (source, index), item, effect, target, events),
            Step::Seize => {
                if let Some(pos) = dest {
                    events.push(Event::Seized { unit: id, pos });
                }
                seized = true;
            }
            Step::Escape => {
                if let Some(i) = self.units.iter().position(|u| u.id == id) {
                    let mut unit = self.units.remove(i);
                    unit.acted = true;
                    self.escaped.push(unit);
                    events.push(Event::UnitEscaped { unit: id });
                }
            }
            Step::Shop(till) => self.visit_shop(id, *till, events),
            Step::Open { pos, loot } => self.open(id, pos, loot, events),
            Step::Evacuate(pos) => self.evacuate(id, pos, events),
            Step::Kick(pos) => self.kick(id, pos, events),
        }
        // The kegs: an enemy action burns their fuses, then any at 0 go
        // off (see *Powder kegs*). The unit may fall to a blast.
        self.after_action(&lit, events);
        // Unbroken Stride: the target fell to the user's strikes, so the
        // user acts again instead of moving after its attack.
        // A raider offered a move after its attack burns where that move
        // ends instead (its action ends there).
        let moves_on = self
            .unit(id)
            .is_some_and(|u| !self.move_after_paths(u, move_after).is_empty());
        if !moves_on {
            self.raid(id, events);
        }
        let outcome = if seized {
            Some(Outcome::Victory)
        } else {
            self.judge()
        };
        if outcome.is_none() {
            self.offer_move_after(id, move_after, events);
        }
        let waits = self.pending_move.is_some();
        if let Some(art) = again.filter(|_| outcome.is_none()) {
            self.act_again(id, art, events);
        } else if let Some(u) = self.unit_mut(id) {
            u.acted = true;
            if !waits {
                events.push(Event::UnitActed { unit: id });
            }
        }
        if let Some(outcome) = outcome {
            // A win in the player phase ends it too (Nick).
            if outcome == Outcome::Victory && self.phase == Phase::Player {
                self.support_adjacent(events);
            }
            self.finish(outcome, events);
        }
    }

    /// Carries out unit `id`'s validated shop visit, worked out on copies
    /// (`till`).
    fn visit_shop(&mut self, id: UnitId, till: Till, events: &mut Vec<Event>) {
        if let Some(u) = self.unit_mut(id) {
            // An Overwatch shot may have hurt it since the visit was
            // worked out.
            let hp = u.hp;
            *u = till.unit;
            u.hp = hp;
        }
        self.gold = till.gold;
        self.pack = till.pack;
        self.stock = till.stock;
        events.extend(till.events);
    }

    /// Carries out unit `id`'s validated combat (see the module docs for the
    /// order of events). Returns how far it may move after it, and
    /// Unbroken Stride's art if the unit acts again instead.
    fn attack(
        &mut self,
        id: UnitId,
        attack: &AttackStep,
        events: &mut Vec<Event>,
    ) -> (u32, Option<ArtId>) {
        let target = attack.target;
        let with = attack.with.clone();
        if self
            .unit(id)
            .is_some_and(|u| u.loadout.equipped.as_ref() != Some(&with))
        {
            self.equip(id, with.clone(), events);
        }
        let broke = match (&attack.active, &attack.art) {
            (Some(active), _) => self.pay(id, active, events),
            (None, Some(art)) => self.commit_art(id, art, events),
            (None, None) => None,
        };
        if let Equipped::Spell(spell) = with {
            events.push(Event::SpellCast {
                unit: id,
                spell,
                target: CastTarget::Unit(target),
            });
        }
        let (dealt, clashes) = self.fight(id, attack, events);
        if let Some(active) = &attack.active {
            self.after_strike(id, active, dealt, events);
        }
        events.extend(broke);
        // The art's strikes have no counter, so only the units they strike
        // can fall to them.
        let struck = attack.strikes.iter().map(|s| s.at);
        let order: Vec<UnitId> = core::iter::once(target).chain(struck).chain([id]).collect();
        self.remove_fallen(&order, events);
        for clash in &clashes {
            self.award_combat(clash, events);
        }
        // Whoever was attacked: the target, then each unit an art struck.
        let attacked = clashes.iter().map(|clash| clash.units[1]);
        let fighters: Vec<UnitId> = core::iter::once(id).chain(attacked).collect();
        self.support_fighters(&fighters, events);
        match self.strode(id, target, attack.art.as_ref()) {
            Some(art) => (0, Some(art)),
            None => (attack.move_after, None),
        }
    }

    /// Carries out unit `id`'s validated heal of `target` by `amount` with
    /// `spell`, then its award and the pair's support points.
    fn heal(
        &mut self,
        id: UnitId,
        spell: &SpellId,
        target: UnitId,
        amount: StatValue,
        events: &mut Vec<Event>,
    ) {
        events.push(Event::SpellCast {
            unit: id,
            spell: spell.clone(),
            target: CastTarget::Unit(target),
        });
        if let Some(t) = self.unit_mut(target) {
            t.hp += amount;
            events.push(Event::Healed { target, amount });
        }
        self.spend_spell(id, spell, events);
        let exp = progression::exp_for_heal();
        self.award(id, exp, progression::ACTION_CP, events);
        let points = self.tables.supports.rules.points.heal;
        self.give_support(id, target, points, events);
    }

    /// Opens the chest at `pos` (validated) for unit `id`.
    fn open(&mut self, id: UnitId, pos: Pos, loot: Loot, events: &mut Vec<Event>) {
        self.opened.insert(pos);
        events.push(Event::ChestOpened {
            unit: id,
            pos,
            loot: loot.clone(),
        });
        self.gain_loot(loot, events);
    }

    /// Gives the party `loot` (a chest's, a house's reward): gold (then
    /// [`Event::GoldChanged`]), a consumable into the pack, equipment into
    /// the stock. Its item is known (checked by `plan_open` and content).
    fn gain_loot(&mut self, loot: Loot, events: &mut Vec<Event>) {
        match loot {
            Loot::Gold(n) => {
                self.gold = self.gold.saturating_add(n);
                events.push(Event::GoldChanged { gold: self.gold });
            }
            Loot::Item(item) => {
                if self.tables.items.consumable(&item).is_some() {
                    self.pack.gain(item);
                } else {
                    let _ = shop::add_to_stock(&mut self.stock, &self.tables.items, &item);
                }
            }
        }
    }

    /// Equips `equipped` on unit `id` (already validated).
    fn equip(&mut self, id: UnitId, equipped: Equipped, events: &mut Vec<Event>) {
        if let Some(u) = self.unit_mut(id) {
            u.loadout.equipped = Some(equipped.clone());
            events.push(Event::Equipped { unit: id, equipped });
        }
    }

    /// Carries out unit `id`'s validated tile cast of `spell` on `pos` (now
    /// `from`), then its award.
    fn cast_on_tile(
        &mut self,
        id: UnitId,
        spell: &SpellId,
        pos: Pos,
        from: TerrainId,
        effect: &TerrainEffect,
        events: &mut Vec<Event>,
    ) {
        self.begin_tile_cast(id, spell, pos, events);
        self.set_terrain(pos, from, effect.to, events);
        // Ice over water: what melts back if the ice does.
        let formed = self.tables.terrain.elements.terrains.get(&effect.to);
        if formed.is_some_and(|t| t.over.contains(&from)) {
            self.map.states.under.insert(pos, from);
        }
        if let EffectDuration::UntilCastersNextPhase { then, damage } = effect.lasts
            && let Some(u) = self.unit(id)
        {
            self.burning.push(Burning {
                pos,
                phase: Phase::of(u.faction),
                then,
                damage,
            });
        }
        self.spend_spell(id, spell, events);
        self.award_tile_cast(id, events);
    }

    /// The award of unit `id`'s tile cast: as a heal's (`magic.md`).
    fn award_tile_cast(&mut self, id: UnitId, events: &mut Vec<Event>) {
        let exp = progression::exp_for_tile_cast();
        self.award(id, exp, progression::ACTION_CP, events);
    }

    /// Carries out unit `id`'s validated reacting tile cast of `spell` on
    /// `pos`: the reaction of the spell's element, by the table, whose
    /// power is the spell's might. Units it felled leave the map. Then its
    /// award.
    fn cast_reaction(&mut self, id: UnitId, spell: &SpellId, pos: Pos, events: &mut Vec<Event>) {
        self.begin_tile_cast(id, spell, pos, events);
        let def = self.tables.spells.get(spell);
        let element = def.map_or(Element::None, |d| d.element);
        let power = def.and_then(SpellDef::weapon_stats).map_or(0, |w| w.might);
        if let Some(u) = self.unit(id) {
            let hit = elements::Hit {
                element,
                side: Phase::of(u.faction),
                from: u.pos,
                power,
            };
            let hurt = self.react(pos, hit, events);
            self.remove_fallen(&hurt, events);
            if self.map.keg_at(pos).is_some() {
                self.hit_keg(pos, element, events);
            }
        }
        self.spend_spell(id, spell, events);
        self.award_tile_cast(id, events);
    }

    /// A tile cast's start: the spell is equipped if it is an attack spell
    /// ([`Event::Equipped`] if that changed), then [`Event::SpellCast`].
    fn begin_tile_cast(&mut self, id: UnitId, spell: &SpellId, pos: Pos, events: &mut Vec<Event>) {
        let with = Equipped::Spell(spell.clone());
        let equip = self
            .tables
            .spells
            .get(spell)
            .is_some_and(SpellDef::is_attack)
            && self
                .unit(id)
                .is_some_and(|u| u.loadout.equipped.as_ref() != Some(&with));
        if equip {
            self.equip(id, with, events);
        }
        events.push(Event::SpellCast {
            unit: id,
            spell: spell.clone(),
            target: CastTarget::Tile(pos),
        });
    }

    /// Changes the terrain at `pos` (on the map, now `from`) to `to`, with its
    /// event.
    fn set_terrain(&mut self, pos: Pos, from: TerrainId, to: TerrainId, events: &mut Vec<Event>) {
        if let Some(tile) = self.map.tiles.get_mut(pos) {
            *tile = to;
            events.push(Event::TerrainChanged { pos, from, to });
        }
    }

    /// Burns out the tiles the current phase's side set burning, in the
    /// order they were set, burning whoever stands on them first.
    fn burn_out(&mut self, events: &mut Vec<Event>) {
        let phase = self.phase;
        let (due, mut left): (Vec<Burning>, Vec<Burning>) = core::mem::take(&mut self.burning)
            .into_iter()
            .partition(|b| b.phase == phase);
        // Oil on the fire: it burns another round.
        let (longer, done): (Vec<Burning>, Vec<Burning>) =
            due.into_iter().partition(|b| self.burns_on(b.pos));
        left.extend(longer);
        self.burning = left;
        for b in done {
            if let Some(u) = self.units.iter_mut().find(|u| u.pos == b.pos) {
                let amount = b.damage.clamp(0, (u.hp - 1).max(0));
                u.hp -= amount;
                events.push(Event::BurnDamage {
                    unit: u.id,
                    pos: b.pos,
                    amount,
                });
            }
            if let Some(&from) = self.map.tiles.get(b.pos) {
                self.set_terrain(b.pos, from, b.then, events);
            }
        }
    }

    /// Spends one use of `spell` by unit `id` (on the map), with its event.
    fn spend_spell(&mut self, id: UnitId, spell: &SpellId, events: &mut Vec<Event>) {
        if let Some(uses_left) = self.unit_mut(id).and_then(|u| u.spells.spend(spell)) {
            events.push(Event::SpellUsesChanged {
                unit: id,
                spell: spell.clone(),
                uses_left,
            });
        }
    }

    /// Uses up item `index` of unit `id`'s source (validated) on `target`.
    fn use_item(
        &mut self,
        id: UnitId,
        (source, index): (ItemSource, usize),
        item: ItemId,
        effect: ConsumableEffect,
        target: UnitId,
        events: &mut Vec<Event>,
    ) {
        match source {
            ItemSource::Pack => {
                self.pack.items.remove(index);
            }
            ItemSource::Carried => {
                if let Some(u) = self.unit_mut(id) {
                    u.carried.remove(index);
                }
            }
        }
        events.push(Event::ItemUsed {
            unit: id,
            item,
            target,
        });
        if let Some(t) = self.unit_mut(target) {
            let max = t.stats.hp;
            let healed = match effect {
                ConsumableEffect::Heal(amount) => t.hp.saturating_add(amount.max(0)).min(max),
                ConsumableEffect::HealFull => max,
            }
            .max(t.hp);
            let amount = healed - t.hp;
            t.hp = healed;
            events.push(Event::Healed { target, amount });
        }
        let points = self.tables.supports.rules.points.item;
        self.give_support(id, target, points, events);
    }

    /// Plays out `attacker`'s validated combat: the combat (none for an
    /// area art), spell uses, an art's debuff, the art's strikes at units,
    /// then weapon EXP. Returns the HP each side's strikes removed:
    /// `[attacker, defender]` (the art's strikes included), and the tally
    /// of each combat of the attacker's (one per strike at a unit).
    /// Whoever fell is still on the map (see [`Self::remove_fallen`]).
    fn fight(
        &mut self,
        attacker: UnitId,
        step: &AttackStep,
        events: &mut Vec<Event>,
    ) -> ([StatValue; 2], Vec<Tally>) {
        let defender = step.target;
        let mut clashes = Vec::new();
        let mut tally = Tally::none([attacker, defender]);
        if step.fights() {
            tally = self.clash(attacker, defender, step.forecast, events);
            clashes.push(tally);
            for ((id, spell), struck) in [attacker, defender]
                .into_iter()
                .zip(&step.arms.spells)
                .zip(tally.struck)
            {
                if let Some(spell) = spell.as_ref().filter(|_| struck > 0) {
                    self.spend_spell(id, spell, events);
                }
            }
            if let Some(art) = step.art.as_ref().filter(|_| tally.hits[0] > 0) {
                self.debuff(defender, art, events);
            }
        }
        let standing = |s: &Self, id| s.unit(id).is_some_and(|u| u.hp > 0);
        for strike in &step.strikes {
            if ![attacker, strike.by, strike.at]
                .iter()
                .all(|&id| standing(self, id))
            {
                continue;
            }
            let t = self.clash(strike.by, strike.at, strike.forecast, events);
            // An ally's strike (Chain Strike) is no combat of the attacker's:
            // only its damage counts, for the attacker's weapon EXP.
            tally.dealt[0] += t.dealt[0];
            if strike.by == attacker {
                tally.struck[0] += t.struck[0];
                tally.hits[0] += t.hits[0];
                clashes.push(t);
            }
        }
        let used_art = [step.art.is_some(), false];
        let exp = [0, 1].map(|i| {
            self.tables.items.rules.weapon_exp(
                tally.struck[i],
                tally.hits[i],
                tally.dealt[i],
                used_art[i],
            )
        });
        for ((id, kind), amount) in [attacker, defender]
            .into_iter()
            .zip(step.arms.kinds)
            .zip(exp)
        {
            if let Some(kind) = kind {
                self.gain_weapon_exp(id, kind, amount, events);
            }
        }
        (tally.dealt, clashes)
    }

    /// Resolves one combat of `attacker` against `defender` with `forecast`
    /// and the battle's RNG, sets both units' HP and emits
    /// [`Event::CombatResolved`]. Returns what each side's strikes did.
    fn clash(
        &mut self,
        attacker: UnitId,
        defender: UnitId,
        mut forecast: Forecast,
        events: &mut Vec<Event>,
    ) -> Tally {
        let elements = [attacker, defender].map(|id| self.attack_element(id));
        if let (Some(a), Some(d)) = (self.unit(attacker), self.unit(defender)) {
            forecast.reactions = arts::reactions(a, d, None, &forecast);
            self.set_boosts([(a, a.pos), (d, d.pos)], elements, &mut forecast);
        }
        let hp = |s: &Self, id| {
            s.unit(id)
                .map_or(CombatHp { current: 0, max: 0 }, |u| CombatHp {
                    current: u.hp,
                    max: u.stats.hp,
                })
        };
        let (a, d) = (hp(self, attacker), hp(self, defender));
        let outcome = resolve(
            &self.tables.items.combat_rules(),
            &forecast,
            a,
            d,
            &mut self.rng,
        );
        for (id, left) in [
            (attacker, outcome.attacker_hp),
            (defender, outcome.defender_hp),
        ] {
            if let Some(u) = self.unit_mut(id) {
                u.hp = left;
            }
        }
        let tally = Tally::of(&outcome, [attacker, defender], [a.current, d.current]);
        let deflected = outcome.clone();
        events.push(Event::CombatResolved {
            attacker,
            defender,
            forecast,
            outcome,
        });
        self.end_deflects([attacker, defender], &deflected, events);
        self.react_to_hits([attacker, defender], elements, &deflected, events);
        tally
    }

    /// The element of unit `id`'s equipped attack (`None` without one).
    fn attack_element(&self, id: UnitId) -> Element {
        self.unit(id)
            .and_then(|u| self.combatant(u, u.pos, None).ok())
            .and_then(|c| c.weapon.map(|w| w.element))
            .unwrap_or(Element::None)
    }

    /// Moves the units of `ids` at 0 HP to the fallen, in that order, or
    /// to the down if they can't be killed (their tiles blocked).
    fn remove_fallen(&mut self, ids: &[UnitId], events: &mut Vec<Event>) {
        for &id in ids {
            if let Some(i) = self.units.iter().position(|u| u.id == id && u.hp <= 0) {
                let mut unit = self.units.remove(i);
                if unit.defeat == Defeat::GoesDown {
                    unit.acted = true;
                    self.map.blocked.insert(unit.pos);
                    self.down.push(unit);
                    events.push(Event::UnitDowned { unit: id });
                } else {
                    self.fallen.push(unit);
                    events.push(Event::UnitFell { unit: id });
                }
            }
        }
    }

    /// Gives unit `id`, if still standing, `amount` weapon EXP in `kind`.
    fn gain_weapon_exp(
        &mut self,
        id: UnitId,
        kind: WeaponKind,
        amount: u32,
        events: &mut Vec<Event>,
    ) {
        if amount == 0 {
            return;
        }
        let tables = self.tables.clone();
        let Some(unit) = self.unit_mut(id).filter(|u| u.hp > 0) else {
            return;
        };
        let Some(max) = tables
            .classes
            .get(&unit.class)
            .and_then(|c| c.weapon(kind))
            .map(|w| w.max)
        else {
            return;
        };
        let rank_up = unit.gain_weapon_exp(kind, amount, max, &tables.items.rules);
        events.push(Event::WeaponExpGained {
            unit: id,
            kind,
            amount,
        });
        if let Some(rank) = rank_up {
            events.push(Event::WeaponRankUp {
                unit: id,
                kind,
                rank,
            });
        }
    }

    /// Ends the current phase and starts the next one that isn't skipped,
    /// ending turns on the way. A turn can't pass without a phase starting:
    /// the Player phase always has units (no player units is a defeat), so
    /// at most [`Phase::ALL`]`.len()` slots are visited.
    fn end_phase(&mut self, events: &mut Vec<Event>) {
        self.expire_marks(events);
        if self.phase == Phase::Player {
            self.support_adjacent(events);
        }
        for _ in Phase::ALL {
            if self.phase.ends_turn() {
                if let Some(outcome) = self.end_of_turn() {
                    self.finish(outcome, events);
                    return;
                }
                self.turn += 1;
            }
            self.phase = self.phase.next();
            if self.start_phase(events) {
                return;
            }
        }
    }

    /// Starts the current phase (see the module docs). Returns `false` if it
    /// is skipped: no units of its factions, even after arrivals. A skipped
    /// phase still burns out its tiles (their only events).
    fn start_phase(&mut self, events: &mut Vec<Event>) -> bool {
        self.burn_out(events);
        self.expire_states(events);
        self.expire_effects(events);
        let phase = self.phase;
        for u in self
            .units
            .iter_mut()
            .filter(|u| Phase::of(u.faction) == phase)
        {
            u.acted = false;
            u.mount.locked = false;
        }
        let arrived = self.arrive();
        if !self.units.iter().any(|u| Phase::of(u.faction) == phase) {
            return false;
        }
        if !arrived.is_empty() {
            events.push(Event::UnitsArrived { units: arrived });
        }
        events.push(Event::PhaseStarted {
            turn: self.turn,
            phase,
        });
        true
    }

    /// Places the current phase's due reinforcements whose tiles are free,
    /// already done. Returns their ids.
    fn arrive(&mut self) -> Vec<UnitId> {
        let mut arrived = Vec::new();
        let mut waiting = Vec::new();
        for r in core::mem::take(&mut self.pending) {
            let due = r.turn <= self.turn && Phase::of(r.unit.faction) == self.phase;
            let free =
                !self.map.blocks(r.unit.pos) && !self.units.iter().any(|u| u.pos == r.unit.pos);
            if due && free {
                let mut unit = r.unit;
                unit.acted = true;
                arrived.push(unit.id);
                self.units.push(unit);
            } else {
                waiting.push(r);
            }
        }
        self.pending = waiting;
        arrived
    }

    /// Whether the battle has a beast, on the map or still to come: else its
    /// Beast phase's slot is always skipped
    /// ([`TimedEffect::debuff_until`](crate::skill::TimedEffect::debuff_until)).
    fn has_beasts(&self) -> bool {
        let to_come = self.pending.iter().map(|r| &r.unit);
        let mut all = self.units.iter().chain(to_come);
        all.any(|u| u.faction == Faction::Beast)
    }

    /// The outcome decided by the units alone: defeat first, then the
    /// objective. Turn-based results are [`Self::end_of_turn`]'s.
    fn judge(&self) -> Option<Outcome> {
        let lord_fell = self
            .fallen
            .iter()
            .any(|u| u.faction == Faction::Player && u.is_lord);
        let side_left = |f| self.units.iter().any(|u| u.faction == f);
        let players_left = side_left(Faction::Player);
        if lord_fell || (!players_left && self.escaped.is_empty()) || self.village_failed() {
            return Some(Outcome::Defeat);
        }
        let won = match self.objective {
            Objective::Rout { .. } => !side_left(Faction::Enemy),
            Objective::DefeatUnit { unit, .. } => self.is_defeated(unit),
            Objective::Escape { .. } => !players_left,
            Objective::WayDown { .. } => !players_left || !side_left(Faction::Enemy),
            Objective::Seize { .. } | Objective::Survive { .. } => false,
        };
        won.then_some(Outcome::Victory)
    }

    /// The outcome decided as the current turn's last phase ends.
    fn end_of_turn(&self) -> Option<Outcome> {
        match self.objective {
            Objective::Survive { turns } | Objective::WayDown { count: turns, .. } => {
                (self.turn == turns).then_some(Outcome::Victory)
            }
            other => (other.turn_limit() == Some(self.turn)).then_some(Outcome::Defeat),
        }
    }

    fn finish(&mut self, outcome: Outcome, events: &mut Vec<Event>) {
        if outcome == Outcome::Victory {
            self.share_exp_pool(events);
            self.flee(events);
            self.reward_village(events);
        }
        self.outcome = Some(outcome);
        if self.caved_in() {
            events.push(Event::CaveIn);
        }
        events.push(Event::BattleEnded { outcome });
    }

    /// On a won [`Objective::DefeatUnit`] whose leftovers flee: the enemies
    /// still on the map leave it, into [`Self::fled`]. A beast never flees
    /// (no retreat, ticket 0087): it stays.
    fn flee(&mut self, events: &mut Vec<Event>) {
        let Objective::DefeatUnit {
            leftovers: Leftovers::Flee,
            ..
        } = self.objective
        else {
            return;
        };
        let (fled, stay) = core::mem::take(&mut self.units)
            .into_iter()
            .partition(|u: &Unit| u.faction == Faction::Enemy);
        self.units = stay;
        self.fled = fled;
        if !self.fled.is_empty() {
            let units = self.fled.iter().map(|u| u.id).collect();
            events.push(Event::Fled { units });
        }
    }

    /// Gives unit `id`, if on the map (the fallen are gone by now), `exp`
    /// EXP and `cp` class points if it is a player unit, or puts `exp` in
    /// the EXP pool if it is an ally.
    fn award(&mut self, id: UnitId, exp: u32, cp: ClassPoints, events: &mut Vec<Event>) {
        let Some(unit) = self.units.iter_mut().find(|u| u.id == id) else {
            return;
        };
        match unit.faction {
            Faction::Player => {
                let classes = &self.tables.classes;
                let exp = progression::paced_exp(classes, unit.level, exp);
                events.extend(progression::grant_exp(unit, exp, classes, &mut self.rng));
                let skills = &self.tables.skills;
                events.extend(progression::grant_class_points(unit, cp, classes, skills));
                unit.fill_new_uses(classes, &self.tables.spells, skills);
            }
            Faction::Ally => self.exp_pool = self.exp_pool.saturating_add(exp),
            Faction::Enemy | Faction::Neutral | Faction::Beast => {}
        }
    }

    /// Unit EXP and class points for both sides of one combat: each side
    /// still standing that struck, attacker first.
    fn award_combat(&mut self, tally: &Tally, events: &mut Vec<Event>) {
        for me in 0..2 {
            let (id, other) = (tally.units[me], tally.units[1 - me]);
            let (Some(unit), Some(target)) = (self.unit(id), self.any_unit(other)) else {
                continue;
            };
            if tally.struck[me] == 0 {
                continue;
            }
            let result = if tally.killed[me] {
                CombatResult::Killed
            } else if tally.dealt[me] > 0 {
                CombatResult::Damaged
            } else {
                CombatResult::NoDamage
            };
            let boss = target.role == Role::Boss;
            let exp = progression::exp_for_combat(unit.level, target.level, result, boss);
            let cp = progression::cp_for_combat(result == CombatResult::Killed);
            self.award(id, exp, cp, events);
        }
    }

    /// Unit EXP and class points for unit `id`'s non-combat active: the
    /// higher of the active's award, a heal's (if it healed) and a kill's
    /// for each hostile unit it felled; CP for the action, plus a kill's if
    /// it felled one (Nick).
    fn award_skill(&mut self, id: UnitId, award: &SkillAward, events: &mut Vec<Event>) {
        let Some(user) = self.unit(id) else {
            return;
        };
        let mut exp = progression::exp_for_active_skill();
        if award.healed {
            exp = exp.max(progression::exp_for_heal());
        }
        let mut felled = false;
        for &victim in &award.pushed {
            let Some(v) = self.defeated(victim) else {
                continue;
            };
            if !user.faction.is_hostile_to(v.faction) {
                continue;
            }
            let boss = v.role == Role::Boss;
            let kill = progression::exp_for_combat(user.level, v.level, CombatResult::Killed, boss);
            exp = exp.max(kill);
            felled = true;
        }
        let kill_cp = if felled { progression::KILL_CP } else { 0 };
        self.award(id, exp, progression::ACTION_CP + kill_cp, events);
    }

    /// The unit `id`: on the map, fallen, down, escaped or fled.
    fn any_unit(&self, id: UnitId) -> Option<&Unit> {
        self.unit(id).or_else(|| {
            let gone = self.fallen.iter().chain(&self.down).chain(&self.escaped);
            let mut gone = gone.chain(&self.fled);
            gone.find(|u| u.id == id)
        })
    }

    /// The unit `id` if it was defeated: fallen (or retreated) or down.
    fn defeated(&self, id: UnitId) -> Option<&Unit> {
        self.fallen.iter().chain(&self.down).find(|u| u.id == id)
    }

    /// Whether unit `id` was defeated: fallen (or retreated) or down.
    pub fn is_defeated(&self, id: UnitId) -> bool {
        self.defeated(id).is_some()
    }

    /// Shares the EXP pool out among the player units on the map or
    /// escaped below the level cap: `pool / count` each (remainder lost),
    /// in unit order, then escape order.
    fn share_exp_pool(&mut self, events: &mut Vec<Event>) {
        let pool = core::mem::take(&mut self.exp_pool);
        let cap = self.tables.classes.level_cap;
        let eligible = |u: &Unit| u.faction == Faction::Player && u.level < cap;
        let standing = self.units.iter().chain(&self.escaped);
        let count = standing.filter(|u| eligible(u)).count();
        // No one to share with: the pool is lost. A share of 0 gives nothing.
        let Some(share) = u32::try_from(count).ok().and_then(|n| pool.checked_div(n)) else {
            return;
        };
        let classes = &self.tables.classes;
        let standing = self.units.iter_mut().chain(&mut self.escaped);
        for unit in standing.filter(|u| eligible(u)) {
            let exp = progression::paced_exp(classes, unit.level, share);
            events.extend(progression::grant_exp(unit, exp, classes, &mut self.rng));
            unit.fill_new_uses(classes, &self.tables.spells, &self.tables.skills);
        }
    }
}

/// The battle as the engine's generic code sees it (history and replay;
/// ADR-0063 §6): the battle's own methods. The turn loop, phases and
/// rules stay here.
impl TurnRules for BattleState {
    type Command = Command;
    type Event = Event;
    type Error = CommandError;
    type Outcome = Outcome;

    fn check(&self, command: &Command) -> Result<(), CommandError> {
        BattleState::check(self, command)
    }

    fn apply(&mut self, command: &Command) -> Result<Vec<Event>, CommandError> {
        BattleState::apply(self, command)
    }

    /// [`legal_commands`](crate::legal_commands), which leaves out shop
    /// visits of two or more transactions.
    fn legal_commands(&self) -> Vec<Command> {
        crate::legal::legal_commands(self)
    }

    fn outcome(&self) -> Option<Outcome> {
        BattleState::outcome(self)
    }
}

/// Whose move it is, for the engine's bot loop: the phase being played.
impl Sides for BattleState {
    type Side = Phase;

    fn side_to_move(&self) -> Phase {
        BattleState::phase(self)
    }

    fn turn(&self) -> u32 {
        BattleState::turn(self)
    }
}

/// How far [`BattleState::threat_forecast`] looks for a tile in range.
const THREAT_FORECAST_REACH: u32 = 5;

/// The copy a playtest bot plans on (ADR-0033, ticket 0506): the battle
/// with fresh luck ([`BattleState::reseed_luck`]) and without the
/// reinforcements that haven't arrived
/// ([`BattleState::drop_pending_reinforcements`]), since no bot knows
/// about them. Nothing else is hidden: every unit on the map is in plain
/// sight of both sides. Waiting units aren't on the map, so removing them
/// leaves the legal commands as they were. For the bots only; the game
/// never makes one.
impl Determinize for BattleState {
    fn determinize(&self, _side: Phase, seed: u64) -> Self {
        let mut copy = self.clone();
        copy.reseed_luck(seed);
        copy.drop_pending_reinforcements();
        copy
    }
}

/// What a non-combat active did that its award depends on.
struct SkillAward {
    /// It healed someone (Sanctuary).
    healed: bool,
    /// Units a push may have felled (Shove): the pushed unit and the unit
    /// it hit.
    pushed: Vec<UnitId>,
}

impl SkillAward {
    fn of(effect: &SkillStep) -> SkillAward {
        match effect {
            SkillStep::Buff { .. } => SkillAward {
                healed: false,
                pushed: vec![],
            },
            SkillStep::Heal { heals } => SkillAward {
                healed: !heals.is_empty(),
                pushed: vec![],
            },
            SkillStep::Push { target, struck, .. } => SkillAward {
                healed: false,
                pushed: core::iter::once(*target).chain(*struck).collect(),
            },
        }
    }
}

/// What each side's strikes did in a combat: `[attacker, defender]`.
#[derive(Clone, Copy)]
struct Tally {
    /// The two units.
    units: [UnitId; 2],
    /// Strikes made.
    struck: [usize; 2],
    /// Strikes that hit.
    hits: [usize; 2],
    /// HP removed (Absorb healing doesn't count).
    dealt: [StatValue; 2],
    /// Whether each side's strike took the other to 0 HP.
    killed: [bool; 2],
}

impl Tally {
    /// No strikes between `units`.
    fn none(units: [UnitId; 2]) -> Tally {
        Tally {
            units,
            struck: [0; 2],
            hits: [0; 2],
            dealt: [0; 2],
            killed: [false; 2],
        }
    }

    /// The tally of `outcome` between `units`, given their HP going in.
    fn of(outcome: &CombatOutcome, units: [UnitId; 2], hp_before: [StatValue; 2]) -> Tally {
        // HP before each strike: [attacker, defender].
        let mut hp = hp_before;
        let mut t = Tally::none(units);
        for s in &outcome.strikes {
            let (me, target) = match s.by {
                Side::Attacker => (0, 1),
                Side::Defender => (1, 0),
            };
            t.struck[me] += 1;
            t.hits[me] += usize::from(s.hit);
            if !s.healed {
                t.dealt[me] += (hp[target] - s.target_hp_after).max(0);
            }
            hp[target] = s.target_hp_after;
            if hp[target] <= 0 {
                t.killed[me] = true;
            }
        }
        t
    }
}

mod actions;
mod arts;
mod elements;
mod kegs;
mod marks;
mod mount;
mod sight;
mod skills;
mod supports;
mod triggers;
mod village;

pub use actions::ActionKind;
use arts::{ArtStrike, ArtUse, check_arts_allowed};
pub use arts::{AttackPreview, PlannedMove, StrikePreview};
pub use marks::ReactionPreview;
pub use sight::{Amount, Compass, HINT_REACH, Hint, Nearness, SIGHT_RADIUS, centre, in_sight};
pub use skills::StatCard;
use skills::{ActiveUse, AttackPlan, Fight, SkillStep};
pub use triggers::{GameMode, TileRect, Trigger, TriggerWhen, Who};
pub(crate) use village::burns;
pub use village::{HouseState, Village, VillageGoal};

#[cfg(test)]
pub(crate) mod tests;
