# ADR-0142: The game design document lives in the private repository, and every system change updates it

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related tickets:** 1481

## Context

The design is recorded topic by topic: 26 files in `docs/design/`, their
story parts in the private `story/design/`, and the story's documents in
`story/`. No file shows the whole game. On 2026-12-11 and 2026-12-12 a
session compiled a game design document (GDD) from them for Nick: eight
parts, an appendix of open questions and 29 screenshots, written as
Markdown and built into a Word file by a short python-docx script. Nick
asked for it to be easy to update, to be updated "when a system is added,
removed, or amended (nothing small only system level changes)", and
suggested a private repository.

Facts that shape where it goes and how it's kept:

- It tells the plot (Part 2) and shows the bought art (its screenshots).
  This repository is public: a tracked file may not tell the plot
  (ADR-0118 §2), and a picture of the bought art stays out of it
  (ADR-0040).
- The private assets repository already holds the story's documents
  (ADR-0117), and a change there lands through its own pull request and a
  pin file the game's merge lands (ADR-0135). `cargo shuyi private-assets`
  checks out the folders `shuyi.ron` lists.
- `story/` is mirrored whole to the writer's mirror
  (`tools/story-mirror/files.txt`, ADR-0122). The GDD's other parts
  (combat, classes, the economy, the platforms) and its screenshots are
  not the writer's.
- Process rules that fail a pull request cost more than they catch here.
  The size limit (ADR-0101) warns and never fails.

## Decision

1. **The GDD is `gdd/` in the private assets repository**, a top-level
   folder beside `story/`: `parts/` (Markdown, `00-about.md` then one file
   per part, ordered by the number in the name), `pictures/` (PNGs and
   `pictures.json`: id, file, part, caption, source), `build.py` (builds
   `out/Visions-of-Shuyi-GDD.docx`; `--word` has Word fill in the contents
   and write a PDF through `word-update.ps1`), and `README.md` (when and
   how to update it, which part covers which design file, the Markdown
   subset, how to retake a picture). `out/` is git-ignored: the Word file
   is built on demand, never committed.
2. **`shuyi.ron`'s `private_assets.folders` lists `gdd`**, so the
   checkout every session makes has it. CI's private-assets action keeps
   its own list and does not fetch it: no job reads the GDD.
3. **It summarizes and never decides.** `docs/design/`, `story/` and the
   data stay the source of truth (AGENTS.md rule 3). Where they disagree,
   the GDD is wrong. The owner's decisions are written as the game's own
   rules, not as quotes.
4. **Every change that adds, removes or reshapes a game system updates
   the GDD part that describes it, in the same ticket** (AGENTS.md rule
   11): a mechanic, mode or rule set added, removed or changing shape; a
   new screen family; a decision recorded in `docs/design/` or
   `story/design/`; a change of direction (platforms, the look, voices,
   languages). Tuning, fixes, refactors, engine and tooling work, and
   content inside a system (maps, battles, scripts, art) don't. The edit
   lands like any private change: a private pull request and the game
   PR's pin file (`content-change`).
5. **The rule is carried by the workflow, not a gate:** AGENTS.md rule
   11, `work-ticket` §3 and its completion note (`GDD: Part N … updated`
   or `GDD: no system change`), `ask-nick` (recording a decision updates
   the GDD), `write-ticket` (a system ticket names its GDD part), the
   ticket template's acceptance criterion, and `content-change` (the
   folder's name).

## Consequences

- The whole design can be read, or sent to a new teammate, as one file,
  built in seconds from the checkout.
- A system ticket that had no private change now has one: a private
  branch, a pull request and a pin file. Its cost is the content-change
  flow's, already routine, with one exception: CI counts a pin file that
  changes the private tree as a code change (`changes.yml`,
  `same-tree.sh`), so a design-decision PR that was docs-only now runs
  the full CI for a GDD edit no job reads. Ticket 1482 makes a pin that
  changes only `gdd/` count as docs.
- Two tickets editing the same GDD section conflict like any two private
  changes; CI's merge of the pins names the fix (ADR-0135).
- Numbers drift: tuning moves values the GDD quotes, on purpose. The GDD
  says its numbers are starting values and the data wins.
- A session without access to the private repository can't update it.
  It says so in its PR and files a ticket for the update.
- Building needs Python with python-docx and Pillow, and Word only for
  `--word`. Nothing in the game's build or CI depends on it.

## Alternatives considered

- **`docs/gdd/` in this repository** — it would publish the plot and
  pictures of the bought art (ADR-0118, ADR-0040).
- **`story/gdd/` in the private repository** — `story/` is mirrored whole
  to the writer, who would get the whole design and the screenshots.
- **Committing the `.docx`** — a binary that changes on every update,
  conflicts on every two updates, and can be rebuilt from the parts.
- **A Rust builder in `xtask`** — a docx crate and a new command in the
  public repository for a document that lives in the private one. The
  short Python script sits beside the parts it reads.
- **A lint that fails a system ticket without a GDD edit** — "system
  change" is a judgment no check can make reliably, and process rules
  here warn rather than fail. The template's checkbox and the completion
  note make the judgment visible instead.
- **Regenerating the GDD from scratch with agents when it drifts** — the
  first build took 25 agents and a fact-check. Small edits at each change
  cost little and keep its structure.
