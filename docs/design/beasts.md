# Legendary beasts: hunts, parts and breaks

Decided: 2026-11-30
Source: ticket 0087

The legendary beasts hide at the bottom of dungeon delves
(0088, `delves.md`), the enemy army hunts them too, and each
is fought once, as a raid with breakable parts. What they are in the
story is in the private repository's `story/design/beasts.md`; nothing of
it goes here. Forging their materials is in
[`weapons-and-items.md`](weapons-and-items.md), *Forging*, and the bot
that checks forging can't break the balance is in
[`playtest-bots.md`](playtest-bots.md), *The grinder bot*.

Everything marked *tunable* is a starting value; *the agent's starting
rule* fills a gap Nick's answers didn't cover, and he may veto it.
Unmarked rules are Nick's.

## Nick's words

The idea (2026-11-16, the end of the storefront-hook search):

> "rather than making it like one per act it can be more like legendary
> pokemon, where they're hidden in a dungeon, and the reward for making
> it to the end, and then its an epic battle. kinda combines raid boss +
> this idea + mystery dungeon. And probably the enemy army is also
> trying to track these mythical beasts or smth. Granted if our story
> doesnt revolve around dragons or there's no room for it in the arcs or
> beats I dont wanna totally rewrite it but if there is room for
> something like this, maybe adjusted to something else then I think its
> ok"

The concept, approved the same day: "this all sounds pretty good". On
the forecast's part bar ("Claw 14/20 → 5/20 · If broken: Claw Sweep gone
· Drops Rime Shard"): "sounds good".

On crafting and balance (2026-11-16):

> "we shouldnt go overboard with [traits] or else we turn from SRPG to
> looter"

> "I do wanna be aware of the reward vs balancing. if we require a minmax
> build the game becomes grindy which stalls the SRPG flow. If we don't
> require a minmax build then the game gets bloated numbers if a player
> does grind. So we need gated progression gates like you cannot get
> tier 3 weps super early or smth. I think monhun gates this behind
> hunter rank we can prob gate based on act/chapter like we're doing w
> steel or plan to"

Ticket 0087, 2026-11-30 (asked with mockups in the picture look and a
19-second animation of a lair fight):

> **What the beasts are in the story** (picked the dead gods' pieces,
> with a reason the villain needs them): "B seems best but keep in mind
> all is subject to change as a human writer joins the project so really
> lets hammer more the gameplay details than the lore implications atm.
> We can keep B but keep it less rigid."
>
> **Aiming at a part** (shown a tile per part, a part list, and the side
> you attack from): "tile = part but some way of outlining the different
> parts without the immersion breaking floating text currently shown,
> like different sectioned red parts maybe". Of five outline looks: "I
> like 3 best but mock it with the move/attack overlay as if you're
> selecting a unit to attack a part". Over the game's real ranges: "are
> you sure the colors and style of the ranges is correct? we updated
> recently. pls double check for the right mockup", then "the ranges and
> the boss' sections are too similar in color I think we need to think
> more about how to represent the sections". Of gold, white, a gold edge
> and a spotlight: "spot looks decent but the gold silhouette is not
> mocked correctly can you retry on tthat aspect", then "Yes, record it".
>
> **If the rival column reaches a beast first:** "lets expand this
> question a bit w implications for each or extra options", then **"D:
> three-way in the lair"**.
>
> **A beast you never reached:** "dont want full losing out even w common
> mats avail, and moving to next act is too basic, probably A or D unless
> u can come up w other options", then "for now D seems easiest to work
> in w/o writing changes, since we're writer bound rn we will use D but
> might revisit and do F or G later......". Where they gather: "none of
> these, post game is worthless, writer doesnt need to decide gameplay,
> and near the door is weird. some other placement. but we can decide in
> act 3."
>
> **Farming:** "no, but maybe unlock a special shop similar to GBF Relink
> where you can use some generic material to shop the beast's drops after
> beating it. I don't wanna make it a total grinder game". On whether it
> sells the rare part: "the trade shop only ever offers the specific
> beast's parts after it was slain, this much I already said. ... And
> yes, prob at a steep price as you said, the ratios seem fine too" (a
> common part 3 of the generic material, the rare part 15).
>
> **The Beast Phase:** "After Enemy".
>
> **Parts and the total:** "Yes, a total too" (every hit on a part also
> lowers the beast's total HP). **The part you hit strikes back:** "Yes,
> like any unit". **Whether a perfect parry chips the part:** "you can
> add this question in the 0086 ticket". **A turn limit before it
> retreats:** "I don't see a point in a turn limit for the beast fight we
> can keep it uncapped."
>
> **Breaks and terrain** (after the animation of a break that froze a
> river): "we'd need very carefully constructed beast lair fights for the
> terrain idea to work. im not opposed but its something to mention. if
> we have an ice beast we need i.e. water and other things interacting w
> ice so that when the breaks happen something meaningful happens / and
> also probably just make the material be yours at break but only at
> fight win, no carve necessary"
>
> **The rare material:** "I think we're not allowing re-fights to keep it
> less grindy. So I think C makes most sense. Since it will be the only
> break ever unless we have variant beasts or smth. But this is an SRPG
> not a MonHun." (C: the first break of each part always gives its rare
> material.)
>
> **The common materials:** "the beast should be generous in drops since
> u can only kill once. I don't want it to be grindy. So probably the
> main body, and give enough for like half a party to upgrade their stuff
> as long as they got some breaks too. And rest come from shop / delve
> floors."
>
> **How many:** "lets see each laid out on proposed act world maps",
> "just render some mocks like act 1 world map you already know, act 2 is
> wuxia theme so just mock one it should be easy to mock one, and act 3
> is presumably act 1 again but transformed", then **"3 per act (9)"**.
> **The world-map marks:** "Yes, record them".

## Summary

- **Nine beasts, three on each act's world map.** Each waits on the last
  floor of a delve (0088).
- **The hunt:** a rumor shows the lair as a beast in shadow; tracks from
  nearby skirmishes open it; a rival column marches one step per story
  battle you win. If the column gets there first, the lair fight is
  three-way.
- **The fight:** the beast is a third army with its own **Beast Phase
  after the Enemy phase**. It covers several tiles, each belonging to a
  part with its own HP and attack. Hits on a part also lower the total;
  the part you hit strikes back. No turn limit.
- **Breaks:** a broken part loses its attack, lands as terrain that
  matters in that lair, and gives its rare material, kept if you win.
- **Once only:** no rematches. The body's drops are generous, and a trade
  shop sells the slain beast's parts for a generic material.
- **Missed beasts** gather in one late-game place, decided with Act 3.

## The beast in battle

### A third army

- A beast belongs to the **Beast** faction, hostile to every other
  faction: the player, the enemy, green allies and neutrals (*the agent's
  starting rule* for neutrals, from "hostile to everyone"). Everyone
  else is hostile to it.
- It acts in its own **Beast Phase, after the Enemy phase**: `Player →
  Enemy → Beast → Other` (`turn-structure.md`, *Sides and phases*). In a
  three-way lair fight the column's soldiers attack the beast and the
  beast attacks them, the same way they treat you.
- The beast is a boss: it gains no EXP and may use arts (*the agent's
  starting rule*, 1095).

### Body and parts

- A beast covers several tiles; how many is each beast's (the frost
  wyrm's mockup was 4 × 4). **Each body tile belongs to one part** (head,
  ice claw, tail…); a part may cover several tiles.
- Each part has its own **HP** and its own **attack** (an attack belongs
  to a part). **Breaking a part removes its attack.** Example: the Ice
  Claw at 0 HP breaks, and Claw Sweep is gone for the rest of the fight.
- **The beast has a total HP as well** (Nick: "a total too"). Every hit
  on a part also comes off the total, like Monster Hunter. Breaking parts
  is optional: a fight can just wear the total down. **The beast falls
  when its total reaches 0**, whatever parts are left.
- *The agent's starting rule:* a broken part's tiles stay the beast's
  (its picture still shows it); it can still be attacked there, the hit
  lowering only the total. A broken part never breaks again.
- **The part you hit strikes back**, with its own attack, if that attack
  reaches the attacker: hit the claw from beside it and Claw Sweep
  answers; hit the tail from range 2 and nothing does.
- **No turn limit, no retreat** (Nick: "we can keep it uncapped"). The
  fight ends when the beast falls or the battle is lost.

### Aiming at a part

- **You aim at a part like any enemy: by its tile.** Where you stand
  decides which parts you can reach.
- **The look (picture look):** when the cursor is on a part's tile, the
  beast's picture dims to grey except that part, which stays in full
  colour, a little brighter, with a **gold edge traced on its own shape
  in the art** (not on the tile grid). No floating labels. The unit's
  move and attack ranges show as always (the Slab look, `look-and-feel.md`
  and `options.md`, *Range look*); the attack tint lies under the beast's
  tiles in reach. The side panel and the help line's info hint name the
  beast and the part ("Frost Wyrm · Ice Claw", "Ice Claw's info").
- So each beast's picture carries **one outline per part**, drawn on the
  art (a mask per part), besides its tiles.
- The glyph look: *the agent's starting rule*, the part's tiles in the
  cursor's gold and the rest of the beast in `text_dim` (Nick doesn't
  judge the glyph look for now).
- **The forecast adds a part bar**, as approved: "Claw 14/20 → 5/20 · If
  broken: Claw Sweep gone · Drops Rime Shard".

### The Beast Phase on screen

- **Only the beast's next move shows:** before the Beast Phase, the part
  that will attack next glows. Never a preview of a whole phase (Nick
  rejected that in the hook search).
- That glow must read apart from the aiming look above and from the red
  ranges: 1097 shows Nick mockups before building it (the animation's
  pale-blue pulse is a placeholder, not decided).

### The parry

- The parry happens in the combat frame, and a perfect one steals the
  turn (0086, `timing.md`). Whether a perfect parry also chips the part
  that attacked is 0086's question (Nick).

### Breaks: terrain, and the material

- **A broken part lands as terrain** beside the beast and stays for the
  fight. Which terrain each part makes is open (*Open sub-questions*).
- **A lair is built for its beast** (Nick: "very carefully constructed
  beast lair fights"), so every break does something meaningful there.
  Each beast's content ticket designs its lair this way (1280 for the
  frost wyrm).
- **The material is the player's at the break, kept only if the fight is
  won.** No carving, no action spent.
- **Every break gives that part's rare material** (Nick's "C": the first
  break always does, and since a beast is fought once, every break is a
  first). It no longer depends on a stolen move.

### Drops at the kill

- **When the beast falls, its body gives common materials, generously**
  (Nick: "enough for like half a party to upgrade their stuff as long as
  they got some breaks too"). *Tunable:* with a fair number of breaks, a
  party of six can forge about three weapons from one fight (the forging
  costs are 1099's).
- The rest come from the trade shop and delve floors (below).

### One fight per beast

- **No rematches and no farming** (Nick: "I don't wanna make it a total
  grinder game", "we're not allowing re-fights"). A slain beast is gone.

## The trade shop

- **Once a beast is slain, a trade shop offers that beast's parts**, and
  only a slain beast's: common parts and its rare parts. It never sells a
  beast still alive (Nick).
- It takes a **generic material** instead of gold, like GBF Relink's
  trade shop. *Tunable:* a common part costs **3**, a rare part **15**.
- *The agent's starting rules:* the generic material drops on delve
  floors and from each beast fight; the trade shop is a tab of every town
  Blacksmith (1275), so no new place is needed on the map; its name is
  the writer's.

## The hunt on the world map

- **Nine beasts, three per act**, on each act's world map. Their lairs
  are the last floors of delves (0088, whose party size and floors apply).
  The first is the frost wyrm in Act 1 (1280); which beast is where is
  each act's content.
- **A rumor** heard in a town marks the lair: the beast **in shadow** on
  a violet plate. **Tracks** turn up in skirmishes nearby; after enough
  of them the way in opens, and the mark shows the beast **in colour**.
- **The rival column** marches toward the lair **one step per story
  battle you win**, so random fights never cost you the beast. On the
  map it is an enemy sprite on a red plate, its route a dashed red line,
  with the number of story battles left before it arrives ("2 more").
- *Tunable* (1279's starting values): how many tracks open the way, how
  near a skirmish must be, how many story battles the column needs.
- The marks were approved on mockups of Act 1 (the real map), a wuxia
  Act 2 stand-in and Act 1 at war for Act 3. The glyph look: *the agent's
  starting rule*, a violet plate with the font's `◆` for a rumor, the same
  plate in the lair's colour once found, `∙` tracks, and the column as a
  red plate with `▲` (1279).

### When the column gets there first

- **A three-way fight in the lair:** you arrive to find the column still
  fighting the beast, and you fight both: the beast attacks everyone, and
  everyone attacks it.
- *The agent's starting rule:* the column fights it until your next story
  battle is won. If you haven't come by then, the column takes the beast,
  and it goes to the gathering below.

### Beasts you never reached

- **They gather in one late-game place**, a gauntlet of the beasts you
  missed, so nothing is lost for good. Their parts forge at the final
  tier. A beast you never reached before its act locked behind you goes
  there too, and so does one the column took.
- **Where:** decided with Act 3's design; not after the game ends and not
  beside the Door (Nick). Ticket 1436.
- Nick may revisit this later for a beast bound in a later story battle
  (F) or feeding the final fight (G), once the writer is on board.

## The story

- Nick picked the private framing B as a **direction, held loosely**: the
  writer may change it. It lives in the private `story/design/beasts.md`.
- Rumors in towns are one UI line each until the writer (dialogue
  writing is paused, 0766); any scene is a writer's ticket.

## Open sub-questions (deferred)

- **The trait list:** ticket 1434, starting from twelve traits.
- **The grinder bot's margin for each bot:** ticket 1435.
- **Whether a perfect parry chips the part:** 0086.
- **The readied part's glow:** 1097's mockups.
- **Where missed beasts gather:** 1436, with Act 3.
- **What terrain a broken part makes.** The first example was the frost
  wyrm's claw freezing the river into a bridge, but the game has no ice
  terrain and nothing freezes water (`magic.md`, *No elements*). Asked
  with 1098 and 1280.
- **Each beast's size, parts, attacks, lair and materials:** each
  beast's content ticket (1280 for the frost wyrm).
