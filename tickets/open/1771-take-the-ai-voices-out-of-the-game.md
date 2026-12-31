---
id: "1771"
title: "The AI voices leave the game: the clips, the New Game question, the credits and the checks that ask for them"
type: feature
milestone: M6 Story & dialogue
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["0901", "0943", "0945", "1064"]
nick_input: none
completed:
---

# 1771 — The AI voices leave the game

## Context

Nick cut the AI-generated voices on 2026-12-30 (1770,
[`voices-languages-and-script.md`](../../docs/design/voices-languages-and-script.md),
*Voices*): no build ships one, in any language. Today the game still has
them: 120 clips, 96 for Chapter 1 and 24 for Vix (7.2 MB), in the private
repository's `voice/en/`, shipped beside the game.

**The playback stays.** A line with no clip is silent text, with no warning
(ADR-0046), so voices recorded by people can be added later. What goes is the
clips and everything that says "AI voices" or insists on having them.

**What already follows the clips** (`ctx.has_voices()`): the New Game question
(`after_familiarity` and `Stage::Voices` in `crates/ui/src/flow.rs`), the
credits' Voices section (`crates/ui/src/screens/credits.rs`), and the lines
loaded ahead (`flow/first_lines.rs`, `screens/battle/scene_voices.rs`). **What
doesn't:** the Options rows `Voices (AI-generated)`, `Voice volume` and `Voice
on hover in the log`, which show with or without clips.

**What fails without the clips**, because a build with the bought art had to
ship them (0929):
- `.github/actions/private-assets/action.yml`, *Put the voice clips beside the
  game*: stops when `assets-private/voice` is missing;
- `.github/workflows/demo.yml`, *Check the reports*: looks for
  `voice/en/cast.ron` in the package;
- `scripts/check-release-package.sh`: fails with `private-assets` when there
  is no `voice/`.

## Nick input

None. The two starting rules this builds (New Game doesn't ask; the voice rows
hide without clips) are in the design document, and he can veto them there.

## Scope

**In:**
- **The clips.** The whole `voice/` folder leaves the private repository's
  `main`, after a branch `archive/ai-voices` is pushed there from the commit
  before, as 1768 did for the elements. The game's repository gets a branch of
  the same name.
- **The lists.** The `voice` lines of `shuyi.ron`'s disclosure lists and
  `allowed_pack_entries` (about 370). The `voice` folder itself stays
  configured as optional (`beside`, `voice: "voice"`, `private_assets`), so
  recorded clips need only their lines.
- **The checks above** no longer ask for clips. When a `voice/` is there, it is
  still copied and checked as now.
- **New Game's question** goes: `screens/voices_question.rs`, its tests,
  snapshots and text keys, and `Stage::Voices`.
- **Options.** `shown_rows` drops `Row::Voices`, `Row::VoiceVolume` and
  `Row::LogVoice` when `!ctx.has_voices()`. The row's label
  (`options.row.voices`) becomes `Voices`. Auto-advance always shows on the PC.
- **The credits.** The two AI lines, the tools' entries and
  `trpg_content::credits::voice_tools()` go, with the section.
- **`THIRD_PARTY_ASSETS.md`:** the Qwen3-TTS and Chatterbox rows leave the list
  of what ships. *AI voice tools* stays while the tool and
  `assets-src/audio/voice-refs/` do, and says that nothing made with them
  ships.
- **Tests that only watch the AI clips:**
  `every_lesson_and_tip_the_guide_says_has_a_clip`
  (`crates/tools/src/voice/tests.rs`) goes: it would pass without checking
  anything. `the_disclosure_list_names_the_music_voices_and_licenses_a_package_ships`
  keeps its music and license parts.
- **Texts:** `README.md` (Chapter 1 and Vix "are voiced", "voices on or off",
  *Not in yet*, the `Chapters voiced` row, "The voices and translations are
  machine-made"), `docs/releasing.md`, `docs/voice.md`, `docs/targets.md`, and
  the writer's documents in `assets-private/story/` that say Chapter 1 is
  voiced (`writers-guide.md`, `cheat-sheet.md`).
- **An ADR** (`write-adr`) that ends ADR-0046's exception for AI-generated
  voice and marks ADR-0107 and ADR-0113 as no longer used for the game. The
  rules on ids, folders and playback in ADR-0046 stand.

**Out (do not do):**
- The playback: `Ctx::play_voice`, the manifest, the music's dip under a line,
  the test tones in `crates/app/tests/voice/` and the tests that use them
  (`crates/ui/tests/it/voice.rs`, less what tests the question).
- The voice tool (`crates/tools/src/voice*`, `tools/voice/lab.py`) and
  `assets-src/audio/voice-refs/`. They ship in nothing, and the parked tickets
  0757 and 1640 are about them. Deleting them is a ticket of its own.
- Directions on script lines, and any script line's words.

**Either order with** 0177, 0180, 0775, 0860, 0907, 1046, 1211, 1294, 1418,
1670, 1690 and 1753: each says what to skip.

**Size:** about 900 changed lines, most of them deleted (370 in `shuyi.ron`).

## Implementation steps

1. Push both `archive/ai-voices` branches. Check that the private one holds the
   120 clips and `cast.ron`, `say.ron`, `sent.ron` and `voice.ron` before
   deleting anything.
2. The three checks, then `shuyi.ron`.
3. The question, the Options rows, the credits: the tests first.
4. The private pull request (`content-change`): `voice/` removed, the writer's
   documents. Git doesn't keep an empty folder, so check that `cargo shuyi
   private-assets`, whose `copies` names `voice`, runs without it, and that it
   removes a `voice/` left beside the game by an earlier run. If it doesn't,
   say so in the pull request: a leftover folder would put the clips back into
   a local build.
5. The texts and the ADR.
6. Look at the GDD again: 1770 already describes the game without voices.

## Acceptance criteria

- [ ] `git -C assets-private ls-files voice` is empty at the pinned commit, and
      `archive/ai-voices` in both repositories has the old work.
- [ ] `grep -nE '"[^"]*voice/en/' shuyi.ron` finds nothing.
- [ ] A build with the bought art and no `voice/` passes
      `check-release-package.sh` and the demo's report check.
- [ ] New Game goes from familiarity to the lead, and back (Harness test).
- [ ] Options shows no voice row without clips and all three with the test
      clips (test). `Auto-advance` shows either way on the PC.
- [ ] The credits have no Voices section, with or without clips.
- [ ] `grep -rn "AI-generated" assets/lang crates/ui/src` finds nothing about
      voices.
- [ ] The README says nothing is voiced.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `shown_rows` with and without clips.
- Integration: New Game's order of screens, forward and back.
- Snapshot: Options and the credits, read before accepting.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
