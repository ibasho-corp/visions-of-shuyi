---
id: "1640"
title: "Parked: Voice tool: catch a dropped 'not', make real retakes, and keep finished clips when a line fails"
type: bug
milestone: M6 Story & dialogue
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: blocked
blocked_by: []
blocks: ["0757"]
nick_input: none
completed:
---

# 1640 — Parked: Voice tool: catch a dropped 'not', make real retakes, and keep finished clips when a line fails

> **Parked** (2026-12-30, 1770): Nick cut the AI-generated voices, and this
> ticket makes the tool better at
> making them. **Don't start it.** Only Nick unparks it, by asking for
> AI voices again. The decision:
> [`voices-languages-and-script.md`](../../docs/design/voices-languages-and-script.md),
> *Voices*. Once 1771 is done, the clips and the voice cast are on the branch
> `archive/ai-voices` of the private repository.

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). 0757 will make
about 1,000 more clips with `cargo xtask voice generate`
(`crates/tools/src/voice.rs` and `voice/`, [ADR-0113](../../docs/adr/0113-the-voice-tool-plans-from-the-files-and-checks-every-take-by-ear.md),
[`docs/voice.md`](../../docs/voice.md)), and nobody will hear each one
against its text. Four faults to fix first:

1. **The check passes a take that says the opposite.** `synth::says` wants
   85 % of the characters alike, or, for a line of at most four words, the
   same `sound` per word. Tried on the words of the 120 clips made so far
   (a Python copy of the function): with one "not", "no" or "never" taken
   out, 36 of 38 cases still pass; with one pronoun or negated verb
   swapped, all 197 do. The other way round, a transcript that writes "20" where
   the line has "twenty" can cost a good take on every seed.
2. **There is no way to get a new take.** `docs/voice.md` says that a clip
   that sounds wrong is made again by removing its entry, and "the next
   take is a new one". But `make` always starts at the first of
   `SEEDS = [7, 11, 23, 42]`, the readers are seeded with it
   (`tools/voice/lab.py`), and the seed used is recorded nowhere: the same
   take comes back.
3. **One failing line loses the pass.** `make` reads every pending line of
   one reader for one seed, and `save` runs after the whole pass. An error
   from `read`, `hear`, `level`, `finish` or `measure` returns before it:
   clips already copied into `voice/en/` have no manifest row and are made
   again, and the scratch folder stays on disk. One likely trigger: three
   spoken lines are only `...`, for which `for_reader` sends an empty text.
4. **A respelled name isn't respelled in its possessive.** `replace_word`
   (`voice/files.rs`) counts any apostrophe as part of the word, so a name
   in `say.ron` followed by `'s`, or in single quotes, is sent as written.

`blocks` 0757, so those clips are made once, with the fixed tool.

## Nick input

None.

## Scope

**In:** the four fixes, their tests, `docs/voice.md` and a follow-up entry in
ADR-0113.

**Out (do not do):**
- Making or remaking any clip, or changing a voice, a reader, the
  transcriber or `lab.py`.
- Splitting a pass into smaller groups: ADR-0113 chose one process per
  reader and seed because loading a model is slow.
- The other similar-sounding words that a short line may pass on ("What?" for
  "Wait."): 0761 accepted that cost.
- `say.ron` entries for later chapters' names (0757).

## Implementation steps

1. **The words check** (`synth.rs`, pure functions). Normalize both sides:
   `plain`; contractions opened (`won't` → `will not`, `can't` and `cannot`
   → `can not`, any other `n't` → ` not`); number words and digits to one
   form, at least up to 999 ("twenty-one" is "21"). Run today's similarity
   test on the normalized text, then align the two word lists (edit
   distance over words) and compare them with small closed lists:
   - a negation (`not`, `no`, `never`, `nor`, `none`, `nothing`, `nobody`)
     missing, added or replaced → **wrong**: the take is refused, as a
     dissimilar one is. Count `know` and `no` as equal: a transcriber can't
     tell them apart;
   - a pronoun (`i me my you your he him his she her we us our they them
     their it its`) missing, added or swapped → **doubtful**. A
     contraction hides one ("I'm", "you'll"), and `your`/`you're`,
     `its`/`it's` and `their`/`they're`/`there` sound the same, so count
     each of those sets as equal, and compare twice, with the pronouns'
     contractions kept and with them opened (`'m`, `'re`, `'ll`, `'ve`,
     and `'s` after `he`, `she` or `it`), keeping the better answer;
   - else **right**. Other differing words pass as today, so invented names
     and 0761's cases still do.
   A take is judged against `spoken` and against the words sent, and keeps
   the better answer, as the two `says` calls do now.
2. **Doubtful takes** (`make`). The transcriber is a small model and
   mishears short words, so a doubtful take isn't refused: it goes on to
   the next seed, as one over the audit's limits does, and the line keeps
   its best take, ordered by (doubtful, `row.over()`). If the kept take is
   doubtful, the report ends with `warning: <file>: heard "..." for "..."`.
3. **Record the take.** Add optional `seed` and `heard` (the transcript) to
   `Sent`, with serde defaults: today's `sent.ron` has neither and must
   still load, and making nothing must leave it unchanged (a field that is `None` isn't written). `audit` prints
   `heard: "..."` under a clip whose normalized transcript differs from its
   words.
4. **`generate --retake <clip file>`** (repeatable; `ch01_x/ch01_x_1a2b3c4d.ogg`,
   as the reports name clips). It makes only the named clips and removes
   none. Its four tries are the seeds after the recorded one in the row 7,
   11, 23, 42, 43, 44, ...; with no recorded seed (every clip today) they
   start at 43. A pass reads all its lines with one seed, so group the
   lines of each try by their seed. The old file and entry stay until a take is right and under
   the audit's limits; if none is, the report says that the old clip was
   kept. A file no wanted line has, and a `Recorded` clip, are errors before
   anything is read. `--dry-run` counts them.
5. **Errors.** On any error in `make`, save what is recorded, then return
   the error. Remove the scratch folder on every way out (a guard with
   `Drop`, as `story_import.rs`'s `Scratch`).
6. **Lines with nothing to say.** `variants` (`plan.rs`) gives none for a
   text with no letter or digit, so `status`, `act1-coverage` and the
   recording script leave such a line out. (A `{n:...}` token has letters.)
7. **Possessives.** In `replace_word`, an apostrophe joins only when it
   belongs to a longer word: a match followed by `'s` and then no letter, or
   inside single quotes, is respelled; `Brandon`, `O'Bran` and `Bran'd`
   aren't. This deliberately changes the expected text of
   `respelling_replaces_whole_words_and_names_by_id`, which pins the old
   behavior.
8. `docs/voice.md`: the check, the retake (it replaces the paragraph about
   removing an entry), what is saved on an error, lines with no words,
   possessives, `sent.ron`'s fields; and its three paths
   `crates/xtask/src/voice/...`, which are now `crates/tools/src/voice/...`.

Expected size: about 250 production lines, half of it the words check.

## Acceptance criteria

- [ ] A long line heard without its "not" is refused, and so is "No." for "Now."; "The camp holds 20 tents." passes for "The camp holds twenty tents."; the existing `says` tests on names still pass.
- [ ] A line whose every take swaps a pronoun is saved with a warning that shows both texts; if a later seed says it right, that take is kept and there is no warning.
- [ ] A retake of a clip made with seed 7 asks the reader for seed 11 first; one with no recorded seed asks for 43; a failed retake leaves the old file, manifest row and `sent.ron` entry as they were; a recorded clip is refused.
- [ ] When the audio step fails on the third line, the first two are in `voice.ron` and `sent.ron`, the error is returned, and no scratch folder is left.
- [ ] A line of only dots plans no clip.
- [ ] `cargo xtask voice status` on the real voice folder lists no more clips to make than before (both outputs in the PR).
- [ ] The ticket changes no game system (no GDD part).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/tools/src/voice/tests.rs`): the words check as a table of
  cases, `Args` with `--retake`, `replace_word` through `respell`,
  `sent.ron` with and without the new fields.
- Property: any line of plain words is right when heard as itself.
- Integration, with the fake readers (`Tools::fake`): warnings, retakes, the
  failing step. The fakes need three new knobs: what is heard for a key and
  seed, which seeds were asked for, and a key whose audio step fails.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
