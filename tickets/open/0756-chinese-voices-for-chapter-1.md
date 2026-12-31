---
id: "0756"
title: "Parked: Chinese voices for Chapter 1"
type: content
milestone: M6 Story & dialogue
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["0045", "0726", "0722", "0755", "0180"]
nick_input: decision
completed:
---

# 0756 — Parked: Chinese voices for Chapter 1

> **Parked** (2026-12-30, 1770): Nick cut the AI-generated voices, and this
> ticket makes more of them. **Don't start it.** Only Nick unparks it, by asking for
> AI voices again. The decision:
> [`voices-languages-and-script.md`](../../docs/design/voices-languages-and-script.md),
> *Voices*. Once 1771 is done, the clips and the voice cast are on the branch
> `archive/ai-voices` of the private repository.

## Context

Nick chose "Chinese voices too" in 0043
(`docs/design/voices-languages-and-script.md`, *Voices*). The same tools speak
Mandarin. Whether anyone checks the Chinese, and who, is 0045's question; never
assume Nick's wife reviews it. 0726 makes Chapter 1's Chinese text. 0755 does
the same job for Japanese and makes the manifest follow the language.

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

**From 0725 (2026-11-25).** The pack's code is `zhhans`. A Chinese line
that says `{lead}` needs the words the voice says for the name, in
Chinese (`{lead|流亡者}` as the starting rule, as English has
`{lead|the exile}`, 0754). A pack's token check doesn't allow a stand-in
yet (`assets-private/story/zh/README.md`, *Tokens*): whichever of 0755
and this ticket comes first makes the pack accept it and the voice tool
read it, before any clip of such a line is made.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the clips and the
commands use the pack's own code, `zhhans`, and the voice tool turns it
into the readers' code.

**The two codes don't meet today.** `cargo xtask voice --lang <code>` uses
one code for the folder (`assets-private/voice/<code>/`) and for the voice
lab (`Tools::lab` in `crates/tools/src/voice/synth.rs` passes it on as it
is). `tools/voice/lab.py` knows Chinese as `zh` only (its `LANGUAGES`
table), so `--lang zhhans` stops with a `KeyError`, and `--lang zh` would
write a folder that doesn't match the language pack the game loads.

## Nick input

**Decision:** one listening round before generating, as in 0755, of each Chapter
1 speaker's voice reading three Mandarin lines on both readers. Those who sound
wrong get newly designed voices (no pitch shifting).

## Scope

**In:**
- The listening round.
- The voice tool maps the pack's code to the reader's and transcriber's
  (`zhhans` to `zh`; any other code as it is), with a unit test, unless
  0755's code already does it. The folder, manifest and `--lang` keep
  `zhhans`.
- `voice/zhhans/` clips, manifest and cast in the private repository, and
  its pin file here.

**Out (do not do):** Traditional Chinese; later chapters; a voice language
setting.

## Implementation steps

1. The code mapping, where the job for `lab.py` is written
   (`crates/tools/src/voice/synth.rs`), and its test.
2. Make the round's page. Keep its source in `assets-src/audio/`.
3. Record any changed voices in `assets-src/audio/voice-refs/` as
   `<id>.zhhans.flac`, and add them to the design doc's cast table.
4. Check that the Whisper model that will transcribe Mandarin hears it well,
   before generating: `lab.py`'s `WHISPER` table names one for English only,
   and every other language gets `base`, which is untested on Mandarin. Try it
   on a few clips whose words are known, and set a better model for `zh` if it
   mishears them (in the table, or in the models file 0755 makes). A bigger
   model is a download: tell Nick its source and size and get his yes first.
5. `cargo xtask voice generate --lang zhhans`. Transcribe each clip with a Mandarin
   speech-to-text model and compare with `spoken`; list mismatches. Regenerate
   bad ones; a line that fails three times stays silent and is listed in the
   notes. Apply 0045's answer on checking.
6. A private branch and pull request with the clips, and its pin file in this
   ticket's PR (`cargo xtask assets-pin --add`, the `content-change` skill).

## Acceptance criteria

- [ ] Nick's answers are in the design doc, verbatim.
- [ ] `cargo xtask voice status --lang zhhans` reports nothing missing for `ch01`, besides lines listed as left silent.
- [ ] The clips are in `voice/zhhans/`, and no `voice/zh/` folder exists.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the job written for `--lang zhhans` has the language `zh`, and `en`
  and `ja` stay as they are.
- 0755's test covers which language's clips the game plays.

## Completion notes

