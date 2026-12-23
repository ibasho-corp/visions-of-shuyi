---
id: "0090"
title: "Decide: does the writers' script preview follow the settings changed in the demo?"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: low
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0090 — Decide: does the writers' script preview follow the settings changed in the demo?

## Context

The writer trial (0766) sends each applicant two web pages on itch.io:

- the Chapter 1 demo (0914, 0915);
- the script preview (0767, 0771), which plays the `.dlg` files a writer drops on it.

A test audit before the packets go out found that the two pages share one store of saved settings.

Amended 2026-12-22 ([full audit](../../docs/research/2026-12-22-full-audit.md)): 0774 now builds only the demo's own store and doesn't wait for this. The preview's half is here: the build notes for each option, and a build ticket filed once Nick has answered.

- Both programs save under the storage name `tactical-rpg`:
  - `crates/app/src/app_info.rs`: `.with_storage("tactical-rpg")`;
  - `crates/story-preview/src/main.rs` reuses that file, saying "so the preview has its name, icon and storage".
- `docs/releasing.md` says every web page (the playtest page, the demo, the preview) is served from `html-classic.itch.zone`. A browser keeps one store per site, so the pages read each other's settings.
- The preview applies what it finds:
  - the key layout (`crates/ui/src/story_preview.rs`, `game::use_saved_layout`);
  - Auto-advance (`crates/ui/src/screens/dialogue.rs`, `auto_advance()` reads `ctx.settings().game.auto_advance`);
  - the portrait look (`portrait_style`);
  - the voice log and the volumes (`crates/ui/src/settings.rs`, `docs/design/options.md`).
- The preview has no Options screen, so a writer cannot change any of these there.

A player situation:

> An applicant plays the demo, turns Auto-advance On, switches the
> portraits to the glyph look and turns the music down. Then they open
> the preview and drop in their trial scene. Today their lines advance
> on their own, in the glyph look, with quiet music, and nothing in the
> preview turns that back.

The preview also uses the demo's key layout. Ticket 0764 meant that on purpose for the hired writer's Windows kit ("the key layout chosen in the game is used here").

Not part of this question (the agent's call, 0774): the demo gets a store of its own, so Nick's playtest page (every chapter, debug tools) stops leaking its saves and settings into the demo. Exporting a demo save into the full game is unaffected: it goes by file (`docs/design/demo.md`, rule 5).

**Once 0774 is in, the pages stop sharing.** The preview keeps the name `tactical-rpg`, so nothing changed in the demo reaches it any more, and what the situation above calls "today" is over. To keep that behavior, option D has to give the preview the demo's new name. Check whether 0774 is done before asking, and say "today" only for what an applicant really sees that day.

If 0773 closed the writer-tooling lane, this question waits for the pick (0766).

Until this is built, test as an applicant in a new browser profile, in a normal window (or after clearing the site data of `html-classic.itch.zone`). Not a private window: it may refuse the framed page its storage (0931).

This is not a blocker of the writer trial (0766): the packet already tells applicants to use a normal window, and the leak only reaches an applicant who changed settings in the demo before opening the preview.

## Nick input

**Decision** (`ask-nick`), asked as the situation above. Options:

- **A. The preview keeps its own settings.** Nothing changed in the demo reaches it. It starts on the game's default settings and asks for a key layout on the first key, as a first launch of the game does. *Like inkle's Inky editor, whose play pane runs a story with none of a game's settings.*
- **B. Only the keys follow.** The layout picked in the demo carries over. Auto-advance, the portrait look and the volumes start at the game's defaults in the preview. *Like the Nintendo Switch's system button remapping, which applies in every game while each game keeps its own options.* (Before asking, the session confirms this comparison holds, or swaps it for a clearer example from a real game.)
- **C. Everything follows, and the preview gets the game's Options.** The demo's settings carry over as today. A key in the preview opens the same Options screen the game has, so a writer can change them there too. *Like a Ren'Py visual novel, whose Preferences open from inside any scene.*
- **D. As it was before 0774.** Everything follows and the preview has no Options. A writer who wants different settings changes them in the demo.
- **E. Describe your own.**

The desktop kit for the hired writer (the `story-preview` edition) stays as it is unless Nick says otherwise.

## Scope

**In:**
- Ask the question.
- Record Nick's answer in his words in `docs/design/demo.md`, under a new section *The demo and the script preview's settings*, with a row in `docs/design/README.md`.
- File the build ticket for the chosen option with `write-ticket`, `blocked_by: ["0774"]`, from the build notes below. File none if he picks D and the session finds nothing to change.

**Out (do not do):**
- Building it (the build ticket).
- The web demo's own storage (the agent's call, 0774).
- The Windows demo and the desktop kit.
- Mockups: this is a behavior, not a look. If Nick asks to see one, use `cargo shuyi frame-png` pictures of the preview with Auto-advance and the glyph look on.

## Build notes for each option

For the build ticket: copy the chosen option's row and leave the others out. The desktop kit (`story-preview` edition) keeps `APP.storage` in every option, with a unit test. Sizes are production lines.

| Option | What to build | Tests | Size |
| ------ | ------------- | ----- | ---- |
| **A** | In `crates/story-preview/src/main.rs`, the `story-trial` edition uses a storage name of its own (for example `tactical-rpg-story-trial`), from a pure function as 0774's `storage_name`. Its content root (`crates/content/story-trial/bundle.txt`) builds on the demo's tables: find out how `build.rs` marks that edition, and give it a name in `crates/content/src/edition.rs` if it has none. | The trial preview's name differs from the demo's and the game's (unit). | 40 to 80 |
| **B** | As A. When the preview's own store has no saved layout, `crates/ui/src/story_preview.rs` reads only the layout (and the `keybindings` key, ADR-0031) from the demo's store. Open the second name read-only through the engine's storage (`shuyi_app::storage`). If it can't, that needs an engine change (Nick's OK first, the `engine-change` skill): reading a key of another store. | Over an empty store of its own and a demo store with a layout and Auto-advance On, the preview uses the layout, and Auto-advance stays at the game's default (Harness, `MemoryStorage`). | about 120 |
| **C** | The `story-trial` edition uses the demo's name. A new Action opens the game's existing Options screen from the preview (the `keyboard-input` skill: a default key in the keymap, the help bar names the player's key). Changes take effect on the next line. | The Action opens Options; setting Auto-advance On there makes the next line advance on its own (Harness). `cargo shuyi check-keys` passes, and the PR shows a `frame-png` picture. | 150 to 250 |
| **D** | The `story-trial` edition uses the demo's new storage name, and nothing else changes. | The trial preview's name equals the demo's (unit). | under 40 |

Each option also updates `docs/releasing.md` (which web pages share saved settings) and ADR-0119's note on stores per edition. Read ADR-0050 (settings under the `settings` key), ADR-0120 and ADR-0126 first.

## Implementation steps

1. Read this ticket's context, `docs/design/demo.md`, `docs/design/options.md` (*Auto-advance*, *Volumes*) and 0764's and 0767's completion notes.
2. Ask with the `ask-nick` skill: the situation, then options A to E as written above.
3. Record his answer and words in `docs/design/demo.md` and `docs/design/README.md`.
4. File the build ticket with `write-ticket`, blocked by 0774: the chosen option at the top of its Context, and only that option's build notes, tests and size. If 0773 closed the lane, add 0766 to its `blocked_by`.
5. If Nick picks E, write the ticket's steps to match his words. If he picks D and there is nothing to change, file none and say why in the Completion notes.

## Acceptance criteria

- [ ] `docs/design/demo.md` has *The demo and the script preview's settings* with Nick's answer and words, and `docs/design/README.md` has its row.
- [ ] A build ticket exists for the chosen option, blocked by 0774, whose steps and acceptance criteria cover only that option; or the Completion notes say why none is needed (D only).
- [ ] `cargo xtask ticket-lint` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (a decision); `cargo xtask ticket-lint`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, follow-up tickets created, notes for Nick.)*
