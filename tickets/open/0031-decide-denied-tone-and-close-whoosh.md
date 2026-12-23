---
id: "0031"
title: "Decide: the small interface sounds: \"can't do that\", closing a message, a new phase, the silent keys, and unvoiced text"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0031 — Decide: the small interface sounds: "can't do that", closing a message, a new phase, the silent keys, and unvoiced text

## Context

Ticket 0425 wired the menu sounds (`docs/design/audio.md`). Reviewing its
starting rules on 2026-09-29, Nick asked for two sounds we don't have yet:

- **A "can't do that" tone.** "selecting greyed out menu item should
  ideally beep a new tone we haven't yet implemented, warning it's not
  possible with sound. for now, cancel tone can work, but likely should be
  a different unique tone." Today `MenuSound::Denied` plays `menu_cancel`.
- **A whoosh when a modal closes.** "maybe a woosh-like sound when a modal
  closes... something unique to dodge but not yet implemented... for now
  can be empty and I will see how it feels". Today closing a tip, a phase
  or victory/defeat banner, the EXP bar or the level-up page is silent.
  It must sound different from the dodge (`miss`, the in-house "W2" whoosh).

The full audit of 2026-12-22 ([report](../../docs/research/2026-12-22-full-audit.md))
found three more places where the game is silent, and nobody has asked Nick
about them:

- **The phase banner opens in silence** (only the victory and defeat
  banners start music, `play_outcome_music` in
  `crates/ui/src/screens/battle/mod.rs`). `audio.md` rule 6 keeps one track
  across both phases, so nothing audible says whose turn it is. It matters
  most with auto-end, where the phase changes without a key press.
- **Four battle keys change the screen without a sound:** the danger zone
  (`toggle_danger`), the zoom (`toggle_zoom`), auto-end
  (`toggle_auto_end`) and own elements (`Action::OwnElements`). The menu
  presses around them all sound.
- **Dialogue text types out in silence when a line has no voice**
  (`crates/ui/src/screens/dialogue.rs`). That is every line after
  Chapter 1 until 0757, and every line for a player who turns the voices
  off. 0043 decided that text types out with the voice over it; the
  unvoiced case was never asked.

**Where candidates come from.** In-house ones, made like the menu sounds
(0020 → 0213): recipes on the listening page
`assets-src/audio/sound-audition.html`, rendered by `cargo xtask sfx`. And
takes Nick already owns: ByteWright's *Pixel Game Sound Effects*
(`assets-private/library/bytewright/sounds/pixel-game-sound-effects/`:
`06_ui_menus/` has `ui_deny`, `ui_error`, `ui_close`, `ui_swipe`,
`ui_type` and `blip`, `01_combat_weapons/` has `whoosh`), seven takes of
each: three normal, two light, two heavy. The library is in the private
repository: `cargo shuyi private-assets --library` checks it out. Its license allows them in a sold
game and forbids handing the files out.

Amended 2026-12-22 (full audit): question 2 says where the tone plays
today; the bought takes and questions 4 to 6 are new.

## Nick input

**Decision**, with the `ask-nick` skill, by ear: a listening page with
several candidates for each sound (in-house ones in the family of the
chosen menu sounds: muted chip, D4-based; and the bought takes beside
them), plus "describe your own". Expect several rounds.

**First round:**

1. **The "can't do that" tone:** which one? Candidates could be a low
   buzz, two identical notes, or a short falling step; Fire Emblem (GBA)'s
   error buzz is a reference.
2. **Where it plays.** Today the tone (the cancel sound for now) already
   plays on: a shop line you can't afford, an item the unit can't use, an
   empty save slot, a place on the world map the army can't travel to,
   greyed-out arts, spells and skills, and an export or a load that
   failed. Plain menus still *skip* greyed-out items, and a Confirm that
   does nothing on the battle map is silent. Options:
   a) those places only, with the new tone;
   b) a, and the highlight of every menu also stops on greyed-out items,
      so Confirm on them plays the tone (the cost: more presses to get
      past them);
   c) b, and also the silent presses on the battle map, such as Confirm
      on a tile the unit can't reach (the cost: the tone is heard often,
      on harmless presses too).
3. **The close whoosh:** does Nick still want it after playing 0425's
   build? If yes, which candidate, and on which closings (tips, banners,
   the EXP bar, the level-up page; not dialogue's boxes)?

**Second round:**

4. **A sound as a phase banner opens?** Example: your last unit acts,
   auto-end is on, and the enemy's banner slides in.
   a) Both sides: one short sound for yours, a different, darker one for
      the enemy's. You always hear whose turn it is, but it plays twice a
      turn, so it must be quiet;
   b) only when the turn comes back to you: half as often, and it calls
      you back after a long enemy phase; the enemy's start stays silent;
   c) silent, as now. The fewest sounds; you must look.
   Recommendation: a. Cost: small, two sounds. (The Game Boy Advance Fire
   Emblems change the music with the phase; rule 6 already said no to
   that.)
5. **The four silent keys** (danger zone, zoom, auto-end, own elements):
   a) the select sound when something turns on and the cancel sound when it
      turns off, as in the menus;
   b) silent, as now: the screen already shows the change.
   Recommendation: a. Cost: small, no new sound. Starting rule to say in
   the message: a zoom in, and each step of own elements but "off", count
   as on.
6. **A soft sound while a line with no voice types out?**
   a) None, as now: only the music. Nothing to get tired of, but a scene
      without voices stays flat;
   b) one soft tick for everybody. Simple; everyone sounds alike;
   c) a few by kind of speaker: one for men and one for women, as Ace
      Attorney does, and none for narration. Each speaker needs a kind;
   d) one of its own per main character, as Undertale does. The most
      character, and the most sounds to choose.
   Recommendation: c. Cost: medium (the dialogue screen, one Options row,
   one to four sounds; d more). Each one is a recording or take of its own,
   **never one clip pitched up or down** (Nick doesn't want pitched
   voices).
   Starting rules to say in the message: it plays only when the line has no
   clip or voices are off; at every second or third letter; it stops when a
   press fills the box; it follows the Sound volume; an Options row turns
   it off.

## Scope

**In:**
- Listening-page candidates: the in-house recipes in
  `sound-audition.html`, the bought takes only on the private page.
- Record the answers in `docs/design/audio.md`: new cue rows (e.g.
  `menu_denied`, `modal_close`, the phase and text sounds), where each
  plays, the answer to Q2 in plain words with an example, and Nick's words
  in the appendix; the Options row in `docs/design/options.md`.
- Extend 0427's scope with the phase sounds and the four keys, as he
  answers; file one build ticket for the text sound if he wants one.

**Out (do not do):**
- Rendering or importing the files, or wiring code: ticket 0427 and the
  text sound's build ticket.
- Script lines, and which lines are voiced (0757).
- Any other sound: elements and kegs are 1666's; combat hits, arts and
  footsteps 1721's; arrivals, chests and houses 1718's.

## Implementation steps

1. Read `docs/design/audio.md` and the `<script>` of
   `assets-src/audio/sound-audition.html` (the `MENU` and `SFX` recipes).
2. Add 3–5 in-house candidates for each new sound of Q1 and Q3 to the page,
   reusing its building blocks (`chip`, `pulse`, `burst`, `env`, `wet`).
   Beside them put the bought takes: `ui_deny` and `ui_error` for Q1,
   `ui_close`, `ui_swipe` and `whoosh` for Q3, marked "from a pack you
   own". Match their loudness to the game's own sounds, and play `miss`
   next to the whoosh candidates: they must not be mistaken for each other.
   Publish it as a **private** page, as in 0020. A bought file, or a page
   that holds one, is never committed to this repository.
3. Run the first round with `ask-nick`: Q1 to Q3 in one message.
4. Build the second round's page and ask Q4 to Q6 in one message. The phase
   sounds play over a battle track. The text sounds play on lines already
   in the game, typing at the game's own speed, with a volume slider for
   the music and one for the text sound.
5. Write the decisions into `docs/design/audio.md`. `audio.md` rule 2 says
   effects are free recordings or our own: if he picks a bought take, add
   that to the rule.
6. **Check where a bought sound can live** before writing it into the build
   tickets. `sound_path` and `embedded_sound` (`crates/content/src/audio.rs`)
   read `audio/<file>` from the bundle, which lays both private folders over
   `assets/` (`crates/content/src/bundle.rs`): `assets-private/content/` in
   every build that has it, `assets-private/game/`, where bought files
   belong, only with the `private-assets` feature. The gates build without
   that feature, so a manifest that names a sound in `game/` would name a
   file they don't have. Say in the build ticket which folder and why, and
   that only the private `audio.ron` names the file: a build without the
   private files uses the public stand-in.
7. Update 0427: Q2's menu and rule changes if (b) or (c); the phase sounds,
   played when a phase banner reaches the front of the queue, as
   `play_outcome_music` does for an outcome; the four keys; and for any
   bought take the private import and the credit to ByteWright (the license
   doesn't ask for one; we credit everyone) in place of a recipe.
8. File the text sound's build ticket (`write-ticket`) if he wants it: the
   rules above, a speaker's kind or own cue as data for (c) or (d),
   `min_gap_ms` and `NoRepeat` on the cues, the Options row, and tests that
   a voiced line plays none and a filled box stops it.

## Acceptance criteria

- [ ] `docs/design/audio.md` names both cues (or records that Nick dropped
      the whoosh), each with its recipe on the listening page or its take
      in the bought pack.
- [ ] Q2's answer is recorded in plain words with an example.
- [ ] `audio.md` records the answers to Q4, Q5 and Q6 with Nick's words.
- [ ] 0427's scope holds every sound he picked but the text sound, which
      has its own build ticket (or `audio.md` says he wants none).
- [ ] No bought file is in this repository.
- [ ] Part 7 of the game design document says what was decided
      (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none.
- Snapshot / integration: `every_design_cue_is_in_the_manifest`
  (`crates/content/src/audio.rs`) must still pass: new in-house cues go in
  its `IN_HOUSE` list, and bought ones in `RESERVED`, until the build
  tickets add them to the manifest.

## Completion notes

*(Filled in by the session that completes the ticket.)*
