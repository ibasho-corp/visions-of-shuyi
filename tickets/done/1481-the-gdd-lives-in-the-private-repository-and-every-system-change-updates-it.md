---
id: "1481"
title: The GDD lives in the private repository, and every system change updates it
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
---

# 1481 — The GDD lives in the private repository, and every system change updates it

## Context

On 2026-12-11 and 2026-12-12 a session compiled a game design document
(GDD) for Nick as a Word file: eight parts (vision; story, world and cast;
battle rules; units, classes and growth; magic, elements, arts and beasts;
campaign, delves and replayability; look, sound and voice; controls,
interface, options and platforms), an appendix of open questions, and 29
screenshots of the game. It was written from `docs/design/` and the
private `story/`, as Markdown parts turned into a `.docx` by a small
python-docx script. It exists only in that session's git-ignored
`target/gdd/`. Nick wants it kept:

> for the GDD, make sure it's easily updateable, write and work a ticket
> to always update when a system is added, removed, or amended (nothing
> small only system level changes) and probably the GDD itself belongs in
> a private repo like shuyi assets or story

The GDD tells the plot and holds pictures of the bought art, so it can't
go in this public repository (ADR-0040, ADR-0118 §2). The private assets
repository already holds the story's documents (ADR-0117) and lands
changes through its own pull requests and pin files (ADR-0135). `story/`
is mirrored whole to the writer's mirror (`tools/story-mirror/files.txt`),
which should not receive the GDD's battle, class and economy chapters or
its screenshots, so the GDD gets a folder of its own: `gdd/`.

`docs/design/` stays the source of truth (AGENTS.md hard rule 3). The GDD
is a readable summary, kept current at the level of systems.

## Nick input

None. Nick decided where the GDD goes and when it is updated (his words
above). The rest is technical, recorded as an ADR.

## Scope

**In:**
- A `gdd/` folder in the private repository: the eight parts and the
  "About" page as Markdown, the pictures and their captions, the build
  script, and a README (what the GDD is, when and how to update it, a map
  from each system to its part, how to build it, how to retake a picture).
- `shuyi.ron`'s `private_assets.folders` gains `gdd`, so `cargo shuyi
  private-assets` checks it out.
- The update rule, written where sessions will see it: AGENTS.md (a hard
  rule and the map row), `work-ticket`, `ask-nick`, `write-ticket` and
  `content-change`, and the ticket template's acceptance criteria.
- An ADR for the choice, and a note in `docs/design/README.md`.

**Out (do not do):**
- No change to CI: no job reads the GDD, so the private-assets action
  never checks `gdd/` out.
- No check or lint that fails a PR over the GDD (warn, don't fail, on
  process rules). The rule lives in the skills and the template.
- No new design content: the GDD is moved as it stands.
- No change to the writer's mirror.
- No committed `.docx`: it is built on demand into a git-ignored folder.

## Implementation steps

1. Private repository, on branch `t1481-…` (`content-change` skill):
   `gdd/parts/00-about.md` … `08-…md`, `gdd/pictures/*.png` with
   `gdd/pictures/pictures.json` (id, file, part, caption, source),
   `gdd/build.py` (python-docx; Word updates the contents and writes a PDF
   when asked),
   `gdd/word-update.ps1`, `gdd/README.md`, and `gdd/out/` in `.gitignore`.
   Add a `gdd/` row to the repository's README table.
2. `shuyi.ron`: add `"gdd"` to `private_assets.folders`, with a comment.
3. AGENTS.md: hard rule 11 (keep the GDD current), and `gdd/` in the
   `assets-private/` map row.
4. Skills: `work-ticket` §3 (a ticket that adds, removes or changes a
   system updates the GDD part), `ask-nick` (recording a decision updates
   the GDD), `write-ticket` (name the GDD part in Scope), `content-change`
   (the `gdd/` name). Run `pwsh -File scripts/sync-agent-skills.ps1 -Check`.
5. `tickets/TEMPLATE.md`: an acceptance criterion for the GDD.
6. ADR-0142 and its index row; a note in `docs/design/README.md`.
7. Pin file: `cargo xtask assets-pin --add`.

## Acceptance criteria

- [x] `python gdd/build.py` in the private checkout builds
      `gdd/out/Visions-of-Shuyi-GDD.docx` with every part and picture.
- [x] `cargo shuyi private-assets` checks `gdd/` out.
- [x] AGENTS.md and `work-ticket` state the rule, with what counts as a
      system change and what doesn't; `ask-nick`, `write-ticket`,
      `content-change` and the template point to it.
- [x] `scripts/sync-agent-skills.ps1 -Check` passes.
- [x] ADR-0142 is in `docs/adr/` and its index.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None in code: docs, skills and the private repository's folder. The
  build script is checked by building the GDD.

## Completion notes

- **The GDD moved into the private repository** as `gdd/`: `parts/`
  (`00-about.md` and the eight parts, as revised on 2026-12-12: the
  owner's decisions written as rules, the sprite look first, the Playdate
  short), `pictures/` (29 screenshots and `pictures.json` with each
  picture's caption and how it was taken), `build.py` (no arguments
  needed; `--word` fills in the contents and writes a PDF through
  `word-update.ps1`; the title page names the private commit it was
  built from), and `README.md`: when to update, the test question, how to
  write it, which part covers which design file, the Markdown subset,
  building, and retaking pictures. `gdd/out/` is git-ignored. The private
  README's table has a `gdd/` row. Built from the checkout: 8 parts, 29
  pictures, 200 open questions; one placeholder (`world-map`) waits for a
  picture.
- **`shuyi.ron`** lists `gdd` in `private_assets.folders`; CI's
  private-assets action keeps its own list and doesn't fetch it.
- **The rule** is AGENTS.md hard rule 11, with the full list in
  `work-ticket` §3 and a completion line in §5 (above the playtest
  heading, so 1064's checklist doesn't collect it). `ask-nick` updates
  the GDD when a decision reshapes a system (not for a value, layout or
  color). `write-ticket` names the GDD part in a system ticket's Scope.
  `content-change` covers the folder. `story-writing` and `story-import`
  update Part 2 for an outline, beat or cast change. The ticket template
  has the acceptance criterion. `docs/design/README.md` points to it.
- **ADR-0142** records the choice: the private folder (not `docs/`, not
  `story/` because the writer's mirror takes it whole), no committed
  `.docx`, a Python builder beside the parts, and the rule carried by
  the workflow rather than a gate.
- **Review** (two agents): the completion line moved above the playtest
  heading; `ask-nick` made conditional; story changes and "wording, one
  screen's layout, a color" made explicit; the README gained "a design
  file can feed several parts" (`grep -l`), the landing steps, and two
  parsing details of `build.py`.
- **Follow-up: ticket 1482.** CI counts a pin file that changes the
  private tree as code, so a GDD-only edit runs the full CI;
  1482 makes a change only under `gdd/` count as docs.
- GDD: this ticket creates it (`ibasho-corp/visions-of-shuyi-assets`,
  branch `t1481-…`).
- Ticket 1480 (the picture look first) also edits AGENTS.md, `ask-nick`
  and `docs/design/README.md` in other places; whichever merges second
  checks the merge.
