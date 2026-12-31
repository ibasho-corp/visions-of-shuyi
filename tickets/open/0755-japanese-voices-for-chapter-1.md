---
id: "0755"
title: "Parked: Japanese voices for Chapter 1"
type: content
milestone: M6 Story & dialogue
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["0719", "0722", "0180", "0940"]
nick_input: decision
completed:
---

# 0755 — Parked: Japanese voices for Chapter 1

> **Parked** (2026-12-30, 1770): Nick cut the AI-generated voices, and this
> ticket makes more of them. **Don't start it.** Only Nick unparks it, by asking for
> AI voices again. The decision:
> [`voices-languages-and-script.md`](../../docs/design/voices-languages-and-script.md),
> *Voices*. Once 1771 is done, the clips and the voice cast are on the branch
> `archive/ai-voices` of the private repository.

## Context

Nick chose "Japanese voices too" in 0043
(`docs/design/voices-languages-and-script.md`, *Voices*). The readers speak
Japanese, but the voice tool and the game don't handle a second language yet
(below). Nobody here can check spoken Japanese, which Nick accepted when
choosing. 0719 makes Chapter 1's Japanese text, and 0722 the English voices.

**After the writer's rewrite** (Nick, 2026-11-08; Lane J of *Act 1
critical path*): a human writer is being hired (0766) and may reword
every line. A line's id is a hash of its words, so a clip or a
translation made before the rewrite is redone after it. Don't start
this ticket while 0766 is open without asking Nick.

2026-11-17 friction sweep
([`docs/research/friction-2026-11-17.md`](../../docs/research/friction-2026-11-17.md),
bucket B1): 0180 is in `blocked_by`, since each clip under `voice/` is
a hand-written line in `shuyi.ron`'s disclosure lists (3 per clip
today) until 0180 writes them.

0940 asks whether the Steam build ships Japanese and AI voices. If either
is left out, this waits or is parked, as that answer says. If the voices go
for good, don't work this ticket: tell Nick it has nothing left to do.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)):
two steps come before any clip: the code that reads another language's
lines, and the voice lab set up again from files in the repository. 0940
is in `blocked_by`.

**The code reads only English.** Without step 1, `cargo xtask voice
generate --lang ja` would send English lines to a reader set to Japanese
and save them as Japanese clips.

- In `crates/tools/src/voice.rs`, `--lang` sets only the output folder and
  the reader's language. The lines come from `Scripts::new`, which takes
  `content.dialogue`, the English script. `status --lang ja` counts English
  lines too, so it proves nothing.
- `config()` in `crates/app/src/main.rs` passes the fixed
  `voice::SOURCE_LANG` to the engine's `VoiceFiles`, whose `lang` is a
  `&'static str`. The engine reads that one manifest once, at startup.
- `voices` in `crates/ui/src/screen.rs` checks the manifest against the
  English lines.
- A translated line keeps the English line's id (`Lang::scene`,
  `crates/content/src/lang.rs`), so a translation that is reworded later
  has the same id: only the words sent (`spoken`) show that its clip is
  old.

**The voice lab may be gone.** `cargo xtask voice generate` needs it at
`D:\voice-lab` (or `--lab`, or `VOICE_LAB`): two Python environments,
`envs\qwen` and `envs\chatter`, and the models. On 2026-12-22 that folder
wasn't on Nick's machine and `VOICE_LAB` wasn't set, and nothing in the
repository says how to rebuild it:

- `tools/voice/lab.py` loads every model with no revision, so a new
  install takes whatever is newest, and voices could change between
  chapters.
- `crates/tools/src/voice/synth.rs` (`Tools::lab`) writes model
  names of its own into the manifest, so the two can disagree.
- The revisions are in prose only: `THIRD_PARTY_ASSETS.md`'s Qwen3-TTS
  and Chatterbox rows (code and weights) and
  `assets-src/audio/voice-refs/README.md`. ADR-0107 rule 3 says Python
  3.11 with `uv`. No revision of the Whisper model or version of the
  Python packages was found.

## Nick input

**Setup** (step 2): whether he moved the old voice lab, and his yes to the
models' downloads, with their sources and sizes.

**Decision:** one listening round before generating: each Chapter 1 speaker's
existing voice reading three Japanese lines, on both readers. He says who sounds
wrong, and those get newly designed voices (no pitch shifting). He judges the
voice only.

## Scope

**In, the first half: the code** (step 1).
- `voice status`, `generate`, `script` and `audit` with `--lang X` read
  pack X's lines, stand-ins and names, and refuse if the pack is missing.
- The game loads `voice/<picked language>/`, checks it against that
  language's lines, loads again when Options changes the language, and
  stays silent for a language with no folder.

**In, the second half: the voices.** The voice lab's setup, committed
(step 2); the listening round; `voice/ja/` clips, manifest and cast in the
private repository, with its pin file here.

**Out (do not do):** Chinese (0756); later chapters; a voice language setting (a
voice speaks the text's language); a command that sets the lab up; making
clips again because a model or its recipe changed (`voice status` doesn't
notice that, and still won't); 1640's fixes to the voice tool.

When this becomes ready, estimate both halves. If they don't fit one PR
(rule 10), split the code off with `write-ticket` first, and make this
ticket and 0756 wait for it.

If 0757 is worked before this ticket, split step 2 into its own ticket
first (`write-ticket`), with 0940 in its `blocked_by`, and make both wait
for it. 0756 already waits for this ticket.

## Implementation steps

Expected size: about 250 production lines for step 1 in the game's
repository, without the engine's half.

1. **The code, before Nick's listening round.** Tests first.
   1. The tool: `Scripts` takes the language. For another language than
      English it holds the pack's lines (the guide's lessons and tips too),
      its stand-ins for the lead's name and its names. A missing pack is a
      clear error, and `status` lists a line the pack doesn't translate, or
      translates from older English, as missing: it is never read in
      English.
   2. A pack's token check doesn't allow a stand-in (`{lead|…}`) yet: make
      it accept one, unless 0756 already did.
   3. The game's half needs an engine change (Nick's OK first, the
      `engine-change` skill): voice files whose language is chosen from
      settings and can change while the game runs (the manifest and the
      clips' folder are read again). Once that ticket is filed, add its id
      to `blocked_by`.
   4. `crates/app/src/main.rs` and `voices` in `crates/ui/src/screen.rs`
      then use the language the player's text is in, with that pack's lines
      and names. No folder means no voices, and nothing is said about it.
   5. Correct `docs/voice.md` (*Layout*: "only `en` is read today") and add
      a note to ADR-0046.
2. **The lab, from the repository.**
   1. Look for the old lab: ask Nick whether he moved it, and look on his
      other drives. If it is found, take its package versions and model
      revisions.
   2. Commit in `tools/voice/` a locked requirements file for each
      environment (`qwen`, `chatter`) and one models file: each model's
      repository, revision and recipe numbers. Start from the recorded
      revisions above. The engine's own voice tool pins a Base revision
      too, but it is only a candidate: it doesn't show what made our clips.
   3. `lab.py` loads each model at the file's revision, and `synth.rs`
      reads the tool and model names for the manifest from the same file.
      If a library's `from_pretrained` takes no revision, download the
      snapshot at that revision and load it from the folder.
   4. Write the setup steps in `docs/voice.md`, *Making the clips*, and
      correct its three `crates/xtask/src/voice/` paths to
      `crates/tools/src/voice/`.
   5. The models are downloads of several gigabytes: tell Nick the sources
      and sizes and get his yes first. Check their licenses at the pinned
      revisions (ADR-0013).
   6. If the old lab wasn't found, make a few of Chapter 1's shipped
      English lines again, in a scratch folder, with each reader and one
      directed line. Compare them with the shipped clips before
      generating anything else. If a voice changed, stop and tell Nick.
3. Make the round's page from three lines per speaker. Keep its source in
   `assets-src/audio/`.
4. Record any changed voices as new clips in `assets-src/audio/voice-refs/`, as
   `<id>.ja.flac`, and add them to the design doc's cast table.
5. Check that the lab's Whisper model hears Japanese well before generating:
   `lab.py`'s `WHISPER` table names one for English only, and every other
   language gets the small `base`. Try it on a few Japanese clips whose words
   are known, and set a better model for `ja` in the models file if it
   mishears them. A bigger model is a download: Nick's yes first.
6. `cargo xtask voice generate --lang ja`. Transcribe each clip with that
   model and compare with `spoken`; list mismatches. Regenerate
   bad ones; a line that fails three times stays silent and is listed in the
   notes.
7. A private branch and pull request with the clips, and its pin file in this
   ticket's PR (`cargo xtask assets-pin --add`, the `content-change` skill).

## Acceptance criteria

- [ ] With `--lang X`, the four commands use pack X's lines, stand-ins and names, and refuse with a clear message when the pack is missing (tests).
- [ ] In Japanese the game plays `voice/ja/` and in English `voice/en/`; changing the language in Options switches at once, and a language with no folder is silent (test).
- [ ] `tools/voice/` has a locked requirements file per environment and one models file with a revision for every model; `lab.py` and `synth.rs` both read it, and neither names a model of its own.
- [ ] `docs/voice.md` has the lab's setup steps, and the lab that made this ticket's clips was set up or checked by them.
- [ ] If the lab was rebuilt, the notes say which shipped lines were made again and how they compared.
- [ ] Nick's answers are in the design doc, verbatim.
- [ ] `cargo xtask voice status --lang ja` reports nothing missing for `ch01`, besides lines listed as left silent.
- [ ] The Whisper model used on the clips was checked on Japanese, and the notes say how.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, `crates/tools/src/voice/tests.rs`, with the test pack and the fake
  reader: the words sent are the pack's, not English; a missing pack is an
  error; an untranslated line is listed, not sent.
- Integration, with the test pack: switching the language switches the
  manifest, both ways, and a language with no folder plays nothing.
- Unit: the manifest's tool and model come from the models file, and a model
  with no revision is an error.

## Completion notes

