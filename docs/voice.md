# The `voice/` folder

Voice clips for dialogue lines ([ADR-0046](adr/0046-voice-clips-by-line-id.md)).
The folder sits **beside the game** (next to the executable, or next to
`index.html` on the web) and is never embedded. Without it the game runs
the same, silent, and says nothing about it.

**The game has no clips today, and never ships an AI-generated one**
([ADR-0149](adr/0149-the-game-ships-no-ai-generated-voices.md)). This page is for
clips recorded by people, and for the test tones. The AI clips made before
that decision are on the branch `archive/ai-voices` of the private repository.

In this repository `voice/` is git-ignored: real clips would live in the
private assets repository, in its top-level `voice/` folder, and `cargo xtask
private-assets` copies them here. The only clips in this repository are the
test tones in `crates/app/tests/voice/`, laid out the same way.

## Layout

```
voice/
  en/                         one folder per language; only `en` is read today
    voice.ron                 the manifest: every clip
    cast.ron                  which voice says each speaker's lines
    ch01_intro/               one folder per scene id
      ch01_intro_1a2b3c4d.ogg     <line id>.ogg
      ch01_intro_5e6f7a8b.m.ogg   said of a male lead
      ch01_intro_5e6f7a8b.f.ogg   said of a female lead
```

- A clip is named after its **line id** (`cargo xtask lines [scene]` lists
  them). Rewording a line changes its id, so the old clip no longer
  belongs to anything.
- Files are OGG Vorbis, 44.1 kHz, mono.
- A line whose words change with the lead's gender (`{they}`, `{their}`…)
  has two clips, `.m.ogg` and `.f.ogg`. Every other line has one.
- A line that says the lead's name (which the player types) writes what the
  voice says instead, `{lead|the exile}` (ADR-0107 rule 4; how to write it:
  `assets/dialogue/README.md`, "What the voice says for the name"). The text
  box shows the name and the clip says the stand-in, so the clip's `spoken`
  has "the exile" where the box has the name. A bare `{lead}` can't have a
  clip; the content checks allow one only in a reply, which is silent.
- What the guide says in a lesson's or a tip's box (its `text`, ticket
  0476) is a line of scene **`vix`**, said by `guide`: the game builds that
  scene from `assets/data/lessons.ron` and `tips.ron`, with ids made as a
  script line's are, the text's line breaks read as spaces. Rewording a
  `text` gives a new id. A lesson's items and a tip's `how` are silent.
  `cargo xtask voice` voices the shipped lessons only: the test lesson has
  no clip, since a build that ships has no such line.

## `voice.ron`

```ron
(
    clips: [
        (
            line: "ch01_intro_1a2b3c4d",
            spoken: "The king rides for Harrow Keep at dawn.",
            voice: "hollis_a",
            made_by: Generated(tool: "…", model: "…", date: "2026-10-03"),
        ),
        (
            line: "ch01_intro_5e6f7a8b",
            variant: M,
            spoken: "He left his sword with the king.",
            voice: "hollis_a",
            made_by: Recorded(actor: "A. Person"),
        ),
        (
            line: "ch01_intro_5e6f7a8b",
            variant: F,
            spoken: "She left her sword with the king.",
            voice: "hollis_a",
            made_by: Recorded(actor: "A. Person"),
        ),
    ],
)
```

| Field | Meaning |
| ----- | ------- |
| `line` | The dialogue line id. |
| `variant` | `M` or `F` for a gendered pair; left out otherwise. |
| `spoken` | The words the clip says: the line's text with every `{n:…}` name and pronoun filled in, as it was when the clip was made. |
| `direction` | How the line was to be said when the clip was made (`assets/dialogue/README.md`, "Directions"); left out if it had none. |
| `voice` | The cast voice that says it. |
| `made_by` | `Recorded(actor)`, or `Generated(tool, model, date)`, which never ships (ADR-0149). |

The game refuses the whole manifest (a logged warning, no voices) when:

- a `line` is not the id of a dialogue line,
- a line has the same variant twice,
- a line has `M` without `F` or the other way round, or both a plain clip
  and a gendered pair,
- `spoken` or `voice` is empty, or the file isn't valid RON.

### Stale clips

A clip is **stale** when its `spoken` is not what its line says today, for
example after a rename in `assets/data/names.ron`. A stale clip is not an
error: the game leaves it out and that line is silent until the clip is
made again. The same goes for a plain clip on a line that needs a gendered
pair, and for any clip on a line with a bare `{lead}`. Changing a line's
stand-in for the name (`{lead|the exile}` to `{lead|the heir}`) keeps its id
and its translations, and makes its clip stale. The game checks clips against
the lines as written (`trpg_content::dialogue::written`), so the stand-ins
are read.

A clip whose line's `direction` changed still says the right words, so it
keeps playing. It is not stale, but it **needs remaking**
(`trpg_content::voice::needs_remake`), and the voice tool makes it again. How
a direction reaches the tools, so that it changes the delivery and isn't read
aloud, is [ADR-0109](adr/0109-voice-directions-reach-the-voice-design-model-apart-from-the-words.md).

## `cast.ron`

```ron
(
    voices: {
        ">": (voice: "narrator", settings: Qwen3),
        "lead.m": (voice: "lead_m", settings: Qwen3),
        "lead.f": (voice: "lead_f", settings: Qwen3),
        "retainer": (voice: "retainer", settings: Chatterbox),
    },
)
```

Each speaker's voice ([ADR-0107](adr/0107-free-local-voice-tools-with-designed-voices-and-a-reader-per-character.md)
rule 2), from the cast table of `docs/design/voices-languages-and-script.md`:
a character id, `>` for narration, and `lead.m` and `lead.f` for the lead's
two voices (a speaker and a clip variant's suffix: the engine's cast,
`shuyi_assets::voice::cast_from_source`, ticket 1242). `voice` is the
voice's reference clip, `assets-src/audio/voice-refs/<voice>.flac`, and the
manifest's `voice` names it. `settings` is the reader of its undirected
lines: `Qwen3` or `Chatterbox`. Every directed line takes ADR-0109's recipe,
whoever the reader. The game doesn't read this file; `cargo xtask voice`
does, and plans its clips with the engine's `voice::plan`.

## `say.ron`

```ron
{
    "guide": "Vicks",
    "Harrow": "Harro",
}
```

How to spell a name or a word for the readers, which often misread
invented names: a name id of `assets/data/names.ron` (for that name as it
is today) or a word, and the spelling to send. Only whole words change.
The manifest's `spoken` keeps the real words; the respelling is only what
the reader is sent. Changing an entry makes the clips of the lines that use
it again. Optional.

### Punctuation the readers are sent

The readers hold a long silence at every `...` and `--`, longer than a
person would, and longer still at several in one line (ticket 0762). So
after the respelling, every trailing-off (`...`, `…`) and break (`--`),
with the spaces around it, is sent as plain punctuation
(`for_reader`, `crates/xtask/src/voice/files.rs`):

| Where the mark is | Sent as | Example, written → sent |
| ----------------- | ------- | ----------------------- |
| After a sentence's end, or at the line's start | nothing | `Aye. ...Burn it.` → `Aye. Burn it.` |
| Before other punctuation | nothing | `What...?` → `What?` |
| At the line's end | `.` | `Should've waited for--` → `Should've waited for.` |
| A break (`--`) anywhere else | `—` | `that's all they-- Your Grace.` → `that's all they— Your Grace.` |
| A trailing-off before a new sentence (a capital word that isn't "I") | `.` | `Wait... Run!` → `Wait. Run!` |
| A trailing-off anywhere else | `,` | `Wait... no.` → `Wait, no.` |

A run of marks (`danger-- ...No.`) is read as one, a break if it has a
`--`. The table is from a trial on Chapter 1's fourteen worst lines
(ticket 0762's Completion notes): sent this way they took 15 % less time
than as written; one `…` saved 6 %; a full stop at a break read the
cut-off as a sentence of its own and was slower than the em dash.

The text box shows the line as written, and the manifest's `spoken` keeps
it; only what the reader is sent changes. A beat the script wants is a
direction (`(slowly)`, `(after a long pause)`), which the directed recipe
hears.

## `sent.ron`

What the tool sent to make each clip, by clip file: the words as spelled
for the reader, and a fingerprint of the voice's reference clip. The tool
writes it; nothing else reads it. A clip is made again when the tool would
send other words (`say.ron` changed, or how punctuation is sent) or the
reference clip was replaced.

## Making the clips: `cargo xtask voice`

**Not used for the game** since ADR-0149: a clip this tool generates never
ships. `script` and `audit` work for recorded clips too. The tool's files for
the old cast (`cast.ron`, `say.ron`, `sent.ron`) are on the private
repository's `archive/ai-voices`.

On a developer's machine with the voice lab (ADR-0107 rule 3:
`D:\voice-lab`, its Python environments in `envs\qwen` and
`envs\chatter`, its models in `hf\`; another place by `--lab` or the
`VOICE_LAB` variable) and `ffmpeg`. Never in the game or in CI. It reads the
scripts the game is built with, so build after editing a script (any
`cargo xtask` command does).

```bash
cargo xtask voice status
```

Per scene: the clips to make and why (no clip, the words changed, the
direction changed, the cast names another voice, the reference clip changed,
the reader changed, it would be sent differently: `say.ron` or the
punctuation sent changed), the
recorded clips a person must record again, the clips to remove (their line
is gone, or it now needs a gendered pair instead of one clip or the other
way round), and the lines whose speaker has no voice in `cast.ron`.

```bash
cargo xtask voice generate --dry-run
```

```bash
cargo xtask voice generate
```

Removes the clips `status` would remove, then makes the rest. Undirected
lines go to their voice's reader; directed lines to ADR-0109's recipe. Every
take is transcribed (faster-whisper) and kept when it says the line's words
(or the respelled ones), 85 % alike letter by letter, or, for a line of at
most four words, word for word by sound, since a transcriber spells an
invented name its own way (one name's possessive came back as a different word, ADR-0113's follow-ups);
otherwise the next seed is tried, up to four. A
line with no good take is reported and not saved. Each clip is trimmed to at
most 0.1 s of silence at either end and brought to −18 LUFS (true peak at
most −1 dBTP); a directed clip keeps its distance from its voice's level,
from 12 dB below to 6 dB above, so a whisper stays quiet. These numbers are
in `crates/xtask/src/voice/synth.rs`, marked *tunable*. The manifest and
`sent.ron` are written after every batch, so a stopped run keeps what it
made. A `Recorded` clip is never made or replaced. `--dry-run` counts the
clips and characters it would send, directed ones apart, and makes nothing.
Every take that says the words is also audited (below): one over a limit
is tried again with the next seed too, and the line keeps its best take,
the one least over. The report ends with a warning for each clip kept over
a limit: `warning: <file>: pause 0.92 s, pace 0.190 s/letter`.

A clip that transcribes right but sounds wrong is made again by removing its
entry from `voice.ron` (and its file) and running `generate`: the next take
is a new one.

```bash
cargo xtask voice script --character retainer
```

A recording script for an actor (ADR-0046 rule 10): per line, the file to
deliver, the scene, the line before it, the direction and the words. A
cast key: a character id, `>` for the narrator, or `lead.m` / `lead.f`.

```bash
cargo xtask voice audit
```

Every clip of the manifest in the scenes asked for, one row each: its
length, its letters (of `spoken`), its pace in seconds per letter, and its
longest pause inside it (ffmpeg's `silencedetect`: every sample under
−40 dB for 0.15 s or more, stretches 0.05 s apart joined, the silence at
either end left out). A `!` marks a clip over a limit: a pause longer than
0.8 s (the 90th percentile of Chapter 1's and the guide's lines with no
direction and no `...` or `--` before ticket 0762, 0.64, plus a margin),
or, for a line of 20 letters or more, a pace slower than 0.17 s a letter
(the 90th percentile of all their clips then, 0.157, plus a margin; the
median was 0.095). The last lines
give the pace's median and 90th percentile and the counts over each limit.
The limits are in `crates/xtask/src/voice/audit.rs`, marked *tunable*;
the Act 1 playtest (1064) judges them. A clip flagged that sounds wrong is
made again as above.

Every command takes `--lang <code>` (default `en`), `--scene <id>` (one
scene, a test scene too; by default every scene of `assets/dialogue/`) and
`--dir <folder>` (default `assets-private/voice`, the private repository's
voice folder). The readers are `tools/voice/lab.py`, one command per step,
each run in its lab environment.

### Committing recorded clips

1. `cargo shuyi private-assets`, then put the recordings and their manifest
   in `assets-private/voice/`.
2. `cargo xtask voice status` to see what is left. Add each clip to
   `shuyi.ron`'s disclosure lists: the export refuses a file they don't name.
3. In `assets-private/`, on the ticket's branch there: commit `voice/`,
   push the branch and open its pull request (the `content-change` skill).
4. Here: `cargo xtask assets-pin --add`, and commit the pin file
   (`assets-private.d/<branch>.rev`) in the ticket's PR; the game's merge
   lands the private one (ADR-0135).

## How the game plays them

- At start-up `app` reads `voice/en/voice.ron` (from beside the executable,
  else the working directory; fetched on the web) and hands the text to
  `Ctx::set_voice_manifest`, which validates it and keeps the clips that
  aren't stale.
- A screen says a line with `ctx.play_voice(&line_id)`. Nothing happens if
  voices are off (`ctx.voices_on`), or the line has no playable clip. One
  voice plays at a time: a new one stops the old. `ctx.stop_voice()` stops
  it.
- When a scene starts, a screen calls `ctx.preload_voices(&line_ids)` with
  its lines in script order. `app` keeps the next 3 clips loaded and frees
  those passed.
- Lines that may be said at any moment, in an order the player decides
  (the guide's tips), go to `ctx.keep_voices(&line_ids)` instead: `app`
  keeps every clip of that set loaded until the next set replaces it; an
  empty set lets them go.
- A clip that isn't loaded within 0.3 s of being asked for is skipped
  rather than played late.
- Clips play at the voice group's gain (`ctx.volume(VOICE)`, 0–100 on the
  engine's group, default 100, that percent of full: tickets 0879, 0882).
- A missing or unreadable clip file is a logged warning and silence.

The dialogue screen (ticket 0720) says each line's clip as its text box
comes up, speech and narration but never a reply the player picks. The
first press fills in the box and leaves the voice playing; moving on to
another line, a choice or out of the scene stops it. After each line it
preloads the next 3, and at a choice the first line of each reply's
reaction. The dialogue log's cursor says the line it moves onto unless
*Voice on hover in the log* is off. The debug menu's **Voice test** says
the test scene's voiced lines, one per press, without the screen.

That preload comes as the scene starts, and the first line is said on
the same frame: on the web, where a clip is fetched, it would miss the
0.3 s. So a scene's first 3 lines (`DialogueScreen::first_lines`) are
kept loaded (`ctx.keep_voices`) a screen before it starts, by whoever
knows it comes next (ticket 1293, `crates/ui/src/flow/first_lines.rs`):

- The title keeps New Game's opening scene's while it is on top.
- The Load Game list keeps those and the first scene of each save it
  lists (a chapter save's next chapter's; a world-map save plays none).
- The game flow, each time it shows a screen, keeps the first lines of
  the scene it shows, if it is one, and of the scene it knows comes
  after it: the next scene waiting (a chapter's first while its title
  card shows, ticket 0812; the next intro scene; the victory scenes
  while the results show), New Game's opening during the
  questions and the lead screen, the next chapter's at the save prompt
  and in camp. So picking New Game or a save narrows the set to that
  path's lines, and a scene's lines stay kept until its own screen has
  asked for them. Before a battle it keeps nothing; the battle keeps
  its own set.
- The battle keeps, beside the guide's lines, the first lines of every
  scene it may still play over itself (ticket 1296,
  `screens/battle/scene_voices.rs`): those its triggers fired that wait
  their turn, and those its triggers may yet fire. A `once` trigger
  that fired, a turn's that has passed, one for the other mode (a
  Classic death quote in Casual) and one about a character neither on
  the map nor among the reinforcements to come drop out the next time
  the set changes. A scene the battle pushes keeps its lines in the set
  until it is on screen.
- The world map keeps the first lines of the intro scene of every
  battle the army's next move may start (`world_battle_lines`): at its
  own place, or where one Travel would end as the rules route it. It
  sends the set on its first frame on top and again once the army moves.

Not covered: a victory scene when a battle has no results to show (no
screen before it). A line whose
words change with the lead's gender is kept in the clip of the lead
the title knows (the last one played) until the lead is picked.

The battle screen (ticket 0476) says the guide's line as a lesson's or a
tip's box comes on screen; the box going, or another taking its place,
stops it. A box back on screen after a pause (a combat playing over an
open lesson) doesn't say it again. The Guides list says nothing. On its
first frame, each time her box changes and on the first frame back after
a screen over it, the battle keeps loaded every line it may still show
(`ctx.keep_voices`, tickets 0494 and 0496): the queued tips', the waiting
lessons', the unseen tips' and the lessons not started. A tip the player
sets off first, in whatever order, is loaded before its box shows. When
the battle leaves the stack it sends an empty set, letting them go.

The tip box over a screen outside battle (the Load Game list, the Profile
screen; ticket 0497) preloads its line when it opens, says it on its first
frame and stops it when it closes.

## Trying it with the test clips

```bash
cp -r crates/app/tests/voice voice
```

```bash
cargo run -p trpg-app
```

Open the debug menu and choose "Voice test". For the web build, run
`cargo shuyi web` after the copy: it puts `voice/` in `dist/web/voice/`.

The test clips are tones made by `cargo xtask voice-test-clips` (it needs
`ffmpeg`), one per entry of `crates/app/tests/voice/en/voice.ron`.

## Shipping

- `cargo shuyi web` copies `voice/` (its `.ron` and `.ogg` files) into
  `dist/web/voice/` when the folder exists.
- `cargo shuyi export` copies `voice/` into each package when the folder
  exists (`shuyi.ron`'s `export` part).
- CI builds get the folder from the private repository when it has one
  (`.github/actions/private-assets`). Gates never read it.
- `cargo shuyi private-assets` leaves a `voice/` that is already here when the
  private repository has none. Delete an old one by hand: its clips would
  still play in a local build.
