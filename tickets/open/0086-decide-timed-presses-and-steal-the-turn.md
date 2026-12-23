---
id: "0086"
title: "Decide: timed presses in combat, and Steal the Turn"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0086 — Decide: timed presses in combat, and Steal the Turn

## Context

On 2026-11-16 Nick's research into the storefront hook landed on a
principle: the slow half of a fight, the enemy phase in a Fire
Emblem-like, has to become the exciting part. Expedition 33 (about 8
million sold) and Undertale both made it so by giving the player
something to do on the enemy's turn. This ticket decides two systems
that do that. 1092–1094 build them, and the beast fights (0087,
1095–1098, 1280) lean on both.

Nick's words:

> "the part that has to be most compelling has to be what fills in the
> downtime... esp the enemy turn... as well as making battles as flashy
> as possible."

> On E33-style timing ("the hit roll stays as it is, and your press only
> changes what happens; prompts for big or killing blows; can be
> switched off"): "probably a good addition"

> "press timing for attacks, follow ups, and parries/dodges", with
> auto-resolve counting every press as "Good".

> "the parry should be inside the combat frame rather than overworld
> frame. And there should be some timing indicator."

> On a solo-made Fire Emblem-like with a parry (RuneCipher): "I don't
> think this disqualifies us from using the idea."

> On Steal the Turn (a perfect parry freezes the enemy phase and gives
> you one move): "this sounds more interesting". And on the grey freeze
> effect: "yea this sounds ok".

Nick also saw a rough animation on 2026-11-16, built only for him and
not in the repository:
1. A sleeping beast's phase.
2. The cut into the combat frame.
3. A ring closing on the defender.
4. A PARRY bar with "good" and "perfect" zones.
5. PERFECT, a white flash, the world draining to grey, and "STOLEN".
6. One unit's move.

He said it "works quite well".

**What exists today:**
- Hit and crit use FE true hit (`docs/design/stats-and-combat.md`, *RNG
  procedure*). Hit is two rolls averaged. Crit is one honest roll.
- The combat frame (the close-up battle scene) plays each attack.
- Phases are Player, Enemy and Other (`turn-structure.md`).
- The archer's Overwatch art already acts on the enemy phase
  (`combat-arts.md`).
- Rewind charges undo actions (`death-and-difficulty.md`). Bots play
  every battle, and the engine is deterministic: a press has to be
  recorded as part of the command.

Unparked on 2026-11-30: Nick took the systems work off the writer
audition (0766), which has fallen behind the game. Only writing waits
for the writer now: any battle note, tip or dialogue line this needs
still waits for 0766 (`AGENTS.md` rule 3).

**Added 2026-12-21 (the launch research,
[`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md)):**
about 12 of the 17 successful small launches it studied had a hook a
stranger could see in a 5–30 second clip, and that is what their
trailers and posts showed (the trailer is 0942, the clips 0944). When
the options are shown, a mockup of how each would look in a short clip
of the combat frame helps Nick judge that side too. It is one lens,
not the deciding one: the choice stays his.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): question 0,
the baseline, comes first, because the rest can't be judged without it.
Question 1 offered a dodge that halves the damage, while question 3 counts
every press as Good when timing is off. Together they would halve every hit
on the player's army with timing off, in auto-resolve and in the bots' runs,
and every battle tuned with the bots would get easier. Question 9 is Nick's
own: deciding 0087 he sent it here (`docs/design/beasts.md`, *Open
sub-questions*).

## Nick input

**Decision** (`ask-nick`): at most three questions per message, as
player situations with numbers, with options from real games plus
"describe your own". Mockups in the picture look; the rough animation's
staging can be shown as stills. The answers go into a new
`docs/design/timing.md`. (Other tickets cite these questions by number:
keep the numbers.)

**Timed presses**

0. **The baseline: what is a Good press worth?** It is what Off,
   auto-resolve and the bots get. Show one hit of 12 damage on your unit
   under each (the numbers are examples):

   | | Miss | Good | Perfect | With timing off |
   | --- | --- | --- | --- | --- |
   | A. Good is today's damage, a miss is the same | 12 | 12 | 0 | 12 |
   | B. Good is today's damage, a miss is worse | 15 | 12 | 0 | 12 |
   | C. Good is better than today, enemies are re-tuned | 12 | 6 | 0 | 6 |

   - A. Nobody is punished for a late press or a slow browser, and every
     tuned battle stays as it is. Downside: presses can only help, so the
     game gets easier for a player who is good at them, and a Good press
     feels like nothing.
   - B. A press is a real risk. Downside: a player who misses is worse off
     than one who turned timing off.
   - C. Every press matters. Downside: every enemy in Act 1 is tuned again.
   - D. Describe your own.
   - *Recommended:* A. *Build:* A and B are part of 1092; C adds a new
     balance pass over every battle.
   - Under A and B only a *perfect* press can lower damage, so word
     question 1's options by his answer here.
1. **What a press changes.** The hit roll always happens first, and a
   press never turns a miss into a hit.
   - A. Attack: a perfect press adds a bonus, such as +2 damage or a
     guaranteed follow-up link. Defence: a dodge (wide window) halves the
     damage, and a parry (narrow window) blocks it and does something
     extra. The two kinds of defence are Expedition 33's, but there a dodge
     avoids the whole hit and a parry also sets up a counter; halving on a
     dodge is ours.
   - B. Defence only. Attacks never need a press, like Paper Mario's
     guard without its attack commands.
   - C. As A, but the perfect attack press adds **crit chance from Dex**
     instead. Today a crit (×3 damage) almost never happens: over every
     Act 1 battle built so far, the party's average shown crit is 1 to 6%
     (lead and archer 3%, guard 1%, the gauntlet user 6%). Dex would then
     matter to a player who presses well, and enemies would crit no more
     often than now. Downside: a well-timed press can still give nothing,
     and big hits make the game easier for skilled players. *Build:* the
     crit roll must then read the grade, so 1092's step 4 (both rolls before
     the grade) and its context ("the crit rolls stay as they are") change.
   - D. Describe your own.
2. **Which blows prompt?** An enemy phase can hold 20 attacks.
   - A. Every blow on your units.
   - B. Only big ones: a blow that would kill, one over a share of max
     HP, and every beast or boss blow. The rest auto-resolve as Good.
   - C. Describe your own.
   - Also: when your unit strikes back on the enemy's turn, does that
     counter get an attack press, or only the block before it?
3. **The options:** Timing On, Assisted (wider windows) and Off (every
   press counts as Good, as Nick said). Should Off be the default for
   Casual? Should the bots always play Good? Is there a lag-calibration
   step for the web build and TVs?
   - What does **Combat animations Off** do? With it the combat frame, where
     the press lives, isn't shown. Either every press counts as Good
     (nothing interrupts, but no perfect presses, so no Steal the Turn),
     or a blow due a press
     still opens the combat frame (the setting then hides only the other
     fights). *Recommended:* every press counts as Good, the way the player
     asked for fights to pass. 1615 may add settings for some fights only;
     the same answer covers those.
4. **The indicator:** a ring closing on the defender, a bar with good and
   perfect zones, or both, as in the animation. Which key is the press,
   for example the same Action as Confirm? Any key can be rebound, and
   the text names the player's own key.
   - Does the ring show on blows that will miss? If it shows only on
     hits, it gives the roll away. The starting rule (1092) is that it
     shows either way and a grade on a miss changes nothing.
   - If the press is Confirm, holding Confirm can no longer speed up a
     fight that has presses. Is that acceptable?
   - On the Playdate, A is also a chord button. The press is timed from
     the frame the button went down (1093).

**Steal the Turn**

5. **When it happens:**
   - A. A perfect parry, at most once per enemy (or beast) phase.
   - B. Only against bosses and beasts.
   - C. Describe your own.
6. **Who gets the stolen move?**
   - A. The unit that parried, like Expedition 33's counter or Sekiro's.
   - B. Any one of your units, like Bayonetta's Witch Time, where the
     world stops for you.
   - C. The parrier or an ally next to them.
   - D. Describe your own.
7. **What the stolen move is:**
   - A. A full action: move and act.
   - B. Act without moving.
   - C. Move only.
   - Also: can it use an art, a spell or an item, and can it target the
     unit that was just parried?
8. **Rewind and permadeath:** a missed press is part of the recorded
   action, so rewinding past it costs a charge like any undo. Confirm
   this, or choose another rule.
9. **Against a beast, does a perfect parry also damage the part that
   attacked?** (Nick, deciding the beasts: "you can add this question in the
   0086 ticket".)
   - A. No: the stolen turn is the reward. Downside: the parry never helps
     break the part you just turned aside. *Build:* nothing.
   - B. A small fixed chip (the number is tunable). Downside: a player who
     parries well breaks parts sooner, so beasts are tuned with that in mind.
   - C. A chip only when that part is already exposed or damaged. Downside:
     one more condition to learn. *Build:* B or C is a small rule in 1096's
     parts.
   - D. Describe your own.
   - *Recommended:* A: the stolen move may already go at that part (question 7).

Also confirm the look: one inverted frame on the hit, the world drained
to grey with only the acting unit in color, and a "their turn, your
move" banner. Ask about a reduced-flash option.

## Scope

**In:**
- Running the questions and recording the answers, with every number
  *tunable*, in `docs/design/timing.md`, and the `docs/design/README.md`
  row.
- Bringing 1092–1094's text in line with the answers: question 0 settles
  1092's step 7 (is Good today's damage?) and its example test
  `a_good_dodge_halves_the_damage`; question 3, 1093's rule for Combat
  animations Off.
- One thing not asked: a strike that the Deflect stance will turn aside
  (`combat-arts.md`). Whether it shows the ring is a starting rule 1092
  picks and marks as the agent's.
- Question 9's answer in `docs/design/beasts.md` (*The parry*, and off its
  *Open sub-questions* list), in the GDD's part 5 (*Whether a perfect parry
  chips the beast part*, through the `content-change` skill), and in 1096 if
  the answer is B or C.

**Out (do not do):**
- Building anything (1092–1094).
- Any other beast rule (`beasts.md`, decided by 0087).

## Implementation steps

1. Read `stats-and-combat.md` (*RNG procedure*), `turn-structure.md`,
   `combat-arts.md` (Overwatch and the defensive arts),
   `death-and-difficulty.md` (rewind), `options.md` and the
   `keyboard-input` skill (how a key is named in text).
2. Optional, if stills don't settle the windows: a small private web page,
   never committed, with the ring, the bar and one key, sliders for the good
   and perfect windows, and the result in milliseconds. He has only watched
   the timing, never pressed it.
3. Run the questions with `ask-nick`, question 0 before question 1.
4. Write `timing.md`, the README row and the follow-up changes, and move
   this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `docs/design/timing.md` exists with Nick's words verbatim and the
      derived rules for presses, the options and Steal the Turn.
- [ ] It says what a Good press is worth against today's damage, with one
      worked hit, and what Combat animations Off does.
- [ ] `beasts.md`'s open sub-question on the parry is closed with the answer.
- [ ] 1092–1094 match the answers.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11: parts 1, 3 and 5), or the ticket changes no game system.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
